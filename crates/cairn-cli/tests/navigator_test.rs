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

#[test]
fn gate_enforcement_blocks_then_approve_advances() {
    let dir = TempDir::new().unwrap();

    // Plan with two goals: G1 has one task + a gate, G2 has one task
    let plan = r#"plan_id: gate-test
plan_version: "0.1.0"
status: ready_for_execution
target_agent: any
authored_by: test
authored_date: "2026-01-01"
license: Apache-2.0
hypothesis: "Gate enforcement works"
goals:
  - goal_id: G1
    title: "First Goal"
    status: ready_for_execution
    purpose: "Test"
    verifiable_outcome: "Done"
    tasks:
      - task_id: T-1
        block_type: build
        title: "First task"
        instructions: "Create file"
        verification:
          type: file_exists
          path: hello.txt
    gates:
      - gate_id: GATE-G1
        title: "Review before G2"
        checklist:
          - "Check item one"
          - "Check item two"
  - goal_id: G2
    title: "Second Goal"
    status: ready_for_execution
    purpose: "Test"
    verifiable_outcome: "Done"
    tasks:
      - task_id: T-2
        block_type: build
        title: "Second task"
        instructions: "Done"
        verification:
          type: command
          command: "echo ok"
          expected_exit: 0
    gates: []
"#;
    fs::write(dir.path().join("plan.yaml"), plan).unwrap();
    fs::write(dir.path().join("hello.txt"), "hello").unwrap();

    // 1. Initialize plan + complete T-1
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("T-1"));

    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "complete", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("Task T-1 complete"));

    // 2. plan current should now BLOCK at the gate (not show T-2)
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("GATE BLOCKED"))
        .stdout(predicate::str::contains("GATE-G1"))
        .stdout(predicate::str::contains("Review before G2"))
        .stdout(predicate::str::contains("Check item one"))
        .stdout(predicate::str::contains("approve-gate"))
        .stdout(predicate::str::contains("T-2").not());

    // 3. Approve the gate
    Command::cargo_bin("cairn")
        .unwrap()
        .args([
            "plan",
            "approve-gate",
            dir.path().to_str().unwrap(),
            "GATE-G1",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("Gate GATE-G1 approved"));

    // 4. plan current should now show T-2
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("T-2"));

    // 5. Verify events: GateOpened and GateApproved exist in the log
    let log_path = dir.path().join(".cairn").join("events.log");
    let log = cairn_core::event_log::EventLog::open(&log_path).unwrap();
    let events = log.replay().unwrap();

    let has_gate_opened = events.iter().any(|e| {
        matches!(
            &e.payload,
            cairn_core::events::EventPayload::GateOpened { gate_id }
            if gate_id == "GATE-G1"
        )
    });
    let has_gate_approved = events.iter().any(|e| {
        matches!(
            &e.payload,
            cairn_core::events::EventPayload::GateApproved { gate_id, .. }
            if gate_id == "GATE-G1"
        )
    });

    assert!(has_gate_opened, "GateOpened event not found in log");
    assert!(has_gate_approved, "GateApproved event not found in log");

    // 6. Verify chain integrity
    log.verify_chain().unwrap();
}

#[test]
fn gate_opened_emitted_only_once() {
    let dir = TempDir::new().unwrap();

    let plan = r#"plan_id: gate-once-test
plan_version: "0.1.0"
status: ready_for_execution
target_agent: any
authored_by: test
authored_date: "2026-01-01"
license: Apache-2.0
hypothesis: "GateOpened is idempotent"
goals:
  - goal_id: G1
    title: "First Goal"
    status: ready_for_execution
    purpose: "Test"
    verifiable_outcome: "Done"
    tasks:
      - task_id: T-1
        block_type: build
        title: "First task"
        instructions: "Create file"
        verification:
          type: file_exists
          path: hello.txt
    gates:
      - gate_id: GATE-G1
        title: "Gate"
        checklist: []
  - goal_id: G2
    title: "Second Goal"
    status: ready_for_execution
    purpose: "Test"
    verifiable_outcome: "Done"
    tasks:
      - task_id: T-2
        block_type: build
        title: "Second task"
        instructions: "Done"
        verification:
          type: command
          command: "echo ok"
          expected_exit: 0
    gates: []
"#;
    fs::write(dir.path().join("plan.yaml"), plan).unwrap();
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

    // Hit the gate twice
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("GATE BLOCKED"));
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("GATE BLOCKED"));

    // Only ONE GateOpened event should exist
    let log_path = dir.path().join(".cairn").join("events.log");
    let log = cairn_core::event_log::EventLog::open(&log_path).unwrap();
    let events = log.replay().unwrap();
    let gate_opened_count = events
        .iter()
        .filter(|e| {
            matches!(
                &e.payload,
                cairn_core::events::EventPayload::GateOpened { gate_id }
                if gate_id == "GATE-G1"
            )
        })
        .count();
    assert_eq!(gate_opened_count, 1, "GateOpened should be emitted only once");
}

