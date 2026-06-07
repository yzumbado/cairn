---
kb_id:        current-gate-flow
title:        Current Gate and Verification Flow — Pre-Enforcement
topic:        How plan complete/current handle gates and verification today
version:      0.1.0
authored:     2026-06-07
source_block: gate-enforcement/T-1.1 (research)
---

# Current Gate and Verification Flow

Research for gate-enforcement build. Documents how things work TODAY,
before any changes.

## 1. How does `plan complete` decide the next task?

`PlanGraph::build()` in `crates/cairn-core/src/graph.rs` constructs a linear
graph from all tasks across all goals (sequential edges via `prev_node`). It
replays events to set task statuses. `current_task` is the first task in goal
order whose status ≠ `Complete`.

`run_complete()` in `crates/cairn-cli/src/commands/plan.rs`:
1. Gets `current_task` from the graph.
2. Runs the task's verification (Command, FileExists, or FileContains).
3. Appends `TaskVerified` event.
4. On pass: appends `TaskCompleted`. On fail: appends `TaskFailed` + exits 1.

The NEXT call to `plan current` then builds a fresh graph, finds the next
non-complete task, and presents it.

## 2. What happens at a gate? (CONFIRMED: nothing stops it)

Gates are defined in the `Goal` struct (`gates: Vec<Gate>`) but are NEVER
consulted by the navigator. Specifically:

- `PlanGraph::build()` does NOT look at `goal.gates` at all.
- `run_complete()` does NOT check whether a gate sits between the current task
  and the next.
- `run_current()` does NOT check for pending gates before presenting the next
  task.
- `GateApproved` events can be replayed (they're counted in metrics) but are
  never required for advancement.

**The gate is purely decorative.** An executor completing the last task in a
goal immediately gets the first task of the next goal, gate or no gate.

## 3. Where is TaskVerified written, and what does it capture?

Written in `run_complete()` (plan.rs, around line 194). Current payload:

```rust
EventPayload::TaskVerified {
    task_id: task_id.clone(),
    result: verification_result.clone(),  // Pass | Fail{diagnostic} | Error{error}
}
```

It captures ONLY the task_id and a pass/fail enum. It does NOT record:
- The command that was run
- The exit code
- Any output snippet

The `VerificationResult::Fail` variant includes a `diagnostic` string built
from the exit code + stderr, but this is ad hoc and only on failure.

## 4. Exact change points

### (a) Gate enforcement

**Where to add the check:** Between task completion and next-task presentation.
Two options:

1. **In `run_current()`** (recommended): After determining `current_task`, check
   if the PREVIOUS goal had gates, and if the current task is the FIRST task of
   a new goal whose predecessor goal has an unapproved gate. If so, print the
   gate info and refuse to present the task.

2. **In `run_complete()`**: After `TaskCompleted`, check if the just-completed
   task was the LAST task in its goal, and if that goal has gates. If so, print
   the gate and stop. Problem: the task is already marked complete, so `current`
   would show the next task anyway.

**Best approach:** Check in `run_current()`. When the current task is the first
task of a goal, and the previous goal has gates that lack matching
`GateApproved` events in the log, display the gate and refuse to present the
task. This means `plan complete` on the last task of a goal succeeds, but the
next `plan current` blocks at the gate.

**New command `approve-gate`:** Add to `PlanCommands` enum. It:
1. Validates the gate_id exists and is the currently-blocking gate.
2. Appends `GateApproved { gate_id }` to the event log.
3. Prints confirmation.

**Gate lookup:** Need to find which goal a gate belongs to. Gates live on
`Goal.gates`. The blocking gate is the first unapproved gate on the goal
that precedes the current task's goal.

### (b) Verification detail logging

**Where to change:** `events.rs` — extend `TaskVerified` (or
`VerificationResult`) with optional fields:
- `command: Option<String>`
- `exit_code: Option<i32>`
- `output_snippet: Option<String>`

Use `Option<T>` with `#[serde(default)]` for backward compatibility (old events
deserialize with `None`).

**Where to populate:** `run_complete()` in plan.rs — where the verification
command is run (~line 180). Capture stdout+stderr, cap it (e.g. first 500 +
last 500 chars), and include in the event payload.
