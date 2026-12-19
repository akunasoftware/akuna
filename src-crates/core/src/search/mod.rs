//! File-content search over plain and extractable files.
//!
//! # Example
//!
//! ```rust,no_run
//! use akuna_core::search::{GrepOptions, GrepSearcher, WalkOptions};
//!
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! let searcher = GrepSearcher::new(&GrepOptions {
//!     pattern: "needle".to_owned(),
//!     ..GrepOptions::default()
//! })?;
//! let roots = vec![std::path::PathBuf::from("docs")];
//! searcher
//!     .search(&WalkOptions::default(), &roots, std::io::stdout())
//!     .await?;
//! # Ok(())
//! # }
//! ```

mod error;
mod grep;

#[cfg(test)]
mod tests;

use std::path::PathBuf;

use ignore::Walk;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::traversal::walk_builder;

pub use error::SearchError;
pub use grep::{GrepOptions, GrepSearcher};

/// Traversal rules for filesystem search.
#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct WalkOptions {
    /// Glob filters; any positive glob whitelists, `!` prefix excludes.
    pub globs: Vec<String>,
    /// Include hidden files and directories.
    pub hidden: bool,
    /// Disable `.gitignore` and similar rules.
    pub no_ignore: bool,
    /// Follow symbolic links.
    pub follow: bool,
}

/// Walks regular files under each root. Invalid globs fail before traversal.
/// Each entry reports its own traversal error or a matching path.
pub fn walk(
    options: &WalkOptions,
    roots: &[PathBuf],
) -> Result<
    impl Iterator<Item = Result<PathBuf, SearchError>> + use<>,
    SearchError,
> {
    let mut walks = Vec::new();
    for root in roots {
        let mut builder =
            walk_builder(root, &options.globs, options.no_ignore)?;
        builder.hidden(!options.hidden).follow_links(options.follow);
        walks.push(builder.build());
    }
    Ok(walks.into_iter().flat_map(files))
}

fn files(walk: Walk) -> impl Iterator<Item = Result<PathBuf, SearchError>> {
    walk.filter_map(|entry| {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => return Some(Err(error.into())),
        };
        if let Some(error) = entry.error() {
            return Some(Err(error.clone().into()));
        }
        entry
            .file_type()
            .is_some_and(|kind| kind.is_file())
            .then(|| Ok(entry.into_path()))
    })
}
