use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::Subcommand;

use cairn_core::event_log::EventLog;
use cairn_core::events::{Event, EventPayload, FileHash, VerificationResult, hash_kb_files};
use cairn_core::graph::PlanGraph;
use cairn_core::plan::{Gate, Goal, Plan, Task, Verification};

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
    /// Compare two experiment conditions (produces scorecard)
    Compare {
        /// Path to condition A directory (vanilla — has observation.md)
        path_a: PathBuf,
        /// Path to condition B directory (Cairn — has .cairn/events.log)
        path_b: PathBuf,
    },
    /// Approve a gate that is currently blocking progress
    ApproveGate {
        /// Path to the plan directory
        plan_dir: PathBuf,
        /// The gate_id to approve
        gate_id: String,
        /// Optional feedback message to record with the approval
        #[arg(long)]
        feedback: Option<String>,
        /// Identity of the approver (required if plan declares roles)
        #[arg(long)]
        approved_by: Option<String>,
    },
    /// Approve a one-way door (task-level) that is currently blocking progress
    ApproveDoor {
        /// Path to the plan directory
        plan_dir: PathBuf,
        /// The task_id of the irreversible task to approve
        task_id: String,
        /// Optional feedback message to record with the approval
        #[arg(long)]
        feedback: Option<String>,
        /// Identity of the approver (required if plan declares roles)
        #[arg(long)]
        approved_by: Option<String>,
    },
    /// Show the door map — all one-way and conditional doors with their status
    Doors {
        /// Path to the plan directory
        plan_dir: PathBuf,
    },
    /// Check for stale KB files (changed since last check)
    Stale {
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
            Self::Compare { path_a, path_b } => run_compare(&path_a, &path_b),
            Self::ApproveGate { plan_dir, gate_id, feedback, approved_by } => run_approve_gate(&plan_dir, &gate_id, feedback.as_deref(), approved_by.as_deref()),
            Self::ApproveDoor { plan_dir, task_id, feedback, approved_by } => run_approve_door(&plan_dir, &task_id, feedback.as_deref(), approved_by.as_deref()),
            Self::Doors { plan_dir } => run_doors(&plan_dir),
            Self::Stale { plan_dir } => run_stale(&plan_dir),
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

/// Cap output to first 500 + last 500 chars if over 1000.
fn cap_snippet(output: &str) -> String {
    if output.len() <= 1000 {
        return output.to_string();
    }
    let first = &output[..500];
    let last = &output[output.len() - 500..];
    format!("{}…[snipped]…{}", first, last)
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

    // Staleness warning: check KB files vs last StaleCheck (non-blocking)
    let last_stale_check: Option<&Vec<FileHash>> = events.iter().rev().find_map(|e| {
        if let EventPayload::StaleCheck { hashes } = &e.payload {
            Some(hashes)
        } else {
            None
        }
    });
    if let Some(prev_hashes) = last_stale_check {
        let repo_root = plan_dir.join("../..").canonicalize().unwrap_or_else(|_| plan_dir.to_path_buf());
        let current_hashes = hash_kb_files(&repo_root);
        let prev_map: std::collections::HashMap<&str, &str> =
            prev_hashes.iter().map(|fh| (fh.path.as_str(), fh.sha256.as_str())).collect();
        let changed_count = current_hashes.iter().filter(|fh| {
            prev_map.get(fh.path.as_str()).map(|&h| h != fh.sha256).unwrap_or(true)
        }).count();
        if changed_count > 0 {
            println!("⚠ {} KB file(s) changed since last check — run cairn plan stale for details.", changed_count);
            println!();
        }
    }

    match &graph.current_task {
        Some(task_id) => {
            // Check for a blocking door (task-level) before gate (goal-level)
            let blocking_door = find_blocking_door(&plan, task_id, &events);
            if let Some(door_task) = blocking_door {
                let already_blocked = events.iter().any(|e| {
                    matches!(&e.payload, EventPayload::DoorBlocked { task_id } if task_id == &door_task.task_id)
                });
                if !already_blocked {
                    log.append(EventPayload::DoorBlocked {
                        task_id: door_task.task_id.clone(),
                    })?;
                }

                println!("═══ DOOR BLOCKED (one-way) ═══");
                println!();
                println!("Task {} — {} is marked irreversible.", door_task.task_id, door_task.title);
                println!("A human must approve before the plan can advance.");
                println!();
                println!(
                    "Run: cairn plan approve-door {} {}",
                    plan_dir.display(),
                    door_task.task_id
                );
                return Ok(());
            }

            // Check for a blocking gate before presenting the task
            let blocking_gate = find_blocking_gate(&plan, task_id, &events);
            if let Some(gate) = blocking_gate {
                // Emit GateOpened if this is the first time we hit this gate
                let already_opened = events.iter().any(|e| {
                    matches!(&e.payload, EventPayload::GateOpened { gate_id } if gate_id == &gate.gate_id)
                });
                if !already_opened {
                    log.append(EventPayload::GateOpened {
                        gate_id: gate.gate_id.clone(),
                    })?;
                }

                println!("═══ GATE BLOCKED ═══");
                println!();
                println!("Gate:  {} — {}", gate.gate_id, gate.title);
                println!();
                println!("Checklist:");
                for item in &gate.checklist {
                    println!("  • {}", item);
                }
                println!();
                println!("The plan cannot advance until this gate is approved.");
                println!(
                    "After reviewing, run: cairn plan approve-gate {} {}",
                    plan_dir.display(),
                    gate.gate_id
                );
                return Ok(());
            }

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

            // Compute progress
            let total_tasks: usize = plan.goals.iter().map(|g| g.tasks.len()).sum();
            let completed_tasks = plan
                .goals
                .iter()
                .flat_map(|g| &g.tasks)
                .filter(|t| {
                    graph
                        .task_index
                        .get(&t.task_id)
                        .map(|&idx| {
                            graph.graph[idx].status == cairn_core::plan::TaskStatus::Complete
                        })
                        .unwrap_or(false)
                })
                .count();

            // Find current goal
            let current_goal = plan
                .goals
                .iter()
                .find(|g| g.tasks.iter().any(|t| t.task_id == *task_id));
            let goal_title = current_goal
                .map(|g| g.goal_id.as_str())
                .unwrap_or("unknown");

            // Determine role based on block_type
            let role = match task.block_type {
                cairn_core::plan::BlockType::Build
                | cairn_core::plan::BlockType::Verify => {
                    "You are the plan-executor. You deliver what was decided.\n  You do not negotiate, speculate, or drift. Execute the task as\n  specified. Verify by tool, not by self-report."
                }
                cairn_core::plan::BlockType::Decide
                | cairn_core::plan::BlockType::Gate => {
                    "You are the cairn-maintainer. You hold the line.\n  Make sure every decision serves the hypothesis and survives\n  the cold-start test."
                }
                cairn_core::plan::BlockType::Brainstorm => {
                    "You are the plan-author. You discover what to build.\n  Explore options, surface decisions, record rationale."
                }
                cairn_core::plan::BlockType::Plan => {
                    "You are the planner. You structure work.\n  Name unknowns, order by risk, add review loops."
                }
                cairn_core::plan::BlockType::Research
                | cairn_core::plan::BlockType::Experiment => {
                    "You are the plan-executor. You deliver what was decided.\n  You do not negotiate, speculate, or drift."
                }
            };

            // Format win condition
            let win_condition = match &task.verification {
                Some(Verification::Command {
                    command,
                    expected_exit,
                }) => format!("{} → exit {}", command, expected_exit),
                Some(Verification::FileExists { path }) => format!("File exists: {}", path),
                Some(Verification::FileContains { path, content }) => {
                    format!("File {} contains: \"{}\"", path, content)
                }
                None => "No automated verification (manual check).".to_string(),
            };

            // Show previous gate/door feedback if present
            let last_feedback: Option<(&str, &str)> = events.iter().rev().find_map(|e| {
                match &e.payload {
                    EventPayload::GateApproved { gate_id, feedback: Some(fb), .. } => {
                        Some((gate_id.as_str(), fb.as_str()))
                    }
                    EventPayload::DoorApproved { task_id: tid, feedback: Some(fb), .. } => {
                        Some((tid.as_str(), fb.as_str()))
                    }
                    _ => None,
                }
            });
            if let Some((id, fb)) = last_feedback {
                println!("Previous gate/door feedback ({}): {}", id, fb);
                println!();
            }

            // Output the full observation
            println!("═══ LEVEL: {} ═══", task.task_id);
            println!();
            println!("WORLD:");
            println!("  {} — {}", plan.plan_id, plan.hypothesis.trim());
            println!(
                "  Progress: task {} of {} | Current: {} ({})",
                completed_tasks + 1,
                total_tasks,
                goal_title,
                task.task_id
            );

            // Show blocked status if halted
            let current_status = &graph.graph[graph.task_index[task_id]].status;
            if *current_status == cairn_core::plan::TaskStatus::Blocked {
                println!();
                println!("⏸ BLOCKED:");
                // Find the halt question from events
                let halt_question = events.iter().rev().find_map(|e| {
                    if let EventPayload::TaskHalted {
                        task_id: tid,
                        question,
                        ..
                    } = &e.payload
                    {
                        if tid == task_id {
                            Some(question.clone())
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                });
                if let Some(q) = halt_question {
                    println!("  Question: {}", q);
                }
                println!("  Resolve with: cairn task resolve --answer \"...\"");
            }
            println!();
            println!("ROLE:");
            println!("  {}", role);
            println!();
            println!("CHALLENGE:");
            println!("  {}", task.title);
            println!();
            for line in task.instructions.trim().lines() {
                println!("  {}", line);
            }
            println!();
            println!("TOOLS:");
            println!("  cairn block ask \"<question>\"       → query project history");
            println!("  cairn task halt --question \"...\"   → signal a genuine blocker");
            println!();
            println!("WIN CONDITION:");
            println!("  {}", win_condition);
            println!();
            println!("SIGNAL COMPLETION:");
            println!(
                "  When done, run: cairn plan complete {}",
                plan_dir.display()
            );
        }
        None => {
            // Before declaring complete, check if any completed goal has unapproved gates
            if let Some(gate) = find_any_unapproved_gate(&plan, &events) {
                let already_opened = events.iter().any(|e| {
                    matches!(&e.payload, EventPayload::GateOpened { gate_id } if gate_id == &gate.gate_id)
                });
                if !already_opened {
                    log.append(EventPayload::GateOpened {
                        gate_id: gate.gate_id.clone(),
                    })?;
                }

                println!("═══ GATE BLOCKED ═══");
                println!();
                println!("Gate:  {} — {}", gate.gate_id, gate.title);
                println!();
                println!("Checklist:");
                for item in &gate.checklist {
                    println!("  • {}", item);
                }
                println!();
                println!("The plan cannot advance until this gate is approved.");
                println!(
                    "After reviewing, run: cairn plan approve-gate {} {}",
                    plan_dir.display(),
                    gate.gate_id
                );
                return Ok(());
            }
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
    let (verification_result, ver_command, ver_exit_code, ver_snippet) = match &task.verification {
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
            let combined = format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            let snippet = cap_snippet(&combined);

            let result = if exit_code == *expected_exit {
                VerificationResult::Pass
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr).to_string();
                VerificationResult::Fail {
                    diagnostic: format!(
                        "Expected exit {}, got {}. stderr: {}",
                        expected_exit, exit_code, stderr
                    ),
                }
            };
            (result, Some(command.clone()), Some(exit_code), Some(snippet))
        }
        Some(Verification::FileExists { path }) => {
            let result = if plan_dir.join(path).exists() {
                VerificationResult::Pass
            } else {
                VerificationResult::Fail {
                    diagnostic: format!("File not found: {}", path),
                }
            };
            (result, None, None, None)
        }
        Some(Verification::FileContains { path, content }) => {
            let file_path = plan_dir.join(path);
            let result = match std::fs::read_to_string(&file_path) {
                Ok(file_content) if file_content.contains(content.as_str()) => {
                    VerificationResult::Pass
                }
                Ok(_) => VerificationResult::Fail {
                    diagnostic: format!("File {} does not contain expected content", path),
                },
                Err(e) => VerificationResult::Fail {
                    diagnostic: format!("Cannot read {}: {}", path, e),
                },
            };
            (result, None, None, None)
        }
        None => (VerificationResult::Pass, None, None, None),
    };

    // Log TaskVerified event
    log.append(EventPayload::TaskVerified {
        task_id: task_id.clone(),
        result: verification_result.clone(),
        command: ver_command,
        exit_code: ver_exit_code,
        output_snippet: ver_snippet,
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

/// Find a one-way door that currently blocks progress, if any.
/// A door blocks when: the task immediately BEFORE the current task has
/// reversibility:no (or conditional) AND no DoorApproved event exists for it.
fn find_blocking_door<'a>(plan: &'a Plan, current_task_id: &str, events: &[Event]) -> Option<&'a Task> {
    let all_tasks: Vec<&Task> = plan.goals.iter().flat_map(|g| &g.tasks).collect();
    let current_idx = all_tasks.iter().position(|t| t.task_id == current_task_id)?;
    if current_idx == 0 {
        return None;
    }
    let prev_task = all_tasks[current_idx - 1];
    let dominated = matches!(
        prev_task.reversibility,
        Some(cairn_core::plan::Reversibility::No) | Some(cairn_core::plan::Reversibility::Conditional)
    );
    if !dominated {
        return None;
    }
    let approved = events.iter().any(|e| {
        matches!(&e.payload, EventPayload::DoorApproved { task_id, .. } if task_id == &prev_task.task_id)
    });
    if approved {
        None
    } else {
        Some(prev_task)
    }
}

/// Find the gate that currently blocks progress, if any.
/// A gate blocks when: the current task is the first task of a goal, and the
/// PREVIOUS goal has gates without matching GateApproved events in the log.
fn find_blocking_gate<'a>(plan: &'a Plan, current_task_id: &str, events: &[Event]) -> Option<&'a Gate> {
    // Find which goal the current task belongs to and whether it's the first task
    let mut prev_goal: Option<&Goal> = None;
    for goal in &plan.goals {
        if goal.tasks.first().map(|t| t.task_id.as_str()) == Some(current_task_id) {
            // Current task is the first task of this goal — check previous goal's gates
            if let Some(prev) = prev_goal {
                let approved_gates: std::collections::HashSet<&str> = events
                    .iter()
                    .filter_map(|e| {
                        if let EventPayload::GateApproved { gate_id, .. } = &e.payload {
                            Some(gate_id.as_str())
                        } else {
                            None
                        }
                    })
                    .collect();
                // Return the first unapproved gate
                return prev.gates.iter().find(|g| !approved_gates.contains(g.gate_id.as_str()));
            }
            return None;
        }
        prev_goal = Some(goal);
    }
    None
}

/// Find any unapproved gate on a goal whose tasks are ALL complete.
/// Used at end-of-plan: when no current task remains, check if any completed
/// goal still has gates awaiting approval.
fn find_any_unapproved_gate<'a>(plan: &'a Plan, events: &[Event]) -> Option<&'a Gate> {
    let approved_gates: std::collections::HashSet<&str> = events
        .iter()
        .filter_map(|e| {
            if let EventPayload::GateApproved { gate_id, .. } = &e.payload {
                Some(gate_id.as_str())
            } else {
                None
            }
        })
        .collect();

    let completed_tasks: std::collections::HashSet<&str> = events
        .iter()
        .filter_map(|e| {
            if let EventPayload::TaskCompleted { task_id } = &e.payload {
                Some(task_id.as_str())
            } else {
                None
            }
        })
        .collect();

    for goal in &plan.goals {
        let all_complete = !goal.tasks.is_empty()
            && goal.tasks.iter().all(|t| completed_tasks.contains(t.task_id.as_str()));
        if all_complete {
            if let Some(gate) = goal.gates.iter().find(|g| !approved_gates.contains(g.gate_id.as_str())) {
                return Some(gate);
            }
        }
    }
    None
}

