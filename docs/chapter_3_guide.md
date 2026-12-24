# Chapter 3: Designing Your Web Application in Rust — Nanoservices & JSON Data Layer

This guide follows **Chapter 3** of _Rust Web Programming (3rd Edition, 2026)_, adapted to our workspace layout in [STRUCTURE.md](file:///home/samandar/Projects/p/tiktix/docs/STRUCTURE.md). We start gradually—only creating the crates needed for Chapter 3—and back the To-Do nanoservice with a simple JSON file data layer.

Step-by-step roadmap:

1. Initialize the root workspace and Chapter 3 crates (`todo-backend/core/domain`, `todo-backend/core/data`, `todo-backend/server`).
2. Define `TaskStatus` and `ToDoItem` structs (`Pending` / `Done`) in `todo-backend/core/domain`.
3. Build the JSON file persistence (`json_file.rs`) in `todo-backend/core/data`.
4. Wire `todo-backend/server/src/main.rs` as a CLI to create, get, edit, and delete tasks.

---

## 3.1 High-Level Concepts

| Concept | Role in Chapter 3 | Why It Matters |
| :--- | :--- | :--- |
| **Nanoservice / Layered Layout** | Separates `core/domain` (models), `core/data` (storage), and `server` (entrypoint) | Keeps business logic decoupled from how data is stored (JSON now, Postgres later) |
| **`TaskStatus` Enum** | Represents `Pending` vs `Done` states | Enforces valid task states with `Display` / `Serialize` / `Deserialize` |
| **JSON File Data Layer** | Reads/writes a `tasks.json` `Map` on disk | Lets you test the full app flow before introducing PostgreSQL |

---

## 3.2 Step 1: Gradual Project & File Structure

Following [STRUCTURE.md](file:///home/samandar/Projects/p/tiktix/docs/STRUCTURE.md), we only create the Chapter 3 crates for now:

```text
tiktix/
├── Cargo.toml                         # Root workspace (`members = ["todo-backend/core/*", "todo-backend/server"]`)
└── todo-backend/
    ├── server/                        # Main binary (CLI in Ch. 3 -> HTTP server in Ch. 5)
    │   ├── Cargo.toml
    │   └── src/
    │       └── main.rs
    └── core/
        ├── domain/                    # (Book: `to_do/core`) Models & factory
        │   ├── Cargo.toml
        │   └── src/
        │       ├── lib.rs
        │       ├── enums.rs           # TaskStatus
        │       └── structs/
        │           ├── mod.rs
        │           ├── base.rs        # Base struct (title, status)
        │           ├── pending.rs     # Pending struct
        │           └── done.rs        # Done struct
        └── data/                      # (Book: `to_do/dal`) JSON file storage
            ├── Cargo.toml
            └── src/
                ├── lib.rs
                └── json_file.rs       # JSON file handle + get_all / save_all
```

---

## 3.3 Step 2: `Cargo.toml` & Dependencies

Only the four `Cargo.toml` files below are needed for Chapter 3:

### Root `Cargo.toml`
```toml
[workspace]
resolver = "2"
members = [
    "todo-backend/core/*",
    "todo-backend/server",
]

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

### `todo-backend/core/domain/Cargo.toml`
```toml
[package]
name = "todo-domain"
version = "0.1.0"
edition = "2021"

[dependencies]
serde.workspace = true
```

### `todo-backend/core/data/Cargo.toml`
```toml
[package]
name = "todo-data"
version = "0.1.0"
edition = "2021"

[dependencies]
serde.workspace = true
serde_json.workspace = true
```

### `todo-backend/server/Cargo.toml`
```toml
[package]
name = "todo-server"
version = "0.1.0"
edition = "2021"

[dependencies]
todo-domain = { path = "../core/domain" }
todo-data = { path = "../core/data" }
```

---

## 3.4 Step 3: `TaskStatus` & To-Do Structs (`todo-backend/core/domain`)

### `src/enums.rs`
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

### `src/structs/base.rs`
```rust
use crate::enums::TaskStatus;

#[derive(Debug, Clone)]
pub struct Base {
    pub title: String,
    pub status: TaskStatus,
}
```

### `src/structs/pending.rs`
```rust
use super::base::Base;
use crate::enums::TaskStatus;

#[derive(Debug, Clone)]
pub struct Pending {
    pub super_struct: Base,
}

impl Pending {
    pub fn new(title: &str) -> Self {
        Self {
            super_struct: Base {
                title: title.to_string(),
                status: TaskStatus::Pending,
            },
        }
    }
}
```

### `src/structs/done.rs`
```rust
use super::base::Base;
use crate::enums::TaskStatus;

#[derive(Debug, Clone)]
pub struct Done {
    pub super_struct: Base,
}

impl Done {
    pub fn new(title: &str) -> Self {
        Self {
            super_struct: Base {
                title: title.to_string(),
                status: TaskStatus::Done,
            },
        }
    }
}
```

### `src/structs/mod.rs`
```rust
pub mod base;
pub mod done;
pub mod pending;
```

### `src/lib.rs`
```rust
pub mod enums;
pub mod structs;

use enums::TaskStatus;
use structs::{done::Done, pending::Pending};

#[derive(Debug, Clone)]
pub enum ItemTypes {
    Pending(Pending),
    Done(Done),
}

pub fn to_do_factory(title: &str, status: TaskStatus) -> ItemTypes {
    match status {
        TaskStatus::Pending => ItemTypes::Pending(Pending::new(title)),
        TaskStatus::Done => ItemTypes::Done(Done::new(title)),
    }
}
```

---

## 3.5 Step 4: Data Layer (`todo-backend/core/data`)

### `src/json_file.rs`
```rust
use serde_json::{Map, Value};
use std::fs::{File, OpenOptions};
use std::io::Read;

pub fn get_all(file_path: &str) -> Map<String, Value> {
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(file_path)
        .expect("Failed to open JSON file");

    let mut contents = String::new();
    file.read_to_string(&mut contents)
        .expect("Failed to read JSON file");

    if contents.trim().is_empty() {
        return Map::new();
    }

    serde_json::from_str(&contents).unwrap_or_else(|_| Map::new())
}

pub fn save_all(file_path: &str, state: &Map<String, Value>) {
    let file = File::create(file_path).expect("Failed to create JSON file");
    serde_json::to_writer_pretty(file, state).expect("Failed to write JSON file");
}

pub fn get_item(file_path: &str, title: &str) -> Option<Value> {
    let state = get_all(file_path);
    state.get(title).cloned()
}

pub fn save_item(file_path: &str, title: &str, status: Value) {
    let mut state = get_all(file_path);
    state.insert(title.to_string(), status);
    save_all(file_path, &state);
}

pub fn delete_item(file_path: &str, title: &str) {
    let mut state = get_all(file_path);
    state.remove(title);
    save_all(file_path, &state);
}
```

### `src/lib.rs`
```rust
pub mod json_file;
```

---

## 3.6 Step 5: Wiring `todo-backend/server/src/main.rs`

In `todo-backend/server/src/main.rs`, read CLI arguments (`command` and `title`), construct the item via `to_do_factory` from `todo-domain`, and persist it via `todo-data`:

```rust
use serde_json::json;
use std::env;
use todo_data::json_file::{delete_item, get_all, get_item, save_item};
use todo_domain::{enums::TaskStatus, to_do_factory, ItemTypes};

const FILE_PATH: &str = "tasks.json";

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: cargo run -p todo-server -- <create|get|edit|delete> <title>");
        return;
    }

    let command = args[1].as_str();
    let title = args[2].as_str();

    match command {
        "create" => {
            let item = to_do_factory(title, TaskStatus::Pending);
            if let ItemTypes::Pending(pending) = item {
                save_item(FILE_PATH, &pending.super_struct.title, json!(pending.super_struct.status.to_string()));
                println!("Created task: {title}");
            }
        }
        "get" => match get_item(FILE_PATH, title) {
            Some(status) => println!("{title}: {status}"),
            None => println!("Task not found: {title}"),
        },
        "edit" => {
            let item = to_do_factory(title, TaskStatus::Done);
            if let ItemTypes::Done(done) = item {
                save_item(FILE_PATH, &done.super_struct.title, json!(done.super_struct.status.to_string()));
                println!("Marked task as done: {title}");
            }
        }
        "delete" => {
            delete_item(FILE_PATH, title);
            println!("Deleted task: {title}");
        }
        _ => println!("Unknown command: {command}. All tasks: {:?}", get_all(FILE_PATH)),
    }
}
```

---

## Next Step
Once this CLI + JSON DAL works, **Chapter 4** introduces `async`/Tokio basics, and **Chapter 5** turns this into an HTTP server.
