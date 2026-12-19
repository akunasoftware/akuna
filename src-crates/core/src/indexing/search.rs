//! Keyword, similarity and hybrid retrieval over retained chunks.

use std::collections::{BTreeMap, BTreeSet};
#[cfg(feature = "indexing")]
use std::ops::Range;
#[cfg(feature = "indexing")]
use std::sync::Arc;
use std::time::Instant;

use anyhow::{Context, ensure};
use globset::{GlobBuilder, GlobMatcher};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use tantivy::collector::TopDocs;
use tantivy::query::{
    BooleanQuery, BoostQuery, FuzzyTermQuery, Occur, Query, RegexQuery,
    TermQuery, TermSetQuery,
};
use tantivy::schema::{IndexRecordOption, Value};
use tantivy::tokenizer::{TextAnalyzer, TokenStream};
use tantivy::{TantivyDocument, Term};

#[cfg(feature = "indexing")]
use crate::embedding::{DEFAULT_BATCH_SIZE, TextEmbedder};
use crate::embedding_model::EmbeddingModel;
#[cfg(feature = "indexing")]
use crate::indexing::refresh::{OBSERVING, RefreshProgress, multi_threaded};
use crate::indexing::storage::{Store, StoredCandidate, StoredChunk};
use crate::indexing::{
    IndexEmbedding, Indexer, Result, invalid_request, operation,
};
#[cfg(feature = "indexing")]
use crate::ml::chunking::QueryTooLong;
#[cfg(feature = "indexing")]
use crate::reranking::{TextReranker, TextRerankerOptions};

// Retrieval budgets are starting quality/latency defaults, not score thresholds.
#[cfg(feature = "indexing")]
const CANDIDATES_PER_RETRIEVER: usize = 50;
const DEFAULT_RESULT_LIMIT: usize = 20;
const PREVIEW_CHARACTERS: usize = 400;
const MIN_PREFIX_CHARACTERS: usize = 2;
const MIN_FUZZY_CHARACTERS: usize = 5;
const TYPO_DISTANCE: u8 = 1;
const EXACT_MATCH_BOOST: f32 = 4.0;
const PREFIX_MATCH_BOOST: f32 = 1.0;
const TYPO_MATCH_BOOST: f32 = 0.5;
const FILENAME_MATCH_BOOST: f32 = 2.0;
const BODY_MATCH_BOOST: f32 = 1.0;
// Keep filenames visible to the reranker without allowing a long path to
// dominate its document input. Complete source identity remains in the hit.
#[cfg(feature = "indexing")]
const RERANK_PATH_CHARACTERS: usize = 128;

/// How to retrieve and score matching chunks.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum SearchMode {
    /// Match indexed names and text without loading inference models.
    Keyword,
    /// Rank by cosine similarity to the query embedding.
    Similarity,
    /// Rerank the combined keyword and similarity candidates.
    Hybrid,
}

/// Retrieval method, filters and result count for a search of retained content.
#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct SearchOptions {
    /// Defaults to hybrid with embeddings and keyword otherwise.
    pub mode: Option<SearchMode>,
    /// Search only the named Space when provided.
    pub space: Option<String>,
    /// Case-insensitive glob over the complete Space-relative path.
    pub path: Option<String>,
    /// Number of ranked files to skip after grouping matching chunks.
    pub offset: usize,
    /// Maximum number of file hits; the default is twenty.
    pub limit: Option<usize>,
}

/// One matching file, scored by its best evaluated chunk.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
pub struct SearchHit {
    /// Omitted for extracted text, otherwise archive, stale, failed or a name-only reason.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub status: String,
    /// Name of the owning Space.
    pub space: String,
    /// Space-relative source path, using `/` separators.
    pub path: String,
    /// Mode-specific score. Higher ranks first within this search.
    pub score: f32,
    /// Zero-based position of the best chunk within this file.
    pub ordinal: u32,
    /// Verbatim excerpt from the best chunk, up to 400 characters around a match.
    pub preview: String,
    /// UTF-8 byte offset of the excerpt in retained text.
    #[serde(default)]
    pub preview_start: usize,
}

