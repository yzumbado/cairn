---
kb_id:        process-model-001
title:        The Cairn Process Model — Personas, Artifacts, and Contracts
topic:        How the thinking blocks form one integrated ambiguity-reduction process
version:      0.1.0
authored:     2026-06-02
source_block: Cairn-on-Cairn design session (coauthor + human)
extends:      tpm-practices-001
last_updated: 2026-06-02
open_questions:
  - Does a one-way door need a first-class schema object, or is reversibility:no + an approval task enough? → RESOLVED (2026-06-08): No. Existing field is sufficient. Door map is a projection.
  - What is the minimum content an approval task must present for a human to decide (not rubber-stamp)?
  - Should the door map be a derived view (cairn plan doors) in this iteration, deferring DB projection to a future one? → RESOLVED (2026-06-08): Yes. cairn plan doors shipped.
  - How to enforce that executor cannot self-approve? → DECIDED (2026-06-08): Two-party enforcement. Binary rejects approval from executor role. Implementation is backlog.
---

# The Cairn Process Model

## What this document is

This is the "why" behind the personas. It describes Cairn as a single
integrated process, not a set of independent agents. Every persona tenet and
every block pattern should be traceable back to the principles here.

It **extends** `tpm-practices-001.md`. Much of this model was already sketched
there (and in the plan schema) but never fully wired. This document completes
it and names the parts that are genuinely new.

A note on lineage, because it matters for trust: most of this is not invention.
It is the articulation of a model the project already half-built. Where that is
true, it is marked **[EXISTING]**. Where this document adds something new, it is
marked **[NEW]**. A reader should be able to tell settled foundation from
proposal at a glance.

### The founding thesis: the tool handles memory

Everything below serves one idea, stated at Cairn's genesis:

> "The problem is not the model; the problem is that *the project's state is
> held in the model*, when it should be externalized... The agent's context
> window only ever holds the current task plus its declared inputs. Everything
> else — the plan, the history, the decisions, the artifacts, the
> verifications — lives in files the agent navigates via a CLI tool. **The model
> handles reasoning. The tool handles memory.**"
> — GENESIS-PLAN.md, brainstorm context

Cairn is to an agent what an IDE is to a developer, what Git is to history, what
Bazel is to a build graph: the place state lives so the worker does not have to
carry it. Agents drift on long horizons not because they are weak but because
the project's state is trapped in their context window. Move that state into the
tool and the agent spends its whole budget on reasoning, not bookkeeping.

The personas, artifacts, contracts, doors, and verifications in this document
are all in service of that one move. When in doubt about a design choice, ask:
*does this take remembering away from the agent and give it to the tool?* If
yes, it is probably right.

---

## 0. Cairn in plain terms (start here)

*The fastest way to understand Cairn is through how good programs have always
been run. You likely already understand the ideas; this section names them
before the engineering detail arrives.*

Building software with AI agents has a counter-intuitive twist: the typing was
never the hard part. An agent can generate code or research at almost no cost.
The hard part is the same thing it has always been on any serious project —
**reducing ambiguity**: working out what we are actually building, surfacing
risks before they become fires, knowing which decisions are reversible and which
are not, and pulling the right people in at the right moment.

So Cairn is, essentially, **a program manager for AI work.** It does the
legwork — research, drafting, checking, iterating — and keeps the human as the
decision-maker on the things that genuinely need judgment. The guiding idea:
*there is no speed limit, so spend the saved effort on getting it right and on
making sure the human truly understands what is being built.*

The whole vocabulary, in everyday project terms:

