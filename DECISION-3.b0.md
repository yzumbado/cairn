# DECISION-3.b0: cairn block ask specification

## Options considered

- **A) Minimal spec (just algorithm):** rejected because ambiguity in output
  format and edge cases would require rework during implementation.
- **B) Full spec with contract (chosen):** defines input, scope, algorithm,
  output format, edge cases, latency target. No ambiguity left for T-3b.

## Chose: B (full spec with contract)

## Rationale

The spec is the contract T-3b implements. Writing it before coding prevents
inventing behavior during implementation. The spec answers every question
an implementer would ask: what to search, how to rank, what to output,
what to do on zero/multiple matches, what to log.

## Artifact: docs/specs/block-ask-spec.md

## Date: 2026-05-25
## Task: DECIDE-3.b0