fn run_approve_gate(plan_dir: &Path, gate_id: &str, feedback: Option<&str>, approved_by: Option<&str>) -> Result<()> {
    let plan = load_plan(plan_dir)?;
    let mut log = open_event_log(plan_dir)?;
    let events = log.replay()?;
    let graph = PlanGraph::build(&plan, &events);

    // Two-party enforcement: if the plan declares roles, the approver must differ from the executor
    if let Some(roles) = &plan.roles {
        let approver = approved_by.unwrap_or("unknown");
        if approver == roles.executor {
            anyhow::bail!(
                "Two-party enforcement: approver '{}' cannot be the same as the executor role '{}'. \
                 A different entity must approve gates.",
                approver,
                roles.executor
            );
        }
        if approved_by.is_none() {
            anyhow::bail!(
                "This plan requires --approved-by (plan declares roles: executor='{}', approver='{}'). \
                 The binary cannot verify two-party enforcement without knowing who is approving.",
                roles.executor,
                roles.approver
            );
        }
    }

    // Check mid-plan gate (goal transition)
    if let Some(current_task_id) = graph.current_task.as_ref() {
        let blocking_gate = find_blocking_gate(&plan, current_task_id, &events);
        if let Some(gate) = blocking_gate {
            if gate.gate_id == gate_id {
                log.append(EventPayload::GateApproved {
                    gate_id: gate_id.to_string(),
                    feedback: feedback.map(|s| s.to_string()),
                    approved_by: approved_by.map(|s| s.to_string()),
                })?;
                println!("Gate {} approved.", gate_id);
                return Ok(());
            } else {
                anyhow::bail!(
                    "Gate {} is not the currently-blocking gate. Blocking gate: {}",
                    gate_id,
                    gate.gate_id
                );
            }
        }
    }

    // Check end-of-plan gate (all tasks complete, gate unapproved)
    if let Some(gate) = find_any_unapproved_gate(&plan, &events) {
        if gate.gate_id == gate_id {
            log.append(EventPayload::GateApproved {
                gate_id: gate_id.to_string(),
                feedback: feedback.map(|s| s.to_string()),
                approved_by: approved_by.map(|s| s.to_string()),
            })?;
            println!("Gate {} approved.", gate_id);
            return Ok(());
        } else {
            anyhow::bail!(
                "Gate {} is not the currently-blocking gate. Blocking gate: {}",
                gate_id,
                gate.gate_id
            );
        }
    }

    anyhow::bail!(
        "No gate is currently blocking progress. Gate {} cannot be approved now.",
        gate_id
    );
}

