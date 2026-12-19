//! Scoped access to original files with incremental refresh after each change.
//!
//! ```
//! use akuna_core::indexing::{Space, SourceAccess};
//! assert_eq!(Space::default().source_access, SourceAccess::Disabled);
//! ```

use crate::indexing::archive::{Archive, MAX_ARCHIVE, zip_name};
use std::fs::File;
use std::io::{self, ErrorKind, Read, Seek};
use std::path::Path;
use std::sync::Arc;

use schemars::JsonSchema;
use serde::Serialize;

use crate::config::AppConfig;
use crate::indexing::{
    Indexer, RefreshFailure, RefreshSummary, Result, SourceAccess, Space,
};

/// One visible child of a Space directory.
#[derive(Debug, Serialize, JsonSchema)]
pub struct DirectoryEntry {
    /// Full path relative to the Space root.
    pub path: String,
    /// Whether this entry can be listed as a directory.
    pub is_dir: bool,
    /// This directory is also a downloadable file when all members are permitted.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub archive: bool,
}

/// A validated regular file or bounded, in-memory archive member.
pub enum Original {
    /// Stream a regular file from its checked handle.
    File(File),
    /// Bytes of one read-only archive member.
    Member(Vec<u8>),
}

/// A single mutation of a regular source file.
pub enum FileMutation {
    /// Create a new file without replacing an existing entry.
    Create(Vec<u8>),
    /// Replace the contents of an existing file.
    Update(Vec<u8>),
    /// Remove an existing file.
    Delete,
}

/// Read-only access to configured sources independent of index work.
#[derive(Clone)]
pub struct SourceReader {
    config: Arc<AppConfig>,
}

impl SourceReader {
    fn live_space(&self, name: &str, write: bool) -> Result<&Space> {
        let space = self.config.index.require_space(name)?;
        if space.source_access == SourceAccess::Disabled
            || (write && space.source_access != SourceAccess::ReadWrite)
        {
            return Err(denied().into());
        }
        Ok(space)
    }

    /// Lists one directory in path order. The empty path selects the root.
    pub fn list_directory(
        &self,
        space: &str,
        path: &str,
    ) -> Result<Vec<DirectoryEntry>> {
        let space = self.live_space(space, false)?;
        if let Some((root, bytes)) = self.archive(space, path, true)? {
            let zip =
                Archive::open(space, root, &bytes).map_err(io::Error::other)?;
            return Ok(zip.list(path));
        }
        Ok(local::list(&self.config.index, space, path)?)
    }