#[test]
fn task_verified_records_command_exit_and_snippet() {
    let dir = TempDir::new().unwrap();

    let plan = r#"plan_id: verify-log-test
plan_version: "0.1.0"
status: ready_for_execution
target_agent: any
authored_by: test
authored_date: "2026-01-01"
license: Apache-2.0
hypothesis: "Verification logging works"
goals:
  - goal_id: G1
    title: "Goal"
    status: ready_for_execution
    purpose: "Test"
    verifiable_outcome: "Done"
    tasks:
      - task_id: T-1
        block_type: build
        title: "Task with command verification"
        instructions: "Do it"
        verification:
          type: command
          command: "echo hello_world"
          expected_exit: 0
    gates: []
"#;
    fs::write(dir.path().join("plan.yaml"), plan).unwrap();

    // Initialize
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success();

    // Complete (runs verification)
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "complete", dir.path().to_str().unwrap()])
        .assert()
        .success();

    // Check event log for TaskVerified with command, exit_code, and snippet
    let log_path = dir.path().join(".cairn").join("events.log");
    let log = cairn_core::event_log::EventLog::open(&log_path).unwrap();
    let events = log.replay().unwrap();

    let verified_event = events.iter().find(|e| {
        matches!(&e.payload, cairn_core::events::EventPayload::TaskVerified { task_id, .. } if task_id == "T-1")
    }).expect("TaskVerified event not found");

    if let cairn_core::events::EventPayload::TaskVerified {
        command,
        exit_code,
        output_snippet,
        ..
    } = &verified_event.payload
    {
        assert_eq!(command.as_deref(), Some("echo hello_world"));
        assert_eq!(*exit_code, Some(0));
        assert!(
            output_snippet.as_ref().unwrap().contains("hello_world"),
            "snippet should contain command output"
        );
    } else {
        panic!("wrong variant");
    }

    // Chain integrity still holds
    log.verify_chain().unwrap();
}

#[test]
fn verification_snippet_is_capped() {
    let dir = TempDir::new().unwrap();

    // Verification produces >1000 chars of output
    let plan = r#"plan_id: cap-test
plan_version: "0.1.0"
status: ready_for_execution
target_agent: any
authored_by: test
authored_date: "2026-01-01"
license: Apache-2.0
hypothesis: "Snippet capping works"
goals:
  - goal_id: G1
    title: "Goal"
    status: ready_for_execution
    purpose: "Test"
    verifiable_outcome: "Done"
    tasks:
      - task_id: T-1
        block_type: build
        title: "Task with large output"
        instructions: "Do it"
        verification:
          type: command
          command: "python3 -c \"print('x' * 2000)\""
          expected_exit: 0
    gates: []
"#;
    fs::write(dir.path().join("plan.yaml"), plan).unwrap();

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

    let log_path = dir.path().join(".cairn").join("events.log");
    let log = cairn_core::event_log::EventLog::open(&log_path).unwrap();
    let events = log.replay().unwrap();

    let verified_event = events.iter().find(|e| {
        matches!(&e.payload, cairn_core::events::EventPayload::TaskVerified { task_id, .. } if task_id == "T-1")
    }).expect("TaskVerified event not found");

    if let cairn_core::events::EventPayload::TaskVerified {
        output_snippet, ..
    } = &verified_event.payload
    {
        let snippet = output_snippet.as_ref().unwrap();
        // 2000 chars of 'x' + newline > 1000, so it should be capped
        assert!(
            snippet.len() <= 1020,
            "snippet should be capped around 1000 chars, got {}",
            snippet.len()
        );
        assert!(
            snippet.contains("snipped"),
            "capped snippet should contain snipped marker"
        );
    } else {
        panic!("wrong variant");
    }

    log.verify_chain().unwrap();
}

