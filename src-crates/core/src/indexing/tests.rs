use std::fs;
use std::path::Path;
use std::sync::Arc;

use anyhow::Result;
use tempfile::tempdir;

use crate::config::AppConfig;
use crate::indexing::{
    IndexEmbedding, Indexer, SearchMode, SearchOptions, Space, TextAnalysis,
};

fn project(root: &Path) -> Result<AppConfig> {
    let mut config = AppConfig::default();
    config.index.embedding_model = IndexEmbedding::Disabled;
    config.index.spaces.push(Space {
        name: "notes".into(),
        path: "notes".into(),
        ocr: false,
        ..Space::default()
    });
    fs::create_dir_all(root.join("notes"))?;
    config.index.resolve_paths(root, Path::new("data"))?;
    Ok(config)
}

#[tokio::test]
async fn incremental_refresh() -> Result<()> {
    let root = tempdir()?;
    let config = Arc::new(project(root.path())?);
    let notes = root.path().join("notes");
    let nested = notes.join("nested");
    fs::create_dir(&nested)?;
    fs::write(notes.join("a.txt"), "quartz lantern")?;
    fs::write(nested.join("b.txt"), "quartz lantern")?;
    let mut index = Indexer::open(config.clone()).await?;
    assert!(Indexer::try_open(config.clone()).await?.is_none());
    let first = index.refresh(None, None).await?;
    assert!(first.failures.is_empty(), "{first:?}");
    assert_eq!(first.updated, 2);
    assert_eq!(index.refresh(None, None).await?.unchanged, 2);
    drop(index);
    let mut index = Indexer::open(config).await?;
    let all = SearchOptions::default();
    assert_eq!(index.search("lantrn", &all).await?.len(), 2);
    let root_files = SearchOptions {
        path: Some("*.TXT".into()),
        ..Default::default()
    };
    let hits = index.search("quar", &root_files).await?;
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].path, "a.txt");
    fs::write(notes.join("a.txt"), "pelican")?;
    fs::remove_file(nested.join("b.txt"))?;
    let update = index
        .refresh(Some("notes"), Some(Path::new("a.txt")))
        .await?;
    assert_eq!((update.updated, update.removed), (1, 0));
    assert_eq!(index.search("lantern", &all).await?.len(), 1);
    let removal = index
        .refresh(Some("notes"), Some(Path::new("nested")))
        .await?;
    assert_eq!(removal.removed, 1);
    assert!(index.search("lantern", &all).await?.is_empty());
    fs::write(notes.join("a.txt"), "")?;
    assert_eq!(index.refresh(None, None).await?.updated, 1);
    assert!(index.search("pelican", &all).await?.is_empty());
    assert_eq!(index.search("txt", &all).await?.len(), 1);
    // Deleted postings must not distort BM25 document counts or field lengths.
    fs::write(notes.join("a.txt"), "quartz quartz pelican")?;
    fs::write(notes.join("c.txt"), "quartz lantern")?;
    assert_eq!(index.refresh(None, None).await?.updated, 2);
    let ranked = index.search("quartz pelican", &all).await?;
    assert_eq!(ranked.len(), 2);
    let mut clean = project(root.path())?;
    clean.index.data_dir = Some(root.path().join("clean"));
    let mut rebuilt = Indexer::open(Arc::new(clean)).await?;
    assert_eq!(rebuilt.refresh(None, None).await?.updated, 2);
    assert_eq!(ranked, rebuilt.search("quartz pelican", &all).await?);
    for mode in [SearchMode::Similarity, SearchMode::Hybrid] {
        let options = SearchOptions {
            mode: Some(mode),
            ..Default::default()
        };
        assert!(index.search("txt", &options).await.is_err());
    }
    Ok(())
}

#[tokio::test]
async fn page_tied_files_in_stable_rank_order() -> Result<()> {
    let root = tempdir()?;
    let config = Arc::new(project(root.path())?);
    let paths = (0..61).map(|n| format!("{n:02}.txt")).collect::<Vec<_>>();
    for path in paths.iter().rev() {
        fs::write(root.path().join("notes").join(path), "coast")?;
    }
    let mut index = Indexer::open(config).await?;
    assert_eq!(index.refresh(None, None).await?.updated, paths.len());
    for (offset, expected, more) in [
        (0, &paths[..30], true),
        (30, &paths[30..60], true),
        (31, &paths[31..], false),
        (60, &paths[60..], false),
        (usize::MAX, &paths[61..], false),
    ] {
        let options = SearchOptions {
            limit: Some(30),
            offset,
            ..Default::default()
        };
        let (hits, stats) = index.search_with_stats("coast", &options).await?;
        assert_eq!(stats.ranked_files, paths.len());
        assert_eq!(stats.has_more, more);
        assert_eq!(
            hits.into_iter().map(|hit| hit.path).collect::<Vec<_>>(),
            expected
        );
    }
    Ok(())
}

