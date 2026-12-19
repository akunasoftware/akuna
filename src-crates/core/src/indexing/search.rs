//! Keyword, similarity and hybrid retrieval over retained chunks.

use std::collections::{BTreeMap, BTreeSet};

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
use tantivy::tokenizer::TokenStream;
use tantivy::{TantivyDocument, Term};

use crate::embedding::TextEmbedder;
use crate::indexing::storage::{Store, StoredCandidate, StoredChunk};
use crate::indexing::{Index, Indexer, Result, invalid_request, operation};
use crate::reranking::{TextReranker, TextRerankerOptions};

// Retrieval budgets are starting quality/latency defaults, not score thresholds.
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
const RERANK_PATH_CHARACTERS: usize = 128;

/// How to retrieve and score matching chunks.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    Deserialize,
    Serialize,
    JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum SearchMode {
    /// Match indexed names and text without loading inference models.
    Keyword,
    /// Rank by cosine similarity to the query embedding.
    Similarity,
    /// Rerank the combined keyword and similarity candidates.
    #[default]
    Hybrid,
}

/// Retrieval method, filters and result count for a search of retained content.
#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct SearchOptions {
    /// Retrieval method, defaulting to hybrid.
    pub mode: SearchMode,
    /// Search only the named Space when provided.
    pub space: Option<String>,
    /// Case-insensitive glob over the complete Space-relative path.
    pub path: Option<String>,
    /// Maximum number of file hits; the default is twenty.
    pub limit: Option<usize>,
}

/// One matching file, scored by its best evaluated chunk.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
pub struct SearchHit {
    /// Name of the owning Space.
    pub space: String,
    /// Space-relative source path, using `/` separators.
    pub path: String,
    /// Mode-specific score. Higher ranks first within this search.
    pub score: f32,
    /// Zero-based position of the best chunk within this file.
    pub ordinal: u32,
    /// Opening text of the best chunk, up to 400 characters.
    pub preview: String,
}

struct SearchFilter<'a> {
    space: Option<&'a str>,
    path: Option<GlobMatcher>,
}

