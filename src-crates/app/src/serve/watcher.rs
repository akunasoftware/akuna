//! Coalesced source changes for scoped index refresh.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use akuna_core::config::AppConfig;
use anyhow::{Context, Result};
use notify::{
    Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher,
    event::ModifyKind,
};
use tokio::sync::Notify;
use tokio::time::{Instant, sleep_until};

// Editor save bursts should become one reconciliation rather than repeated ML.
const WATCH_DEBOUNCE: Duration = Duration::from_millis(250);
// A burst may widen a scope, but must never silently discard changed sources.
const MAX_PENDING_PATHS_PER_SPACE: usize = 64;

#[derive(Clone)]
struct SourceRoot {
    name: String,
    path: PathBuf,
}

enum Scope {
    EntireSpace,
    Paths(BTreeSet<PathBuf>),
}

#[derive(Default)]
struct PendingState {
    scopes: BTreeMap<String, Scope>,
    error: Option<String>,
    rearm_all: bool,
    ready_at: Option<Instant>,
}

/// One scope to reconcile against the filesystem's current state.
pub(super) struct SourceChange {
    pub(super) space: String,
    pub(super) path: Option<PathBuf>,
}

/// Changes accumulated while the retained index was handling another operation.
pub(super) struct ChangeBatch {
    pub(super) changes: Vec<SourceChange>,
    pub(super) error: Option<String>,
    rearm_all: bool,
}

/// Bounded-by-Space coalescing state shared with the native callback.
#[derive(Clone)]
pub(super) struct PendingChanges {
    state: Arc<Mutex<PendingState>>,
    wake: Arc<Notify>,
    roots: Arc<Vec<SourceRoot>>,
    data_dir: Arc<PathBuf>,
}

impl PendingChanges {
    pub(super) async fn notified(&self) {
        // Dirty scopes and their deadline outlive this select future. Another
        // operation winning the select must not consume the only wake-up.
        loop {
            let ready_at = { self.lock().ready_at };
            match ready_at {
                Some(deadline) => tokio::select! {
                    () = self.wake.notified() => {},
                    _ = sleep_until(deadline) => return,
                },
                None => self.wake.notified().await,
            }
        }
    }

    pub(super) fn take(&self) -> ChangeBatch {
        let state = std::mem::take(&mut *self.lock());
        let changes = state
            .scopes
            .into_iter()
            .flat_map(|(space, scope)| match scope {
                Scope::EntireSpace => vec![SourceChange { space, path: None }],
                Scope::Paths(paths) => paths
                    .into_iter()
                    .map(|path| SourceChange {
                        space: space.clone(),
                        path: Some(path),
                    })
                    .collect(),
            })
            .collect();
        ChangeBatch {
            changes,
            error: state.error,
            rearm_all: state.rearm_all,
        }
    }

