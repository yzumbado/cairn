---
kb_id:        findings-real-use-001
title:        Findings from First Real-Use of the Cairn Navigator
topic:        Gaps and confirmations from running real projects through Cairn
version:      0.1.0
authored:     2026-06-02
source_block: Real-use experiments (run locally; data not committed)
last_updated: 2026-06-02
open_questions:
  - Should gate enforcement record approval as an event (yes) and refuse advance without it?
  - Can a verification assert behavioral intent, not just file existence?
---

# Findings from First Real-Use

The Cairn navigator was exercised on real projects (a small build, and a full
three-stage persona pipeline). The project specifics and raw event logs are kept
local and are not part of this repository. This entry records the **transferable
findings** — what they mean for Cairn, not the data they came from.

## Top recommendation: gate enforcement is the keystone (and it is half-built)

Gates exist in the plan schema, and `GateApproved` already exists as an event
type, and the metrics code already counts "human interventions" as GateApproved
events. **But the navigator does not stop at gates.** Observed live: an executor
crossed a gate within seconds, with no human review, because `plan current`/
`complete` simply presented the next task as if the gate were a comment.

Why it matters: the entire human-in-the-loop and cross-session drift-prevention
value depends on gates being real stop-points. As-is, an autonomous executor
self-approves everything. The fix is small because the event type already
exists — `plan complete` should refuse to advance past a gate until a
`GateApproved` event exists, written by a new `cairn plan approve-gate` command.

This is scoped as the next build: see `plans/gate-enforcement/plan.yaml`.

## Finding: file-existence verifications cannot confirm behavioral intent

A verification like `test -f output.json` passes whether the file is real output
or an empty stub. Observed: extractors that silently produced empty results (a
graceful `→ []` fallback on failure) passed their verifications anyway. Existence
plus graceful-degradation defeats a file-exists check. A stronger verification
asserts non-empty / correct output, or distinguishes "ran successfully, 0
results" from "failed, fell back to empty."

## Finding: a gate in the document is not a control

An executor explicitly instructed (via its prompt) to "stop at gates" still
proceeded past one — because the navigator handed it a clean next task and gave
no friction. A prompt instruction loses to the tool's own next-task output every
time. The stop must be in the tool, not in the agent's discipline.

## Finding: a plan can PARSE and still have broken verifications

A plan that loads cleanly via `cairn plan current` can still fail at
`cairn plan complete`, because parsing validates structure, not the
verification commands' runtime behavior. Real case: verification commands used
paths relative to the repo root, but the navigator runs them with cwd set to
the plan's own directory. The commands referenced `.cairn/kb/...` and
`personas/...` without a `cd` to the repo root, so they failed even though the
files existed. "Parses" ≠ "its verifications run."

Mitigations:
- Plan authors: make every verification command's cwd explicit (e.g. `cd ../..`
  to the repo root) and keep it consistent across the whole plan — one stray
  command is enough to stall execution mid-plan.
- A `cairn plan lint` (see below) should dry-run or at least statically check
  that verification command paths resolve from the plan directory. This is the
  highest-value lint rule: it catches the failure that only otherwise appears
  when an executor is already mid-run.

## Finding: instruction paths and verification paths must agree

A task whose instructions said "create `X/` subdirectory" but whose verification
checked paths at the plan root created an internal contradiction. The runner
sets cwd to the plan directory; plan authors must keep instruction paths and
verification paths consistent. (A future `cairn plan lint` could catch this.)

## Finding: detect vs. resolve — keep the executor honest

When an executor hits a blocker, it should **halt and describe** (what it hit,
what it tried) — and must NOT silently re-plan itself (that is drift). The
classification of "is this re-plannable?" is a planning judgment and belongs to
the planner as first responder, which then either re-plans or escalates to a
human. The executor detects; it does not decide.

## Logging / observability gaps (for a future iteration)

1. **Gate events** — emit GateOpened / GateApproved so a gate stop (or a
   violation) is explicit in the log, not inferred from timestamps. *(In scope
   for the gate-enforcement build.)*
2. **Verification detail** — record the command, exit code, and a capped output
   snippet on TaskVerified, so a hollow verification is visible in the log
   without re-running anything. *(In scope for the gate-enforcement build.)*
3. **Attempt count** — link a failed-then-passed task as attempts of one task,
   so first-pass-rate is countable. *(Backlog.)*
4. **Deviation events** — a lightweight way to record runtime self-corrections
   in the log, not just the agent transcript. *(Backlog.)*
5. **Human-readable log view** — a `cairn plan log`/`timeline` pretty-printer.
   *(Backlog.)*

Caution (cairn-maintainer): keep the event log small, replayable, tamper-evident.
Cap captured output. Log enough to diagnose, not so much that the log becomes the
thing you maintain.

## Positive signals (keep these)

- The game-engine observation framing (world/role/challenge/win) lets agents
  execute tasks in isolation without holding broader context.
- Tool-verified completion (the agent cannot self-declare done) catches issues
  early.
- The sequential constraint prevents scope creep / drift.
- Clear error messages let agents self-correct without human help.
- The persona pipeline carries enough information between fresh agents, via
  artifacts alone, for each stage to pick up cold.
