//! Common ripgrep traversal rules for live search and indexing.

use std::path::Path;

use ignore::{WalkBuilder, overrides::OverrideBuilder};

pub(crate) fn walk_builder(
    root: &Path,
    globs: &[String],
    no_ignore: bool,
) -> Result<WalkBuilder, ignore::Error> {
    let mut overrides = OverrideBuilder::new(root);
    for glob in globs {
        overrides.add(glob)?;
    }
    let mut builder = WalkBuilder::new(root);
    builder
        .standard_filters(!no_ignore)
        .overrides(overrides.build()?);
    Ok(builder)
}
