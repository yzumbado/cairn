# DECISION-3.b1: Observation pattern for cairn plan current

## Options considered

- **A) Minimal output (current):** Task ID, title, instructions, verification.
  Agent must call multiple commands and read persona files to get full context.
- **B) Full observation (chosen):** Single command delivers world, role,
  challenge, tools, win condition, signal completion. Agent gets everything
  in one shot — like a text game level load.
- **C) Orchestrator mode:** Cairn drives the loop, calls the agent, agent
  never runs cairn commands. Purest form but requires platform integration.

## Chose: B (full observation pattern)

## Rationale

LLMs are trained on text game interaction patterns (TextWorld, Zork, MUDs,
interactive fiction). The universal pattern: engine delivers observation,
agent produces action. Agents that receive structured observations with
explicit available actions outperform agents that must discover their
action space (Microsoft Research TextWorld, 2019).

The ReAct loop (Yao et al., 2022) confirms: incomplete observations cause
agents to hallucinate missing information — which is drift. The observation
must be complete enough for the agent to reason without fetching more context.

Empirical validation: the human reviewer in this session has been running
this exact pattern manually — delivering context, role, constraints, and
verification criteria per task. The agent (Kiro) did not drift. Cairn
automates what the human already does.

Option C is the ideal end state but requires platform integration beyond v0.
Option B gives 80% of the value with no new architecture.

## Design

cairn plan current outputs:
  - WORLD: project name, hypothesis, progress summary
  - ROLE: persona role card matched to block_type
  - CHALLENGE: task instructions (full)
  - TOOLS: available cairn commands for this block type
  - WIN CONDITION: verification spec in human-readable form
  - SIGNAL COMPLETION: explicit instruction to run cairn plan complete

Block-type → persona mapping:
  - BUILD, VERIFY → plan-executor
  - DECIDE, GATE → cairn-maintainer
  - BRAINSTORM → plan-author
  - PLAN → planner
  - RESEARCH, EXPERIMENT → plan-executor

After completion, agent calls cairn plan current again for next observation.
Gates are presented by cairn plan current when all tasks in a goal are done.

## Sources

- Microsoft Research TextWorld (2019): structured observations improve agent performance
- ReAct Loop (Yao et al., 2022): observe-think-act, complete observations prevent hallucination
- Session observation: human reviewer running this pattern manually with zero drift

## Date: 2026-05-25
## Task: post-G3b design decision
