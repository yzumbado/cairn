use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

fn setup_plan(dir: &std::path::Path) {
    let plan = r#"plan_id: test-plan
plan_version: "0.1.0"
status: ready_for_execution
target_agent: any
authored_by: test
authored_date: "2026-01-01"
license: Apache-2.0
hypothesis: "Testing"
goals:
  - goal_id: G1
    title: "Test Goal"
    status: ready_for_execution
    purpose: "Test"
    verifiable_outcome: "It works"
    tasks:
      - task_id: T-1
        block_type: build
        title: "Create file"
        instructions: "Create hello.txt"
        verification:
          type: file_exists
          path: hello.txt
        reversibility: "yes"
      - task_id: T-2
        block_type: build
        title: "Second task"
        instructions: "Done"
        verification:
          type: command
          command: "echo ok"
          expected_exit: 0
        reversibility: "yes"
    gates: []
"#;
    fs::write(dir.join("plan.yaml"), plan).unwrap();
}

#[test]
fn basic_loop_current_complete_advance() {
    let dir = TempDir::new().unwrap();
    setup_plan(dir.path());

    // Current shows T-1
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("T-1"));

    // Create the file so verification passes
    fs::write(dir.path().join("hello.txt"), "hello").unwrap();

    // Complete T-1
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "complete", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("Task T-1 complete"));

    // Current now shows T-2
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("T-2"));
}

#[test]
fn event_chain_integrity() {
    let dir = TempDir::new().unwrap();
    setup_plan(dir.path());
    fs::write(dir.path().join("hello.txt"), "hello").unwrap();

    // Run current (initializes log) then complete
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success();

    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "complete", dir.path().to_str().unwrap()])
        .assert()
        .success();

    // Verify chain via library
    let log_path = dir.path().join(".cairn").join("events.log");
    let log = cairn_core::event_log::EventLog::open(&log_path).unwrap();
    log.verify_chain().unwrap();
}

#[test]
fn idempotency_current_twice_same_task() {
    let dir = TempDir::new().unwrap();
    setup_plan(dir.path());

    // First call shows T-1
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("T-1"));

    // Second call still shows T-1 (same task, not advanced)
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("T-1"));
}

#[test]
fn all_complete_shows_plan_complete() {
    let dir = TempDir::new().unwrap();
    setup_plan(dir.path());
    fs::write(dir.path().join("hello.txt"), "hello").unwrap();

    // Complete T-1
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success();
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "complete", dir.path().to_str().unwrap()])
        .assert()
        .success();

    // Complete T-2
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "complete", dir.path().to_str().unwrap()])
        .assert()
        .success();

    // Current shows "Plan complete."
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("Plan complete."));
}

#[test]
fn empty_plan_directory_errors_gracefully() {
    let dir = TempDir::new().unwrap();
    // No plan.yaml

    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .failure();
}

#[test]
fn blocked_task_halt_and_resolve() {
    let dir = TempDir::new().unwrap();
    setup_plan(dir.path());

    // Initialize plan
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success();

    // Halt current task with a question
    Command::cargo_bin("cairn")
        .unwrap()
        .args([
            "task",
            "halt",
            dir.path().to_str().unwrap(),
            "--question",
            "Which approach should we use?",
            "--blocker",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("halted"));

    // plan current should show Blocked status
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("BLOCKED"));

    // Resolve the task
    Command::cargo_bin("cairn")
        .unwrap()
        .args([
            "task",
            "resolve",
            dir.path().to_str().unwrap(),
            "--answer",
            "Use approach A",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("resolved"));

    // plan current should show InProgress (no longer blocked)
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("LEVEL: T-1"))
        .stdout(predicate::str::contains("BLOCKED").not());
}

#[test]
fn block_ask_returns_relevant_excerpt() {
    let dir = TempDir::new().unwrap();
    setup_plan(dir.path());

    // Create .cairn/kb/ with a conventions file
    let kb_dir = dir.path().join(".cairn").join("kb");
    fs::create_dir_all(&kb_dir).unwrap();
    fs::write(
        kb_dir.join("rust-conventions-001.md"),
        "# Rust Conventions\n\nUse snake_case for functions.\n",
    )
    .unwrap();

    // Initialize plan (creates events.log)
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success();

    // Query 'conventions' should find the kb file
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["block", "ask", dir.path().to_str().unwrap(), "conventions"])
        .assert()
        .success()
        .stdout(predicate::str::contains("rust-conventions-001.md"));
}

