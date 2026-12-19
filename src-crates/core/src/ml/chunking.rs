//! Model-aware token windows retaining original text ranges.

use std::ops::Range;

use anyhow::{Context, Result, ensure};
use tokenizers::{EncodeInput, Tokenizer};

// A conservative starting policy, independent of model capacity.
// Keep these together so policy changes can invalidate persisted chunks.
const TARGET_CONTENT_TOKENS: usize = 256;
const OVERLAP_DIVISOR: usize = 8;
const MAX_OVERLAP_TOKENS: usize = 32;

/// Identity of the internal policy used to invalidate persisted model inputs.
#[cfg(feature = "indexing")]
pub(crate) fn policy_fingerprint() -> String {
    const POLICY_VERSION: &str = "token-windows-v1";
    format!(
        "{POLICY_VERSION}:{TARGET_CONTENT_TOKENS}:{OVERLAP_DIVISOR}:{MAX_OVERLAP_TOKENS}"
    )
}

/// Input surrounding document text during inference.
#[derive(Clone, Copy)]
pub(crate) enum ChunkContext<'a> {
    /// Embedding input with its optional model prompt.
    #[cfg(feature = "embedding")]
    Single { prefix: Option<&'a str> },
    /// Reranking input preserving the complete query and per-window context.
    #[cfg(feature = "reranking")]
    Pair { query: &'a str, prefix: &'a str },
}

/// Returns overlapping UTF-8 byte ranges that fit the complete model input.
/// Whitespace-only input produces no ranges.
pub(crate) fn chunk_ranges(
    text: &str,
    tokenizer: &Tokenizer,
    max_length: usize,
    context: ChunkContext<'_>,
) -> Result<Vec<Range<usize>>> {
    if text.trim().is_empty() {
        return Ok(Vec::new());
    }

    let tokenizer = unbounded_tokenizer(tokenizer)?;

    let context_tokens = encoded_length(&tokenizer, "", context)?;
    ensure!(
        max_length > context_tokens,
        "model input context leaves no token budget for document text"
    );
    let target = TARGET_CONTENT_TOKENS.min(max_length - context_tokens);
    let overlap = MAX_OVERLAP_TOKENS.min(target / OVERLAP_DIVISOR);
    let encoding = tokenizer
        .encode(text, false)
        .map_err(|error| anyhow::anyhow!(error.to_string()))
        .context("failed to tokenize text for chunking")?;
    let offsets = encoding
        .get_offsets()
        .iter()
        .copied()
        .filter(|(start, end)| start < end)
        .collect::<Vec<_>>();

    let mut ranges = Vec::new();
    let mut start = 0;
    while start < text.len() {
        let first = offsets.partition_point(|(_, end)| *end <= start);
        let limit = first.saturating_add(target).min(offsets.len());
        let mut end = if limit == offsets.len() {
            text.len()
        } else {
            offsets[limit].0.max(offsets[limit - 1].1)
        };
        while end < text.len() && !text.is_char_boundary(end) {
            end += 1;
        }

        // Retokenizing the real substring catches prefix-boundary changes and
        // tokens whose offsets share a Unicode character.
        while end > start
            && encoded_length(&tokenizer, &text[start..end], context)?
                > max_length
        {
            end = text[..end]
                .char_indices()
                .next_back()
                .map_or(start, |(boundary, _)| boundary);
        }
        ensure!(
            end > start,
            "document character cannot fit the model input token budget"
        );
        ranges.push(start..end);
        if end == text.len() {
            break;
        }

        let token_end = offsets.partition_point(|(offset, _)| *offset < end);
        let overlap_start = token_end.saturating_sub(overlap).max(first);
        let mut next = offsets
            .get(overlap_start)
            .map_or(end, |(offset, _)| (*offset).min(end));
        while next > start && !text.is_char_boundary(next) {
            next -= 1;
        }
        // Even a single character may span several tokens; always progress.
        start = if next > start { next } else { end };
    }

    Ok(ranges)
}

/// The complete query cannot share a model window with document text.
#[cfg(feature = "reranking")]
#[derive(Debug, thiserror::Error)]
#[error("query is too long to rerank with document text; shorten the query")]
pub(crate) struct QueryTooLong;

/// Retains as much optional document context as the complete query permits.
#[cfg(feature = "reranking")]
pub(crate) fn fitting_pair_prefix(
    tokenizer: &Tokenizer,
    max_length: usize,
    query: &str,
    document: &str,
    prefix: &str,
) -> Result<String> {
    let tokenizer = unbounded_tokenizer(tokenizer)?;
    let document = document.trim_start();
    let sample = document
        .chars()
        .next()
        .map_or("", |character| &document[..character.len_utf8()]);
    ensure!(
        encoded_length(
            &tokenizer,
            "",
            ChunkContext::Pair { query, prefix: "" }
        )? < max_length
            && encoded_length(
                &tokenizer,
                sample,
                ChunkContext::Pair { query, prefix: "" }
            )? <= max_length,
        QueryTooLong
    );
    let mut prefix = prefix;
    while encoded_length(&tokenizer, "", ChunkContext::Pair { query, prefix })?
        >= max_length
        || encoded_length(
            &tokenizer,
            sample,
            ChunkContext::Pair { query, prefix },
        )? > max_length
    {
        prefix = prefix
            .chars()
            .next()
            .map_or("", |character| &prefix[character.len_utf8()..]);
    }
    Ok(prefix.to_owned())
}

fn unbounded_tokenizer(tokenizer: &Tokenizer) -> Result<Tokenizer> {
    let mut tokenizer = tokenizer.clone();
    tokenizer
        .with_truncation(None)
        .map_err(|error| anyhow::anyhow!(error.to_string()))
        .context("failed to disable truncation for chunking")?;
    tokenizer.with_padding(None);
    Ok(tokenizer)
}

fn encoded_length(
    tokenizer: &Tokenizer,
    text: &str,
    context: ChunkContext<'_>,
) -> Result<usize> {
    let input = match context {
        #[cfg(feature = "embedding")]
        ChunkContext::Single { prefix } => EncodeInput::Single(match prefix {
            Some(prefix) => format!("{prefix}{}", text.trim()).into(),
            None => text.trim().into(),
        }),
        #[cfg(feature = "reranking")]
        ChunkContext::Pair { query, prefix } => {
            EncodeInput::Dual(query.into(), format!("{prefix}{text}").into())
        }
    };
    tokenizer
        .encode(input, true)
        .map(|encoding| encoding.get_ids().len())
        .map_err(|error| anyhow::anyhow!(error.to_string()))
        .context("failed to validate model chunk input")
}