#[cfg(feature = "indexing")]
#[test]
fn interrupt_embedding_inside_one_retained_file() -> Result<()> {
    use std::sync::atomic::{AtomicBool, Ordering};

    use crate::embedding::EmbeddingModel;
    use crate::indexing::RefreshPhase;

    crate::testkit::run_with_model_stack(|| {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?
            .block_on(async {
                let root = tempdir()?;
                let config = Arc::new(project(root.path())?);
                let path = root.path().join("notes/guide.txt");
                let text = format!("lighthouse {}", "coast ".repeat(8000));
                fs::write(&path, &text)?;
                let mut index = Indexer::open(config.clone()).await?;
                assert_eq!(index.refresh(None, None).await?.updated, 1);
                drop(index);
                fs::remove_file(path)?;

                let mut models = project(root.path())?;
                models.index.embedding_model =
                    IndexEmbedding::Model(EmbeddingModel::MiniLmL6);
                let mut index = Indexer::open(Arc::new(models)).await?;
                let stop = Arc::new(AtomicBool::new(false));
                let check = stop.clone();
                index.set_cancel_check(move || check.load(Ordering::Relaxed));
                let interrupted = index
                    .refresh_with_progress(
                        None,
                        None,
                        async |owner, progress| {
                            if progress.phase == RefreshPhase::Preparing
                                && progress.embedded > 0
                            {
                                assert_eq!(
                                    (progress.processed, progress.published),
                                    (0, 0)
                                );
                                let options = SearchOptions {
                                    mode: Some(SearchMode::Keyword),
                                    ..Default::default()
                                };
                                let hits = owner
                                    .search("lighthouse", &options)
                                    .await
                                    .expect("retained keyword read");
                                assert_eq!(hits.len(), 1);
                                let entries = owner
                                    .indexed_directory("notes", "")
                                    .expect("retained folder");
                                assert_eq!(entries[0].path, hits[0].path);
                                stop.store(true, Ordering::Relaxed);
                            }
                        },
                    )
                    .await
                    .expect_err("interrupted between batches");
                assert!(stop.load(Ordering::Relaxed), "{interrupted}");
                assert!(
                    interrupted
                        .to_string()
                        .contains("interrupted before publication"),
                    "{interrupted}"
                );
                drop(index);

                let reopened = Indexer::open(config).await?;
                assert_eq!(reopened.metrics()?.chunks, 1);
                assert_eq!(
                    reopened
                        .file("notes", "guide.txt")?
                        .expect("original publication")
                        .text,
                    text
                );
                Ok(())
            })
    })
}

#[tokio::test]
async fn interrupted_first_scan_reopens_and_finishes() -> Result<()> {
    use std::sync::atomic::{AtomicBool, Ordering};
    let root = tempdir()?;
    let config = Arc::new(project(root.path())?);
    let total = 175;
    for i in 0..total {
        fs::write(root.path().join(format!("notes/{i}.txt")), "lighthouse")?;
    }
    let mut index = Indexer::open(config.clone()).await?;
    let stop = Arc::new(AtomicBool::new(false));
    let check = stop.clone();
    index.set_cancel_check(move || check.load(Ordering::Relaxed));
    let mut published = 0;
    let result = index
        .refresh_with_progress(None, None, async |_, state| {
            if state.published > 0 && state.processed < total {
                published = state.published;
                stop.store(true, Ordering::Relaxed);
            }
        })
        .await;
    assert!(result.is_err() && (1..total).contains(&published));
    drop(index);
    let mut index = Indexer::open(config).await?;
    assert_eq!(index.metrics()?.files, published as i64);
    let summary = index.refresh(None, None).await?;
    assert_eq!(
        (summary.unchanged, summary.updated),
        (published, total - published)
    );
    let metrics = index.metrics()?;
    assert_eq!(
        (metrics.files, metrics.chunks),
        (total as i64, total as i64)
    );

    // The same batch size on a warm rename must not expose old and new together.
    for i in 0..total {
        fs::rename(
            root.path().join(format!("notes/{i}.txt")),
            root.path().join(format!("notes/moved-{i}.txt")),
        )?;
    }
    stop.store(false, Ordering::Relaxed);
    let check = stop.clone();
    index.set_cancel_check(move || check.load(Ordering::Relaxed));
    let interrupted = index
        .refresh_with_progress(None, None, async |_, state| {
            if state.processed > published && state.processed < total {
                stop.store(true, Ordering::Relaxed);
            }
        })
        .await;
    assert!(interrupted.is_err() && stop.load(Ordering::Relaxed));
    drop(index);
    let mut index = Indexer::open(Arc::new(project(root.path())?)).await?;
    assert_eq!(index.metrics()?.files, total as i64);
    assert!(index.file("notes", "0.txt")?.is_some());
    let complete = index.refresh(None, None).await?;
    assert_eq!((complete.updated, complete.removed), (total, total));
    assert!(index.file("notes", "0.txt")?.is_none());
    Ok(())
}