#[test]
fn old_events_without_new_fields_still_deserialize() {
    // Simulate an old-format TaskVerified event (no command/exit_code/output_snippet)
    let old_json = r#"{"event_id":"test123","timestamp":"2026-01-01T00:00:00Z","prev_event_hash":null,"payload":{"type":"task_verified","task_id":"T-old","result":"pass"}}"#;
    let event: cairn_core::events::Event = serde_json::from_str(old_json).unwrap();
    if let cairn_core::events::EventPayload::TaskVerified {
        task_id,
        command,
        exit_code,
        output_snippet,
        ..
    } = &event.payload
    {
        assert_eq!(task_id, "T-old");
        assert_eq!(*command, None);
        assert_eq!(*exit_code, None);
        assert_eq!(*output_snippet, None);
    } else {
        panic!("Failed to deserialize old TaskVerified format");
    }
}

#[test]
fn door_enforcement_blocks_irreversible_task() {
    let dir = TempDir::new().unwrap();

    let plan = r#"plan_id: door-test
plan_version: "0.1.0"
status: ready_for_execution
target_agent: any
authored_by: test
authored_date: "2026-01-01"
license: Apache-2.0
hypothesis: "Door enforcement works"
goals:
  - goal_id: G1
    title: "Goal"
    status: ready_for_execution
    purpose: "Test"
    verifiable_outcome: "Done"
    tasks:
      - task_id: T-1
        block_type: decide
        title: "Irreversible decision"
        instructions: "Make a choice"
        reversibility: "no"
        verification:
          type: file_exists
          path: decision.md
      - task_id: T-2
        block_type: build
        title: "Build after decision"
        instructions: "Continue"
        reversibility: "yes"
        verification:
          type: command
          command: "echo ok"
          expected_exit: 0
    gates: []
"#;
    fs::write(dir.path().join("plan.yaml"), plan).unwrap();
    fs::write(dir.path().join("decision.md"), "chose A").unwrap();

    // 1. Initialize + show T-1
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("T-1"));

    // 2. Complete T-1 (irreversible task)
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "complete", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("Task T-1 complete"));

    // 3. plan current should BLOCK (door, not gate)
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("DOOR BLOCKED"))
        .stdout(predicate::str::contains("T-1"))
        .stdout(predicate::str::contains("approve-door"))
        .stdout(predicate::str::contains("T-2").not());

    // 4. Approve the door
    Command::cargo_bin("cairn")
        .unwrap()
        .args([
            "plan",
            "approve-door",
            dir.path().to_str().unwrap(),
            "T-1",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("Door approved for T-1"));

    // 5. plan current should now show T-2
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("T-2"));

    // 6. Verify events
    let log_path = dir.path().join(".cairn").join("events.log");
    let log = cairn_core::event_log::EventLog::open(&log_path).unwrap();
    let events = log.replay().unwrap();

    let has_door_blocked = events.iter().any(|e| {
        matches!(
            &e.payload,
            cairn_core::events::EventPayload::DoorBlocked { task_id }
            if task_id == "T-1"
        )
    });
    let has_door_approved = events.iter().any(|e| {
        matches!(
            &e.payload,
            cairn_core::events::EventPayload::DoorApproved { task_id, .. }
            if task_id == "T-1"
        )
    });
    assert!(has_door_blocked, "DoorBlocked event not found");
    assert!(has_door_approved, "DoorApproved event not found");
}

