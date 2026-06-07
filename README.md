# Cairn

> *The developer environment for agents.*

**Status:** In development. Core navigator built and passing (`cargo test
--workspace`, 35 tests). First real-use experiments and A/B test complete.
See `journal/CONTEXT_LETTER-001.md` for current state before doing anything else.

---

## What is Cairn?

Cairn is the developer environment for agents — the integrated tooling that
gives agentic work the same infrastructure quality developers expect for code.
Planning, source control, verification, debugging, change management, and
documentation, designed coherently for how language model agents actually
work in 2026.

A cairn (pronounced *kern*) is a stack of stones placed by travelers to mark
a trail through unfamiliar terrain. Each stone is visible. Each stone is
necessary. Those who come after follow what those who came before built. The
name was chosen deliberately — Cairn marks the trail for successive agents
working on a project.

---

## What is in this repository

The Cairn tool (Rust, building and passing) plus its plans and supporting
artifacts. **Read `journal/CONTEXT_LETTER-001.md` first** — it is the current
state of the project and supersedes older status lines elsewhere.

| File / Directory | What it is |
|---|---|
| `journal/CONTEXT_LETTER-001.md` | **START HERE.** Current state, what changed, what to build next. |
| `plans/continuation/plan.yaml` | **The active plan.** Cairn carrying its own development forward. |
| `plans/gate-enforcement/plan.yaml` | Build 1 — the next build (gate enforcement + verification logging). |
| `.cairn/kb/process-model-001.md` | The governing process model (the "why" behind the personas). |
| `.cairn/kb/findings-real-use-001.md` | Findings from first real-use of the navigator. |
| `crates/` | The Cairn tool itself (cairn-core, cairn-cli, cairn-adapters). `cargo test --workspace`. |
| `plan.yaml` | The genesis execution document (12-goal). **Legacy** — predates the process model; being re-expressed. Historical record, not the active plan. |
| `GENESIS-PLAN.md` | Brainstorm context, design rationale, Goals 5-12 summaries. Reference artifact. |
| `PLAN-AMENDMENTS-001.md` | Amendments to the genesis plan. Reference artifact. |
| `METRICS.md` | Success criteria for the hypothesis. |
| `CONSTRAINTS.md` | Explicit v0 limitations. |
| `personas/` | The four role cards: plan-author, planner, plan-executor, cairn-maintainer. |
| `.cairn/kb/tpm-practices-001.md` | KB entry: TPM best practices. Source for the planner persona. |
| `LICENSE` | Apache 2.0. |

---

## How to begin

The tool is built. To carry the project forward, you do not start at the
genesis `plan.yaml` — you run the **active continuation plan**, which sequences
the remaining work (externalize reasoning → propagate design into personas →
build gate enforcement → reversibility → staleness → re-express the genesis plan).

### Step 1 — Read the plan

Read in this order:

1. This README
2. **`journal/CONTEXT_LETTER-001.md`** — the latest handoff. Current state,
   what changed since the genesis plan, what to build next. Read this before
   `plan.yaml` — the plan's status lines are older than this letter.
3. `.cairn/kb/process-model-001.md` — the governing process model (brainstorm →
   plan → execute as one ambiguity-reduction pipeline). Supersedes older
   guidance where they differ.
4. `plan.yaml` — the genesis execution document (Goals 0-4 full detail, Goals
   5-12 stubs). Note: this predates the process model and is being re-expressed;
   see the context letter.
5. `METRICS.md` — what success looks like
6. `CONSTRAINTS.md` — what is out of scope
7. `personas/plan-author.md` — the BRAINSTORM persona
8. `personas/cairn-maintainer.md` — holds the spec; consult on architectural decisions
9. `personas/planner.md` — structures work; run in PLAN blocks

If you need design rationale or Goals 5-12 task summaries:
- `GENESIS-PLAN.md` — brainstorm context, original 12-goal design
- `PLAN-AMENDMENTS-001.md` — amendments (for reference; plan.yaml incorporates them)

### Step 2 — Confirm understanding

Respond with:
- What Cairn is, in your own words
- The starting state of the repository
- The expected output state after Goal 12
- Your understanding of Gate G0's cold-start checklist
- Your understanding of Goal 1's first three tasks
- Any ambiguities that need resolution before you begin

### Step 3 — Wait for approval

Do not begin Goal 1 until you receive explicit approval. After each Goal
completes, present results and stop. Do not proceed to the next Goal without
explicit approval.

### Step 4 — Execute Goal by Goal

The first three goals build the minimum viable navigator. From Goal 4
onward, Cairn manages its own development. Cairn bootstraps Cairn.

---

## Agent compatibility

This project is designed to be executed by any capable agentic IDE — Claude
Code, Kiro, Cursor, or equivalent. All plan formats are plain YAML and
markdown. No platform-specific instructions are embedded in the data.

If you encounter something that only works on a specific platform, that is
a bug in the plan, not a feature.

---

## License

Apache License 2.0. See `LICENSE`.

---

## Acknowledgements

This work descends directly from prior projects by Yoel Zumbado:

- **rocketpool-node-guide** — empirical demonstration that proper AI
  collaboration produces high-quality technical work
- **fieldnotes** — a framework for human-AI work that compounds; Cairn is
  its natural evolution

The design conversations that produced the genesis plan and its amendments are
kept private and are not part of this repository. The current state and the
reasoning behind it live in committed artifacts — start with
`journal/CONTEXT_LETTER-001.md`.