    // Distinguish a directory named *.zip from a real archive by opening
    // each candidate through the normal descriptor-relative Space checks.
    fn archive<'a>(
        &self,
        space: &Space,
        path: &'a str,
        listing: bool,
    ) -> io::Result<Option<(&'a str, Vec<u8>)>> {
        for end in path
            .match_indices('/')
            .map(|(i, _)| i)
            .chain(std::iter::once(path.len()))
        {
            let root = &path[..end];
            if !zip_name(root) {
                continue;
            }
            match local::open(
                &self.config.index,
                space,
                root,
                listing || end < path.len(),
            ) {
                Ok(file) => {
                    if end < path.len()
                        && path[end + 1..].split('/').any(|part| {
                            matches!(part, "" | "." | "..")
                                || part.contains(['\\', ':', '\0'])
                        })
                    {
                        return Err(ErrorKind::InvalidInput.into());
                    }
                    let mut bytes = Vec::new();
                    file.take(MAX_ARCHIVE + 1).read_to_end(&mut bytes)?;
                    return Ok(Some((root, bytes)));
                }
                Err(e) if e.kind() == ErrorKind::IsADirectory => continue,
                Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
                Err(e) => return Err(e),
            }
        }
        Ok(None)
    }

    /// Opens a permitted original, including a read-only ZIP member.
    pub fn open_source(
        &self,
        space: &str,
        path: &str,
    ) -> Result<Option<Original>> {
        let space = self.live_space(space, false)?;
        if let Some((root, bytes)) = self.archive(space, path, false)? {
            if root == path && crate::package::validated_document(&bytes) {
                // A renamed Office package is a file, never a browsable ZIP.
                local::open(&self.config.index, space, path, true)?;
                return Ok(Some(Original::Member(bytes)));
            }
            let mut zip =
                Archive::open(space, root, &bytes).map_err(|_| denied())?;
            if root == path {
                if !zip.may_download() {
                    return Err(denied().into());
                }
                return Ok(Some(Original::Member(bytes)));
            }
            let member = zip.read(path)?;
            if zip_name(path) || !crate::package::member_original(&member) {
                return Err(denied().into());
            }
            return Ok(Some(Original::Member(member)));
        }
        match local::open(&self.config.index, space, path, false) {
            Ok(mut file) => {
                let mut magic = [0; 4];
                let len = file.read(&mut magic)?;
                file.rewind()?;
                if len == 4 && crate::package::signature(&magic) {
                    let mut bytes = Vec::new();
                    file.take(MAX_ARCHIVE + 1).read_to_end(&mut bytes)?;
                    if !crate::package::validated_document(&bytes)
                        && !Archive::open(space, path, &bytes)
                            .is_ok_and(|mut zip| zip.may_download())
                    {
                        return Err(denied().into());
                    }
                    return Ok(Some(Original::Member(bytes)));
                }
                Ok(Some(Original::File(file)))
            }
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }
}

impl Indexer {
    /// Shares validated source settings without sharing the storage owner.
    pub fn source_reader(&self) -> SourceReader {
        SourceReader {
            config: self.config.clone(),
        }
    }

    /// Lists one visible live directory. The empty path selects the root.
    pub fn list_directory(
        &self,
        space: &str,
        path: &str,
    ) -> Result<Vec<DirectoryEntry>> {
        self.source_reader().list_directory(space, path)
    }

    /// Opens a regular original for reading, returning None if absent.
    pub fn open_source(
        &self,
        space: &str,
        path: &str,
    ) -> Result<Option<Original>> {
        self.source_reader().open_source(space, path)
    }

    /// Applies a change and refreshes its index entry. Once applied, even a
    /// storage or model error is reported in the summary, never as a failed write.
    pub async fn mutate_file(
        &mut self,
        name: &str,
        path: &str,
        change: FileMutation,
    ) -> Result<RefreshSummary> {
        let reader = self.source_reader();
        let space = reader.live_space(name, true)?;
        #[cfg(not(feature = "indexing"))]
        self.require_keyword_store()?;
        let target = space.path.join(path);
        let cleanup = local::mutate(&self.config.index, space, path, change)?;
        // Even if the derived refresh fails, observers must discard older staged work.
        self.store.generation += 1;
        let cancellation = self.cancelled.take();
        let mut summary = RefreshSummary::default();
        match self.refresh(Some(name), Some(Path::new(path))).await {
            Ok(report) => summary = report,
            Err(error) => summary.failures.push(RefreshFailure {
                space: name.into(),
                path: target.display().to_string(),
                message: format!("index refresh failed: {error}"),
                incomplete: true,
            }),
        }
        self.cancelled = cancellation;
        if let Some(error) = cleanup {
            summary.failures.push(RefreshFailure {
                space: name.into(),
                path: target.display().to_string(),
                message: format!("could not remove replaced file: {error}"),
                incomplete: false,
            });
        }
        Ok(summary)
    }
}

pub(crate) fn open_resolved(path: &Path) -> io::Result<File> {
    #[cfg(any(target_os = "linux", target_vendor = "apple"))]
    {
        local::open_resolved(path)
    }
    #[cfg(not(any(target_os = "linux", target_vendor = "apple")))]
    {
        File::open(path)
    }
}

// A colon is never a valid live path component. Reserve only the exact
// internal staging form for scans, including leftovers from interrupted writes.
const STAGING_PREFIX: &str = concat!(".", env!("CARGO_PKG_NAME"), ":write:");

