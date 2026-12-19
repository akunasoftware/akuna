use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use akuna_core::config::AppConfig;
use akuna_core::indexing::Space;
use anyhow::Result;
use notify::event::{AccessKind, CreateKind, Flag, ModifyKind};
use notify::{Event, EventKind, Watcher};
use tempfile::tempdir;
use tokio::sync::Notify;

use crate::serve::watcher::{
    ChangeBatch, MAX_PENDING_PATHS_PER_SPACE, PendingChanges, PendingState,
    SourceChange, SourceRoot, SourceWatcher,
};

#[test]
fn unrelated_edit_recovers_failed_watch() -> Result<()> {
    let project = tempdir()?;
    let root = project.path().canonicalize()?;
    let mut config = AppConfig::default();
    for name in ["a", "b", "c"] {
        if name != "a" {
            std::fs::create_dir(root.join(name))?;
        }
        config.index.spaces.push(Space {
            name: name.into(),
            path: name.into(),
            no_ignore: true,
            ..Default::default()
        });
    }
    config.index.resolve_paths(&root, Path::new("data"))?;
    let mut watcher = SourceWatcher::start(&config)?;
    let missing = root.join("a");
    std::fs::create_dir(&missing)?;
    let failure = watcher.reconcile(|native, path, mode| {
        if path == missing {
            return Err(notify::Error::generic("registration failed"));
        }
        native.watch(path, mode)
    });
    assert!(failure.is_err());
    assert!(
        watcher
            .last_error()
            .is_some_and(|s| s.contains("registration failed"))
    );
    assert_eq!(watcher.failed_spaces, ["a".into()].into());

    let mut batch = ChangeBatch {
        changes: vec![SourceChange {
            space: "b".into(),
            path: Some("note.txt".into()),
        }],
        error: None,
        rearm_all: false,
    };
    watcher.reconcile_changes(&mut batch)?;
    assert_eq!(batch.changes.len(), 2);
    let scopes = batch
        .changes
        .iter()
        .map(|c| (c.space.as_str(), c.path.as_deref()))
        .collect::<BTreeSet<_>>();
    assert_eq!(
        scopes,
        [("a", None), ("b", Some(Path::new("note.txt")))].into()
    );
    assert!(watcher.last_error().is_none() && watcher.failed_spaces.is_empty());
    Ok(())
}

#[tokio::test]
async fn coalesce_hints_and_recover_lost_events() -> Result<()> {
    let project = tempdir()?;
    let root = project.path();
    let pending = PendingChanges {
        state: Arc::new(Mutex::new(PendingState::default())),
        wake: Arc::new(Notify::new()),
        roots: Arc::new(
            ["a", "b"]
                .map(|name| SourceRoot {
                    name: name.into(),
                    path: root.join(name),
                    follow: false,
                    no_ignore: false,
                })
                .into(),
        ),
        data_dir: Arc::new(root.join("a/data")),
    };
    let edit = |path: &str| {
        Event::new(EventKind::Modify(ModifyKind::Any)).add_path(root.join(path))
    };
    let access = Event::new(EventKind::Access(AccessKind::Read))
        .add_path(root.join("a/file"));
    pending.record(Ok(access.clone()));
    pending.record(Ok(edit("a/data/content.sqlite3")));
    assert!(pending.take().changes.is_empty());

    pending.record(Ok(edit("b/dir/file")));
    let deadline = pending.lock().ready_at;
    assert!(deadline.is_some());
    pending.record(Ok(edit("b/dir")));
    pending.record(Ok(edit("b/dir/other")));
    for i in 0..=MAX_PENDING_PATHS_PER_SPACE {
        pending.record(Ok(edit(&format!("a/file{i}"))));
    }
    assert_eq!(pending.lock().ready_at, deadline);
    // Let a ready client interrupt the wait after it has polled the notification.
    tokio::select! {
        biased;
        () = pending.notified() => {},
        () = std::future::ready(()) => {},
    }
    tokio::time::timeout(Duration::from_secs(5), pending.notified()).await?;
    let batch = pending.take();
    let scopes = batch
        .changes
        .iter()
        .map(|c| (c.space.as_str(), c.path.as_deref()))
        .collect::<Vec<_>>();
    assert_eq!(scopes, [("a", None), ("b", Some(Path::new("dir")))]);

    // A move may report only its destination. Lost events also require rearming.
    let moved = Event::new(EventKind::Create(CreateKind::File))
        .add_path(root.join("b/new"));
    for (hint, rearm) in [
        (Ok(moved), false),
        (Ok(access.set_flag(Flag::Rescan)), true),
        (Err(notify::Error::generic("events lost")), true),
    ] {
        let failed = hint.is_err();
        pending.record(hint);
        let batch = pending.take();
        assert_eq!(batch.error.is_some(), failed);
        assert_eq!(batch.rearm_all, rearm);
        assert_eq!(batch.changes.len(), 2);
        assert!(batch.changes.iter().all(|change| change.path.is_none()));
    }
    Ok(())
}
