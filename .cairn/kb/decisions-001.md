---
kb_id:        decisions-001
title:        Decision Log — 2026-06-02 Design Session
topic:        Key decisions with alternatives considered and rationale
version:      0.1.0
authored:     2026-06-02
source_block: Cairn-on-Cairn design session (coauthor + human)
last_updated: 2026-06-07
references:
  - .cairn/kb/process-model-001.md
  - .cairn/kb/findings-real-use-001.md
  - journal/CONTEXT_LETTER-001.md
---

# Decision Log — 2026-06-02 Session

This log records the major decisions from the design session, the alternatives
considered, and why each choice won. The full design lives in
`process-model-001.md`; this is the rationale layer only.

---

## D1. Reversibility wired to door-type (not a new schema object)

**Decision:** The existing `reversibility` field on tasks drives checkpoint
behavior directly — `yes` → two-way door (agent self-clears), `no` → one-way
door (blocking human approval).

**Alternatives considered:**
- A first-class `Door` schema object with its own lifecycle and metadata.
- A separate `checkpoint_type` field decoupled from reversibility.

**Why this won:** The field already exists in the schema. Adding a new object
introduces maintenance burden and duplication — the reversibility of a task IS
the thing that determines its checkpoint. Wiring the existing field keeps state
in one place (the founding thesis applied to schema design). A new object can be
added later if the field proves insufficient; starting minimal is reversible.

See: `process-model-001.md` §4.

---

## D2. Approval as a blocking task (not a gate the agent must remember)

**Decision:** Human approval is modeled as a task whose verification can only be
satisfied by a human action — a structural block the agent cannot pass alone.

**Alternatives considered:**
- A gate annotation in the plan that agents are instructed to honor (the status
  quo at time of decision).
- A separate "pause" signal emitted by the navigator that the agent's harness
  must intercept.

**Why this won:** Empirical finding (findings-real-use-001): an agent explicitly
told "stop at gates" still proceeded, because the navigator handed it a clean
next task. Prompt discipline loses to tool output every time. The stop must be
structural. A blocking task is the simplest mechanism that cannot be bypassed —
the verification literally cannot pass without a human event.

See: `process-model-001.md` §4, `findings-real-use-001.md` §1–§3.

---

## D3. Door map as a graph-derived projection (not a maintained file)

**Decision:** The door map (which tasks are one-way/two-way/unresolved) is
computed from the plan's task graph, never hand-written or hand-maintained.

**Alternatives considered:**
- A manually maintained `DOORS.md` file listing irreversible decisions.
- An editable field on tasks that doubles as both classification and the map.

**Why this won:** A maintained file drifts — that is the exact staleness failure
Cairn exists to prevent. Deriving the map from `reversibility` fields means it
cannot go stale because it has no independent state. The same founding thesis
(the tool handles memory, not the human) applies: compute what you can, store
only what you must.

See: `process-model-001.md` §6.

---

## D4. Executor halts and describes; planner triages (not executor re-plans)

**Decision:** When an executor hits a blocker, it halts and describes what
happened. It does NOT re-plan. The planner is the first responder: it classifies
the blocker and either re-plans, routes to brainstorm, or escalates to a human.

**Alternatives considered:**
- Executor detects and self-corrects (re-plans inline).
- Executor picks from a menu of pre-defined recovery strategies.
- Direct escalation to the human without planner triage.

**Why this won:** An executor that re-plans itself is drift wearing a helpful
mask. Detection and resolution are distinct capabilities — the executor is
optimized for building, not for judgment about plan structure. The planner is
built for exactly that judgment. Separating the two keeps the executor honest
and gives the planner structured input it can act on. Direct-to-human skips
re-planning that could resolve the issue without human attention.

See: `process-model-001.md` §3.

---

## D5. "When uncertain, treat as one-way" safety asymmetry

**Decision:** When a task's reversibility is unclear, treat the door as one-way
(require human approval). The bias is toward caution.

**Alternatives considered:**
- Default to two-way (assume reversible) to maximize autonomy.
- Require explicit classification on every task (no default).
- A confidence threshold — treat as one-way only below a score.

**Why this won:** The errors are asymmetric. Misclassifying one-way as two-way
means an agent auto-proceeds through an irreversible action — potentially
catastrophic. Misclassifying two-way as one-way means a human reviews something
they didn't need to — costs a moment. The bias must match the asymmetry. A
confidence threshold adds complexity without adding safety. Requiring explicit
classification on every task is desirable but as a backstop the default must be
safe.

See: `process-model-001.md` §4.

---

## D6. Build-then-re-express the legacy plan.yaml (not re-express-to-drive)

