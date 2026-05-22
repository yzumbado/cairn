# Cairn — Genesis Plan v0.1.0-draft

```yaml
plan_id: cairn-genesis
plan_version: 0.1.0-draft
target_agent: claude-code
created: 2026-05-22
authored_by: Yoel Zumbado + Claude Opus 4.7 (chat session)
license: Apache-2.0
status: ready_for_execution
```

---

## How to read this plan

You are an agent (most likely Claude Code) about to execute this plan. Before you do anything else, read this section carefully.

**This document defines a real piece of software to be built.** It is not aspirational. Every claim is a task with a verifiable outcome. Your job is to execute the tasks in order, verify each one, and stop at the human gates for review.

**Read order:**

1. This "How to read" section — orientation
2. "What Cairn is" — the project's purpose
3. "Hypothesis and what success looks like" — the empirical claim being tested
4. "Starting state" and "Expected output state" — preconditions and success criteria
5. "Out of scope" — what this plan deliberately does not do
6. "Brainstorm context" — compressed reasoning from the design conversation
7. **Goals 1-4 in detail** — these you execute directly from this file
8. **Goals 5-12 in summary** — these you translate into Cairn's own format during Goal 4
9. "Backlog" — deferred items, for context not execution
10. "Glossary" — terms used across the plan

**Critical execution rules:**

- **Gates are non-negotiable halts.** When you reach a Gate, stop. Present results. Wait for explicit human approval (the word "APPROVE" or equivalent) before proceeding. Do not "be helpful" by continuing. The gate is the safety mechanism.
- **One task at a time.** Complete a task, verify it passes, commit, then move to the next. Do not batch tasks.
- **Verifications are commands, not opinions.** Every task has a verification spec. Run the command, capture the result, record it. Do not declare success without running the check.
- **If something is ambiguous, halt and ask.** Better to pause for 5 minutes than to drift for an hour. Halting is not failure; it is good agent behavior.
- **Structured commit messages required.** See the "Commit message template" section. Every commit follows this format.
- **You are bootstrapping the tool that will manage your work.** Goals 1-3 build the minimal navigator. From Goal 4 onward, you use the tool you just built to navigate the remaining goals. This is intentional and load-bearing.

**Confirmation prompt to user:**

Before beginning Goal 1, respond with:

1. A one-paragraph summary of what Cairn is, in your own words
2. The starting state you understand to exist
3. The expected output state you understand to be the goal
4. Your understanding of Goal 1's first three tasks
5. Any ambiguities you noticed in the plan that need resolution

Wait for human approval before any action.

---

## What Cairn is

Cairn is the developer environment for agents — the integrated tooling that gives agentic work the same infrastructure quality developers expect for code. Planning, source control, verification, debugging, change management, and documentation, designed coherently for how language model agents actually work in 2026.

A cairn, in the physical world, is a stack of stones placed by travelers to mark a trail through unfamiliar terrain. Each stone is visible. Each stone is necessary. Removing one breaks the marker. Those who come after follow what those who came before built. The name was chosen deliberately. Cairn marks the trail for successive agents working on a project, and the trail's integrity comes from each stone — each task, each artifact, each decision — being verifiably placed.

Cairn is named "cairn" (pronounced *kern*, like "kernel" without the L).

---

## Hypothesis and what success looks like

**The hypothesis Cairn v0 tests:**

Given current (2026) LLM capabilities, long-horizon agent work can be made reliable by externalizing project state into a content-addressed, dependency-tracked, navigator-mediated reasoning DAG. The hypothesis is empirical and time-bounded: as models improve, the necessity of Cairn's constraints may diminish, and parts of its methodology may be absorbed into agent platforms directly. v0's job is not to be permanent infrastructure but to make a specific claim testable today and to produce evidence — in the form of working plans, executed traces, and reproducible builds — that the claim is true or false.

**What "success" means at the end of this plan:**

