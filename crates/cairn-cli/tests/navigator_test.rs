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
