//! Command-line interface commands.

mod extraction;
mod grep;

use std::sync::Arc;

use akuna_core::{config::AppConfig, indexing};
use anyhow::Result;
use clap::{Parser, Subcommand};

use crate::tracing::{LOG_LEVELS, setup_tracing};

/// Parsed top-level CLI input.
#[derive(Parser)]
#[command(version, about = "Command-line tools")]
struct Cli {
    #[arg(long, value_parser = LOG_LEVELS)]
    log_level: Option<String>,

    #[command(subcommand)]
    command: Command,
}

/// Available CLI subcommands.
#[derive(Subcommand)]
enum Command {
    /// Extract structured metadata & content from a file.
    Extract(extraction::ExtractCommand),

    /// Search file contents for a pattern.
    Grep(grep::GrepCommand),

    /// Run indexing using the application configuration.
    Index,
}

/// Runs the parsed CLI command.
pub async fn run() -> Result<()> {
    let cli = Cli::parse();
    setup_tracing(crate::APP_NAME, cli.log_level.as_deref());

    match cli.command {
        Command::Extract(command) => command.run().await,
        Command::Grep(command) => command.run().await,
        Command::Index => {
            let config: Arc<AppConfig> = Arc::new(crate::config::load()?);
            indexing::run(&config.index);
            eprintln!(
                "Indexing not implemented yet ({} configured spaces).",
                config.index.spaces.len()
            );
            Ok(())
        }
    }
}