/// Wall time and output count for one stage, or why it did not run.
#[derive(Debug, Clone, Copy, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum SearchStage {
    /// Completed work, including any first-use model load.
    Measured {
        /// Duration in milliseconds.
        elapsed_ms: f64,
        /// Output chunks, or files for the final stage.
        count: usize,
    },
    /// No work was performed.
    Skipped {
        /// Reason for skipping the stage.
        reason: &'static str,
    },
}

impl SearchStage {
    fn finish(start: &mut Instant, count: usize) -> Self {
        let end = Instant::now();
        let elapsed_ms = end.duration_since(*start).as_secs_f64() * 1000.0;
        *start = end;
        Self::Measured { elapsed_ms, count }
    }
}

/// Measurements from the same execution that produced the ranked hits.
#[derive(Debug, Serialize, JsonSchema)]
pub struct SearchStats {
    /// Effective retrieval method.
    pub mode: SearchMode,
    /// Resolved checkpoint when vector retrieval is selected.
    pub embedding_model: Option<EmbeddingModel>,
    /// End-to-end core search time, excluding transport and queueing.
    pub elapsed_ms: f64,
    /// Validation, repair, embedding maintenance and eligible chunk selection.
    pub prepare: SearchStage,
    /// Matching lexical candidates.
    pub lexical: SearchStage,
    /// Query embedding and unique vector candidates.
    pub semantic: SearchStage,
    /// Candidate union and reranking.
    pub rerank: SearchStage,
    /// File grouping, ranking, limit and excerpt generation.
    pub files: SearchStage,
    /// Distinct ranked files before paging, within this method's candidates.
    pub ranked_files: usize,
    /// More ranked files follow the returned page.
    pub has_more: bool,
}

struct SearchFilter<'a> {
    space: Option<&'a str>,
    path: Option<GlobMatcher>,
}

impl<'a> SearchFilter<'a> {
    fn new(query: &str, options: &'a SearchOptions) -> anyhow::Result<Self> {
        ensure!(!query.trim().is_empty(), "search query must not be empty");
        ensure!(
            options.limit.unwrap_or(DEFAULT_RESULT_LIMIT) > 0,
            "search result limit must be greater than zero"
        );
        let path = options
            .path
            .as_ref()
            .map(|pattern| {
                GlobBuilder::new(pattern)
                    .case_insensitive(true)
                    .literal_separator(true)
                    .build()
                    .map(|glob| glob.compile_matcher())
                    .with_context(|| {
                        format!("invalid search path glob {pattern:?}")
                    })
            })
            .transpose()?;
        Ok(Self {
            space: options.space.as_deref(),
            path,
        })
    }

    fn matches(&self, candidate: &StoredCandidate) -> bool {
        self.space.is_none_or(|space| candidate.space == space)
            && self
                .path
                .as_ref()
                .is_none_or(|glob| glob.is_match(&candidate.path))
    }
}

impl Indexer {
    /// Searches saved content using the requested retrieval method.
    /// Source files need not remain available for searching retained content.
    /// Without `indexing`, select [`SearchMode::Keyword`] for model-backed stores.
    pub async fn search(
        &mut self,
        query: &str,
        options: &SearchOptions,
    ) -> Result<Vec<SearchHit>> {
        Ok(self.search_with_stats(query, options).await?.0)
    }

    /// Searches once and returns the hits together with their pipeline measurements.
    pub async fn search_with_stats(
        &mut self,
        query: &str,
        options: &SearchOptions,
    ) -> Result<(Vec<SearchHit>, SearchStats)> {
        self.search_in(query, options, None).await
    }

