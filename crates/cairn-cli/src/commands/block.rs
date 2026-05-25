use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::Subcommand;

use cairn_core::event_log::EventLog;
use cairn_core::events::EventPayload;

#[derive(Subcommand)]
pub enum BlockCommands {
    /// Enter a block (log BlockEntered, print role card)
    Enter {
        /// Path to the plan directory
        plan_dir: PathBuf,
        /// Block ID
        block_id: String,
        /// Token count at entry
        #[arg(long)]
        tokens: Option<u64>,
    },
    /// Query project context
    Ask {
        /// Path to the plan directory
        plan_dir: PathBuf,
        /// Natural language question
        question: String,
    },
    /// Complete a block (log BlockCompleted with delta)
    Complete {
        /// Path to the plan directory
        plan_dir: PathBuf,
        /// Block ID
        block_id: String,
        /// Token count at exit
        #[arg(long)]
        tokens: Option<u64>,
    },
}

impl BlockCommands {
    pub fn run(self) -> Result<()> {
        match self {
            Self::Enter {
                plan_dir,
                block_id,
                tokens,
            } => run_enter(&plan_dir, &block_id, tokens),
            Self::Ask { plan_dir, question } => run_ask(&plan_dir, &question),
            Self::Complete {
                plan_dir,
                block_id,
                tokens,
            } => run_complete_block(&plan_dir, &block_id, tokens),
        }
    }
}

fn open_event_log(plan_dir: &Path) -> Result<EventLog> {
    let log_path = plan_dir.join(".cairn").join("events.log");
    EventLog::open(&log_path)
}

fn run_enter(plan_dir: &Path, block_id: &str, tokens_start: Option<u64>) -> Result<()> {
    let mut log = open_event_log(plan_dir)?;

    log.append(EventPayload::BlockEntered {
        block_id: block_id.to_string(),
        tokens_start,
    })?;

    // Try to load a role card from templates
    let templates_dir = plan_dir.join(".cairn").join("templates");
    if templates_dir.exists() {
        // Look for a generic role card or block-type-specific one
        let generic = templates_dir.join("role_card.md");
        if generic.exists() {
            let content = std::fs::read_to_string(&generic)?;
            println!("─── Role Card ───");
            println!("{}", content.trim());
            println!();
        }
    }

    println!("Block {} entered.", block_id);
    if let Some(t) = tokens_start {
        println!("Tokens at entry: {}", t);
    }
    Ok(())
}

fn run_ask(plan_dir: &Path, question: &str) -> Result<()> {
    let mut log = open_event_log(plan_dir)?;

    // Tokenize query
    let terms: Vec<String> = question
        .to_lowercase()
        .split_whitespace()
        .map(String::from)
        .collect();

    let mut best_score = 0usize;
    let mut best_source = String::new();
    let mut best_excerpt = String::new();
    let mut total_matches = 0usize;

    // Search event log
    let events = log.replay()?;
    for (i, event) in events.iter().enumerate() {
        let text = serde_json::to_string(&event.payload)
            .unwrap_or_default()
            .to_lowercase();
        let score = terms.iter().filter(|t| text.contains(t.as_str())).count();
        if score > 0 {
            total_matches += 1;
            if score > best_score {
                best_score = score;
                best_source = format!("events.log#event-{}", i);
                best_excerpt = text.chars().take(500).collect();
            }
        }
    }

    // Search .cairn/kb/
    search_directory(
        plan_dir,
        ".cairn/kb",
        &terms,
        &mut best_score,
        &mut best_source,
        &mut best_excerpt,
        &mut total_matches,
    )?;

    // Search .cairn/brainstorms/
    search_directory(
        plan_dir,
        ".cairn/brainstorms",
        &terms,
        &mut best_score,
        &mut best_source,
        &mut best_excerpt,
        &mut total_matches,
    )?;

    // Log ContextQueried event
    let result_ref = if best_score > 0 {
        best_source.clone()
    } else {
        "none".to_string()
    };
    log.append(EventPayload::ContextQueried {
        query: question.to_string(),
        result_ref,
    })?;

    // Output
    if best_score > 0 {
        println!("[source: {}]", best_source);
        println!("{}", best_excerpt);
        if total_matches > 1 {
            println!("({} other results found)", total_matches - 1);
        }
    } else {
        println!("No context found for: {}", question);
    }

    Ok(())
}

fn search_directory(
    plan_dir: &Path,
    rel_dir: &str,
    terms: &[String],
    best_score: &mut usize,
    best_source: &mut String,
    best_excerpt: &mut String,
    total_matches: &mut usize,
) -> Result<()> {
    let dir = plan_dir.join(rel_dir);
    if !dir.exists() {
        return Ok(());
    }

    let entries =
        std::fs::read_dir(&dir).with_context(|| format!("Failed to read {}", dir.display()))?;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }

        let content = match std::fs::read_to_string(&path) {
            Ok(c) => c,
            Err(_) => continue, // Skip non-UTF8 files
        };

        let lower = content.to_lowercase();
        let score = terms.iter().filter(|t| lower.contains(t.as_str())).count();

        if score > 0 {
            *total_matches += 1;
            if score > *best_score {
                *best_score = score;
                let rel_path = path.strip_prefix(plan_dir).unwrap_or(&path);
                // Find first matching line
                let first_line = content
                    .lines()
                    .enumerate()
                    .find(|(_, line)| {
                        let ll = line.to_lowercase();
                        terms.iter().any(|t| ll.contains(t.as_str()))
                    })
                    .map(|(i, _)| i + 1)
                    .unwrap_or(1);
                *best_source = format!("{}#L{}", rel_path.display(), first_line);
                *best_excerpt = content.chars().take(500).collect();
            }
        }
    }
    Ok(())
}

fn run_complete_block(plan_dir: &Path, block_id: &str, tokens_end: Option<u64>) -> Result<()> {
    let mut log = open_event_log(plan_dir)?;

    // Find the matching BlockEntered event to compute delta
    let events = log.replay()?;
    let tokens_start = events.iter().rev().find_map(|e| {
        if let EventPayload::BlockEntered {
            block_id: ref bid,
            tokens_start,
        } = e.payload
        {
            if bid == block_id {
                return tokens_start;
            }
        }
        None
    });

    let delta = match (tokens_start, tokens_end) {
        (Some(start), Some(end)) => Some(end.saturating_sub(start)),
        _ => None,
    };

    log.append(EventPayload::BlockCompleted {
        block_id: block_id.to_string(),
        tokens_end,
        delta,
    })?;

    println!("Block {} completed.", block_id);
    if let Some(d) = delta {
        println!("Token delta: {}", d);
    }
    Ok(())
}
