# P2: JSON Schema Validator

Build a Rust library that validates JSON values against a subset of JSON Schema.

## Requirements

- Supported keywords: type, required, properties, minLength, maxLength, minimum, maximum
- Supported types: string, number, integer, boolean, object, array, null
- Input: a JSON schema (as serde_json::Value) + a JSON document (as serde_json::Value)
- Output: Result<(), Vec<ValidationError>> where each error has path + message
- Nested object validation (properties within properties)
- Array items not required (out of scope)

## Verification

- `cargo build` passes
- `cargo test` passes (at least 10 tests covering each keyword + edge cases)
- Edge cases: empty schema validates anything, missing required field, wrong type, boundary values

## Scope constraints

- Library only, no CLI
- No $ref, no allOf/anyOf/oneOf, no pattern, no enum
- No external dependencies beyond serde_json
