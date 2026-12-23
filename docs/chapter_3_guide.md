# Chapter 3: Designing Your Web Application in Rust — Nanoservices & JSON DAL

This guide follows **Chapter 3** of _Rust Web Programming (3rd Edition, 2026)_, where we start building the To-Do application using a **layered, nanoservice-inspired structure** backed by a simple JSON file Data Access Layer (DAL).

Step-by-step roadmap:

1. Initialize the Cargo project/workspace structure.
2. Define the `TaskStatus` enum and `ToDoItem` structs (`Pending` / `Done`).
3. Build the core API layer (`create`, `get`, `update`, `delete`) that manages structs.
4. Build the JSON file DAL (`json_file.rs`) to persist and load tasks from disk.
5. Wire `main.rs` to create and store a task using the DAL.

---

## 3.1 High-Level Concepts

| Concept | Role in Chapter 3 | Why It Matters |
| :--- | :--- | :--- |
| **Nanoservice / Layered Layout** | Separates `to_do` (domain/API) from `dal` (storage) and `main.rs` (entrypoint) | Keeps business logic decoupled from how data is stored (JSON now, Postgres later) |
| **`TaskStatus` Enum** | Represents `Pending` vs `Done` states | Enforces valid task states with `Display` / `Serialize` / `Deserialize` |
| **JSON File DAL** | Reads/writes a `tasks.json` `HashMap` on disk | Lets you test the full app flow before introducing PostgreSQL in Chapter 9 |

---

## 3.2 Step 1: Project & File Structure

```text
todo/
├── Cargo.toml
└── src/
    ├── main.rs
    ├── to_do/
    │   ├── mod.rs
    │   ├── enums.rs          # TaskStatus
    │   └── structs/
    │       ├── mod.rs
    │       ├── base.rs       # Base struct (title, status)
    │       ├── pending.rs    # Pending struct
    │       └── done.rs       # Done struct
    └── dal/
        ├── mod.rs
        └── json_file.rs      # JSON file handle + get_all / save_all
```

> **Pragmatic note:** In a Cargo workspace (like `tiktix`), this lives as a member crate (e.g., `todo/` or `crates/todo/`).

---

## 3.3 Step 2: `TaskStatus` & To-Do Structs

### `to_do/enums.rs`
Define `TaskStatus` with `Serialize`, `Deserialize`, and `Display` (or `from_string` helper) so statuses convert cleanly between Rust, CLI args, and JSON.

```rust
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum TaskStatus {
    Pending,
    Done,
}

impl fmt::Display for TaskStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TaskStatus::Pending => write!(f, "PENDING"),
            TaskStatus::Done => write!(f, "DONE"),
        }
    }
}
```

### `to_do/structs/`
- **`Base`**: holds `pub title: String` and `pub status: TaskStatus`.
- **`Pending`** & **`Done`**: wrap `Base` (`pub super_struct: Base`) and implement `new(title: &str)`.
- **`ItemTypes` enum** (in `to_do/mod.rs`): `Pending(Pending)` | `Done(Done)` so the API factory can return either variant from a single `to_do_factory(title, status)` function.

---

## 3.4 Step 3: Data Access Layer (`dal/json_file.rs`)

Instead of a database, Chapter 3 uses `serde_json` + `std::fs` to store a `HashMap<String, Value>` (or `HashMap<String, TaskStatus>`) in `tasks.json`:

1. **`get_all(file_path)`**: Opens `tasks.json` (creating/returning an empty `Map` if missing) and deserializes into `serde_json::Map<String, Value>`.
2. **`save_all(file_path, state)`**: Serializes the `Map` back to `tasks.json` with `serde_json::to_writer_pretty`.
3. **Storage API functions** (`get_item`, `save_item`, `delete_item`): Wrap `get_all` + `save_all` so callers never touch `std::fs` directly.

---

## 3.5 Step 4: Wiring `main.rs`

In `main.rs`, read CLI arguments (e.g., `command` and `title`), construct the item via `to_do_factory`, and pass it to the DAL:

```rust
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let command = &args[1];
    let title = &args[2];

    // 1. Load existing tasks from tasks.json
    // 2. Match command ("create", "get", "edit", "delete")
    // 3. Call DAL helper to update tasks.json
}
```

---

## Next Step
Once this CLI + JSON DAL works, **Chapter 4** introduces `async`/Tokio basics, and **Chapter 5** turns this into an HTTP server.
