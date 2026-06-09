---
kb_id: staleness-design-001
title: "Staleness Detection — Design Decisions"
topic: How Cairn detects when KB files have changed
version: "0.1.0"
authored: "2026-06-09"
source_block: T-1.1 (plans/staleness/)
---

# Staleness Detection Design

## Decision Summary

Three spikes resolved for v0 staleness detection.

### SPIKE-1: What to hash

**Decision:** Hash all files matching `.cairn/kb/*.md`.

**Considered:**
- Hash verification targets referenced in plan tasks → too coupled to plan
  structure; requires parsing verification commands to extract file paths.
- Hash all files in the repo → too broad; most files are irrelevant to plan
  assumptions.
- Hash `.cairn/kb/*.md` only → these are the knowledge-base entries that plans
  and personas reference. A changed KB entry means any plan referencing it may
  be operating on outdated assumptions.

**Why this wins:** KB entries are the minimum set whose staleness matters for
plan correctness. They are the "memory" the tool manages. Simple glob, no
dependency graph needed. Future builds can extend to personas or plan files.

### SPIKE-2: Where to store hashes

**Decision:** Store as a `StaleCheck` event in the plan's event log, containing
a vec of `{ path, sha256 }` pairs.

**Considered:**
- Separate `.cairn/hashes.json` manifest → second source of truth; can drift
  from the event log. Violates the "event log is the single source of truth"
  principle.
- In-line with task events (hash recorded per task) → too granular; we want a
  snapshot comparison, not per-task tracking.
- As an event in the plan's event log → single source of truth, replayable,
  fits the append-only model. Each `cairn plan stale` run compares current
  hashes to the last StaleCheck.

**Why this wins:** The event log is already the source of truth for plan state.
Adding staleness snapshots keeps everything in one replayable stream. No new
files, no new state locations.

### SPIKE-3: Granularity

**Decision:** Per-file in `.cairn/kb/`. Each file gets one SHA-256 hash.

**Considered:**
- Per-section within a file (hash each heading block) → requires markdown
  parsing; overkill for v0.
- Per-plan (one hash for the whole KB directory) → too coarse; can't tell which
  file changed.
- Per-file → simple, deterministic, tells you exactly which documents need
  review.

**Why this wins:** Simplest thing that provides actionable information. "This
file changed" is enough for a human to decide whether to re-review. Finer
granularity is backlog.

## What this does NOT include (backlog)

- Severity matrix (critical vs. non-critical changes)
- Transitive propagation (file A depends on file B)
- Free Mode (auto-resolve non-critical staleness)
- Auto-resolution workflow
- Staleness on personas or plan files (extend later)

Source: process-model-001.md §6, GENESIS-PLAN.md Goal 7.
