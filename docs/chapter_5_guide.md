# Chapter 5: Handling HTTP Requests — Actix Server, Nanoservice Layers & Error Glue

This guide follows **Chapter 5** of _Rust Web Programming (3rd Edition, 2026)_, adapted to our workspace layout in [STRUCTURE.md](file:///home/samandar/Projects/p/tiktix/docs/STRUCTURE.md). We turn the Chapter 3 CLI into an **Actix-web** HTTP server by adding `todo-backend/shared` and `todo-backend/core/api` alongside `domain`, `data`, and `server`.

Step-by-step roadmap:

1. Add `todo-backend/shared` and `todo-backend/core/api` to the workspace.
2. Update `Cargo.toml` dependencies (`actix-web`, `thiserror` / `NanoServiceError`).
3. Implement `NanoServiceError` in `todo-backend/shared`.
4. Update `todo-backend/core/data` and `todo-backend/core/domain` to return `Result<_, NanoServiceError>`.
5. Implement Actix route handlers in `todo-backend/core/api` and wire them in `todo-backend/server`.

---

## 5.1 High-Level Concepts

| Layer / Crate | Book Equivalent | Responsibility | Depends On |
| :--- | :--- | :--- | :--- |
| **`todo-shared`** (`todo-backend/shared`) | `glue` | Shared `NanoServiceError`, status codes, and Actix `ResponseError` | `actix-web`, `serde` |
| **`todo-core-data`** (`todo-backend/core/data`) | `dal` | JSON file persistence returning `Result<_, NanoServiceError>` | `todo-shared`, `serde_json` |
| **`todo-core-domain`** (`todo-backend/core/domain`) | `core` | Domain models + `get_all` business logic decoupled from HTTP | `todo-core-data`, `todo-shared`, `serde` |
| **`todo-core-api`** (`todo-backend/core/api`) | `networking` | Actix route handlers (`HttpResponse`, `web::ServiceConfig`) | `todo-core-domain`, `todo-shared`, `actix-web` |
| **`todo-server`** (`todo-backend/server`) | `ingress` | Configures `HttpServer::new` + `App::new()` and mounts `todo-core-api` | `todo-core-api`, `actix-web` |

---

## 5.2 Step 1: Gradual Project & File Structure

```text
tiktix/
├── Cargo.toml                         # Root workspace
└── todo-backend/
    ├── server/                        # (Book: `ingress`) Actix HTTP server
    │   ├── Cargo.toml
    │   └── src/main.rs
    ├── shared/                        # (Book: `glue`) Shared errors & traits
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       └── errors.rs
    └── core/
        ├── domain/                    # (Book: `to_do/core`) Models + `api::get_all`
        │   ├── Cargo.toml
        │   └── src/
        │       ├── lib.rs
        │       ├── api.rs
        │       ├── enums.rs
        │       └── structs/...
        ├── data/                      # (Book: `to_do/dal`) JSON persistence
        │   ├── Cargo.toml
        │   └── src/
        │       ├── lib.rs
        │       └── jsonfile.rs
        └── api/                       # (Book: `to_do/networking`) Actix handlers
            ├── Cargo.toml
            └── src/
                ├── lib.rs
                └── views.rs
```

---

## 5.3 Step 2: `Cargo.toml` & Dependencies

### Root `Cargo.toml`
Add `"todo-backend/shared"` to `members` (note `"todo-backend/core/*"` already covers `core/api`), and add `actix-web` to `[workspace.dependencies]`:
```toml
[workspace]
resolver = "3"
members = [
    "todo-backend/core/*",
    "todo-backend/server",
    "todo-backend/shared",
]

[workspace.dependencies]
actix-web = "4"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
```

### `todo-backend/shared/Cargo.toml`
```toml
[package]
name = "todo-shared"
version = "0.1.0"
edition = "2021"

[dependencies]
actix-web.workspace = true
serde.workspace = true
thiserror.workspace = true
```

### `todo-backend/core/data/Cargo.toml`
```toml
[dependencies]
serde.workspace = true
serde_json.workspace = true
todo-shared = { path = "../../shared" }
```

### `todo-backend/core/domain/Cargo.toml`
```toml
[dependencies]
serde.workspace = true
serde_json.workspace = true
todo-core-data = { path = "../data" }
todo-shared = { path = "../../shared" }
```

### `todo-backend/core/api/Cargo.toml`
```toml
[package]
name = "todo-core-api"
version = "0.1.0"
edition = "2021"

[dependencies]
actix-web.workspace = true
todo-core-domain = { path = "../domain" }
todo-shared = { path = "../../shared" }
```

### `todo-backend/server/Cargo.toml`
```toml
[dependencies]
actix-web.workspace = true
todo-core-api = { path = "../core/api" }
```

---

## 5.4 Step 3: Shared Error Handling (`todo-backend/shared`)

### `src/errors.rs`
```rust
use actix_web::{HttpResponse, ResponseError, http::StatusCode};
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Serialize, PartialEq)]
pub enum NanoServiceErrorStatus {
    NotFound,
    InvalidInput,
    Unknown,
}

#[derive(Debug, Serialize, Error)]
#[error("{message}")]
pub struct NanoServiceError {
    pub message: String,
    pub status: NanoServiceErrorStatus,
}

impl NanoServiceError {
    pub fn new(message: impl Into<String>, status: NanoServiceErrorStatus) -> Self {
        Self {
            message: message.into(),
            status,
        }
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

### `src/lib.rs`
```rust
pub mod errors;
```

---

## 5.5 Step 4: Updating `data` & `domain` to Return `Result<_, NanoServiceError>`

### `todo-backend/core/data/src/jsonfile.rs`
Replace `.expect(...)` calls with `Result<_, NanoServiceError>`:
```rust
use serde_json::{Map, Value};
use std::fs::{File, OpenOptions};
use std::io::Read;
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};

