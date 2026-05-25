---
kb_id: code-review-001
title: "Post-G3a Manual Code Review"
topic: "Code quality review: code vs plan vs Cairn north star"
version: "0.1.0"
authored: "2026-05-25"
source_block: "GATE-G3a (human-initiated review)"
---

# Post-G3a Manual Code Review

Conducted 2026-05-25 between human reviewer and executing agent after
GATE-G3a approval. Purpose: deep review of current code against the plan
and Cairn's design intent before proceeding to G3b.

---

## Critical issues (fix before G3b)

### 1. Fake UUID — event_id is a timestamp, not unique

**File:** `cairn-core/src/event_log.rs` fn `uuid_v4()`
**Problem:** Uses nanosecond timestamp formatted as hex. Two events in the
same nanosecond get the same ID. Breaks event uniqueness guarantee.
**Fix:** Use a real UUID v4 (add `uuid` crate) or combine timestamp + random bytes.

### 2. `expect()` in non-test code — violates rust-conventions-001

**File:** `cairn-core/src/events.rs` `Event::hash()`
**Problem:** `serde_json::to_string(self).expect(...)` panics on failure.
**Fix:** Make infallible by construction (all fields are serializable by
derive) and document why, or return Result.

### 3. `--result` flag is misleading

**File:** `cairn-cli/src/commands/plan.rs` `run_complete()`
**Problem:** The `--result` parameter is accepted but ignored. Tool always
runs verification regardless. Suggests user can override tool judgment.
**Fix:** Remove the flag. For `type: manual` verifications (added later),
introduce a `--manual-pass` flag with explicit semantics.

### 4. No TaskStarted event emitted

**File:** `cairn-cli/src/commands/plan.rs`
**Problem:** Event log jumps from PlanInitialized to TaskVerified/TaskCompleted.
No record of when a task began. Loses duration data needed by METRICS.md.
**Fix:** Emit TaskStarted in `run_current` when presenting a task for the
first time (status transitions from Pending to InProgress).

---

## Medium issues (fix during G3b or note for Goal 5)

### 5. Double replay on first run

`run_current` appends PlanInitialized then replays again. Should keep the
event in memory to avoid O(2n) on first invocation.

### 6. Failed task retry behavior untested

If verification fails, current_task still points to the failed task. This
is probably correct (retry semantics) but needs an explicit test.

### 7. Full Task clones in graph nodes

PlanGraph stores full Task structs (including instruction strings) in every
node. For 100-task plans this wastes memory. Should store task_id only and
reference the Plan for content. Defer to Goal 5 (performance concern at scale).

### 8. No Manual verification type

Plans using `type: manual` will fail to parse. Known gap from T-2.6.
G4 translation must avoid manual verifications or add the type first.

---

## Low issues (cleanup)

### 9. Debug format for verification output

`println!("{:?}", v)` outputs Rust debug format. Should have user-friendly
Display impl.

### 10. `std::process::exit(1)` bypasses drop handlers

Should return an error that main() converts to exit code.

---

## Decision

**Chose:** Fix critical issues 1-4 now, before starting G3b.
Medium issues 5-6 fix during G3b. Issues 7-8 defer to Goal 5.
Low issues 9-10 fix opportunistically.

**Rationale:** Critical issues violate Cairn's own conventions or lose
data needed for the hypothesis test. Fixing them now prevents compounding
the problem across G3b's larger codebase.

---

## Process note

This review was human-initiated at GATE-G3a. The plan does not have a
formal review task between G3a and G3b — this is an ad-hoc quality gate.
The plan's VERIFY-3.9 (BUG-SCAN) at end of G3b would have caught these,
but catching them earlier is better.

Recommendation: future plans should include a lightweight code review
task after each BUILD-heavy goal, not just at the end.
