use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum VerificationResult {
    Pass,
    Fail { diagnostic: String },
    Error { error: String },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case", tag = "type")]
pub enum EventPayload {
    PlanInitialized { plan_id: String },
    TaskStarted { task_id: String },
    TaskCompleted { task_id: String },
    TaskFailed { task_id: String, reason: String },
    GateOpened { gate_id: String },
    GateApproved { gate_id: String },
    BlockEntered { block_id: String, tokens_start: Option<u64> },
    ContextQueried { query: String, result_ref: String },
    BlockCompleted { block_id: String, tokens_end: Option<u64>, delta: Option<u64> },
    TaskHalted { task_id: String, question: String, is_blocker: bool },
    TaskResolved { task_id: String, answer: String },
    TaskVerified { task_id: String, result: VerificationResult },
    DecisionRecorded { task_id: String, options: Vec<String>, chose: String, because: String },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Event {
    pub event_id: String,
    pub timestamp: DateTime<Utc>,
    pub prev_event_hash: Option<String>,
    pub payload: EventPayload,
}

impl Event {
    pub fn hash(&self) -> String {
        let json = serde_json::to_string(self).expect("Event must be serializable");
        let digest = Sha256::digest(json.as_bytes());
        format!("{:x}", digest)
    }
}
