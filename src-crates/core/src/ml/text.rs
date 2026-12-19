use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use burn::tensor::{Tensor, backend::Backend};
use hf_hub::{Repo, RepoType, api::tokio::ApiBuilder};

#[cfg(feature = "indexing")]
fn cached_files(
    source: &Repo,
    cache: Option<&Path>,
    weights: &str,
) -> Result<HfModelFiles> {
    let asset = |file| crate::ml::cached_asset(source, cache, file);
    Ok(HfModelFiles {
        config_path: asset("config.json")?,
        weights_path: asset(weights)?,
        tokenizer_path: asset("tokenizer.json")?,
    })
}

#[cfg(feature = "indexing")]
pub(crate) fn model_cached(repo: &str) -> bool {
    cached_files(&Repo::model(repo.to_owned()), None, "model.safetensors")
        .is_ok()
}

/// Resolved model asset paths.
#[derive(Debug, Clone)]
pub(crate) struct HfModelFiles {
    pub(crate) config_path: PathBuf,
    pub(crate) weights_path: PathBuf,
    pub(crate) tokenizer_path: PathBuf,
}

impl HfModelFiles {
    /// Identifies the resolved content-addressed Hugging Face cache assets.
    #[cfg(feature = "indexing")]
    pub(crate) fn artifact_identity(&self) -> Result<String> {
        let mut fingerprint = blake3::Hasher::new();
        for path in
            [&self.config_path, &self.weights_path, &self.tokenizer_path]
        {
            // Snapshot revisions also identify copied cache assets on systems
            // where the cache does not use links to content-addressed blobs.
            let revision = path
                .parent()
                .and_then(Path::file_name)
                .and_then(|name| name.to_str())
                .context("model cache asset has no UTF-8 snapshot revision")?;
            fingerprint.update(revision.as_bytes());
            fingerprint.update(&[0]);
            let resolved = std::fs::canonicalize(path).with_context(|| {
                format!("failed to resolve model asset {}", path.display())
            })?;
            let identity = resolved
                .file_name()
                .and_then(|name| name.to_str())
                .context("model cache asset has no UTF-8 blob identity")?;
            fingerprint.update(identity.as_bytes());
            fingerprint.update(&[0]);
        }
        Ok(fingerprint.finalize().to_hex().to_string())
    }
}

/// Resolves required model assets.
pub(crate) async fn download_hf_model_files(
    repo_id: &str,
    weights_file: &str,
    revision: Option<&str>,
    cache_dir: Option<PathBuf>,
    context: &str,
) -> Result<HfModelFiles> {
    let source = match revision {
        Some(revision) => Repo::with_revision(
            repo_id.to_string(),
            RepoType::Model,
            revision.to_string(),
        ),
        None => Repo::model(repo_id.to_string()),
    };
    #[cfg(feature = "indexing")]
    if crate::ml::CACHE_ONLY.try_with(|_| ()).is_ok() {
        return cached_files(&source, cache_dir.as_deref(), weights_file);
    }
    let mut builder = ApiBuilder::new().with_progress(true);
    if let Some(cache_dir) = cache_dir {
        builder = builder.with_cache_dir(cache_dir);
    }

    let api = builder.build().with_context(|| {
        format!("failed to initialize Hugging Face API for {context}")
    })?;
    let repo = api.repo(source);

    let config_path = repo.get("config.json").await.with_context(|| {
        format!("failed to fetch {context} config for {repo_id}")
    })?;
    let weights_path = repo.get(weights_file).await.with_context(|| {
        format!("failed to fetch {context} weights for {repo_id}")
    })?;
    let tokenizer_path =
        repo.get("tokenizer.json").await.with_context(|| {
            format!("failed to fetch {context} tokenizer for {repo_id}")
        })?;
    Ok(HfModelFiles {
        config_path,
        weights_path,
        tokenizer_path,
    })
}

/// Loads a JSON model config.
pub(crate) fn load_json_config<T: serde::de::DeserializeOwned>(
    path: &Path,
    what: &str,
) -> Result<T> {
    let content = std::fs::read_to_string(path).with_context(|| {
        format!("failed to read {what} at {}", path.display())
    })?;
    serde_json::from_str(&content).with_context(|| {
        format!("failed to parse {what} at {}", path.display())
    })
}

/// Resolves an optional batch size, applying a default and validation.
pub(crate) fn resolve_batch_size(
    item_count: usize,
    requested: Option<usize>,
    default_limit: usize,
) -> Result<usize> {
    let batch_size = requested.unwrap_or(item_count.min(default_limit));
    if batch_size == 0 {
        bail!("batch size must be greater than zero");
    }

    Ok(batch_size)
}

/// Validates that model inference returned one output per input.
pub(crate) fn validate_output_count(
    actor: &str,
    input_count: usize,
    output_count: usize,
) -> Result<()> {
    if input_count == output_count {
        return Ok(());
    }

    bail!(
        "{actor} output count mismatch: expected {input_count}, got {output_count}",
    )
}

/// Builds XLM-RoBERTa position ids from padded attention masks.
pub(crate) fn xlm_roberta_position_ids(
    attention_mask: &[f32],
    batch_size: usize,
    sequence_length: usize,
    pad_token_id: i32,
) -> Vec<i32> {
    let mut position_ids = vec![pad_token_id; attention_mask.len()];
    for batch in 0..batch_size {
        let mut position = pad_token_id + 1;
        for offset in batch * sequence_length..(batch + 1) * sequence_length {
            if attention_mask[offset] == 0.0 {
                continue;
            }
            position_ids[offset] = position;
            position += 1;
        }
    }

    position_ids
}

/// Selects the first token embedding from a sequence output.
pub(crate) fn cls_pooling<B: Backend>(
    hidden_states: Tensor<B, 3>,
) -> Tensor<B, 2> {
    let [batch_size, seq_len, hidden_size] = hidden_states.dims();
    let device = hidden_states.device();
    let mut mask = vec![0.0f32; batch_size * seq_len];
    for batch_index in 0..batch_size {
        mask[batch_index * seq_len] = 1.0;
    }

    let mask = Tensor::<B, 1>::from_floats(mask.as_slice(), &device)
        .reshape([batch_size, seq_len, 1])
        .expand([batch_size, seq_len, hidden_size]);

    (hidden_states * mask)
        .sum_dim(1)
        .reshape([batch_size, hidden_size])
}
