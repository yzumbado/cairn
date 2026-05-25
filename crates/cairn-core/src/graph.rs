use std::collections::HashMap;

use petgraph::graph::{DiGraph, NodeIndex};

use crate::events::{Event, EventPayload};
use crate::plan::{Plan, Task, TaskStatus};

#[derive(Debug, Clone)]
pub struct TaskNode {
    pub task: Task,
    pub status: TaskStatus,
}

#[derive(Debug, Clone)]
pub struct DependencyEdge {
    pub relation: String,
}

pub struct PlanGraph {
    pub graph: DiGraph<TaskNode, DependencyEdge>,
    pub task_index: HashMap<String, NodeIndex>,
    pub current_task: Option<String>,
}

impl PlanGraph {
    pub fn build(plan: &Plan, events: &[Event]) -> Self {
        let mut graph = DiGraph::new();
        let mut task_index = HashMap::new();
        let mut prev_node: Option<NodeIndex> = None;

        for goal in &plan.goals {
            for task in &goal.tasks {
                let node = graph.add_node(TaskNode {
                    task: task.clone(),
                    status: TaskStatus::Pending,
                });
                task_index.insert(task.task_id.clone(), node);

                if let Some(prev) = prev_node {
                    graph.add_edge(
                        prev,
                        node,
                        DependencyEdge {
                            relation: "follows".to_string(),
                        },
                    );
                }
                prev_node = Some(node);
            }
        }

        // Replay events to update status
        for event in events {
            match &event.payload {
                EventPayload::TaskStarted { task_id } => {
                    if let Some(&idx) = task_index.get(task_id) {
                        graph[idx].status = TaskStatus::InProgress;
                    }
                }
                EventPayload::TaskCompleted { task_id } => {
                    if let Some(&idx) = task_index.get(task_id) {
                        graph[idx].status = TaskStatus::Complete;
                    }
                }
                EventPayload::TaskFailed { task_id, .. } => {
                    if let Some(&idx) = task_index.get(task_id) {
                        graph[idx].status = TaskStatus::Failed;
                    }
                }
                EventPayload::TaskHalted { task_id, .. } => {
                    if let Some(&idx) = task_index.get(task_id) {
                        graph[idx].status = TaskStatus::Blocked;
                    }
                }
                EventPayload::TaskResolved { task_id, .. } => {
                    if let Some(&idx) = task_index.get(task_id) {
                        graph[idx].status = TaskStatus::InProgress;
                    }
                }
                _ => {}
            }
        }

        // Find current task: first non-complete task
        let current_task = plan
            .goals
            .iter()
            .flat_map(|g| &g.tasks)
            .find(|t| {
                task_index
                    .get(&t.task_id)
                    .map(|&idx| graph[idx].status != TaskStatus::Complete)
                    .unwrap_or(false)
            })
            .map(|t| t.task_id.clone());

        Self {
            graph,
            task_index,
            current_task,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_graph_from_minimal_plan() {
        let content = include_str!("../../../examples/minimal-plan/plan.yaml");
        let plan: Plan = serde_yaml::from_str(content).unwrap();

        let graph = PlanGraph::build(&plan, &[]);

        assert_eq!(graph.graph.node_count(), 1);
        assert_eq!(graph.current_task, Some("T-1.1".to_string()));
    }
}
