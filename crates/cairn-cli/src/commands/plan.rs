use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::Subcommand;

use cairn_core::event_log::EventLog;
use cairn_core::events::{EventPayload, VerificationResult};
use cairn_core::graph::PlanGraph;
use cairn_core::plan::{Plan, Verification};

#[derive(Subcommand)]
pub enum PlanCommands {
    /// Show the current task
    Current {
        /// Path to the plan directory
        plan_dir: PathBuf,
    },
    /// Show the next task without advancing state
    Next {
        /// Path to the plan directory
        plan_dir: PathBuf,
    },
    /// Mark the current task as complete (runs tool-enforced verification)
    Complete {
        /// Path to the plan directory
        plan_dir: PathBuf,
    },
    /// Show metrics from the event log
    Metrics {
        /// Path to the plan directory
        plan_dir: PathBuf,
    },
}

impl PlanCommands {
    pub fn run(self) -> Result<()> {
        match self {
            Self::Current { plan_dir } => run_current(&plan_dir),
            Self::Next { plan_dir } => run_next(&plan_dir),
            Self::Complete { plan_dir } => run_complete(&plan_dir),
            Self::Metrics { plan_dir } => run_metrics(&plan_dir),
        }
    }
}

fn load_plan(plan_dir: &Path) -> Result<Plan> {
    let plan_path = plan_dir.join("plan.yaml");
    let content = std::fs::read_to_string(&plan_path)
        .with_context(|| format!("Failed to read {}", plan_path.display()))?;
    let plan: Plan = serde_yaml::from_str(&content).with_context(|| "Failed to parse plan.yaml")?;
    Ok(plan)
}

fn open_event_log(plan_dir: &Path) -> Result<EventLog> {
    let log_path = plan_dir.join(".cairn").join("events.log");
    EventLog::open(&log_path)
}

fn run_current(plan_dir: &Path) -> Result<()> {
    let plan = load_plan(plan_dir)?;
    let mut log = open_event_log(plan_dir)?;
    let events = log.replay()?;

    // Initialize plan if no events yet
    if events.is_empty() {
        log.append(EventPayload::PlanInitialized {
            plan_id: plan.plan_id.clone(),
        })?;
    }

    let events = log.replay()?;
    let graph = PlanGraph::build(&plan, &events);

    match &graph.current_task {
        Some(task_id) => {
            let task = plan
                .goals
                .iter()
                .flat_map(|g| &g.tasks)
                .find(|t| &t.task_id == task_id)
                .context("Current task not found in plan")?;

            // Emit TaskStarted if this is the first time presenting this task
            let node_status = &graph.graph[graph.task_index[task_id]].status;
            if *node_status == cairn_core::plan::TaskStatus::Pending {
                log.append(EventPayload::TaskStarted {
                    task_id: task_id.clone(),
                })?;
            }

            println!("═══ CURRENT TASK ═══");
            println!("Task:          {}", task.task_id);
            println!("Title:         {}", task.title);
            println!("Block type:    {:?}", task.block_type);
            println!(
                "Status:        {:?}",
                graph.graph[graph.task_index[task_id]].status
            );
            println!();
            println!("─── Instructions ───");
            println!("{}", task.instructions.trim());
            if let Some(ref v) = task.verification {
                println!();
                println!("─── Verification ───");
                println!("{:?}", v);
            }
            if let Some(ref r) = task.reversibility {
                println!();
                println!("Reversibility: {:?}", r);
            }
        }
        None => {
            println!("Plan complete.");
        }
    }
    Ok(())
}

fn run_next(plan_dir: &Path) -> Result<()> {
    let plan = load_plan(plan_dir)?;
    let log = open_event_log(plan_dir)?;
    let events = log.replay()?;
    let graph = PlanGraph::build(&plan, &events);

    // Find the task after current
    let all_tasks: Vec<_> = plan.goals.iter().flat_map(|g| &g.tasks).collect();

    let current_idx = graph
        .current_task
        .as_ref()
        .and_then(|current_id| all_tasks.iter().position(|t| &t.task_id == current_id));

    let next_task = current_idx.and_then(|idx| all_tasks.get(idx + 1));

    match next_task {
        Some(task) => {
            println!("═══ NEXT TASK ═══");
            println!("Task:          {}", task.task_id);
            println!("Title:         {}", task.title);
            println!("Block type:    {:?}", task.block_type);
        }
        None => {
            println!("No next task.");
        }
    }
    Ok(())
}