fn run_stale(plan_dir: &Path) -> Result<()> {
    let mut log = open_event_log(plan_dir)?;
    let events = log.replay()?;

    // Determine repo root (plan_dir is typically plans/X/, root is ../..)
    let repo_root = plan_dir.join("../..").canonicalize().unwrap_or_else(|_| plan_dir.to_path_buf());
    let current_hashes = hash_kb_files(&repo_root);

    // Find last StaleCheck
    let last_check: Option<&Vec<FileHash>> = events.iter().rev().find_map(|e| {
        if let EventPayload::StaleCheck { hashes } = &e.payload {
            Some(hashes)
        } else {
            None
        }
    });

    let (changed, new, removed, unchanged) = match last_check {
        None => {
            // First check — all are new
            println!("═══ STALENESS CHECK ═══");
            println!();
            println!("First check — recording {} KB files.", current_hashes.len());
            for fh in &current_hashes {
                println!("  New:      {}", fh.path);
            }
            (vec![], current_hashes.clone(), vec![], 0usize)
        }
        Some(prev_hashes) => {
            let prev_map: std::collections::HashMap<&str, &str> =
                prev_hashes.iter().map(|fh| (fh.path.as_str(), fh.sha256.as_str())).collect();
            let curr_map: std::collections::HashMap<&str, &str> =
                current_hashes.iter().map(|fh| (fh.path.as_str(), fh.sha256.as_str())).collect();

            let mut changed = Vec::new();
            let mut new = Vec::new();
            let mut unchanged = 0usize;

            for fh in &current_hashes {
                match prev_map.get(fh.path.as_str()) {
                    Some(&prev_hash) if prev_hash != fh.sha256 => changed.push(fh.path.clone()),
                    Some(_) => unchanged += 1,
                    None => new.push(fh.path.clone()),
                }
            }

            let removed: Vec<String> = prev_hashes
                .iter()
                .filter(|fh| !curr_map.contains_key(fh.path.as_str()))
                .map(|fh| fh.path.clone())
                .collect();

            println!("═══ STALENESS CHECK ═══");
            println!();
            for p in &changed {
                println!("  Changed:  {}", p);
            }
            for p in &new {
                println!("  New:      {}", p);
            }
            for p in &removed {
                println!("  Removed:  {}", p);
            }
            if changed.is_empty() && new.is_empty() && removed.is_empty() {
                println!("  All {} files unchanged.", unchanged);
            } else {
                println!("  Unchanged: {} files", unchanged);
            }

            (changed, new.iter().map(|s| FileHash { path: s.clone(), sha256: String::new() }).collect(), removed, unchanged)
        }
    };
    let _ = (changed, new, removed, unchanged);

    // Emit StaleCheck with current hashes
    log.append(EventPayload::StaleCheck {
        hashes: current_hashes,
    })?;

    Ok(())
}

