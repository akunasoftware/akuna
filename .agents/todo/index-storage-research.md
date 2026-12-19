# Index storage research

Date: 2026-10-19.
Status: user accepted SQLite + Tantivy and blocking publication/repair in Q9/Q10.
Decision: [ADR 0001](../../docs/adr/0001-index-storage.md).
Scope: synthesize five researcher findings, two focused rebuttals, and three split-store reviews, with key primary sources rechecked online.

## ACCEPTED FOUNDATION

**Use bundled SQLite through rusqlite as canonical storage, with Tantivy for lexical retrieval.**
When vectors are implemented, use statically linked sqlite-vec scalar distances over ordinary tables for filtered exact ranking.
Accepted subject to embedded-packaging and recovery proof; implementation is not yet complete.
The final reassessment below supersedes the historical libSQL baseline and initial implementation scope.

## Requirements and boundaries

- Persist extracted content and metadata with keyword retrieval now, without re-extracting sources for each query.
- Embeddings and vector retrieval are an accepted future requirement, not speculative scope.
- One local embedded engine is a preference, not a hard requirement; a dedicated lexical/vector pair is acceptable if its capabilities justify synchronization costs.
- Permissive FOSS, common OS/architecture support, and a small footprint remain requirements.
- Native C is allowed; an external server/runtime or second ML backend is not.
- Burn remains the sole ML stack; database vector arithmetic does not generate embeddings.
- User subsequently confirmed stemming/fuzzy and other advanced lexical capabilities
  are near-term requirements; engine choice must support them without replacement.
- Successful indexing must synchronize every enabled search store to the same
  completed content revision; rebuilds must restore synchronization.
- SQLite is canonical; missing/incompatible/behind Tantivy storage is automatically rebuilt on open, with tracing and searches blocked until repair succeeds.
- Metadata predicates must support path-contains, file type and future entry properties.
  Graphs are also wanted later; see [Grafeo assessment](grafeo-research.md).
- Fully embedded execution is a hard library-wide rule, not a preference that can
  be traded for a stronger external runtime or database/search service.
- Accepted `Space` shape is typed `local` with a required directory; future `s3`/`git` remain comments only.
- Project constraints and interview state come from `PRINCIPLES.md`, `CODESTYLE.md`, `ARCHITECTURE.md`, and [indexing.md](indexing.md).

## Historical recommendation and dissent — superseded

**Earlier proposal: local libSQL 0.10.0, using `default-features = false, features = ["core"]`, subject to acceptance and package validation.**
This was the recommendation before the user confirmed near-term advanced lexical needs.
The final accepted foundation supersedes this earlier proposal.
Its SQLite-derived storage, FTS5, and built-in vector retrieval offer the shortest credible single-engine path across present and accepted future requirements.[1][3][8]
This is a design judgment about implementation surface, not a measured speed, size, or reliability victory.
The initial researcher majority preferred bundled SQLite plus a future Rust exact scan; both focused rebuttal reviewers instead recommend libSQL.
Their decisive correction is that storing embeddings as BLOBs supplies storage, not distance calculation, filtered ranking, or nearest-neighbor retrieval.
libSQL already supplies those primitives, avoiding an application-owned scorer/top-k implementation or an additional vector extension.[3]
This does not establish a unanimous final vote among all five original researchers.

**Strongest dissent: bundled SQLite through rusqlite remains a credible baseline.**
It meets content/metadata and FTS5 requirements with upstream SQLite rather than a fork, and can later use a statically linked sqlite-vec extension.[5][6][7]
A Rust scan could also satisfy future retrieval, but then correctness, vector validation, scoring, and selection become project-owned work.
sqlite-vec avoids much of that work while retaining one database engine, at the cost of extension registration and a pre-1.0 compatibility surface.[7]
The dissent matters because upstream explicitly says libSQL is maintained while new features target the separate Turso rewrite.[4]
Choosing libSQL accepts that maintenance direction in exchange for useful primitives available today.
The expanded committee finds splits viable but no universal winner: two lexical/system reviewers conditionally favor Tantivy + USearch, while the vector reviewer favors LanceDB + Tantivy.
These are competing recommendations under the relaxed preference, not an accepted selection or measured superiority over libSQL.

## Primary-source evidence

