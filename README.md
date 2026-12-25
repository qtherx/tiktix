# nanors

A Rust workspace exploring **nanoservice architecture** and **multi-framework web development**, built while studying _Rust Web Programming (3rd Edition, 2026)_ by Maxwell Flitton.

## Objectives

- **Nanoservice Architecture:** Structure services into decoupled layers (`data`, `core`, `api`, `shared`) inside a single Cargo workspace.
- **Multi-Framework Exposure:** Experiment with **Actix-web**, **Axum**, **Hyper**, and **Rocket** to understand their trade-offs.
- **Pragmatic Engineering:** Combine the book's architecture with production habits from _Zero to Production in Rust_ (`thiserror`/`anyhow`, "parse, don't validate" newtypes, `tracing`).
- **Systems & Networking:** Dive into inter-service communication, WebAssembly, and low-level/distributed networking.

## Tools & Environment

- **Toolchain:** Rust via Nix Flake ([`flake.nix`](flake.nix)) + `direnv` ([`.envrc`](.envrc))
- **Quality Gates:** [`pre-commit`](.pre-commit-config.yaml) running `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo audit`
- **Guides:** Chapter-by-chapter peer-programming notes in [`docs/`](docs/)

## Quick Start

```bash
# Enter Nix devShell (if using direnv)
direnv allow

# Run all workspace tests
cargo test --workspace

# Run a specific crate
cargo run -p <crate-name>
```
