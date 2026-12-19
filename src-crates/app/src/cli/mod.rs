//! Command-line interface commands.

mod extraction;
mod grep;

use std::io::{self, Write};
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
    operations::{FileRequest, FilesRequest, IndexRequest, SearchRequest},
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

    /// List configured Spaces with indexed file and chunk counts.
    Spaces,

    /// List retained files in a Space in path order.
    Files(FilesRequest),

    /// Print retained text for a search result without opening the source.
    Read(FileRequest),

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
    /// Require the shared-host policy from this YAML file, including for MCP.
    #[arg(long)]
    shared: Option<PathBuf>,
    /// Serve an existing index without watching or reading live sources.
    #[arg(long)]
    snapshot: bool,
    /// Override server interfaces and port with one IP:port. Zero picks a free port.
    #[arg(long)]
    listen: Option<SocketAddr>,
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
    /// Retrieval method: keyword, similarity or hybrid (default with embeddings).
    #[arg(long, value_parser = search_mode)]
    mode: Option<indexing::SearchMode>,
    /// Search only this named Space.
    #[arg(long)]
    space: Option<String>,
    /// Case-insensitive glob matching the complete Space-relative path.
    #[arg(long)]
    path: Option<String>,
    /// Skip this many ranked files.
    #[arg(long, default_value_t = 0)]
    offset: usize,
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
        Command::Spaces => crate::print_json(
            &CommandTarget::read(config, CommandTarget::catalog).await?,
        ),
        Command::Files(request) => crate::print_json(
            &CommandTarget::read(config, async |target| {
                target.files(&request).await
            })
            .await?,
        ),
        Command::Read(request) => {
            let file = CommandTarget::read(config, async |target| {
                target.file(&request).await
            })
            .await?;
            io::stdout().lock().write_all(file.text.as_bytes())?;
            Ok(())
        }
        Command::Index(command) => {
            let summary = CommandTarget::index(
                config,
                IndexRequest {
                    space: command.space,
                    path: command.path,
                },
            )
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
            let request = SearchRequest {
                query: command.text,
                options: indexing::SearchOptions {
                    mode: command.mode,
                    space: command.space,
                    path: command.path,
                    offset: command.offset,
                    limit: command.limit,
                },
            };
            let hits = CommandTarget::read(config, async |target| {
                target.search(&request).await
            })
            .await?;
            crate::print_json(&hits)
        }
        Command::Mcp { snapshot } => {
            crate::serve::stdio(config, snapshot).await
        }
        Command::Serve(command) => {
            crate::serve::run(
                config,
                command.listen,
                command.snapshot,
                command.shared.as_deref(),
            )
            .await
        }
        Command::Extract(_) | Command::Grep(_) => {
            unreachable!(
                "config-free commands return before configuration loads"
            )
        }
    }
}
