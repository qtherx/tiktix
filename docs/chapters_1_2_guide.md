# Chapters 1 & 2: Rust Refresher & Web Programming Patterns

This guide summarizes **Chapters 1 and 2** of _Rust Web Programming (3rd Edition, 2026)_ by Maxwell Flitton, adapted for someone who has already completed _Zero to Production in Rust_ and wants a fast, high-signal reference before starting the To-Do nanoservices app in **Chapter 3**.

Instead of re-explaining basic syntax from scratch, we focus on:

1. **Chapter 1** — Key Rust fundamentals the book relies on (strings, collections, `Result`/`Option`, ownership, lifetimes, structs).
2. **Chapter 2** — The four core Rust patterns used throughout the book's web architecture:
   - Verifying behavior with **traits**
   - Metaprogramming & message routing with **declarative macros (`macro_rules!`)**
   - Configuring handler functions with **traits + generics**
   - Enforcing **compile-time struct state** (the Typestate pattern)

---

## High-Level Concepts

| Concept | Purpose in This Book | Where You'll Use It |
| :--- | :--- | :--- |
| **Ownership & Borrowing** | Zero-cost memory safety across request handlers | Passing request payloads, DB handles, and state |
| **Traits** | Defining shared contracts for handlers, DB handles, and auth | Decoupling nanoservices from storage/framework details |
| **`macro_rules!` Macros** | Reducing boilerplate when registering routes/contracts | Message/contract dispatchers & handler registration |
| **Typestate Pattern** | Encoding state transitions in the type system | Ensuring valid struct states at compile time (e.g., auth/task state) |

---

## Part 1: Chapter 1 — Quick Rust Refresher

Since you already know Rust from Z2P, here are the only points worth keeping top of mind from Chapter 1:

### 1.1 Strings: `&str` vs `String`
- **`&str`**: Immutable borrowed string slice (stack pointer + length). Prefer for function parameters when you don't need ownership.
- **`String`**: Heap-allocated, growable, owned UTF-8 buffer. Prefer in structs that outlive a single scope (e.g., DTOs, domain models).

### 1.2 Collections & Error Handling
- **Arrays (`[T; N]`)** vs **Vectors (`Vec<T>`)**: Fixed-size stack vs growable heap.
- **`HashMap<K, V>`**: Used early in the book for in-memory key-value stores (e.g., JSON/task maps before PostgreSQL).
- **`Result<T, E>` & `Option<T>`**: Standard error propagation with `?`, `match`, and `unwrap_or_else`.

### 1.3 Ownership, Borrowing & Lifetimes
- **Move semantics** by default; `Copy` for primitives (`i32`, `bool`, etc.).
- **Borrowing rules**: Either multiple `&T` (immutable) **or** one `&mut T` (mutable) at a time.
- **Lifetimes (`'a`)**: Mostly elided in modern Rust, but appear when structs hold references (e.g., `struct View<'a> { name: &'a str }`).

### 1.4 Structs & `impl` Blocks
- Data + behavior separation: fields in `struct`, methods in `impl`.
- Associated functions (`Self::new(...)`) vs methods (`&self`, `&mut self`, `self`).

---

## Part 2: Chapter 2 — Useful Rust Patterns for Web Programming

Chapter 2 introduces the architectural building blocks Maxwell uses to avoid framework lock-in and runtime bugs.

### 2.1 Verifying with Traits
Traits define a **shared contract** so different types can be used interchangeably in generic functions or trait objects.

```rust
pub trait CanDelete {
    fn delete(&self, id: i32) -> Result<(), String>;
}

pub struct PostgresHandle;

impl CanDelete for PostgresHandle {
    fn delete(&self, id: i32) -> Result<(), String> {
        println!("Deleting record {id} from Postgres");
        Ok(())
    }
}

pub fn remove_item<T: CanDelete>(db: &T, id: i32) -> Result<(), String> {
    db.delete(id)
}
```

**Why it matters:** Nanoservices and DALs (Data Access Layers) rely on traits so you can swap a JSON file store for PostgreSQL—or a mock in unit tests—without changing business logic.

---

### 2.2 Metaprogramming with Declarative Macros (`macro_rules!`)
Declarative macros generate repetitive code at compile time by matching token patterns.

```rust
macro_rules! register_contract {
    ($($name:ident => $handler:expr),* $(,)?) => {
        pub fn dispatch(action: &str) {
            match action {
                $(
                    stringify!($name) => $handler(),
                )*
                _ => println!("Unknown action: {action}"),
            }
        }
    };
}

fn create_task() { println!("Creating task..."); }
fn delete_task() { println!("Deleting task..."); }

register_contract!(
    create => create_task,
    delete => delete_task,
);
```

**Why it matters:** In Chapters 3–6, macros are used to wire up message/contract handlers cleanly without writing massive `match` blocks by hand.

---

### 2.3 Configuring Functions with Traits
Combining **traits** with **generics** lets you pass different database handles or configurations into handler functions while keeping everything statically typed.

```rust
pub trait DbHandle {
    fn save(&self, item: &str) -> Result<(), String>;
}

pub fn handle_create<DB: DbHandle>(db: &DB, item: &str) -> Result<(), String> {
    // Business logic stays independent of the concrete DB implementation
    db.save(item)
}
```

**Why it matters:** This is the foundation for the book's **layered service** approach—handlers accept generic trait bounds rather than concrete `PgPool` or file-handle types.

---

### 2.4 Checking Struct State at Compile Time (Typestate Pattern)
Instead of storing a `status: String` or `is_authenticated: bool` and checking it at runtime, you encode the state as a **zero-sized marker type** in a generic parameter.

```rust
use std::marker::PhantomData;

// Zero-sized state markers
pub struct Pending;
pub struct Done;

pub struct Task<State> {
    pub title: String,
    _state: PhantomData<State>,
}

impl Task<Pending> {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            _state: PhantomData,
        }
    }

    // Consumes Task<Pending> and returns Task<Done>
    pub fn complete(self) -> Task<Done> {
        Task {
            title: self.title,
            _state: PhantomData,
        }
    }
}

impl Task<Done> {
    pub fn archive(&self) {
        println!("Archiving completed task: {}", self.title);
    }
}
```

**Why it matters:** Calling `task.archive()` on a `Task<Pending>` is a **compile-time error**, not a runtime bug. You'll see this pattern used for task states, auth states, and request lifecycles.

---

## Next Step
You're ready for **Chapter 3: Designing Your Web Application in Rust**, where we initialize the Cargo workspace and build the To-Do nanoservices + JSON Data Access Layer.