    fn lock(&self) -> MutexGuard<'_, PendingState> {
        match self.state.lock() {
            Ok(state) => state,
            Err(poisoned) => {
                let mut state = poisoned.into_inner();
                state.error = Some("source change state was interrupted; reconciling all Spaces".to_owned());
                self.full_refresh(&mut state);
                state
            }
        }
    }

    fn full_refresh(&self, state: &mut PendingState) {
        for root in self.roots.iter() {
            state.scopes.insert(root.name.clone(), Scope::EntireSpace);
        }
        if state.ready_at.is_none() {
            state.ready_at = Some(Instant::now() + WATCH_DEBOUNCE);
        }
    }

    fn record(&self, result: notify::Result<Event>) {
        let mut state = self.lock();
        let changed = match result {
            Ok(event) => self.record_event(event, &mut state),
            Err(error) => {
                state.error = Some(error.to_string());
                self.full_refresh(&mut state);
                state.rearm_all = true;
                true
            }
        };
        if changed && state.ready_at.is_none() {
            state.ready_at = Some(Instant::now() + WATCH_DEBOUNCE);
        }
        drop(state);
        if changed {
            self.wake.notify_one();
        }
    }

    fn record_event(&self, event: Event, state: &mut PendingState) -> bool {
        // Native hints are accumulated, never semantically canceled: macOS can
        // emit historical Create plus Remove for an already indexed file.
        if matches!(event.kind, EventKind::Access(_)) {
            return false;
        }
        if event.need_rescan() || event.paths.is_empty() {
            self.full_refresh(state);
            state.rearm_all = true;
            return true;
        }
        let mut changed = false;
        for path in &event.paths {
            if self.is_persistence(path) {
                continue;
            }
            if replaces_root(&event.kind)
                && self.roots.iter().any(|root| root.path.starts_with(path))
            {
                self.full_refresh(state);
                state.rearm_all = true;
                changed = true;
                continue;
            }
            if requires_collection_reconciliation(&event.kind) {
                // A rename may arrive only as Create(destination), including a
                // move outside a Space observed through its parent watch.
                self.full_refresh(state);
                changed = true;
                continue;
            }
            for root in self.roots.iter() {
                if ignore_base(path)
                    .is_some_and(|base| root.path.starts_with(base))
                {
                    add_scope(&mut state.scopes, &root.name, None);
                    changed = true;
                } else if let Ok(relative) = path.strip_prefix(&root.path) {
                    let scope = (!relative.as_os_str().is_empty()
                        && !is_ignore_file(path))
                    .then(|| relative.to_path_buf());
                    add_scope(&mut state.scopes, &root.name, scope);
                    changed = true;
                } else if root.path.starts_with(path) {
                    add_scope(&mut state.scopes, &root.name, None);
                    changed = true;
                }
            }
        }
        changed
    }

    fn is_persistence(&self, path: &Path) -> bool {
        path.starts_with(self.data_dir.as_path())
            || std::fs::canonicalize(path)
                .is_ok_and(|path| path.starts_with(self.data_dir.as_path()))
    }
}

fn add_scope(
    scopes: &mut BTreeMap<String, Scope>,
    space: &str,
    path: Option<PathBuf>,
) {
    let Some(path) = path else {
        scopes.insert(space.to_owned(), Scope::EntireSpace);
        return;
    };
    let scope = scopes
        .entry(space.to_owned())
        .or_insert_with(|| Scope::Paths(BTreeSet::new()));
    let Scope::Paths(paths) = scope else {
        return;
    };
    if paths.iter().any(|existing| path.starts_with(existing)) {
        return;
    }
    paths.retain(|existing| !existing.starts_with(&path));
    paths.insert(path);
    if paths.len() > MAX_PENDING_PATHS_PER_SPACE {
        *scope = Scope::EntireSpace;
    }
}

fn is_ignore_file(path: &Path) -> bool {
    ignore_base(path).is_some()
}

fn replaces_root(kind: &EventKind) -> bool {
    matches!(
        kind,
        EventKind::Create(_)
            | EventKind::Remove(_)
            | EventKind::Modify(ModifyKind::Name(_))
            | EventKind::Any
            | EventKind::Other
    )
}

fn requires_collection_reconciliation(kind: &EventKind) -> bool {
    matches!(
        kind,
        EventKind::Create(_)
            | EventKind::Modify(ModifyKind::Name(_))
            | EventKind::Any
            | EventKind::Other
    )
}

fn ignore_base(path: &Path) -> Option<&Path> {
    if path
        .file_name()
        .is_some_and(|name| name == ".gitignore" || name == ".ignore")
    {
        return path.parent();
    }
    if path.ends_with(".git/info/exclude") {
        return path.parent()?.parent()?.parent();
    }
    None
}

/// Owns native watchers and rearms them when missing source roots reappear.
pub(super) struct SourceWatcher {
    native: Option<RecommendedWatcher>,
    pending: PendingChanges,
    registrations: BTreeMap<PathBuf, RecursiveMode>,
    registration_error: Option<String>,
}

