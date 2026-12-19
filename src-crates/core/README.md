# akuna-core

Use Akuna from Rust without the CLI, HTTP server or bindings. The default
feature set provides configuration types and JSON/YAML loading. Choose
`keyword` for persistent plain-text indexing and search without ML dependencies.

```toml
[dependencies]
akuna-core = { path = "src-crates/core", default-features = false, features = ["keyword"] }
```

Adjust the path to your checkout. Use `indexing` for document extraction,
OCR and model-aware retrieval, or `full` for all capabilities. The CLI uses
`full`. Cargo combines features across dependencies. Enabling `extraction`
or live grep (`search`) also brings in ML for file detection. Configured
`Indexer::grep` needs `keyword` and `search`.

Run the [local search example](examples/local_search.rs) from the checkout.

```sh
cargo run -p akuna-core --features keyword --example local_search
```

The example uses Tokio and a disposable folder. For your own project,
supply an `AppConfig` or load one with `AppConfig::load_dir`. Resolve paths
against an absolute base and choose a data directory. Keep one `Indexer`
open per collection. Opening can block on the exclusive lease. Use
`try_open` to detect contention and drop the owner before reopening.

After `refresh`, inspect `failures` even when the call succeeded. Read
retained text with the Space and path from each search hit. Keyword
search needs no embedding checkpoint. Enabling embeddings or image OCR
can fetch model assets into the shared cache on first use.

For direct extraction, `ExtractionConfig::default()` returns metadata.
Set `return_content: true` for text. Use a Tokio runtime for async work.

## Switching builds

- `keyword` alone indexes UTF-8 files without NUL bytes as plain text,
  including markup. It performs no document parsing or OCR. Other binaries
  keep a searchable path. Invalid UTF-8 in a declared text file reports a
  failure. Look at `RefreshSummary::sources` or `Indexer::source_status`
  for name-only, stale and failed counts.
- ZIP folders use Space-relative paths like `pack.zip/docs/a.txt`. Members
  are read-only. `SourceReader::open_source` returns an `Original` holding
  a file handle or bounded in-memory bytes. The document exception for
  nested Office and EPUB originals requires document parsing support.
- Both builds use the same store. A full refresh re-extracts plain-text
  entries. A lightweight refresh preserves richer results for unchanged
  sources. Changed UTF-8 files are indexed as plain text.
- For a collection configured with `index.embedding_model`, explicitly set
  `SearchOptions.mode` to `Some(SearchMode::Keyword)` in a lightweight build.
  The default hybrid mode and similarity search require `indexing`.
  Saved text and keyword search remain available offline.
- Lightweight refresh and file mutations are blocked when a model is
  configured or the store contains model-backed entries. To intentionally
  remove vectors, set `index.embedding_model: disabled` and refresh with `indexing`
  or the CLI before switching to lightweight writes.

## Bundled materials

The source archive includes detection and OCR assets even when only
`keyword` is enabled. That build neither converts nor loads them.

- `src/detection/vendor` contains adapted Google Magika Rust sources
  (copyright 2024 Google LLC, [Apache 2.0](src/detection/vendor/LICENSE)).
  Changes cover module paths in `model.rs`, imports and derives in
  `content.rs` and `file.rs`, and removal of ndarray conversion in `file.rs`.
  The bundled `standard_v3_3` model matches the one in `magika` 1.1.0.
- `src/ocr/models/pp_ocr/assets` contains PaddlePaddle PP-OCRv6 recognition
  dictionaries. [The recognizer specification](src/ocr/models/pp_ocr/spec.rs)
  records the upstream repository and revision for each size.
