//! One read-only ZIP level beneath a regular Space file.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Read};
use std::path::Path;

use crate::package::{self, Package};
use anyhow::{Context, Result, ensure};

use crate::indexing::{DirectoryEntry, Space, refresh::has_hidden_component};

pub(super) const MAX_ARCHIVE: u64 = 32 << 20;
const MAX_MEMBER: u64 = 8 << 20;
// Includes serialized extraction parts as well as canonical text.
pub(crate) const MAX_OUTPUT: usize = 64 << 20;
const MAX_TOTAL: u64 = 64 << 20;

pub(crate) fn zip_name(path: &str) -> bool {
    path.as_bytes()
        .last_chunk::<4>()
        .is_some_and(|s| s.eq_ignore_ascii_case(b".zip"))
}

pub(super) struct Archive<'a> {
    zip: Package<'a>,
    pub(super) files: BTreeMap<String, Option<usize>>,
    dirs: BTreeSet<String>,
    complete: bool,
}

impl<'a> Archive<'a> {
    pub(super) fn open(
        space: &Space,
        root: &str,
        bytes: &'a [u8],
    ) -> Result<Self> {
        ensure!(bytes.len() as u64 <= MAX_ARCHIVE, "ZIP exceeds 32 MiB");
        let zip = package::open(bytes)?;
        ensure!(
            !package::document(&zip),
            "document package cannot be listed as an archive"
        );
        let mut matcher = space
            .walk_builder()?
            .follow_links(false)
            .build_matchers()
            .pop()
            .context("missing Space matcher")?;
        let mut names = BTreeMap::new();
        let mut dirs = BTreeSet::new();
        let mut files = BTreeMap::new();
        let (directory, error) =
            matcher.matched_with_errors(Path::new(root), true);
        if let Some(error) = error {
            return Err(error.into());
        }
        ensure!(!directory.is_ignore(), "archive directory excluded");
        let (file, error) = matcher.matched_with_errors(Path::new(root), false);
        if let Some(error) = error {
            return Err(error.into());
        }
        let mut complete = !file.is_ignore();
        let mut remaining = MAX_TOTAL;
        for i in 0..zip.len() {
            let item = zip.by_index_data(i)?;
            let name = item.name()?;
            let relative = name.strip_suffix('/').unwrap_or(&name);
            let components = relative.split('/').collect::<Vec<_>>();
            let mode = item.unix_mode().unwrap_or_default() & 0o170000;
            ensure!(
                relative.len() <= 1024
                    && components.len() <= 32
                    && components.iter().all(|p| !matches!(
                        *p,
                        "" | "." | ".."
                    ) && !p.contains(['\\', ':'])
                        && !p.chars().any(char::is_control))
                    && !item.is_symlink()
                    && (mode == 0
                        || mode
                            == if item.is_dir() { 0o040000 } else { 0o100000 }),
                "unsafe ZIP member"
            );
            let path = format!("{root}/{relative}");
            let mut visible = true;
            let mut prefix = root.to_owned();
            for (j, part) in components.iter().enumerate() {
                prefix.push('/');
                prefix.push_str(part);
                let dir = j + 1 < components.len() || item.is_dir();
                if let Some(previous) = names.insert(prefix.clone(), dir) {
                    ensure!(previous && dir, "ambiguous ZIP member");
                }
                let (matched, error) =
                    matcher.matched_with_errors(Path::new(&prefix), dir);
                if let Some(error) = error {
                    return Err(error.into());
                }
                visible &= !matched.is_ignore()
                    && (space.hidden || !has_hidden_component(Path::new(part)))
                    && !matches!(*part, ".git" | ".ignore" | ".gitignore")
                    && part.strip_prefix('.') != Some(crate::PACKAGE_NAME);
            }
            if !visible {
                complete = false;
                continue;
            }
            if item.is_dir() {
                ensure!(dirs.insert(path), "duplicate ZIP directory");
                continue;
            }
            let readable =
                !item.encrypted() && item.size() <= MAX_MEMBER.min(remaining);
            if readable {
                remaining -= item.size();
            }
            complete &= readable && !zip_name(&path);
            ensure!(
                files.insert(path, readable.then_some(i)).is_none(),
                "duplicate ZIP member"
            );
        }
        Ok(Self {
            zip,
            files,
            dirs,
            complete,
        })
    }

    pub(super) fn list(&self, folder: &str) -> Vec<DirectoryEntry> {
        let prefix = format!("{folder}/");
        let mut children = BTreeMap::new();
        for path in self.files.keys().chain(&self.dirs) {
            if let Some(rest) = path.strip_prefix(&prefix) {
                let name = rest.split('/').next().expect("one path component");
                children.insert(
                    format!("{prefix}{name}"),
                    rest.contains('/') || self.dirs.contains(path),
                );
            }
        }
        children
            .into_iter()
            .map(|(path, is_dir)| DirectoryEntry {
                path,
                is_dir,
                archive: false,
            })
            .collect()
    }

    pub(super) fn may_download(&mut self) -> bool {
        self.complete
            && self.files.keys().cloned().collect::<Vec<_>>().iter().all(
                |name| {
                    self.read(name)
                        .is_ok_and(|bytes| package::member_original(&bytes))
                },
            )
    }

    pub(super) fn read(&mut self, path: &str) -> io::Result<Vec<u8>> {
        let i = *self
            .files
            .get(path)
            .ok_or(io::ErrorKind::PermissionDenied)?;
        let i = i.ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::Unsupported,
                "encrypted or oversized ZIP member",
            )
        })?;
        let size = self.zip.by_index_data(i)?.size();
        let mut bytes = Vec::new();
        self.zip
            .by_index(i)?
            .take(size + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 != size {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "incorrect ZIP member size",
            ));
        }
        Ok(bytes)
    }
}