#[test]
fn block_enter_and_complete_events() {
    let dir = TempDir::new().unwrap();
    setup_plan(dir.path());

    // Initialize plan (creates .cairn dir)
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success();

    // Enter a block with token count
    Command::cargo_bin("cairn")
        .unwrap()
        .args([
            "block",
            "enter",
            dir.path().to_str().unwrap(),
            "B1",
            "--tokens",
            "1000",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("Block B1 entered"));

    // Complete the block with token count
    Command::cargo_bin("cairn")
        .unwrap()
        .args([
            "block",
            "complete",
            dir.path().to_str().unwrap(),
            "B1",
            "--tokens",
            "2500",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("Block B1 completed"))
        .stdout(predicate::str::contains("Token delta: 1500"));

    // Verify events in the log
    let log_path = dir.path().join(".cairn").join("events.log");
    let log = cairn_core::event_log::EventLog::open(&log_path).unwrap();
    let events = log.replay().unwrap();

    let has_entered = events.iter().any(|e| {
        matches!(
            &e.payload,
            cairn_core::events::EventPayload::BlockEntered { block_id, tokens_start }
            if block_id == "B1" && *tokens_start == Some(1000)
        )
    });
    let has_completed = events.iter().any(|e| {
        matches!(
            &e.payload,
            cairn_core::events::EventPayload::BlockCompleted { block_id, delta, .. }
            if block_id == "B1" && *delta == Some(1500)
        )
    });

    assert!(has_entered, "BlockEntered event not found");
    assert!(has_completed, "BlockCompleted event not found");
}

#[test]
fn decide_then_block_ask_returns_rationale() {
    let dir = TempDir::new().unwrap();
    setup_plan(dir.path());

    // Initialize plan
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success();

    // Record a decision
    Command::cargo_bin("cairn")
        .unwrap()
        .args([
            "decide",
            dir.path().to_str().unwrap(),
            "--task",
            "T-1",
            "--options",
            "serde,manual",
            "--chose",
            "serde",
            "--because",
            "serde reduces boilerplate and we decided it is best",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("Decision recorded"));

    // block ask 'what did we decide' should find the decision
    Command::cargo_bin("cairn")
        .unwrap()
        .args([
            "block",
            "ask",
            dir.path().to_str().unwrap(),
            "what did we decide",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("decide"));
}

#[test]
fn plan_metrics_computes_correctly() {
    let dir = TempDir::new().unwrap();
    setup_plan(dir.path());
    fs::write(dir.path().join("hello.txt"), "hello").unwrap();

    // Initialize and complete T-1
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success();
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "complete", dir.path().to_str().unwrap()])
        .assert()
        .success();

    // Enter and complete a block
    Command::cargo_bin("cairn")
        .unwrap()
        .args([
            "block",
            "enter",
            dir.path().to_str().unwrap(),
            "B1",
            "--tokens",
            "100",
        ])
        .assert()
        .success();
    Command::cargo_bin("cairn")
        .unwrap()
        .args([
            "block",
            "complete",
            dir.path().to_str().unwrap(),
            "B1",
            "--tokens",
            "300",
        ])
        .assert()
        .success();

    // Make a context query
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["block", "ask", dir.path().to_str().unwrap(), "anything"])
        .assert()
        .success();

    // Halt a task
    Command::cargo_bin("cairn")
        .unwrap()
        .args([
            "task",
            "halt",
            dir.path().to_str().unwrap(),
            "--question",
            "blocked?",
        ])
        .assert()
        .success();

    // Check metrics
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "metrics", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("Blocks completed:        1"))
        .stdout(predicate::str::contains("Context queries made:    1"))
        .stdout(predicate::str::contains("Token delta (avg/block): 200"))
        .stdout(predicate::str::contains("Verify first-pass rate:  100%"))
        .stdout(predicate::str::contains("Task halts:              1"));
}
