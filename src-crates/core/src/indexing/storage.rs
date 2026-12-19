//! Canonical SQLite content and recoverable lexical storage.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs::{self, File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, ensure};
#[cfg(feature = "indexing")]
use rusqlite::auto_extension::{RawAutoExtension, register_auto_extension};
use rusqlite::{
    Connection, OpenFlags, OptionalExtension, TransactionBehavior, params,
};
use tantivy::schema::{
    Field, INDEXED, IndexRecordOption, STORED, Schema, TextFieldIndexing,
    TextOptions,
};
use tantivy::tokenizer::{
    Language, LowerCaser, SimpleTokenizer, Stemmer, TextAnalyzer,
};
use tantivy::{
    Index as LexicalIndex, IndexReader, ReloadPolicy, Searcher, TantivyDocument,
};

use crate::indexing::{
    ChunkContent, DirectoryEntry, FileContent, FileSummary, SourceStatus,
    SpaceSummary, TextAnalysis,
};

// Versions describe the on-disk contract, independently of package releases.
const STORAGE_SCHEMA_VERSION: i64 = 2;
const SQLITE_DIR: &str = "sqlite";
const DATABASE_FILE: &str = "content.sqlite3";
const LEXICAL_SCHEMA_VERSION: u32 = 1;
// Publication is serialized; one worker avoids multiplying its memory budget.
const LEXICAL_WRITER_THREADS: usize = 1;
const WRITER_MEMORY_BYTES: usize = 50_000_000;
const DATABASE_BUSY_TIMEOUT: Duration = Duration::from_secs(30);
pub(super) const LEXICAL_TOKENIZER: &str = "index_text";

/// One canonical chunk, with offsets into its entry's retained text.
#[derive(Debug, Clone)]
pub(super) struct StoredChunk {
    pub(super) ordinal: u32,
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) vector: Vec<f32>,
}

/// Only the keys and fingerprints are needed to recognize unchanged files.
pub(super) struct RetainedFile {
    pub(super) output_bytes: usize,
    pub(super) status: String,
    pub(super) space: String,
    pub(super) path: String,
    pub(super) source_hash: String,
    pub(super) extraction_fingerprint: String,
    pub(super) embedding_fingerprint: String,
}

/// Retained source content and the fingerprints needed for incremental refresh.
#[derive(Debug, Clone)]
pub(super) struct StoredEntry {
    pub(super) status: String,
    pub(super) space: String,
    pub(super) path: String,
    pub(super) source_hash: String,
    pub(super) extraction_fingerprint: String,
    pub(super) embedding_fingerprint: String,
    pub(super) text: String,
    pub(super) extraction_json: String,
    pub(super) chunks: Vec<StoredChunk>,
}

/// A searchable chunk resolved from canonical content.
pub(super) struct StoredCandidate {
    pub(super) status: String,
    pub(super) id: i64,
    pub(super) start: usize,
    pub(super) space: String,
    pub(super) path: String,
    pub(super) ordinal: u32,
    pub(super) text: String,
}

impl StoredCandidate {
    fn lexical(&self) -> (i64, &str, &str) {
        (self.id, &self.path, &self.text)
    }
}

/// Fields shared by lexical publication and query construction.
#[derive(Clone, Copy)]
pub(super) struct LexicalFields {
    pub(super) chunk_id: Field,
    pub(super) path: Field,
    pub(super) body: Field,
}

fn existing_database(directory: &Path) -> Result<Option<PathBuf>> {
    let mut database = None;
    for suffix in ["", "-wal", "-shm", "-journal"] {
        let file = directory.join(format!("{DATABASE_FILE}{suffix}"));
        let metadata = match fs::symlink_metadata(&file) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                continue;
            }
            Err(error) => {
                return Err(error).with_context(|| {
                    format!("cannot inspect {}", file.display())
                });
            }
        };
        ensure!(
            metadata.is_file(),
            "expected a regular SQLite file at {}",
            file.display()
        );
        if suffix.is_empty() {
            ensure!(
                metadata.len() > 0,
                "empty index database at {}",
                file.display()
            );
            database = Some(file);
        } else {
            ensure!(
                database.is_some(),
                "orphaned SQLite sidecar at {}",
                file.display()
            );
        }
    }
    Ok(database)
}

