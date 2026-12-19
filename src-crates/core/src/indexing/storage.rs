//! Canonical SQLite content and recoverable lexical storage.

use std::collections::HashSet;
use std::fs::{File, OpenOptions, TryLockError};
use std::mem::size_of;
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use rusqlite::auto_extension::{RawAutoExtension, register_auto_extension};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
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
    ChunkContent, FileContent, FileSummary, SpaceSummary, TextAnalysis,
};

// Versions describe the on-disk contract, independently of package releases.
const STORAGE_SCHEMA_VERSION: i64 = 1;
pub(super) const DATABASE_FILE: &str = "content.sqlite3";
const LEXICAL_SCHEMA_VERSION: u32 = 1;
// Publication is serialized; one worker avoids multiplying its memory budget.
const LEXICAL_WRITER_THREADS: usize = 1;
const WRITER_MEMORY_BYTES: usize = 50_000_000;
const DATABASE_BUSY_TIMEOUT: Duration = Duration::from_secs(30);
const VECTOR_COMPONENT_BYTES: usize = size_of::<f32>();
pub(super) const LEXICAL_TOKENIZER: &str = "index_text";

/// One canonical chunk, with offsets into its entry's retained text.
#[derive(Debug, Clone)]
pub(super) struct StoredChunk {
    pub(super) ordinal: u32,
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) vector: Vec<f32>,
}

/// Retained source content and the fingerprints needed for incremental refresh.
#[derive(Debug, Clone)]
pub(super) struct StoredEntry {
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
    pub(super) id: i64,
    pub(super) space: String,
    pub(super) path: String,
    pub(super) ordinal: u32,
    pub(super) text: String,
}

/// Fields shared by lexical publication and query construction.
#[derive(Clone, Copy)]
pub(super) struct LexicalFields {
    pub(super) chunk_id: Field,
    pub(super) path: Field,
    pub(super) body: Field,
}

/// Holds an exclusive publication lease until all readers and stores close.
pub(super) struct Store {
    connection: Connection,
    lexical: LexicalIndex,
    reader: IndexReader,
    fields: LexicalFields,
    analysis: TextAnalysis,
    synchronized: bool,
    _lease: File,
}

