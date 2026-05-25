mod commands;

use anyhow::Result;
use clap::{Parser, Subcommand};

use commands::plan::PlanCommands;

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
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Plan { command }) => command.run(),
        None => {
            println!("cairn v0.1.0");
            Ok(())
        }
    }
}