pub(super) fn staging(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_prefix(STAGING_PREFIX))
        .and_then(|suffix| suffix.split_once(':'))
        .is_some_and(|(pid, id)| {
            pid.parse::<u32>()
                .is_ok_and(|n| n != 0 && n.to_string() == pid)
                && id.parse::<u64>().is_ok_and(|n| n.to_string() == id)
        })
}

fn denied() -> io::Error {
    io::Error::new(
        ErrorKind::PermissionDenied,
        "source access denied by Space policy or file type",
    )
}

#[cfg(any(target_os = "linux", target_vendor = "apple"))]
mod local {
    use std::fs::File;
    use std::io::{self, ErrorKind, Write};
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    use std::path::Path;

    use ignore::IncrementalIgnore;
    use rustix::fs::{self, AtFlags, Dir, FileType, Mode, OFlags, RenameFlags};

    use crate::indexing::refresh::has_hidden_component;
    use crate::indexing::source::{DirectoryEntry, FileMutation, denied};
    use crate::indexing::{Index, Space};

    const DIRECTORY: OFlags = OFlags::RDONLY
        .union(OFlags::DIRECTORY)
        .union(OFlags::CLOEXEC)
        .union(OFlags::NOFOLLOW);
    const FILE: OFlags = OFlags::CLOEXEC
        .union(OFlags::NOFOLLOW)
        .union(OFlags::NONBLOCK);

