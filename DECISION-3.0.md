# DECISION-3.0: v0 query algorithm for cairn block ask

## Options considered

- **A) Keyword/substring search** — simple, no dependencies, deterministic
- **B) TF-IDF ranking** — better relevance, adds complexity
- **C) LLM-powered search** — best relevance, adds latency + cost, external dependency

## Chose: A (keyword/substring search)

## Rationale

Agents query for specific field values ("what is the hypothesis", "what did
we decide about X"). Substring matching is sufficient for this use case.
Complexity of TF-IDF or LLM search is not justified until v0 proves its
value. No external dependencies, deterministic results, fast execution.

## Date: 2026-05-25
## Task: DECIDE-3.0