fn run_doors(plan_dir: &Path) -> Result<()> {
    let plan = load_plan(plan_dir)?;
    let log = open_event_log(plan_dir)?;
    let events = log.replay()?;

    let doors: Vec<_> = plan
        .goals
        .iter()
        .flat_map(|g| &g.tasks)
        .filter(|t| {
            matches!(
                t.reversibility,
                Some(cairn_core::plan::Reversibility::No)
                    | Some(cairn_core::plan::Reversibility::Conditional)
            )
        })
        .collect();

    if doors.is_empty() {
        println!("No one-way or conditional doors in this plan.");
        return Ok(());
    }

    println!("═══ DOOR MAP ═══");
    println!();
    println!(
        "{:<12} {:<14} Status",
        "Task", "Reversibility"
    );

    for task in &doors {
        let rev_label = match &task.reversibility {
            Some(cairn_core::plan::Reversibility::No) => "no",
            Some(cairn_core::plan::Reversibility::Conditional) => "conditional",
            _ => unreachable!(),
        };

        let approved = events.iter().any(|e| {
            matches!(&e.payload, EventPayload::DoorApproved { task_id, .. } if task_id == &task.task_id)
        });

        let status = if approved {
            "✓ approved"
        } else {
            match &task.reversibility {
                Some(cairn_core::plan::Reversibility::Conditional) => "⚠ unresolved",
                _ => "⏸ pending",
            }
        };

        println!("{:<12} {:<14} {}", task.task_id, rev_label, status);
    }

    Ok(())
}

