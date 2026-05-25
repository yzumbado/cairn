---
# Block Transitions
# Required transitions between block types. Enforced by FORMAT-CHECK.
---

# Block Transition Rules

## Required transitions

```
BRAINSTORM → FORMAT-CHECK → PLAN
RESEARCH   → FORMAT-CHECK → PLAN
SPIKE      → FORMAT-CHECK → PLAN
BUILD      → FORMAT-CHECK → VERIFY  (non-deterministic verifications only)
EXPERIMENT → FORMAT-CHECK → DECIDE
```

## Notes

- FORMAT-CHECK validates that the output artifact of the preceding block
  conforms to its template (required fields present, format correct).
- BUILD blocks with deterministic verifications (command + expected_exit)
  do not require FORMAT-CHECK — the verification command is the check.
- GATE blocks are human checkpoints — no automatic transition applies.
