# Cairn

> *The developer environment for agents.*

**Status:** Pre-execution. The plan is complete. No tool built yet.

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

The plan and its supporting artifacts. No code yet.

| File / Directory | What it is |
|---|---|
| `plan.yaml` | **The primary execution document.** Goals 0-4 full detail, Goals 5-12 stubs. Start here. |
| `GENESIS-PLAN.md` | Brainstorm context, design rationale, Goals 5-12 task summaries. Reference artifact. |
| `PLAN-AMENDMENTS-001.md` | Amendments to genesis plan. Reference artifact. Superseded by plan.yaml. |
| `METRICS.md` | Success criteria for the hypothesis. What gets measured and how. |
| `CONSTRAINTS.md` | Explicit v0 limitations. Named before building. |
| `CAIRN.md` | Game mechanic guide for agents. Generated at Goal 4. Does not exist yet. |
| `personas/plan-author.md` | The plan-author persona (v0.2). Used in BRAINSTORM blocks. |
| `personas/cairn-maintainer.md` | The cairn-maintainer persona (v0.1). Holds the spec. |
| `personas/planner.md` | The planner persona (v0.1). Structures work. Used in PLAN blocks. |
| `personas/plan-executor.md` | The plan-executor persona. Produced at Goal 3. Does not exist yet. |
| `.cairn/kb/tpm-practices-001.md` | KB entry: TPM best practices. Source for planner persona. |
| `tests/persona-tests/` | Scenario tests for personas. Run before using a persona on real work. |
| `LICENSE` | Apache 2.0. |

---

## How to begin execution

The plan was authored by Yoel Zumbado with Claude Code (sessions 2026-05-22
and 2026-05-24). Execution begins with a fresh agent — no prior context,
no carry-over from the planning sessions.

**The handoff is the first test.** If a fresh agent can read these files and
start Goal 1 without needing clarification, the planning artifacts did their
job.

### Step 1 — Read the plan

Read in this order:

1. This README
2. `plan.yaml` — **the primary execution document** (Goals 0-4 full detail, Goals 5-12 stubs)
3. `METRICS.md` — what success looks like
4. `CONSTRAINTS.md` — what is out of scope
5. `personas/plan-author.md` — the BRAINSTORM persona; run test scenarios before first BRAINSTORM block
6. `personas/cairn-maintainer.md` — holds the spec; consult on architectural decisions
7. `personas/planner.md` — structures work; run in PLAN blocks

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

The design conversations that produced the genesis plan and its amendments
are preserved in `.private/` and will be summarized in `journal/000-genesis.md`
once Goal 12 completes.
