//! Command-line interface commands.

mod extraction;
mod grep;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use akuna_core::indexing;
use anyhow::{Result, bail};
use clap::{Args, Parser, Subcommand};
use serde::Deserialize;
use serde::de::value::{Error, StrDeserializer};

use crate::serve::{
    CommandTarget,
    operations::{IndexRequest, SearchRequest},
};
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
    Index(IndexCommand),

    /// Search retained content by keyword, similarity or hybrid ranking.
    Search(SearchCommand),

    /// Watch configured Spaces and expose HTTP and MCP operations.
    Serve(ServeCommand),

    /// Run a standalone MCP server on standard input and output.
    Mcp {
        /// Serve an existing index without watching or reading live sources.
        #[arg(long)]
        snapshot: bool,
    },
}

#[derive(Args)]
struct ServeCommand {
    /// Serve an existing index without watching or reading live sources.
    #[arg(long)]
    snapshot: bool,
    /// Loopback listening address; use port zero to choose an available port.
    #[arg(long, default_value = crate::serve::DEFAULT_LISTEN)]
    listen: SocketAddr,
}

#[derive(Args)]
struct IndexCommand {
    /// Refresh only this named Space.
    #[arg(long)]
    space: Option<String>,
    /// Refresh one Space-relative file or directory.
    #[arg(requires = "space")]
    path: Option<PathBuf>,
}

#[derive(Args)]
struct SearchCommand {
    /// Human-readable search text.
    text: String,
    /// Retrieval method: keyword, similarity or hybrid (default).
    #[arg(long, value_parser = search_mode)]
    mode: Option<indexing::SearchMode>,
    /// Search only this named Space.
    #[arg(long)]
    space: Option<String>,
    /// Case-insensitive glob matching the complete Space-relative path.
    #[arg(long)]
    path: Option<String>,
    /// Maximum number of ranked file hits.
    #[arg(long)]
    limit: Option<usize>,
}

fn search_mode(value: &str) -> Result<indexing::SearchMode, Error> {
    indexing::SearchMode::deserialize(StrDeserializer::new(value))
}

/// Runs the parsed CLI command.
pub async fn run() -> Result<()> {
    let cli = Cli::parse();
    setup_tracing(crate::APP_NAME, cli.log_level.as_deref());

    let command = match cli.command {
        Command::Extract(command) => return command.run().await,
        Command::Grep(command) => return command.run().await,
        command => command,
    };
    let config = Arc::new(crate::config::load()?);

    match command {
        Command::Index(command) => {
            let summary = CommandTarget::connect(config)
                .await?
                .index(IndexRequest {
                    space: command.space,
                    path: command.path,
                })
                .await?;
            crate::print_json(&summary)?;
            if !summary.failures.is_empty() {
                bail!(
                    "indexing completed with {} source failure(s)",
                    summary.failures.len()
                );
            }
            Ok(())
        }
        Command::Search(command) => {
            let hits = CommandTarget::connect(config)
                .await?
                .search(SearchRequest {
                    query: command.text,
                    options: indexing::SearchOptions {
                        mode: command.mode.unwrap_or_default(),
                        space: command.space,
                        path: command.path,
                        limit: command.limit,
                    },
                })
                .await?;
            crate::print_json(&hits)
        }
        Command::Mcp { snapshot } => {
            crate::serve::stdio(config, snapshot).await
        }
        Command::Serve(command) => {
            crate::serve::run(config, command.listen, command.snapshot).await
        }
        Command::Extract(_) | Command::Grep(_) => {
            unreachable!(
                "config-free commands return before configuration loads"
            )
        }
    }
}