pub fn get_all(file_path: &str) -> Result<Map<String, Value>, NanoServiceError> {
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(file_path)
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;

    let mut contents = String::new();
    file.read_to_string(&mut contents)
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;

    if contents.trim().is_empty() {
        return Ok(Map::new());
    }

    serde_json::from_str(&contents)
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))
}

pub fn save_all(file_path: &str, state: &Map<String, Value>) -> Result<(), NanoServiceError> {
    let file = File::create(file_path)
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;
    serde_json::to_writer_pretty(file, state)
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))
}
```

### `todo-backend/core/domain/src/api.rs`
```rust
use serde::Serialize;
use todo_core_data::jsonfile::get_all as get_all_raw;
use todo_shared::errors::NanoServiceError;

#[derive(Debug, Serialize)]
pub struct ToDoItemDto {
    pub title: String,
    pub status: String,
}

pub async fn get_all(file_path: &str) -> Result<Vec<ToDoItemDto>, NanoServiceError> {
    let raw = get_all_raw(file_path)?;
    let items = raw
        .into_iter()
        .map(|(title, status)| ToDoItemDto {
            title,
            status: status.as_str().unwrap_or("UNKNOWN").to_string(),
        })
        .collect();
    Ok(items)
}
```

And expose `pub mod api;` in `todo-backend/core/domain/src/lib.rs`.

---

## 5.6 Step 5: Actix Routes (`todo-backend/core/api`) & Server (`todo-backend/server`)

### `todo-backend/core/api/src/views.rs`
```rust
use actix_web::{HttpResponse, web};
use todo_core_domain::api::get_all;
use todo_shared::errors::NanoServiceError;

const FILE_PATH: &str = "tasks.json";

pub async fn get_all_handler() -> Result<HttpResponse, NanoServiceError> {
    let items = get_all(FILE_PATH).await?;
    Ok(HttpResponse::Ok().json(items))
}

pub fn views_factory(app: &mut web::ServiceConfig) {
    app.service(
        web::scope("/v1/item")
            .route("/get", web::get().to(get_all_handler)),
    );
}
```

### `todo-backend/core/api/src/lib.rs`
```rust
pub mod views;
```

### `todo-backend/server/src/main.rs`
```rust
use actix_web::{App, HttpResponse, HttpServer, Responder, web};
use todo_core_api::views::views_factory;

async fn health() -> impl Responder {
    HttpResponse::Ok().body("OK")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .route("/health", web::get().to(health))
            .configure(views_factory)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
```

---

## Next Step
In **Chapter 6**, we add full CRUD (`POST`, `DELETE`, `PATCH`), URL parameters, and custom Actix header extraction (`FromRequest`).