    /// Restricts retrieval and ranking to an optional Space allowlist.
    /// An empty allowlist never selects the full collection.
    pub async fn search_in(
        &mut self,
        query: &str,
        options: &SearchOptions,
        permitted: Option<&BTreeSet<String>>,
    ) -> Result<(Vec<SearchHit>, SearchStats)> {
        let work = self.retrieve(query, options, permitted);
        #[cfg(feature = "indexing")]
        let work = crate::indexing::cached_models_only(work);
        work.await
    }

    async fn retrieve(
        &mut self,
        query: &str,
        options: &SearchOptions,
        permitted: Option<&BTreeSet<String>>,
    ) -> Result<(Vec<SearchHit>, SearchStats)> {
        let start = Instant::now();
        if let Some(space) = &options.space
            && permitted.is_some_and(|set| !set.contains(space))
        {
            return Err(invalid_request(anyhow::anyhow!(
                "Space is not permitted"
            )));
        }
        if let Some(space) = &options.space {
            self.require_space(space)?;
        }
        let filter =
            SearchFilter::new(query, options).map_err(invalid_request)?;
        self.store.repair_if_needed().map_err(operation)?;
        let enabled = self.model.is_some();
        let mode = options.mode.unwrap_or(if enabled {
            SearchMode::Hybrid
        } else {
            SearchMode::Keyword
        });
        let reason = if options.mode.is_some() {
            "Excluded by selected method"
        } else if self.config.index.embedding_model == IndexEmbedding::Disabled
        {
            "Embeddings disabled in index configuration"
        } else {
            "No supported embedding model available offline"
        };
        let (mode, reason) = if mode == SearchMode::Keyword {
            (mode, reason)
        } else {
            #[cfg(not(feature = "indexing"))]
            return Err(invalid_request(anyhow::anyhow!(
                "similarity and hybrid search require the `indexing` feature"
            )));
            #[cfg(feature = "indexing")]
            {
                if !enabled {
                    return Err(invalid_request(anyhow::anyhow!(
                        "configure index.embedding_model for similarity or hybrid search"
                    )));
                }
                let chosen = self
                    .selected_spaces(options.space.as_deref())?
                    .iter()
                    .filter(|s| permitted.is_none_or(|p| p.contains(&s.name)))
                    .map(|s| s.name.clone())
                    .collect::<BTreeSet<_>>();
                let scope = &chosen;
                let observing = OBSERVING
                    .try_with(|config| Arc::ptr_eq(config, &self.config))
                    .unwrap_or(false);
                if observing
                    || self.config.index.embedding_model == IndexEmbedding::Auto
                {
                    let fingerprint = self.embedding_fingerprint().await?;
                    if self
                        .store
                        .needs_embeddings(scope, &fingerprint)
                        .map_err(operation)?
                    {
                        if options.mode.is_some() {
                            return Err(invalid_request(anyhow::anyhow!(
                                "vectors are not current; finish indexing before vector search"
                            )));
                        }
                        (
                            SearchMode::Keyword,
                            "Vectors not current; finish indexing before vector search",
                        )
                    } else {
                        (mode, reason)
                    }
                } else {
                    self.ensure_embeddings_current(
                        scope,
                        false,
                        &mut async |_, _| {},
                    )
                    .await?;
                    (mode, reason)
                }
            }
        };
        let skipped = SearchStage::Skipped { reason };
        let mut stats = SearchStats {
            mode,
            embedding_model: self.model.filter(|_| mode != SearchMode::Keyword),
            elapsed_ms: 0.0,
            prepare: skipped,
            lexical: skipped,
            semantic: skipped,
            rerank: skipped,
            files: skipped,
            ranked_files: 0,
            has_more: false,
        };
        let mut stage = start;
        let hits = self
            .search_inner(
                query, &mut stats, &mut stage, options, filter, permitted,
            )
            .await
            .map_err(|error| {
                #[cfg(feature = "indexing")]
                if error.is::<QueryTooLong>() {
                    return invalid_request(error);
                }
                operation(error)
            })?;
        if !matches!(stats.prepare, SearchStage::Measured { count: 0, .. }) {
            stats.files = SearchStage::finish(&mut stage, hits.len());
        }
        stats.elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
        Ok((hits, stats))
    }

