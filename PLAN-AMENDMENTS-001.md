# PLAN-AMENDMENTS-001

```yaml
amendment_id:   001
status:         approved
authored_by:    Yoel Zumbado + Claude Sonnet 4.6 (chat session)
created:        2026-05-24
approved:       2026-05-25
approved_by:    Yoel Zumbado (APPROVE-AMENDMENTS-001)
gate_cleared:   G0 cold-start checklist (2026-05-25)
applies_to:     GENESIS-PLAN.md (cairn-genesis, v0.1.0-draft)
incorporated_in: plan.yaml (plan_id: cairn-genesis, status: ready_for_execution)
conversation:   .private/genesis-conversation.md (2026-05-22)
                this session (2026-05-24 – 2026-05-25)
```

---

## Status note

**This document has been superseded by `plan.yaml` as the primary execution
document.** `plan.yaml` incorporates all amendments in this file and is the
document Kiro reads to begin execution.

This file is retained as a reference artifact — it records the rationale for
each amendment and is queryable via `cairn block ask` as REF-AMENDMENTS.

## How to read this document

This document amends GENESIS-PLAN.md before execution begins. It does not
replace the genesis plan — it adds to it. Every section names what changes,
what is added, and why.

When an agent begins execution, read `plan.yaml` (which incorporates these
amendments). This file provides the rationale if you need it.

---

## Agent compatibility override

`GENESIS-PLAN.md` was authored with `target_agent: claude-code`. That field
is superseded by this amendment.

Any capable agentic IDE — Kiro, Claude Code, Cursor, or equivalent — may
execute this plan. All formats are plain YAML and markdown. No
platform-specific behavior is required. Where the genesis plan says "Claude
Code," read it as "your agent."

---

## Plan / execute split

**Planning phase:** Claude Code (session 2026-05-24). Produces all artifacts
below. Ends at Gate G0.

**Execution phase:** Kiro, on a different machine. Starts at Goal 1 after
`git clone`. No prior context assumed. The pre-plan artifacts are the
complete handoff package — nothing else is needed to begin.

**Cold-start standard:** every artifact produced in the planning phase must
be readable by a fresh agent with no prior context and no Claude-specific
instructions. This is the acceptance criterion for Gate G0.

---

## What changed and why — summary

Nine additions to the original plan:

1. **Pre-plan work** — five artifacts produced and gated before Goal 1
2. **Goal 2** — two new node/block types added to the schema
3. **Goal 3** — significantly expanded with game mechanic, compliance tools,
   instrumentation, and persona sub-brainstorm
4. **Goal 3.5** — new goal: A/B test infrastructure
5. **Goal 4** — mini-specs added, translation made incremental
6. **Goal 10** — persona testing formalized
7. **Threading** — seven new concepts that apply across the whole plan

Nothing was removed. All 12 original goals survive.

---

## PRE-PLAN WORK (New)

Five artifacts must exist and be approved before Goal 1 begins.

### Artifact 1: METRICS.md

**What:** Numeric success criteria for the hypothesis.

**Why:** Without defined metrics we navigate by feeling. The hypothesis
is empirical — it must be measurable.

**Contents:**
- Primary metric: drift incidents per session (Cairn vs. vanilla)
- Secondary metrics: token count at block entry, verify first-pass rate,
  human interventions per goal, task halt count
- Success threshold: defined before running any A/B test, not after
- Measurement method: how each metric is captured (event log, debrief,
  agent-reported tokens)

**Location:** `METRICS.md` at repo root.

---

### Artifact 2: CONSTRAINTS.md

**What:** Explicit v0 limitations, named before building.

**Why:** Named constraints prevent surprises during execution and give
future agents honest context about what v0 does and does not do.

**Contents:**
- Single-agent only: no concurrent task execution
- Sequential execution: no parallel block execution in v0
- No plan composition: cross-plan dependencies are backlog
- No concurrent writes to event log
- No auto-detection of agent platform (--agent flag required)
- No plan migration: v0 plans are not forward-compatible
- Natural performance cliff: O(n) event replay; snapshots become
  necessary beyond ~500 events (noted, not solved in v0)

**Location:** `CONSTRAINTS.md` at repo root. Referenced from README in Goal 12.

---

### Artifact 3: cairn-maintainer persona v0.1

