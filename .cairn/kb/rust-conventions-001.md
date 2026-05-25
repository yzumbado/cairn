---
kb_id: rust-conventions-001
title: "Cairn Rust Conventions"
topic: "Coding conventions beyond clippy and rustfmt"
version: "0.1.0"
authored: "2026-05-25"
---

# Cairn Rust Conventions

Conventions that clippy and rustfmt do not enforce.

## Error handling

- `anyhow::Result` in CLI code (cairn-cli). Context via `.context()`.
- `thiserror` for typed errors in library code (cairn-core).
- Never use `unwrap()` or `expect()` in non-test code — use `?` with `context()`.

## Miette diagnostics

- All user-facing errors use `miette::Diagnostic`.
- Provide source spans and help text.
- "An error occurred" is not a diagnostic.

## Event payloads

- All `EventPayload` variants must derive `Serialize` + `Deserialize`.
- No payload field may be unserializable.

## Module boundaries

- Domain types in cairn-core.
- CLI parsing in cairn-cli.
- External integrations in cairn-adapters.
- No domain logic in `cairn-cli/src/main.rs`.

## Test patterns

- Unit tests in the same file (`#[cfg(test)]`).
- Integration tests in `crates/<name>/tests/`.
- CLI tests use `assert_cmd`.
- Property tests use `proptest`.
- Temp dirs use `tempfile`.

## YAML plan files

- Serde field names match plan.yaml keys exactly.
- Use `#[serde(rename_all = "snake_case")]` at struct level.
