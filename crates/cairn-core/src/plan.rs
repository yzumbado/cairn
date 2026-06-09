use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PlanStatus {
    ReadyForExecution,
    InProgress,
    Complete,
    Paused,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum BlockType {
    Brainstorm,
    Research,
    Build,
    Verify,
    Decide,
    Gate,
    Plan,
    Experiment,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    #[default]
    Pending,
    InProgress,
    Complete,
    Failed,
    Blocked,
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
    Command { command: String, expected_exit: i32 },
    FileExists { path: String },
    FileContains { path: String, content: String },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub struct Task {
    pub task_id: String,
    pub block_type: BlockType,
    pub title: String,
    pub instructions: String,
    #[serde(default)]
    pub verification: Option<Verification>,
    #[serde(default)]
    pub reversibility: Option<Reversibility>,
    #[serde(default)]
    pub on_failure: Option<String>,
    #[serde(default)]
    pub role_card: Option<RoleCard>,
    #[serde(default)]
    pub status: TaskStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub struct Gate {
    pub gate_id: String,
    pub title: String,
    #[serde(default)]
    pub checklist: Vec<String>,
    #[serde(default)]
    pub approval_format: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub struct Goal {
    pub goal_id: String,
    pub title: String,
    pub status: PlanStatus,
    pub purpose: String,
    pub verifiable_outcome: String,
    #[serde(default)]
    pub tasks: Vec<Task>,
    #[serde(default)]
    pub gates: Vec<Gate>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactSubtype {
    Brainstorm,
    KnowledgeBase,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub struct Decision {
    pub choice: String,
    pub rationale: String,
    #[serde(default)]
    pub considered: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub struct BrainstormArtifact {
    pub artifact_id: String,
    pub hypothesis: String,
    pub brief: String,
    #[serde(default)]
    pub decisions: Vec<Decision>,
    #[serde(default)]
    pub open_questions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub struct KbEntry {
    pub kb_id: String,
    pub title: String,
    pub topic: String,
    pub version: String,
    pub source_block: String,
    pub authored: DateTime<Utc>,
    pub last_updated: DateTime<Utc>,
    pub findings: String,
    #[serde(default)]
    pub open_questions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub struct PlanBlockSchema {
    #[serde(default)]
    pub input_kinds: Vec<String>,
    pub persona: String,
    #[serde(default)]
    pub output_kinds: Vec<String>,
    pub win_condition: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub struct ExperimentProtocol {
    pub brief: String,
    pub condition: String,
    #[serde(default)]
    pub debrief_questions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub struct ObservationArtifact {
    pub artifact_id: String,
    pub condition: String,
    #[serde(default)]
    pub metrics: std::collections::HashMap<String, String>,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub struct RoleCard {
    pub character: String,
    pub mission: String,
    #[serde(default)]
    pub moves: Vec<String>,
    pub win_condition: String,
}

/// Roles declared in a plan for two-party enforcement.
/// The executor cannot approve gates/doors — only the approver role can.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub struct PlanRoles {
    pub executor: String,
    pub approver: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub struct Plan {
    pub plan_id: String,
    pub plan_version: String,
    pub status: PlanStatus,
    pub target_agent: String,
    pub authored_by: String,
    pub authored_date: String,
    pub license: String,
    pub hypothesis: String,
    #[serde(default)]
    pub goals: Vec<Goal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roles: Option<PlanRoles>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_task() -> Task {
        Task {
            task_id: "T-1.1".to_string(),
            block_type: BlockType::Build,
            title: "Create something".to_string(),
            instructions: "Do the thing".to_string(),
            verification: Some(Verification::Command {
                command: "cargo build".to_string(),
                expected_exit: 0,
            }),
            reversibility: Some(Reversibility::Yes),
            on_failure: Some("Fix it".to_string()),
            role_card: None,
            status: TaskStatus::Pending,
        }
    }

    fn sample_goal() -> Goal {
        Goal {
            goal_id: "G1".to_string(),
            title: "Goal 1".to_string(),
            status: PlanStatus::ReadyForExecution,
            purpose: "Test goal".to_string(),
            verifiable_outcome: "It works".to_string(),
            tasks: vec![sample_task()],
            gates: vec![],
        }
    }

    fn sample_plan() -> Plan {
        Plan {
            plan_id: "test-plan".to_string(),
            plan_version: "0.1.0".to_string(),
            status: PlanStatus::ReadyForExecution,
            target_agent: "any".to_string(),
            authored_by: "test".to_string(),
            authored_date: "2026-01-01".to_string(),
            license: "Apache-2.0".to_string(),
            hypothesis: "Testing works".to_string(),
            goals: vec![sample_goal()],
            roles: None,
        }
    }

    #[test]
    fn plan_yaml_roundtrip() {
        let plan = sample_plan();
        let yaml = serde_yaml::to_string(&plan).unwrap();
        let parsed: Plan = serde_yaml::from_str(&yaml).unwrap();
        assert_eq!(plan, parsed);
    }

    #[test]
    fn plan_json_roundtrip() {
        let plan = sample_plan();
        let json = serde_json::to_string(&plan).unwrap();
        let parsed: Plan = serde_json::from_str(&json).unwrap();
        assert_eq!(plan, parsed);
    }

    #[test]
    fn goal_and_task_roundtrip() {
        let goal = sample_goal();
        let yaml = serde_yaml::to_string(&goal).unwrap();
        let parsed: Goal = serde_yaml::from_str(&yaml).unwrap();
        assert_eq!(goal, parsed);
    }

    #[test]
    fn frontmatter_parse() {
        use crate::parse::parse_doc;

        let content = "---\nkb_id: test\ntitle: Test\n---\nBody content here";

        #[derive(Debug, serde::Deserialize, PartialEq)]
        struct TestFm {
            kb_id: String,
            title: String,
        }

        let doc = parse_doc::<TestFm>(content).unwrap();
        assert_eq!(doc.frontmatter.kb_id, "test");
        assert_eq!(doc.frontmatter.title, "Test");
        assert_eq!(doc.body, "Body content here");
    }

    #[test]
    fn unknown_enum_variant_produces_error() {
        let yaml = "unknown_variant";
        let result = serde_yaml::from_str::<BlockType>(yaml);
        assert!(result.is_err());
    }

    #[test]
    fn brainstorm_artifact_yaml_roundtrip() {
        let artifact = BrainstormArtifact {
            artifact_id: "bs-001".to_string(),
            hypothesis: "Test hypothesis".to_string(),
            brief: "Brief summary".to_string(),
            decisions: vec![Decision {
                choice: "Option A".to_string(),
                rationale: "Because reasons".to_string(),
                considered: vec!["Option B".to_string()],
            }],
            open_questions: vec!["What about X?".to_string()],
        };
        let yaml = serde_yaml::to_string(&artifact).unwrap();
        let parsed: BrainstormArtifact = serde_yaml::from_str(&yaml).unwrap();
        assert_eq!(artifact, parsed);
    }

    #[test]
    fn kb_entry_yaml_roundtrip() {
        let entry = KbEntry {
            kb_id: "kb-001".to_string(),
            title: "Test KB".to_string(),
            topic: "testing".to_string(),
            version: "0.1.0".to_string(),
            source_block: "T-1.1".to_string(),
            authored: Utc::now(),
            last_updated: Utc::now(),
            findings: "Found things".to_string(),
            open_questions: vec!["Why?".to_string()],
        };
        let yaml = serde_yaml::to_string(&entry).unwrap();
        let parsed: KbEntry = serde_yaml::from_str(&yaml).unwrap();
        assert_eq!(entry, parsed);
    }

    #[test]
    fn experiment_protocol_roundtrip() {
        let protocol = ExperimentProtocol {
            brief: "Test experiment".to_string(),
            condition: "vanilla".to_string(),
            debrief_questions: vec!["How long?".to_string()],
        };
        let yaml = serde_yaml::to_string(&protocol).unwrap();
        let parsed: ExperimentProtocol = serde_yaml::from_str(&yaml).unwrap();
        assert_eq!(protocol, parsed);
    }

    #[test]
    fn role_card_roundtrip() {
        let card = RoleCard {
            character: "executor".to_string(),
            mission: "Execute tasks".to_string(),
            moves: vec!["cairn plan current".to_string()],
            win_condition: "Task complete".to_string(),
        };
        let yaml = serde_yaml::to_string(&card).unwrap();
        let parsed: RoleCard = serde_yaml::from_str(&yaml).unwrap();
        assert_eq!(card, parsed);
    }
}