#[tokio::test]
async fn interrupted_reindex_preserves_last_publication() -> Result<()> {
    use crate::indexing::RefreshPhase;
    use std::sync::atomic::{AtomicBool, Ordering};
    let root = tempdir()?;
    let config = Arc::new(project(root.path())?);
    let notes = root.path().join("notes");
    fs::write(notes.join("keep"), "previous")?;
    fs::write(notes.join("gone"), "retained")?;
    let mut index = Indexer::open(config.clone()).await?;
    index.refresh(None, None).await?;
    fs::write(notes.join("keep"), "changed")?;
    fs::remove_file(notes.join("gone"))?;
    let stop = Arc::new(AtomicBool::new(false));
    let check = stop.clone();
    index.set_cancel_check(move || check.load(Ordering::Relaxed));
    let mut visited = false;
    let result = index
        .refresh_with_progress(None, None, async |reader, state| {
            if state.phase == RefreshPhase::Discovering && state.visited > 0 {
                visited = true;
            }
            if state.phase == RefreshPhase::Publishing {
                assert_eq!(state.processed, 1);
                assert!(reader.file("notes", "keep").is_ok_and(|file| {
                    file.is_some_and(|f| f.text == "previous")
                }));
                stop.store(true, Ordering::Relaxed);
            }
        })
        .await;
    assert!(visited && stop.load(Ordering::Relaxed) && result.is_err());
    drop(index);
    let mut index = Indexer::open(config).await?;
    assert_eq!(index.metrics()?.files, 2);
    assert_eq!(
        index
            .search("previous", &SearchOptions::default())
            .await?
            .len(),
        1
    );
    let summary = index.refresh(None, None).await?;
    assert_eq!((summary.updated, summary.removed), (1, 1));
    Ok(())
}

#[cfg(any(target_os = "linux", target_vendor = "apple"))]
#[tokio::test]
async fn cold_scan_cannot_restore_a_deleted_source() -> Result<()> {
    use crate::indexing::{FileMutation, RefreshPhase, SourceAccess};

    let root = tempdir()?;
    let mut config = project(root.path())?;
    config.index.spaces[0].source_access = SourceAccess::ReadWrite;
    let config = Arc::new(config);
    let path = root.path().join("notes/draft.txt");
    fs::write(&path, "juniper")?;
    let mut index = Indexer::open(config.clone()).await?;
    let mut deletion = None;
    let scan = index
        .refresh_with_progress(None, None, async |owner, state| {
            if state.phase == RefreshPhase::Publishing && deletion.is_none() {
                assert_eq!((state.processed, state.published), (1, 0));
                deletion = Some(
                    owner
                        .mutate_file("notes", "draft.txt", FileMutation::Delete)
                        .await,
                );
            }
        })
        .await;
    let report = deletion.expect("the cold scan reached publication")?;
    assert!(report.failures.is_empty(), "{report:?}");
    assert_eq!(report.removed, 0);
    let error = scan.expect_err("deletion invalidates staged content");
    assert!(
        error
            .to_string()
            .contains("index changed during refresh, rescan required"),
        "{error}"
    );
    assert!(!path.try_exists()?);
    drop(index);
    let mut index = Indexer::open(config).await?;
    assert_eq!(index.metrics()?.files, 0);
    assert!(
        index
            .search("juniper", &SearchOptions::default())
            .await?
            .is_empty()
    );
    Ok(())
}

#[cfg(any(target_os = "linux", target_vendor = "apple"))]
#[tokio::test]
async fn swapped_source_and_hard_link_cannot_enter_index() -> Result<()> {
    use crate::indexing::RefreshPhase;
    let root = tempdir()?;
    let config = Arc::new(project(root.path())?);
    let notes = root.path().join("notes");
    let outside = root.path().join("private.txt");
    let folder = notes.join("folder");
    fs::create_dir(&folder)?;
    fs::write(folder.join("private.txt"), "permitted")?;
    fs::write(&outside, "confidential")?;
    let other = root.path().join("other.txt");
    fs::write(&other, "another private original")?;
    fs::hard_link(&other, notes.join("hard"))?;
    let mut index = Indexer::open(config).await?;
    let mut swapped = false;
    let result = index
        .refresh_with_progress(None, None, async |_, state| {
            if state.phase == RefreshPhase::Indexing && !swapped {
                swapped = true;
                fs::rename(&folder, root.path().join("moved"))
                    .expect("fixture folder exists");
                std::os::unix::fs::symlink(root.path(), &folder)
                    .expect("fixture path vacated");
            }
        })
        .await?;
    assert!(swapped && !result.failures.is_empty());
    assert_eq!(index.metrics()?.files, 0);
    Ok(())
}