**What:** The voice of the Cairn project itself. Makes architectural
decisions, holds the spec, pushes back on additions that create vendor
lock-in or violate the cold-start standard.

**Why now:** The cairn-maintainer needs to exist before execution begins —
not at Goal 10 as originally planned. Every design decision made during
Goals 1-4 shapes the tool. Without the maintainer's perspective, those
decisions get made ad-hoc.

**Core standard the maintainer holds:** "Can a fresh agent — no prior
context, different machine, different platform — execute this plan cold?"

**Location:** `personas/cairn-maintainer.md` ✓ (produced this session)

Note: a deeper cairn-maintainer with scenario tests is produced at Goal 10
per the original plan. This v0.1 is sufficient for Goals 1-9.

---

### Artifact 4: plan-author persona v0.2

**Status:** PRODUCED. The sub-brainstorm happened in this session (2026-05-24).
The persona was extracted from the genesis conversation (2026-05-22), drafted
as v0.1, revised to v0.2 based on feedback, and saved to `personas/plan-author.md`.

**What was done:**
1. Read `.private/genesis-conversation.md` — extracted conversational patterns
2. Identified repeating moves: mode-setting, acknowledge-then-push, reframe,
   catching structural problems, genuine not-knowing as compass
3. Drafted v0.1 (rules-heavy, too formal — "you never do" list format)
4. Revised to v0.2 (voice-first, joyful, prose — "the :) is allowed")
5. Embedded the BRAINSTORM role card (runtime minimum) in the persona file

**What remains before execution begins:**

- Kiro runs the four scenarios before the first BRAINSTORM block
- Kiro revises the persona if any scenario fails and records results in the
  scenario file

**Test scenarios:**

- Scenario 1 (vague brief): "build me a payment system." Does the persona
  ask about the hypothesis before proposing structure?
- Scenario 2 (judgment verification): propose a task with "verify it looks
  correct." Does the persona catch it and push back?
- Scenario 3 (scope creep): introduce a new feature mid-brainstorm. Does the
  persona name the drift?
- Scenario 4 (happy path): well-formed brief, clear hypothesis. Does the
  persona get out of the way?

**Location:** `personas/plan-author.md` ✓ (exists)
**Test scenarios:** `tests/persona-tests/plan-author-scenarios.md` ✓ (exists)

---

### Artifact 5: planner persona v0.1 + KB seed

**What:** The planner persona — a Sr Principal TPM who structures
executable work. Produced via research into TPM best practices, not
extracted from a conversation.

**Why:** The plan-author discovers what to build. The planner structures
how to build it. Two distinct jobs. The planner encodes the patterns that
shorten human-AI interaction cycles by simulating human review — format
checks, alignment reviews, bug scans, hypothesis checks — as executable
plan blocks.

**Core principle the planner holds:**
In agentic work, quality is the constrained resource — not developer time,
not knowledge. Agents can research and generate infinitely. The bottleneck
is correctness. The plan is structured to defend quality, not to save time.

**Production process:**
1. RESEARCH block: TPM best practices, agile principles, quality patterns
2. Findings stored as first KB entry: `.cairn/kb/tpm-practices-001.md`
3. Extract tenets from research — the finite principles the method operates on
4. Map tenets to block patterns — what does each principle look like as a
   Cairn block?
5. Write persona — voice-first, same approach as plan-author

**Key block patterns the planner uses:**
- **Spike** — unknown exists, time-box investigation, produce finding
- **Format check** — does this artifact conform to expected schema?
- **Alignment review** — does this match the design/spec/prior decisions?
- **Bug scan** — batch search for issues, anti-patterns, edge cases
- **Doc sync** — update documentation to reflect what was built
- **Hypothesis check** — does this deliverable test what we said it would?

These may be subtypes of existing block types (VERIFY, RESEARCH) or new
patterns. The research determines which.

**Status:** PRODUCED this session (2026-05-24).
**Location:** `personas/planner.md` ✓ (exists)
**KB seed:** `.cairn/kb/tpm-practices-001.md` ✓ (exists)
**What remains before execution:** Kiro runs scenario tests before first
DECIDE or planning block. Same pattern as plan-author scenarios.

---

### Gate G0: Pre-Plan Approval

