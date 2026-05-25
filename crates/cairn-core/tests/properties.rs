use cairn_core::plan::*;
use proptest::prelude::*;

fn arb_block_type() -> impl Strategy<Value = BlockType> {
    prop_oneof![
        Just(BlockType::Brainstorm),
        Just(BlockType::Research),
        Just(BlockType::Build),
        Just(BlockType::Verify),
        Just(BlockType::Decide),
        Just(BlockType::Gate),
        Just(BlockType::Plan),
        Just(BlockType::Experiment),
    ]
}

fn arb_task_status() -> impl Strategy<Value = TaskStatus> {
    prop_oneof![
        Just(TaskStatus::Pending),
        Just(TaskStatus::InProgress),
        Just(TaskStatus::Complete),
        Just(TaskStatus::Failed),
        Just(TaskStatus::Blocked),
    ]
}

fn arb_task() -> impl Strategy<Value = Task> {
    (
        "[a-zA-Z0-9-]{1,10}",
        arb_block_type(),
        "[a-zA-Z ]{1,20}",
        "[a-zA-Z ]{1,50}",
        arb_task_status(),
    )
        .prop_map(|(id, block_type, title, instructions, status)| Task {
            task_id: id,
            block_type,
            title,
            instructions,
            verification: None,
            reversibility: None,
            on_failure: None,
            role_card: None,
            status,
        })
}

fn arb_goal() -> impl Strategy<Value = Goal> {
    (
        "[A-Z][0-9]{1,2}",
        "[a-zA-Z ]{1,20}",
        "[a-zA-Z ]{1,30}",
        "[a-zA-Z ]{1,30}",
        proptest::collection::vec(arb_task(), 1..3),
    )
        .prop_map(|(id, title, purpose, outcome, tasks)| Goal {
            goal_id: id,
            title,
            status: PlanStatus::ReadyForExecution,
            purpose,
            verifiable_outcome: outcome,
            tasks,
            gates: vec![],
        })
}

fn arb_plan() -> impl Strategy<Value = Plan> {
    (
        "[a-z-]{1,10}",
        proptest::collection::vec(arb_goal(), 1..3),
    )
        .prop_map(|(id, goals)| Plan {
            plan_id: id,
            plan_version: "0.1.0".to_string(),
            status: PlanStatus::ReadyForExecution,
            target_agent: "any".to_string(),
            authored_by: "test".to_string(),
            authored_date: "2026-01-01".to_string(),
            license: "Apache-2.0".to_string(),
            hypothesis: "Testing".to_string(),
            goals,
        })
}

proptest! {
    #[test]
    fn plan_yaml_roundtrip_property(plan in arb_plan()) {
        let yaml = serde_yaml::to_string(&plan).unwrap();
        let parsed: Plan = serde_yaml::from_str(&yaml).unwrap();
        prop_assert_eq!(plan, parsed);
    }

    #[test]
    fn plan_json_roundtrip_property(plan in arb_plan()) {
        let json = serde_json::to_string(&plan).unwrap();
        let parsed: Plan = serde_json::from_str(&json).unwrap();
        prop_assert_eq!(plan, parsed);
    }

    #[test]
    fn task_yaml_roundtrip_property(task in arb_task()) {
        let yaml = serde_yaml::to_string(&task).unwrap();
        let parsed: Task = serde_yaml::from_str(&yaml).unwrap();
        prop_assert_eq!(task, parsed);
    }
}

// Event log property tests

use cairn_core::event_log::EventLog;
use cairn_core::events::EventPayload;
use tempfile::TempDir;

fn arb_event_payload() -> impl Strategy<Value = EventPayload> {
    prop_oneof![
        "[a-z]{1,5}".prop_map(|id| EventPayload::PlanInitialized { plan_id: id }),
        "[A-Z]-[0-9]".prop_map(|id| EventPayload::TaskStarted { task_id: id }),
        "[A-Z]-[0-9]".prop_map(|id| EventPayload::TaskCompleted { task_id: id }),
    ]
}

proptest! {
    #[test]
    fn append_replay_equivalence(payloads in proptest::collection::vec(arb_event_payload(), 1..10)) {
        let dir = TempDir::new().unwrap();
        let log_path = dir.path().join("events.log");

        let mut log = EventLog::open(&log_path).unwrap();
        let mut appended = Vec::new();

        for payload in payloads {
            let event = log.append(payload).unwrap();
            appended.push(event);
        }

        let replayed = log.replay().unwrap();
        prop_assert_eq!(appended.len(), replayed.len());
        for (a, r) in appended.iter().zip(replayed.iter()) {
            prop_assert_eq!(&a.event_id, &r.event_id);
            prop_assert_eq!(&a.payload, &r.payload);
        }
    }

    #[test]
    fn hash_chain_integrity(payloads in proptest::collection::vec(arb_event_payload(), 1..10)) {
        let dir = TempDir::new().unwrap();
        let log_path = dir.path().join("events.log");

        let mut log = EventLog::open(&log_path).unwrap();
        for payload in payloads {
            log.append(payload).unwrap();
        }

        // verify_chain should not fail
        log.verify_chain().unwrap();
    }
}