#[tokio::test]
async fn legacy_storage_stays_in_place() -> Result<()> {
    use rusqlite::config::DbConfig;

    let root = tempdir()?;
    let config = Arc::new(project(root.path())?);
    let data = root.path().join("data");
    let current = data.join("sqlite/content.sqlite3");
    let legacy = data.join("content.sqlite3");
    fs::write(root.path().join("notes/input.txt"), "obsidian")?;
    let mut index = Indexer::open(config.clone()).await?;
    assert_eq!(index.refresh(None, None).await?.updated, 1);
    assert!(current.is_file() && !legacy.exists());
    drop(index);
    fs::rename(&current, &legacy)?;
    fs::remove_dir(data.join("sqlite"))?;
    assert!(Indexer::exists(&config.index));
    // Leave the next committed refresh in the WAL, as after an abrupt exit.
    let before = fs::read(&legacy)?;
    let wal = data.join("content.sqlite3-wal");
    let keeper = rusqlite::Connection::open(&legacy)?;
    keeper.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true)?;
    keeper.execute_batch("SELECT 1 FROM sqlite_schema")?;
    fs::write(root.path().join("notes/input.txt"), "amethyst")?;
    let mut index = Indexer::open(config.clone()).await?;
    assert_eq!(index.refresh(None, None).await?.updated, 1);
    drop(index);
    drop(keeper);
    assert!(wal.metadata()?.len() > 0);
    assert!(fs::read(&legacy)? == before, "fixture checkpointed the WAL");
    fs::rename(root.path().join("notes"), root.path().join("offline"))?;
    let mut index = Indexer::open(config.clone()).await?;
    assert!(Indexer::try_open(config.clone()).await?.is_none());
    assert_eq!(
        index.file("notes", "input.txt")?.map(|file| file.text),
        Some("amethyst".into())
    );
    assert_eq!(
        index
            .search("amethyst", &SearchOptions::default())
            .await?
            .len(),
        1
    );
    drop(index);
    assert!(!data.join("sqlite").exists());

    fs::create_dir(data.join("sqlite"))?;
    fs::copy(&legacy, &current)?;
    let saved = fs::read(&legacy)?;
    let rejected = async |reason: &str| {
        let Err(error) = Indexer::open(config.clone()).await else {
            panic!("expected refusal: {reason}");
        };
        assert!(error.to_string().contains(reason), "{reason}: {error}");
    };
    rejected("ambiguous index").await;
    assert!(fs::read(&current)? == saved, "changed the new database");
    assert!(fs::read(&legacy)? == saved, "changed the legacy database");
    fs::remove_file(&current)?;
    fs::remove_file(&legacy)?;
    rejected("missing SQLite").await;
    fs::write(&wal, "unpaired")?;
    rejected("orphaned SQLite").await;
    assert!(!current.exists() && !legacy.exists());
    assert_eq!(fs::read(wal)?, b"unpaired");
    Ok(())
}

#[tokio::test]
async fn same_owner_repairs_interrupted_publication() -> Result<()> {
    use tantivy::directory::{Directory, INDEX_WRITER_LOCK, MmapDirectory};

    let root = tempdir()?;
    let config = Arc::new(project(root.path())?);
    let path = root.path().join("notes/input.txt");
    fs::write(&path, "quartz")?;
    let mut index = Indexer::open(config).await?;
    assert_eq!(index.refresh(None, None).await?.updated, 1);
    // Hold only the derived writer lock. SQLite can still commit the edit.
    let lexical = MmapDirectory::open(root.path().join("data/lexical"))?;
    let lock = lexical.acquire_lock(&INDEX_WRITER_LOCK)?;
    fs::write(&path, "juniper")?;
    let options = SearchOptions::default();
    assert!(index.refresh(None, None).await.is_err());
    assert!(index.metrics().is_err());
    assert!(index.file("notes", "input.txt").is_err());
    assert!(index.search("quartz", &options).await.is_err());
    fs::rename(root.path().join("notes"), root.path().join("offline"))?;
    drop(lock);
    let hits = index.search("juniper", &options).await?;
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].preview, "juniper");
    assert!(index.search("quartz", &options).await?.is_empty());
    assert_eq!(index.metrics()?.files, 1);
    assert_eq!(index.chunks("notes", "input.txt", 0, 1)?[0].text, "juniper");
    Ok(())
}

#[tokio::test]
async fn repairs_from_retained_text() -> Result<()> {
    let root = tempdir()?;
    let other = tempdir()?;
    for (directory, term) in
        [(root.path(), "walking"), (other.path(), "coffee")]
    {
        let config = project(directory)?;
        fs::write(directory.join("notes/input.txt"), term)?;
        let mut index = Indexer::open(Arc::new(config)).await?;
        assert_eq!(index.refresh(None, None).await?.updated, 1);
    }
    let lexical = root.path().join("data/lexical");
    fs::rename(&lexical, root.path().join("saved"))?;
    fs::rename(other.path().join("data/lexical"), &lexical)?;
    let mut config = project(root.path())?;
    fs::rename(root.path().join("notes"), root.path().join("offline"))?;
    let mut index = Indexer::open(Arc::new(config)).await?;
    let all = SearchOptions::default();
    assert!(index.search("coffee", &all).await?.is_empty());
    assert_eq!(index.search("walking", &all).await?.len(), 1);
    let summary = index.refresh(None, None).await?;
    assert_eq!((summary.removed, summary.failures.len()), (0, 1));
    assert!(summary.failures[0].incomplete);
    drop(index);
    fs::write(lexical.join("meta.json"), "broken")?;
    config = project(root.path())?;
    config.index.analysis = TextAnalysis::English;
    let mut index = Indexer::open(Arc::new(config)).await?;
    assert_eq!(index.search("walked", &all).await?.len(), 1);
    assert_eq!(index.chunks("notes", "input.txt", 0, 1)?[0].text, "walking");
    Ok(())
}