“Verified” below means documentation/source inspection, not a successful workspace build or runtime test.

| Candidate           | Verified capability and license                                                                                                      | Limitation and assessment                                                                                                       |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------- |
| libSQL 0.10.0       | MIT, SQLite C fork with local Rust API; `core` excludes remote/replication/sync/TLS feature groups.[1][2][4]                         | Recommended configuration requires no network service; native packaging remains untested.                                       |
| libSQL search       | Bundled build source enables FTS5; SQLite documents BM25; libSQL documents exact distance functions and integrated DiskANN.[3][5][8] | Build-source check uses moving upstream source, not proof of the resolved 0.10.0 artifact.                                      |
| SQLite + rusqlite   | Public-domain SQLite, MIT wrapper, bundled compilation, FTS5/BM25 baseline.[5][6]                                                    | Vector BLOB storage alone does not provide vector retrieval.                                                                    |
| SQLite + sqlite-vec | MIT/Apache-2.0 C extension with static Rust linking and exact KNN retrieval.[7]                                                      | Pre-1.0; adds an extension rather than a second persistence engine.                                                             |
| Turso 0.8.3         | MIT Rust rewrite with exact vectors and experimental Tantivy-backed FTS.[9][10]                                                      | ANN indexing is roadmap work; active FTS cursors retain every visible segment in memory.                                        |
| Tantivy 0.27.0      | MIT embedded Rust BM25 engine with a compressed stored-document facility.[11]                                                        | Valid single-store keyword option, but built-in field/query surfaces lack vector/ANN retrieval; custom/plugin work remains.[12] |
| LanceDB 0.40.0      | Apache-2.0 native Rust library with FTS and vector search; manifests include Arrow/DataFusion.[13][14][15]                           | Table-oriented versioning/transactions and a broader dependency surface are less aligned with the simplest local store.[16]     |
| DuckDB VSS          | Official experimental HNSW extension for embedded DuckDB.[17]                                                                        | Disk persistence is experimental with documented crash-recovery data-loss/index-corruption issues.                              |

Turso and libSQL are different implementations; the Rust rewrite must not inherit libSQL's FTS maturity or DiskANN claims by association.[4][9]
Turso's 192 MiB retained-cache budget is explicitly not a live-memory bound, because a running FTS cursor keeps all visible segments resident.[10]
That source establishes a scaling concern, not a measured memory figure for this application's corpus.
LanceDB is a viable embedded alternative, not disqualified by its Python examples; official FTS docs include Rust usage.[15]
Its optional embedding integrations are unnecessary here and would need to remain disabled to preserve Burn-only inference.[14]
Arrow/DataFusion dependencies are verified; calling the resulting binary “heavy” is an inference until measured.[13][14]

## Dedicated lexical/vector splits

| Pair                     | Canonical record and rebuild path                                                                                                                                     | Assessment                                                                                                                                |
| ------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| Tantivy + USearch 2.26.4 | Tantivy stores complete text, metadata, stable ID, revision, and original embedding bytes when rebuild without inference is required; USearch is derived.[11][12][19] | Best lean split according to lexical/system reviewers, conditional on manageable snapshot/rebuild costs.                                  |
| LanceDB 0.40.0 + Tantivy | LanceDB stores text, metadata, vectors, explicit IDs and revisions; derive Tantivy from a pinned table version.[16][25][26]                                           | Vector reviewer's preferred split: richer canonical storage and integrated vector filtering, with Arrow/DataFusion and maintenance costs. |
| Qdrant Edge + Tantivy    | Edge stores canonical payload/content, vectors and revisions; Tantivy is derived.[21][22][28]                                                                         | Vector reviewer's runner-up: real embedded Rust integration, but beta and explicit lifecycle/optimization work.                           |