#[test]
fn reversibility_yes_does_not_block() {
    let dir = TempDir::new().unwrap();

    let plan = r#"plan_id: no-block-test
plan_version: "0.1.0"
status: ready_for_execution
target_agent: any
authored_by: test
authored_date: "2026-01-01"
license: Apache-2.0
hypothesis: "Reversible tasks flow"
goals:
  - goal_id: G1
    title: "Goal"
    status: ready_for_execution
    purpose: "Test"
    verifiable_outcome: "Done"
    tasks:
      - task_id: T-1
        block_type: build
        title: "Reversible task"
        instructions: "Do thing"
        reversibility: "yes"
        verification:
          type: file_exists
          path: out.txt
      - task_id: T-2
        block_type: build
        title: "Next task"
        instructions: "Continue"
        reversibility: "yes"
        verification:
          type: command
          command: "echo ok"
          expected_exit: 0
    gates: []
"#;
    fs::write(dir.path().join("plan.yaml"), plan).unwrap();
    fs::write(dir.path().join("out.txt"), "done").unwrap();

    // Initialize + complete T-1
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

    // T-2 should appear immediately — no door block
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("T-2"))
        .stdout(predicate::str::contains("DOOR BLOCKED").not());
}

#[test]
fn reversibility_conditional_blocks_like_one_way() {
    let dir = TempDir::new().unwrap();

    let plan = r#"plan_id: conditional-test
plan_version: "0.1.0"
status: ready_for_execution
target_agent: any
authored_by: test
authored_date: "2026-01-01"
license: Apache-2.0
hypothesis: "Conditional = one-way (safety asymmetry)"
goals:
  - goal_id: G1
    title: "Goal"
    status: ready_for_execution
    purpose: "Test"
    verifiable_outcome: "Done"
    tasks:
      - task_id: T-1
        block_type: build
        title: "Conditional task"
        instructions: "Uncertain reversibility"
        reversibility: "conditional"
        verification:
          type: file_exists
          path: out.txt
      - task_id: T-2
        block_type: build
        title: "Next"
        instructions: "Continue"
        reversibility: "yes"
        verification:
          type: command
          command: "echo ok"
          expected_exit: 0
    gates: []
"#;
    fs::write(dir.path().join("plan.yaml"), plan).unwrap();
    fs::write(dir.path().join("out.txt"), "done").unwrap();

    // Initialize + complete T-1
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

    // Should block — conditional treated as one-way
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("DOOR BLOCKED"))
        .stdout(predicate::str::contains("T-1"));
}

#[test]
fn end_of_plan_gate_blocks_completion() {
    let dir = TempDir::new().unwrap();

    let plan = r#"plan_id: end-gate-test
plan_version: "0.1.0"
status: ready_for_execution
target_agent: any
authored_by: test
authored_date: "2026-01-01"
license: Apache-2.0
hypothesis: "End-of-plan gates block"
goals:
  - goal_id: G1
    title: "Only Goal"
    status: ready_for_execution
    purpose: "Test"
    verifiable_outcome: "Done"
    tasks:
      - task_id: T-1
        block_type: build
        title: "The task"
        instructions: "Do it"
        reversibility: "yes"
        verification:
          type: file_exists
          path: out.txt
    gates:
      - gate_id: GATE-G1
        title: "Final review"
        checklist:
          - "Everything looks good"
"#;
    fs::write(dir.path().join("plan.yaml"), plan).unwrap();
    fs::write(dir.path().join("out.txt"), "done").unwrap();

    // Initialize + complete T-1
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("T-1"));

    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "complete", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("Task T-1 complete"));

    // plan current should block at the gate, NOT say "Plan complete"
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("GATE BLOCKED"))
        .stdout(predicate::str::contains("GATE-G1"))
        .stdout(predicate::str::contains("Final review"))
        .stdout(predicate::str::contains("Plan complete").not());
}

#[test]
fn end_of_plan_gate_approved_allows_completion() {
    let dir = TempDir::new().unwrap();

    let plan = r#"plan_id: end-gate-approve-test
plan_version: "0.1.0"
status: ready_for_execution
target_agent: any
authored_by: test
authored_date: "2026-01-01"
license: Apache-2.0
hypothesis: "Approved end gate allows completion"
goals:
  - goal_id: G1
    title: "Only Goal"
    status: ready_for_execution
    purpose: "Test"
    verifiable_outcome: "Done"
    tasks:
      - task_id: T-1
        block_type: build
        title: "The task"
        instructions: "Do it"
        reversibility: "yes"
        verification:
          type: file_exists
          path: out.txt
    gates:
      - gate_id: GATE-G1
        title: "Final review"
        checklist:
          - "Everything looks good"
"#;
    fs::write(dir.path().join("plan.yaml"), plan).unwrap();
    fs::write(dir.path().join("out.txt"), "done").unwrap();

    // Initialize + complete T-1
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

    // Hit the gate (emits GateOpened)
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("GATE BLOCKED"));

    // Approve the gate
    Command::cargo_bin("cairn")
        .unwrap()
        .args([
            "plan",
            "approve-gate",
            dir.path().to_str().unwrap(),
            "GATE-G1",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("Gate GATE-G1 approved"));

    // Now plan current should say "Plan complete"
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("Plan complete."));
}