#[tokio::test]
async fn protects_unrelated_files() -> Result<()> {
    let root = tempdir()?;
    let mut config = project(root.path())?;
    let directory = root.path().join("data/lexical");
    fs::create_dir_all(&directory)?;
    let file = directory.join("keep");
    fs::write(&file, "private")?;
    assert!(Indexer::open(Arc::new(config)).await.is_err());
    assert_eq!(fs::read_to_string(file)?, "private");
    config = project(root.path())?;
    config.index.data_dir = Some(root.path().to_owned());
    assert!(Indexer::open(Arc::new(config)).await.is_err());
    assert!(!root.path().join("content.sqlite3").exists());
    assert!(!root.path().join("sqlite").exists());
    Ok(())
}

#[cfg(unix)]
#[tokio::test]
async fn follows_only_internal_links() -> Result<()> {
    use std::os::unix::fs::symlink;

    let root = tempdir()?;
    let mut config = project(root.path())?;
    config.index.spaces[0].follow = true;
    let notes = root.path().join("notes");
    fs::write(notes.join("inside.txt"), "sunshine")?;
    fs::write(root.path().join("private.txt"), "moonlight")?;
    symlink("inside.txt", notes.join("copy.txt"))?;
    symlink("../private.txt", notes.join("outside.txt"))?;
    symlink("../data", notes.join("storage"))?;
    let mut index = Indexer::open(Arc::new(config)).await?;
    let summary = index.refresh(None, None).await?;
    assert_eq!(summary.updated, 2, "{summary:?}");
    assert!(summary.failures.is_empty());
    assert!(index.file("notes", "copy.txt")?.is_some());
    index
        .refresh(Some("notes"), Some(Path::new("outside.txt")))
        .await?;
    assert!(index.file("notes", "outside.txt")?.is_none());
    Ok(())
}

#[test]
fn resolves_missing_components() -> Result<()> {
    let root = tempdir()?;
    let mut config = project(root.path())?;
    config.index.spaces[0].path = "absent/../notes".into();
    config.index.data_dir = Some("absent/../data".into());
    config.index.resolve_paths(root.path(), Path::new("data"))?;
    let base = root.path().canonicalize()?;
    assert_eq!(config.index.spaces[0].path, base.join("notes"));
    assert_eq!(config.index.data_dir, Some(base.join("data")));
    Ok(())
}

#[tokio::test]
async fn scopes_failures_and_duplicates() -> Result<()> {
    let root = tempdir()?;
    let mut config = project(root.path())?;
    let mut second = config.index.spaces[0].clone();
    second.name = "second".into();
    config.index.spaces.push(second);
    let path = root.path().join("notes/first.txt");
    fs::write(&path, "mountain")?;
    let mut index = Indexer::open(Arc::new(config)).await?;
    assert_eq!(index.refresh(None, None).await?.updated, 2);
    let all = SearchOptions::default();
    assert_eq!(index.search("mountain", &all).await?.len(), 2);
    fs::write(&path, "ocean")?;
    index.refresh(Some("second"), None).await?;
    let hits = index.search("mountain", &all).await?;
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].space, "notes");
    assert!(
        index
            .refresh(Some("second"), Some(Path::new("../")))
            .await
            .is_err()
    );
    assert!(
        index
            .refresh(None, Some(Path::new("first.txt")))
            .await
            .is_err()
    );
    let filtered = SearchOptions {
        space: Some("second".into()),
        ..Default::default()
    };
    assert!(index.search("mountain", &filtered).await?.is_empty());
    assert_eq!(index.search("ocean", &filtered).await?.len(), 1);
    Ok(())
}

#[tokio::test]
async fn previews_matching_passage() -> Result<()> {
    let root = tempdir()?;
    let mut config = project(root.path())?;
    config.index.analysis = TextAnalysis::English;
    let text = format!(
        "{}walking by a lighthouse. {}",
        "東京 café ".repeat(100),
        "ocean ".repeat(100)
    );
    fs::write(root.path().join("notes/coast.txt"), &text)?;
    let mut index = Indexer::open(Arc::new(config)).await?;
    assert_eq!(index.refresh(None, None).await?.updated, 1);
    for query in ["walked", "lighth", "lighthose", "lighthouse", "coast"] {
        let hits = index.search(query, &SearchOptions::default()).await?;
        assert_eq!(hits.len(), 1, "{query}");
        let hit = &hits[0];
        assert_eq!(hit.ordinal, 0);
        assert!(text[hit.preview_start..].starts_with(&hit.preview));
        assert_eq!(hit.preview.chars().count(), 400);
        if query == "coast" {
            assert!(text.starts_with(&hit.preview));
        } else {
            assert!(
                hit.preview.contains("walking by a lighthouse"),
                "{query}: {}",
                hit.preview
            );
        }
    }
    Ok(())
}