impl<'a> SearchFilter<'a> {
    fn new(
        query: &str,
        options: &'a SearchOptions,
        index: &Index,
    ) -> anyhow::Result<Self> {
        ensure!(!query.trim().is_empty(), "search query must not be empty");
        ensure!(
            options.limit.unwrap_or(DEFAULT_RESULT_LIMIT) > 0,
            "search result limit must be greater than zero"
        );
        if let Some(space) = &options.space {
            ensure!(
                index.spaces.iter().any(|item| item.name == *space),
                "unknown Space {space:?}"
            );
        }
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
    pub async fn search(
        &mut self,
        query: &str,
        options: &SearchOptions,
    ) -> Result<Vec<SearchHit>> {
        let filter = SearchFilter::new(query, options, &self.config.index)
            .map_err(invalid_request)?;
        self.store.repair_if_needed().map_err(operation)?;
        if options.mode != SearchMode::Keyword {
            self.ensure_embeddings_current().await?;
        }
        self.search_inner(query, options, filter)
            .await
            .map_err(operation)
    }

    /// Regenerates derived chunks and vectors from retained text after a model
    /// or chunk-policy change, without repeating source extraction.
    pub(super) async fn ensure_embeddings_current(&mut self) -> Result<()> {
        let entries = self.store.entries().map_err(operation)?;
        if entries.is_empty() {
            return Ok(());
        }
        let fingerprint = self.embedding_fingerprint().await?;
        let outdated = entries
            .into_iter()
            .filter(|entry| entry.embedding_fingerprint != fingerprint)
            .collect::<Vec<_>>();
        if outdated.is_empty() {
            return Ok(());
        }

        let embedder = self.embedder().await?;
        let replacements = outdated
            .into_iter()
            .map(|mut entry| -> anyhow::Result<_> {
                entry.chunks =
                    embed_chunks(embedder, &entry.text, &entry.path)?;
                entry.embedding_fingerprint = fingerprint.clone();
                Ok(entry)
            })
            .collect::<anyhow::Result<Vec<_>>>()
            .map_err(operation)?;
        self.store.commit(&replacements, &[]).map_err(operation)
    }

    async fn search_inner(
        &mut self,
        query: &str,
        options: &SearchOptions,
        filter: SearchFilter<'_>,
    ) -> anyhow::Result<Vec<SearchHit>> {
        let limit = options.limit.unwrap_or(DEFAULT_RESULT_LIMIT);
        let configured_spaces = self
            .config
            .index
            .spaces
            .iter()
            .map(|space| space.name.as_str())
            .collect::<BTreeSet<_>>();
        let chunks = self
            .store
            .chunks()?
            .into_iter()
            .filter(|chunk| {
                configured_spaces.contains(chunk.space.as_str())
                    && filter.matches(chunk)
            })
            .map(|chunk| (chunk.id, chunk))
            .collect::<BTreeMap<_, _>>();
        if chunks.is_empty() {
            return Ok(Vec::new());
        }
        if options.mode == SearchMode::Keyword {
            return file_hits(
                lexical_candidates(&self.store, query, &chunks)?,
                limit,
            );
        }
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
        let vector_limit = if options.mode == SearchMode::Similarity {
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
        if options.mode == SearchMode::Similarity {
            return file_hits(
                vector_distances
                    .into_iter()
                    .map(|(id, distance)| (&chunks[&id], 1.0 - distance)),
                limit,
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
        let candidates = lexical_candidates(&self.store, query, &chunks)?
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
            self.reranker =
                Some(TextReranker::new(TextRerankerOptions::default()).await?);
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
        file_hits(candidates.into_iter().zip(scores), limit)
    }
}

fn file_hits<'a>(
    scored: impl IntoIterator<Item = (&'a StoredCandidate, f32)>,
    limit: usize,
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
    Ok(ranked
        .into_iter()
        .take(limit)
        .map(|(chunk, score)| SearchHit {
            space: chunk.space.clone(),
            path: chunk.path.clone(),
            score,
            ordinal: chunk.ordinal,
            preview: chunk.text.chars().take(PREVIEW_CHARACTERS).collect(),
        })
        .collect())
}

/// Applies the same model-safe chunk policy to fresh and retained content.
pub(super) fn embed_chunks(
    embedder: &TextEmbedder,
    text: &str,
    path: &str,
) -> anyhow::Result<Vec<StoredChunk>> {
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
    let vectors = embedder.embed_batch(&slices, None)?;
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

fn lexical_candidates<'a>(
    store: &Store,
    query: &str,
    chunks: &'a BTreeMap<i64, StoredCandidate>,
) -> anyhow::Result<Vec<(&'a StoredCandidate, f32)>> {
    let mut analyzer = store.lexical_tokenizer()?;
    let mut stream = analyzer.token_stream(query);
    let mut terms = BTreeSet::new();
    stream.process(&mut |token| {
        terms.insert(token.text.clone());
    });
    if terms.is_empty() {
        return Ok(Vec::new());
    }

    let fields = store.lexical_fields();
    let mut clauses: Vec<(Occur, Box<dyn Query>)> = Vec::new();
    for term in terms {
        for (field, field_boost) in [
            (fields.path, FILENAME_MATCH_BOOST),
            (fields.body, BODY_MATCH_BOOST),
        ] {
            let exact = TermQuery::new(
                Term::from_field_text(field, &term),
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
                    &format!("{}.*", escape_term(&term)),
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
                    Term::from_field_text(field, &term),
                    TYPO_DISTANCE,
                    true,
                );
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
    let searcher = store.lexical_searcher();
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

fn bounded_path(path: &str) -> String {
    path.chars()
        .rev()
        .take(RERANK_PATH_CHARACTERS)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect()
}