fn run_complete(plan_dir: &Path) -> Result<()> {
    let plan = load_plan(plan_dir)?;
    let mut log = open_event_log(plan_dir)?;
    let events = log.replay()?;
    let graph = PlanGraph::build(&plan, &events);

    let task_id = graph
        .current_task
        .context("No current task to complete — plan may already be complete")?;

    let task = plan
        .goals
        .iter()
        .flat_map(|g| &g.tasks)
        .find(|t| t.task_id == task_id)
        .context("Current task not found in plan")?;

    // Run verification if specified
    let verification_result = match &task.verification {
        Some(Verification::Command {
            command,
            expected_exit,
        }) => {
            let output = std::process::Command::new("sh")
                .arg("-c")
                .arg(command)
                .current_dir(plan_dir)
                .output()
                .with_context(|| format!("Failed to run verification command: {}", command))?;

            let exit_code = output.status.code().unwrap_or(-1);
            if exit_code == *expected_exit {
                VerificationResult::Pass
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr).to_string();
                VerificationResult::Fail {
                    diagnostic: format!(
                        "Expected exit {}, got {}. stderr: {}",
                        expected_exit, exit_code, stderr
                    ),
                }
            }
        }
        Some(Verification::FileExists { path }) => {
            if plan_dir.join(path).exists() {
                VerificationResult::Pass
            } else {
                VerificationResult::Fail {
                    diagnostic: format!("File not found: {}", path),
                }
            }
        }
        Some(Verification::FileContains { path, content }) => {
            let file_path = plan_dir.join(path);
            match std::fs::read_to_string(&file_path) {
                Ok(file_content) if file_content.contains(content.as_str()) => {
                    VerificationResult::Pass
                }
                Ok(_) => VerificationResult::Fail {
                    diagnostic: format!("File {} does not contain expected content", path),
                },
                Err(e) => VerificationResult::Fail {
                    diagnostic: format!("Cannot read {}: {}", path, e),
                },
            }
        }
        None => VerificationResult::Pass,
    };

    // Log TaskVerified event
    log.append(EventPayload::TaskVerified {
        task_id: task_id.clone(),
        result: verification_result.clone(),
    })?;

    match verification_result {
        VerificationResult::Pass => {
            log.append(EventPayload::TaskCompleted {
                task_id: task_id.clone(),
            })?;
            println!("Task {} complete.", task_id);
            Ok(())
        }
        VerificationResult::Fail { ref diagnostic } => {
            log.append(EventPayload::TaskFailed {
                task_id: task_id.clone(),
                reason: diagnostic.clone(),
            })?;
            println!("Task {} failed: {}", task_id, diagnostic);
            std::process::exit(1);
        }
        VerificationResult::Error { ref error } => {
            log.append(EventPayload::TaskFailed {
                task_id: task_id.clone(),
                reason: error.clone(),
            })?;
            println!("Task {} error: {}", task_id, error);
            std::process::exit(1);
        }
    }
}

fn run_metrics(plan_dir: &Path) -> Result<()> {
    let log = open_event_log(plan_dir)?;
    let events = log.replay()?;

    if events.is_empty() {
        println!("No events recorded yet.");
        return Ok(());
    }

    let first_ts = events.first().map(|e| e.timestamp);
    let last_ts = events.last().map(|e| e.timestamp);

    let mut blocks_completed = 0u64;
    let mut context_queries = 0u64;
    let mut token_deltas: Vec<u64> = Vec::new();
    let mut task_halts = 0u64;
    let mut gate_approvals = 0u64;
    let mut verify_pass_first = 0u64;
    let mut verify_total = 0u64;
    let mut verified_tasks: std::collections::HashSet<String> = std::collections::HashSet::new();

    for event in &events {
        match &event.payload {
            EventPayload::BlockCompleted { delta, .. } => {
                blocks_completed += 1;
                if let Some(d) = delta {
                    token_deltas.push(*d);
                }
            }
            EventPayload::ContextQueried { .. } => context_queries += 1,
            EventPayload::TaskHalted { .. } => task_halts += 1,
            EventPayload::GateApproved { .. } => gate_approvals += 1,
            EventPayload::TaskVerified { task_id, result } => {
                verify_total += 1;
                if matches!(result, VerificationResult::Pass) && !verified_tasks.contains(task_id) {
                    verify_pass_first += 1;
                }
                verified_tasks.insert(task_id.clone());
            }
            _ => {}
        }
    }

    let duration = match (first_ts, last_ts) {
        (Some(f), Some(l)) => {
            let dur = l - f;
            format!("{}m {}s", dur.num_minutes(), dur.num_seconds() % 60)
        }
        _ => "N/A".to_string(),
    };

    let avg_delta = if token_deltas.is_empty() {
        "N/A".to_string()
    } else {
        let sum: u64 = token_deltas.iter().sum();
        format!("{}", sum / token_deltas.len() as u64)
    };

    let first_pass_rate = if verify_total > 0 {
        format!(
            "{:.0}%",
            (verify_pass_first as f64 / verify_total as f64) * 100.0
        )
    } else {
        "N/A".to_string()
    };

    println!("═══ PLAN METRICS ═══");
    println!("Duration:                {}", duration);
    println!("Blocks completed:        {}", blocks_completed);
    println!("Context queries made:    {}", context_queries);
    println!("Token delta (avg/block): {}", avg_delta);
    println!("Verify first-pass rate:  {}", first_pass_rate);
    println!("Task halts:              {}", task_halts);
    println!("Human interventions:     {}", gate_approvals);

    Ok(())
}