#[cfg(any(target_os = "linux", target_vendor = "apple"))]
#[test]
fn hidden_sources_and_interrupted_writes() -> Result<()> {
    use crate::indexing::{FileMutation, SourceAccess};

    // Library callers need no timer driver for ordinary writes or refresh.
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .build()?
        .block_on(async {
            let root = tempdir()?;
            let mut config = project(root.path())?;
            let space = &mut config.index.spaces[0];
            space.source_access = SourceAccess::ReadWrite;
            space.hidden = true;
            space.follow = true;
            let notes = space.path.clone();
            let config = Arc::new(config);
            let reader = Indexer::open(config.clone()).await?.source_reader();
            let mut index = Indexer::open(config.clone()).await?;
            let prefix = format!(
                ".{}:write:{}",
                env!("CARGO_PKG_NAME"),
                std::process::id()
            );
            let orphan = format!("{prefix}:0");
            let directory = format!("{prefix}:1");
            fs::write(notes.join(&orphan), "private stage")?;
            std::os::unix::fs::symlink(&orphan, notes.join("alias.txt"))?;
            fs::create_dir(notes.join(&directory))?;
            let files = [
                format!("{directory}/note.txt"),
                format!("{prefix}:02"),
                ".hidden.txt".into(),
            ];
            for name in &files {
                fs::write(notes.join(name), "visible notes")?;
            }
            let result = index
                .mutate_file(
                    "notes",
                    "new.txt",
                    FileMutation::Create(b"published".to_vec()),
                )
                .await?;
            assert_eq!(result.updated, 1, "{result:?}");
            assert!(
                index
                    .mutate_file(
                        "notes",
                        "new.txt",
                        FileMutation::Create(b"conflict".to_vec())
                    )
                    .await
                    .is_err()
            );
            assert_eq!(
                fs::read_to_string(notes.join(&orphan))?,
                "private stage"
            );
            assert!(reader.open_source("notes", &orphan).is_err());
            let listed = reader.list_directory("notes", "")?;
            assert_eq!(
                listed.iter().map(|e| e.path.as_str()).collect::<Vec<_>>(),
                [".hidden.txt", "new.txt"]
            );
            let summary = index.refresh(None, None).await?;
            assert_eq!(
                (summary.updated, summary.unchanged, summary.removed),
                (3, 1, 0),
                "{summary:?}"
            );
            drop(index);
            let mut index = Indexer::open(config).await?;
            assert_eq!(index.refresh(None, None).await?.unchanged, 4);
            assert!(index.file("notes", &orphan)?.is_none());
            assert!(index.file("notes", "alias.txt")?.is_none());
            for name in files {
                assert_eq!(
                    index.file("notes", &name)?.expect("retained file").text,
                    "visible notes"
                );
            }
            assert_eq!(
                index
                    .file("notes", "new.txt")?
                    .expect("published file")
                    .text,
                "published"
            );
            Ok(())
        })
}

#[cfg(any(target_os = "linux", target_vendor = "apple"))]
#[tokio::test]
async fn source_boundaries() -> Result<()> {
    use std::os::unix::fs::{PermissionsExt, symlink};

    use crate::indexing::{FileMutation, SourceAccess};

    let root = tempdir()?;
    let mut config = project(root.path())?;
    let notes = config.index.spaces[0].path.clone();
    let data = notes.join("storage");
    config.index.data_dir = Some(data);
    let space = &mut config.index.spaces[0];
    space.source_access = SourceAccess::ReadWrite;
    space.follow = true;
    space.globs = vec!["!*.secret".into()];
    fs::create_dir(notes.join("inner"))?;
    fs::create_dir(notes.join("nested"))?;
    fs::write(notes.join("nested/.ignore"), "ignored*\n")?;
    fs::write(notes.join("nested/ignored.txt"), "private")?;
    fs::write(notes.join("private.secret"), "private")?;
    fs::write(notes.join("inner/other.txt"), "other Space")?;
    fs::write(root.path().join("outside"), "other")?;
    fs::hard_link(root.path().join("outside"), notes.join("hard"))?;
    symlink(root.path(), notes.join("link"))?;
    symlink("private.secret", notes.join("alias"))?;
    config.index.spaces.push(Space {
        name: "inner".into(),
        path: notes.join("inner"),
        ..Default::default()
    });
    let mut index = Indexer::open(Arc::new(config)).await?;
    assert!(index.list_directory("inner", "").is_err());
    let children = index.list_directory("notes", "")?;
    assert_eq!(children.len(), 1, "{children:?}");
    assert_eq!(children[0].path, "nested");
    assert!(children[0].is_dir);
    assert!(index.list_directory("notes", "nested")?.is_empty());
    for path in [
        "",
        "/outside",
        "../outside",
        "nested/../outside",
        "nested//x",
        "./x",
        "C:/x",
        "a\\b",
        "nul\0x",
        "nested",
        "alias",
        "link/outside",
        "hard",
        "inner/other.txt",
        "private.secret",
        "nested/ignored.txt",
        "nested/ignored-new.txt",
        "nested/.hidden",
        "storage/file",
    ] {
        assert!(index.open_source("notes", path).is_err(), "{path:?}");
        for change in [
            FileMutation::Create(vec![]),
            FileMutation::Update(vec![]),
            FileMutation::Delete,
        ] {
            assert!(
                index.mutate_file("notes", path, change).await.is_err(),
                "{path:?}"
            );
        }
    }
    assert_eq!(fs::read(root.path().join("outside"))?, b"other");
    assert_eq!(fs::read(notes.join("inner/other.txt"))?, b"other Space");
    assert!(index.open_source("notes", "new.txt")?.is_none());
    let path = notes.join("new.txt");
    fs::write(&path, "first")?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o4750))?;
    let report = index
        .mutate_file(
            "notes",
            "new.txt",
            FileMutation::Update(b"second".to_vec()),
        )
        .await?;
    assert!(report.failures.is_empty(), "{report:?}");
    assert_eq!(fs::metadata(&path)?.permissions().mode() & 0o7777, 0o750);
    assert_eq!(fs::read(&path)?, b"second");
    Ok(())
}