USearch is Apache-2.0 with native C++ Rust bindings, HNSW, exact search, quantized storage, custom metrics, `u64` keys, predicate filtering, and save/load/mmap-view APIs.[19][20]
Its Rust `filtered_search` is approximate; keyed callbacks require application-owned eligible-key state rather than an integrated metadata query engine.[19][20]
Treat USearch saves as snapshots, not WAL-backed transactional commits; add/remove APIs do not provide a durable incremental update protocol.[19][20]
Proposed recovery design: write a temporary/new generation, fsync files, validate it, atomically publish the generation reference, and sync directory metadata as supported by the target platform.
Record canonical revision/model/schema identity with the generation and rebuild on mismatch; this publication protocol is application work, not a USearch guarantee.
Full vector-generation rebuild is the simplest recovery strategy, but its time, temporary disk use, and duplicate resident generations can be expensive.
Keep original embedding bytes canonical when rebuilding must avoid inference, since quantized vectors cannot recover the original values.[29]
Lance's format provides table-level ACID/MVCC and versioned manifests, not a shared transaction with Tantivy.[26]
LanceDB primary-key metadata does not enforce uniqueness on ordinary writes; use controlled upserts/deduplication, and retain the pinned version until derived rebuilding finishes.[16][25]
LanceDB OSS requires explicit optimize/compaction and cleanup maintenance; its broader dependency surface remains verified but unmeasured in this workspace.[14][25]
Qdrant Edge is an Apache-2.0 published `qdrant-edge` Rust crate and in-process beta engine, requiring neither a service nor Python; server-only exclusion would be incorrect.[21][24]
Edge provides WAL-based recovery, explicit fallible flush, one open `EdgeShard` per directory, and synchronous caller-triggered optimization; Drop flush is best-effort.[22][23]
Its payload/vector storage can support the canonical role, but beta status, recovery, packaging and footprint still require validation.[21][22][28]
Chroma's official Rust integration is an HTTP client, not evidence of a supported embedded Rust engine integration, so it misses this deployment boundary.[30]

Tantivy's reasons to split are richer fuzzy queries, analysis, facets, and custom scoring, not exclusive access to BM25, phrases, prefixes, Boolean queries, or snippets, which FTS5 also provides.[5][11]
Neither faster lexical retrieval nor better relevance has been measured for the product.
USearch's distinct capabilities are custom metrics, keyed filter callbacks and mmap snapshots; none proves a smaller or faster deployed pair.[19]
LanceDB and Edge integrate metadata conditions into vector retrieval, unlike taking global libSQL `vector_top_k` candidates and then postfiltering, which can underfill eligible results.[3][27][28]
libSQL's exact filtered SQL query remains correct; integrated filtered ANN is a capability tradeoff, not evidence exact retrieval is inadequate.

### Consistency cost shared by every pair

- Choose one canonical store and make the other rebuildable; no third database is inherently needed for these designs.
- No pair offers a cross-engine transaction; commit canonical changes first, then synchronize the derived representation.
- Validate returned IDs and revisions against canonical state to reject deleted/stale hits, while recognizing this cannot recover omitted new records.
- A lagging derived index has incomplete recall; proposed “fully indexed” success must wait for durable synchronization and reader visibility in both engines.
- Crash repair, retry/idempotency, generation publication, and lag/error reporting are application responsibilities whose product semantics remain pending.
- These are proposed invariants, not implemented protocols or upstream guarantees of atomic hybrid retrieval.

## Historical libSQL baseline scope — superseded

- Start with content/metadata persistence and FTS5 keyword search only.
- Keep canonical content and its FTS representation transactionally consistent; external-content FTS tables require explicit synchronization.[5]
- Later, generate embeddings through existing Burn actors and use filtered exact SQL retrieval with `ORDER BY distance, id LIMIT k` for explicit tie-breaking.[3]
- Validate model identity, dimensions, encoding, and finite values at the storage/query boundary when vectors are introduced.
- Apply metadata filters before exact top-k selection; filtering an ANN candidate list afterwards does not guarantee the nearest k eligible rows.
- Do not add ANN now; consider DiskANN only after corpus-scale latency measurements justify approximate retrieval and its recall tradeoff.[3]
- No ORM, interchangeable-backend trait, vector implementation, or hybrid-fusion policy is needed in the first slice.
- One engine does not mean one physical file; SQLite WAL mode can create `-wal` and `-shm` sidecars.[18]

## Final committee reassessment

- SQLite owns stable entry IDs, content revisions, extracted text and arbitrary metadata properties.[5][6]
  Tantivy supplies the near-term lexical foundation without committing to application-owned fuzzy expansion.[11]
- Both run embedded, without an external runtime or database/search service.
  Graphs remain an accepted future direction; no graph implementation is proposed now.
