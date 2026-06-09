# Cairn — Visual Status & Human-AI Alignment

> One picture of what we are building, why it works, and where everything
> stands right now. This doc exists to keep the human and the agent looking at
> the same map. Last updated: 2026-06-09.

---

## What Cairn is, in one breath

Agents are great at small tasks and drift on long ones — because the project's
state lives in their head, and heads fill up and reset. **Cairn moves that state
out of the agent and into the tool** (a plan, an event log, a knowledge base).
The agent reasons; the tool remembers. A fresh agent can pick up cold because
the memory is on disk, not in a context window.

```mermaid
graph LR
    subgraph WITHOUT["Without Cairn"]
      A1["agent holds<br/>the whole project<br/>in its head"] --> A2["context fills /<br/>session ends"] --> A3["state lost<br/>= DRIFT"]
    end
    subgraph WITH["With Cairn"]
      B1["state lives in the tool<br/>plan + event log + KB"] --> B2["agent holds only<br/>the current task"] --> B3["fresh agent resumes<br/>from artifacts<br/>= NO DRIFT"]
    end
    WITHOUT -.->|"externalize memory"| WITH
```

---

## The process: one ambiguity-reduction pipeline

The same move at three altitudes — take something fuzzy, make it sharp.

```mermaid
graph LR
    I([fuzzy intent]) --> B["BRAINSTORM<br/>what are we building?"]
    B --> P["PLAN<br/>how, and in what order?"]
    P --> E["EXECUTE<br/>build it, verified"]
    E --> A([sharp, verified asset])
```

Each arrow is a **handoff with a contract** — the next stage only accepts work
that passes a check. Verification is to code what acceptance-criteria are to a
deliverable. The same rigor now applies to thinking work, not just code.

---

## Why it works: two guarantees that stack

```mermaid
graph TD
    T["a task"] --> V{"verification<br/>(the TOOL checks,<br/>not the agent)"}
    V -- pass --> D{"reversible?"}
    V -- fail --> FIX["fix + retry"] --> V
    D -- "two-way door<br/>(reversible)" --> AUTO["agent clears it,<br/>keeps moving"]
    D -- "one-way door<br/>(irreversible)" --> H(["BLOCK —<br/>human decides,<br/>shown what + why"])
    T -. "blocked?" .-> HALT["halt → planner triages<br/>→ re-plan or escalate"]
```

1. **You cannot fake "done."** A tool runs the check; the agent cannot
   self-declare success.
2. **You cannot slip past the human on what matters.** Reversibility decides
   where the agent flows freely and where it must stop. Scarce human attention
   is spent only on irreversible calls. *When uncertain, treat a door as
   one-way.*

---

## What we are building next: the continuation plan

This is a Cairn plan for carrying Cairn forward — Cairn building Cairn.
Run it with `cairn plan current plans/continuation/`.

```mermaid
graph TD
    START([let's continue]) --> G1
    G1["G1 · Externalize the reasoning<br/>write decisions-001.md"] --> G2["G2 · Propagate the design<br/>into the 4 personas"]
    G2 --> G3["G3 · BUILD 1<br/>gate enforcement + logging<br/>★ the hinge ★"]
    G3 --> G4["G4 · BUILD 2<br/>reversibility → doors"]
    G4 --> G5["G5 · BUILD 3<br/>staleness flagging"]
    G5 --> G6["G6 · Re-express the<br/>legacy plan in the new model"]
    G6 --> DONE([Cairn describes itself<br/>in its own language])

    G3 -. "after G3, the gates in<br/>THIS plan become real" .-> NOTE["self-hosting,<br/>mid-journey"]
```

**G3 is the hinge.** Before it, gates are polite requests. After it, they are
hard stops — the plan builds the mechanism that governs the plan.

---

## Current status of everything

Legend:  ✅ done · 🔨 next · 📋 planned · 🗂️ legacy

```mermaid
graph TD
    subgraph BUILT["✅ Built and passing (35 tests)"]
      C1["core navigator<br/>current / complete / next"]
      C2["event log<br/>append-only, hash-chained"]
      C3["block ask, halt/resolve,<br/>decide, metrics, compare"]
      C4["4 personas defined"]
    end

    subgraph PROVEN["✅ Proven this session"]
      X1["execution loop works<br/>(real project built)"]
      X2["full persona pipeline works<br/>(3 fresh agents, 1 asset)"]
      X3["design captured<br/>process-model-001"]
      X4["findings captured<br/>+ knowledge externalized"]
    end

    subgraph NEXT["🔨 Next (continuation plan)"]
      N1["G1 decision log"]
      N2["G2 personas carry new model"]
      N3["G3 gate enforcement ← keystone"]
    end

    subgraph PLANNED["📋 Planned"]
      P1["G4 reversibility → doors"]
      P2["G5 staleness flagging"]
      P3["G6 re-express genesis plan"]
    end

    subgraph LEGACY["🗂️ Legacy (intentional)"]
      L1["genesis plan.yaml<br/>rigid 12-goal, gates don't enforce<br/>re-expressed at G6"]
    end

    BUILT --> PROVEN --> NEXT --> PLANNED
    LEGACY -.->|"superseded by"| NEXT
```

### Status table

| Area | State | Note |
|---|---|---|
| Core navigator (CLI loop) | ✅ built | `cargo test --workspace` = 35 passing |
| Event log (hash-chained) | ✅ built | tamper-evident audit trail |
| Personas (4 role cards) | ✅ exist | ⚠️ do not yet carry the new model → G2 |
| Execution loop | ✅ proven | real project built end-to-end |
| Persona pipeline (brainstorm→plan→execute) | ✅ proven | 3 fresh agents, artifacts carried the handoffs |
| Process model / design | ✅ documented | `.cairn/kb/process-model-001.md` |
| Findings externalized | ✅ done | `.cairn/kb/findings-real-use-001.md` |
| Gate enforcement | 🔨 next | gates exist but DON'T stop — the keystone fix (G3) |
| Verification detail in log | 🔨 next | `test -f` can't see intent yet (G3) |
| Reversibility → doors | 📋 planned | field exists, not wired (G4) |
| Staleness flagging | 📋 planned | the "tell me what to review" automation (G5) |
| Genesis plan.yaml | 🗂️ legacy | rigid; re-expressed at G6 |

---

## Why we trust this (the honest version)

- **It already ran.** The pipeline produced working software from artifacts
  alone, with fresh agents. Not a hope — it happened this session.
- **It finds its own gaps.** Every weakness (gates don't enforce, hollow
  verifications, stale docs) was surfaced by *using* the tool, then captured as
  a finding, then scheduled as a build. Use → find → externalize → fix.
- **It eats its own cooking.** The continuation plan IS a Cairn plan. If the
  model is wrong, the plan fails and tells us. Tightest possible feedback loop.

**Honest caveat:** it works as far as tested. Gates don't enforce yet (G3),
personas don't carry the new model yet (G2), the legacy plan still contradicts
the new one (G6). The diagrams show the target; the continuation plan is how we
close the gap — one verified, gated slice at a time.

---

## Where to look

| If you want… | Read |
|---|---|
| Current state, what's next | `journal/CONTEXT_LETTER-001.md` |
| The active plan | `plans/continuation/plan.yaml` |
| The next build | `plans/gate-enforcement/plan.yaml` |
| The design / "why" | `.cairn/kb/process-model-001.md` |
| What real-use taught us | `.cairn/kb/findings-real-use-001.md` |