#[cfg(any(target_os = "linux", target_vendor = "apple"))]
#[tokio::test]
async fn live_filters_and_root_changes() -> Result<()> {
    use std::os::unix::fs::symlink;

    use crate::indexing::{FileMutation, SourceAccess};

    let root = tempdir()?;
    let mut config = project(root.path())?;
    let notes = config.index.spaces[0].path.clone();
    fs::create_dir(notes.join("nested"))?;
    symlink(&notes, root.path().join("alias"))?;
    let mut aliased = AppConfig::default();
    aliased.index.spaces.push(Space {
        name: "alias".into(),
        path: "alias/nested".into(),
        source_access: SourceAccess::ReadWrite,
        ..Default::default()
    });
    assert!(
        aliased
            .index
            .resolve_paths(root.path(), Path::new("data"))
            .is_err()
    );
    let space = &mut config.index.spaces[0];
    space.source_access = SourceAccess::ReadWrite;
    space.globs = vec!["**/*.txt".into()];
    space.no_ignore = true;
    fs::write(notes.join(".ignore"), "*.txt\n")?;
    let mut index = Indexer::open(Arc::new(config)).await?;
    for path in [".hidden.txt", "nested/.hidden.txt", "nested/file.md"] {
        assert!(
            index
                .mutate_file("notes", path, FileMutation::Create(vec![]))
                .await
                .is_err()
        );
        assert!(!notes.join(path).exists());
    }
    let path = "nested/file.txt";
    let report = index
        .mutate_file("notes", path, FileMutation::Create(b"saved".to_vec()))
        .await?;
    assert_eq!(report.updated, 1, "{report:?}");
    assert_eq!(index.list_directory("notes", "nested")?[0].path, path);
    let offline = root.path().join("offline");
    fs::rename(&notes, &offline)?;
    symlink(&offline, &notes)?;
    assert!(index.open_source("notes", path).is_err());
    assert!(
        index
            .mutate_file("notes", path, FileMutation::Delete)
            .await
            .is_err()
    );
    assert_eq!(fs::read(offline.join(path))?, b"saved");
    assert_eq!(
        index.file("notes", path)?.expect("retained file").text,
        "saved"
    );
    Ok(())
}

#[tokio::test]
async fn rejects_unresolved_storage_before_open() -> Result<()> {
    let root = tempdir()?;
    let mut config = project(root.path())?;
    let notes = &config.index.spaces[0].path;
    fs::create_dir(notes.join("scratch"))?;
    config.index.data_dir = Some(notes.join("scratch/../store"));
    assert!(Indexer::try_open(Arc::new(config)).await.is_err());
    assert!(!root.path().join("notes/store").exists());

    #[cfg(unix)]
    {
        let mut config = project(root.path())?;
        let notes = &config.index.spaces[0].path;
        std::os::unix::fs::symlink(notes, root.path().join("alias"))?;
        config.index.data_dir = Some(root.path().join("alias/store"));
        assert!(Indexer::open(Arc::new(config)).await.is_err());
        assert!(!root.path().join("notes/store").exists());
    }
    Ok(())
}

