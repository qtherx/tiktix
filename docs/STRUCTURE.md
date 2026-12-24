# Final Initial Workspace Plan

This plan organizes **tiktix** by top-level application (`todo-backend/`, `todo-frontend/`, `experiments/`) while keeping **Maxwell Flitton's nanoservice architecture** and **Zero to Production in Rust** conventions.

## Directory Layout

```text
tiktix/
├── Cargo.toml                     # Root workspace manifest
├── docs/                          # Notes, chapter guides, and plans
├── todo-backend/
│   ├── server/                    # (Book: `ingress`) Main binary: router, config, telemetry
│   ├── shared/                    # (Book: `glue`) Shared errors, traits, and contracts
│   ├── core/                      # To-Do nanoservice
│   │   ├── domain/                # (Book: `to_do/core`) Models & business logic
│   │   ├── data/                  # (Book: `to_do/dal`) Persistence (JSON -> Postgres)
│   │   └── api/                   # (Book: `to_do/networking`) HTTP routes & extractors
│   └── auth/                      # Auth nanoservice (added in later chapters)
│       ├── domain/
│       ├── data/
│       └── api/
├── todo-frontend/                 # Embedded/served Rust frontend crate(s)
└── experiments/                   # Standalone mini-apps (TCP server, etc.)
    └── tcp-server/
```

## Key Decisions

- **Where is `ingress`?** `todo-backend/server/` **is** `ingress`—it's the main binary that wires `core/api`, `auth/api`, configuration, and telemetry together.
- **Naming:** `domain` / `data` / `api` per nanoservice is clean, self-explanatory, and avoids `glue` and `dal`.
- **Cargo Workspace:** All crates live in one root `Cargo.toml` using nested glob/explicit `members` (e.g., `"todo-backend/server"`, `"todo-backend/shared"`, `"todo-backend/core/*"`, `"todo-backend/auth/*"`, `"todo-frontend"`, `"experiments/*"`).
- **Start small:** Only create `todo-backend/server`, `todo-backend/shared`, and `todo-backend/core/{domain,data,api}` when starting Chapter 3; add `auth/`, `todo-frontend/`, and `experiments/` as you reach those chapters.
