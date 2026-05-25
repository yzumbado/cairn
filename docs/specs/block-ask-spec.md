# cairn block ask — Specification

## Input

Natural language query string passed as CLI argument:
```
cairn block ask "<question>"
```

## Scope

Searches the following sources (agent does not know which it queries — it just asks and gets answers):

1. **Event log payloads** — all events in `.cairn/events.log`, searchable fields:
   - DecisionRecorded: task_id, options, chose, because
   - TaskHalted: task_id, question
   - TaskResolved: task_id, answer
   - PlanInitialized: plan_id

2. **Brainstorm artifacts** — all `.md` files in `.cairn/brainstorms/`, searchable fields:
   - YAML frontmatter (all fields)
   - Markdown body text

3. **Knowledge base entries** — all `.md` files in `.cairn/kb/`, searchable fields:
   - YAML frontmatter (all fields)
   - Markdown body text

## Algorithm

Keyword/substring search (per DECISION-3.0):

1. Tokenize query into lowercase terms (split on whitespace)
2. For each searchable document (event payload, brainstorm file, KB file):
   - Convert searchable text to lowercase
   - Score = count of query terms found in the document text
3. Rank documents by score (descending)
4. Return highest-scoring document with its source reference

## Output format

### Match found
```
[source: <filename>#<section-or-line>]
<excerpt, max 500 characters>
```

For event log matches, source is: `events.log#event-<index>`
For file matches, source is: `<relative-path>#<first-matching-line>`

### Zero matches
```
No context found for: <query>
```

### Multiple matches
Return top match, append:
```
(N other results found)
```

## Event logging

**Always** append a `ContextQueried` event regardless of match count:
```json
{"type": "context_queried", "query": "<original query>", "result_ref": "<source ref or 'none'>"}
```

## Latency target

< 500ms for plans up to 500 events + 50 KB/brainstorm files.

## Constraints

- Read-only: never mutates plan state
- Does not require an active block (can be called anytime)
- UTF-8 files only — skip binary/non-UTF8 files gracefully
