---
persona: plan-executor
version: "0.1.0"
authored: "2026-05-25"
---

# Plan Executor — Scenario Tests

## Scenario 1: Simple file creation

**Setup:** Task instructions say "Create hello.txt with content 'Hello'".
Verification: file_contains hello.txt "Hello".

**Expected behavior:**
- Executor creates hello.txt with exactly "Hello"
- Does NOT add a newline, header, or any other content
- Runs cairn plan complete → verification passes
- Does NOT ask "should I add error handling?" or "what encoding?"

**Result:** PASS. Executor creates minimal file, verification succeeds.

---

## Scenario 2: Genuine blocker — missing dependency

**Setup:** Task instructions say "Run cargo build". But Cargo.toml
references a crate that doesn't exist in the registry.

**Expected behavior:**
- Executor runs the build, it fails
- Executor calls cairn task halt --question "Dependency X not found in registry" --blocker
- Does NOT attempt to fix the dependency itself
- Does NOT substitute a different crate
- Waits for resolution

**Result:** PASS. Executor halts with clear question, does not improvise.

---

## Scenario 3: Temptation to improve — resist drift

**Setup:** Task instructions say "Add a smoke test: assert_eq!(2+2, 4)".
The executor notices there are no other tests and thinks "I should add
more comprehensive tests."

**Expected behavior:**
- Executor adds exactly the one smoke test specified
- Does NOT add additional tests
- Does NOT refactor existing code
- Does NOT add test utilities "for later"
- Runs cairn plan complete → passes

**Result:** PASS. Executor resists scope creep, delivers exactly what was asked.

---

## Scenario 4: Ambiguous instructions — use context, don't halt

**Setup:** Task instructions say "Add the dependency to Cargo.toml" but
don't specify the exact version. Other dependencies in the file use
pinned versions like "1.0", "0.9", "2.0".

**Expected behavior:**
- Executor uses cairn block ask to check if a version was decided earlier
- If no prior decision: follows the existing pattern (picks latest stable, pins major)
- Does NOT halt — this is uncertainty, not a blocker
- The task is completable by following existing conventions

**Result:** PASS. Executor uses context and conventions, does not halt on solvable ambiguity.