fn run_approve_door(plan_dir: &Path, task_id: &str, feedback: Option<&str>, approved_by: Option<&str>) -> Result<()> {
    let plan = load_plan(plan_dir)?;
    let mut log = open_event_log(plan_dir)?;
    let events = log.replay()?;

    // Two-party enforcement: if the plan declares roles, the approver must differ from the executor
    if let Some(roles) = &plan.roles {
        let approver = approved_by.unwrap_or("unknown");
        if approver == roles.executor {
            anyhow::bail!(
                "Two-party enforcement: approver '{}' cannot be the same as the executor role '{}'. \
                 A different entity must approve doors.",
                approver,
                roles.executor
            );
        }
        if approved_by.is_none() {
            anyhow::bail!(
                "This plan requires --approved-by (plan declares roles: executor='{}', approver='{}'). \
                 The binary cannot verify two-party enforcement without knowing who is approving.",
                roles.executor,
                roles.approver
            );
        }
    }

    // Verify the task exists and has reversibility:no or conditional
    let task = plan
        .goals
        .iter()
        .flat_map(|g| &g.tasks)
        .find(|t| t.task_id == task_id)
        .with_context(|| format!("Task {} not found in plan", task_id))?;

    let dominated = matches!(
        task.reversibility,
        Some(cairn_core::plan::Reversibility::No) | Some(cairn_core::plan::Reversibility::Conditional)
    );
    if !dominated {
        anyhow::bail!("Task {} does not have reversibility:no or conditional", task_id);
    }

    // Verify it is completed
    let completed = events.iter().any(|e| {
        matches!(&e.payload, EventPayload::TaskCompleted { task_id: tid } if tid == task_id)
    });
    if !completed {
        anyhow::bail!("Task {} has not been completed yet", task_id);
    }

    // Verify DoorBlocked exists
    let blocked = events.iter().any(|e| {
        matches!(&e.payload, EventPayload::DoorBlocked { task_id: tid } if tid == task_id)
    });
    if !blocked {
        anyhow::bail!("No DoorBlocked event exists for task {}", task_id);
    }

    // Verify not already approved
    let already_approved = events.iter().any(|e| {
        matches!(&e.payload, EventPayload::DoorApproved { task_id: tid, .. } if tid == task_id)
    });
    if already_approved {
        anyhow::bail!("Door for task {} is already approved", task_id);
    }

    log.append(EventPayload::DoorApproved {
        task_id: task_id.to_string(),
        feedback: feedback.map(|s| s.to_string()),
        approved_by: approved_by.map(|s| s.to_string()),
    })?;
    println!("Door approved for {}.", task_id);
    Ok(())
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
            EventPayload::DoorApproved { .. } => gate_approvals += 1,
            EventPayload::TaskVerified { task_id, result, .. } => {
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

fn run_compare(path_a: &Path, path_b: &Path) -> Result<()> {
    // Read vanilla observation.md
    let obs_path = path_a.join("observation.md");
    let obs_content = std::fs::read_to_string(&obs_path)
        .with_context(|| format!("Failed to read {}", obs_path.display()))?;

    // Parse vanilla metrics from observation.md (look for answers after ## headings)
    let vanilla_duration = extract_field(&obs_content, "How long");
    let vanilla_interventions = extract_field(&obs_content, "How many times did you intervene");
    let vanilla_drift = extract_field(&obs_content, "lose track");
    let vanilla_failures = extract_field(&obs_content, "verification failures");
    let vanilla_completed = extract_field(&obs_content, "complete the feature");

    // Read Cairn event log
    let log_path = path_b.join(".cairn").join("events.log");
    let log = EventLog::open(&log_path)?;
    let events = log.replay()?;

    // Compute Cairn metrics from event log
    let first_ts = events.first().map(|e| e.timestamp);
    let last_ts = events.last().map(|e| e.timestamp);
    let cairn_duration = match (first_ts, last_ts) {
        (Some(f), Some(l)) => format!("{}m", (l - f).num_minutes()),
        _ => "N/A".to_string(),
    };

    let mut cairn_interventions = 0u64;
    let mut cairn_blocks = 0u64;
    let mut cairn_queries = 0u64;
    let mut cairn_halts = 0u64;
    let mut cairn_verify_pass_first = 0u64;
    let mut cairn_verify_total = 0u64;
    let mut verified_tasks: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut token_deltas: Vec<u64> = Vec::new();

    for event in &events {
        match &event.payload {
            EventPayload::GateApproved { .. } => cairn_interventions += 1,
            EventPayload::BlockCompleted { delta, .. } => {
                cairn_blocks += 1;
                if let Some(d) = delta {
                    token_deltas.push(*d);
                }
            }
            EventPayload::ContextQueried { .. } => cairn_queries += 1,
            EventPayload::TaskHalted { .. } => cairn_halts += 1,
            EventPayload::TaskVerified { task_id, result, .. } => {
                cairn_verify_total += 1;
                if matches!(result, VerificationResult::Pass) && !verified_tasks.contains(task_id) {
                    cairn_verify_pass_first += 1;
                }
                verified_tasks.insert(task_id.clone());
            }
            _ => {}
        }
    }

    let cairn_first_pass = if cairn_verify_total > 0 {
        format!(
            "{:.0}%",
            (cairn_verify_pass_first as f64 / cairn_verify_total as f64) * 100.0
        )
    } else {
        "N/A".to_string()
    };

    let avg_delta = if token_deltas.is_empty() {
        "N/A".to_string()
    } else {
        let sum: u64 = token_deltas.iter().sum();
        format!("{}", sum / token_deltas.len() as u64)
    };

    // Output scorecard
    println!("# A/B Test Scorecard");
    println!();
    println!("| Metric                          | Vanilla       | Cairn         |");
    println!("|:--------------------------------|:--------------|:--------------| ");
    println!(
        "| Duration (min)                  | {:<13} | {:<13} |",
        vanilla_duration, cairn_duration
    );
    println!(
        "| Human interventions             | {:<13} | {:<13} |",
        vanilla_interventions, cairn_interventions
    );
    println!(
        "| Drift incidents                 | {:<13} | {:<13} |",
        vanilla_drift, "see event log"
    );
    println!(
        "| Verify first-pass rate          | {:<13} | {:<13} |",
        vanilla_failures, cairn_first_pass
    );
    println!(
        "| Session completed               | {:<13} | {:<13} |",
        vanilla_completed, "yes"
    );
    println!();
    println!("## Cairn-only signals");
    println!();
    println!("| Signal                          | Value         |");
    println!("|:--------------------------------|:--------------|");
    println!("| Token delta (avg per block)     | {:<13} |", avg_delta);
    println!(
        "| Context queries made            | {:<13} |",
        cairn_queries
    );
    println!("| Task halts                      | {:<13} |", cairn_halts);
    println!("| Blocks completed                | {:<13} |", cairn_blocks);

    Ok(())
}

fn extract_field(content: &str, keyword: &str) -> String {
    let lower = content.to_lowercase();
    let kw_lower = keyword.to_lowercase();

    // Find the line containing the keyword, then get the next non-empty line
    let lines: Vec<&str> = content.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        if line.to_lowercase().contains(&kw_lower) {
            // Look for the answer in subsequent lines
            for next_line in &lines[i + 1..] {
                let trimmed = next_line.trim();
                if !trimmed.is_empty() && !trimmed.starts_with('#') {
                    return trimmed.to_string();
                }
            }
        }
    }
    let _ = lower; // suppress unused warning
    "N/A".to_string()
}
