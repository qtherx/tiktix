# Chapter 6: Processing HTTP Requests — CRUD, Refactored DAL & Header Extraction

This guide follows **Chapter 6** of _Rust Web Programming (3rd Edition, 2026)_, where we expand the Actix-web server from a single `GET` endpoint into full CRUD and add custom request header extraction.

Step-by-step roadmap:

1. Extract URL path parameters (`web::Path`).
2. Add **POST** (create), **DELETE** (delete), and **PATCH** (update) endpoints across `dal` → `core` → `networking`.
3. Refactor the JSON file DAL to reduce duplication.
4. Automate running the server during development.
5. Implement Actix's `FromRequest` trait to extract custom headers (e.g., auth/session tokens).

---

## 6.1 High-Level Concepts

| Concept | Actix-web Mechanism | Purpose |
| :--- | :--- | :--- |
| **URL Parameters** | `web::Path<String>` | Extracts dynamic segments like `/v1/item/get/{name}` |
| **JSON Body** | `web::Json<T>` | Deserializes `POST` / `PATCH` request payloads |
| **Header Extraction** | `impl FromRequest for HeaderToken` | Validates and injects custom HTTP headers directly into handler arguments |

---

## 6.2 Step 1: URL Parameters (`GET /item/{name}`)

Use `web::Path` in `networking` to capture route parameters:

```rust
use actix_web::{HttpResponse, web};

pub async fn get_by_name(path: web::Path<String>) -> Result<HttpResponse, NanoServiceError> {
    let name = path.into_inner();
    let item = core::api::get_by_name(&name).await?;
    Ok(HttpResponse::Ok().json(item))
}
```

Mount with `.route("/get/{name}", web::get().to(get_by_name))`.

---

## 6.3 Step 2: `POST`, `DELETE`, and `PATCH` Endpoints

Follow the same `dal` → `core` → `networking` flow for each operation:

1. **Create (`POST /create`):**
   - Handler accepts `body: web::Json<ToDoItem>`.
   - Calls `core::api::create(body.into_inner()).await?`.
   - Returns `201 Created` (or `200 OK`) with the updated list/item.

2. **Delete (`DELETE /delete/{name}`):**
   - Handler accepts `path: web::Path<String>`.
   - Calls `dal::json_file::delete_one(&name)` via `core`.
   - Returns `200 OK` (or `404 NotFound` via `NanoServiceError` if missing).

3. **Update (`PATCH /update`):**
   - Handler accepts `body: web::Json<ToDoItem>`.
   - Updates the item's status (e.g., `Pending` → `Done`) in `tasks.json`.

### Refactoring `dal/json_file.rs`
Extract shared file-open/read/write helpers so `get_all`, `save_one`, `delete_one`, and `update_one` don't duplicate `std::fs` and `serde_json` boilerplate.

---

## 6.4 Step 3: Custom Header Extraction (`FromRequest`)

To read a custom header (e.g., `token`) cleanly in any handler without boilerplate, implement Actix's `FromRequest` trait on a wrapper struct:

```rust
use actix_web::{FromRequest, HttpRequest, dev::Payload};
use std::future::{Ready, ready};

pub struct HeaderToken {
    pub message: String,
}

impl FromRequest for HeaderToken {
    type Error = NanoServiceError;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        let token = req
            .headers()
            .get("token")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string());

        match token {
            Some(message) => ready(Ok(HeaderToken { message })),
            None => ready(Err(NanoServiceError {
                message: "Missing token header".to_string(),
                status: NanoServiceErrorStatus::InvalidInput,
            })),
        }
    }
}
```

Now any handler can require the header simply by adding `token: HeaderToken` to its parameters:

```rust
pub async fn protected_handler(token: HeaderToken) -> Result<HttpResponse, NanoServiceError> {
    Ok(HttpResponse::Ok().body(format!("Token: {}", token.message)))
}
```

---

## Next Step
In **Chapter 7**, we serve HTML/CSS/JS content in the browser from our Actix server.