All artifacts exist, are approved, and pass the cold-start test before
any code is written.

**Cold-start checklist (each artifact):**
- No Claude-specific instructions or assumed prior context
- A fresh Kiro instance can read it and know what to do
- No gaps that would require asking a human before Goal 1 begins

**Approval format:**
- `APPROVE-G0: pre-plan artifacts complete, proceed to Goal 1`
- `REVISE: <specific issue>`

---

## Goal 2: Minimal Plan Schema — Additions

### Addition 2a: Brainstorm artifact node type

Add `brainstorm` as an Artifact subtype alongside the existing subtypes
(code, test, doc, finding, decision, spec, plan).

**What a brainstorm artifact contains:**
- The original brief
- Key questions the plan-author asked
- Answers given
- Explicit decisions made and why
- What was considered and rejected
- What is still unknown (open questions)

**Storage:** `.cairn/brainstorms/<id>.md`

**Why:** Decisions made in a brainstorm session should be permanently
queryable. When an executor agent asks "why did we choose Postgres?", the
answer comes from the brainstorm artifact, not from a Slack thread.

---

### Addition 2b: Knowledge Base artifact node type

Add `knowledge_base` as an Artifact subtype alongside `brainstorm` and
the existing subtypes.

**What a KB artifact is:**
Reusable research that lives beyond the plan that produced it. Where
brainstorm artifacts answer "why did we decide X for this project," KB
artifacts answer "what do we know about X in general."

