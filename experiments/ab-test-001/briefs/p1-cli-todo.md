# P1: CLI Todo App

Build a Rust CLI todo application. Single binary, no external services.

## Requirements

- Commands: add, list, complete, delete
- Persistence: JSON file in current directory (todos.json)
- Each todo has: id (auto-increment), text, completed (bool), created_at
- `add "Buy milk"` → adds todo, prints confirmation
- `list` → prints all todos with status (✓ or ○)
- `complete <id>` → marks todo as done
- `delete <id>` → removes todo
- Error handling: clear messages for invalid IDs, missing file (create on first use)

## Verification

- `cargo build` passes
- `cargo test` passes (at least 5 tests covering add/list/complete/delete/persistence)
- Manual: add 3 todos, complete 1, delete 1, list shows correct state

## Scope constraints

- No TUI, no colors, no fancy formatting
- No database, no network
- No config file — just the JSON store
- Single-user, no concurrency
