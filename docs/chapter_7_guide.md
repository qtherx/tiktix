# Chapter 7: Displaying Content in the Browser — Frontend, `rust-embed` & API Integration

This guide follows **Chapter 7** of _Rust Web Programming (3rd Edition, 2026)_, adapted to our `nanors` workspace layout in [`STRUCTURE.md`](STRUCTURE.md). We set up `todo-frontend/`, embed the built frontend into `todo-server` using `rust-embed`, and connect our Actix CRUD endpoints to React.

Step-by-step roadmap:

1. Set up `todo-frontend/` (React + TypeScript) and configure `actix-cors` in `todo-server` for local dev.
2. Embed `todo-frontend/`'s build output into `todo-server` with `rust-embed` and serve `index.html` + static assets.
3. Define TypeScript interfaces and API helper functions (`getAll`, `create`, `update`, `delete`) calling `/v1/item/*`.
4. Build React components (Create Item form + To-Do item list).
5. Add and serve CSS for responsive layout and component styling.

---

## 7.1 High-Level Concepts & Our Workspace Mapping

| Concept | Book Equivalent | Where It Lives in `nanors` |
| :--- | :--- | :--- |
| **Frontend App** | `frontend/` (React + TS) | `todo-frontend/` |
| **CORS (Dev)** | `actix-cors` in `ingress` | `todo-backend/server/` (`todo-server`) |
| **Static Embedding** | `rust-embed` in `ingress` | `todo-backend/server/` (`todo-server`) |
| **API Calls** | `fetch` helpers in `frontend/src/api/` | `todo-frontend/src/api/` |

---

## 7.2 Step 1: Development Setup (`todo-frontend/` + `actix-cors`)

1. Initialize the React + TypeScript app in `todo-frontend/` (e.g., `npm create vite@latest todo-frontend -- --template react-ts` or `npx create-react-app`).
2. Run the frontend dev server (`npm run dev` / `npm start`) alongside `cargo watch -x "run -p todo-server"`.
3. Add `actix-cors` to `todo-backend/server/Cargo.toml` and wrap `App::new()` in `todo-server/src/main.rs` so the browser allows requests from the frontend dev port:

```rust
use actix_cors::Cors;

App::new()
    .wrap(
        Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header(),
    )
    .configure(todo_core_api::views_factory)
```

---

## 7.3 Step 2: Serving the Embedded Frontend from `todo-server`

To ship a single binary without needing a separate Node server in production, embed the built `todo-frontend/dist` (or `build/`) folder into `todo-server` with `rust-embed`:

1. Add `rust-embed` and `mime_guess` to `todo-backend/server/Cargo.toml`.
2. Define the asset struct and catch-all handler in `todo-backend/server/src/main.rs` (or `frontend.rs`):

```rust
use actix_web::{HttpResponse, web};
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "../../todo-frontend/dist"]
struct FrontendAssets;

async fn serve_frontend(path: web::Path<String>) -> HttpResponse {
    let file_path = if path.is_empty() { "index.html" } else { path.as_str() };

    match FrontendAssets::get(file_path) {
        Some(content) => {
            let mime = mime_guess::from_path(file_path).first_or_octet_stream();
            HttpResponse::Ok()
                .content_type(mime.as_ref())
                .body(content.data.into_owned())
        }
        None => {
            // Fallback to index.html for SPA routing
            match FrontendAssets::get("index.html") {
                Some(index) => HttpResponse::Ok()
                    .content_type("text/html")
                    .body(index.data.into_owned()),
                None => HttpResponse::NotFound().body("404 Not Found"),
            }
        }
    }
}
```

3. Mount `serve_frontend` **after** `/v1/item/*` routes so API routes take precedence:

```rust
.route("/", web::get().to(|| serve_frontend(web::Path::from("".to_string()))))
.route("/{filename:.*}", web::get().to(serve_frontend))
```

---

## 7.4 Step 3: Connecting Backend API Endpoints

In `todo-frontend/src/`:

1. **Interfaces (`interfaces/toDoItems.ts`)**: Mirror `ToDoItem` (`title: string`, `status: "PENDING" | "DONE"`) and `AllToDoItems`.
2. **API Utils (`api/utils.ts`)**: Centralize `fetch` wrapper with `Content-Type: application/json` and `token` header (matching `HeaderToken` from Chapter 6).
3. **CRUD Calls**:
   - `getAll()` → `GET /v1/item/get`
   - `createItem(title)` → `POST /v1/item/create`
   - `updateItem(item)` → `PATCH /v1/item/update`
   - `deleteItem(title)` → `DELETE /v1/item/delete/{name}`

---

## 7.5 Step 4: React Components & CSS

1. **Create Item Form (`components/CreateToDoItem.tsx`)**: Controlled input + submit button calling `createItem(title)` and refreshing the list.
2. **Item List (`App.tsx` / `components/ToDoItem.tsx`)**: Maps over `AllToDoItems` to render each item with toggle (`PATCH`) and delete (`DELETE`) buttons.
3. **CSS (`App.css`)**: Responsive container borders (media queries for mobile/desktop) and clean card/button styling, bundled automatically into `todo-frontend/dist` and served by `FrontendAssets`.

---

## Next Step
In **Chapter 8**, we inject Rust directly into `todo-frontend/` using **WebAssembly (Wasm)**.