    /// Regenerates derived chunks and vectors from retained text after a model
    /// or chunk-policy change, without repeating source extraction.
    #[cfg(feature = "indexing")]
    pub(super) async fn ensure_embeddings_current(
        &mut self,
        permitted: &BTreeSet<String>,
        monitor: bool,
        observe: &mut impl AsyncFnMut(&mut Self, &RefreshProgress),
    ) -> Result<()> {
        self.check_cancelled()?;
        if !self.store.has_entries(permitted).map_err(operation)? {
            return Ok(());
        }
        let fingerprint = self.embedding_fingerprint().await?;
        if self.config.index.embedding_model == IndexEmbedding::Auto
            && self
                .store
                .conflicting_model(permitted, &fingerprint)
                .map_err(operation)?
        {
            return Err(operation(anyhow::anyhow!(
                "retained vectors require a different model; restore its cache or explicitly set index.embedding_model before reindexing"
            )));
        }
        let outdated = self
            .store
            .outdated(permitted, &fingerprint)
            .map_err(operation)?;
        if outdated.is_empty() {
            return Ok(());
        }

        let mut progress = RefreshProgress::default();
        let mut replacements = Vec::with_capacity(outdated.len());
        for mut entry in outdated {
            if progress.space.as_ref() != Some(&entry.space) {
                progress.space = Some(entry.space.clone());
                progress.processed = 0;
                progress.embedded = 0;
            }
            self.checkpoint(&progress, observe).await?;
            entry.chunks = self
                .build_chunks(
                    &entry.text,
                    &entry.path,
                    monitor,
                    &mut progress,
                    observe,
                )
                .await?
                .map_err(operation)?;
            entry.embedding_fingerprint = fingerprint.clone();
            replacements.push(entry);
            progress.processed += 1;
        }
        self.check_cancelled()?;
        self.store.commit(&replacements, &[]).map_err(operation)
    }