impl Store {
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
                Err(TryLockError::WouldBlock) => return Ok(None),
                Err(TryLockError::Error(error)) => {
                    return Err(error)
                        .context("failed to acquire index publication lock");
                }
            }
        }
        register_vectors()?;
        let connection = Connection::open(path.join(DATABASE_FILE))?;
        connection.busy_timeout(DATABASE_BUSY_TIMEOUT)?;
        connection.execute_batch("PRAGMA foreign_keys=ON; PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL;")?;
        let version: i64 =
            connection
                .query_row("PRAGMA user_version", [], |row| row.get(0))?;
        ensure!(
            version == 0 || version == STORAGE_SCHEMA_VERSION,
            "unsupported canonical index schema version {version}"
        );
        connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS state (
                singleton INTEGER PRIMARY KEY CHECK(singleton=1),
                revision INTEGER NOT NULL
             );
             INSERT OR IGNORE INTO state VALUES(1,0);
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
        connection.pragma_update(
            None,
            "user_version",
            STORAGE_SCHEMA_VERSION,
        )?;
        let (schema, fields) = lexical_schema();
        let lexical_path = path.join("lexical");
        let payload =
            lexical_payload(canonical_revision(&connection)?, analysis);
        let existing = LexicalIndex::open_in_dir(&lexical_path);
        let compatible = existing.as_ref().is_ok_and(|index| {
            index.schema() == schema
                && index.load_metas().is_ok_and(|meta| {
                    meta.payload.as_deref() == Some(payload.as_str())
                })
        });
        let lexical = if compatible {
            existing?
        } else {
            tracing::info!("rebuilding lexical index from canonical content");
            drop(existing);
            if lexical_path.exists() {
                std::fs::remove_dir_all(&lexical_path)?;
            }
            std::fs::create_dir_all(&lexical_path)?;
            LexicalIndex::create_in_dir(&lexical_path, schema)?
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
                std::fs::remove_dir_all(&lexical_path)?;
                std::fs::create_dir_all(&lexical_path)?;
                let lexical = LexicalIndex::create_in_dir(
                    &lexical_path,
                    lexical_schema().0,
                )?;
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
            _lease: lease,
        };
        if needs_rebuild {
            store.publish_lexical()?;
        }
        Ok(Some(store))
    }

    pub(super) fn entries(&self) -> Result<Vec<StoredEntry>> {
        let mut statement = self.connection.prepare("SELECT space,path,source_hash,extraction_fingerprint,embedding_fingerprint,text,extraction_json FROM entries ORDER BY space,path")?;
        let entries = statement
            .query_map([], read_entry)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        entries
            .into_iter()
            .map(|mut entry| {
                entry.chunks = self.entry_chunks(&entry.space, &entry.path)?;
                Ok(entry)
            })
            .collect()
    }

    pub(super) fn space_summary(&self, name: &str) -> Result<SpaceSummary> {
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

    pub(super) fn files(
        &self,
        space: &str,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<FileSummary>> {
        let mut statement = self.connection.prepare(
            "SELECT e.path, octet_length(e.text),
                    (SELECT count(*) FROM chunks c WHERE c.space=e.space AND c.path=e.path)
             FROM entries e WHERE e.space=?1 ORDER BY e.path LIMIT ?2 OFFSET ?3",
        )?;
        let rows =
            statement.query_map(params![space, limit, offset], |row| {
                Ok(FileSummary {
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
        Ok(self
            .connection
            .query_row(
                "SELECT text FROM entries WHERE space=?1 AND path=?2",
                params![space, path],
                |row| {
                    Ok(FileContent {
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

    fn entry_chunks(
        &self,
        space: &str,
        path: &str,
    ) -> Result<Vec<StoredChunk>> {
        let mut statement = self.connection.prepare("SELECT ordinal,start,end,vector FROM chunks WHERE space=?1 AND path=?2 ORDER BY ordinal")?;
        let rows = statement.query_map(params![space, path], |row| {
            Ok((
                row.get::<_, u32>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, Vec<u8>>(3)?,
            ))
        })?;
        rows.map(|row| {
            let (ordinal, start, end, bytes) = row?;
            Ok(StoredChunk {
                ordinal,
                start: decode_offset(start)?,
                end: decode_offset(end)?,
                vector: decode_vector(&bytes)?,
            })
        })
        .collect()
    }

    pub(super) fn commit(
        &mut self,
        upserts: &[StoredEntry],
        deletions: &[(String, String)],
    ) -> Result<()> {
        if upserts.is_empty() && deletions.is_empty() {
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
        for (space, path) in deletions {
            transaction.execute(
                "DELETE FROM entries WHERE space=?1 AND path=?2",
                params![space, path],
            )?;
        }
        for entry in upserts {
            transaction.execute(
                "DELETE FROM entries WHERE space=?1 AND path=?2",
                params![entry.space, entry.path],
            )?;
            transaction.execute(
                "INSERT INTO entries(space,path,source_hash,extraction_fingerprint,embedding_fingerprint,text,extraction_json) VALUES(?1,?2,?3,?4,?5,?6,?7)",
                params![entry.space,entry.path,entry.source_hash,entry.extraction_fingerprint,entry.embedding_fingerprint,entry.text,entry.extraction_json]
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
            }
        }
        transaction.execute(
            "UPDATE state SET revision=revision+1 WHERE singleton=1",
            [],
        )?;
        transaction.commit()?;
        // If derived publication fails, canonical content remains committed and
        // reopening repairs it; no search is exposed through this stale Store.
        self.synchronized = false;
        self.publish_lexical()
    }

    fn publish_lexical(&mut self) -> Result<()> {
        let chunks = self.canonical_chunks()?;
        let mut writer =
            self.lexical.writer_with_num_threads::<TantivyDocument>(
                LEXICAL_WRITER_THREADS,
                WRITER_MEMORY_BYTES,
            )?;
        writer.delete_all_documents()?;
        for chunk in chunks {
            let mut document = TantivyDocument::new();
            document.add_u64(
                self.fields.chunk_id,
                u64::try_from(chunk.id)
                    .context("invalid canonical chunk identity")?,
            );
            document.add_text(self.fields.path, &chunk.path);
            document.add_text(self.fields.body, &chunk.text);
            writer.add_document(document)?;
        }
        let payload = lexical_payload(
            canonical_revision(&self.connection)?,
            self.analysis,
        );
        let mut prepared = writer.prepare_commit()?;
        prepared.set_payload(&payload);
        prepared.commit()?;
        writer.wait_merging_threads()?;
        self.reader.reload()?;
        self.synchronized = true;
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

    pub(super) fn chunks(&self) -> Result<Vec<StoredCandidate>> {
        ensure!(
            self.synchronized,
            "lexical index requires repair before search"
        );
        self.canonical_chunks()
    }

    fn canonical_chunks(&self) -> Result<Vec<StoredCandidate>> {
        let mut statement = self.connection.prepare("SELECT c.id,c.space,c.path,c.ordinal,c.start,c.end,e.text FROM chunks c JOIN entries e USING(space,path) ORDER BY c.space,c.path,c.ordinal")?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, u32>(3)?,
                row.get::<_, i64>(4)?,
                row.get::<_, i64>(5)?,
                row.get::<_, String>(6)?,
            ))
        })?;
        rows.map(|row| {
            let (id, space, path, ordinal, start, end, text) = row?;
            let text = chunk_text(&text, start, end)?;
            Ok(StoredCandidate {
                id,
                space,
                path,
                ordinal,
                text,
            })
        })
        .collect()
    }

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
        let eligible = eligible_ids.iter().copied().collect::<HashSet<_>>();
        let query = encode_vector(query);
        let mut statement = self.connection.prepare("SELECT id,vec_distance_cosine(vector,?1) AS distance FROM chunks ORDER BY distance,space,path,ordinal")?;
        let rows = statement.query_map([query], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, f32>(1)?))
        })?;
        let mut matches = Vec::new();
        for row in rows {
            let (id, distance) = row?;
            ensure!(
                distance.is_finite(),
                "vector search returned a non-finite distance"
            );
            if !eligible.contains(&id) {
                continue;
            }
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

fn read_entry(row: &rusqlite::Row<'_>) -> rusqlite::Result<StoredEntry> {
    Ok(StoredEntry {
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

fn canonical_revision(connection: &Connection) -> Result<i64> {
    Ok(connection.query_row(
        "SELECT revision FROM state WHERE singleton=1",
        [],
        |row| row.get(0),
    )?)
}

fn lexical_payload(revision: i64, analysis: TextAnalysis) -> String {
    format!("{LEXICAL_SCHEMA_VERSION}:{revision}:{analysis:?}")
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
        validate_vector(&chunk.vector)?;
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

fn decode_vector(bytes: &[u8]) -> Result<Vec<f32>> {
    ensure!(
        bytes.len().is_multiple_of(VECTOR_COMPONENT_BYTES),
        "stored embedding has an invalid byte length"
    );
    let vector = bytes
        .chunks_exact(VECTOR_COMPONENT_BYTES)
        .map(|component| {
            let mut bytes = [0; VECTOR_COMPONENT_BYTES];
            bytes.copy_from_slice(component);
            f32::from_le_bytes(bytes)
        })
        .collect::<Vec<_>>();
    validate_vector(&vector)?;
    Ok(vector)
}
