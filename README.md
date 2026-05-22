# Cairn

> *The developer environment for agents.*

**Status:** Pre-execution. This repository contains a genesis plan but no built tool yet.

---

## What is in this repository right now?

Two files:

1. **`GENESIS-PLAN.md`** — A detailed plan for building Cairn v0. It defines 12 goals, ~70 tasks, 13 human review gates, full design rationale, and a backlog. It is the artifact produced by a design conversation between Yoel Zumbado and Claude Opus 4.7 on May 22, 2026.

2. **`LICENSE`** — Apache 2.0.

That is intentionally all. The plan is the starting point. The first commit is ceremonial: it makes the plan, the license, and this README the project's content-addressable identity.

## What is Cairn?

Cairn is the developer environment for agents — the integrated tooling that gives agentic work the same infrastructure quality developers expect for code. Planning, source control, verification, debugging, change management, and documentation, designed coherently for how language model agents actually work in 2026.

A cairn (pronounced *kern*) is a stack of stones placed by travelers to mark a trail through unfamiliar terrain. Each stone is visible. Each stone is necessary. Those who come after follow what those who came before built. The name was chosen deliberately — Cairn marks the trail for successive agents working on a project.

## How to begin

This is the first real test of the methodology Cairn encodes. The plan was authored by humans and an agent collaborating; the next step is for an agent (Claude Code) to execute the plan.

To start:

1. Open this directory in Claude Code (or any equivalent agentic IDE)
2. Tell the agent:

> *"This repository contains GENESIS-PLAN.md, a plan to build a tool called Cairn. Read the plan in full first. Respond with the confirmation prompt at the top of the plan. Wait for my explicit approval before beginning any task. After completing each Goal, present results and stop. Do not proceed to the next Goal without my explicit approval. Halt and ask if anything is unclear."*

3. Review the agent's confirmation. Approve or course-correct.
4. Proceed Goal by Goal, gate by gate.

The plan is designed so that the first three goals build the minimum viable navigator. From Goal 4 onward, the agent uses Cairn itself to navigate the rest of the plan. Cairn bootstraps Cairn.

## License

Apache License 2.0. See `LICENSE`.

## Acknowledgements

This work descends directly from prior projects by Yoel Zumbado:

- **rocketpool-node-guide** — empirical demonstration that proper AI collaboration produces high-quality technical work
- **fieldnotes** — a framework for human-AI work that compounds; Cairn is its natural evolution

The design conversation that produced the genesis plan is preserved in the chat log from May 22, 2026, and will be summarized in `journal/000-genesis.md` once Goal 12 completes.