    async fn search_inner(
        &mut self,
        query: &str,
        stats: &mut SearchStats,
        stage: &mut Instant,
        options: &SearchOptions,
        filter: SearchFilter<'_>,
        permitted: Option<&BTreeSet<String>>,
    ) -> anyhow::Result<Vec<SearchHit>> {
        let mode = stats.mode;
        let configured_spaces = self
            .config
            .index
            .spaces
            .iter()
            .map(|space| space.name.as_str())
            .collect::<BTreeSet<_>>();
        let chunks = self
            .store
            .chunks(permitted)?
            .into_iter()
            .filter(|chunk| {
                configured_spaces.contains(chunk.space.as_str())
                    && filter.matches(chunk)
            })
            .map(|chunk| (chunk.id, chunk))
            .collect::<BTreeMap<_, _>>();
        stats.prepare = SearchStage::finish(stage, chunks.len());
        if chunks.is_empty() {
            let empty = SearchStage::Skipped {
                reason: "No eligible chunks",
            };
            stats.files = empty;
            if mode != SearchMode::Similarity {
                stats.lexical = empty;
            }
            if mode != SearchMode::Keyword {
                stats.semantic = empty;
            }
            if mode == SearchMode::Hybrid {
                stats.rerank = empty;
            }
            return Ok(Vec::new());
        }
        let mut preview = Previewer {
            analyzer: self.store.lexical_tokenizer()?,
            terms: BTreeSet::new(),
            typos: BTreeSet::new(),
        };
        let lexical = if mode == SearchMode::Similarity {
            Vec::new()
        } else {
            let matches = lexical_candidates(
                &self.store,
                query,
                &chunks,
                &mut preview,
                permitted.is_some(),
            )?;
            stats.lexical = SearchStage::finish(stage, matches.len());
            matches
        };
        #[cfg(feature = "indexing")]
        if mode != SearchMode::Keyword {
            let eligible_ids = chunks.keys().copied().collect::<Vec<_>>();
            // A query can also exceed the selected embedder's context. Retrieve
            // against every model-safe query window rather than dropping its tail.
            let embedder = self.embedder().await?;
            let query_ranges = embedder.chunk_text(query)?;
            let query_slices = query_ranges
                .iter()
                .map(|range| &query[range.clone()])
                .collect::<Vec<_>>();
            let query_vectors = embedder.embed_batch(&query_slices, None)?;
            let vector_limit = if mode == SearchMode::Similarity {
                eligible_ids.len()
            } else {
                CANDIDATES_PER_RETRIEVER
            };
            let mut vector_distances = BTreeMap::<i64, f32>::new();
            for vector in query_vectors {
                for (id, distance) in self.store.vector_candidates(
                    &vector,
                    &eligible_ids,
                    vector_limit,
                )? {
                    ensure!(
                        chunks.contains_key(&id),
                        "vector retrieval returned an ineligible chunk"
                    );
                    ensure!(
                        distance.is_finite(),
                        "vector retrieval returned a non-finite distance"
                    );
                    vector_distances
                        .entry(id)
                        .and_modify(|best| *best = best.min(distance))
                        .or_insert(distance);
                }
            }
            stats.semantic = SearchStage::finish(stage, vector_distances.len());
            if mode == SearchMode::Similarity {
                return file_hits(
                    vector_distances
                        .into_iter()
                        .map(|(id, distance)| (&chunks[&id], 1.0 - distance)),
                    options,
                    stats,
                    &mut preview,
                );
            }
            let mut vectors = vector_distances.into_iter().collect::<Vec<_>>();
            vectors.sort_by(|(left_id, left), (right_id, right)| {
                left.total_cmp(right).then_with(|| {
                    let left = &chunks[left_id];
                    let right = &chunks[right_id];
                    (&left.space, &left.path, left.ordinal).cmp(&(
                        &right.space,
                        &right.path,
                        right.ordinal,
                    ))
                })
            });
            if options.mode.is_none()
                && !crate::ml::text::model_cached(
                    crate::reranking::RerankingModel::default().repo_id(),
                )
            {
                // Reciprocal rank fusion keeps incompatible BM25 and cosine scores separate.
                let mut fused = BTreeMap::new();
                for (rank, (chunk, _)) in
                    lexical.iter().take(CANDIDATES_PER_RETRIEVER).enumerate()
                {
                    *fused.entry(chunk.id).or_insert(0.0) +=
                        1.0 / (61 + rank) as f32;
                }
                for (rank, (id, _)) in
                    vectors.iter().take(CANDIDATES_PER_RETRIEVER).enumerate()
                {
                    *fused.entry(*id).or_insert(0.0) +=
                        1.0 / (61 + rank) as f32;
                }
                stats.rerank = SearchStage::Skipped {
                    reason: "Reranker unavailable offline; combined lexical and semantic ranks",
                };
                return file_hits(
                    fused.into_iter().map(|(id, score)| (&chunks[&id], score)),
                    options,
                    stats,
                    &mut preview,
                );
            }
            let candidates = lexical
                .into_iter()
                .take(CANDIDATES_PER_RETRIEVER)
                .map(|(chunk, _)| chunk.id)
                .chain(
                    vectors
                        .into_iter()
                        .take(CANDIDATES_PER_RETRIEVER)
                        .map(|(id, _)| id),
                )
                .collect::<BTreeSet<_>>();
            if self.reranker.is_none() {
                self.reranker = Some(
                    TextReranker::new(TextRerankerOptions::default()).await?,
                );
            }
            let reranker =
                self.reranker.as_ref().context("reranker was not loaded")?;
            let candidates = candidates
                .iter()
                .map(|id| {
                    chunks.get(id).context(
                        "search returned a chunk absent from canonical storage",
                    )
                })
                .collect::<anyhow::Result<Vec<_>>>()?;
            let prefixes = candidates
                .iter()
                .map(|chunk| format!("{}\n", bounded_path(&chunk.path)))
                .collect::<Vec<_>>();
            let documents = candidates
                .iter()
                .zip(&prefixes)
                .map(|(chunk, prefix)| (chunk.text.as_str(), prefix.as_str()))
                .collect::<Vec<_>>();
            let scores = reranker.score_windows_batch(query, &documents)?;
            stats.rerank = SearchStage::finish(stage, scores.len());
            return file_hits(
                candidates.into_iter().zip(scores),
                options,
                stats,
                &mut preview,
            );
        }
        file_hits(lexical, options, stats, &mut preview)
    }
}