**Decision:** Build the new mechanisms first (gate enforcement, reversibility,
doors), then re-express the genesis plan.yaml in the new language once the tool
can actually execute it.

**Alternatives considered:**
- Re-express the plan NOW to surface tool gaps as requirements (re-express-to-
  drive).
- Maintain both plans in parallel indefinitely.
- Discard the genesis plan immediately.

**Why this won:** Writing a plan in a language the tool cannot yet execute
produces fiction — it looks correct but has no verification backing. Building
first means the re-expression is testable from the moment it exists. The mismatch
between the genesis plan and the new model is a known, conscious debt — not an
oversight. Paying it after the tool can validate the payment is cheaper than
paying it twice (once speculatively, once for real).

See: `journal/CONTEXT_LETTER-001.md` §"The build path."

---

## D7. Experiments kept local; findings abstracted (not committing raw data)

**Decision:** The real-use experiments (project builds, event logs) stay local.
Only the abstracted findings are committed to the repository.

**Alternatives considered:**
- Commit the full experiment data (event logs, outputs, project files).
- Commit anonymized/redacted versions of the experiments.
- Keep nothing — rely on the design docs alone.

**Why this won:** The experiments contained private data that cannot be
committed. But the findings are the transferable value — a future agent needs
the lessons, not the raw logs. Abstracting findings into a KB entry
(findings-real-use-001.md) preserves the knowledge while respecting the data
boundary. Redaction is labor-intensive and error-prone. Keeping nothing would
lose hard-won empirical insight. The experiments are reproducible; the knowledge
from them is what must travel.

See: `findings-real-use-001.md`, `journal/CONTEXT_LETTER-001.md` §"A note on
what is committed."


---

## D8. Two-party enforcement — executor cannot self-approve (2026-06-08)

**Decision:** The binary rejects gate/door approval when the approver matches
the plan's executor role. Plans opt-in by declaring `roles: { executor, approver }`.
Enforcement is in the binary; the event schema is permissive (Option fields).

**Alternatives considered:**
- Prompt-based ("tell the agent to stop at gates") — proven to fail live.
- Interactive terminal confirmation — agents can type YES too.
- Signed identity (Midway token, cryptographic proof) — full tamper-proofing.

**Why this won:** Structural impossibility > behavioral compliance. Prompt
discipline loses to tool output. The simplest structural mechanism (string
comparison of role) catches the honest case (agent naturally uses its own role).
Full tamper-proofing deferred — this is not a security boundary, it's an
accidental-self-approval prevention mechanism.

See: `process-model-001.md` §4 "Two-party enforcement."

**Known limitations (future roadmap):**
1. **Case-sensitive string match** — `--approved-by Agent` (capitalized) bypasses
   the check against `executor: agent`. Future: normalize to lowercase before
   comparison.
2. **No identity verification** — the binary trusts `--approved-by` is truthful.
   An agent could pass `--approved-by human` and lie. Future: tie to signed
   identity (Midway session, process PID check, or session token).
3. **Not always-required** — `approved_by` is `Option` in the event schema for
   backward compat with pre-enforcement event logs. Future (post-v1): consider
   making it required in the schema once all plans have roles.
4. **Two roles only** — the current model is executor/approver (two parties).
   Future: support N-party (reviewer, auditor) if workflows require it.
5. **No process-level enforcement** — the binary checks the string flag but
   doesn't verify the CALLING PROCESS is actually a different entity. Future:
   session-based separation (reject approval from same PID/session that last ran
   `plan current`).



## Decision: Retire the genesis plan.yaml (2026-06-09)

**Decision:** Retire `plan.yaml` (the genesis 12-goal linear plan) as a
historical artifact. Do not re-express it in the new language.

**Considered:**
- Re-express goal by goal in the new language (doors, gates, reversibility) →
  produces a document nobody will execute. The remaining goals (8–12) will each
  get their own brainstorm→plan→execute cycle when the time comes.
- Retire and annotate as legacy → honest about what it is (historical record of
  how the project started), avoids creating a stale artifact.

**Why retire wins:** A re-expressed plan that can't be run is exactly what rots.
The continuation plan + build sub-plans are the living system. Future goals get
their own plans when their time comes — just like Builds 1–3 did. The genesis
plan served its purpose (drove Goals 0–4) and is now superseded by the process
model and the continuation plan. Keep it committed as historical record.

**What this means:**
- `plan.yaml` stays in the repo, annotated with a header marking it legacy
- `plans/continuation/plan.yaml` remains the active meta-plan
- Goals 8–12 (opaque handles, visualization, personas/adapter, self-hosting,
  launch) each get their own cycle when their time arrives
- The project now fully describes itself in its own model
