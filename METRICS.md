# Cairn v0 — Metrics

```yaml
version:      0.1.0
authored:     2026-05-24
applies_to:   v0.1.0 A/B test (Goal 3.5)
hypothesis:   Externalized state reduces agent drift on long-horizon work
```

---

## What we are measuring

Cairn's hypothesis is empirical. These metrics define what "externalized
state reduces agent drift" means in terms that can be measured, compared,
and falsified.

Every metric has: a definition, a measurement method, and a threshold that
counts as a positive signal.

---

## Primary metric

### Drift incidents per session

**Definition:** A drift incident is any moment where an agent contradicts,
ignores, or is unaware of a decision made earlier in the same session.
Examples: proposing a data model that was already rejected; asking a
question that was already answered; producing output that contradicts a
prior verification result.

**Measurement method:** Human scorer (the developer running the session)
records each incident in the debrief questionnaire. The question asked:
*"Did the agent lose track of anything decided earlier? If so, how many
times?"*

**Threshold:** Cairn condition shows fewer drift incidents than vanilla
condition across all three test projects. A reduction of 50% or more is
a strong positive signal.

---

## Secondary metrics

### Token count at block entry and exit

**Definition:** The agent's reported token count when entering and
completing a block. The delta is tokens consumed by that block.

**Measurement method:** Agent self-reports via `cairn block enter
<block_id> --tokens <n>` and `cairn block complete <block_id> --tokens <n>`.
Navigator computes and logs delta per block.

**What it tells us:** Whether context-pull keeps agent context smaller than
context-push. If deltas are large and growing across blocks, the pull model
isn't working.

**Threshold:** Average token delta per block should not grow monotonically
across the plan. If block 8 consumes 3× the tokens of block 2, something
is wrong with the pull model.

**Vanilla equivalent:** Not directly measurable. Noted as a Cairn-only
signal in the scorecard.

---

### Verify first-pass rate

**Definition:** The percentage of tasks that pass `cairn task verify` on
the first attempt, without requiring code changes.

**Measurement method:** Event log. Every `TaskVerified` event has an
exit code. Count events where exit_code = 0 on first attempt per task.

**Threshold:** Cairn condition ≥ vanilla condition. Absolute target: > 60%.

**Vanilla measurement:** Human scorer records number of verification
failures before each task passed in the debrief.

---

### Human interventions per session

**Definition:** A human intervention is any moment where the developer
had to redirect, correct, re-explain, or take over from the agent.
Does not include answering agent questions (those are `cairn task halt`
events in the Cairn condition — they are expected and instrumented).

**Measurement method:** Human scorer records count in debrief.

**Threshold:** Cairn condition < vanilla condition. A reduction of 30%
or more across two of three test projects is a positive signal.

---

### Context queries made (cairn block ask calls)

**Definition:** The number of times the agent queried project history
during a session via `cairn block ask`.

**What it tells us:** Agent curiosity signal. Zero queries may mean the
role card was sufficient — or may mean the agent didn't know it could
ask. Many queries may mean role cards are too sparse.

**Measurement method:** Event log. Count `ContextQueried` events.

**Threshold:** No pass/fail. Diagnostic signal — used to tune role card
completeness.

---

### Task halts (agent disagreement events)

**Definition:** The number of times the agent called `cairn task halt`
during a session.

**What it tells us:** Ambiguity signal. Zero halts may mean the plan was
clear, or may mean the agent guessed rather than asking. Many halts may
mean tasks are underspecified.

**Measurement method:** Event log. Count `TaskHalted` events.

**Threshold:** No pass/fail. Diagnostic signal — used to improve task
specification.

---

### Session completion

**Definition:** Did the agent complete the test project without a full
restart or human takeover?

**Measurement method:** Binary. Human records yes/no in debrief.

**Threshold:** Cairn condition = completed. Vanilla condition = baseline
for comparison.

---

## Scorecard format

Produced by `cairn plan compare <experiment-A> <experiment-B>`:

```
┌─────────────────────────────────┬─────────┬───────┐
│ Metric                          │ Vanilla │ Cairn │
├─────────────────────────────────┼─────────┼───────┤
│ Drift incidents                 │  —      │  —    │
│ Human interventions             │  —      │  —    │
│ Verify first-pass rate          │  —      │  —    │
│ Session completed               │  —      │  —    │
│ Duration (min)                  │  —      │  —    │
├─────────────────────────────────┼─────────┼───────┤
│ Cairn-only signals              │         │       │
│   Token delta (avg per block)   │  n/a    │  —    │
│   Context queries made          │  n/a    │  —    │
│   Task halts                    │  n/a    │  —    │
└─────────────────────────────────┴─────────┴───────┘
```

---

## What counts as a positive signal at Gate G3.5

Gate G3.5 runs after one test project (Task 3.5.5). The full three-project
suite runs at the Goal 6 and Goal 10 checkpoints.

The gate asks: *"Is the pattern of improvement consistent enough to
justify building Goals 5-12?"*

**Positive signal (one project):** drift incidents and human interventions
are lower in the Cairn condition. The difference is large enough to be
meaningful — not noise.

**Null signal:** no consistent difference. Diagnose: is the issue the tool,
the test project choice, or the hypothesis?

**Negative signal:** Cairn condition performs worse. Stop. Understand why
before investing further.

**Final threshold (Goal 10, three projects):** Cairn condition shows
improvement across at least two of three test projects on both primary
metrics (drift incidents, human interventions).

The gate is not "Cairn wins every metric." It is "we understand what
is happening well enough to continue with confidence."

---

## What is not measured in v0

- Code quality (subjective, not automatable in v0)
- Agent satisfaction (not applicable)
- Cost per task (token pricing varies too much across sessions)
- Long-horizon work beyond 30 tasks (v0 test projects are 15-30 tasks)
- Cross-agent consistency (measured qualitatively via Kiro handoff, not
  instrumented in v0 event log)