// Select under the root lease. Never relocate a database or separate it from its WAL.
fn open_database(root: &Path, lexical: &Path) -> Result<Connection> {
    let directory = root.join(SQLITE_DIR);
    ensure!(
        !directory.is_symlink(),
        "SQLite storage must not be a symlink"
    );
    let database = match (
        existing_database(&directory)?,
        existing_database(root)?,
    ) {
        (Some(current), Some(legacy)) => anyhow::bail!(
            "ambiguous index: both {} and {} exist; stop all clients and restore one consistent store",
            current.display(),
            legacy.display()
        ),
        (Some(path), None) | (None, Some(path)) => path,
        (None, None) => {
            ensure!(
                !lexical.try_exists()?
                    || fs::read_dir(lexical)?.next().transpose()?.is_none(),
                "missing SQLite database for existing lexical storage at {}",
                lexical.display()
            );
            fs::create_dir_all(&directory)?;
            return Ok(Connection::open(directory.join(DATABASE_FILE))?);
        }
    };
    Ok(Connection::open_with_flags(
        database,
        OpenFlags::default() - OpenFlags::SQLITE_OPEN_CREATE,
    )?)
}

/// Holds an exclusive publication lease until all readers and stores close.
pub(super) struct Store {
    connection: Connection,
    lexical: LexicalIndex,
    reader: IndexReader,
    fields: LexicalFields,
    analysis: TextAnalysis,
    synchronized: bool,
    pub(super) generation: u64,
    pub(super) published: BTreeMap<String, u64>,
    pending: BTreeSet<String>,
    _lease: File,
}

impl Store {
    pub(super) fn exists(root: &Path) -> bool {
        let directory = root.join(SQLITE_DIR);
        !directory.is_symlink()
            && [&directory, root].iter().any(|dir| {
                dir.join(DATABASE_FILE)
                    .symlink_metadata()
                    .is_ok_and(|m| m.is_file())
            })
    }

    pub(super) fn open(path: &Path, analysis: TextAnalysis) -> Result<Self> {
        Self::open_with_lease(path, analysis, true)?
            .context("index publication lease was not acquired")
    }

    pub(super) fn try_open(
        path: &Path,
        analysis: TextAnalysis,
    ) -> Result<Option<Self>> {
        Self::open_with_lease(path, analysis, false)
    }