#[test]
fn approve_gate_without_feedback_stores_none() {
    let dir = TempDir::new().unwrap();

    let plan = r#"plan_id: feedback-test
plan_version: "0.1.0"
status: ready_for_execution
target_agent: any
authored_by: test
authored_date: "2026-01-01"
license: Apache-2.0
hypothesis: "Feedback is optional"
goals:
  - goal_id: G1
    title: "Goal"
    status: ready_for_execution
    purpose: "Test"
    verifiable_outcome: "Done"
    tasks:
      - task_id: T-1
        block_type: build
        title: "Task"
        instructions: "Do"
        reversibility: "yes"
        verification:
          type: file_exists
          path: out.txt
    gates:
      - gate_id: GATE-G1
        title: "Review"
        checklist:
          - "Check"
  - goal_id: G2
    title: "Goal 2"
    status: ready_for_execution
    purpose: "Test"
    verifiable_outcome: "Done"
    tasks:
      - task_id: T-2
        block_type: build
        title: "Task 2"
        instructions: "Do"
        reversibility: "yes"
        verification:
          type: command
          command: "echo ok"
          expected_exit: 0
    gates: []
"#;
    fs::write(dir.path().join("plan.yaml"), plan).unwrap();
    fs::write(dir.path().join("out.txt"), "done").unwrap();

    // Complete T-1, hit gate, approve WITHOUT feedback
    Command::cargo_bin("cairn").unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert().success();
    Command::cargo_bin("cairn").unwrap()
        .args(["plan", "complete", dir.path().to_str().unwrap()])
        .assert().success();
    Command::cargo_bin("cairn").unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert().success().stdout(predicate::str::contains("GATE BLOCKED"));
    Command::cargo_bin("cairn").unwrap()
        .args(["plan", "approve-gate", dir.path().to_str().unwrap(), "GATE-G1"])
        .assert().success();

    // Verify event log has no feedback field (skip_serializing_if)
    let log_path = dir.path().join(".cairn").join("events.log");
    let content = fs::read_to_string(&log_path).unwrap();
    // The gate_approved line should NOT contain "feedback"
    let gate_line = content.lines().find(|l| l.contains("gate_approved")).unwrap();
    assert!(!gate_line.contains("feedback"), "feedback should be omitted when None");
}

#[test]
fn approve_gate_with_feedback_stores_message() {
    let dir = TempDir::new().unwrap();

    let plan = r#"plan_id: feedback-msg-test
plan_version: "0.1.0"
status: ready_for_execution
target_agent: any
authored_by: test
authored_date: "2026-01-01"
license: Apache-2.0
hypothesis: "Feedback stored"
goals:
  - goal_id: G1
    title: "Goal"
    status: ready_for_execution
    purpose: "Test"
    verifiable_outcome: "Done"
    tasks:
      - task_id: T-1
        block_type: build
        title: "Task"
        instructions: "Do"
        reversibility: "yes"
        verification:
          type: file_exists
          path: out.txt
    gates:
      - gate_id: GATE-G1
        title: "Review"
        checklist:
          - "Check"
  - goal_id: G2
    title: "Goal 2"
    status: ready_for_execution
    purpose: "Test"
    verifiable_outcome: "Done"
    tasks:
      - task_id: T-2
        block_type: build
        title: "Task 2"
        instructions: "Do"
        reversibility: "yes"
        verification:
          type: command
          command: "echo ok"
          expected_exit: 0
    gates: []
"#;
    fs::write(dir.path().join("plan.yaml"), plan).unwrap();
    fs::write(dir.path().join("out.txt"), "done").unwrap();

    // Complete T-1, hit gate, approve WITH feedback
    Command::cargo_bin("cairn").unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert().success();
    Command::cargo_bin("cairn").unwrap()
        .args(["plan", "complete", dir.path().to_str().unwrap()])
        .assert().success();
    Command::cargo_bin("cairn").unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert().success();
    Command::cargo_bin("cairn").unwrap()
        .args(["plan", "approve-gate", dir.path().to_str().unwrap(), "GATE-G1", "--feedback", "Looks good, proceed"])
        .assert().success();

    // Verify feedback in event log
    let log_path = dir.path().join(".cairn").join("events.log");
    let content = fs::read_to_string(&log_path).unwrap();
    let gate_line = content.lines().find(|l| l.contains("gate_approved")).unwrap();
    assert!(gate_line.contains("Looks good, proceed"), "feedback should be in event");

    // plan current should show the feedback
    Command::cargo_bin("cairn").unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert().success()
        .stdout(predicate::str::contains("Looks good, proceed"))
        .stdout(predicate::str::contains("T-2"));
}

