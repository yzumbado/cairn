use cairn_core::plan::Plan;

#[test]
fn minimal_plan_parses() {
    let content = include_str!("../../../examples/minimal-plan/plan.yaml");
    let plan: Plan = serde_yaml::from_str(content).unwrap();
    assert_eq!(plan.plan_id, "minimal-example");
    assert_eq!(plan.goals.len(), 1);
    assert_eq!(plan.goals[0].tasks.len(), 1);
    assert_eq!(plan.goals[0].tasks[0].task_id, "T-1.1");
}
