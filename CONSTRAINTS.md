# Cairn v0 — Constraints

```yaml
version:      0.1.0
authored:     2026-05-24
applies_to:   v0.1.0
```

These are the explicit limitations of Cairn v0. They are not bugs or
omissions — they are named decisions. Future versions may lift them.
Until then, they are the walls.

---

## Execution model

**Single-agent only.**
v0 assumes one agent works on one task at a time. There is no coordination
layer, no locking, and no conflict resolution. If two agents write to the
event log simultaneously, the log will corrupt silently.

**Sequential task execution.**
Tasks execute in the order the navigator presents them. Parallel block
execution is not implemented in v0 and is backlog. Do not add a PARALLEL
block type during execution — it is not in the v0 schema.

**No cross-plan dependencies.**
A task in one plan cannot depend on an artifact from a different plan.
Single-plan scope only in v0.

---

## Event log

**No concurrent writes.**
The event log is an append-only JSONL file. It has no write locking in v0.
Do not run two cairn processes against the same project simultaneously.

**O(n) replay.**
On startup, cairn replays the full event log to rebuild in-memory state.
This is acceptable up to approximately 500 events. Beyond that, replay
time will become noticeable. Snapshots are the solution — they are
backlog for a post-v0 release.

**No plan migration.**
v0 plan files and event logs are not forward-compatible with future
versions of cairn. Breaking changes are expected between v0 and v1.
Do not rely on v0 plans surviving a major version upgrade.

---

## Agent platform

**No auto-detection.**
cairn does not attempt to detect which agent platform is running it.
Where the platform is relevant (adapter behavior, CAIRN.md content),
use the `--agent` flag explicitly.

**Agent-agnostic formats.**
All data formats cairn produces — YAML plan files, JSONL event log,
markdown artifacts — are plain and readable by any tool, any agent,
any language. No vendor-specific encoding, no platform-specific
instructions embedded in data.

**Developed with Claude Code; tested with Kiro.**
v0 was planned using Claude Code (sessions 2026-05-22 and 2026-05-24).
Execution of the plan begins with Kiro on a separate machine with no
prior context. This is the first cross-agent validation of the format.
If Kiro cannot follow the plan cold, the format has failed.

---

## Features explicitly out of scope for v0

These are backlog items. Do not implement them in v0 under any
circumstances, regardless of how natural they seem during execution.

- Parallel block execution (PARALLEL block type)
- Cross-plan artifact dependencies  
- Event log snapshots / compaction
- Plan migration tooling
- Multi-agent coordination
- Real-time plan synchronization
- Plan composition (importing one plan into another)
- Auto-detection of agent platform
- Forward-compatibility guarantees

When tempted to add one of these: log it in the backlog (GENESIS-PLAN.md
already has a backlog section), and move on.

---

## Known performance cliffs

**Event log replay at scale.**
With ~100 events: imperceptible. With ~500 events: noticeable (<5s
acceptable). With ~1000+ events: requires snapshots to stay usable.
v0 test plans are expected to stay well under 500 events.

**DAG memory at scale.**
petgraph in-memory DAG is rebuilt on each startup. At 100-task plans
this is fine. At 1000+ tasks it becomes a concern. Not a v0 problem.

---

## Not constraints (clarifications)

**Rust-only implementation.**
This is a choice, not a constraint. Strong typing, zero-cost abstractions,
and compile-time correctness are design values, not limitations.

**YAML plan files.**
YAML is readable by humans and agents. It is the correct format for
plans. JSON is for the event log (append-friendly, line-delimited).
These formats are intentional.

**No GUI in v0.**
Cairn is a CLI tool. Visualization (Goal 9) produces static outputs
(Mermaid, Cytoscape.js). No interactive GUI in v0.
