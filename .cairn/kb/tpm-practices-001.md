---
kb_id:        tpm-practices-001
title:        TPM and Agentic Planning Best Practices
version:      0.1.0
authored:     2026-05-24
source:       RESEARCH block, pre-plan session (cairn-genesis)
last_updated: 2026-05-24
open_questions:
  - How many review passes per build block is optimal before diminishing returns?
  - What is the right time-box for a spike in a 15-task plan vs. a 70-task plan?
---

# TPM and Agentic Planning Best Practices

## Context

This KB entry synthesizes research on Technical Program Manager (TPM) best
practices, agile iteration planning, and agentic AI workflow patterns. It is
the source material for the planner persona.

The core insight driving this research: in agentic work, **quality is the
constrained resource — not developer time, not knowledge.** Agents can
generate and research at near-zero marginal cost. The bottleneck is
correctness. Plans should be structured to defend quality, not to save time.

---

## Part 1: TPM Planning Principles

### What senior TPMs actually do

From research into FAANG-level TPM practice and program management frameworks:

**Helicopter view.** TPMs maintain visibility across the whole program — risks,
assumptions, issues, dependencies (RAID). They see what individual contributors
can't see: the interaction between parallel work streams, the assumption that
three teams are all making simultaneously.

**Bring order to chaos.** Principal TPMs operate in environments where goals
or technical paths are highly uncertain. Their job is to make uncertainty
legible — name the unknowns, structure the investigation, reduce ambiguity
before it becomes a blocker.

**Outcome-focused, not output-focused.** TPMs track whether the work is moving
toward the intended benefit, not just whether tasks are completing. They course-
correct the program plan if the current approach is not producing expected
results.

**Think ahead.** A strong TPM thinks a few steps into the future on behalf
of the team — structuring work so that the next phase's inputs are ready
before they're needed.

**Proactive risk mitigation.** Anticipate blockers before they become
emergencies. A risk identified in planning costs one conversation. A risk
discovered in production costs a sprint.

---

### How TPMs structure work with unknowns

**Name unknowns explicitly.** Every assumption that could be wrong is a risk.
Every "we'll figure it out" is a spike candidate. Unknown things should appear
in the plan as named items to investigate, not as gaps.

**Spikes for unknowns.** An Agile spike is a time-boxed investigation:
- Input: a specific question or unknown
- Time-box: explicit (prevents unlimited exploration)
- Output: a finding — what we learned, what we decided, what is still open
- The spike produces knowledge, not software

Spikes produce KB entries. The KB accumulates. Future plans that hit the
same unknown query the KB instead of spiking again.

**Design review before implementation.** Review the design against existing
decisions, constraints, and the hypothesis before writing code. Misaligned
designs caught before implementation cost nothing. Misaligned implementations
caught after cost a full rewrite.

**Validation order matters.** Fast, deterministic checks run first. Slow,
judgment-based checks run after. Don't ask an LLM to evaluate alignment if
the format hasn't been validated yet — garbage in, judgment out.

---

## Part 2: Agentic Workflow Patterns

### What 2026 research says about quality in agentic systems

**Plan-Execute-Verify loop.** The dominant pattern for reliable agentic work:
plans form contracts over intended changes, execution applies them in a bounded
scope, verification uses deterministic sensors and reviewer agents to decide
whether the state should be accepted, revised, or escalated.

**Layered verification.** Deterministic checks (linters, tests, schema
validators) run first. Judgment checks (critic agents, alignment reviewers)
run after. This ordering prevents wasting LLM reasoning on structurally
invalid outputs.

**Agents struggle with meta-level sequencing.** Research finding: agents
are good at executing bounded tasks but struggle with decisions about workflow
sequencing. A conventional, rule-based workflow engine (like Cairn) works
better for phase transitions and dependency management.

**Traceability enables improvement.** Logging intermediate reasoning chains
and decisions is essential for debugging and for improving future agent
behavior. You cannot improve what you cannot observe. Every decision logged
is a future query answered.

**Self-reflection is cheap.** Agents can critique their own output at near
zero cost. A reflection pass ("find issues in what I just produced") before
marking something complete consistently improves quality. Tight feedback
loops are a feature, not overhead.

**"No issues found" is a valid output.** Review passes should not be
pressured to find problems. An agent that hallucinates issues to justify
its existence is worse than an agent that honestly reports "reviewed, no
changes needed." The plan should normalize empty review results.

---

## Part 3: Tenets Extracted

These are the finite principles the planner operates on:

**T1. Quality is the constrained resource.**
Structure work to defend quality. Do not optimize for speed of generation.
Reviews, checks, and validation passes are not overhead — they are the work.

**T2. Name unknowns before building.**
Every assumption that could be wrong appears in the plan as a named
investigation. No "we'll figure it out later." Later has a task number.

**T3. Fail fast on the riskiest things first.**
Order work so that the most dangerous assumptions are tested earliest.
If the hypothesis is wrong, better to know after Goal 1 than after Goal 10.

**T4. Design review precedes implementation.**
A review block appears before the build block for any significant design.
The reviewer checks alignment with prior decisions, constraints, and the
hypothesis. If it's wrong, the design changes — not the implementation.

**T5. Layered verification: deterministic before judgment.**
Format checks and schema validation run before alignment reviews.
Test suites run before critic agents. Fast-and-certain before slow-and-nuanced.

**T6. Reviews may produce no changes. That is correct behavior.**
An honest "no issues found" is better than hallucinated improvements.
The plan does not pressure reviewers to find something.