#[cfg(feature = "search")]
#[tokio::test]
async fn live_grep_and_catalog_scope() -> Result<()> {
    use crate::indexing::{DEFAULT_PAGE_SIZE, MAX_PAGE_SIZE};
    use crate::search::{GrepOptions, SearchError};

    let root = tempdir()?;
    let mut config = project(root.path())?;
    let notes = config.index.spaces[0].path.clone();
    let data = notes.join("storage");
    config.index.data_dir = Some(data.clone());
    config.index.spaces[0].globs = vec!["!*.secret".into()];
    let other = notes.with_file_name("other");
    fs::create_dir(&other)?;
    fs::write(other.join("same.txt"), "needle second")?;
    config.index.spaces.push(Space {
        name: "other".into(),
        path: other,
        ..Default::default()
    });
    fs::write(notes.join("same.txt"), "needle first")?;
    fs::write(notes.join("hidden.secret"), "needle excluded")?;
    fs::write(notes.join(".ignore"), "ignored.txt\n")?;
    fs::write(notes.join("ignored.txt"), "needle ignored")?;
    let mut index = Indexer::open(Arc::new(config)).await?;
    fs::write(data.join("private.txt"), "needle storage")?;
    let options = GrepOptions {
        pattern: "needle".into(),
        ..Default::default()
    };
    let selected = String::from_utf8(
        index.grep(Some("notes"), &options, Vec::new()).await?,
    )?;
    assert_eq!(selected.lines().count(), 1);
    assert!(selected.contains("needle first"));
    let all = String::from_utf8(index.grep(None, &options, Vec::new()).await?)?;
    assert_eq!(all.lines().count(), 2);
    assert!(all.starts_with(&selected) && all.contains("needle second"));
    assert!(matches!(
        index.grep(Some("unknown"), &options, Vec::new()).await,
        Err(SearchError::Index(_))
    ));
    assert_eq!(index.metrics()?.files, 0);
    assert_eq!(index.refresh(None, None).await?.updated, 2);
    let totals = index.metrics()?;
    assert_eq!((totals.spaces, totals.files, totals.chunks), (2, 2, 2));
    assert_eq!(index.files("notes", 0, DEFAULT_PAGE_SIZE)?.len(), 1);
    assert!(index.files("notes", 0, MAX_PAGE_SIZE + 1).is_err());
    assert!(index.chunks("notes", "same.txt", 0, 0).is_err());
    Ok(())
}

#[cfg(not(feature = "indexing"))]
#[tokio::test]
async fn keyword_preserves_unreadable_sources() -> Result<()> {
    let root = tempdir()?;
    let config = Arc::new(project(root.path())?);
    let path = root.path().join("notes/input.txt");
    fs::write(&path, "retained café")?;
    let mut index = Indexer::open(config.clone()).await?;
    assert_eq!(index.refresh(None, None).await?.updated, 1);
    for bytes in [&b"\xff\xfe"[..], b"a\0b"] {
        fs::write(&path, bytes)?;
        let report = index.refresh(None, None).await?;
        assert_eq!((report.updated, report.removed), (0, 0));
        assert_eq!(report.failures.len(), 1);
        assert!(!report.failures[0].incomplete);
        assert!(report.failures[0].message.contains("`indexing`"));
    }
    drop(index);
    let mut index = Indexer::open(config).await?;
    assert_eq!(
        index
            .search("retained", &SearchOptions::default())
            .await?
            .len(),
        1
    );
    Ok(())
}

#[cfg(not(feature = "indexing"))]
#[tokio::test]
async fn keyword_refuses_model_writes_before_mutation() -> Result<()> {
    use crate::embedding_model::EmbeddingModel;
    use crate::indexing::{FileMutation, IndexingError, SourceAccess};

    let root = tempdir()?;
    let config = project(root.path())?;
    let path = root.path().join("notes/input.txt");
    fs::write(&path, "untouched")?;
    let mut index = Indexer::open(Arc::new(config)).await?;
    index.refresh(None, None).await?;
    let database = index.data_dir().join("sqlite/content.sqlite3");
    drop(index);

    let mut config = project(root.path())?;
    config.index.embedding_model =
        IndexEmbedding::Model(EmbeddingModel::MiniLmL6);
    let mut index = Indexer::open(Arc::new(config)).await?;
    for mode in [None, Some(SearchMode::Hybrid), Some(SearchMode::Similarity)] {
        let options = SearchOptions {
            mode,
            ..Default::default()
        };
        let error = index
            .search("untouched", &options)
            .await
            .expect_err("requires models");
        assert!(matches!(error, IndexingError::InvalidRequest { .. }));
        assert!(error.to_string().contains("`indexing`"));
    }
    drop(index);
    for model in [Some(EmbeddingModel::MiniLmL6), None] {
        let mut config = project(root.path())?;
        config.index.spaces[0].source_access = SourceAccess::ReadWrite;
        config.index.embedding_model =
            model.map_or(IndexEmbedding::Auto, IndexEmbedding::Model);
        if model.is_none() {
            // A full build wrote vectors, then the user removed the model setting.
            let db = rusqlite::Connection::open(&database)?;
            db.execute(
                "UPDATE entries SET embedding_fingerprint = 'model'",
                [],
            )?;
            db.execute("UPDATE chunks SET vector = x'01020304'", [])?;
        }
        let mut index = Indexer::open(Arc::new(config)).await?;
        let options = SearchOptions {
            mode: Some(SearchMode::Keyword),
            ..Default::default()
        };
        assert_eq!(index.search("untouched", &options).await?.len(), 1);
        assert!(index.refresh(None, None).await.is_err());
        let error = index
            .mutate_file("notes", "input.txt", FileMutation::Delete)
            .await
            .expect_err("cannot refresh");
        assert!(error.to_string().contains("`indexing`"));
        assert_eq!(fs::read_to_string(&path)?, "untouched");
    }
    let db = rusqlite::Connection::open(database)?;
    let vector: Vec<u8> =
        db.query_row("SELECT vector FROM chunks", [], |row| row.get(0))?;
    assert_eq!(vector, [1, 2, 3, 4]);
    Ok(())
}
