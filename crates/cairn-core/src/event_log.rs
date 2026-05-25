use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use chrono::Utc;

use crate::events::{Event, EventPayload};

pub struct EventLog {
    path: PathBuf,
    last_hash: Option<String>,
}

impl EventLog {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let last_hash = if path.exists() {
            let events = Self::read_events(&path)?;
            events.last().map(|e| e.hash())
        } else {
            None
        };
        Ok(Self { path, last_hash })
    }

    pub fn append(&mut self, payload: EventPayload) -> Result<Event> {
        let event = Event {
            event_id: uuid_v4(),
            timestamp: Utc::now(),
            prev_event_hash: self.last_hash.clone(),
            payload,
        };

        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).context("Failed to create event log directory")?;
        }

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .context("Failed to open event log")?;

        let line = serde_json::to_string(&event).context("Failed to serialize event")?;
        writeln!(file, "{}", line).context("Failed to write event")?;
        file.flush().context("Failed to flush event log")?;

        self.last_hash = Some(event.hash());
        Ok(event)
    }

    pub fn replay(&self) -> Result<Vec<Event>> {
        if !self.path.exists() {
            return Ok(vec![]);
        }
        Self::read_events(&self.path)
    }

    pub fn verify_chain(&self) -> Result<()> {
        let events = self.replay()?;
        let mut prev_hash: Option<String> = None;

        for (i, event) in events.iter().enumerate() {
            if event.prev_event_hash != prev_hash {
                anyhow::bail!(
                    "Hash chain broken at event {}: expected prev_hash {:?}, got {:?}",
                    i,
                    prev_hash,
                    event.prev_event_hash
                );
            }
            prev_hash = Some(event.hash());
        }
        Ok(())
    }

    fn read_events(path: &Path) -> Result<Vec<Event>> {
        let file =
            fs::File::open(path).with_context(|| format!("Failed to open {}", path.display()))?;
        let reader = BufReader::new(file);
        let mut events = Vec::new();

        for (i, line) in reader.lines().enumerate() {
            let line = line.with_context(|| format!("Failed to read line {}", i))?;
            if line.trim().is_empty() {
                continue;
            }
            let event: Event = serde_json::from_str(&line)
                .with_context(|| format!("Failed to parse event at line {}", i))?;
            events.push(event);
        }
        Ok(events)
    }
}

fn uuid_v4() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let random: u64 = {
        // Simple entropy from memory address + nanos
        let stack_var = 0u8;
        let addr = &stack_var as *const u8 as u64;
        addr.wrapping_mul(nanos as u64).wrapping_add(nanos as u64)
    };
    format!("{:016x}{:016x}", nanos as u64, random)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn append_replay_verify() {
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

        let events = log.replay().unwrap();
        assert_eq!(events.len(), 3);

        log.verify_chain().unwrap();
    }
}
