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

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use ignore::{WalkBuilder, overrides::OverrideBuilder};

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

/// Walks search roots, yielding regular file paths that pass the rules.
pub fn walk<'a>(
    options: &'a WalkOptions,
    roots: &'a [PathBuf],
) -> impl Iterator<Item = PathBuf> + 'a {
    roots.iter().flat_map(|root| walk_root(options, root))
}

// Walks one root, skipping unreadable entries.
fn walk_root<'a>(
    options: &'a WalkOptions,
    root: &'a PathBuf,
) -> impl Iterator<Item = PathBuf> + 'a {
    let mut builder = WalkBuilder::new(root);
    builder.hidden(!options.hidden).follow_links(options.follow);
    if options.no_ignore {
        builder
            .git_ignore(false)
            .git_global(false)
            .git_exclude(false)
            .ignore(false)
            .parents(false);
    }
    if !options.globs.is_empty() {
        let mut overrides = OverrideBuilder::new(root);
        for glob in &options.globs {
            let _ = overrides.add(glob);
        }
        if let Ok(overrides) = overrides.build() {
            builder.overrides(overrides);
        }
    }
    builder.build().filter_map(|entry| match entry {
        Ok(entry) => entry
            .file_type()
            .is_some_and(|kind| kind.is_file())
            .then(|| entry.into_path()),
        Err(_) => None,
    })
}
