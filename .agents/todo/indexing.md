# Indexing WIP

## User decisions

- Index requires config.
  Extract/grep must bypass config discovery, validation and creation.
- `AppConfig` owns `Index`; `Index` owns multiple path-linked `Space`s.
  Indexing types belong in core.
- Load config before indexing; share one `Arc<AppConfig>` for its lifetime.
- Support JSON/YAML and preserve editor/LSP schema support.
- Derive config names from `APP_NAME`.
  Search ancestor project `.<app>/` directories before user config.
- Missing indexing config offers local/user creation interactively.
- Future data placement: project config `data/`, or OS appdata for user config.
  Storage implementation is not requested yet.

## Current implementation

- Config discovery, merge, initialization and generated JSON Schema exist.
- Matching `*.<app>.json|yaml` files merge in filename order.
  Mappings recurse, lists append, duplicate leaves fail.
  Merge details were recovered by the prior agent from `../akuna-old`.
- Core indexing runner is a stub; no traversal or persistence yet.
- Fixed: CLI loads config only inside the index branch, retaining `Arc`.
  `app/tests/config_scope.rs` covers missing/malformed config for all commands,
  including no prompts or config creation/modification for extract/grep.
- Adversarial review approved the fix.
- Workspace tests pass (110 passed, one intentionally ignored).
  Formatting, dependency-use, compile, clippy, docs and standalone-feature checks pass.
- `ws-check.sh` now passes, including dependency advisories.
  Rustls was minimally updated from 0.23.45 to patched 0.23.46.

## Burn upgrade assessment

- WIP checkpoint: `f4fafcb`.
- Tried latest published Burn 0.22.0 with existing features and no source edits.
  `cargo check --workspace --all-features` failed with 26 initial errors.
- Tensor API removes the backend generic (`Tensor<B, D>` becomes `Tensor<D>`).
  `burn::tensor::backend::Backend` is gone; linear algebra needs `linalg` enabled.
  Migration touches shared ML helpers and detection/embedding/reranking/OCR models.
- Cargo-deny also rejects the new `Apache-2.0 WITH LLVM-exception` dependency.
  Policy was not changed.
- Updated compatible `office_oxide`/`rbook` releases use ZIP 9, but
  `burn-store 0.22 → pytorch-reader 0.22 → zip 8.6` still fails advisories.
- Trial dependency edits reverted; Burn remains 0.21.
  A future upgrade needs an explicit API migration.

## ZIP cleanup completed

- Ponytail reviewers chose removal over a vendored Burn-store patch.
- Removed Burn-store's `pytorch` feature; kept its format-independent adapter.
  BGE-M3 now uses SafeTensors from conversion PR #130, pinned to
  `9a0624b896d81da7492a910ffa53731274b6cf3d` for all model assets.
- Reviewer compared cached PyTorch/SafeTensors checkpoints:
  all 391 tensors match exactly in keys, dtype, shape and values.
- Fresh FFI bindings passed the existing BGE-M3 SentenceTransformers parity case
  at its committed `1e-4` tolerance (multilingual, batch/single, truncation).
- Updated `office_oxide` to 0.1.15 and `rbook` to 0.7.12, both using ZIP 9.
  `pdf_oxide` remains latest 0.3.78; Burn remains 0.21.
- Final ponytail review approved; workspace check/test gates pass.

## Open decisions

- Relative space-path base and whether indexing accepts zero spaces.
- Core/product config ownership and independent indexing feature gating.
- Keep ML calls synchronous pending `concurrency-design.md`.

## Sources

- Prior user decisions: OpenCode session `ses_ece0ec838ffeqe85Iod81Mo7mu`.
- Scope correction: session `ses_eb8a3ce54ffeaukt97OrY6OF0o`.
- WIP/context reviews: `ses_eb8a3a36bffe1xaCi7PQ8jj6pa` and
  `ses_eb8a2f2f5ffe6MVM5vFps6OQFY`.