fn file_hits<'a>(
    scored: impl IntoIterator<Item = (&'a StoredCandidate, f32)>,
    options: &SearchOptions,
    stats: &mut SearchStats,
    preview: &mut Previewer,
) -> anyhow::Result<Vec<SearchHit>> {
    let mut files = BTreeMap::new();
    for (chunk, score) in scored {
        ensure!(score.is_finite(), "search returned a non-finite score");
        let best = files
            .entry((&chunk.space, &chunk.path))
            .or_insert((chunk, score));
        if score > best.1 || (score == best.1 && chunk.ordinal < best.0.ordinal)
        {
            *best = (chunk, score);
        }
    }
    let mut ranked = files.into_values().collect::<Vec<_>>();
    ranked.sort_by(|(left, left_score), (right, right_score)| {
        right_score
            .total_cmp(left_score)
            .then_with(|| left.space.cmp(&right.space))
            .then_with(|| left.path.cmp(&right.path))
    });
    let limit = options.limit.unwrap_or(DEFAULT_RESULT_LIMIT);
    stats.ranked_files = ranked.len();
    stats.has_more = ranked.len().saturating_sub(options.offset) > limit;
    Ok(ranked
        .into_iter()
        .skip(options.offset)
        .take(limit)
        .map(|(chunk, score)| {
            let (offset, excerpt) = preview.excerpt(&chunk.text);
            SearchHit {
                status: chunk.status.clone(),
                space: chunk.space.clone(),
                path: chunk.path.clone(),
                score,
                ordinal: chunk.ordinal,
                preview_start: chunk.start + offset,
                preview: excerpt,
            }
        })
        .collect())
}

pub(super) fn keyword_chunks(text: &str) -> Vec<StoredChunk> {
    vec![StoredChunk {
        ordinal: 0,
        start: 0,
        end: text.len(),
        vector: Vec::new(),
    }]
}

#[cfg(feature = "indexing")]
impl Indexer {
    // Cancellation and callback invalidation abort the scan. Inference errors
    // stay per-file on fresh ingestion and abort a retained migration.
    pub(super) async fn build_chunks(
        &mut self,
        text: &str,
        path: &str,
        monitor: bool,
        progress: &mut RefreshProgress,
        observe: &mut impl AsyncFnMut(&mut Self, &RefreshProgress),
    ) -> Result<anyhow::Result<Vec<StoredChunk>>> {
        let Some(embedder) = self.configured_embedder().await? else {
            return Ok(Ok(keyword_chunks(text)));
        };
        let (ranges, slices) = match embedding_inputs(embedder, text, path) {
            Ok(inputs) => inputs,
            Err(error) => return Ok(Err(error)),
        };
        let background =
            monitor && slices.len() > DEFAULT_BATCH_SIZE && multi_threaded();
        let embedder = Arc::clone(embedder);
        let mut vectors = Vec::with_capacity(slices.len());
        for batch in slices.chunks(DEFAULT_BATCH_SIZE) {
            if !vectors.is_empty() {
                self.checkpoint(progress, observe).await?;
            }
            let result = if background {
                let model = Arc::clone(&embedder);
                let inputs =
                    batch.iter().map(|s| s.to_string()).collect::<Vec<_>>();
                let job =
                    tokio::spawn(
                        async move { model.embed_batch(&inputs, None) },
                    );
                self.await_batch(job, true, progress, observe).await?
            } else {
                embedder.embed_batch(batch, None)
            };
            match result {
                Ok(output) => {
                    progress.embedded += output.len();
                    vectors.extend(output);
                }
                Err(error) => return Ok(Err(error.into())),
            }
        }
        Ok(stored_chunks(ranges, vectors))
    }
}

