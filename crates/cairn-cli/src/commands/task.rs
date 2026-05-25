use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::Subcommand;

use cairn_core::event_log::EventLog;
use cairn_core::events::EventPayload;
use cairn_core::graph::PlanGraph;
use cairn_core::plan::Plan;

#[derive(Subcommand)]
pub enum TaskCommands {
    /// Halt the current task with a question
    Halt {
        /// Path to the plan directory
        plan_dir: PathBuf,
        /// Question or blocker description
        #[arg(long)]
        question: String,
        /// Mark as a blocker
        #[arg(long)]
        blocker: bool,
    },
    /// Resolve a halted task with an answer
    Resolve {
        /// Path to the plan directory
        plan_dir: PathBuf,
        /// Answer to the halted question
        #[arg(long)]
        answer: String,
    },
}

#[derive(clap::Parser)]
pub struct DecideCommand {
    /// Path to the plan directory
    pub plan_dir: PathBuf,
    /// Task ID this decision belongs to
    #[arg(long)]
    pub task: String,
    /// Comma-separated options considered
    #[arg(long)]
    pub options: String,
    /// The chosen option
    #[arg(long)]
    pub chose: String,
    /// Rationale for the choice
    #[arg(long)]
    pub because: String,
}

impl TaskCommands {
    pub fn run(self) -> Result<()> {
        match self {
            Self::Halt {
                plan_dir,
                question,
                blocker,
            } => run_halt(&plan_dir, &question, blocker),
            Self::Resolve { plan_dir, answer } => run_resolve(&plan_dir, &answer),
        }
    }
}

impl DecideCommand {
    pub fn run(self) -> Result<()> {
        run_decide(
            &self.plan_dir,
            &self.task,
            &self.options,
            &self.chose,
            &self.because,
        )
    }
}

fn load_plan(plan_dir: &Path) -> Result<Plan> {
    let plan_path = plan_dir.join("plan.yaml");
    let content = std::fs::read_to_string(&plan_path)
        .with_context(|| format!("Failed to read {}", plan_path.display()))?;
    serde_yaml::from_str(&content).with_context(|| "Failed to parse plan.yaml")
}

fn open_event_log(plan_dir: &Path) -> Result<EventLog> {
    let log_path = plan_dir.join(".cairn").join("events.log");
    EventLog::open(&log_path)
}

fn run_halt(plan_dir: &Path, question: &str, is_blocker: bool) -> Result<()> {
    let plan = load_plan(plan_dir)?;
    let mut log = open_event_log(plan_dir)?;
    let events = log.replay()?;
    let graph = PlanGraph::build(&plan, &events);

    let task_id = graph.current_task.context("No current task to halt")?;

    log.append(EventPayload::TaskHalted {
        task_id: task_id.clone(),
        question: question.to_string(),
        is_blocker,
    })?;

    println!("Task {} halted.", task_id);
    println!("Question: {}", question);
    if is_blocker {
        println!("(marked as blocker)");
    }
    Ok(())
}

fn run_resolve(plan_dir: &Path, answer: &str) -> Result<()> {
    let plan = load_plan(plan_dir)?;
    let mut log = open_event_log(plan_dir)?;
    let events = log.replay()?;
    let graph = PlanGraph::build(&plan, &events);

    let task_id = graph.current_task.context("No current task to resolve")?;

    log.append(EventPayload::TaskResolved {
        task_id: task_id.clone(),
        answer: answer.to_string(),
    })?;

    println!("Task {} resolved.", task_id);
    println!("Answer: {}", answer);
    Ok(())
}

fn run_decide(
    plan_dir: &Path,
    task_id: &str,
    options: &str,
    chose: &str,
    because: &str,
) -> Result<()> {
    let mut log = open_event_log(plan_dir)?;

    let options_vec: Vec<String> = options.split(',').map(|s| s.trim().to_string()).collect();

    log.append(EventPayload::DecisionRecorded {
        task_id: task_id.to_string(),
        options: options_vec,
        chose: chose.to_string(),
        because: because.to_string(),
    })?;

    println!("Decision recorded for task {}.", task_id);
    println!("Chose: {}", chose);
    println!("Because: {}", because);
    Ok(())
}