- Future vectors use static sqlite-vec registration and supplied scalar distance functions over ordinary tables.[7][34]
  Apply SQL metadata predicates before exact ranking; no custom distance implementation or ANN is proposed.
- This favors upstream SQLite plus later extension integration over libSQL's maintenance direction.[4]
  It is a lifecycle judgment, not a measured size, speed or reliability advantage.
- Dissent: libSQL + Tantivy remains viable and avoids later vector-extension integration.[3]
  Its built-in vector operations may justify accepting fork maintenance; the committee is not unanimous.
- libSQL alone reduces engine count if fuzzy means bounded `fts5vocab` expansion → edit distance → expanded `MATCH` → BM25.[5]
  It owns lexical code, expansion caps and relevance policy; Porter vocabulary contains stems rather than original surface words.
  FTS5 already supports English stemming; spellfix1 would add extension/dictionary maintenance, not turnkey fuzzy search.
- Tantivy better fits richer compositional fuzzy requirements, but its fuzzy automaton query is constant-scored.[32]
  It does not automatically supply BM25 typo ranking; analysis/stemming and relevance policy still need acceptance.[33]
- SQL computes eligible entry IDs for arbitrary metadata predicates, including path-contains and file type.
  Released `FilterCollector<TopDocs>` can filter indexed/fast IDs before top-k.[31]
  This is not SQL pushdown; broad predicates can scan and materialize large eligible-ID sets.
- Accepted availability: queries may block during publication/rebuild and stay unavailable after partial failure until repair.
  Simple approach: SQL is canonical, Tantivy records its content revision, and explicit reader reload precedes success.
  Gate publication reads/writes and reject mismatched revisions until rebuild restores synchronization.
  There is no cross-engine transaction; continuous availability would require revisiting publication design.
- Grafeo's documented durability blockers remain; adding Tantivy would not cure them.
  Turso can disable FTS, so unused experimental FTS alone is not grounds for rejection; storage maturity remains a separate concern.
- Minimal pending proof: pinned embedded packaging/permissive licenses/platforms; stemming/fuzzy relevance and stable ties;
  composed pre-top-k filters including broad eligibility sets; failure/reopen/rebuild across revision boundaries and updates/deletes;
  static sqlite-vec ordinary-table filtered-distance integration; representative release-size, startup/RSS and query/indexing costs.
  No measurements or implementation proof were performed for this reassessment.

## Open choices and evidence limits

- Engine choice and blocking availability are accepted; complete the remaining design interview before implementation.
- Accepted scope: one SQLite/Tantivy pair per configured Index, shared across Spaces with owning-Space attribution.
- Accepted granularity: one entry per source file, retaining content and available structure/provenance; chunking deferred before embeddings.
- Accepted project relative-path anchor is the directory containing `.akuna/`; user-config base and multi-file provenance remain open.
- Accepted source identity: Space + relative file path, with content hash for change detection, no deduplication or rename tracking.
- Accepted file failures: trace error and continue, preserve previous entry, summary/nonzero status; incomplete scans must not imply deletion.
- Accepted traversal: configurable per-Space ignore/hidden/symlink behavior with search defaults; always exclude Index storage.
- Accepted Spaces have unique names independent of root paths.
- Accepted refresh is incremental by content hash, with deletion reconciliation only after a complete traversal of the relevant scope.
- Refresh must accept individual files/folders for a future watcher; watcher implementation is deferred.
- OCR is enabled by extraction defaults and configurable per Space.
- Accepted targeted folder/file refresh affects only that scope, including confirmed deletions; unavailable Space roots never cause mass deletion.
- Accepted extraction freshness includes source hash and extraction settings/version; lexical-analysis changes rebuild from retained text.
- Initial filter surface supersedes the earlier broad typed-filter plan: case-insensitive Space-relative path matching only, learning from fd.
  User selected full-relative-path glob syntax with `/` separators, component-local `*` and recursive `**`; matching stays case-insensitive.
  Broader property filtering is deferred, not required in the first search API.
- Accepted per-Index analysis defaults to Unicode tokenization/lowercasing, with explicit language stemming and consistent query analysis.
- Accepted CLI separates `index [--space NAME [PATH]]` refresh from `search TEXT`; target paths are Space-relative.
- User wants forgiving ranked human-text search, not strict all-terms with manual fuzzy by default.
  Accepted initial behavior includes partial-term and conservative automatic typo matches favoring stronger exact matches, without special syntax/manual fuzzy activation.
  Ranking composition requires relevance checks; semantic retrieval/reranking remain later scope.
