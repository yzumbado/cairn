use std::fs;
use std::time::Instant;

use cairn_core::event_log::EventLog;
use cairn_core::events::EventPayload;
use cairn_core::graph::PlanGraph;
use cairn_core::plan::{BlockType, Goal, Plan, PlanStatus, Task, TaskStatus};
use tempfile::TempDir;

fn generate_large_plan(task_count: usize) -> Plan {
    let tasks: Vec<Task> = (1..=task_count)
        .map(|i| Task {
            task_id: format!("T-{}", i),
            block_type: BlockType::Build,
            title: format!("Task {}", i),
            instructions: format!("Do thing {}", i),
            verification: None,
            reversibility: None,
            on_failure: None,
            role_card: None,
            status: TaskStatus::Pending,
        })
        .collect();

    Plan {
        plan_id: "load-test".to_string(),
        plan_version: "0.1.0".to_string(),
        status: PlanStatus::ReadyForExecution,
        target_agent: "any".to_string(),
        authored_by: "test".to_string(),
        authored_date: "2026-01-01".to_string(),
        license: "Apache-2.0".to_string(),
        hypothesis: "Load test".to_string(),
        roles: None,
        goals: vec![Goal {
            goal_id: "G1".to_string(),
            title: "Load test goal".to_string(),
            status: PlanStatus::ReadyForExecution,
            purpose: "Test performance".to_string(),
            verifiable_outcome: "Fast".to_string(),
            tasks,
            gates: vec![],
        }],
    }
}

#[test]
fn load_test_500_events_under_5_seconds() {
    let dir = TempDir::new().unwrap();
    let log_path = dir.path().join("events.log");

    // Generate 500 events
    let mut log = EventLog::open(&log_path).unwrap();
    log.append(EventPayload::PlanInitialized {
        plan_id: "load-test".to_string(),
    })
    .unwrap();

    for i in 1..=100 {
        log.append(EventPayload::TaskStarted {
            task_id: format!("T-{}", i),
        })
        .unwrap();
        log.append(EventPayload::TaskVerified {
            task_id: format!("T-{}", i),
            result: cairn_core::events::VerificationResult::Pass,
            command: None,
            exit_code: None,
            output_snippet: None,
        })
        .unwrap();
        log.append(EventPayload::TaskCompleted {
            task_id: format!("T-{}", i),
        })
        .unwrap();
        log.append(EventPayload::BlockEntered {
            block_id: format!("B-{}", i),
            tokens_start: Some(i as u64 * 100),
        })
        .unwrap();
        log.append(EventPayload::BlockCompleted {
            block_id: format!("B-{}", i),
            tokens_end: Some(i as u64 * 100 + 50),
            delta: Some(50),
        })
        .unwrap();
    }

    let plan = generate_large_plan(100);

    // Time the replay + graph build
    let start = Instant::now();
    let log2 = EventLog::open(&log_path).unwrap();
    let events = log2.replay().unwrap();
    let _graph = PlanGraph::build(&plan, &events);
    let elapsed = start.elapsed();

    assert!(
        elapsed.as_secs() < 5,
        "Replay + graph build took {:?}, expected < 5s",
        elapsed
    );
}

#[test]
fn chaos_corrupt_event_line_reports_error() {
    let dir = TempDir::new().unwrap();
    let log_path = dir.path().join("events.log");

    let mut log = EventLog::open(&log_path).unwrap();
    log.append(EventPayload::PlanInitialized {
        plan_id: "test".to_string(),
    })
    .unwrap();
    log.append(EventPayload::TaskStarted {
        task_id: "T-1".to_string(),
    })
    .unwrap();

    // Corrupt the second line
    let content = fs::read_to_string(&log_path).unwrap();
    let mut lines: Vec<&str> = content.lines().collect();
    lines[1] = "CORRUPTED DATA HERE";
    fs::write(&log_path, lines.join("\n")).unwrap();

    // Replay should fail with a clear error (not panic)
    let log2 = EventLog::open(&log_path);
    assert!(log2.is_err());
    let err_msg = format!("{:#}", log2.err().unwrap());
    assert!(
        err_msg.contains("parse") || err_msg.contains("line"),
        "Error should mention parsing: {}",
        err_msg
    );
}

#[test]
fn chaos_verify_chain_detects_corruption() {
    let dir = TempDir::new().unwrap();
    let log_path = dir.path().join("events.log");

    let mut log = EventLog::open(&log_path).unwrap();
    log.append(EventPayload::PlanInitialized {
        plan_id: "test".to_string(),
    })
    .unwrap();
    log.append(EventPayload::TaskStarted {
        task_id: "T-1".to_string(),
    })
    .unwrap();
    log.append(EventPayload::TaskCompleted {
        task_id: "T-1".to_string(),
    })
    .unwrap();

    // Modify the middle event's content (but keep valid JSON)
    let content = fs::read_to_string(&log_path).unwrap();
    let modified = content.replacen("T-1", "T-TAMPERED", 1);
    fs::write(&log_path, modified).unwrap();

    let log2 = EventLog::open(&log_path).unwrap();
    let result = log2.verify_chain();
    assert!(result.is_err());
    let err_msg = format!("{}", result.unwrap_err());
    assert!(
        err_msg.contains("Hash chain broken"),
        "Should report hash chain break: {}",
        err_msg
    );
}

#[test]
fn chaos_truncated_log_resumes_from_last_complete() {
    let dir = TempDir::new().unwrap();
    let log_path = dir.path().join("events.log");

    let mut log = EventLog::open(&log_path).unwrap();
    log.append(EventPayload::PlanInitialized {
        plan_id: "test".to_string(),
    })
    .unwrap();
    log.append(EventPayload::TaskStarted {
        task_id: "T-1".to_string(),
    })
    .unwrap();
    log.append(EventPayload::TaskCompleted {
        task_id: "T-1".to_string(),
    })
    .unwrap();

    // Truncate: remove last line (simulate crash mid-write of next event)
    let content = fs::read_to_string(&log_path).unwrap();
    let lines: Vec<&str> = content.lines().collect();
    let truncated = lines[..2].join("\n") + "\n";
    fs::write(&log_path, truncated).unwrap();

    // Should still open and replay the 2 valid events
    let log2 = EventLog::open(&log_path).unwrap();
    let events = log2.replay().unwrap();
    assert_eq!(events.len(), 2);
}

#[test]
fn chaos_invalid_yaml_frontmatter_reports_line() {
    use cairn_core::parse::parse_doc;

    let content = "---\ninvalid: [unclosed\n---\nBody";

    #[derive(Debug, serde::Deserialize)]
    struct TestFm {
        #[allow(dead_code)]
        invalid: String,
    }

    let result = parse_doc::<TestFm>(content);
    assert!(result.is_err());
    // Should produce a meaningful error, not a panic
    let err_msg = format!("{}", result.unwrap_err());
    assert!(!err_msg.is_empty(), "Error message should not be empty");
}