impl SourceWatcher {
    pub(super) fn start(config: &AppConfig) -> Result<Self> {
        let roots = Arc::new(
            config
                .index
                .spaces
                .iter()
                .map(|space| SourceRoot {
                    name: space.name.clone(),
                    path: space.path.clone(),
                })
                .collect(),
        );
        let data_dir = Arc::new(
            config
                .index
                .data_dir
                .clone()
                .context("index storage path is unresolved")?,
        );
        let pending = PendingChanges {
            state: Arc::new(Mutex::new(PendingState::default())),
            wake: Arc::new(Notify::new()),
            roots,
            data_dir,
        };
        let callback = pending.clone();
        let native =
            notify::recommended_watcher(move |result| callback.record(result))
                .context("could not initialize native source watching")?;
        let mut watcher = Self {
            native: Some(native),
            pending,
            registrations: BTreeMap::new(),
            registration_error: None,
        };
        if let Err(error) = watcher.reconcile() {
            let mut state = watcher.pending.lock();
            state.error = Some(format!("{error:#}"));
            watcher.pending.full_refresh(&mut state);
            drop(state);
            watcher.pending.wake.notify_one();
        }
        Ok(watcher)
    }

    pub(super) fn pending(&self) -> PendingChanges {
        self.pending.clone()
    }

    pub(super) fn last_error(&self) -> Option<String> {
        self.registration_error.clone()
    }

    pub(super) fn reconcile_changes(
        &mut self,
        batch: &ChangeBatch,
    ) -> Result<()> {
        if batch.rearm_all {
            let native =
                self.native.as_mut().context("source watcher has stopped")?;
            for path in self.registrations.keys() {
                let _ = native.unwatch(path);
            }
            self.registrations.clear();
            return self.reconcile();
        }
        // A broad indexing scope does not mean its native watch was lost.
        self.reconcile()
    }

    pub(super) fn reconcile(&mut self) -> Result<()> {
        let mut desired = BTreeMap::new();
        for root in self.pending.roots.iter() {
            if root.path.is_dir() {
                desired.insert(root.path.clone(), RecursiveMode::Recursive);
            }
            if let Some(parent) = nearest_existing_parent(&root.path) {
                desired.entry(parent).or_insert(RecursiveMode::NonRecursive);
            }
            for ancestor in root.path.ancestors().skip(1) {
                if ancestor.join(".gitignore").is_file()
                    || ancestor.join(".ignore").is_file()
                {
                    desired
                        .entry(ancestor.to_path_buf())
                        .or_insert(RecursiveMode::NonRecursive);
                }
                let git_info = ancestor.join(".git/info");
                if git_info.join("exclude").is_file() {
                    desired
                        .entry(git_info)
                        .or_insert(RecursiveMode::NonRecursive);
                }
            }
        }
        let native =
            self.native.as_mut().context("source watcher has stopped")?;
        let mut errors = Vec::new();
        // Add replacements before removing obsolete registrations to close races.
        for (path, mode) in &desired {
            if self
                .registrations
                .get(path)
                .is_some_and(|current| current == mode)
            {
                continue;
            }
            match native.watch(path, *mode) {
                Ok(()) => {
                    self.registrations.insert(path.clone(), *mode);
                }
                Err(error) => errors.push(format!(
                    "could not watch {}: {error}",
                    path.display()
                )),
            }
        }
        let obsolete = self
            .registrations
            .keys()
            .filter(|path| !desired.contains_key(*path))
            .cloned()
            .collect::<Vec<_>>();
        for path in obsolete {
            // Removed directories may already have been unwatched by the backend.
            let _ = native.unwatch(&path);
            self.registrations.remove(&path);
        }
        self.registration_error =
            (!errors.is_empty()).then(|| errors.join("; "));
        if let Some(error) = &self.registration_error {
            anyhow::bail!("{error}");
        }
        Ok(())
    }

    pub(super) fn stop(&mut self) {
        drop(self.native.take());
    }
}

impl Drop for SourceWatcher {
    fn drop(&mut self) {
        self.stop();
    }
}

fn nearest_existing_parent(path: &Path) -> Option<PathBuf> {
    let mut parent = path.parent();
    while let Some(candidate) = parent {
        if candidate.is_dir() {
            return Some(candidate.to_path_buf());
        }
        parent = candidate.parent();
    }
    None
}