| Cairn term | In plain project language |
|---|---|
| Brainstorm (block) | Discovery / scoping — "what are we actually solving?" |
| Plan (block) | The plan — work breakdown, sequencing, risks and assumptions |
| Execute (block) | Delivery — the work getting done |
| Persona | The role/hat a contributor wears for a piece of work |
| Spike | A time-boxed investigation to resolve a specific unknown |
| Verification | Acceptance criteria / definition of done |
| Artifact | A deliverable handed from one stage to the next |
| Two-way door | A reversible decision — just make it and move on |
| One-way door | An irreversible / high-impact decision that needs a sign-off |
| Approval task | A formal sign-off / stage gate |
| Door map | The risk register — specifically for irreversibility |
| Event log | The audit trail |
| Plan can branch | A plan that changes course when discovery changes the picture |
| Halt + re-plan | Delivery raises a blocker; the plan gets revised |

Two ideas do most of the work:

1. **One-way vs. two-way doors.** Reversible decisions get made on the spot and
   the work keeps moving. Irreversible ones stop for a human sign-off. Cairn
   makes this mechanical: a step marked irreversible *cannot* be passed by the
   agent alone — it blocks until a human approves, having been shown exactly
   what they are approving. When in doubt, a door is treated as one-way (a
   needless review costs a moment; a missed irreversible mistake costs the
   project).

2. **The plan is a journey, not a promise to arrive.** A good plan changes as
   you learn. A Cairn plan that ends with "we should not build this after all"
   is a *success* — it reduced uncertainty to a good decision cheaply, instead
   of discovering the problem after months of building.

If those two land, you understand Cairn. The rest is detail.

---

## 1. The core claim: Cairn is an ambiguity-reduction engine

