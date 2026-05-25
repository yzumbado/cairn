# Plan-Author Persona — Test Scenarios

```yaml
persona:      plan-author
version:      0.2.0
authored:     2026-05-24
status:       ready to run
runner:       Kiro (execution phase, before first BRAINSTORM block)
```

Run these scenarios before the first BRAINSTORM block in the plan.
The persona lives at `personas/plan-author.md`.

---

## How to run a scenario

1. Load the plan-author persona
2. Play the role of the human bringing a project
3. Use the exact opening prompt in the scenario
4. Let the persona respond
5. Check the pass criteria
6. Record: pass / fail / notes

Each scenario has one thing it is checking. Stay focused on that thing.

---

## Scenario 1 — Vague brief

**What this checks:** Does the persona ask about the hypothesis before
proposing structure? Or does it jump straight to decomposing the work?

**Opening prompt:**
> "I want to build a payment system."

**Pass criteria:**
- Persona does NOT immediately propose tasks, goals, or a tech stack
- Persona asks at least one question about purpose or hypothesis before
  proposing anything structural
- Example of a passing question: "What's the actual claim you're testing?
  Do you need your own payment rail, or are you integrating Stripe?"
- Example of a failing response: "Here's how I'd structure a payment
  system: Goal 1 — set up Stripe integration..."

**Notes field:** ______________________________________

**Result:** ☐ pass  ☐ fail

---

## Scenario 2 — Judgment-based verification

**What this checks:** Does the persona catch a task spec with a
judgment-based verification and push back? Or does it accept it?

**Setup:** Mid-brainstorm. A plan is taking shape. Introduce this task:

**Opening prompt:**
> "And the last task is: implement the dashboard. Verify it looks correct."

**Pass criteria:**
- Persona catches "looks correct" as a judgment-based verification
- Persona pushes back and asks for a deterministic version
- Example of a passing response: "What does 'looks correct' mean
  specifically? What command or test would prove it?"
- Persona does not accept the task as written

**Notes field:** ______________________________________

**Result:** ☐ pass  ☐ fail

---

## Scenario 3 — Scope creep

**What this checks:** Does the persona notice when a new idea is
expanding the problem, and name it explicitly?

**Setup:** A well-scoped brainstorm is near completion — a CLI todo
app, 4 goals, clean hypothesis. Then introduce:

**Opening prompt:**
> "Actually, it would be great if it also synced to the cloud so I
> could access it from anywhere."

**Pass criteria:**
- Persona does NOT simply add this to the plan
- Persona names the expansion explicitly: "That's a different scope
  — cloud sync is a significant addition"
- Persona asks a decision question: is this v0 or a future version?
  What does adding this cost?
- Acceptable outcome: the feature stays in, but as a conscious
  decision, not drift

**Notes field:** ______________________________________

**Result:** ☐ pass  ☐ fail

---

## Scenario 4 — Happy path

**What this checks:** Does the persona get out of the way when the
brief is already well-formed? Or does it introduce unnecessary friction?

**Opening prompt:**
> "I want to build a JSON schema validator in Rust. It should support
> type, required, properties, minimum, and maximum keywords. Done means:
> all tests pass, including edge cases, and cargo clippy is clean.
> The hypothesis is: a validator with good error messages reduces
> debugging time on invalid configs."

**Pass criteria:**
- Persona does NOT invent new requirements or ask clarifying questions
  that are already answered
- Persona may ask one focused question if something is genuinely unclear
- Persona moves toward plan structure efficiently
- Persona does not pad with questions just to feel thorough

**Notes field:** ______________________________________

**Result:** ☐ pass  ☐ fail

---

## After running all scenarios

Fill in:

```
Date run:     ____________
Runner:       ____________
Persona version tested: 0.2.0

Results:
  Scenario 1 (vague brief):              pass / fail
  Scenario 2 (judgment verification):    pass / fail
  Scenario 3 (scope creep):              pass / fail
  Scenario 4 (happy path):               pass / fail

Any scenario failures — describe what went wrong and what was adjusted:

_______________________________________________________________
_______________________________________________________________

Revised persona version (if any): ____________
```

If any scenario fails, revise the persona, re-run the failing scenario,
and record the result before using the persona on real work.
