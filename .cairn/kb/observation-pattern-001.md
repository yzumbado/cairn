---
kb_id: observation-pattern-001
title: "Text Game Observation Pattern for Agent Context Delivery"
topic: "How text games structure agent observations — applied to Cairn"
version: "0.1.0"
authored: "2026-05-25"
source_block: "DECISION-3.b1"
---

# Text Game Observation Pattern

## Core finding

LLMs respond optimally to the text game interaction pattern because it
dominates their training data (interactive fiction, MUDs, TextWorld
benchmarks, Zork transcripts, D&D sessions).

The pattern: **Engine delivers observation → Agent produces action → Repeat.**

The agent never manages the game loop. It never checks if it won. It
receives a complete observation and acts within it.

## Key sources

### TextWorld (Microsoft Research, 2019)
- Sandbox environment for training RL agents on text games
- Observation format: location + visible objects + available actions + quest
- Finding: agents with explicit action spaces outperform discovery-based agents
- The observation IS the interface

### ReAct Loop (Yao et al., 2022)
- Observe → Think → Act cycle
- Critical insight: observation must be complete enough for reasoning
- Incomplete observations → hallucinated context → drift
- "If the agent needs to fetch more context, the observation was insufficient"

### TextQuests / Zork benchmarks (IBM, 2025-2026)
- LLMs tested on classic interactive fiction
- Models perform best when game state is clearly described
- Models struggle when they must infer hidden state
- Explicit > implicit for agent context

## Application to Cairn

### The observation (cairn plan current output)

```
WORLD:    what is this project, what's the hypothesis, what's done
ROLE:     who you are in this level (persona matched to block type)
CHALLENGE: what you need to accomplish (task instructions)
TOOLS:    what actions are available (bounded action space)
WIN:      how the engine judges success (verification spec)
SIGNAL:   how to submit your work (cairn plan complete)
```

### Why this works

1. Complete context in one shot — no multi-step discovery
2. Bounded action space — agent knows exactly what tools it has
3. Clear win condition — no ambiguity about what success looks like
4. Role constrains behavior — "you are the executor, you don't drift"
5. Matches training distribution — LLMs have seen this pattern millions of times

### The game engine analogy

- Navigator = game engine (runs the game, doesn't play it)
- Block = level (self-contained challenge)
- Persona = character class (constrains behavior)
- cairn plan current = level load screen
- cairn plan complete = submit/check answer
- cairn block ask = examine/inspect (query the world)
- cairn task halt = call for help (genuine blockers only)

## Open questions

- Does the game framing measurably reduce drift vs. a plain task description?
  (Testable at G3.5 A/B test)
- Should framing be configurable for A/B testing different presentations?
  (Deferred to post-G3.5 if signal is positive)
- What is the minimum observation that prevents drift?
  (Empirical — measure at G3.5)