- Accepted ordinary search fields include filename and extracted body; relative weighting needs relevance checks.
- Continue the interview on remaining config boundaries, result shape and relevance acceptance examples.
- Keyword query grammar, tokenization, ranking weights, result shape, and later hybrid fusion remain undecided.
- No project tests, benchmarks, footprint measurements, or platform/package validation were performed for this report.
- After acceptance, verify the selected dependency graph, retrieval primitives, permissive transitive licenses, and split crash-recovery protocol if applicable.
- Validate packaging on the agreed Linux/macOS/Windows and architecture matrix; upstream claims do not establish support for every target.
- Measure release-size delta, startup/RSS, ingest/update/delete and filtered-query latency on representative data before promising “tiny” or selecting ANN.
- Validate reopen/recovery and content/FTS consistency before relying on persistence; maintenance statements do not prove recovery behavior.
- Version-pinned sources below establish those snapshots; moving docs and `main`/`master` links establish only what was observed on the report date.

## Sources

[1]: https://docs.rs/libsql/0.10.0/libsql/
[2]: https://docs.rs/crate/libsql/0.10.0/features
[3]: https://docs.turso.tech/features/ai-and-embeddings
[4]: https://github.com/tursodatabase/libsql
[5]: https://sqlite.org/fts5.html
[6]: https://github.com/rusqlite/rusqlite
[7]: https://alexgarcia.xyz/sqlite-vec/rust.html
[8]: https://github.com/tursodatabase/libsql/blob/main/libsql-ffi/build.rs
[9]: https://github.com/tursodatabase/turso/blob/v0.8.3/README.md
[10]: https://github.com/tursodatabase/turso/blob/v0.8.3/core/index_method/fts/mod.rs
[11]: https://github.com/quickwit-oss/tantivy/blob/0.27.0/README.md
[12]: https://github.com/quickwit-oss/tantivy/blob/0.27.0/src/schema/field_type.rs
[13]: https://github.com/lancedb/lancedb/blob/v0.40.0/Cargo.toml
[14]: https://github.com/lancedb/lancedb/blob/v0.40.0/rust/lancedb/Cargo.toml
[15]: https://docs.lancedb.com/search/full-text-search
[16]: https://docs.lancedb.com/tables/versioning
[17]: https://duckdb.org/docs/current/core_extensions/vss.html
[18]: https://sqlite.org/wal.html
[19]: https://docs.rs/usearch/2.26.4/usearch/struct.Index.html
[20]: https://github.com/unum-cloud/USearch/blob/main/rust/lib.cpp
[21]: https://qdrant.tech/documentation/edge/
[22]: https://qdrant.tech/documentation/edge/edge-api/shard-lifecycle/
[23]: https://qdrant.tech/documentation/edge/edge-api/configuration/
[24]: https://docs.rs/qdrant-edge/0.8.0/qdrant_edge/
[25]: https://docs.lancedb.com/tables/update
[26]: https://lance.org/format/table/
[27]: https://docs.lancedb.com/search/filtering
[28]: https://qdrant.tech/documentation/edge/edge-api/reading-data/
[29]: https://github.com/unum-cloud/USearch
[30]: https://github.com/chroma-core/chroma/blob/main/rust/chroma/README.md
[31]: https://github.com/quickwit-oss/tantivy/blob/0.27.0/src/collector/filter_collector_wrapper.rs
[32]: https://github.com/quickwit-oss/tantivy/blob/0.27.0/src/query/fuzzy_query.rs
[33]: https://github.com/quickwit-oss/tantivy/blob/0.27.0/src/tokenizer/stemmer.rs
[34]: https://alexgarcia.xyz/sqlite-vec/api-reference.html

Tantivy's [query exports](https://github.com/quickwit-oss/tantivy/blob/0.27.0/src/query/mod.rs) were also inspected for built-in retrieval support.
sqlite-vec's [upstream README](https://github.com/asg017/sqlite-vec) confirms its pre-1.0 status; exact KNN is the supplied committee finding, not a new benchmark result.
