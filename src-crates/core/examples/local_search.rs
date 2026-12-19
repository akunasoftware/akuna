//! Index a temporary folder, search it and read the saved text.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::sync::Arc;

use akuna_core::config::AppConfig;
use akuna_core::indexing::{Indexer, SearchOptions, Space};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    let root = project.path();
    fs::create_dir(root.join("notes"))?;
    fs::write(root.join("notes/optics.txt"), "The lens is cobalt blue.")?;

    let mut config = AppConfig::default();
    config.index.spaces.push(Space {
        name: "notes".into(),
        path: "notes".into(),
        ocr: false,
        ..Default::default()
    });
    config.index.resolve_paths(root, Path::new("data"))?;

    let mut index = Indexer::open(Arc::new(config)).await?;
    let report = index.refresh(None, None).await?;
    if !report.failures.is_empty() {
        return Err(format!("Source failures: {:?}", report.failures).into());
    }
    for hit in index.search("cobalt", &SearchOptions::default()).await? {
        if let Some(file) = index.file(&hit.space, &hit.path)? {
            println!("{}/{}: {}", file.space, file.path, file.text);
        }
    }
    Ok(())
}
