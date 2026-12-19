# Local indexing

## Accepted decisions and scope history

- Index requires config.
  Extract/grep must bypass config discovery, validation and creation.
- `AppConfig` owns `Index`; `Index` owns multiple path-linked `Space`s.
  Indexing types belong in core.
- Load config before indexing; share one `Arc<AppConfig>` for its lifetime.
- Support JSON/YAML and preserve editor/LSP schema support.
- Derive config names from `APP_NAME`.
  Search ancestor project `.<app>/` directories before user config.
- Missing indexing config offers local/user creation interactively.
- Project config stores data in `data/`. User config uses OS local app data.
- First indexing slice persists extracted content and supports keyword search
  without re-extracting sources on each query.
  Later work added optional model-aware chunks, embeddings and reranking.
- Prefer one minimal local persistence engine for content, keyword search and vectors.
  Turso/libSQL is a suggestion, not a selected dependency.
  User requested a primary-source research committee before selecting the engine.
  User subsequently allowed a split dedicated vector/lexical pair if its individual
  capabilities justify the extra coordination.
  Research findings live in `index-storage-research.md`.
- Accepted foundation: bundled SQLite/rusqlite canonical storage + Tantivy lexical retrieval.
  Vectors use statically linked sqlite-vec scalar distances over ordinary tables, filtered exact ranking.
  Subject to embedded-packaging and recovery proof.
  See `docs/adr/0001-index-storage.md` and `index-storage-research.md`.
- Queries may block during publication/rebuild and remain unavailable after a
  partial failure until repair restores synchronization.
- Advanced lexical features are near-term requirements, notably stemming and fuzzy
  matching; choose a foundation that supports them without replacing the engine.
- Metadata filtering is required: path-contains, file type, and future per-entry
  metadata properties.
  Filter typing, composition and case sensitivity remain undecided.
- Graph capabilities are an accepted future direction, not required initially.
  User requested Grafeo assessment as a possible unified store.
  Three reviewers advise against current Grafeo releases as canonical storage;
  see `grafeo-research.md` for lexical gaps and upstream durability defects.
  This research conclusion is not an accepted engine selection.
- Successful indexing must leave all enabled search stores synchronized to the
  same completed content revision.
- Rebuilding must bring the stores back into sync.
  Detect interrupted updates through revision mismatch and repair automatically on open.
- Fully embedded execution is mandatory throughout the library.
  No external runtimes or required database/search services are acceptable.
- Spaces are typed; implement only `local` initially, requiring a directory path.
  Document future `s3`/`git` types with comments/stubs; leave them unimplemented.
- Relative paths are anchored to index configuration, not the process working directory.
  Canonicalize on config load.
  Project base is the directory containing `.akuna/`, not `.akuna/` itself.
  Thus `/project/.akuna/config.akuna.yaml` with `path: notes` means `/project/notes`.
  User paths resolve from home. All merged fragments share the same directory base.
- First searchable unit is one entry per source file.
  Retain extracted content and available structure/provenance.
  The first slice deferred chunking. See the implementation below for current behavior.
- One configured Index owns one SQLite database and one Tantivy index shared by
  all its Spaces.
  Each entry records its owning Space, supporting cross-Space and Space-filtered search.
- Entry source identity is Space + relative file path.
  Content hash detects changes, not deduplication.
  Identical files at different paths remain separate; moves are delete + add.
- Individual read/extraction errors are traced at error level and processing continues.
  Retain a failed file's previous entry if present; report failure summary/nonzero exit.
  Successful files may be committed; do not infer deletion from incomplete scans.
- Local traversal respects ignore files, skips hidden files and does not follow
  symlinks by default.
  These behaviors are configurable per Space.
  Always exclude the Index's own persistence paths.
- Each Space has a required unique `name` within its Index.
  The name identifies the Space independently of its filesystem root.
  Renaming the Space changes identity; changing its root need not.
- Ordinary indexing is incremental: discover/hash, skip unchanged extraction,
  replace changed entries, remove absent or newly excluded entries only after
  a complete successful traversal of the relevant scope.