#[test]
fn old_events_without_feedback_still_deserialize() {
    let dir = TempDir::new().unwrap();

    let plan = r#"plan_id: compat-test
plan_version: "0.1.0"
status: ready_for_execution
target_agent: any
authored_by: test
authored_date: "2026-01-01"
license: Apache-2.0
hypothesis: "Backward compat"
goals:
  - goal_id: G1
    title: "Goal"
    status: ready_for_execution
    purpose: "Test"
    verifiable_outcome: "Done"
    tasks:
      - task_id: T-1
        block_type: build
        title: "Task"
        instructions: "Do"
        verification:
          type: command
          command: "echo ok"
          expected_exit: 0
    gates: []
"#;
    fs::write(dir.path().join("plan.yaml"), plan).unwrap();

    // Write an old-format event log (gate_approved without feedback field)
    let events_dir = dir.path().join(".cairn");
    fs::create_dir_all(&events_dir).unwrap();
    let old_log = r#"{"event_id":"aaa","timestamp":"2026-01-01T00:00:00Z","prev_event_hash":null,"payload":{"type":"plan_initialized","plan_id":"compat-test"}}
{"event_id":"bbb","timestamp":"2026-01-01T00:01:00Z","prev_event_hash":"abc","payload":{"type":"gate_approved","gate_id":"GATE-OLD"}}
{"event_id":"ccc","timestamp":"2026-01-01T00:02:00Z","prev_event_hash":"def","payload":{"type":"door_approved","task_id":"T-OLD"}}
"#;
    fs::write(events_dir.join("events.log"), old_log).unwrap();

    // Should be able to run plan current without crashing
    Command::cargo_bin("cairn").unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success();
}