**T7. Documentation is a deliverable.**
Doc sync tasks appear in the plan. Documentation does not happen at the
end; it happens at defined checkpoints as the work progresses.

**T8. Observability is not optional.**
Every decision, query, verification, and halt is logged. If a thing
happened and wasn't logged, it didn't happen as far as future agents know.

**T9. The plan knows what it doesn't know.**
Open questions appear in the plan as spike tasks. A plan with no open
questions is either perfect or lying. Most plans are not perfect.

**T10. Human gates are for genuine judgment, not routine review.**
Routine checks, format validation, alignment reviews — LLMs execute these.
Human gates appear where the decision requires values, priorities, or
context that cannot be encoded in a review block.

---

## Part 4: Block Patterns

These are the review and investigation patterns the planner inserts into
plans. They are configurations of existing Cairn block types, not new types.

### SPIKE (subtype of RESEARCH)
```yaml
block_type: RESEARCH
pattern:    spike
time_box:   "<duration>"
question:   "<specific unknown to resolve>"
output:     finding artifact → KB entry
valid_outputs:
  - "We learned X, proceeding with Y"
  - "We learned X, this changes the plan: Z"
  - "Still unknown. Spike extended / escalate to human."
```

### FORMAT-CHECK (subtype of VERIFY)
```yaml
block_type: VERIFY
pattern:    format_check
input:      "<artifact to check>"
against:    "<schema or format spec>"
output:     pass / fail + issues list
valid_outputs:
  - "Conforms. No issues."
  - "Does not conform. Issues: [list]"
runs:       deterministic first, then LLM for ambiguous cases
```

### ALIGNMENT-REVIEW (subtype of VERIFY)
```yaml
block_type: VERIFY
pattern:    alignment_review
input:      "<artifact to review>"
against:    "<prior decisions, constraints, hypothesis>"
output:     aligned / misaligned + specifics
valid_outputs:
  - "Aligned with prior decisions. No changes needed."
  - "Misaligned on: [specific points]. Proposed resolution: [...]"
note:       "No changes needed" is a valid and expected output.
```

### BUG-SCAN (subtype of VERIFY)
```yaml
block_type: VERIFY
pattern:    bug_scan
input:      "<artifact or code to scan>"
scope:      "<what to look for: edge cases, anti-patterns, security, logic>"
output:     issues found (may be empty) + severity
valid_outputs:
  - "No issues found."
  - "Issues found: [list with severity]"
can_repeat: true  # cheap to run multiple times
```

### DOC-SYNC (subtype of BUILD)
```yaml
block_type: BUILD
pattern:    doc_sync
input:      "<recent changes to reflect>"
output:     updated documentation artifacts
checkpoint: "<when this runs in the plan — after milestone, not at end>"
```

### COMMIT-CHECK (subtype of VERIFY)
```yaml
block_type: VERIFY
pattern:    commit_check
input:      "<draft commit message>"
against:    ".cairn/templates/commit.md"
output:     pass / fail + issues list
valid_outputs:
  - "Conforms. No issues."
  - "Does not conform. Issues: [list]"
runs:       before every git commit task
isolation:  block boundary enforces context — same agent enters VERIFY
            role with only the draft message and template as input.
            This is not agent self-review mid-task; it is a structured
            block with defined input/output and a logged result.
```

### CODE-REVIEW (subtype of VERIFY)
```yaml
block_type: VERIFY
pattern:    code_review
input:      "<code artifact or module to review>"
against:    ".cairn/kb/rust-conventions-001.md (or relevant conventions KB)"
output:     issues found (may be empty) + severity
valid_outputs:
  - "No issues found."
  - "Issues found: [list with severity]"
runs:       at gate checklists after major build clusters
note:       deterministic layer (clippy, rustfmt) runs first.
            CODE-REVIEW checks project-specific conventions that
            automated tools do not enforce.
```

### BLOCK TRANSITION (FORMAT-CHECK between blocks)
```yaml
# Required transitions — FORMAT-CHECK block validates artifact before next block starts
BRAINSTORM  →  FORMAT-CHECK  →  PLAN
RESEARCH    →  FORMAT-CHECK  →  PLAN
SPIKE       →  FORMAT-CHECK  →  PLAN
BUILD       →  FORMAT-CHECK  →  VERIFY   # non-deterministic verifications only
EXPERIMENT  →  FORMAT-CHECK  →  DECIDE

# The contract: produce an artifact that cairn block ask can answer questions about
# Templates stored in: .cairn/templates/<artifact_type>.md
```

### PLAN block (block type: PLAN)
```yaml
block_type: PLAN
persona:    planner
input:      brainstorm artifact / research findings / spike output
output:     updated plan structure (tasks, goals, spikes, review loops)
            open_questions: decisions surfaced via cairn task halt
triggers:   follows BRAINSTORM, RESEARCH, or SPIKE
human:      only via cairn task halt for genuine decision points
```

### HYPOTHESIS-CHECK (subtype of VERIFY)
```yaml
block_type: VERIFY
pattern:    hypothesis_check
input:      "<deliverable to evaluate>"
hypothesis: "<the claim being tested>"
output:     supported / not supported / inconclusive + explanation
runs_at:    after each A/B test, after each goal milestone
```

---

## Open Questions

- What is the right cadence for BUG-SCAN within a goal? After every task?
  After every build cluster?
- When does a SPIKE escalate to a human gate? What criteria?
- How many ALIGNMENT-REVIEW passes per design before the cost exceeds
  the benefit?
- Should KB entries be queryable cross-project in v0, or strictly
  project-local?