- Indexing must be callable for individual files/folders, not just Space roots.
  Targeted calls must not imply whole-Space reconciliation.
  The initial watcher deferral preceded the live service in b8cd61a.
- OCR follows extraction defaults (enabled for supported images), configurable per Space.
- Targeted folder refresh recursively reconciles only its subtree; file refresh
  affects only that file.
  Root refresh is the broadest scope, not a special required execution path.
- Confirmed missing targeted files/folders remove their existing entries.
  Permission/I/O errors preserve entries; an unavailable Space root never triggers mass deletion.
- Skip extraction only when both source hash and relevant extraction settings/version match.
  OCR-setting changes reprocess affected files.
  Lexical-analysis changes rebuild Tantivy from retained text without re-extraction.
- On Index open, automatically rebuild Tantivy from SQLite if missing,
  incompatible or behind the completed canonical revision.
  Trace repair; block searches until synchronized and return errors if repair fails.
- Broader metadata filtering remains a future requirement.
  The earlier typed/composable-filter plan is deferred from the initial surface.
  First search filtering is intentionally simple: case-insensitive path matching
  against Space-relative paths, never requiring the absolute Space root.
  Learn from fd semantics without invoking fd or adopting conflicting defaults.
  User selected glob syntax, not literal substring or regex.
  Match the entire relative path, normalized to `/` separators.
  `*` stays within one component; `**` crosses directories.
  Thus `*.pdf` is root-only and `**/*.pdf` matches at any depth.
  Do not implement property-filter trees or raw SQL filtering in the first slice.
- Text analysis is configurable per Index.
  Default Unicode tokenization + lowercasing; language-specific stemming is explicit.
  Apply consistent analysis to indexed text/query terms; changes rebuild lexical storage.
- Accepted CLI: `index` refreshes all Spaces, `index --space NAME` refreshes one,
  and `index --space NAME PATH` refreshes one Space-relative location.
  `search TEXT` queries saved content; extract/grep remain config-independent.
- User rejected the proposed strict all-terms/fuzzy-opt-in default.
  Ordinary human search text should produce the best ranked results the enabled
  retrieval modes can provide, with explicit controls when needed.
  Lexical/fuzzy/embedding/reranking are tools toward that goal, not an exposed
  engine-query grammar requirement.
  Accepted default includes partial-term and conservative automatic typo matches,
  favoring stronger exact matches, without special syntax/manual fuzzy activation.
  Ranking composition and typo limits need representative relevance checks.
- Ordinary text search matches filenames as well as extracted body content.
  Validate their relative ranking with representative examples.

## Current implementation and decisions (2026-12-19)

- Baseline `grep` at `b8cd61a` already included persistence, chunking, all three
  search modes, watcher, web, HTTP and MCP. The prior stub status and test
  counts applied to earlier commits. See [the ADR](../../docs/adr/0001-index-storage.md).
- Core owns config shapes, serialization, merging, index and retrieval. App
  discovers the location, resolves paths and hosts transports. JSON/YAML files
  merge in filename order, recursing through maps and appending lists.
  Index open rejects zero Spaces, duplicate names and roots inside storage.
  Setup creates a named Space for the displayed working directory, including
  when the user chooses a home config. A running service must be restarted
  after changing its resolved index configuration.