    fn open_with_lease(
        path: &Path,
        analysis: TextAnalysis,
        wait: bool,
    ) -> Result<Option<Self>> {
        std::fs::create_dir_all(path).with_context(|| {
            format!("failed to create index data directory {}", path.display())
        })?;
        let lease = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path.join("publication.lock"))?;
        if wait {
            // Blocking during publication/repair remains available to library callers.
            lease
                .lock()
                .context("failed to acquire index publication lock")?;
        } else {
            match lease.try_lock() {
                Ok(()) => {}
                Err(TryLockError::WouldBlock) => {
                    tracing::trace!("index publication lease busy");
                    return Ok(None);
                }
                Err(TryLockError::Error(error)) => {
                    return Err(error)
                        .context("failed to acquire index publication lock");
                }
            }
        }
        #[cfg(feature = "indexing")]
        register_vectors()?;
        let lexical_path = path.join("lexical");
        ensure!(
            !lexical_path.is_symlink(),
            "lexical storage must not be a symlink"
        );
        let connection = open_database(path, &lexical_path)?;
        connection.busy_timeout(DATABASE_BUSY_TIMEOUT)?;
        connection.execute_batch("PRAGMA foreign_keys=ON; PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL;")?;
        let version: i64 =
            connection
                .query_row("PRAGMA user_version", [], |row| row.get(0))?;
        ensure!(
            (0..=STORAGE_SCHEMA_VERSION).contains(&version),
            "unsupported canonical index schema version {version}"
        );
        connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS state (
                singleton INTEGER PRIMARY KEY CHECK(singleton=1),
                revision INTEGER NOT NULL
             );
             INSERT OR IGNORE INTO state VALUES(1,0);
             CREATE TABLE IF NOT EXISTS collection (
                singleton INTEGER PRIMARY KEY CHECK(singleton=1),
                identity TEXT NOT NULL
             );
             INSERT OR IGNORE INTO collection VALUES(1,hex(randomblob(16)));
             CREATE TABLE IF NOT EXISTS entries (
                space TEXT NOT NULL,
                path TEXT NOT NULL,
                source_hash TEXT NOT NULL,
                extraction_fingerprint TEXT NOT NULL,
                embedding_fingerprint TEXT NOT NULL,
                text TEXT NOT NULL,
                extraction_json TEXT NOT NULL,
                PRIMARY KEY(space,path)
             );
             CREATE TABLE IF NOT EXISTS chunks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                space TEXT NOT NULL,
                path TEXT NOT NULL,
                ordinal INTEGER NOT NULL,
                start INTEGER NOT NULL,
                end INTEGER NOT NULL,
                vector BLOB NOT NULL,
                UNIQUE(space,path,ordinal),
                FOREIGN KEY(space,path) REFERENCES entries(space,path) ON DELETE CASCADE
             );"
        )?;
        if version < STORAGE_SCHEMA_VERSION {
            connection.execute_batch(
                "BEGIN IMMEDIATE;
                ALTER TABLE entries ADD COLUMN status TEXT NOT NULL DEFAULT '';
                PRAGMA user_version=2;
                COMMIT;",
            )?;
        }
        connection.execute_batch("CREATE INDEX IF NOT EXISTS source_status ON entries(space,status) WHERE status!=''")?;
        let (schema, fields) = lexical_schema();
        let payload = lexical_payload(&connection, analysis)?;
        let (lexical, compatible) =
            match LexicalIndex::open_in_dir(&lexical_path) {
                Ok(existing)
                    if existing.schema() == schema
                        && existing.load_metas()?.payload.as_deref()
                            == Some(&payload) =>
                {
                    (existing, true)
                }
                _ => (fresh_lexical(&lexical_path, schema)?, false),
            };
        lexical
            .tokenizers()
            .register(LEXICAL_TOKENIZER, analyzer(analysis));
        // Constructing a reader also verifies that published segment files open.
        // A matching metadata payload alone cannot establish intact derived storage.
        let reader = lexical
            .reader_builder()
            .reload_policy(ReloadPolicy::Manual)
            .try_into();
        let (lexical, reader, needs_rebuild) = match reader {
            Ok(reader) => (lexical, reader, !compatible),
            Err(error) => {
                tracing::warn!(%error, "repairing unreadable lexical segments");
                drop(lexical);
                let lexical = fresh_lexical(&lexical_path, lexical_schema().0)?;
                lexical
                    .tokenizers()
                    .register(LEXICAL_TOKENIZER, analyzer(analysis));
                let reader = lexical
                    .reader_builder()
                    .reload_policy(ReloadPolicy::Manual)
                    .try_into()?;
                (lexical, reader, true)
            }
        };
        let mut store = Self {
            connection,
            lexical,
            reader,
            fields,
            analysis,
            synchronized: !needs_rebuild,
            generation: 0,
            published: BTreeMap::new(),
            pending: BTreeSet::new(),
            _lease: lease,
        };
        if needs_rebuild {
            tracing::info!("rebuilding lexical index from canonical content");
            store.publish_lexical()?;
        }
        Ok(Some(store))
    }

    pub(super) fn source_status(
        &self,
    ) -> Result<BTreeMap<String, SourceStatus>> {
        self.ensure_published()?;
        let mut values = BTreeMap::<String, SourceStatus>::new();
        let mut statement = self.connection.prepare(
            "SELECT space,status,count(*) FROM entries WHERE status!='' GROUP BY space,status"
        )?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            values.entry(row.get(0)?).or_default().record(
                row.get_ref(1)?.as_str()?,
                usize::try_from(row.get::<_, i64>(2)?)?,
            );
        }
        Ok(values)
    }

    pub(super) fn retained(
        &self,
        space: Option<&str>,
    ) -> Result<Vec<RetainedFile>> {
        let mut statement = self.connection.prepare(
            "SELECT space,path,source_hash,extraction_fingerprint,embedding_fingerprint,status,
                CASE WHEN instr(lower(path),'.zip/') AND status IN ('','stale')
                    THEN length(CAST(text AS BLOB))+length(CAST(extraction_json AS BLOB)) ELSE 0 END
             FROM entries WHERE ?1 IS NULL OR space=?1 ORDER BY space,path"
        )?;
        Ok(statement
            .query_map([space], |row| {
                Ok(RetainedFile {
                    output_bytes: row.get::<_, u32>(6)? as usize,
                    status: row.get(5)?,
                    space: row.get(0)?,
                    path: row.get(1)?,
                    source_hash: row.get(2)?,
                    extraction_fingerprint: row.get(3)?,
                    embedding_fingerprint: row.get(4)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?)
    }

    #[cfg(feature = "indexing")]
    pub(super) fn has_entries(
        &self,
        permitted: &BTreeSet<String>,
    ) -> Result<bool> {
        Ok(self.connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM entries WHERE space IN (SELECT value FROM json_each(?1)))",
            [serde_json::to_string(permitted)?], |row| row.get(0),
        )?)
    }

    #[cfg(feature = "indexing")]
    pub(super) fn needs_embeddings(
        &self,
        permitted: &BTreeSet<String>,
        fingerprint: &str,
    ) -> Result<bool> {
        Ok(self.connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM entries WHERE embedding_fingerprint != ?2 AND (space IN (SELECT value FROM json_each(?1))))",
            params![serde_json::to_string(permitted)?,fingerprint], |row|row.get(0),
        )?)
    }

    #[cfg(feature = "indexing")]
    pub(super) fn conflicting_model(
        &self,
        permitted: &BTreeSet<String>,
        fingerprint: &str,
    ) -> Result<bool> {
        Ok(self.connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM entries WHERE embedding_fingerprint NOT IN (?2,?3)
             AND space IN (SELECT value FROM json_each(?1)))",
            params![serde_json::to_string(permitted)?, fingerprint, crate::indexing::KEYWORD_FINGERPRINT],
            |row| row.get(0),
        )?)
    }

    #[cfg(feature = "indexing")]
    pub(super) fn outdated(
        &self,
        permitted: &BTreeSet<String>,
        fingerprint: &str,
    ) -> Result<Vec<StoredEntry>> {
        let mut statement = self.connection.prepare("SELECT space,path,source_hash,extraction_fingerprint,embedding_fingerprint,text,extraction_json,status FROM entries WHERE embedding_fingerprint!=?2 AND (space IN (SELECT value FROM json_each(?1))) ORDER BY space,path")?;
        Ok(statement
            .query_map(
                params![serde_json::to_string(permitted)?, fingerprint],
                read_entry,
            )?
            .collect::<rusqlite::Result<_>>()?)
    }

    pub(super) fn verify_source_policy(
        &self,
        name: &str,
        policy: &str,
    ) -> Result<()> {
        let mismatch: bool = self.connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM entries WHERE space=?1 AND instr(extraction_fingerprint,?2) != 1)",
            params![name, format!("{policy}:")], |row| row.get(0))?;
        ensure!(
            !mismatch,
            "unverified retained sources for Space {name}, refresh locally with the current roots and filters before sharing"
        );
        Ok(())
    }

    pub(super) fn ensure_published(&self) -> Result<()> {
        ensure!(
            self.synchronized,
            "lexical index requires repair before use"
        );
        Ok(())
    }

    pub(super) fn space_summary(&self, name: &str) -> Result<SpaceSummary> {
        self.ensure_published()?;
        Ok(self.connection.query_row(
            "SELECT (SELECT count(*) FROM entries WHERE space=?1),
                    (SELECT count(*) FROM chunks WHERE space=?1)",
            [name],
            |row| {
                Ok(SpaceSummary {
                    name: name.to_owned(),
                    files: row.get(0)?,
                    chunks: row.get(1)?,
                })
            },
        )?)
    }

    pub(super) fn indexed_directory(
        &self,
        space: &str,
        path: &str,
    ) -> Result<Vec<DirectoryEntry>> {
        self.ensure_published()?;
        // With binary collation, every "folder/" key sorts before "folder0".
        // Bind literal bounds so %, _ and glob characters stay ordinary names.
        let (lower, upper) = if path.is_empty() {
            (String::new(), None)
        } else {
            (format!("{path}/"), Some(format!("{path}0")))
        };
        let mut statement = self.connection.prepare(
            "WITH children AS (
                SELECT path,status, instr(substr(path,length(?2)+1),'/') AS slash
                FROM entries WHERE space=?1 AND path>=?2 AND (?3 IS NULL OR path<?3)
             )
             SELECT CASE WHEN slash=0 THEN path ELSE substr(path,1,length(?2)+slash-1) END,
                    max(slash!=0 OR status='archive'),max(slash=0 AND status='archive')
                    FROM children GROUP BY 1 ORDER BY 1"
        )?;
        Ok(statement
            .query_map(params![space, lower, upper], |row| {
                Ok(DirectoryEntry {
                    path: row.get(0)?,
                    is_dir: row.get(1)?,
                    archive: row.get(2)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?)
    }

    pub(super) fn files(
        &self,
        space: &str,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<FileSummary>> {
        self.ensure_published()?;
        let mut statement = self.connection.prepare(
            "SELECT e.path, octet_length(e.text),
                    (SELECT count(*) FROM chunks c WHERE c.space=e.space AND c.path=e.path),e.status
             FROM entries e WHERE e.space=?1 ORDER BY e.path LIMIT ?2 OFFSET ?3",
        )?;
        let rows =
            statement.query_map(params![space, limit, offset], |row| {
                Ok(FileSummary {
                    status: row.get(3)?,
                    space: space.to_owned(),
                    path: row.get(0)?,
                    bytes: row.get(1)?,
                    chunks: row.get(2)?,
                })
            })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub(super) fn file(
        &self,
        space: &str,
        path: &str,
    ) -> Result<Option<FileContent>> {
        self.ensure_published()?;
        Ok(self
            .connection
            .query_row(
                "SELECT text,status FROM entries WHERE space=?1 AND path=?2",
                params![space, path],
                |row| {
                    Ok(FileContent {
                        status: row.get(1)?,
                        space: space.to_owned(),
                        path: path.to_owned(),
                        text: row.get(0)?,
                    })
                },
            )
            .optional()?)
    }

    pub(super) fn file_chunks(
        &self,
        space: &str,
        path: &str,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<ChunkContent>> {
        let Some(file) = self.file(space, path)? else {
            return Ok(Vec::new());
        };
        let mut statement = self.connection.prepare(
            "SELECT ordinal, start, end FROM chunks WHERE space=?1 AND path=?2
             ORDER BY ordinal LIMIT ?3 OFFSET ?4",
        )?;
        let rows = statement
            .query_map(params![space, path, limit, offset], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })?;
        rows.map(|row| {
            let (ordinal, start, end) = row?;
            Ok(ChunkContent {
                ordinal,
                text: chunk_text(&file.text, start, end)?,
            })
        })
        .collect()
    }

    pub(super) fn commit(
        &mut self,
        upserts: &[StoredEntry],
        deletions: &[(String, String)],
    ) -> Result<()> {
        self.commit_scan(upserts, deletions, &[])
    }

    pub(super) fn commit_scan(
        &mut self,
        upserts: &[StoredEntry],
        deletions: &[(String, String)],
        stale: &[(String, String)],
    ) -> Result<()> {
        if upserts.is_empty() && deletions.is_empty() && stale.is_empty() {
            ensure!(
                self.synchronized,
                "lexical index requires repair before use"
            );
            return Ok(());
        }
        for entry in upserts {
            validate_entry(entry)?;
        }
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        for (space, path) in stale {
            transaction.execute("UPDATE entries SET status='stale' WHERE space=?1 AND path=?2 AND status!='failed'",params![space,path])?;
        }
        let mut replaced = false;
        let mut added = Vec::new();
        {
            let mut delete = transaction
                .prepare("DELETE FROM entries WHERE space=?1 AND path=?2")?;
            let changed =
                upserts.iter().map(|entry| (&entry.space, &entry.path));
            for (space, path) in deletions
                .iter()
                .map(|(space, path)| (space, path))
                .chain(changed)
            {
                replaced |= delete.execute(params![space, path])? != 0;
            }
        }
        for entry in upserts {
            transaction.execute(
                "INSERT INTO entries(space,path,source_hash,extraction_fingerprint,embedding_fingerprint,text,extraction_json,status) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
                params![entry.space,entry.path,entry.source_hash,entry.extraction_fingerprint,entry.embedding_fingerprint,entry.text,entry.extraction_json,entry.status]
            )?;
            for chunk in &entry.chunks {
                let start = i64::try_from(chunk.start)
                    .context("chunk start exceeds SQLite integer capacity")?;
                let end = i64::try_from(chunk.end)
                    .context("chunk end exceeds SQLite integer capacity")?;
                transaction.execute(
                    "INSERT INTO chunks(space,path,ordinal,start,end,vector) VALUES(?1,?2,?3,?4,?5,?6)",
                    params![entry.space,entry.path,chunk.ordinal,start,end,encode_vector(&chunk.vector)]
                )?;
                added.push((
                    transaction.last_insert_rowid(),
                    entry.path.as_str(),
                    &entry.text[chunk.start..chunk.end],
                ));
            }
        }
        transaction.execute(
            "UPDATE state SET revision=revision+1 WHERE singleton=1",
            [],
        )?;
        transaction.commit()?;
        self.generation += 1;
        // If derived publication fails, canonical content remains committed and
        // reopening repairs it; no search is exposed through this stale Store.
        for space in deletions
            .iter()
            .chain(stale)
            .map(|(space, _)| space)
            .chain(upserts.iter().map(|e| &e.space))
        {
            if !self.pending.contains(space) {
                self.pending.insert(space.clone());
            }
        }
        // Deleted postings still affect Tantivy BM25 statistics. Append new
        // chunks directly, rebuild on replacements or after publication failure.
        let incremental = self.synchronized && !replaced;
        self.synchronized = false;
        if !incremental {
            return self.publish_lexical();
        }
        self.write_lexical(&self.lexical, false, added)?;
        self.finish_publication()
    }

    fn publish_lexical(&mut self) -> Result<()> {
        let chunks = self.canonical_chunks(None)?;
        self.write_lexical(
            &self.lexical,
            true,
            chunks.iter().map(StoredCandidate::lexical),
        )?;
        self.finish_publication()
    }

    fn finish_publication(&mut self) -> Result<()> {
        self.reader.reload()?;
        for space in std::mem::take(&mut self.pending) {
            *self.published.entry(space).or_default() += 1;
        }
        self.synchronized = true;
        Ok(())
    }

    pub(super) fn scoped_searcher<'a>(
        &self,
        chunks: impl IntoIterator<Item = &'a StoredCandidate>,
    ) -> Result<Searcher> {
        let index = LexicalIndex::create_in_ram(self.lexical.schema());
        index
            .tokenizers()
            .register(LEXICAL_TOKENIZER, self.lexical_tokenizer()?);
        self.write_lexical(
            &index,
            true,
            chunks.into_iter().map(StoredCandidate::lexical),
        )?;
        Ok(index
            .reader_builder()
            .reload_policy(ReloadPolicy::Manual)
            .try_into()?
            .searcher())
    }

    fn write_lexical<'a>(
        &self,
        index: &LexicalIndex,
        reset: bool,
        chunks: impl IntoIterator<Item = (i64, &'a str, &'a str)>,
    ) -> Result<()> {
        let mut writer = index.writer_with_num_threads::<TantivyDocument>(
            LEXICAL_WRITER_THREADS,
            WRITER_MEMORY_BYTES,
        )?;
        if reset {
            writer.delete_all_documents()?;
        }
        for (id, path, text) in chunks {
            let mut document = TantivyDocument::new();
            document.add_u64(
                self.fields.chunk_id,
                u64::try_from(id)
                    .context("invalid canonical chunk identity")?,
            );
            document.add_text(self.fields.path, path);
            document.add_text(self.fields.body, text);
            writer.add_document(document)?;
        }
        let payload = lexical_payload(&self.connection, self.analysis)?;
        let mut prepared = writer.prepare_commit()?;
        prepared.set_payload(&payload);
        prepared.commit()?;
        writer.wait_merging_threads()?;
        Ok(())
    }

    pub(super) fn repair_if_needed(&mut self) -> Result<()> {
        if self.synchronized {
            return Ok(());
        }
        tracing::info!(
            "repairing lexical storage after incomplete publication"
        );
        self.publish_lexical()
    }

    pub(super) fn chunks(
        &self,
        permitted: Option<&BTreeSet<String>>,
    ) -> Result<Vec<StoredCandidate>> {
        ensure!(
            self.synchronized,
            "lexical index requires repair before search"
        );
        self.canonical_chunks(permitted)
    }

    fn canonical_chunks(
        &self,
        permitted: Option<&BTreeSet<String>>,
    ) -> Result<Vec<StoredCandidate>> {
        let mut statement = self.connection.prepare("SELECT c.id,c.space,c.path,c.ordinal,c.start,c.end,e.text,e.status FROM chunks c JOIN entries e USING(space,path) WHERE ?1 IS NULL OR c.space IN (SELECT value FROM json_each(?1)) ORDER BY c.space,c.path,c.ordinal")?;
        let mut rows = statement
            .query([permitted.map(serde_json::to_string).transpose()?])?;
        let mut chunks = Vec::new();
        while let Some(row) = rows.next()? {
            let start = row.get(4)?;
            let text = row.get_ref(6)?.as_str()?;
            chunks.push(StoredCandidate {
                status: row.get(7)?,
                id: row.get(0)?,
                start: decode_offset(start)?,
                space: row.get(1)?,
                path: row.get(2)?,
                ordinal: row.get(3)?,
                text: chunk_text(text, start, row.get(5)?)?,
            });
        }
        Ok(chunks)
    }

    #[cfg(not(feature = "indexing"))]
    pub(super) fn has_embeddings(&self) -> Result<bool> {
        Ok(self.connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM entries WHERE embedding_fingerprint != ?1)",
            [crate::indexing::KEYWORD_FINGERPRINT],
            |row| row.get(0),
        )?)
    }

    #[cfg(feature = "indexing")]
    pub(super) fn vector_candidates(
        &self,
        query: &[f32],
        eligible_ids: &[i64],
        limit: usize,
    ) -> Result<Vec<(i64, f32)>> {
        ensure!(
            self.synchronized,
            "lexical index requires repair before search"
        );
        validate_vector(query)?;
        if eligible_ids.is_empty() || limit == 0 {
            return Ok(Vec::new());
        }
        let query = encode_vector(query);
        let mut statement = self.connection.prepare("SELECT id,vec_distance_cosine(vector,?1) AS distance FROM chunks WHERE id IN (SELECT value FROM json_each(?2)) ORDER BY distance,space,path,ordinal")?;
        let rows = statement.query_map(
            params![query, serde_json::to_string(eligible_ids)?],
            |row| Ok((row.get::<_, i64>(0)?, row.get::<_, f32>(1)?)),
        )?;
        let mut matches = Vec::new();
        for row in rows {
            let (id, distance) = row?;
            ensure!(
                distance.is_finite(),
                "vector search returned a non-finite distance"
            );
            matches.push((id, distance));
            if matches.len() == limit {
                break;
            }
        }
        Ok(matches)
    }

    pub(super) fn lexical_fields(&self) -> LexicalFields {
        self.fields
    }

    pub(super) fn lexical_searcher(&self) -> Searcher {
        self.reader.searcher()
    }

    pub(super) fn lexical_tokenizer(&self) -> Result<TextAnalyzer> {
        self.lexical
            .tokenizers()
            .get(LEXICAL_TOKENIZER)
            .context("index text analyzer is unavailable")
    }
}