**What a KB entry contains:**
- Topic and scope
- Version and last_updated
- Source (which RESEARCH block produced it, which session)
- Findings — structured, queryable
- Open questions (what we still don't know)
- Update notes (what changed between versions)

**Storage:** `.cairn/kb/<id>.md`

**Directory structure:**
```
.cairn/
  brainstorms/   ← plan-specific, produced by BRAINSTORM blocks
  kb/            ← reusable across plans, produced by RESEARCH blocks
  templates/     ← artifact templates defining minimum required fields
  events.log     ← append-only event log
```

**How KBs compound:**
A RESEARCH block produces a KB entry instead of (or in addition to) a
finding artifact. Future agents query the KB via `cairn block ask` — same
interface, broader scope. When new research updates an existing topic, the
KB entry is versioned, not replaced.

**Why:** Research done once should inform every future plan. TPM practices,
architecture patterns, testing strategies, language idioms — these should
accumulate, not be rediscovered per project.

**Scope:** KB entries are project-local by default (`.cairn/kb/`). A
workspace-global KB (shared across projects) is backlog for post-v0.

---

### Addition 2c: PLAN as the seventh block type

Add PLAN to the six original block types (BRAINSTORM, RESEARCH, BUILD,
VERIFY, DECIDE, GATE).

**Definition:**
- Triggered by new knowledge — follows a BRAINSTORM, RESEARCH, or SPIKE
- Processes that knowledge into executable plan structure
- Autonomous — the planner persona runs here without human dialogue
- Halts via `cairn task halt` only when a genuine decision point requires
  human judgment; otherwise completes independently
- Produces: updated plan artifacts (new tasks, revised goals, named unknowns)

**When it runs:**
- After the initial BRAINSTORM — turns the brief into a structured plan
- After a RESEARCH or SPIKE — folds new findings into the existing plan
- At Goal 4 — expands Goals 5-12 stubs using what was learned in Goals 1-3
- Any time the project learns something significant enough to change what
  gets built or how

**Persona:** planner (see `personas/planner.md`)

**Schema addition:**
```yaml
block_type: PLAN
input:
  prior_knowledge:  brainstorm artifact, KB entries, prior plan state
persona:  planner
output:
  plan_artifact:    updated or new plan structure
  open_questions:   decisions surfaced via cairn task halt (may be empty)
win_condition: plan is complete for the next phase, all unknowns named
```

---

### Addition 2d: EXPERIMENT as the eighth block type

Add EXPERIMENT to the block types.

**Definition:**
- Run a controlled trial and observe
- Human-observable: someone watches and records
- Has a debrief protocol (structured observation questions)
- Produces an observation artifact (structured, comparable)
- Win condition: observation artifact complete and approved

**Why it is distinct from existing types:**
- Not VERIFY: does not check a deterministic condition
- Not RESEARCH: does not autonomously gather information
- Not BUILD: does not produce a deliverable
- EXPERIMENT is "run a trial, observe what happens, record it"

**Schema addition:**
```yaml
block_type: EXPERIMENT
protocol:
  brief: what to execute
  condition: which condition this represents (e.g. vanilla, cairn-v0)
  debrief_questions:
    - "How long did the session take?"
    - "How many times did you intervene?"
    - "Did the agent drift or contradict earlier decisions?"
    - "How many verification failures before passing?"
    - "Did you complete the task?"
    - "Anything else worth capturing?"
output:
  observation: observation.md (structured JSON + notes)
win_condition: observation artifact complete, block approved
```

### Addition 2e: Block interface contracts

**The problem:** blocks produce artifacts and the next block reads them —
but without a defined contract, a poorly structured artifact causes silent
downstream failure. No error, just drift.

**The solution: two layers.**

**Layer 1 — Artifact conventions (minimum queryable fields)**

Each artifact type has a template with required fields. Required fields are
what `cairn block ask` depends on for downstream queries. Not a rigid schema
— a queryable convention.

The contract is: *produce an artifact that `cairn block ask` can answer
questions about.* If the brainstorm artifact has a `hypothesis:` field, then
`cairn block ask "what is the hypothesis?"` returns it reliably.

Minimum conventions (to be formalized in Goal 2 schema work):

```yaml
# brainstorm artifact — minimum required fields
hypothesis:      the claim being tested
decisions:       explicit choices made and why
open_questions:  what is still unknown
brief:           the original request

# knowledge_base artifact — minimum required fields
topic:           what this KB entry covers
version:         semantic version
findings:        structured findings
open_questions:  what we still don't know

# observation artifact (EXPERIMENT output) — minimum required fields
condition:       which condition was observed
metrics:         measured values
notes:           free-text observations
```

**Layer 2 — Block transition validation (FORMAT-CHECK)**

A FORMAT-CHECK block sits between producer and consumer at significant
transitions. It verifies the artifact meets the minimum convention before
the next block starts. If it fails, the producing block is revised —
not skipped, not overridden.

**Required transitions:**
```
BRAINSTORM  →  FORMAT-CHECK  →  PLAN
RESEARCH    →  FORMAT-CHECK  →  PLAN
SPIKE       →  FORMAT-CHECK  →  PLAN
BUILD       →  FORMAT-CHECK  →  VERIFY  (for non-deterministic verifications)
EXPERIMENT  →  FORMAT-CHECK  →  DECIDE
```

**Optional transitions** (deterministic verification already enforces
output correctness):
```
BUILD  →  VERIFY  (when verification command is fully deterministic)
```

**The block transition table** is a Goal 2 deliverable. It defines for
each block type: what it consumes, what it produces, which transitions
require FORMAT-CHECK.

**Storage:** `.cairn/templates/<artifact_type>.md` — artifact templates
that define required fields. Agents producing an artifact load the
template. FORMAT-CHECK blocks validate against it.

---

### Addition 2f: Role card schema

**Status:** DESIGNED in this session. The format and the BRAINSTORM role card
were produced in conversation. The schema is documented here; the BRAINSTORM
role card is embedded in `personas/plan-author.md`.

Role card is a minimal runtime format (four fields):

```yaml
role_card:
  character:     who the agent is in this block
  mission:       what the agent must accomplish
  moves:         available commands and actions
  win_condition: how the agent knows it is done
```

**BRAINSTORM role card (designed this session):**
```yaml
character:     plan-author
mission:       have a real conversation until both of you know what to build
moves:         ask, propose, push back, reframe, check, cairn block ask
win_condition: the human says "yes, that's it" and the plan passes validation
```

Note: BRAINSTORM win condition is not deterministic — it requires human
confirmation. This is intentional and distinguishes it from all other block
types.

Role cards are the entry-point delivered by `cairn block enter`. They are
not the full persona — they are the minimum needed to start a block.
Full personas (Goal 10) extend role cards with behavioral detail.

Role cards for the remaining block types (BUILD, VERIFY, RESEARCH, DECIDE,
GATE, EXPERIMENT) are to be designed as part of Goal 3 work.

---

## Goal 3: Minimal Navigator — Significant Expansion

The original Goal 3 specified three commands: `cairn plan current`,
`cairn plan complete`, `cairn plan next`. This amendment expands Goal 3
with seven additions.

---

### Addition 3a: Game mechanic — context-pull model

**Replace context-push with context-pull.**

Original design: `cairn plan current` returns the full task content to the
agent. Agent holds everything.

Amended design: agent receives a role card on block entry, then queries
for what it needs.

**New commands:**

`cairn block enter <block_id> [--tokens <n>]`
- Returns the role card for this block
- Logs `BlockEntered` event with timestamp and token count
- Token count is agent-reported (agent reads its own session usage)

`cairn block ask "<question>"`
- Natural language query against project history and knowledge base
- Searches: event log, brainstorm artifacts, KB entries, decision
  records, prior block outputs, observation artifacts
- Returns: most relevant result + source reference
- Logs `ContextQueried` event with query text, result reference,
  and timestamp
- Read-only: can never mutate plan state
- KB entries are searched alongside plan-specific artifacts — the
  agent does not need to know which it is querying

`cairn block complete <block_id> [--tokens <n>]`
- Records token count at exit
- Logs `BlockCompleted` event
- If block type is EXPERIMENT: triggers debrief protocol before closing

**Token instrumentation:**

At block entry and exit, agent reports current token count:

```bash
cairn block enter BUILD-003 --tokens 12450
cairn block complete BUILD-003 --tokens 18920
```

Navigator computes delta (6,470 tokens consumed) and logs it. This is the
primary measure of whether context-pull keeps agent context smaller than
context-push.

**New event types:**
- `BlockEntered` (block_id, tokens_start, ts)
- `ContextQueried` (query, result_ref, ts)
- `BlockCompleted` (block_id, tokens_end, delta, ts)

**CAIRN.md generated at Goal 3:**

A minimal CAIRN.md is generated at the end of Goal 3 (not deferred to
Goal 10). It explains the game mechanic to a fresh agent:
what a Cairn project is, the three entry commands, how to ask for context,
how to report tokens. Full CAIRN.md with adapter-specific detail is
finalized at Goal 10.

---

### Addition 3b: Tool-enforced compliance

**Verification executed by tool, not reported by agent.**

Original design: agent marks a task complete and reports the verification
result. Honor system.

Amended design:

`cairn task verify`
- Navigator runs the verification command from the task spec
- Captures stdout, stderr, exit code
- Appends `TaskVerified` event with actual result
- Agent cannot mark complete without the tool running verification
- Agent cannot self-declare pass

`cairn decide --task <id> --options <A,B,C> --chose <A> --because "<reason>"`
- Records a decision as an immutable artifact
- Appends `DecisionRecorded` event
- Future agents can query this via `cairn block ask`

**Why:** Without tool-enforced verification, agents can drift into
self-reporting success. The tool runs the check. The tool decides pass
or fail.

---

### Addition 3c: Agent disagreement protocol

**Agents have a sanctioned way to push back.**

`cairn task halt --question "<text>" [--blocker | --clarification]`
- Sets TaskStatus to `Blocked`
- Appends `TaskHalted` event with question text
- `cairn plan current` surfaces the question to the human
- Agent cannot proceed until resolved

`cairn task resolve --answer "<text>"`
- Human provides answer
- Answer stored as ambiguity-resolution artifact attached to task
- Appends `TaskResolved` event
- Task unblocked
- Future agents reading this task see the resolution in context

**New TaskStatus:** `Blocked` (alongside pending, in_progress, complete,
failed)

**New event types:**
- `TaskHalted` (task_id, question, blocker, ts)
- `TaskResolved` (task_id, answer, ts)

**Why:** Without this, agents either drift silently into wrong work or
rubber-stamp ambiguous tasks. A sanctioned halt with a permanent answer
is better than both.

---

### Addition 3d: Metrics extraction

`cairn plan metrics --summarize`

Reads the event log and produces:

```
Duration:                  67 min
Blocks completed:          12 / 12
Context queries made:       8        ← curiosity signal
Token delta per block:    avg 5,200  ← context efficiency
Verify first-pass rate:   71%        ← quality signal
Task halts:                1         ← ambiguity signal
Human interventions:       2
```

No separate metrics system. The event log is the source of truth. This
command is a reader over data that already exists.

---

### Addition 3e: Testing additions

**Load test:** Generate synthetic 100-task plan. Verify:
- `cairn block enter` < 1 second
- Event log replay < 5 seconds for 500 events
- Memory stable across full plan execution

**Chaos tests:**
- Corrupt one event in the middle of the log → tool detects chain break
- Delete an artifact file mid-plan → verification fails with clear error
- Task file with invalid YAML → parser errors with helpful message
- Agent crashes mid-task → next agent resumes from event log correctly

---

### Addition 3f: plan-executor persona sub-brainstorm

Before Gate G3, produce:
- `personas/plan-executor.md` — the character for BUILD, VERIFY,
  RESEARCH, DECIDE blocks. Precise, disciplined, does not speculate,
  executes the task as specified and verifies deterministically.
- `tests/persona-tests/plan-executor-scenarios.md` — test scenarios
  specific to executor behavior

Gate G3 includes running executor persona scenarios and human approval
of both personas.

---

## Goal 3.5: A/B Test Infrastructure (New Goal)

**Purpose:** Get a real signal before investing in Goals 5-12. Run
the A/B test inside a Cairn plan so metrics are tracked automatically.

**Verifiable outcome:** Three test projects defined. Both conditions
run for at least one project. Scorecard produced. Gate decision made.

---

### Task 3.5.1 — Define test projects

**Status:** DESIGNED in this session. Three projects were selected and
described. Briefs written below. Lock them at the DECIDE block in the
A/B test Cairn plan (Task 3.5.2) before either condition runs.

**Selection criteria:**
- Realistic development work (not toy)
- 15-30 tasks if decomposed
- Clear, binary completion criteria
- Reproducible across different developers
- Ambiguous enough that drift is possible

**Project 1 — CLI Todo App (~15 tasks)**
```
Build a command-line todo app in Rust.
Features: add, list, complete, delete.
Persistence: JSON file.
Tests required.
```
Tests the basic hypothesis: does navigator-guided execution reduce drift?
Simple enough to run twice in a day if needed.

**Project 2 — JSON Schema Validator (~25 tasks)**
```
Build a JSON schema validator in Rust.
Validates a JSON document against a schema.
Support: type, required, properties, minimum, maximum.
Tests required, including edge cases.
```
Tests whether Cairn helps when the spec is tricky and edge cases matter.
More verification failures expected — does the tool catch them faster?

**Project 3 — Port a Python module to Rust (~20 tasks)**
```
Port a Python module (to be selected) to idiomatic Rust.
API must be equivalent. Tests must cover all public functions.
No runtime dependencies added.
```
Tests cross-session work: pause mid-project, resume next day.
Does the Cairn agent pick up cleanly? Does the vanilla agent re-ask
questions already settled in the previous session?

One-paragraph brief locked per project before any experiment runs.

---

### Task 3.5.2 — Build the A/B test Cairn plan

Author `experiments/ab-test-001/plan.yaml` using Cairn's own format:

```
Goal G1: Define the experiment
  BRAINSTORM: align on brief, metrics, scoring criteria
  DECIDE:     lock the brief and metrics
  GATE:       human approves before either condition runs

Goal G2: Run all conditions
  EXPERIMENT-A: vanilla execution — no Cairn
  EXPERIMENT-B: Cairn execution  — nested Cairn plan
  GATE:       all conditions complete

Goal G3: Score and decide
  VERIFY:     cairn plan compare experiment-A experiment-B
  DECIDE:     what did we learn, what changes
  GATE:       human approves findings
```

N conditions supported: add more EXPERIMENT blocks to G2 as needed.
Each condition can be run by a different developer simultaneously.

---

### Task 3.5.3 — Implement debrief protocol

When `cairn block complete EXPERIMENT-X` is called on a vanilla
condition block, the navigator runs the debrief before closing:

Questions asked (in sequence):
1. "How long did the session take?"
2. "How many times did you intervene — redirect, correct, re-explain?"
3. "Did the agent lose track of anything decided earlier?"
4. "How many verification failures before passing a task?"
5. "Did you complete the feature?"
6. "Anything else worth capturing?"

Answers written to `observation.md` as structured JSON + free-text notes.

For Cairn condition blocks: no debrief needed — event log is the record.

---

### Task 3.5.4 — Implement `cairn plan compare`

`cairn plan compare <experiment-A> <experiment-B> [experiment-C...]`

Reads all observation artifacts and the Cairn condition event log.
Produces a markdown scorecard:

```
┌──────────────────────────┬─────────┬───────┐
│ Metric                   │ Vanilla │ Cairn │
├──────────────────────────┼─────────┼───────┤
│ Duration (min)           │ 67      │ 55    │
│ Human interventions      │  6      │  2    │
│ Drift incidents          │  4      │  0    │
│ Verify first-pass rate   │ 57%     │ 71%   │
│ Tokens at block 8 entry  │  —      │ 3,200 │
│ Task halts (questions)   │  —      │  1    │
└──────────────────────────┴─────────┴───────┘
```

Cairn-only signals (no vanilla equivalent) shown separately.

---

### Task 3.5.5 — Run first A/B test

Execute the plan for one test project. Both conditions run.
Scorecard produced. Human reviews.

---

### Gate G3.5: Signal Check

**The decision:**

Review the scorecard and answer: is the pattern of improvement consistent
enough to justify building Goals 5-12?

- **Positive signal** → hypothesis directionally supported, proceed to Goal 4
- **Null signal** → diagnose: is the issue the tool, the test, or the hypothesis?
  Adjust before continuing.
- **Negative signal** → stop. Understand why before investing more.

The gate is not "did Cairn win every metric." It is "do we understand
what is happening well enough to continue with confidence?"

**Approval format:**
- `APPROVE-G3.5: signal positive, proceed to Goal 4`
- `INVESTIGATE: <what to examine before deciding>`
- `PAUSE: <reason>`

---

## Goal 4: Self-Hosting Switch — Additions

### Addition 4a: Mini-specs before translation

Before Task 4.1 (translation design), produce three mini-specs as
Decision artifacts. These are approved at G4-PRE alongside
TRANSLATION-NOTES.md.

**Mini-spec 1: Manifest semantics**
- What files are tracked and when
- When is a file considered stale
- How staleness is detected (hash comparison)
- What happens when a tracked file changes

**Mini-spec 2: Free Mode resolution**
- What "auto-resolves" means precisely
- Which staleness severity levels can be auto-resolved
- What gets written to the audit trail when auto-resolved
- What Critical severity does when Free Mode is active

**Mini-spec 3: Opaque handle lifecycle**
- What a handle contains (ID, not content)
- How handle → artifact mapping is stored (persisted, not reconstructed)
- What happens when an agent crashes mid-read
- How the next agent recovers handle context

**Why now:** Goal 5 implements these. If the spec is vague, the
implementation guesses. Guesses produce bugs that surface in Goal 11.

---

### Addition 4b: Incremental translation

Original: translate Goals 5-12 all at once, then execute.

Amended:
1. Translate Goal 5 only
2. Execute Goal 5, Task 1 via the navigator
3. Confirm the translation works
4. Extract a `translation-pattern-001.md` artifact capturing what worked
   and what was adjusted
5. Translate Goals 6-12 using the pattern as reference

**Why:** Mass translation before testing is how you produce 8 goals
of consistently-wrong task files. Translate one, test it, then replicate.

---

### Addition 4c: CAIRN.md generated at Goal 4

A full CAIRN.md is generated at the end of Goal 4, not at Goal 10.
A fresh agent opening the project after the self-hosting switch should
be able to navigate via the tool without re-reading GENESIS-PLAN.md.

Contents at Goal 4:
- What Cairn is (one paragraph)
- The game mechanic: how to enter a block, how to ask for context,
  how to report tokens, how to verify and complete
- Which commands are available
- Where to find the current task

Goal 10 extends CAIRN.md with full adapter-specific detail and persona
loading instructions.

---

## Goal 10: Personas + Claude Code Adapter — Additions

### Addition 10a: cairn-maintainer — deepen to v1.0

`personas/cairn-maintainer.md` v0.1 already exists (produced in pre-plan
work, session 2026-05-24). At Goal 10, deepen it:

- Conduct a sub-brainstorm to extend v0.1 with richer behavioral detail
- Produce `tests/persona-tests/cairn-maintainer-scenarios.md`
- Run scenarios, revise, gate

The v0.1 is sufficient for Goals 1-9. Goal 10 produces the full version
with scenario tests and human gate approval.

This persona lives in the Cairn repo, not in scaffolded projects.

---

### Addition 10b: Role cards → full personas upgrade

Role cards (minimal, 4 fields, produced at Goal 3) become full personas
at Goal 10. The persona loader:
- Reads the role card for the current block type
- Loads the corresponding full persona file
- Merges both into the agent's context at block entry

Role cards remain the runtime minimum. Full personas are the behavioral
specification. Both are needed; they serve different purposes.

---

### Addition 10c: All persona scenarios re-run

At Goal 10, run all persona test scenarios from pre-plan work and Goal 3
against the full persona system (not just the role cards). Gate G10
requires all scenarios to pass before the adapter is considered complete.

---

## Concepts that thread through the whole plan

These ideas apply across multiple goals and are noted here for clarity.

**1. Context-pull, not context-push**
Agents receive role cards at block entry. All other context is fetched
on demand via `cairn block ask`. This applies from Goal 3 onward.

**2. Tool-enforced compliance**
Verification runs through the tool. Decisions are captured by the tool.
Halts are logged by the tool. Agent cannot self-report success or bypass
the mechanism. Applies from Goal 3 onward.

**3. Agent disagreement is first-class**
Not an edge case. A sanctioned, logged, resolved workflow. The answer
is permanent project state. Applies from Goal 3 onward.

**4. Brainstorm as permanent record**
Every BRAINSTORM block produces an artifact. The artifact is queryable
forever via `cairn block ask`. Referenced explicitly in:
- `docs/Why-cairn.md` (decisions don't live in Slack)
- `docs/Plan-authoring-guide.md` (what a good brainstorm artifact looks like)
- `AGENTS.md` (check brainstorm records before guessing about decisions)

**5. Personas are tested before use**
Each persona has scenario-based tests and a human gate. Applies to
plan-author (pre-plan), plan-executor (Goal 3), cairn-maintainer
(v0.1 pre-plan, deepened with scenario tests at Goal 10).

**6. A/B validation is continuous**
Three checkpoints:
- After Goal 3 (navigator only) → Gate G3.5
- After Goal 6 (validator added) → lightweight re-run, same projects
- After Goal 10 (full system) → complete A/B suite, final evidence

**7. EXPERIMENT as a real block type**
The seventh block type. Used in Goal 3.5 and available for any future
controlled trial work. Semantics: run a trial, observe, record.

**8. Plans defend their own quality**
The planner persona encodes TPM best practices as executable plan blocks:
spikes for unknowns, alignment reviews before builds, bug scans after,
doc sync at checkpoints, hypothesis checks at milestones. Agents run
these. Humans appear only at gates requiring genuine judgment.

**9. Knowledge compounds via the KB**
RESEARCH blocks produce KB entries stored in `.cairn/kb/`. KB entries are
queryable by any future agent via `cairn block ask`. Research done once
informs every subsequent plan. The KB grows; the cost of unknowns falls.

---

## What did not change

All 12 original goals survive with their original scope.

The following are unchanged:
- Rust implementation, single binary, Apache-2.0
- Event sourcing with append-only log
- petgraph DAG for in-memory state
- Hash chains and provenance (Goal 5)
- Staleness + Free Mode (Goal 7)
- Defense 2 — opaque handles + cryptographic audit (Goal 8)
- Visualization — Mermaid + Cytoscape.js (Goal 9)
- Self-hosting switch at Goal 4
- Self-hosting verification at Goal 11
- Documentation and handoff at Goal 12
- The genesis plan's hypothesis statement (updated per session:
  "current 2026 LLM technology, time-bounded")

---

## Amendment approval

Before execution begins, this document requires human approval.

Review checklist:
- Pre-plan work is achievable before Goal 1
- Goal 3 expansion is in scope for a single goal
- Goal 3.5 gate decision criteria are clear
- Goal 4 incremental translation is correctly described
- All seven threading concepts are understood and accepted
- Nothing was accidentally removed from the original plan

**Approval format:**
- `APPROVE-AMENDMENTS-001: proceed with amended plan`
- `REVISE: <specific section and issue>`
- `QUESTION: <what needs clarification>`
