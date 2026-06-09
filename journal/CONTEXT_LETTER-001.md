# Context Letter 001 — for the next session

**Date:** 2026-06-02
**From:** Yoel + a coauthor agent (design + first real-use session)
**To:** whoever picks up Cairn next — possibly on a different machine, with no
memory of this work. Read this after the README and before touching `plan.yaml`.

This letter is the Cairn-native handoff. It is committed to the repo on purpose:
it must travel with a clone, because the work it describes does not live anywhere
else a fresh agent can see.

---

## ⏱️ LIVE PROGRESS — read this first (updated 2026-06-09)

The continuation plan (`plans/continuation/`) is **COMPLETE**. All six goals
delivered. Run `cairn plan current plans/continuation/` to confirm — it should
say "Plan complete."

- **G1 — decision log** → ✅ DONE (`.cairn/kb/decisions-001.md`)
- **G2 — propagate design into personas** → ✅ DONE (4 personas)
- **G3 — gate enforcement build** → ✅ DONE. Gates enforce for real. Shipped
  in `plans/gate-enforcement/`.
- **G4 — reversibility → doors** → ✅ DONE. `reversibility:no` blocks at the
  task level. `cairn plan approve-door` releases. `cairn plan doors` shows the
  door map. Shipped in `plans/reversibility-doors/`.
- **G5 — staleness flagging** → ✅ DONE. `cairn plan stale` detects KB file
  changes. `plan current` warns automatically. Shipped in `plans/staleness/`.
- **G6 — re-express legacy plan** → ✅ DONE. Decision: retire genesis plan.yaml
  as historical artifact. The continuation + build plans are the living system.

**Additional capabilities shipped this session:**
- **Two-party gate enforcement** (`--approved-by` required, executor cannot
  self-approve)
- **Approval feedback** (`--feedback` flag on approve-gate/approve-door, shown
  in `plan current` output)
- **End-of-plan gate fix** (gates on the final goal now correctly block instead
  of silently passing)

**Test count:** 49 tests passing, clippy clean.

**What's next:** Goals 8–12 from the genesis plan (opaque handles, visualization,
personas/adapter, self-hosting, launch) each get their own brainstorm→plan→execute
cycle when the time comes. The genesis plan is retired; future work is driven by
new plans authored in the current model.

If `cairn plan current` and this list ever disagree, trust the tool (the event
log is the source of truth); this list is a human-readable convenience.

---

## TL;DR — what changed since the genesis plan

1. **The tool is built.** Goals 0 through the G3.5 infrastructure are done.
   `cargo test --workspace` passes (35 tests). If the README ever disagrees with
   that, trust `cargo test` and this letter.

2. **The first real-use / A/B exercise is DONE** — not pending. The genesis
   `plan.yaml` says "next task: run first A/B test." That status is **stale**.
   It was run on real projects. The data stayed local (it contained private
   information); the *findings* were abstracted into
   `.cairn/kb/findings-real-use-001.md`.

3. **There is a new governing design document:**
   `.cairn/kb/process-model-001.md`. It articulates the whole Cairn process
   (brainstorm → plan → execute as one ambiguity-reduction pipeline) and adds a
   reversibility/door model. **Where it differs from older guidance, it wins.**
   It extends `tpm-practices-001.md`.

4. **The current `plan.yaml` is from the "rigid era"** (fixed 12-goal linear
   sequence, gates that do not enforce). It does not match the new process
   model. **This is a conscious decision, not an oversight:** re-express it in
   the new language *after* the tool can execute that language, not before. Do
   not "fix" the mismatch unprompted.

---

## What the real-use exercise taught (full detail in findings-real-use-001.md)

- **Gate enforcement is the keystone, and it is half-built.** Gates exist in the
  schema and `GateApproved` exists as an event type, but the navigator does NOT
  stop at gates — an executor crossed one with no human review. The whole
  human-in-the-loop value depends on fixing this.
- **`test -f` verifications cannot confirm behavioral intent.** A file-exists
  check passes on empty/stub output. Verifications need to assert real results.
- **A gate in the document is not a control** — an agent told "stop at gates"
  still proceeded, because the navigator gave it a clean next task and no
  friction. The stop must live in the tool.
- **The personas work.** The plan-author found the real problem via a deliberate
  human redirect; the planner produced a strong, risk-ordered plan and defended
  its choices under questioning.

---

## The build path (decided this session)

The active plan for all of this is **`plans/continuation/plan.yaml`** — a Cairn
plan for carrying Cairn forward (Cairn planning its own continuation). Run it
with `cairn plan current plans/continuation/`. It references the design and
build plans rather than duplicating them. Its goals:

- **G1** — externalize this session's reasoning into `.cairn/kb/decisions-001.md`
  (closes the gap that the deliberation did not travel).
