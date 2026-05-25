---
# Commit Message Template
# Required format for all Cairn commits. Validated by COMMIT-CHECK blocks.
required_fields:
  - summary
  - why
  - considered
  - verified_by
  - depends_on
  - invalidates
  - next
  - co_authored_by
---

# Commit Message Format

```
[BLOCK_TYPE-ID] short imperative summary (≤72 chars)

WHY: 1-3 sentences on intent

CONSIDERED:
  - Alternative A: rejected because ...

VERIFIED_BY: <task ID or N/A>
DEPENDS_ON: <prior block IDs whose outputs were consumed>
INVALIDATES: <prior assumptions superseded, or NONE>
NEXT: <what this enables or what happens next>

Co-Authored-By: <agent> <noreply@anthropic.com>
```

## Field Rules

- **Summary**: imperative mood, ≤72 chars, prefixed with [BLOCK_TYPE-ID]
- **WHY**: explain intent, not mechanics
- **CONSIDERED**: at least one alternative with rejection reason
- **VERIFIED_BY**: reference a real VERIFY task ID, or N/A for non-code commits
- **DEPENDS_ON**: prior commit block IDs whose outputs this commit consumes
- **INVALIDATES**: prior assumptions this commit supersedes, or NONE
- **NEXT**: what this commit enables or what happens next
- **Co-Authored-By**: agent identity