    struct Directory<'a> {
        handle: File,
        space: &'a Space,
        index: &'a Index,
        matcher: IncrementalIgnore,
    }

    fn valid(name: &str) -> bool {
        !matches!(name, "" | "." | "..") && !name.contains(['\\', ':', '\0'])
    }

    fn anchor(path: &Path) -> io::Result<File> {
        let mut handle = fs::open("/", DIRECTORY, Mode::empty())?;
        for part in path.iter().skip(1) {
            handle = fs::openat(&handle, part, DIRECTORY, Mode::empty())?;
        }
        Ok(handle.into())
    }

    pub(super) fn open_resolved(path: &Path) -> io::Result<File> {
        let parent = anchor(path.parent().ok_or_else(denied)?)?;
        open_regular(
            &parent,
            path.file_name().ok_or_else(denied)?,
            OFlags::RDONLY,
        )
    }

    fn open_regular(
        parent: &File,
        name: &std::ffi::OsStr,
        flags: OFlags,
    ) -> io::Result<File> {
        let info = fs::statat(parent, name, AtFlags::SYMLINK_NOFOLLOW)?;
        if FileType::from_raw_mode(info.st_mode) != FileType::RegularFile
            || info.st_nlink != 1
        {
            return Err(denied());
        }
        let file =
            File::from(fs::openat(parent, name, FILE | flags, Mode::empty())?);
        let metadata = file.metadata()?;
        if !metadata.is_file() || metadata.nlink() != 1 {
            return Err(denied());
        }
        Ok(file)
    }

    impl<'a> Directory<'a> {
        fn resolve(
            index: &'a Index,
            space: &'a Space,
            path: &str,
        ) -> io::Result<Self> {
            if !path.is_empty() && !path.split('/').all(valid) {
                return Err(ErrorKind::InvalidInput.into());
            }
            // Anchor every component, including previously resolved root ancestors.
            let handle = anchor(&space.path)?;
            let matcher = space
                .walk_builder()
                .map_err(io::Error::other)?
                .follow_links(false)
                .build_matchers()
                .pop()
                .expect("one matcher for the Space root");
            let mut directory = Self {
                handle,
                space,
                index,
                matcher,
            };
            if !directory.visible("", true)? {
                return Err(denied());
            }
            let mut prefix = String::new();
            for name in path.split('/').filter(|name| !name.is_empty()) {
                if !prefix.is_empty() {
                    prefix.push('/');
                }
                prefix.push_str(name);
                if !directory.visible(&prefix, true)? {
                    return Err(denied());
                }
                directory.exact_name(name)?;
                directory.handle = fs::openat(
                    &directory.handle,
                    name,
                    DIRECTORY,
                    Mode::empty(),
                )?
                .into();
            }
            Ok(directory)
        }

        // Case-insensitive filesystems must not allow a second spelling of
        // an excluded file or directory to bypass the matcher.
        fn exact_name(&self, name: &str) -> io::Result<()> {
            for entry in Dir::read_from(&self.handle)? {
                if entry?.file_name().to_bytes() == name.as_bytes() {
                    return Ok(());
                }
            }
            Err(ErrorKind::NotFound.into())
        }

        fn visible(&mut self, path: &str, is_dir: bool) -> io::Result<bool> {
            let relative = Path::new(path);
            let absolute = self.space.path.join(relative);
            if (!self.space.hidden && has_hidden_component(relative))
                || path.split('/').any(|p| {
                    matches!(p, ".git" | ".gitignore" | ".ignore")
                        || p.strip_prefix('.') == Some(crate::PACKAGE_NAME)
                })
                || self
                    .index
                    .data_dir
                    .as_ref()
                    .is_some_and(|data| absolute.starts_with(data))
                || self.index.spaces.iter().any(|other| {
                    other.name != self.space.name
                        && other.path.starts_with(&self.space.path)
                        && absolute.starts_with(&other.path)
                })
            {
                return Ok(false);
            }
            let (matched, error) =
                self.matcher.matched_with_errors(relative, is_dir);
            if let Some(error) = error {
                return Err(io::Error::other(error));
            }
            Ok(!matched.is_ignore())
        }

        fn parent<'p>(
            index: &'a Index,
            space: &'a Space,
            path: &'p str,
            container: bool,
        ) -> io::Result<(Self, &'p str)> {
            let (parent, name) = path.rsplit_once('/').unwrap_or(("", path));
            if path.starts_with('/') || !valid(name) {
                return Err(ErrorKind::InvalidInput.into());
            }
            let mut directory = Self::resolve(index, space, parent)?;
            if !directory.visible(path, container)? {
                return Err(denied());
            }
            Ok((directory, name))
        }

        fn regular(&self, name: &str, flags: OFlags) -> io::Result<File> {
            self.exact_name(name)?;
            open_regular(&self.handle, name.as_ref(), flags)
        }
    }

    pub(super) fn list(
        index: &Index,
        space: &Space,
        path: &str,
    ) -> io::Result<Vec<DirectoryEntry>> {
        let mut directory = Directory::resolve(index, space, path)?;
        let mut entries = Vec::new();
        for entry in Dir::read_from(&directory.handle)? {
            let entry = entry?;
            let Ok(name) = entry.file_name().to_str() else {
                continue;
            };
            if !valid(name) {
                continue;
            }
            let info = match fs::statat(
                &directory.handle,
                name,
                AtFlags::SYMLINK_NOFOLLOW,
            ) {
                Ok(info) => info,
                Err(rustix::io::Errno::NOENT) => continue,
                Err(error) => return Err(error.into()),
            };
            let is_dir = match FileType::from_raw_mode(info.st_mode) {
                FileType::Directory => true,
                FileType::RegularFile if info.st_nlink == 1 => false,
                _ => continue,
            };
            let path = if path.is_empty() {
                name.to_owned()
            } else {
                format!("{path}/{name}")
            };
            let archive = !is_dir && super::zip_name(&path);
            if directory.visible(&path, is_dir || archive)? {
                let eligible = archive && directory.visible(&path, false)?;
                entries.push(DirectoryEntry {
                    path,
                    is_dir: is_dir || archive,
                    archive: eligible,
                });
            }
        }
        entries.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(entries)
    }

    pub(super) fn open(
        index: &Index,
        space: &Space,
        path: &str,
        container: bool,
    ) -> io::Result<File> {
        let (parent, name) = Directory::parent(index, space, path, container)?;
        let info = fs::statat(&parent.handle, name, AtFlags::SYMLINK_NOFOLLOW)?;
        if FileType::from_raw_mode(info.st_mode) == FileType::Directory {
            return Err(ErrorKind::IsADirectory.into());
        }
        parent.regular(name, OFlags::RDONLY)
    }

    pub(super) fn mutate(
        index: &Index,
        space: &Space,
        path: &str,
        change: FileMutation,
    ) -> io::Result<Option<io::Error>> {
        let (mut parent, name) = Directory::parent(index, space, path, false)?;
        if super::zip_name(path) && !parent.visible(path, true)? {
            return Err(denied());
        }
        let dir = &parent.handle;
        let (bytes, flags, existing) = match change {
            FileMutation::Delete => {
                parent.regular(name, OFlags::RDONLY)?;
                fs::unlinkat(dir, name, AtFlags::empty())?;
                return Ok(None);
            }
            FileMutation::Create(bytes) => {
                (bytes, RenameFlags::NOREPLACE, None)
            }
            FileMutation::Update(bytes) => {
                let file = parent.regular(name, OFlags::WRONLY)?;
                (bytes, RenameFlags::EXCHANGE, Some(file))
            }
        };
        // Stage in the same directory. Atomic publication also enforces the
        // required existence (or absence) at the moment of the rename.
        let mut id = 0u64;
        let (temporary, mut file) = loop {
            let temporary =
                format!("{}{}:{id}", super::STAGING_PREFIX, std::process::id());
            match fs::openat(
                dir,
                &temporary,
                FILE | OFlags::CREATE | OFlags::EXCL | OFlags::WRONLY,
                Mode::RUSR | Mode::WUSR,
            ) {
                Ok(handle) => break (temporary, File::from(handle)),
                // A previous process using this PID may have left a stage behind.
                Err(rustix::io::Errno::EXIST) => id += 1,
                Err(error) => return Err(error.into()),
            }
        };
        let publish = || -> io::Result<()> {
            file.write_all(&bytes)?;
            if let Some(old) = &existing {
                let mut permissions = old.metadata()?.permissions();
                permissions.set_mode(permissions.mode() & 0o777);
                file.set_permissions(permissions)?;
            }
            file.sync_all()?;
            if let Some(old) = existing {
                let original = fs::fstat(&old)?;
                let current = fs::statat(dir, name, AtFlags::SYMLINK_NOFOLLOW)?;
                if current.st_dev != original.st_dev
                    || current.st_ino != original.st_ino
                    || current.st_nlink != 1
                {
                    return Err(denied());
                }
            }
            fs::renameat_with(dir, &temporary, dir, name, flags)?;
            Ok(())
        };
        let result = publish();
        let cleanup = if result.is_err() || flags == RenameFlags::EXCHANGE {
            fs::unlinkat(dir, &temporary, AtFlags::empty())
                .err()
                .map(io::Error::from)
        } else {
            None
        };
        result?;
        Ok(cleanup)
    }
}

#[cfg(not(any(target_os = "linux", target_vendor = "apple")))]
mod local {
    use std::fs::File;
    use std::io::{self, ErrorKind};

    use crate::indexing::{DirectoryEntry, FileMutation, Index, Space};

    pub(super) fn list(
        _: &Index,
        _: &Space,
        _: &str,
    ) -> io::Result<Vec<DirectoryEntry>> {
        Err(ErrorKind::Unsupported.into())
    }

    pub(super) fn open(
        _: &Index,
        _: &Space,
        _: &str,
        _: bool,
    ) -> io::Result<File> {
        Err(ErrorKind::Unsupported.into())
    }

    pub(super) fn mutate(
        _: &Index,
        _: &Space,
        _: &str,
        _: FileMutation,
    ) -> io::Result<Option<io::Error>> {
        Err(ErrorKind::Unsupported.into())
    }
}