#[cfg(feature = "indexing")]
fn embedding_inputs<'a>(
    embedder: &TextEmbedder,
    text: &'a str,
    path: &'a str,
) -> anyhow::Result<(Vec<Range<usize>>, Vec<&'a str>)> {
    let ranges = embedder.chunk_text(text)?;
    let (ranges, slices) = if ranges.is_empty() {
        // Empty content still has a searchable filename. Tokenize even this
        // fallback to avoid silently truncating long or multilingual paths.
        let path_ranges = embedder.chunk_text(path)?;
        ensure!(
            !path_ranges.is_empty(),
            "empty source has no usable filename"
        );
        let slices = path_ranges
            .iter()
            .map(|range| &path[range.clone()])
            .collect::<Vec<_>>();
        (vec![0..0; slices.len()], slices)
    } else {
        let slices = ranges
            .iter()
            .map(|range| &text[range.clone()])
            .collect::<Vec<_>>();
        (ranges, slices)
    };
    Ok((ranges, slices))
}

#[cfg(feature = "indexing")]
fn stored_chunks(
    ranges: Vec<Range<usize>>,
    vectors: Vec<Vec<f32>>,
) -> anyhow::Result<Vec<StoredChunk>> {
    ensure!(
        vectors.len() == ranges.len(),
        "embedding count does not match source chunks"
    );
    ranges
        .into_iter()
        .zip(vectors)
        .enumerate()
        .map(|(ordinal, (range, vector))| {
            Ok(StoredChunk {
                ordinal: u32::try_from(ordinal)
                    .context("too many chunks in one source")?,
                start: range.start,
                end: range.end,
                vector,
            })
        })
        .collect()
}

// Use the same analyzed terms as retrieval, but preserve the original spelling.
struct Previewer {
    analyzer: TextAnalyzer,
    terms: BTreeSet<String>,
    typos: BTreeSet<Vec<u8>>,
}

impl Previewer {
    fn excerpt(&mut self, text: &str) -> (usize, String) {
        if text.chars().nth(PREVIEW_CHARACTERS).is_none() {
            return (0, text.to_owned());
        }
        let mut exact = None;
        let mut prefix = None;
        let mut typo = None;
        if !self.terms.is_empty() {
            let mut stream = self.analyzer.token_stream(text);
            while let Some(token) = stream.next() {
                if self.terms.contains(&token.text) {
                    exact = Some(token.offset_from);
                    break;
                }
                if prefix.is_none()
                    && self.terms.iter().any(|term| {
                        term.chars().count() >= MIN_PREFIX_CHARACTERS
                            && token.text.starts_with(term)
                    })
                {
                    prefix = Some(token.offset_from);
                }
                if typo.is_none() && self.typos.contains(token.text.as_bytes())
                {
                    typo = Some(token.offset_from);
                }
            }
        }
        let offset = exact.or(prefix).or(typo).unwrap_or_default();
        let start = text[..offset]
            .char_indices()
            .rev()
            .nth(PREVIEW_CHARACTERS / 2 - 1)
            .map_or(0, |(i, _)| i);
        (
            start,
            text[start..].chars().take(PREVIEW_CHARACTERS).collect(),
        )
    }
}