- **G2** — propagate the five design decisions from `process-model-001.md` into
  the personas (so a fresh agent holds the line on the new model).
- **G3** — Build 1: gate enforcement, via `plans/gate-enforcement/plan.yaml`.
- **G4** — Build 2: reversibility → door behavior (its own brainstorm→plan→build).
- **G5** — Build 3: staleness flagging (its own cycle).
- **G6** — re-express the legacy `plan.yaml` in the new language, once the tool
  can run it (build-then-re-express).

Build in thin, verifiable slices. Each new build is expressed in the new
process-model language from the start. The plan is a journey — it may branch as
building reveals new information; that is success, not failure.

Build details for reference:

1. **Build 1 — Gate enforcement + verification logging.** Plan is READY and
   reviewed at **`plans/gate-enforcement/plan.yaml`**. Adds
   `cairn plan approve-gate`,
   makes `plan complete` refuse to advance past an unapproved gate, and extends
   `TaskVerified` to log command + exit code + capped output snippet. This is
   the next thing to execute. Its human gates are entered under the
   **cairn-maintainer** role card. (Run it from the repo with
   `cairn plan current plans/gate-enforcement/` — the plan's verification
   commands `cd ../..` to the repo root and are path-portable.)
2. **Build 2 — Reversibility → door behavior.** Wire the existing `reversibility`
   field: `no` = one-way = blocking human-approval task; `yes` = two-way =
   agent self-clears. Fits Goal 5 schema work. Depends on Build 1.
3. **Build 3 — Staleness flagging (Goal 7).** Hash-change → "review these"
   automation. Highest day-to-day value. Bigger; needs richer schema.

Builds 2 and 3 each deserve their own brainstorm → plan → execute cycle. Do not
fold them together.

---

## The five new design decisions (live in process-model-001, NOT yet in personas)

These are decided but only written in the philosophy doc. They have NOT yet been
propagated into the persona role cards — doing that is part of the persona-patch
work, downstream of a human sign-off on `process-model-001.md`.

1. Reversibility → door-type → checkpoint behavior (wire the existing field).
2. Approval-as-a-blocking-task (not a gate the agent must remember to honor).
3. The door map as a graph-derived projection (never hand-maintained).
4. Executor-halt → planner-as-first-responder triage (executor detects, never
   re-plans itself; planner classifies and either re-plans or escalates).
5. The "when uncertain, treat as one-way" safety asymmetry.

---

## Persona roles for working on Cairn itself

**How to run the continuation plan:** start as the **plan-executor** for the
build/verify tasks; switch to the **cairn-maintainer** at the gates (the plan
marks each human gate "HUMAN (cairn-maintainer)"). "Carry the project forward"
is a multi-persona job — the executor does the work, the maintainer holds the
line at the checkpoints. Do not try to execute build tasks as the maintainer;
that is not its role.

- **cairn-maintainer** → DECIDE and GATE moments. Holds the line: does this serve
  "the tool handles memory," does it survive the cold-start test, is it scope
  creep? Enter human gates on Cairn's own build plans under this role.
- **plan-executor** → the BUILD/VERIFY tasks (write Rust, run tests).
- **planner** → structures the build plans.
- **plan-author** → re-brainstorm a fuzzy area when needed.

Use the maintainer at genuine architecture decisions and gates — not as ceremony
on every task (that would be the bloat it exists to prevent).

---

## Open questions carried forward

- Does a one-way door need a first-class schema object, or is `reversibility:no`
  + an approval task enough? (Lean: enough.)
- What minimum content must an approval task present so a human decides rather
  than rubber-stamps?
- Build-then-re-express vs. re-express-to-drive: do we let the build lead and
  migrate `plan.yaml` to the new language afterward (current lean), or write the
  new-language plan now to surface tool gaps as requirements?

---

## A note on what is committed and what is not

The real-use experiments (the actual project builds and their event logs) were
kept local — they contained private data and were not committed. Everything a
next session genuinely needs is in committed Cairn artifacts:
`process-model-001.md`, `findings-real-use-001.md`, this letter, and the
`plans/gate-enforcement/plan.yaml` build plan. The experiments are reproducible; the
knowledge from them is preserved here. If you need a worked example, run a fresh
one — do not assume the originals are present.

---

## Addendum (same session): continuation plan added

The active plan is now `plans/continuation/plan.yaml` (added after this letter's
first draft). It is a Cairn plan for carrying Cairn forward — G1 externalize the
reasoning into `.cairn/kb/decisions-001.md`, G2 propagate the design into the
personas, G3 run Build 1 (gate-enforcement), G4 reversibility→door, G5 staleness,
G6 re-express the genesis plan. Run `cairn plan current plans/continuation/`.
Gates are entered as the cairn-maintainer. The plan references its sources; it
does not duplicate them.