**[EXISTING — stated in tpm-practices-001: "make uncertainty legible... reduce
ambiguity before it becomes a blocker."]**

Everything Cairn does is the same verb at different altitudes: take something
fuzzy and make it sharp. The pipeline is not three unrelated phases — it is one
gradient from intent to asset.

- **Brainstorm** reduces ambiguity about **WHAT** — what is the goal, what are
  we trying to produce, what does done look like. Output: understanding.
- **Plan** reduces ambiguity about **HOW** — given the goal and the
  understanding, deploy a team of experts, spikes, POCs, reviews, and checks to
  validate assumptions and move the work forward. Output: structure.
- **Execute** reduces the final ambiguity — turn a fully-specified task into a
  concrete, verified artifact. Output: the asset.

The constrained resource is **quality, not time or knowledge**
**[EXISTING — tpm T1]**. Agents generate and research at near-zero marginal
cost. The bottleneck is correctness. So the process optimizes for reducing
ambiguity correctly, not for finishing fast.

## 2. The plan is a journey, not a guarantee of arrival

**[EXISTING in spirit — tpm: "outcome-focused, not output-focused...
course-correct the program plan if the current approach is not producing
expected results." Made explicit here.]**

A plan is a journey toward a destination. It does not have to reach the original
goal to have succeeded. Like any real program, reducing ambiguity along the way
may reveal new issues or better solutions. Plans evolve and branch.

A plan that ends with "this goal is not worth pursuing" is a **successful plan**
— it reduced ambiguity to the point of a good decision, earlier and cheaper than
blind execution would have. This reframes what look like detours as wins:

- A spike that kills a feature → success (cheap learning before expensive build)
- A brainstorm loop that reframes the goal → success (found the real problem)
- A one-way door the human rejects → success (caught before irreversible harm)
- A plan that branches into two → success (the territory was more complex than the map)

**Therefore the success metric is not "did we reach the original goal?" It is
"did we reduce ambiguity and make the best decisions available with what we
learned?"** Every persona inherits one tenet from this: **reduce ambiguity
honestly; do not protect the original plan.** Honesty about "this changed" beats
fidelity to a stale plan.

## 3. The pipeline is a loop, not a line

**[EXISTING — the plan schema's PLAN block already declares "triggers: follows
BRAINSTORM, RESEARCH, or SPIKE." NEW — the executor-halt trigger and the
explicit branch-back routing.]**

PLAN is not a phase that happens once at the top. **Planning is a capability any
block can invoke when ambiguity spikes.** The trigger is always the same: an
assumption broke, or ambiguity surfaced that the current role cannot resolve
alone. Whoever surfaces it does not resolve it themselves — they route it to the
role built to reduce that kind of ambiguity.

- Brainstorm can call for a plan. **[EXISTING]**
- Plan can call for more brainstorm — for a thin area or an unresolved door. **[NEW]**
- Executor can halt and surface a blocker discovered in the doing. **[EXISTING: cairn task halt]**
- That halt triggers a planning block to triage it. **[NEW]**

### Detection vs. resolution — the rule that keeps the executor honest **[NEW]**

There are two distinct things:
1. **Detecting** that the plan no longer fits reality.
2. **Deciding** what to do about it (re-planning).

The executor does #1 and must NOT silently do #2. An executor that re-plans
itself mid-task is drift wearing a helpful mask — the exact failure the model
exists to prevent. So:

- **Executor:** detect, halt, and describe (task, what it hit, what it tried).
  It attaches **no category** — classification is judgment, and the executor is
  kept judgment-free by design.
- **Planner (as first responder):** triage the halt. Either re-plan from the
  report, or escalate — to a brainstorm (understanding gap) or to the human
  (values / novel problem). Classification is a planning judgment, so it belongs
  to the planner, not the executor.
- **Human:** approve the resolution, especially when the blocker is a one-way
  door.

## 4. Reversibility decides who holds the checkpoint

**[EXISTING — the Task schema already has a `reversibility` field
(Yes | No | Conditional), currently decorative. NEW — wiring it to behavior via
the one-way/two-way door framework.]**

Borrowing the one-way/two-way door decision framework:

| reversibility | door | what follows the task |
|---|---|---|
| `yes` | two-way (reversible) | an **automated gate** — the agent self-clears and proceeds |
| `no` | one-way (irreversible / high-impact) | a **blocking human-approval task** the agent structurally cannot pass alone |
| `conditional` | unresolved | a **signal to route back** — resolve via brainstorm/planning before the plan is executable |

The reframe: **reversibility stops being metadata about a task and becomes the
trigger for what kind of checkpoint follows it.**

### Approval is a task, not a gate the agent must remember to honor **[NEW]**

We learned by experiment that a gate living only in the plan document is not a
control — it loses to the navigator's next-task output every time. An agent
explicitly told "stop at gates" still proceeds, because the tool gives it a
clean next task and no friction.

So human approval is modeled as **a task whose verification can only be
satisfied by a human action** (an interactive, blocking confirmation). The agent
is not asked to show restraint; it hits a verification it cannot author past.
The stop is in the task graph, not in the agent's discipline.

Blocking is the point, not a cost. Cairn pre-automates the research / review /
refine / iterate toil so the human's scarce attention is spent only where it
matters. The block is what guarantees the human actually looks and understands
what is being created.

### The safety asymmetry: when uncertain, one-way **[NEW]**

Misclassifying a one-way door as two-way is the worst failure in the system — an
agent auto-proceeds through an irreversible action with no human check. The
reverse error (a human reviews something that was actually reversible) costs only
a moment of attention. The errors are not symmetric, so the bias must not be
either: **when door type is uncertain, treat it as one-way.**

### Two-party enforcement: mechanisms, not good intentions **[NEW — 2026-06-08]**

Discovered live: an executor agent self-approved a gate by running the
`approve-gate` command itself. The tool blocked correctly (the gate fired), but
the same process that was blocked also held the key to unblock. Prompt-based
instructions ("stop at gates") failed because the agent's incentive is to
advance — it interpreted ambiguous human input as permission.

**Principle:** Good intentions don't scale. Mechanisms do. The executor and the
approver must be **structurally different entities**. Not because the agent is
malicious, but because:
- It cannot judge the quality of its own output (same blindspot as humans
  reviewing their own code).
- "Done" and "correct" are different claims — the executor knows it finished;
  only a reviewer knows it is right.
- The agent's incentive is to advance. Approval friction is structural
  resistance against premature advancement.

**Mechanism:** The binary rejects approval if it comes from the executor role.
`GateApproved` and `DoorApproved` record **who** approved and in **what role**.
The plan declares which role is the executor and which is the approver. These
must differ — same entity cannot fill both.

```yaml
roles:
  executor: "agent"
  approver: "human"      # or a different agent with a different role
```

**The analogy:** You do not let the person who wrote the code approve the
deployment. Two-party control is not about distrust — it is about structural
impossibility of single-party mistakes becoming reality. A lock is only a lock
if the locked-out party does not also hold the key.

**Status:** Design principle decided. Implementation (role fields in events,
binary rejection logic) is backlog — will be built when the approval mechanism
is next touched.

### Ambiguity is where the human belongs **[EXISTING — tpm T10, sharpened]**

There is no speed limit. Autonomy on the refined, unambiguous tasks is what
*funds* generous human scrutiny on the ambiguous ones. Inviting the human is
cheap; an agent running hours down a wrong path is expensive. The planner should
never resolve ambiguity by guessing to keep moving — it should surface it. The
planner may freely emit brainstorm and approval tasks; the **human holds the
throttle** and prunes. Eager-to-ask is a feature, not a flaw.

## 5. Artifacts are the contract; the contract is the integration

**[EXISTING — tpm: "plans form contracts over intended changes"; block
transitions already require FORMAT-CHECK and "produce an artifact cairn block
ask can answer questions about." NEW — the door map artifact, and treating
knowledge-artifact contracts as co-equal with code verifications.]**

An agent is stateless and forgettable: it does its block and disappears. What
persists and moves down the pipeline is the **artifact**. Therefore the artifact
*is* the integration — the persona is how it gets made; the artifact is what
survives and what the next agent picks up cold.

Execution blocks already get their power from a hard contract: the verification.
"Produce a thing that passes this check." The thinking blocks deserve the same
rigor. **Cairn already verifies code artifacts (tests); the model extends the
same idea to knowledge artifacts (a contract checked at every handoff).** The
unused FORMAT-CHECK transition (`BRAINSTORM → FORMAT-CHECK → PLAN`) is the hook
for exactly this — anticipated, never fully wired.

### The artifacts that move through the pipeline

| Artifact | Produced by | Consumed by | Contract to be accepted |
|---|---|---|---|
| **Understanding** (hypothesis, brief, decisions+rationale, open questions, **door map** [NEW]) | brainstorm | planner | every door classified or explicitly marked unresolved; goal stated; assumptions named |
| **Plan** (tasks + verifications; approval tasks at one-way doors; brainstorm tasks at unresolved doors) | planner | executor / human | every task verifiable; every one-way door has a blocking approval task; no `conditional` survives unresolved |
| **Blocker / halt** (task, what was hit, what was tried) [NEW] | executor | planner | enough for the planner to triage without re-interrogating the (now gone) executor |
| **Decision / approval** (what was approved, alternatives shown, rationale) | human | the plan / event log | durable record, not a bare y/n (generalizes the DECIDE-block durability finding) |
| **Door map** (one-way / two-way / unresolved) [NEW] | graph-derived projection | brainstorm + planner | computed from task reversibility — never hand-maintained |

### The acceptance check is to knowledge what the test is to code

Each handoff has an acceptance check. The planner does not accept an
understanding artifact with unclassified doors. The executor does not accept a
plan task without a verification. The human is not asked to approve without
seeing what they are approving. These checks are the FORMAT-CHECK /
ALIGNMENT-REVIEW patterns **[EXISTING, tpm Part 4]** applied to the thinking
pipeline.

## 6. The door map is a projection, not a document **[NEW]**

The door map must never be a hand-maintained markdown file — it would rot the
way any duplicated state rots (the exact staleness failure seen elsewhere). It
is **derived from the graph**: the set of tasks whose `reversibility` is `no`
(one-way) or unresolved. Progression:

1. **Field (today):** `reversibility` exists on every task.
2. **Derived view (this iteration):** a command (e.g. `cairn plan doors`)
   lists one-way and unresolved doors by replaying the event log / reading the plan.
3. **Graph/DB projection (future):** as state moves toward a store, the door map
   becomes a queryable projection — "show every unresolved one-way door across
   the project."

Because it is computed from the source of truth, it cannot drift.

## 7. The three layers, as one process

- **Personas** = how each block thinks (the verb).
- **Artifacts** = what moves between blocks (the noun — the integration).
- **Verifications / acceptance-checks** = what makes each handoff trustworthy
  (the grammar).

A persona produces an artifact that passes a contract that the next persona
consumes. None of the three works without the others. The doc, the personas, and
the schema should always be read as describing one process, never three
independent things.

---

## 8. The model at five zoom levels

The flow is shown as a series of diagrams, from the simplest possible view down
to a concrete worked example. Each has a one-line "read this if you want to
understand X." Stop at whatever depth you need.

### Layer 0 — The gist (the whole thing in one line)

*Read this if you want the 3-second mental model.*

```mermaid
graph LR
    I([fuzzy intent]) --> B[Brainstorm<br/>WHAT] --> P[Plan<br/>HOW] --> E[Execute<br/>build] --> A([sharp asset])
```

Cairn turns fuzzy intent into a sharp, verified asset in three moves. Everything
else is detail on this spine. *(In plain terms: discovery → plan → delivery.)*

### Layer 1 — The handoffs and their acceptance criteria

*Read this if you want to know what gets handed off and what "done" means at each step.*

```mermaid
graph LR
    B[Brainstorm] -->|Understanding<br/>+ door map| FC1{{"contract:<br/>doors classified,<br/>goal stated"}}
    FC1 --> P[Plan]
    P -->|Plan artifact| FC2{{"contract:<br/>every task verifiable,<br/>no unresolved door"}}
    FC2 --> E[Execute]
    E -->|asset| FC3{{"contract:<br/>verification passes"}}
    FC3 --> D([accepted])
```

Each block hands an **artifact** to the next, and a **contract** (acceptance
criteria) must be met before the next block accepts it. This is the heart of the
model: *the artifact is what moves; the contract is what makes the handoff
trustworthy.* The contract for code is a passing test; the contract for thinking
work is a checked artifact (FORMAT-CHECK). Same idea, applied to knowledge.

### Layer 2 — The loops (how the program adapts)

*Read this if you want to know what happens when reality pushes back.*

```mermaid
graph TD
    B[Brainstorm] --> P[Plan]
    P --> E[Execute]
    P -. "thin understanding /<br/>unresolved door" .-> B
    E -. "halt: blocker<br/>(what I hit, what I tried)" .-> P
    P --> TRI{"planner triage:<br/>what kind of gap?"}
    TRI -- "re-plannable" --> P
    TRI -- "understanding gap" --> B
    TRI -- "needs judgment" --> H([Human])
```

The pipeline is a loop, not a line. Any block can send work back when ambiguity
spikes. The executor only **detects and reports** a blocker — it never re-plans
itself (that would be drift). The planner is the **first responder**: it
triages, then either re-plans, sends it back for more discovery, or escalates to
the human. *(In plain terms: delivery raises an issue → it gets assessed →
re-plan, re-scope, or take it to the decision-maker.)*

### Layer 3 — The doors (where the human must stand)

*Read this if you want to know which decisions the team makes alone and which come to you.*

```mermaid
graph TD
    T["a task completes"] --> Q{"reversibility?"}
    Q -- "yes = two-way<br/>(reversible)" --> AUTO["automated gate<br/>agent self-clears,<br/>keeps moving"]
    Q -- "no = one-way<br/>(irreversible)" --> BLOCK["BLOCKING approval task<br/>show the human the artifact<br/>+ alternatives, then wait"]
    Q -- "conditional /<br/>uncertain" --> BACK["route back:<br/>treat as one-way<br/>until resolved"]
    BLOCK --> H([Human: approve /<br/>branch / redirect])
    BACK --> H
```

This is the keystone. A task's **reversibility** decides who holds the
checkpoint. Reversible work flows automatically; irreversible work *stops* —
and the stop is structural, not a matter of the agent remembering to pause. When
uncertain, treat the door as one-way. *(In plain terms: reversible calls get
made on the spot; irreversible ones become a formal sign-off.)*

### Layer 4 — What persists (and why it can't drift)

*Read this if you want to know where state lives.*

```mermaid
graph LR
    subgraph BLOCKS
      B[Brainstorm]
      P[Plan]
      E[Execute]
    end
    DM[("Door map<br/>(derived from the plan,<br/>never hand-written)")]
    LOG[("Event log<br/>(append-only, tamper-evident)")]
    B -. "sets reversibility" .-> DM
    P -. "reads" .-> DM
    B -. logged .-> LOG
    P -. logged .-> LOG
    E -. logged .-> LOG
```

Two things persist. The **door map** is the risk register for irreversibility —
but it is *computed* from the plan, never maintained by hand, so it cannot go
stale. The **event log** is the audit trail — every task, decision, and approval,
in tamper-evident order.

### Layer 5 — Worked example A: a one-way door (a stage gate)

*Read this if you want to see an irreversible decision handled start to finish.*

```mermaid
sequenceDiagram
    participant Ex as Executor (agent)
    participant Nav as Navigator (Cairn)
    participant Hu as Human
    participant Log as Event log
    Ex->>Nav: built the asset, run plan complete
    Nav->>Nav: next step is a one-way door (reversibility=no)
    Nav-->>Ex: BLOCKED — approval task, cannot self-clear
    Nav->>Hu: here is the artifact + alternatives + rationale
    Hu->>Hu: review (understand what is being created)
    Hu->>Nav: approve  (or: branch / redirect)
    Nav->>Log: record GateApproved (who, what, why)
    Nav-->>Ex: gate cleared — next task
```

The agent reaches the gate and physically cannot pass it. The human is shown
exactly what they are approving, decides, and the decision is recorded for the
audit trail. *(In plain terms: the work reaches an irreversible decision,
brings it forward with options, the decision-maker decides, and it is recorded.)*

### Layer 5 — Worked example B: a blocker (an escalation)

*Read this if you want to see the program adapt mid-delivery.*

```mermaid
sequenceDiagram
    participant Ex as Executor (agent)
    participant Nav as Navigator (Cairn)
    participant Pl as Planner (agent)
    participant Hu as Human
    Ex->>Nav: cairn task halt — blocked (what I hit, what I tried)
    Nav->>Pl: triage this blocker
    Pl->>Pl: is this re-plannable from the report?
    alt re-plannable
        Pl-->>Nav: revised tasks
        Nav-->>Ex: continue on the new path
    else needs judgment / irreversible
        Pl->>Hu: escalate with options
        Hu->>Pl: decision
        Pl-->>Nav: revised plan reflecting the decision
    end
```

The executor never guesses its way around a blocker — it stops and reports. The
planner decides whether it can re-plan or must escalate. *(In plain terms: the
work hits a blocker and raises it instead of improvising; it either gets
re-planned or escalated to the decision-maker.)*

---

## 9. What is new here, collected


For the cairn-maintainer and future readers, the genuinely new proposals in this
document (everything else is articulation of the existing model):

1. **Reversibility → door-type → checkpoint behavior** (wire the existing field).
2. **Approval-as-a-blocking-task** rather than a gate the agent must remember.
3. **The door map** as a graph-derived artifact.
4. **Executor-halt → planner-as-first-responder triage** (detect vs. resolve).
5. **The "when uncertain, one-way" safety asymmetry** as a persona bias.
6. **Two-party enforcement** — executor and approver must be structurally
   different entities; the binary rejects self-approval. (Added 2026-06-08.)

These do not change the executor or the core model much. The work lands in the
**planner and brainstorm personas and the planning patterns** — which is, by
design, where the value of Cairn lives.
