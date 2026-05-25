mod commands;

use anyhow::Result;
use clap::{Parser, Subcommand};

use commands::block::BlockCommands;
use commands::plan::PlanCommands;
use commands::task::{DecideCommand, TaskCommands};

#[derive(Parser)]
#[command(
    name = "cairn",
    version = "0.1.0",
    about = "The developer environment for agents"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Plan navigation commands
    Plan {
        #[command(subcommand)]
        command: PlanCommands,
    },
    /// Block lifecycle commands
    Block {
        #[command(subcommand)]
        command: BlockCommands,
    },
    /// Task lifecycle commands
    Task {
        #[command(subcommand)]
        command: TaskCommands,
    },
    /// Record a decision
    Decide(DecideCommand),
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Plan { command }) => command.run(),
        Some(Commands::Block { command }) => command.run(),
        Some(Commands::Task { command }) => command.run(),
        Some(Commands::Decide(cmd)) => cmd.run(),
        None => {
            println!("cairn v0.1.0");
            Ok(())
        }
    }
}