- Rust consumers can use `keyword` alone for NUL-free UTF-8 indexing and
  saved keyword reads without ML. `indexing` includes `keyword` plus document
  extraction and models. Both share the store. Lightweight builds reject
  model-backed writes even after the model setting is removed.
  See [switching builds](../../src-crates/core/README.md#switching-builds).
- Omitted model means cache-only Auto. Prefer MiniLM-L12, then L6.
  Full uses both retrievers with cached BGE reranking or reciprocal rank
  fusion. Explain unavailable stages. Explicit modes and checkpoints stay
  strict. Use disabled for deliberate keyword-only ingestion. Never silently
  downgrade retained vectors on cache changes. Scope maintenance to configured,
  authorized Spaces. Keep previous keyword results available during migration.
- Empty files keep filename hits and clear stale text. Both indexed reads and
  hosted grep exclude external symlinks and storage. Collection ID joins
  revision, analysis and schema in lexical compatibility checks. Failed
  repair blocks access. Inspect preserved `lexical.recovery-N` before cleanup.
- CLI `spaces`, `files`, `read`, `index` and `search` reuse a matching loopback service.
  The reader locates verbatim keyword previews in saved text. Stdio MCP takes
  its own lease. Use HTTP MCP when serving. Snapshot disables live tools,
  not derived repair. Scope is one trusted machine, without user auth.
  The service tracks source failures across partial refreshes. Queries too
  large for the reranker return an invalid request without degrading health.

### Live files

The owner added direct local file access after the first checkpoint. Each
Space defaults to `source_access: disabled`. `read_only` enables listing and
original downloads. `read_write` also enables file-only CRUD. No extra CLI,
editor, remote hosting, or directory management. See the [API](../../README.md#live-files-over-http-and-mcp).
The loopback service trusts local clients. Snapshots contain no live tools.

Core validates relative paths and reuses the traversal matcher, including
for absent create targets. It opens components relative to directory
descriptors without following symlinks. The existing owner serializes
writes plus targeted refresh. A failed refresh returns an applied change
with diagnostics and retains previous good content. Reindex after recovery.
HTTP streams downloads. MCP uses bounded Base64 parts with byte offsets.

### Review decisions

The three baseline reviews agreed on fixing initialization, proving retrieval
and retaining the local architecture. Two flagged unsafe repair and link
traversal. Design review preferred an explicit opt-out to preserve the old
default. Opt-in avoids first-run embedding downloads and ambiguous null merges.
Adversarial review caught the risk of overwriting another collection at the
same revision. It also rejected narrowing watcher events because a move can
arrive as a destination-only notification. Keep conservative reconciliation
until cross-platform tests prove a narrower policy. Legacy review suggested
feedback next. The owner prioritized local file operations instead.
Reviewers agreed on explicit opt-in, shared filters and scoped refresh.
Adversarial review led to exact path spelling, identity checks before
exchange, dropping special permission bits and bounded MCP downloads.
No user auth, remote sources, additional bindings, graph enrichment,
alpha building or desktop packaging in this scope.

### Verification

See [local verification](local-verification.md) for commands and outcomes.

## Historical dependency notes

### Burn upgrade assessment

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

### ZIP cleanup completed

- Ponytail reviewers chose removal over a vendored Burn-store patch.
- Removed Burn-store's `pytorch` feature; kept its format-independent adapter.
  BGE-M3 now uses SafeTensors from conversion PR #130, pinned to
  `9a0624b896d81da7492a910ffa53731274b6cf3d` for all model assets.
- Reviewer compared cached PyTorch/SafeTensors checkpoints:
  all 391 tensors match exactly in keys, dtype, shape and values.
- Fresh FFI bindings passed the existing BGE-M3 SentenceTransformers parity case
  at its committed `1e-4` tolerance (multilingual, batch/single, truncation).
- Updated `office_oxide` to 0.1.15 and `rbook` to 0.7.12, both using ZIP 9.
  This assessment used `pdf_oxide` 0.3.78 and Burn 0.21.
- Final ponytail review approved; workspace check/test gates pass.

## Further work

- Measure large-corpus memory and publication cost before optimizing.
- Expand representative ranking tests for large and multilingual documents.
- Keep ML calls synchronous pending `concurrency-design.md`.

## Sources

- Prior user decisions: OpenCode session `ses_ece0ec838ffeqe85Iod81Mo7mu`.
- Scope correction: session `ses_eb8a3ce54ffeaukt97OrY6OF0o`.
- WIP/context reviews: `ses_eb8a3a36bffe1xaCi7PQ8jj6pa` and
  `ses_eb8a2f2f5ffe6MVM5vFps6OQFY`.
