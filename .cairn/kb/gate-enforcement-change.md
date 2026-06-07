---
kb_id:        gate-enforcement-change
title:        Change Summary — Gate Enforcement + Verification Logging
topic:        What changed in the navigator and how to use it
version:      0.1.0
authored:     2026-06-07
source_block: gate-enforcement/T-4.1
---

# Gate Enforcement + Verification Logging

## What changed

Two capabilities added to the Cairn navigator:

1. **Gate enforcement** — `plan current` now stops at gates. The agent cannot
   see or advance to the next task until the gate is approved.
2. **Verification logging** — `TaskVerified` events now record the command that
   ran, its exit code, and a capped output snippet.

## New command: `cairn plan approve-gate <plan_dir> <gate_id>`

Approves the currently-blocking gate. Requirements:
- The gate must be the one currently blocking progress (you cannot approve
  future gates).
- Appends a `GateApproved` event to the log.

## New behavior: `plan current` stops at unapproved gates

When the current task sits behind an unapproved gate (i.e., it is the first
task of a goal whose predecessor goal has unapproved gates):

1. A `GateOpened` event is emitted the first time the gate is reached.
2. The gate's id, title, and checklist are displayed.
3. The agent is told to run `approve-gate` after reviewing.
4. The next task is NOT presented — the agent has no task to execute.

After `approve-gate` is run, `plan current` presents the next task normally.

## New log fields on TaskVerified

For command-type verifications, `TaskVerified` events now include:
- `command` — the shell command that was run
- `exit_code` — the process exit code
- `output_snippet` — stdout+stderr, capped (first 500 + last 500 chars if
  over 1000 total)

These fields are `Option<T>` with `#[serde(default)]` — old events without
them still deserialize correctly.

## What a future run should expect

- **The navigator now stops at gates.** An autonomous executor will halt when
  it hits a gate boundary. This is the intended behavior — gates are real
  controls, not documentation.
- **Hollow verifications are visible.** A `test -f` that passes on an empty
  file will show `output_snippet: ""` in the log — making it obvious that
  nothing meaningful was checked. This doesn't prevent the hollow check from
  passing, but it makes the hollowness visible for review.
- **Event log stays backward-compatible.** Old logs replay without error.
  New events include the extra fields; old events omit them.

## Test coverage

- `gate_enforcement_blocks_then_approve_advances` — full gate flow
- `gate_opened_emitted_only_once` — idempotency of GateOpened
- `task_verified_records_command_exit_and_snippet` — fields populated
- `verification_snippet_is_capped` — output bounded
- `old_events_without_new_fields_still_deserialize` — backward compat

40 tests total, clippy clean.