fn lexical_candidates<'a>(
    store: &Store,
    query: &str,
    chunks: &'a BTreeMap<i64, StoredCandidate>,
    preview: &mut Previewer,
    restricted: bool,
) -> anyhow::Result<Vec<(&'a StoredCandidate, f32)>> {
    preview.analyzer.token_stream(query).process(&mut |token| {
        preview.terms.insert(token.text.clone());
    });
    if preview.terms.is_empty() {
        return Ok(Vec::new());
    }

    // Shared BM25 statistics and fuzzy term dictionaries would disclose other Spaces.
    let searcher = if restricted {
        store.scoped_searcher(chunks.values())?
    } else {
        store.lexical_searcher()
    };
    let fields = store.lexical_fields();
    let mut clauses: Vec<(Occur, Box<dyn Query>)> = Vec::new();
    for term in &preview.terms {
        for (field, field_boost) in [
            (fields.path, FILENAME_MATCH_BOOST),
            (fields.body, BODY_MATCH_BOOST),
        ] {
            let exact = TermQuery::new(
                Term::from_field_text(field, term),
                IndexRecordOption::WithFreqs,
            );
            clauses.push((
                Occur::Should,
                Box::new(BoostQuery::new(
                    Box::new(exact),
                    EXACT_MATCH_BOOST * field_boost,
                )),
            ));
            let characters = term.chars().count();
            if characters >= MIN_PREFIX_CHARACTERS {
                let prefix = RegexQuery::from_pattern(
                    &format!("{}.*", escape_term(term)),
                    field,
                )?;
                clauses.push((
                    Occur::Should,
                    Box::new(BoostQuery::new(
                        Box::new(prefix),
                        PREFIX_MATCH_BOOST * field_boost,
                    )),
                ));
            }
            if characters >= MIN_FUZZY_CHARACTERS {
                let fuzzy = FuzzyTermQuery::new(
                    Term::from_field_text(field, term),
                    TYPO_DISTANCE,
                    true,
                );
                if field == fields.body {
                    for segment in searcher.segment_readers() {
                        let index = segment.inverted_index(field)?;
                        let mut matches = index
                            .terms()
                            .search(fuzzy.automaton()?)
                            .into_stream()?;
                        while matches.advance() {
                            preview.typos.insert(matches.key().to_vec());
                        }
                    }
                }
                clauses.push((
                    Occur::Should,
                    Box::new(BoostQuery::new(
                        Box::new(fuzzy),
                        TYPO_MATCH_BOOST * field_boost,
                    )),
                ));
            }
        }
    }
    let allowed = chunks
        .keys()
        .map(|id| {
            u64::try_from(*id)
                .map(|id| Term::from_field_u64(fields.chunk_id, id))
                .context("invalid canonical chunk identity")
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    let query = BooleanQuery::new(vec![
        (Occur::Must, Box::new(BooleanQuery::new(clauses))),
        (Occur::Must, Box::new(TermSetQuery::new(allowed))),
    ]);
    // Collect all eligible matches so equal-score selection is stable across
    // Tantivy segment merges. Candidate limits follow the stable source identity tie.
    let matches = searcher
        .search(&query, &TopDocs::with_limit(chunks.len()).order_by_score())?;
    let mut scored = matches
        .into_iter()
        .map(|(score, address)| {
            let document = searcher.doc::<TantivyDocument>(address)?;
            let id = document
                .get_first(fields.chunk_id)
                .and_then(|value| value.as_u64())
                .context(
                    "lexical document is missing its canonical chunk ID",
                )?;
            let id =
                i64::try_from(id).context("invalid lexical chunk identity")?;
            let chunk = chunks
                .get(&id)
                .context("lexical retrieval returned an ineligible chunk")?;
            Ok((chunk, score))
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    scored.sort_by(|(left, left_score), (right, right_score)| {
        right_score.total_cmp(left_score).then_with(|| {
            (&left.space, &left.path, left.ordinal).cmp(&(
                &right.space,
                &right.path,
                right.ordinal,
            ))
        })
    });
    Ok(scored)
}

fn escape_term(term: &str) -> String {
    term.chars()
        .flat_map(|character| {
            if "\\.?*+()|[]{}^$".contains(character) {
                vec!['\\', character]
            } else {
                vec![character]
            }
        })
        .collect()
}

#[cfg(feature = "indexing")]
fn bounded_path(path: &str) -> String {
    path.chars()
        .rev()
        .take(RERANK_PATH_CHARACTERS)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect()
}
