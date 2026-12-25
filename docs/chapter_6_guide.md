# Chapter 6: Processing HTTP Requests — CRUD, Refactored DAL & Header Extraction

This guide follows **Chapter 6** of _Rust Web Programming (3rd Edition, 2026)_, adapted to our `nanors` workspace layout (`todo-shared`, `todo-core-data`, `todo-core-domain`, `todo-core-api`, `todo-server`).

Step-by-step roadmap:

1. Extract URL path parameters (`web::Path<String>`) for `GET /v1/item/get/{name}`.
2. Add **POST** (`/create`), **DELETE** (`/delete/{name}`), and **PATCH** (`/update`) endpoints across `todo-core-data` → `todo-core-domain` → `todo-core-api`.
3. Refactor `todo-core-data` (`json_file.rs`) to remove duplicated file I/O.
4. Automate server reloads during development with `cargo-watch`.
5. Implement Actix's `FromRequest` trait for `HeaderToken` in `todo-shared` (or `todo-core-api`) and extract headers in handlers.

---

## 6.1 High-Level Concepts & Our Workspace Mapping

| Concept | Actix-web Mechanism | Where It Lives in `nanors` |
| :--- | :--- | :--- |
| **URL Parameters** | `web::Path<String>` | `todo-core-api` (handler) → `todo-core-domain` |
| **JSON Body** | `web::Json<ToDoItem>` | `todo-core-api` (handler) → `todo-core-domain` |
| **DAL Refactoring** | Shared `get_handle` / `get_all` / `save_all` | `todo-core-data` |
| **Header Extraction** | `impl FromRequest for HeaderToken` | `todo-shared` (or `todo-core-api`) |

---

## 6.2 Step 1: Passing Parameters via URL (`GET /v1/item/get/{name}`)

In `todo-core-domain`, add `get_by_name(name: &str) -> Result<ToDoItem, NanoServiceError>` (calling `todo-core-data::get_all` and looking up the item, returning `NanoServiceErrorStatus::NotFound` if missing).

In `todo-core-api`:

```rust
use actix_web::{HttpResponse, web};
use todo_shared::errors::NanoServiceError;

pub async fn get_by_name(path: web::Path<String>) -> Result<HttpResponse, NanoServiceError> {
    let name = path.into_inner();
    let item = todo_core_domain::api::get_by_name(&name).await?;
    Ok(HttpResponse::Ok().json(item))
}
```

Mount in `views_factory`:

```rust
.route("/get/{name}", web::get().to(get_by_name))
```

---

## 6.3 Step 2: `POST`, `DELETE`, and `PATCH` Endpoints

### 2a. Create (`POST /v1/item/create`)
1. **`todo-core-data`**: Add `save_one(id: &str, item: &ToDoItem) -> Result<(), NanoServiceError>`.
2. **`todo-core-domain`**: Add `create(item: ToDoItem) -> Result<AllToDoItems, NanoServiceError>`.
3. **`todo-core-api`**:

```rust
pub async fn create(body: web::Json<ToDoItem>) -> Result<HttpResponse, NanoServiceError> {
    let items = todo_core_domain::api::create(body.into_inner()).await?;
    Ok(HttpResponse::Created().json(items))
}
```

Mount with `.route("/create", web::post().to(create))`.

### 2b. Delete (`DELETE /v1/item/delete/{name}`)
1. **`todo-core-data`**: Add `delete_one(id: &str) -> Result<ToDoItem, NanoServiceError>` (return `NotFound` if the key doesn't exist).
2. **`todo-core-domain`**: Add `delete(name: &str) -> Result<AllToDoItems, NanoServiceError>`.
3. **`todo-core-api`**:

```rust
pub async fn delete(path: web::Path<String>) -> Result<HttpResponse, NanoServiceError> {
    let name = path.into_inner();
    let items = todo_core_domain::api::delete(&name).await?;
    Ok(HttpResponse::Ok().json(items))
}
```

Mount with `.route("/delete/{name}", web::delete().to(delete))`.

### 2c. Update (`PATCH /v1/item/update`)
1. **`todo-core-data` & `todo-core-domain`**: Add `update(item: ToDoItem) -> Result<AllToDoItems, NanoServiceError>` (e.g., updating `Pending` → `Done` in `tasks.json`).
2. **`todo-core-api`**:

```rust
pub async fn update(body: web::Json<ToDoItem>) -> Result<HttpResponse, NanoServiceError> {
    let items = todo_core_domain::api::update(body.into_inner()).await?;
    Ok(HttpResponse::Ok().json(items))
}
```

Mount with `.route("/update", web::patch().to(update))`.

### 2d. Refactoring `todo-core-data` (`json_file.rs`)
Extract shared file-open/read/write helpers (`get_handle`, `get_all`, `save_all`) so `save_one`, `delete_one`, and `update_one` don't duplicate `std::fs::OpenOptions` and `serde_json` boilerplate.

---

## 6.4 Step 3: Automating Server Runs

`cargo-watch` is already included in [`flake.nix`](../flake.nix). Run the server with auto-reload on file changes:

```bash
cargo watch -x "run -p todo-server"
```

Test endpoints with `curl`:

```bash
curl -X POST http://127.0.0.1:8080/v1/item/create \
  -H "Content-Type: application/json" \
  -d '{"title": "learn actix", "status": "PENDING"}'
```

---

## 6.5 Step 4: Extracting Headers (`FromRequest` for `HeaderToken`)

Implement Actix's `FromRequest` trait on `HeaderToken` (in `todo-shared` or `todo-core-api`) so handlers can require a `token` header declaratively:

```rust
use actix_web::{FromRequest, HttpRequest, dev::Payload};
use std::future::{Ready, ready};
use crate::errors::{NanoServiceError, NanoServiceErrorStatus};

pub struct HeaderToken {
    pub message: String,
}

impl FromRequest for HeaderToken {
    type Error = NanoServiceError;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        let raw_data = match req.headers().get("token") {
            Some(data) => data,
            None => {
                return ready(Err(NanoServiceError::new(
                    "token not in header under key 'token'".to_string(),
                    NanoServiceErrorStatus::Unauthorized,
                )));
            }
        };

        let message = match raw_data.to_str() {
            Ok(s) => s.to_string(),
            Err(_) => {
                return ready(Err(NanoServiceError::new(
                    "token not a valid string".to_string(),
                    NanoServiceErrorStatus::Unauthorized,
                )));
            }
        };

        ready(Ok(HeaderToken { message }))
    }
}
```

Use it in any `todo-core-api` handler simply by adding `token: HeaderToken` as a parameter:

```rust
pub async fn create(
    token: HeaderToken,
    body: web::Json<ToDoItem>,
) -> Result<HttpResponse, NanoServiceError> {
    println!("Request token: {}", token.message);
    let items = todo_core_domain::api::create(body.into_inner()).await?;
    Ok(HttpResponse::Created().json(items))
}
```

---

## Next Step
In **Chapter 7**, we serve HTML/CSS/JS content in the browser from `todo-server`.