#[test]
fn stale_first_check_reports_all_new() {
    let dir = TempDir::new().unwrap();

    let plan = r#"plan_id: stale-test
plan_version: "0.1.0"
status: ready_for_execution
target_agent: any
authored_by: test
authored_date: "2026-01-01"
license: Apache-2.0
hypothesis: "Staleness works"
goals:
  - goal_id: G1
    title: "Goal"
    status: ready_for_execution
    purpose: "Test"
    verifiable_outcome: "Done"
    tasks:
      - task_id: T-1
        block_type: build
        title: "Task"
        instructions: "Do"
        verification:
          type: command
          command: "echo ok"
          expected_exit: 0
    gates: []
"#;
    fs::write(dir.path().join("plan.yaml"), plan).unwrap();

    // Create KB files
    let kb_dir = dir.path().join("..").join("..").join(".cairn").join("kb");
    // For the test, KB is relative to plan_dir/../.. — simulate by creating in a structure
    // Actually, the hash utility uses plan_dir/../.. as root. Let's set up accordingly.
    let root = TempDir::new().unwrap();
    let plan_dir = root.path().join("plans").join("test");
    fs::create_dir_all(plan_dir.join(".cairn")).unwrap();
    fs::create_dir_all(root.path().join(".cairn").join("kb")).unwrap();
    fs::write(root.path().join(".cairn").join("kb").join("doc1.md"), "content one").unwrap();
    fs::write(root.path().join(".cairn").join("kb").join("doc2.md"), "content two").unwrap();
    fs::write(plan_dir.join("plan.yaml"), plan).unwrap();

    let _ = kb_dir; // suppress unused

    // First stale check — all new
    Command::cargo_bin("cairn").unwrap()
        .args(["plan", "stale", plan_dir.to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("First check"))
        .stdout(predicate::str::contains("doc1.md"))
        .stdout(predicate::str::contains("doc2.md"));
}

#[test]
fn stale_no_changes_reports_unchanged() {
    let root = TempDir::new().unwrap();
    let plan_dir = root.path().join("plans").join("test");
    fs::create_dir_all(plan_dir.join(".cairn")).unwrap();
    fs::create_dir_all(root.path().join(".cairn").join("kb")).unwrap();
    fs::write(root.path().join(".cairn").join("kb").join("doc.md"), "stable content").unwrap();

    let plan = r#"plan_id: stale-unchanged
plan_version: "0.1.0"
status: ready_for_execution
target_agent: any
authored_by: test
authored_date: "2026-01-01"
license: Apache-2.0
hypothesis: "test"
goals:
  - goal_id: G1
    title: "Goal"
    status: ready_for_execution
    purpose: "Test"
    verifiable_outcome: "Done"
    tasks:
      - task_id: T-1
        block_type: build
        title: "Task"
        instructions: "Do"
        verification:
          type: command
          command: "echo ok"
          expected_exit: 0
    gates: []
"#;
    fs::write(plan_dir.join("plan.yaml"), plan).unwrap();

    // First check
    Command::cargo_bin("cairn").unwrap()
        .args(["plan", "stale", plan_dir.to_str().unwrap()])
        .assert().success();

    // Second check — no changes
    Command::cargo_bin("cairn").unwrap()
        .args(["plan", "stale", plan_dir.to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("unchanged"));
}

#[test]
fn stale_detects_modified_file() {
    let root = TempDir::new().unwrap();
    let plan_dir = root.path().join("plans").join("test");
    fs::create_dir_all(plan_dir.join(".cairn")).unwrap();
    fs::create_dir_all(root.path().join(".cairn").join("kb")).unwrap();
    fs::write(root.path().join(".cairn").join("kb").join("doc.md"), "original").unwrap();

    let plan = r#"plan_id: stale-change
plan_version: "0.1.0"
status: ready_for_execution
target_agent: any
authored_by: test
authored_date: "2026-01-01"
license: Apache-2.0
hypothesis: "test"
goals:
  - goal_id: G1
    title: "Goal"
    status: ready_for_execution
    purpose: "Test"
    verifiable_outcome: "Done"
    tasks:
      - task_id: T-1
        block_type: build
        title: "Task"
        instructions: "Do"
        verification:
          type: command
          command: "echo ok"
          expected_exit: 0
    gates: []
"#;
    fs::write(plan_dir.join("plan.yaml"), plan).unwrap();

    // First check
    Command::cargo_bin("cairn").unwrap()
        .args(["plan", "stale", plan_dir.to_str().unwrap()])
        .assert().success();

    // Modify the file
    fs::write(root.path().join(".cairn").join("kb").join("doc.md"), "modified content").unwrap();

    // Second check — should detect change
    Command::cargo_bin("cairn").unwrap()
        .args(["plan", "stale", plan_dir.to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("Changed"))
        .stdout(predicate::str::contains("doc.md"));
}

#[test]
fn stale_detects_removed_file() {
    let root = TempDir::new().unwrap();
    let plan_dir = root.path().join("plans").join("test");
    fs::create_dir_all(plan_dir.join(".cairn")).unwrap();
    fs::create_dir_all(root.path().join(".cairn").join("kb")).unwrap();
    fs::write(root.path().join(".cairn").join("kb").join("doc.md"), "content").unwrap();

    let plan = r#"plan_id: stale-remove
plan_version: "0.1.0"
status: ready_for_execution
target_agent: any
authored_by: test
authored_date: "2026-01-01"
license: Apache-2.0
hypothesis: "test"
goals:
  - goal_id: G1
    title: "Goal"
    status: ready_for_execution
    purpose: "Test"
    verifiable_outcome: "Done"
    tasks:
      - task_id: T-1
        block_type: build
        title: "Task"
        instructions: "Do"
        verification:
          type: command
          command: "echo ok"
          expected_exit: 0
    gates: []
"#;
    fs::write(plan_dir.join("plan.yaml"), plan).unwrap();

    // First check
    Command::cargo_bin("cairn").unwrap()
        .args(["plan", "stale", plan_dir.to_str().unwrap()])
        .assert().success();

    // Remove the file
    fs::remove_file(root.path().join(".cairn").join("kb").join("doc.md")).unwrap();

    // Second check — should detect removal
    Command::cargo_bin("cairn").unwrap()
        .args(["plan", "stale", plan_dir.to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("Removed"))
        .stdout(predicate::str::contains("doc.md"));
}


#[test]
fn two_party_enforcement_rejects_executor_self_approval() {
    let dir = TempDir::new().unwrap();

    // Plan with roles declared — executor cannot approve
    let plan = r#"plan_id: two-party-test
plan_version: "0.1.0"
status: ready_for_execution
target_agent: any
authored_by: test
authored_date: "2026-01-01"
license: Apache-2.0
hypothesis: "Two-party enforcement works"
roles:
  executor: agent
  approver: human
goals:
  - goal_id: G1
    title: "Goal"
    status: ready_for_execution
    purpose: "Test"
    verifiable_outcome: "Done"
    tasks:
      - task_id: T-1
        block_type: build
        title: "The task"
        instructions: "Do it"
        reversibility: "yes"
        verification:
          type: file_exists
          path: out.txt
    gates:
      - gate_id: GATE-G1
        title: "Review"
        checklist:
          - "Looks good"
"#;
    fs::write(dir.path().join("plan.yaml"), plan).unwrap();
    fs::write(dir.path().join("out.txt"), "done").unwrap();

    // Initialize + complete T-1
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

    // Gate should be blocking
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("GATE BLOCKED"));

    // Executor tries to self-approve → REJECTED
    Command::cargo_bin("cairn")
        .unwrap()
        .args([
            "plan",
            "approve-gate",
            dir.path().to_str().unwrap(),
            "GATE-G1",
            "--approved-by",
            "agent",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Two-party enforcement"));

    // Approve without --approved-by when roles are declared → REJECTED
    Command::cargo_bin("cairn")
        .unwrap()
        .args([
            "plan",
            "approve-gate",
            dir.path().to_str().unwrap(),
            "GATE-G1",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("requires --approved-by"));

    // Human approves → ACCEPTED
    Command::cargo_bin("cairn")
        .unwrap()
        .args([
            "plan",
            "approve-gate",
            dir.path().to_str().unwrap(),
            "GATE-G1",
            "--approved-by",
            "human",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("Gate GATE-G1 approved"));

    // Plan should now be complete
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("Plan complete."));
}

#[test]
fn plan_without_roles_allows_approval_without_approved_by() {
    let dir = TempDir::new().unwrap();

    // Plan WITHOUT roles — backward compat, no enforcement
    let plan = r#"plan_id: no-roles-test
plan_version: "0.1.0"
status: ready_for_execution
target_agent: any
authored_by: test
authored_date: "2026-01-01"
license: Apache-2.0
hypothesis: "Backward compat"
goals:
  - goal_id: G1
    title: "Goal"
    status: ready_for_execution
    purpose: "Test"
    verifiable_outcome: "Done"
    tasks:
      - task_id: T-1
        block_type: build
        title: "The task"
        instructions: "Do it"
        reversibility: "yes"
        verification:
          type: file_exists
          path: out.txt
    gates:
      - gate_id: GATE-G1
        title: "Review"
        checklist:
          - "Looks good"
"#;
    fs::write(dir.path().join("plan.yaml"), plan).unwrap();
    fs::write(dir.path().join("out.txt"), "done").unwrap();

    // Initialize + complete T-1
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

    // Gate blocks
    Command::cargo_bin("cairn")
        .unwrap()
        .args(["plan", "current", dir.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("GATE BLOCKED"));

    // Approve without --approved-by → works (no roles = no enforcement)
    Command::cargo_bin("cairn")
        .unwrap()
        .args([
            "plan",
            "approve-gate",
            dir.path().to_str().unwrap(),
            "GATE-G1",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("Gate GATE-G1 approved"));
}