fn chunk_text(text: &str, start: i64, end: i64) -> Result<String> {
    Ok(text
        .get(decode_offset(start)?..decode_offset(end)?)
        .context("stored chunk has invalid canonical text offsets")?
        .to_owned())
}

fn decode_offset(offset: i64) -> Result<usize> {
    usize::try_from(offset).context(
        "stored chunk offset is negative or exceeds addressable memory",
    )
}

#[cfg(feature = "indexing")]
fn read_entry(row: &rusqlite::Row<'_>) -> rusqlite::Result<StoredEntry> {
    Ok(StoredEntry {
        status: row.get(7)?,
        space: row.get(0)?,
        path: row.get(1)?,
        source_hash: row.get(2)?,
        extraction_fingerprint: row.get(3)?,
        embedding_fingerprint: row.get(4)?,
        text: row.get(5)?,
        extraction_json: row.get(6)?,
        chunks: Vec::new(),
    })
}

fn lexical_payload(
    connection: &Connection,
    analysis: TextAnalysis,
) -> Result<String> {
    let (identity, revision): (String, i64) = connection.query_row(
        "SELECT identity, revision FROM collection JOIN state USING(singleton)",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    Ok(format!(
        "{LEXICAL_SCHEMA_VERSION}:{identity}:{revision}:{analysis:?}"
    ))
}

// Preserve damaged segments for inspection. A configured path alone never
// gives us permission to delete a directory or take over unrelated files.
fn fresh_lexical(path: &Path, schema: Schema) -> Result<LexicalIndex> {
    if path.try_exists()? && fs::read_dir(path)?.next().transpose()?.is_some() {
        ensure!(
            path.join(".managed.json").is_file(),
            "unrecognized lexical directory at {}; move it aside or choose another data_dir",
            path.display()
        );
        let mut number = 0_u64;
        loop {
            let backup =
                path.with_file_name(format!("lexical.recovery-{number}"));
            if !backup.try_exists()? && !backup.is_symlink() {
                fs::rename(path, &backup)?;
                tracing::warn!(path = %backup.display(), "preserved incompatible lexical storage");
                break;
            }
            number += 1;
        }
    }
    fs::create_dir_all(path)?;
    Ok(LexicalIndex::create_in_dir(path, schema)?)
}

fn lexical_schema() -> (Schema, LexicalFields) {
    let mut schema = Schema::builder();
    let chunk_id = schema.add_u64_field("chunk_id", INDEXED | STORED);
    let text = TextOptions::default().set_indexing_options(
        TextFieldIndexing::default()
            .set_tokenizer(LEXICAL_TOKENIZER)
            .set_index_option(IndexRecordOption::WithFreqsAndPositions),
    );
    let path = schema.add_text_field("path", text.clone());
    let body = schema.add_text_field("body", text);
    (
        schema.build(),
        LexicalFields {
            chunk_id,
            path,
            body,
        },
    )
}

fn analyzer(analysis: TextAnalysis) -> TextAnalyzer {
    let analyzer =
        TextAnalyzer::builder(SimpleTokenizer::default()).filter(LowerCaser);
    match analysis {
        TextAnalysis::Unicode => analyzer.build(),
        TextAnalysis::English => {
            analyzer.filter(Stemmer::new(Language::English)).build()
        }
    }
}

#[cfg(feature = "indexing")]
fn register_vectors() -> Result<()> {
    // sqlite-vec's official Rust binding erases its C initializer signature.
    // The statically linked entrypoint has SQLite's documented auto-extension ABI.
    let initializer = unsafe {
        std::mem::transmute::<unsafe extern "C" fn(), RawAutoExtension>(
            sqlite_vec::sqlite3_vec_init,
        )
    };
    // The extension only registers functions; it never closes the connection or
    // changes SQLite's extension list during initialization.
    unsafe { register_auto_extension(initializer) }
        .context("failed to register embedded vector search")
}

fn validate_entry(entry: &StoredEntry) -> Result<()> {
    let mut ordinals = HashSet::new();
    for chunk in &entry.chunks {
        ensure!(
            chunk.start <= chunk.end
                && entry.text.get(chunk.start..chunk.end).is_some(),
            "chunk offsets must address canonical text"
        );
        ensure!(ordinals.insert(chunk.ordinal), "duplicate chunk ordinal");
        if entry.embedding_fingerprint == crate::indexing::KEYWORD_FINGERPRINT {
            // A zero-length blob encodes absence and is never passed to sqlite-vec.
            ensure!(
                chunk.vector.is_empty(),
                "unexpected vector for keyword-only content"
            );
        } else {
            validate_vector(&chunk.vector)?;
        }
    }
    Ok(())
}

fn validate_vector(vector: &[f32]) -> Result<()> {
    ensure!(!vector.is_empty(), "embedding vector must not be empty");
    ensure!(
        vector.iter().all(|value| value.is_finite()),
        "embedding vector contains non-finite values"
    );
    ensure!(
        vector.iter().any(|value| *value != 0.0),
        "embedding vector must have a nonzero norm"
    );
    Ok(())
}

fn encode_vector(vector: &[f32]) -> Vec<u8> {
    vector
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}