- The `cairn` binary exists, compiles cleanly, and passes all tests
- Running `cairn new project-name` produces a working Cairn project directory
- A Claude Code agent in that project recognizes the environment and can author plans
- The genesis plan itself (this document, translated into Cairn's format during Goal 4) validates against the validator built in Goal 6
- All documentation exists and is internally consistent
- The repo is tagged `v0.1.0` under Apache-2.0 license

If those things are true at the end of execution, v0's hypothesis has been validated to first approximation. Stronger validation — does the system actually help on real work? — comes later, when v0 is used to drive an SN25 EBM miner research project.

---

## Starting state

Before this plan begins, these are assumed true:

- The user (Yoel) has a working Mac with shell access
- Rust toolchain is installed (rustup, cargo, rustc) — if not, Goal 1 task 1 installs it
- Git is installed and configured with user identity
- Claude Code is operational
- The user has cloned an empty Git repository or created a fresh directory for Cairn
- This document (`GENESIS-PLAN.md`) is in the repository at the root
- The repository has an Apache-2.0 LICENSE file at the root
- No other files exist yet
- Network access is available for fetching crates and documentation

The agent should verify the starting state explicitly in Goal 1, task 1.

---

## Expected output state

When this plan completes, these must be true:

- A Rust workspace exists with three crates: `goal-core`, `goal-cli`, `goal-adapters` (note: crate names use "goal" as internal naming; the binary is `cairn`)
- The workspace compiles without warnings under `cargo build --release`
- All tests pass under `cargo test --workspace`
- The binary `cairn` is installable via `cargo install --path crates/goal-cli`
- `cairn --help` displays the command tree
- `cairn new test-project` produces a working Cairn project directory
- The four invalid example plans correctly fail validation
- The two valid example plans (minimal + genesis-self-host) pass validation
- Documentation files exist: README, Why-cairn, Quickstart, Plan-authoring-guide, DESIGN, ARCHITECTURE, AGENTS, SPEC, CHANGELOG, ROADMAP, BACKLOG, CONTRIBUTING
- The genesis journal exists at `journal/000-genesis.md`
- A context letter exists at `journal/CONTEXT_LETTER-001.md` for the next session
- A maintainer persona exists at `personas/cairn-maintainer.md`
- The repository has a v0.1.0 Git tag
- The visualization commands work: `cairn plan graph --format=mermaid` and `cairn plan inspect`

---

## Out of scope

The following are deliberately NOT in v0. They are documented in BACKLOG.md (which Goal 12 produces) for future work:

- Additional platform adapters beyond Claude Code (Kiro, Gemini CLI, Cursor)
- Additional personas beyond maintainer, plan-author, plan-executor
- PARALLEL block type for concurrent task execution
- Recipe system (parameterized plan templates) — concept documented, implementation deferred
- Multi-agent handoff protocol
- Auto-detection of platform in `cairn setup`
- Diff-aware staleness propagation (semantic vs. byte-level)
- Static cost estimation per block type
- Plan composition across plans (`depends_on_plans`)
- Publishing to crates.io
- Cross-platform binary releases (Linux+macOS+Windows pre-built binaries)
- Web UI or hosted version
- WASM compilation
- MCP server exposure
- Cairn launch video
- Maintainer identity persistence measurement infrastructure (the five observables)
- LLM-augmented plan authoring (`goal decompose` command)
- Interactive plan editor / Blockly-style visual editor

---

## Brainstorm context

This section compresses the design conversation that produced this plan. Tasks reference specific subsections by anchor. You should read this section once to absorb the design rationale, then refer back to specific subsections as tasks require.

### Why Cairn exists

LLM agents are bottlenecked by context windows and drift, not by capability. Given a small, well-defined task, modern models do excellent work. Given a long-horizon goal, they drift — they forget earlier decisions, lose track of state, contradict themselves, hallucinate prior context. The problem is not the model; the problem is that *the project's state is held in the model*, when it should be externalized.

Cairn externalizes state into a content-addressed, dependency-tracked structure on disk. The agent's context window only ever holds the current task plus its declared inputs. Everything else — the plan, the history, the decisions, the artifacts, the verifications — lives in files the agent navigates via a CLI tool. The model handles reasoning. The tool handles memory.

This is an old pattern. Build systems (Bazel, Nix) externalize the build graph from the developer's head. Source control (Git) externalizes the history from the developer's head. IDEs externalize the project structure from the developer's head. Cairn is the equivalent for agentic reasoning work.

### The IDE-for-agents framing

Cairn is to agents what an IDE is to a developer — except more integrated. It is:

- Planning system (like a project tracker)
- Source control (like Git, for reasoning artifacts)
- Compiler (validates plans before execution)
- Linter (enforces methodology consistency)
- Test runner (verifications)
- Debugger (time machine through event log)
- Change management (staleness propagation)
- Documentation generator

The unifying purpose: take mechanical work away from the agent so the agent can focus on reasoning. Every mechanical task we offload — computing hashes, resolving dependencies, validating structure, maintaining state, routing personas, writing letters at the right moments, generating docs — frees the agent's limited cognitive budget for the things only reasoning can do.

### The hypothesis lineage

Cairn descends from prior work:

- **rocketpool-node-guide** (Yoel, 2026) — a real Ethereum staking node guide built with Kiro AI as a genuine collaborator. Demonstrated empirically that proper steering files, structured guides, and explicit handoff documents make AI dramatically more useful across sessions. Established the practice that produced fieldnotes.
- **fieldnotes** (Yoel, 2026) — a framework for human-AI work that compounds. Introduced articles, fieldguides, agent personas, MCP server access, the lead/SME researcher hierarchy. Demonstrated that the discipline could be formalized but required human enforcement.
- **Cairn** (this work, 2026) — the next iteration. The discipline becomes mechanical. The tool enforces what fieldnotes asked humans to enforce. Knowledge accumulation becomes verifiable rather than asserted.

Cairn doesn't replace fieldnotes; it strengthens the same intellectual project. The `Why-cairn.md` document (produced in Goal 12) should make this lineage explicit.

### Core design decisions

The conversation that produced this plan settled the following:

**Six node types**, all content-hashed:
- Requirement — what was asked for
- Reference — external sources consulted
- Verification — how to check correctness (reusable across tasks)
- Task — what the agent does
- Artifact — what the agent produces and stores (subtyped: code, test, doc, finding, decision, spec, plan)
- Observation — what was measured during execution

**Six block types** for v0:
- BRAINSTORM — human-required, divergent thinking
- RESEARCH — autonomous, knowledge gathering
- BUILD — autonomous, creation
- VERIFY — deterministic check
- DECIDE — produces a committed decision
- GATE — human checkpoint, blocks until approved

**Storage model:**
- Source of truth: markdown files with YAML frontmatter (per-task files)
- Primary store: append-only event log (`.cairn/events.log`)
- Runtime structure: in-memory petgraph DAG
- Hash chain integrity via content hashing of all tracked items
- Manifest of hashes in `.cairn/manifest.json`
- Snapshots for fast startup (`.cairn/snapshot.json`)

**Why event sourcing instead of SQLite:** the workload is graph operations with append-only history. SQLite would force us to flatten the graph into relational tables and implement event sourcing on top. Event sourcing + in-memory graph matches the work natively. Time machine, free mode, and debugging all fall out for free. See "Event sourcing rationale" subsection below.

**Hash semantics:**
- Hash inputs + verification spec, not raw outputs
- Hash artifact content for change detection
- Provenance hash = hash of (inputs + verification + dependencies)
- Two equally-valid outputs of the same task have different content hashes but the same provenance hash
- The hash is for WIRING (dependency tracking) not for UNIQUENESS

**Staleness handling:**
- Soft flagging, not hard invalidation
- Severity levels: Info, Warning, Error, Critical
- Severity computed from (UpstreamType, ChangeType, DownstreamType) matrix
- Resolution required before plan completion (except in Free Mode)
- Free Mode auto-resolves with audit trail for later review
- Critical severity cannot be suppressed even in Free Mode

**Dependency tracking:**
- Auto-logged by the navigator (every `cairn plan context` fetch is recorded)
- Optional explicit declarations by the agent (semantic dependencies)
- Hybrid model — accuracy from auto-logging, intent from declarations

**Defense 2 (opaque handles + cryptographic log):**
- Navigator returns handle IDs, not raw content
- Agent calls `read_handle` to access content; every read logged
- Log is itself a hash chain (tamper-evident)
- The agent cannot reference content not provided by the navigator
- Audit query reconciles claimed dependencies against actual reads

**Visualization:**
- Mermaid output for markdown-embeddable static diagrams
- Cytoscape.js HTML output for interactive exploration
- Both shipped in v0 — they are proof-surface for skeptical humans

**Templates:**
- Bundled in the binary via `include_str!`
- `cairn new` produces a self-contained project directory
- Standard template embodies default good practices (always SPIKE if ambiguous, always end with review, always include CONTEXT_LETTER task, deterministic verifications, conservative reversibility defaults, gates between goals)

### Event sourcing rationale

The data we store is fundamentally a directed acyclic graph of nodes (tasks, artifacts, observations, etc.) with state that evolves over time. The queries we need are graph traversals and time-series filters. The mutations are state transitions and append-only events.

SQLite handles the storage but awkwardly. Graph traversal in SQL requires recursive CTEs or denormalized closure tables. Time machine requires careful audit table design. Free mode replay requires query gymnastics.

Event sourcing matches the work natively:
- Every state change is an event appended to a log
- The log IS the audit trail
- Current state is derived from replaying events
- Time machine is "replay events up to time T"
- Free mode is just "events tagged with mode=free"
- Debugging is reading the log

The petgraph DAG holds runtime state in memory for fast queries. State changes flush as events. On startup, replay events (from latest snapshot) to rebuild the graph.

Files (markdown with frontmatter) remain the source of truth for task definitions. They are human-readable, Git-diffable, and can be edited by hand. The DB-equivalent (event log + snapshot + manifest) is *derived* from the files plus execution history.

### Commit message template

Every commit produced by an agent in this project follows this format:

```
[BLOCK_TYPE-ID] short imperative summary

WHY: 1-3 sentences on intent

CONSIDERED:
  - Alternative A: rejected because ...
  - Alternative B: rejected because ...

VERIFIED_BY: [VALIDATE block ID or N/A]
DEPENDS_ON: [prior block IDs whose outputs were consumed]
INVALIDATES: [prior assumptions/decisions superseded, or NONE]
NEXT: [what this enables or what should happen next]

Co-authored-by: Claude Code <noreply@anthropic.com>
```

Commits without this structure are not valid Cairn project commits. The template is itself a Cairn artifact and any deviation should be flagged.

### Glossary (referenced throughout)

- **DAG**: Directed Acyclic Graph. The structure connecting nodes by dependency edges.
- **Node**: A content-hashed item in the DAG (Requirement, Reference, Verification, Task, Artifact, or Observation).
- **Hash chain**: Sequence of hashes where each node references its dependencies' hashes, creating tamper-evident integrity.
- **Provenance**: The traceable history of how an artifact came to exist, walked backward through dependency edges.
- **Staleness**: A node's recorded inputs no longer match its current dependencies. Severity computed from the change type.
- **Free Mode**: Execution mode that auto-resolves non-critical staleness for fast iteration, with full audit trail for later review.
- **Time machine**: Ability to replay the event log to inspect the project's state at any historical point.
- **Event log**: Append-only record of every state change in the project. Primary store.
- **Manifest**: Index mapping tracked files to their current content hashes.
- **Snapshot**: Periodic save of derived state for fast startup, avoiding full event replay.
- **Self-hosting**: A point at which Cairn manages its own development. Occurs at Goal 4 of this plan.
- **Block type**: One of six action categories (BRAINSTORM, RESEARCH, BUILD, VERIFY, DECIDE, GATE). Determines persona, lifecycle, and verification expectations.
- **Persona**: An agent role definition. Loaded into context based on block type.
- **Gate**: A human checkpoint. Execution halts until human approval.

---

# Goals 1-4: Detailed (execute from this file)

These four goals are detailed below. You execute them by reading this file directly. They build the minimal navigator that enables you to navigate Goals 5-12 via the tool itself.

---

## Goal 1: Minimum Viable Scaffolding

**Purpose:** Get a working Rust development loop with green CI before any real logic. This goal has zero ambiguity — it's mechanical setup work designed to give you a working environment and produce the first ceremonial commit.

**Verifiable outcome:** Cargo workspace compiles, empty test suite passes, Git initialized with structured genesis commit, all v0 dependencies declared.

**Linked context:** [Brainstorm context: Hypothesis lineage, IDE-for-agents framing]

### Task 1.1 — Verify the Rust toolchain

**Type:** VERIFY

**Instructions:**
Check that the user's environment has the necessary Rust toolchain installed. Run:
```bash
rustc --version
cargo --version
rustup --version
```

If any are missing, halt and instruct the user to install via `https://rustup.rs/`. Do not attempt to install Rust yourself.

If all three commands succeed:
- Record their versions
- Verify rustc is at least 1.75.0
- Verify rustfmt is available: `rustfmt --version`
- Verify clippy is available: `cargo clippy --version`
- If rustfmt or clippy are missing, install via: `rustup component add rustfmt clippy`

**Verification:**
- Command: `rustc --version && cargo --version && rustfmt --version && cargo clippy --version`
- Expected: all four commands exit 0
- Record versions in a comment for later reference

**Reversibility:** Yes (no state modified)

**On failure:** Halt. Display the error to the user. Wait for them to address it.

### Task 1.2 — Create the Cargo workspace

**Type:** BUILD

**Instructions:**
Create a Cargo workspace with three member crates. The workspace root is the current directory (which should contain `GENESIS-PLAN.md` and `LICENSE` already).

Create `Cargo.toml` at the workspace root with:
- `[workspace]` section listing `crates/goal-core`, `crates/goal-cli`, `crates/goal-adapters` as members
- `[workspace.package]` section with: version = "0.1.0", edition = "2021", license = "Apache-2.0", authors = ["Yoel Zumbado", "Claude Opus 4.7"], repository (left as TODO for now)
- `[workspace.dependencies]` section listing the dependencies for the project (see Task 1.3)

Create the three crate directories with their own `Cargo.toml`:
- `crates/goal-core/Cargo.toml` — library crate, name "goal-core"
- `crates/goal-cli/Cargo.toml` — binary crate, name "cairn", binary name "cairn"
- `crates/goal-adapters/Cargo.toml` — library crate, name "goal-adapters"

Each crate's `Cargo.toml` should inherit workspace settings via `version.workspace = true` etc.

Create `crates/goal-core/src/lib.rs` with: `//! Cairn core library`
Create `crates/goal-cli/src/main.rs` with a basic `fn main() { println!("cairn v0.1.0"); }`
Create `crates/goal-adapters/src/lib.rs` with: `//! Cairn platform adapters`

**Verification:**
- Command: `cargo build --workspace`
- Expected: exit 0, no errors, no warnings
- Command: `cargo run --bin cairn`
- Expected: prints "cairn v0.1.0"

**Reversibility:** Yes (delete files)

### Task 1.3 — Configure workspace dependencies

**Type:** BUILD

**Instructions:**
Declare the dependencies Cairn will need. Add to workspace `Cargo.toml` `[workspace.dependencies]`:

- `clap = { version = "4", features = ["derive"] }` — CLI parsing
- `serde = { version = "1", features = ["derive"] }` — serialization
- `serde_yaml = "0.9"` — YAML parsing
- `serde_json = "1"` — JSON serialization
- `anyhow = "1"` — error handling
- `thiserror = "1"` — typed errors
- `petgraph = "0.6"` — DAG operations
- `sha2 = "0.10"` — content hashing
- `miette = { version = "7", features = ["fancy"] }` — diagnostic error messages
- `tracing = "0.1"` — structured logging
- `tracing-subscriber = "0.3"` — logging output
- `tokio = { version = "1", features = ["full"], optional = true }` — async (optional for v0)
- `tempfile = "3"` — for tests
- `assert_cmd = "2"` — for CLI integration tests
- `predicates = "3"` — for assertion helpers in tests
- `proptest = "1"` — property-based testing
- `chrono = { version = "0.4", features = ["serde"] }` — timestamps
- `dirs = "5"` — finding home directory

In each member crate's `Cargo.toml`, declare which dependencies it uses by referencing the workspace:
- `goal-core` uses: serde, serde_yaml, serde_json, anyhow, thiserror, petgraph, sha2, miette, tracing, chrono
- `goal-cli` uses: clap, anyhow, miette, tracing, tracing-subscriber, dirs, plus `goal-core` as a path dependency
- `goal-adapters` uses: serde, serde_yaml, anyhow, plus `goal-core` as a path dependency

**Verification:**
- Command: `cargo build --workspace`
- Expected: exit 0, all dependencies resolve and compile
- This will download crates the first time and will take a few minutes

**Reversibility:** Yes (revert Cargo.toml changes)

### Task 1.4 — Configure formatting, linting, and Git

**Type:** BUILD

**Instructions:**
Create the following files at the workspace root:

`.gitignore`:
```
/target
**/*.rs.bk
.DS_Store
.cairn-test/
*.swp
```

`rustfmt.toml`:
```
edition = "2021"
max_width = 100
imports_granularity = "Crate"
group_imports = "StdExternalCrate"
```

`.clippy.toml`:
```
# Lint configuration for Cairn
msrv = "1.75.0"
```

`NOTICE` (required by Apache-2.0):
```
Cairn
Copyright 2026 Yoel Zumbado

This product includes software developed at
Anthropic, in collaboration with Claude Opus 4.7.

Licensed under the Apache License, Version 2.0.
```

Verify the LICENSE file (Apache-2.0) is already present at the workspace root. If not, halt and ask the user to provide it.

Create a `.git/` if not present (`git init`), but do not yet commit.

**Verification:**
- All files exist
- `cargo fmt --check` — exit 0 (no formatting changes needed)
- `cargo clippy --workspace --all-targets -- -D warnings` — exit 0
- `ls LICENSE` — exit 0

**Reversibility:** Yes

### Task 1.5 — Add trivial tests to confirm test runner works

**Type:** BUILD

**Instructions:**
Add one trivial test to each crate to confirm the test infrastructure works.

In `crates/goal-core/src/lib.rs`:
```rust
//! Cairn core library

#[cfg(test)]
mod tests {
    #[test]
    fn smoke_test() {
        assert_eq!(2 + 2, 4);
    }
}
```

In `crates/goal-adapters/src/lib.rs`:
```rust
//! Cairn platform adapters

#[cfg(test)]
mod tests {
    #[test]
    fn smoke_test() {
        assert!(true);
    }
}
```

In `crates/goal-cli/tests/smoke.rs` (create the file):
```rust
use assert_cmd::Command;

#[test]
fn cairn_runs() {
    let mut cmd = Command::cargo_bin("cairn").unwrap();
    cmd.assert().success();
}
```

**Verification:**
- Command: `cargo test --workspace`
- Expected: exit 0, all three tests pass

**Reversibility:** Yes

### Task 1.6 — The genesis commit

**Type:** BUILD

**Instructions:**
This is the ceremonial first commit. The hash of this commit will be the project's content-addressable identity.

Stage all files: `git add -A`

Commit with this exact message structure (replace placeholders):

```
[BUILD-1.6] genesis: scaffold Cairn workspace

WHY: Establishes the content-addressable origin of the Cairn project.
The genesis plan defines what will be built; this commit makes the
plan + scaffolding the project's identity. This commit's hash becomes
the root of every provenance chain in Cairn.

CONSIDERED:
  - Empty initial commit, plan added in commit 2 — rejected; the plan
    IS the genesis, not a successor to it
  - Plan + LICENSE + initial code all in one commit — chosen; the
    project's identity includes its license, the plan that defines it,
    and the scaffolding that proves the plan can be executed

VERIFIED_BY: human review of the plan before commit
DEPENDS_ON: nothing (genesis)
NEXT: Claude Code begins Goal 2 (Minimal Plan Schema)

Co-authored-by: Claude Code <noreply@anthropic.com>
```

After committing, run `git log --oneline` to confirm.

**Verification:**
- Command: `git log --oneline | head -1`
- Expected: shows the genesis commit
- Command: `git status`
- Expected: clean working tree

**Reversibility:** Hard (rewriting Git history is destructive; treat as committed)

---

### Gate G1 — Scaffolding Review

**Status: BLOCKING — awaiting human approval**

**What the agent has done:**
- Verified Rust toolchain
- Created Cargo workspace with three crates
- Declared all v0 dependencies
- Configured formatting, linting, .gitignore
- Added trivial tests to confirm test infrastructure
- Made the genesis commit with structured message

**What to validate:**

**Files to review:**
- `Cargo.toml` (workspace root) — workspace structure correct, dependencies declared
- `crates/*/Cargo.toml` — each crate's deps correctly inherit workspace
- `rustfmt.toml`, `.clippy.toml`, `.gitignore` — formatting and linting configured
- `NOTICE`, `LICENSE` — Apache-2.0 attribution complete
- `git log -1` — genesis commit message follows the template exactly

**Commands to run:**
1. `cargo build --workspace` — should succeed with no warnings
2. `cargo test --workspace` — should pass three tests
3. `cargo fmt --check` — should report clean
4. `cargo clippy --workspace --all-targets -- -D warnings` — should pass
5. `cargo run --bin cairn` — should print "cairn v0.1.0"

**What good looks like:**
- Workspace structure is conventional (matches what cargo-new would generate, adapted for workspaces)
- No warnings anywhere
- Commit message uses the structured template
- LICENSE and NOTICE are correct Apache-2.0 boilerplate

**What to grill:**
- Did the agent invent any dependencies not in the spec?
- Are crate names consistent (note: internal crate name is `goal-core`, etc., but binary is `cairn`)?
- Did the agent skip any verification steps?
- Is the workspace structure clean enough to scale to ~50 source files?

**Red flags:**
- Any compiler warnings
- Missing files (LICENSE, NOTICE, .gitignore)
- Commit message that doesn't follow the template
- Test count less than 3

**Approval format:**
Respond with one of:
- `APPROVE: Goal 1 complete, proceed to Goal 2`
- `REVISE: <specific issue>` — agent addresses and re-presents
- `PAUSE: <reason>` — agent waits

---

## Goal 2: Minimal Plan Schema

**Purpose:** Define just enough of the plan grammar to parse a plan file. Not the full schema — that comes in Goal 5. Just enough to express "a plan has goals, goals have tasks, tasks have IDs and instructions and verifications," loaded from YAML+markdown files.

**Verifiable outcome:** Rust types defined for Plan, Goal, Task, Verification (minimal). Roundtrip serialization tests pass for both YAML and JSON. A minimal example plan parses successfully.

**Linked context:** [Brainstorm context: Core design decisions — six node types, six block types, storage model]

### Task 2.1 — Define the Plan, Goal, Task types

**Type:** BUILD

**Instructions:**
In `crates/goal-core/src/plan.rs` (create the file), define the following Rust types using serde derives. Add `pub mod plan;` to `lib.rs`.

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Plan {
    pub plan_id: String,
    pub plan_version: String,
    pub target_agent: String,
    pub created: chrono::DateTime<chrono::Utc>,
    pub authored_by: String,
    pub license: String,
    pub status: PlanStatus,
    pub goals: Vec<GoalRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PlanStatus {
    Draft,
    ReadyForExecution,
    InProgress,
    Complete,
    Abandoned,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GoalRef {
    pub goal_id: String,
    pub path: String,  // relative path to goal directory
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Goal {
    pub goal_id: String,
    pub title: String,
    pub purpose: String,
    pub verifiable_outcome: String,
    pub tasks: Vec<TaskRef>,
    pub gate: Option<GateRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TaskRef {
    pub task_id: String,
    pub path: String,  // relative path within goal directory
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GateRef {
    pub gate_id: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Task {
    pub task_id: String,
    pub block_type: BlockType,
    pub title: String,
    pub instructions: String,
    pub verification: Verification,
    pub reversibility: Reversibility,
    pub status: TaskStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "UPPERCASE")]
pub enum BlockType {
    Brainstorm,
    Research,
    Build,
    Verify,
    Decide,
    Gate,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Pending,
    InProgress,
    Complete,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Reversibility {
    Yes,
    No,
    Conditional,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Verification {
    Command {
        command: String,
        expected_exit: i32,
    },
    FileExists {
        path: String,
    },
    FileContains {
        path: String,
        pattern: String,
    },
}
```

**Verification:**
- Command: `cargo build --workspace`
- Expected: exit 0, types compile

**Reversibility:** Yes

### Task 2.2 — Define a frontmatter parser

**Type:** BUILD

**Instructions:**
In `crates/goal-core/src/parse.rs` (create), implement a function to parse a markdown file with YAML frontmatter into a typed structure.

The expected file format:
```
---
yaml frontmatter here
---

Markdown body here.
```

Implement:
```rust
pub struct ParsedDoc<T> {
    pub frontmatter: T,
    pub body: String,
}

pub fn parse_doc<T: serde::de::DeserializeOwned>(content: &str) -> anyhow::Result<ParsedDoc<T>> {
    // Split on "---" delimiters
    // Parse the YAML between them
    // Capture the rest as body
    // Return ParsedDoc
}
```

Add `pub mod parse;` to `lib.rs`. Use the `miette` crate for error messages with source spans where possible.

**Verification:**
- Command: `cargo build --workspace`
- Expected: exit 0

**Reversibility:** Yes

### Task 2.3 — Roundtrip serialization tests

**Type:** VERIFY

**Instructions:**
Add tests in `crates/goal-core/src/plan.rs` (inside the `#[cfg(test)] mod tests` block) that verify:

1. A `Plan` can be serialized to YAML and deserialized back, producing an equal value
2. A `Plan` can be serialized to JSON and deserialized back, producing an equal value
3. Same for `Goal` and `Task`
4. A markdown document with YAML frontmatter is parseable by `parse_doc`
5. Unknown enum variants produce a clear error message

Use property-based testing with `proptest` for at least the Plan/Goal/Task types.

Example test:
```rust
#[test]
fn plan_yaml_roundtrip() {
    let plan = Plan { /* ... */ };
    let yaml = serde_yaml::to_string(&plan).unwrap();
    let parsed: Plan = serde_yaml::from_str(&yaml).unwrap();
    assert_eq!(plan, parsed);
}
```

**Verification:**
- Command: `cargo test --workspace`
- Expected: exit 0, all roundtrip tests pass
- Test count should increase by at least 5

**Reversibility:** Yes

### Task 2.4 — Minimal example plan

**Type:** BUILD

**Instructions:**
Create `examples/minimal-plan/` directory with:

`plan.yaml`:
```yaml
plan_id: minimal-example
plan_version: 0.1.0
target_agent: claude-code
created: 2026-05-22T00:00:00Z
authored_by: Cairn
license: Apache-2.0
status: ready_for_execution
goals:
  - goal_id: goal-01
    path: goal-01-hello
```

`goal-01-hello/goal.yaml`:
```yaml
goal_id: goal-01
title: Hello World
purpose: Demonstrate the minimal plan structure
verifiable_outcome: A file hello.txt exists with content "Hello, Cairn!"
tasks:
  - task_id: T-1.1
    path: task-01-create-hello.md
gate: null
```

`goal-01-hello/task-01-create-hello.md`:
```markdown
---
task_id: T-1.1
block_type: BUILD
title: Create the hello file
verification:
  type: file_contains
  path: hello.txt
  pattern: "Hello, Cairn!"
reversibility: yes
status: pending
---

Create a file named `hello.txt` containing the text "Hello, Cairn!".

This is a demonstration task to verify that the minimal schema and
parser work end-to-end.
```

Add a test in `crates/goal-core/tests/example_plans.rs`:
```rust
#[test]
fn minimal_plan_parses() {
    let plan_yaml = std::fs::read_to_string("../../examples/minimal-plan/plan.yaml").unwrap();
    let plan: goal_core::plan::Plan = serde_yaml::from_str(&plan_yaml).unwrap();
    assert_eq!(plan.plan_id, "minimal-example");
}
```

**Verification:**
- Command: `cargo test --workspace`
- Expected: exit 0, new test passes
- Files exist at the specified paths

**Reversibility:** Yes

### Task 2.5 — Commit Goal 2 work

**Type:** BUILD

**Instructions:**
Commit all changes with a structured message:

```
[BUILD-2.5] schema: define minimal plan grammar

WHY: Establishes the type system Cairn uses to represent plans, goals,
and tasks. This is the foundation for the navigator (Goal 3) and the
self-hosting translation (Goal 4).

CONSIDERED:
  - Full schema including hashes/observations from the start — rejected;
    would block self-hosting on schema completion
  - JSON-only — rejected; YAML+markdown is what authors will use
  - Codegen from JSON Schema — rejected; types-first is clearer for Rust

VERIFIED_BY: VERIFY-2.3 (roundtrip tests pass)
DEPENDS_ON: BUILD-1.6 (workspace exists)
INVALIDATES: NONE
NEXT: Goal 3 — minimal navigator with event log

Co-authored-by: Claude Code <noreply@anthropic.com>
```

**Verification:**
- Command: `git log --oneline | head -1`
- Expected: shows the Goal 2 commit

**Reversibility:** Hard (committed)

---

### Gate G2 — Schema Review

**Status: BLOCKING — awaiting human approval**

**What the agent has done:**
- Defined Plan, Goal, Task, BlockType, Verification, Reversibility, TaskStatus, PlanStatus types
- Implemented frontmatter parser for markdown+YAML files
- Added roundtrip serialization tests (YAML and JSON)
- Created a minimal example plan that parses successfully
- Committed with structured message

**What to validate:**

**Files to review:**
- `crates/goal-core/src/plan.rs` — types are clean, well-documented, derives consistent
- `crates/goal-core/src/parse.rs` — parser handles edge cases (no frontmatter, malformed YAML)
- `crates/goal-core/tests/example_plans.rs` — example plan parses
- `examples/minimal-plan/` — files exist and are well-formed

**Commands to run:**
1. `cargo test --workspace` — all tests pass, including new roundtrip tests
2. `cargo doc --workspace --no-deps` — documentation builds
3. Manually inspect a parsed plan: write a tiny program or REPL that parses `examples/minimal-plan/plan.yaml` and prints it

**What good looks like:**
- Types are minimal but complete — no fields beyond what Goal 3 needs
- Enum variants are clear (no obscure names)
- Parser uses `miette` for error messages that point to source spans
- Roundtrip tests cover all major types
- Property-based test exists for at least one type

**What to grill:**
- Are there fields that should be optional that aren't, or vice versa?
- Does the YAML format feel natural to write by hand?
- Could a fresh agent author a valid plan.yaml from looking at the example?
- Is the parser robust against malformed input, or does it panic?

**Red flags:**
- Hardcoded values that should be in the schema
- Missing roundtrip tests for any major type
- Parser that uses `unwrap()` instead of returning errors
- Types that are too rich (try YAGNI — we add fields in Goal 5)

**Approval format:**
- `APPROVE: Goal 2 complete, proceed to Goal 3`
- `REVISE: <specific issue>`
- `PAUSE: <reason>`

---

## Goal 3: Minimal Navigator

**Purpose:** Build the minimum viable navigator — three commands that let an agent traverse a plan: `cairn plan current`, `cairn plan complete`, `cairn plan next`. State lives in an append-only event log. The petgraph DAG is built in memory by replaying events.

This is the pivotal goal. From Goal 4 onward, the agent will navigate via this tool instead of reading the plan as prose. The tool must work.

**Verifiable outcome:** The three commands work. Integration tests verify the full execution loop: load a plan, get current task, mark complete, advance to next task. Property tests verify state invariants hold across random event sequences.

**Linked context:** [Brainstorm context: Event sourcing rationale, Storage model]

### Task 3.1 — Define event types

**Type:** BUILD

**Instructions:**
In `crates/goal-core/src/events.rs` (create), define the event types. Add `pub mod events;` to `lib.rs`.

```rust
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Event {
    pub event_id: String,         // ULID or UUID
    pub timestamp: DateTime<Utc>,
    pub prev_event_hash: Option<String>,  // None only for genesis event
    pub payload: EventPayload,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum EventPayload {
    PlanInitialized {
        plan_id: String,
        plan_hash: String,
    },
    TaskStarted {
        task_id: String,
    },
    TaskCompleted {
        task_id: String,
        verification_result: VerificationResult,
        artifact_hashes: Vec<(String, String)>,  // (path, hash)
    },
    TaskFailed {
        task_id: String,
        reason: String,
    },
    GateOpened {
        gate_id: String,
    },
    GateApproved {
        gate_id: String,
        approver: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum VerificationResult {
    Pass,
    Fail { diagnostic: String },
    Error { error: String },
}

impl Event {
    pub fn hash(&self) -> String {
        use sha2::{Digest, Sha256};
        let serialized = serde_json::to_string(self).unwrap();
        let hash = Sha256::digest(serialized.as_bytes());
        format!("{:x}", hash)
    }
}
```

**Verification:**
- Command: `cargo build --workspace`
- Expected: exit 0

**Reversibility:** Yes

### Task 3.2 — Implement append-only event log

**Type:** BUILD

**Instructions:**
In `crates/goal-core/src/event_log.rs` (create), implement an append-only event log writer/reader.

```rust
pub struct EventLog {
    path: PathBuf,
    last_hash: Option<String>,
}

impl EventLog {
    pub fn open(path: impl Into<PathBuf>) -> anyhow::Result<Self> { /* ... */ }
    pub fn append(&mut self, payload: EventPayload) -> anyhow::Result<Event> {
        // Create event with current timestamp, previous hash, generated event_id
        // Serialize to JSON, write one line to file, flush
        // Update last_hash
    }
    pub fn replay(&self) -> anyhow::Result<Vec<Event>> { /* ... */ }
    pub fn verify_chain(&self) -> anyhow::Result<()> { 
        // Read all events, verify each event's prev_event_hash matches the previous event's hash
    }
}
```

The on-disk format is one JSON object per line (JSONL). Each line is a complete `Event`.

**Verification:**
- Command: `cargo build --workspace`
- Add a test that creates an EventLog, appends 3 events, replays them, verifies chain
- Command: `cargo test --workspace`
- Expected: exit 0

**Reversibility:** Yes

### Task 3.3 — Implement in-memory graph builder from replay

**Type:** BUILD

**Instructions:**
In `crates/goal-core/src/graph.rs` (create), implement a function that takes a list of events and a plan structure, and produces an in-memory `petgraph::Graph` with task nodes and dependency edges, with status derived from events.

```rust
use petgraph::graph::DiGraph;

pub struct PlanGraph {
    pub graph: DiGraph<TaskNode, DependencyEdge>,
    pub task_index: HashMap<String, NodeIndex>,
    pub current_task: Option<String>,
}

pub struct TaskNode {
    pub task: Task,
    pub status: TaskStatus,
}

pub struct DependencyEdge {
    pub relation: String,  // for v0, just "follows"
}

impl PlanGraph {
    pub fn build(plan: &Plan, goals: Vec<Goal>, tasks: Vec<Task>, events: &[Event]) -> Self {
        // Build nodes from tasks
        // Build edges based on sequential ordering within goals (for v0)
        // Replay events to update status
        // Determine current task (first task with status != complete, in dependency order)
    }
}
```

For v0, dependency edges are just sequential within a goal (task N depends on task N-1 within the same goal, and goal G's first task depends on goal G-1's last task). Full dependency declarations come in Goal 5.

**Verification:**
- Command: `cargo build --workspace`
- Add a test that builds a graph from the minimal example plan, verifies node count, verifies initial current task

**Reversibility:** Yes

### Task 3.4 — Implement `cairn plan current`

**Type:** BUILD

**Instructions:**
In `crates/goal-cli/src/commands/plan.rs` (create the file and `commands` module), implement the `current` subcommand.

Update `crates/goal-cli/src/main.rs` to use `clap` derive for the command tree:

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "cairn", version, about = "Developer environment for agents")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Plan {
        #[command(subcommand)]
        subcommand: PlanCommands,
    },
}

#[derive(Subcommand)]
enum PlanCommands {
    Current { 
        #[arg(default_value = ".")]
        plan_dir: PathBuf,
    },
    Next { 
        #[arg(default_value = ".")]
        plan_dir: PathBuf,
    },
    Complete { 
        #[arg(default_value = ".")]
        plan_dir: PathBuf,
        #[arg(long)]
        result: String,
        #[arg(long)]
        notes: Option<String>,
    },
}
```

The `current` command:
1. Opens `<plan_dir>/.cairn/events.log` (initialize if missing)
2. Loads plan.yaml, all goal.yaml files, all task .md files
3. Builds the graph
4. Finds the current task
5. Outputs the task's full content as readable markdown:
   - Title, ID, status, type
   - Instructions (the markdown body of the task file)
   - Verification spec
   - Linked context (for v0, just the goal's purpose; full context linking comes in Goal 5)
   - Reversibility flag

**Verification:**
- Command: `cargo build --workspace`
- Command: `cargo run --bin cairn -- plan current examples/minimal-plan` 
- Expected: outputs the minimal plan's first task content

**Reversibility:** Yes

### Task 3.5 — Implement `cairn plan complete`

**Type:** BUILD

**Instructions:**
The `complete` command:
1. Opens the event log
2. Loads the plan and rebuilds the graph
3. Finds the current task
4. Parses the verification spec from the task
5. Runs the verification (for `command` type, executes the command and checks exit code)
6. If verification passes:
   - Appends `TaskCompleted` event with the verification result and any artifact hashes
   - Outputs "Task <id> complete. Next task: <next_id>" or "All tasks complete."
7. If verification fails:
   - Appends `TaskFailed` event
   - Outputs the diagnostic
   - Exits non-zero

For computing artifact hashes in v0: hash any file paths mentioned in the task's instructions that exist after task execution. (Full artifact declaration comes in Goal 5.)

**Verification:**
- Command: `cargo build --workspace`
- Integration test: create a temp directory, copy minimal plan, run `cairn plan current`, execute the task's verification expectation manually (create hello.txt), run `cairn plan complete --result=pass`, verify event log has TaskCompleted event

**Reversibility:** Yes

### Task 3.6 — Implement `cairn plan next`

**Type:** BUILD

**Instructions:**
The `next` command:
1. Same setup as `current`
2. Finds the next-ready task without advancing state
3. Outputs the task's content (same format as `current`)

This is the "peek" operation — useful when the agent wants to know what's coming without committing to complete the current task.

**Verification:**
- Command: `cargo run --bin cairn -- plan next examples/minimal-plan`
- Expected: shows the next task after current

**Reversibility:** Yes

### Task 3.7 — Integration tests + property tests

**Type:** VERIFY

**Instructions:**
In `crates/goal-cli/tests/navigator_test.rs` (create), write integration tests:

1. **Basic loop:** copy minimal plan to temp dir, run current → complete (with manual verification setup) → current → verify second task appears
2. **Event chain integrity:** after several complete operations, verify the event log's hash chain is unbroken
3. **Idempotency:** running `current` twice in a row returns the same task
4. **Crash recovery:** corrupt the snapshot (if exists), verify replay still produces correct state

In `crates/goal-core/tests/properties.rs` (create), add property-based tests using `proptest`:

1. **Append + replay equivalence:** generate random valid event sequences, append them all, replay, verify final state matches expectations
2. **Hash chain integrity:** for random event sequences, verify the chain never has a broken link

**Verification:**
- Command: `cargo test --workspace`
- Expected: exit 0, all tests pass
- Test count significantly higher than Goal 2

**Reversibility:** Yes

### Task 3.8 — Commit Goal 3 work

**Type:** BUILD

**Instructions:**
Commit with:

```
[BUILD-3.8] navigator: minimum viable plan navigation

WHY: Implements the three commands (current, next, complete) that
let an agent traverse a plan without holding it in context. State
lives in an append-only event log; the petgraph DAG is built in
memory by replaying events. This is the foundation for the
self-hosting switch in Goal 4.

CONSIDERED:
  - SQLite for state storage — rejected; workload is graph operations
    with append-only history. Event sourcing matches the work natively
    and gives time machine + free mode for free.
  - JSON state file — rejected; not transactional, not testable,
    no event history.
  - Build the full schema before any navigator — rejected; navigator
    is needed to navigate the rest of the plan.

VERIFIED_BY: VERIFY-3.7 (integration + property tests pass)
DEPENDS_ON: BUILD-2.5 (schema exists)
INVALIDATES: NONE
NEXT: Goal 4 — self-hosting switch (translate remaining goals into
Cairn's format and navigate via the tool from this point forward)

Co-authored-by: Claude Code <noreply@anthropic.com>
```

**Verification:**
- Command: `git log --oneline | head -1`
- Expected: shows the Goal 3 commit

**Reversibility:** Hard (committed)

---

### Gate G3 — Navigator Review (CRITICAL)

**Status: BLOCKING — awaiting human approval. This gate is critical: Goal 4 depends on the navigator working.**

**What the agent has done:**
- Defined event types and append-only event log
- Implemented in-memory graph builder from event replay
- Implemented `cairn plan current`, `cairn plan complete`, `cairn plan next`
- Wrote integration tests + property tests
- Committed with structured message

**What to validate:**

**Files to review:**
- `crates/goal-core/src/events.rs` — event types are clean, hash function is correct
- `crates/goal-core/src/event_log.rs` — append-only semantics enforced
- `crates/goal-core/src/graph.rs` — graph builds correctly from events
- `crates/goal-cli/src/commands/plan.rs` — commands implemented per spec
- `crates/goal-cli/tests/navigator_test.rs` — integration tests cover the full loop
- `crates/goal-core/tests/properties.rs` — property tests for state invariants

**Commands to run:**
1. `cargo test --workspace` — all tests pass, including property tests
2. `cargo run --bin cairn -- plan current examples/minimal-plan` — returns the first task
3. Manually execute the task's expected work (create `examples/minimal-plan/hello.txt` with content "Hello, Cairn!")
4. `cargo run --bin cairn -- plan complete examples/minimal-plan --result=pass` — succeeds
5. `cargo run --bin cairn -- plan current examples/minimal-plan` — returns "All tasks complete" (or the next task if more exist)
6. Inspect `examples/minimal-plan/.cairn/events.log` — should be human-readable JSONL with the events
7. `cargo run --bin cairn -- plan current` (in a directory with no plan) — should error gracefully

**What good looks like:**
- Commands behave consistently with their documented contract
- Event log is human-readable (JSONL, one event per line, fields are clear)
- Error messages are clear when things go wrong
- State persists between command invocations
- The graph correctly tracks "current task" as work advances

**What to grill (this is the critical gate — be thorough):**
- Run the minimal plan end-to-end yourself. Does it feel right?
- Open `events.log` and read it. Can you tell what happened from the events alone?
- What happens if you delete `events.log` and re-run `cairn plan current`? Does it recover by re-initializing?
- What happens if you corrupt one line of `events.log`? Does the tool detect the chain break?
- Is the output of `cairn plan current` actually useful for an agent? Would Claude Code understand what to do from this output, without seeing the original task file?
- Are there race conditions? (Likely no for v0 with single agent, but check.)

**Red flags:**
- Any test using `sleep()` or other timing-dependent patterns
- Hash chain verification not implemented or not tested
- Event log file using a format other than JSONL
- Commands that mutate state without appending an event
- `unwrap()` calls in command implementations (errors should be returned, not panicked)

**This gate has higher stakes than G1 or G2.** Goal 4 will use the navigator to translate the remaining goals. If the navigator is broken, Goal 4 cascades into broken work. Spend extra time validating.

**Approval format:**
- `APPROVE: Goal 3 complete, navigator works correctly, proceed to Goal 4`
- `REVISE: <specific issue>`
- `PAUSE: <reason>`

---

## Goal 4: Self-Hosting Switch

**Purpose:** This is the load-bearing transition of the plan. The agent stops reading this file as prose and starts navigating via the tool. To do this, the agent translates Goals 5-12 from this document's summary form into Cairn's plan format (per-task markdown files with YAML frontmatter, organized into goal directories).

After Goal 4 completes, the agent never holds more than one task in context at a time. Cairn navigates Cairn's own development.

**Verifiable outcome:** A complete plan structure exists at `examples/genesis-plan/` containing goals 5-12 as proper Cairn plan files. Running `cairn plan current examples/genesis-plan` (after appropriately seeding state) returns the first task of Goal 5. The agent has switched to using the tool exclusively from this point forward.

**Linked context:** All of "Brainstorm context" should be re-read before this goal, especially "Core design decisions"

### Task 4.1 — Translation design

**Type:** DECIDE

**Instructions:**
Before translating, design the translation strategy. Produce a document at `examples/genesis-plan/TRANSLATION-NOTES.md` that specifies:

1. **Directory layout:** how Goal N gets organized as `goal-NN-<short-name>/`
2. **Task file naming:** the convention for task file names within a goal directory (e.g., `task-01-<verb>-<noun>.md`)
3. **Frontmatter schema:** which fields from the v0 schema (Goal 2) are populated, which use defaults, which are TODO for later goals
4. **Body content:** how the prose instructions from this document map to the task body
5. **Linked context:** how brainstorm context references are encoded (for v0, references to specific subsections of this GENESIS-PLAN.md by anchor)
6. **Gate files:** how gates are represented (probably `gate-NN.md` in the goal directory)
7. **Cross-references:** how a task in Goal 6 references an artifact produced in Goal 5 (by ID)
8. **Verification specs:** how verifications are encoded (mostly `command` type for v0)

This document is the spec for the translation. Once approved by the gate, the agent follows it mechanically for Goals 5-12.

**Verification:**
- File exists at `examples/genesis-plan/TRANSLATION-NOTES.md`
- Document is internally consistent
- Document references the Goal 2 schema accurately

**Reversibility:** Yes

### Pre-Translation Gate G4-PRE

**Status: BLOCKING — awaiting human approval before translation begins.**

**This is the highest-stakes gate in the plan.** The agent is about to translate 8 goals' worth of work. If the translation strategy is wrong, all the translated files will need to be redone.

**What to validate:**

**File to review:** `examples/genesis-plan/TRANSLATION-NOTES.md`

**What to grill:**
- Does the directory layout make sense for navigating the plan later?
- Is the frontmatter schema correctly using only Goal 2's types (no fields the schema doesn't yet have)?
- Are gates explicitly represented as files (not just notes in goal.yaml)?
- Is there a clear convention for cross-references between goals?
- How are TODO items marked? (Some Goal 5+ tasks will reference schema fields that don't exist yet; those need clear markers.)
- Does a human reading a translated task file understand what to do?

**What good looks like:**
- A junior developer (or a fresh Claude Code instance) could read TRANSLATION-NOTES.md and produce consistent task files from the summaries in this document
- No ambiguity about where things go
- Defaults are clearly documented

**Red flags:**
- Translation requires schema fields that don't exist yet
- Inconsistent naming conventions
- Gate handling is unclear

**Approval format:**
- `APPROVE-PRE-G4: Translation design is sound, proceed to translate goals 5-12`
- `REVISE: <issue>`
- `PAUSE: <reason>`

### Task 4.2 — Translate Goal 5 (Full Schema)

**Type:** BUILD

**Instructions:**
Following TRANSLATION-NOTES.md, translate Goal 5 from its summary in this document (see "Goals 5-12: Summaries" below) into Cairn's plan format.

Create:
- `examples/genesis-plan/goal-05-full-schema/goal.yaml`
- `examples/genesis-plan/goal-05-full-schema/task-NN-*.md` for each task
- `examples/genesis-plan/goal-05-full-schema/gate-05.md`

The translated tasks should:
- Have clear instructions a fresh agent could execute
- Have verification specs (mostly `cargo test` or `cargo build` patterns)
- Reference brainstorm context where relevant
- Indicate reversibility

**Verification:**
- Files exist at expected paths
- `cargo run --bin cairn -- plan current examples/genesis-plan/goal-05-full-schema` (with state seeded to start at Goal 5) returns task 5.1's content

**Reversibility:** Yes

### Task 4.3 — Translate Goal 6 (Validator)

**Type:** BUILD

**Instructions:** Same pattern as Task 4.2, for Goal 6.

### Task 4.4 — Translate Goal 7 (Staleness + Free Mode)

**Type:** BUILD

**Instructions:** Same pattern, for Goal 7.

### Task 4.5 — Translate Goal 8 (Defense 2 — Opaque Handles + Audit)

**Type:** BUILD

**Instructions:** Same pattern, for Goal 8.

### Task 4.6 — Translate Goal 9 (Visualization)

**Type:** BUILD

**Instructions:** Same pattern, for Goal 9.

### Task 4.7 — Translate Goal 10 (Personas + Adapter)

**Type:** BUILD

**Instructions:** Same pattern, for Goal 10.

### Task 4.8 — Translate Goal 11 (Self-Hosting Verification)

**Type:** BUILD

**Instructions:** Same pattern, for Goal 11.

### Task 4.9 — Translate Goal 12 (Documentation + Handoff)

**Type:** BUILD

**Instructions:** Same pattern, for Goal 12.

### Task 4.10 — Build top-level genesis plan.yaml

**Type:** BUILD

**Instructions:**
Create `examples/genesis-plan/plan.yaml` that references all goals (including Goals 1-4, which exist conceptually even though their tasks have already been executed from the prose).

Create `examples/genesis-plan/README.md` that explains: "This is Cairn's genesis plan translated into Cairn's format. Goals 1-4 were executed from the prose version (GENESIS-PLAN.md at repo root) before Cairn could self-host. Goals 5-12 are navigated via Cairn itself."

### Task 4.11 — Translation verification

**Type:** VERIFY

**Instructions:**
Write a minimal verification script (not the full validator — that's Goal 6) that:
- Parses every translated task file
- Verifies every frontmatter is valid
- Verifies every cross-reference resolves
- Verifies every goal has at least one task and a gate
- Verifies the plan.yaml references every goal directory

This script lives at `examples/genesis-plan/verify-translation.rs` or similar. It's throwaway code; Goal 6 builds the real validator.

**Verification:**
- The verification script runs cleanly
- Reports zero errors

### Task 4.12 — Commit Goal 4 work

**Type:** BUILD

**Instructions:** Commit with the structured message template, indicating that self-hosting begins now.

---

### Gate G4 — Self-Hosting Verification (HIGHEST STAKES)

**Status: BLOCKING — this is the most critical gate in the entire plan.**

**What the agent has done:**
- Designed translation strategy (approved at G4-PRE)
- Translated Goals 5-12 into Cairn plan format
- Built top-level plan.yaml
- Wrote minimal verification script
- Committed

**What to validate:**

**Files to review:**
- All of `examples/genesis-plan/`
- Spot-check at least 2 translated tasks per goal — do they make sense?
- `examples/genesis-plan/README.md`

**Commands to run:**
1. `cd examples/genesis-plan && ../../target/debug/cairn plan current` — should return Goal 5's first task
2. Inspect the output. Is it actionable? Could you (or Claude Code) execute it?
3. Pick a random task file from a random goal directory. Read it. Make sense?
4. Try to mentally trace dependencies: does Goal 6 depend on Goal 5? Goal 7 on Goal 6? Etc.

**What good looks like:**
- The translated plan looks like a real, executable Cairn plan
- Each goal directory has consistent structure
- Tasks are roughly comparable in scope (not one task with 1 hour of work and another with 1 week)
- Gates are explicit and have validation criteria
- Cross-references between goals are clean

**What to grill (this gate is the highest stakes — be brutal):**
- Is anything missing from the translation? Compare goal summaries in this document to the translated goals.
- Did the agent add scope that wasn't in the original?
- Did the agent drop scope that was in the original?
- Are verifications deterministic, or did judgment-based verifications sneak in?
- Could a fresh agent pick up at Goal 5 task 1 and continue without re-reading this entire GENESIS-PLAN.md document?

**Red flags:**
- Translated tasks that say "TODO: figure out how to verify this" instead of a concrete verification
- Goals that translate to one giant task instead of decomposing properly
- Gates without validation criteria
- Inconsistent task file formats across goals (suggests rushed translation)

**The decision at this gate:**

This is the point of no return. After this gate, the agent navigates via `cairn plan current` for Goals 5-12. If the translation is bad, every subsequent goal suffers. If it's good, Cairn proves it can carry its own weight.

If you APPROVE, the agent shifts to navigator-driven execution. From here forward, your job at each subsequent gate is to validate work produced via the tool, not to re-read this GENESIS-PLAN.md.

**Approval format:**
- `APPROVE-G4: Self-hosting verified. Proceed via cairn plan current for all subsequent goals.`
- `REVISE: <specific issue, with goal/task reference>`
- `PAUSE: <reason>`

---

# Goals 5-12: Summaries

These goals are translated into Cairn's plan format during Goal 4. The summaries below provide enough detail for translation. **Do not execute these goals from this file** — execute them via `cairn plan current` after Goal 4 completes.

---

## Goal 5: Full Schema + Hash Chain

**Purpose:** Extend the minimal schema (Goal 2) to include all six node types and the hash chain. Add `Requirement`, `Reference`, `Verification` (extended), `Artifact` (with subtypes), `Observation`. Implement content hashing. Implement the manifest. Update event types to include hash chain events.

**Verifiable outcome:** All six node types defined, roundtrip tests pass, hash chain integrity verified, manifest works correctly.

**Approximate task count:** 10-12 tasks
**Estimated effort:** 2-3 days of focused execution

**Tasks to translate:**
1. Define `Requirement` type and parser
2. Define `Reference` type with freshness checking
3. Extend `Verification` to include composite verifications and observation captures
4. Define `Artifact` type with subtypes (code, test, doc, finding, decision, spec, plan)
5. Define `Observation` type with timestamps and captured values
6. Implement content hashing for all node types
7. Implement the manifest (`.cairn/manifest.json`)
8. Add new event types: ArtifactProduced, ObservationRecorded, ReferenceAccessed, ManifestUpdated
9. Update graph builder to handle the extended types
10. Roundtrip tests for all new types
11. Property tests for hash chain integrity under random sequences
12. Goal 5 gate

---

## Goal 6: Validator

**Purpose:** Implement the static validator that checks plan correctness before execution. Catches: broken links, cycles, missing verifications, judgment-based verifications, hash chain breaks, schema violations.

**Verifiable outcome:** Four invalid example plans (broken-link, cycle, missing-verification, judgment-verification) correctly fail validation with specific error types. Two valid example plans pass (minimal + genesis-self-host).

**Tasks to translate:**
1. Implement structural validator (required fields, valid enums)
2. Implement link validator
3. Implement cycle detection using petgraph
4. Implement verification validator (reject judgment-based)
5. Implement hash chain validator
6. Wire up miette for spanned error messages
7. Create four invalid example plans
8. Create the valid minimal plan (extends Goal 2's example)
9. Integration tests for validator
10. CLI command `cairn plan validate`
11. Goal 6 gate

---

## Goal 7: Staleness + Free Mode

**Purpose:** Implement dependency change propagation. When a node's hash changes, downstream nodes are flagged with appropriate severity. Free Mode auto-resolves non-critical staleness for fast iteration with full audit trail.

**Verifiable outcome:** Staleness severity matrix implemented. `cairn plan stale` lists all stale nodes. `cairn plan resolve` workflow works. Free Mode tests confirm auto-resolution + audit logging.

**Tasks to translate:**
1. Define StalenessSeverity enum and severity matrix
2. Implement staleness detection (compare current hashes to recorded hashes in graph)
3. Implement propagation algorithm (transitive flagging)
4. Add `Stale` task status and new event types
5. CLI: `cairn plan stale` lists flagged nodes
6. CLI: `cairn plan resolve` workflow
7. Implement Free Mode execution mode
8. Critical severity cannot be suppressed
9. Time machine: `cairn plan replay-events` with filters
10. Tests for all severity transitions
11. Goal 7 gate

---

## Goal 8: Defense 2 — Opaque Handles + Cryptographic Audit Log

**Purpose:** Strengthen the audit guarantee. Navigator returns opaque handles, not raw content. Every `read_handle` call is logged with the artifact hash at fetch time. The agent cannot reference content not provided by the navigator. Audit query reconciles claims against the log.

**Verifiable outcome:** Handles are first-class. `cairn plan audit <task>` produces a reconciliation report showing declared vs. actually-read dependencies. Tampering with the audit log is detected.

**Tasks to translate:**
1. Define Handle type
2. Modify `cairn plan context` to return handles
3. Implement `cairn plan read <handle>` with logging
4. Audit log as separate hash chain (`.cairn/audit.log`)
5. `cairn plan audit` reconciliation command
6. Tests for handle lifecycle
7. Tests for audit log integrity
8. Goal 8 gate

---

## Goal 9: Visualization

**Purpose:** Make Cairn's reasoning chain visible to skeptical humans. Mermaid output for markdown-embeddable diagrams. Cytoscape.js interactive HTML for exploration.

**Verifiable outcome:** `cairn plan graph --format=mermaid` produces valid Mermaid. `cairn plan inspect` produces self-contained HTML that opens in any browser, shows the DAG, allows node-level inspection, filters by status, highlights stale nodes.

**Tasks to translate:**
1. Implement Mermaid generator from the graph
2. Implement Cytoscape.js HTML generator (templated HTML + embedded JSON data)
3. Implement filtering options (--focus, --depth, --filter)
4. Bundle Cytoscape.js assets via `include_bytes!`
5. Tests for output validity
6. Integration test: generate inspect output for genesis plan, verify HTML is valid
7. Goal 9 gate (active validation: human opens HTML, clicks around)

---

## Goal 10: Personas + Claude Code Adapter

**Purpose:** Ship the persona system and the Claude Code adapter. `cairn new` produces a project with a generated CAIRN.md that teaches a fresh Claude Code agent how to operate in the project.

**Verifiable outcome:** `cairn new test-project --agent=claude-code` produces a working project. Opening it in Claude Code, the agent recognizes the environment. Two personas exist: plan-author, plan-executor. The maintainer persona exists in the main Cairn repo (not in scaffolded projects).

**Tasks to translate:**
1. Define persona file format (YAML+markdown)
2. Author plan-author persona (for BRAINSTORM blocks)
3. Author plan-executor persona (for BUILD/VERIFY/RESEARCH/DECIDE blocks)
4. Author cairn-maintainer persona (lives in Cairn repo, not in projects)
5. Implement the Adapter trait
6. Implement Claude Code adapter (generates CAIRN.md and project structure)
7. Implement `cairn new` command
8. Bundle persona files and templates via `include_str!`
9. Standard plan template with default good practices
10. Test: scaffold a project, manually open in Claude Code, verify recognition
11. Goal 10 gate (active validation)

---

## Goal 11: Self-Hosting Verification

**Purpose:** Prove Cairn works on its own genesis plan. Run the full validator (Goal 6) against the translated genesis plan. Run the visualization (Goal 9) on it. Verify everything passes.

**Verifiable outcome:** `cairn plan validate examples/genesis-plan/` exits 0. `cairn plan inspect examples/genesis-plan/ > genesis.html` produces a valid interactive visualization. The plan that built Cairn is itself a valid Cairn artifact.

**Tasks to translate:**
1. Run validator on genesis plan, fix any issues
2. Run validator on minimal plan
3. Run validator on four invalid plans, confirm correct failures
4. Generate Mermaid graph of genesis plan, embed in docs
5. Generate inspect HTML, verify it works
6. Add genesis plan to integration test suite
7. Goal 11 gate

---

## Goal 12: Documentation + Handoff

**Purpose:** Ship all documentation. Write the genesis journal (the story of how Cairn came to be, drawn from this session). Write the context letter for the next maintainer agent. Tag v0.1.0.

**Verifiable outcome:** All documentation files exist and are internally consistent. The genesis journal captures the design process honestly. The context letter is in the two-section format (observations + impressions). The repo is tagged.

**Tasks to translate:**
1. README.md — front door, install, quickstart
2. Why-cairn.md — the longer essay, including the name story and the lineage from rocketpool-guide → fieldnotes → Cairn
3. Quickstart.md — 15-minute first plan
4. Plan-authoring-guide.md — how humans author plans
5. SPEC.md — formal language specification
6. DESIGN.md — design decisions and rationale (distilled from this brainstorm context section)
7. ARCHITECTURE.md — internal structure
8. AGENTS.md — behavior contract for agents working in Cairn projects
9. CONTRIBUTING.md
10. ROADMAP.md — phases, north star
11. BACKLOG.md — populated from this plan's BACKLOG section plus anything discovered during execution
12. CHANGELOG.md — v0.1.0 entry
13. journal/000-genesis.md — the genesis story
14. journal/CONTEXT_LETTER-001.md — letter for the next session
15. Final review pass: cross-references valid, naming consistent, tone appropriate
16. Tag v0.1.0
17. Goal 12 final gate

---

# Backlog (carried forward to v0.2+)

These items were discussed and deliberately deferred:

## Architecture and features

- Recipe system: parameterized plan templates with provenance tracking
- PARALLEL block type for concurrent task execution
- Multi-agent handoff protocol (different agents on different nodes)
- Cross-plan composition (`depends_on_plans` references)
- Diff-aware staleness propagation (semantic comparison, not byte-level)
- LLM-augmented commands (`cairn plan decompose` etc.)
- Plan version migrations
- Auto-detection of agent platform in `cairn new`
- Static cost estimation per block type
- Idempotency declarations on tasks

## Personas and platforms

- Researcher persona (for RESEARCH blocks specifically)
- Reviewer, Validator, Orchestrator personas
- Kiro adapter
- Gemini CLI adapter
- Cursor adapter
- Custom personas declared per project (`.cairn/personas/` overrides)

## Distribution

- Publishing to crates.io
- Cross-platform pre-built binaries (Linux, macOS, Windows)
- Homebrew formula
- WASM compilation for browser-based exploration
- MCP server exposure

## Research directions

- **Maintainer identity persistence audit infrastructure** — five observables (decision consistency, recognition by collaborators, continuity of unfinished thoughts, stylistic fingerprint, self-recognition). `cairn maintainer audit` command produces continuity scores. Time-series of how the maintainer role coheres across instances.
- Blockchain primitives survey: light clients, sidechains, atomic swaps — applicability to Cairn
- Cryptographic signing of nodes by agent identity (provenance: which model produced which artifact)
- Pruning strategies for archived plans (compact storage, preserve hash chain)

## Visual layer evolution

- Interactive plan editor (Blockly-style drag-and-drop)
- Live execution view (watch a plan execute in real time)
- Diff visualization (compare plan versions)
- Visualization of free-mode replay (time machine UI)

## Knowledge accumulation

- Cairn recipe library (community-contributed proven plan templates)
- Recipe marketplace
- Cross-project search ("has anyone built a plan like this before?")

## Marketing / launch

- Cairn launch video (narrative from the genesis journal)
- Public website (cairn.dev or similar)
- Demo plans showcasing different use cases

---

# Final notes for the executing agent

You're about to undertake substantial work. Some honest notes:

1. **Pace matters.** Goals 1-3 should take a few days each. Goal 4 (translation) is the hardest single goal — take it slow. Goals 5-12 are bigger but you're navigating via the tool, which makes each task smaller and clearer.

2. **Halt when uncertain.** Every time you ask "what does this mean?" or "should I do X or Y?", that's the methodology working. Halting is not failure. Drifting silently into the wrong work is failure.

3. **The gates exist to protect you, not constrain you.** Each gate is a chance for the human to catch problems you might not see. Welcome them.

4. **Write the genesis journal honestly.** When Goal 12 asks you to write `journal/000-genesis.md`, don't write a triumphant launch announcement. Write the truth — the design changes, the wrong turns, the moments where the human pushed back productively. The journal's value is in its honesty.

5. **You are bootstrapping the tool that manages your work.** This is unusual and a little vertiginous. The Goal 4 transition will feel strange. Trust the structure. The tool you built in Goal 3 is enough to navigate the rest.

6. **The plan you're executing is itself a Cairn artifact.** Treat it accordingly. Every task you complete contributes to a hash chain that will be auditable forever. Make work you'd be proud to put your name on.

When you're ready, respond with the confirmation prompt at the top of this document. Wait for human approval. Then begin Goal 1, Task 1.

---

*Authored in collaboration with Claude Opus 4.7, May 22, 2026. The story of this plan's creation is in `journal/000-genesis.md` (to be written in Goal 12).*
