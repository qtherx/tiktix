# Chapter 5: Handling HTTP Requests — Actix Server, Nanoservice Layers & Error Glue

This guide follows **Chapter 5** of _Rust Web Programming (3rd Edition, 2026)_, where we turn the Chapter 3 To-Do logic into an **Actix-web** HTTP server split into nanoservice layers (`core`, `networking`, `dal`, `glue`).

Step-by-step roadmap:

1. Launch a basic **Actix-web** server.
2. Split the app into **nanoservice crates/modules**: `core`, `networking`, `dal`, and `glue`.
3. Implement `get_all` across `dal` → `core` → `networking` and serve JSON.
4. Build a `glue` module with `NanoServiceError` and map it to Actix HTTP responses.

---

## 5.1 High-Level Concepts

| Layer / Crate | Responsibility | Depends On |
| :--- | :--- | :--- |
| **`glue`** | Shared `NanoServiceError`, error status codes, and Actix `ResponseError` mapping | `actix-web`, `serde` |
| **`dal`** | JSON file persistence (`get_all`, `save_all`) returning `Result<_, NanoServiceError>` | `glue`, `serde_json` |
| **`core`** | Business logic (`get_all` items) decoupled from HTTP | `dal`, `glue` |
| **`networking`** | Actix route handlers (`web::Json`, `HttpResponse`) | `core`, `glue`, `actix-web` |
| **Server (`main.rs`)** | Configures `HttpServer::new` + `App::new()` and mounts `networking` routes | `networking`, `actix-web` |

---

## 5.2 Step 1: Launching a Basic Actix Server

Start with a minimal `actix-web` server in `main.rs` to verify the runtime and port binding:

```rust
use actix_web::{App, HttpResponse, HttpServer, Responder, web};

async fn health() -> impl Responder {
    HttpResponse::Ok().body("OK")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new().route("/health", web::get().to(health))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
```

---

## 5.3 Step 2: Connecting `core` → `networking` → Server

1. **Refactor To-Do items** into `core` so they derive `Serialize` / `Deserialize` cleanly.
2. **Define `get_all` in `core`**: calls `dal::json_file::get_all(...)` and returns a `Vec<ToDoItem>` (or `AllToDoItems` JSON body struct).
3. **Wrap `core::get_all` in `networking`**:

```rust
use actix_web::{HttpResponse, web};

pub async fn get_all_handler() -> Result<HttpResponse, NanoServiceError> {
    let items = core::api::get_all().await?;
    Ok(HttpResponse::Ok().json(items))
}

pub fn views_factory(app: &mut web::ServiceConfig) {
    app.service(
        web::scope("/v1/item")
            .route("/get", web::get().to(get_all_handler)),
    );
}
```

4. **Mount in `main.rs`** using `.configure(networking::views_factory)`.

---

## 5.4 Step 3: Error Handling with the `glue` Module

Instead of `.unwrap()` in handlers, define a shared `NanoServiceError` in `glue`:

```rust
use actix_web::{HttpResponse, ResponseError, http::StatusCode};
use serde::Serialize;
use std::fmt;

#[derive(Debug, Serialize)]
pub enum NanoServiceErrorStatus {
    NotFound,
    InvalidInput,
    Unknown,
}

#[derive(Debug, Serialize)]
pub struct NanoServiceError {
    pub message: String,
    pub status: NanoServiceErrorStatus,
}

impl fmt::Display for NanoServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl ResponseError for NanoServiceError {
    fn status_code(&self) -> StatusCode {
        match self.status {
            NanoServiceErrorStatus::NotFound => StatusCode::NOT_FOUND,
            NanoServiceErrorStatus::InvalidInput => StatusCode::BAD_REQUEST,
            NanoServiceErrorStatus::Unknown => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn error_response(&self) -> HttpResponse {
        HttpResponse::build(self.status_code()).json(self)
    }
}
```

### Integrating `glue` Across Layers
- **`dal`**: Map `std::io::Error` / `serde_json::Error` into `NanoServiceError`.
- **`core`**: Propagate `Result<T, NanoServiceError>` with `?`.
- **`networking`**: Handlers return `Result<HttpResponse, NanoServiceError>`—Actix automatically converts `Err(e)` into a JSON HTTP response via `ResponseError`.

---

## Next Step
In **Chapter 6**, we add full CRUD (`POST`, `DELETE`, `PATCH`), URL parameters, and custom Actix header extraction (`FromRequest`).
