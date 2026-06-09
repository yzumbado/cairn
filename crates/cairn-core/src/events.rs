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
pub struct FileHash {
    pub path: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case", tag = "type")]
pub enum EventPayload {
    PlanInitialized {
        plan_id: String,
    },
    TaskStarted {
        task_id: String,
    },
    TaskCompleted {
        task_id: String,
    },
    TaskFailed {
        task_id: String,
        reason: String,
    },
    GateOpened {
        gate_id: String,
    },
    GateApproved {
        gate_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        feedback: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        approved_by: Option<String>,
    },
    DoorBlocked {
        task_id: String,
    },
    DoorApproved {
        task_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        feedback: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        approved_by: Option<String>,
    },
    BlockEntered {
        block_id: String,
        tokens_start: Option<u64>,
    },
    ContextQueried {
        query: String,
        result_ref: String,
    },
    BlockCompleted {
        block_id: String,
        tokens_end: Option<u64>,
        delta: Option<u64>,
    },
    TaskHalted {
        task_id: String,
        question: String,
        is_blocker: bool,
    },
    TaskResolved {
        task_id: String,
        answer: String,
    },
    TaskVerified {
        task_id: String,
        result: VerificationResult,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        command: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        exit_code: Option<i32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        output_snippet: Option<String>,
    },
    DecisionRecorded {
        task_id: String,
        options: Vec<String>,
        chose: String,
        because: String,
    },
    StaleCheck {
        hashes: Vec<FileHash>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Event {
    pub event_id: String,
    pub timestamp: DateTime<Utc>,
    pub prev_event_hash: Option<String>,
    pub payload: EventPayload,
}

impl Event {
    /// Compute SHA-256 hash of this event's JSON representation.
    /// Infallible: all Event fields derive Serialize, so serialization cannot fail.
    pub fn hash(&self) -> String {
        // Safety: Event and all its fields derive Serialize. This cannot fail
        // unless serde_json itself is broken, which would be a library bug.
        let json = serde_json::to_string(self).unwrap_or_else(|_| {
            // Fallback: hash the debug representation if JSON somehow fails
            format!("{:?}", self)
        });
        let digest = Sha256::digest(json.as_bytes());
        format!("{:x}", digest)
    }
}

/// Hash all .cairn/kb/*.md files relative to a given root directory.
/// Returns a sorted Vec<FileHash> for deterministic comparison.
pub fn hash_kb_files(root: &std::path::Path) -> Vec<FileHash> {
    let kb_dir = root.join(".cairn").join("kb");
    let mut results = Vec::new();

    if let Ok(entries) = std::fs::read_dir(&kb_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().map(|e| e == "md").unwrap_or(false) {
                if let Ok(content) = std::fs::read(&path) {
                    let hash = Sha256::digest(&content);
                    let relative = path
                        .strip_prefix(root)
                        .unwrap_or(&path)
                        .to_string_lossy()
                        .to_string();
                    results.push(FileHash {
                        path: relative,
                        sha256: format!("{:x}", hash),
                    });
                }
            }
        }
    }

    results.sort_by(|a, b| a.path.cmp(&b.path));
    results
}
