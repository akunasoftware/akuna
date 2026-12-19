# Grafeo storage assessment

Assessed 2026-10-19 through released source, committed tests and upstream issues.
Source inspection only; no builds, test execution or performance measurements were performed.
Durability, packaging and retrieval reviews all recommend against Grafeo as the canonical store now.
This is a research recommendation, not a storage choice or ADR approved by the user.

## Release scope

- Stable [v0.5.44][stable-release] was released 2026-10-04 at `2150b0fe171834bc618ffb8be18864ade7e0fd17`.
- Preview [v0.6.0-beta.1][beta-release] was released 2026-10-11 at `10200f2cbe3dc54369baedd17e2d8b91660bf141`.
- Both are actual releases, but the beta warns that its on-disk format may not survive later beta/final upgrades.

## Embedded fit, packaging and licensing

- Native Rust graph, BM25 and vector APIs run in-process without a database service or external language runtime.
- Optional `embed` activates `ort` and ONNX Runtime, so disable it and supply embeddings from Akuna's Burn-only stack ([features][features], [ORT dependency][ort]).
- The stable facade defaults to `embedded`, which includes search and single-file storage but not WAL ([features][features], [dependency defaults][stable-manifest]).
- Stable declares Rust `1.91.1`, while beta declares `1.99.0` against this workspace's `Cargo.toml` minimum `1.96.0` ([stable manifest][stable-manifest], [beta manifest][beta-manifest]).
- Core is Apache-2.0, but the selected transitive dependency/license closure has not been audited ([license][license]).
- Upstream's license policy permits MPL-2.0 and does not establish compliance with our permissive-only dependency policy ([deny.toml][deny]).

## Persistence and acknowledged-success boundary

- `new_in_memory()` is volatile, while `open(path)` and `with_config(Config::persistent(path))` provide persistent modes.
- Stable auto-detection selects a single checkpoint file for `.grafeo` paths and WAL-directory storage for new extensionless paths ([storage config][config]).
- Single-file storage uses a sidecar WAL when enabled, while WAL-directory storage retains the WAL as its only persistent data copy.
- Stable WAL-directory `wal_checkpoint()` only syncs and cannot discard history, so reopening replays accumulated logs ([directory tests][directory-tests]).
- Default durability is Batch at 100 ms or 1,000 records, with thresholds checked on writes rather than a guaranteed idle-time deadline ([defaults][defaults], [WAL implementation][wal-sync]).
- `Sync` requests fsync at commit, while Batch, Adaptive and NoSync can lose unsynced commits on OS crash or power loss.
- Stable single-file checkpoints sync a temporary image, rename it, sync the parent directory and install the image, requiring room for another database copy ([checkpoint source][checkpoint]).
- Committed tests exercise child-process exit without destructors, interleaved sessions and checkpoint interruption, rather than proving arbitrary power-loss safety ([transaction tests][transaction-tests], [checkpoint tests][checkpoint-tests]).
- Fatal blocker: stable transaction and direct-write paths finalize changes before WAL handling and only warn when WAL writes fail ([commit source][commit], [direct source][direct]).
- Beta retains warning-only WAL failure handling, explicitly acknowledged by its release warning and [issue #498][issue498].
- Recovery can warn on a damaged record, stop that segment and continue later segments, potentially applying transactions after missing predecessors ([recovery source][recovery], [issue #425][issue425]).
- The lead independently confirmed issues #498 and #425 OPEN through GitHub API on 2026-10-19.
- Stable also documents query writes after `compact()` bypassing WAL, while the beta addresses that particular path ([release notes][stable-release], [beta notes][beta-release]).

## Index maintenance versus atomic isolation

- Normal writes have incremental text/vector hooks for insert, property replacement, delete and label changes ([text tests][text-tests], [vector tests][vector-tests]).
- These hooks support immediate maintenance in ordinary sequential use, not a proven atomic graph-plus-FTS-plus-vector visibility boundary.
- Stable versioned property writes update shared indexes before commit, including with `temporal` enabled ([property source][property]).
- Upstream records dirty reads and snapshot lookups missing entries removed from current indexes in [issue #412][issue412].
- Beta still contains an ignored regression test stating that uncommitted deletes remove nodes from plain-store indexes, covering text and vector reads ([beta isolation test][isolation-test]).
- Separate database-direct calls commit independently, so a multi-call document indexing operation is not implicitly one transaction.
- Multiple sessions and conflict detection exist, but neither feature establishes snapshot-consistent searches under concurrent mutations.

## Auxiliary-index persistence and repair

- Do not characterize all search indexes as nonpersistent, because stable `.grafeo` checkpoints do persist default-graph text and unquantized vector index sections.
- Property indexes are recreated, while quantized vectors and named-graph search indexes are rebuilt from graph properties ([restore source][restore]).
- Missing or undecodable index contents can trigger rebuilding, but rebuild failures may only warn and leave an index absent while open succeeds ([restore source][restore]).
- Clean-close/reopen tests cover property, vector and text indexes, without proving every crash and concurrent-mutation combination ([persistence tests][persistence-tests]).
- Stable WAL replay explicitly ignores `CreateIndex` and `DropIndex`, so WAL-directory reopen and post-checkpoint index lifecycle are not equivalent to checkpoint restoration ([replay branch][replay]).
- Beta logs/replays index lifecycle and tests text-index options/results after crashes, improving this gap without fixing all durability bugs ([standalone source][standalone], [beta index tests][beta-index-tests]).
- Stable rebuild drops the old index first, while beta builds a replacement before installation and retains the old vector index on build failure ([stable rebuild][stable-rebuild], [beta rebuild][beta-rebuild]).
- Neither inspected rebuild API establishes an all-index repair barrier against concurrent document writes.
- Hybrid search can silently omit a missing search source, so successful results are not evidence that all enabled indexes exist ([search source][beta-search]).
- Application indexing success would need a consistent durable boundary for graph content, metadata, text and vectors that these releases do not establish.

## Retrieval and document shape

- Documents can initially be ordinary graph nodes with properties and no edges, leaving graph relationships for later requirements.
- Stable BM25 uses exact token-map lookups after lowercasing and stop-word removal, without a stemmer, fuzzy matching or positional postings ([tokenizer][tokenizer], [inverted index][inverted]).
- Beta adds three tokenizer kinds, custom stop words and BM25 parameters, but not stemming, fuzzy or positional retrieval ([beta options tests][beta-index-tests]).
- Beta deprecates arbitrary custom tokenizers because their behavior cannot be persisted and reopen would use the recorded built-in tokenizer ([custom tokenizer source][custom-tokenizer]).
- Therefore BM25 presence alone does not satisfy advanced lexical requirements.
- Vector filters support equality and operators, with `$contains` implemented as literal case-sensitive substring matching ([allowlists][search], [operator source][operators]).
- File-type equality and path substring predicates fit that surface, with allowlists computed before filtered vector search.
- Equality can use property indexes, while operator predicates scan candidates rather than gaining arbitrary indexed predicate support.
- Stable direct text/hybrid APIs lack filter arguments, while beta adds filtering before text top-k and hybrid fusion with regression coverage ([stable API][search], [beta filter tests][filter-tests]).
- Richer graph-query predicates remain distinct from guarantees of efficient arbitrary-predicate pushdown or exact filtered ANN top-k.
- BM25 and fusion collect scores in hash maps and sort by score alone, leaving equal-score order and a tied top-k boundary without a stable ID tie-break ([inverted index][inverted], [fusion][fusion]).
- Approximate vector search must not be represented as guaranteeing exact neighbors or a full `k` results.

## Schema/model evolution and reconsideration

- Schema/index commands are not transactional DDL, including in beta, and survive rollback of an enclosing data transaction ([standalone source][standalone]).
- Rebuilding a vector index reuses stored embeddings rather than regenerating them after an embedding-model change.
- Model identity/version, same-dimension incompatibility and coordinated re-embedding remain application-owned migration concerns.
- Beta migrates old databases on read-write open and preserves `.pre-0.6` copies, but older releases cannot read the migrated format ([beta release][beta-release]).
- Revisit after a released version reliably propagates WAL write/fsync failures and fails closed on non-tail corruption.
- Require demonstrated consistent durable search updates, including rollback, concurrent reads, deletes, reopen and repair across every enabled index.
- Require the needed lexical features or explicitly accept a dedicated Tantivy lexical index.
- Tantivy would address lexical capability, not cure Grafeo's canonical-store durability or cross-engine synchronization.

## Primary sources
[stable-release]: https://github.com/GrafeoDB/grafeo/releases/tag/v0.5.44
[beta-release]: https://github.com/GrafeoDB/grafeo/releases/tag/v0.6.0-beta.1
[features]: https://github.com/GrafeoDB/grafeo/blob/v0.5.44/crates/grafeo/Cargo.toml
[ort]: https://github.com/GrafeoDB/grafeo/blob/v0.6.0-beta.1/crates/grafeo-engine/Cargo.toml
[stable-manifest]: https://github.com/GrafeoDB/grafeo/blob/v0.5.44/Cargo.toml
[beta-manifest]: https://github.com/GrafeoDB/grafeo/blob/v0.6.0-beta.1/Cargo.toml
[license]: https://github.com/GrafeoDB/grafeo/blob/v0.5.44/LICENSE
[deny]: https://github.com/GrafeoDB/grafeo/blob/v0.6.0-beta.1/deny.toml
[config]: https://github.com/GrafeoDB/grafeo/blob/v0.5.44/crates/grafeo-engine/src/config.rs#L85-L138
[defaults]: https://github.com/GrafeoDB/grafeo/blob/v0.5.44/crates/grafeo-engine/src/config.rs#L140-L146
[directory-tests]: https://github.com/GrafeoDB/grafeo/blob/v0.5.44/crates/grafeo-engine/tests/wal_directory_checkpoint.rs
[wal-sync]: https://github.com/GrafeoDB/grafeo/blob/v0.5.44/crates/grafeo-storage/src/wal/log.rs#L348-L397
[checkpoint]: https://github.com/GrafeoDB/grafeo/blob/v0.5.44/crates/grafeo-storage/src/file/manager.rs#L500-L589
[transaction-tests]: https://github.com/GrafeoDB/grafeo/blob/v0.5.44/crates/grafeo-engine/tests/wal_transaction_groups.rs
[checkpoint-tests]: https://github.com/GrafeoDB/grafeo/blob/v0.5.44/crates/grafeo-engine/tests/checkpoint_replay.rs
[commit]: https://github.com/GrafeoDB/grafeo/blob/v0.5.44/crates/grafeo-engine/src/session/mod.rs#L4215-L4286
[direct]: https://github.com/GrafeoDB/grafeo/blob/v0.5.44/crates/grafeo-engine/src/database/direct.rs#L448-L488
[issue498]: https://github.com/GrafeoDB/grafeo/issues/498
[issue425]: https://github.com/GrafeoDB/grafeo/issues/425
[recovery]: https://github.com/GrafeoDB/grafeo/blob/v0.5.44/crates/grafeo-storage/src/wal/recovery.rs#L260-L292
[text-tests]: https://github.com/GrafeoDB/grafeo/blob/v0.5.44/crates/grafeo-engine/tests/text_index_mutations.rs
[vector-tests]: https://github.com/GrafeoDB/grafeo/blob/v0.5.44/crates/grafeo-engine/tests/vector_incremental.rs
[property]: https://github.com/GrafeoDB/grafeo/blob/v0.5.44/crates/grafeo-core/src/graph/lpg/store/property_ops.rs#L299-L340
[issue412]: https://github.com/GrafeoDB/grafeo/issues/412
[isolation-test]: https://github.com/GrafeoDB/grafeo/blob/v0.6.0-beta.1/crates/grafeo-engine/tests/compacted_search_skips_deleted.rs#L404-L453
[restore]: https://github.com/GrafeoDB/grafeo/blob/v0.5.44/crates/grafeo-engine/src/database/sections.rs#L233-L440
[persistence-tests]: https://github.com/GrafeoDB/grafeo/blob/v0.5.44/crates/grafeo-engine/tests/index_persistence.rs
[replay]: https://github.com/GrafeoDB/grafeo/blob/v0.5.44/crates/grafeo-engine/src/database/mod.rs#L1279-L1282
[standalone]: https://github.com/GrafeoDB/grafeo/blob/v0.6.0-beta.1/crates/grafeo-engine/src/database/standalone.rs#L1-L17
[beta-index-tests]: https://github.com/GrafeoDB/grafeo/blob/v0.6.0-beta.1/crates/grafeo-engine/tests/text_index_options.rs
[stable-rebuild]: https://github.com/GrafeoDB/grafeo/blob/v0.5.44/crates/grafeo-engine/src/database/index.rs#L367-L486
[beta-rebuild]: https://github.com/GrafeoDB/grafeo/blob/v0.6.0-beta.1/crates/grafeo-engine/src/database/index.rs#L675-L805
[beta-search]: https://github.com/GrafeoDB/grafeo/blob/v0.6.0-beta.1/crates/grafeo-engine/src/database/search.rs#L290-L350
[tokenizer]: https://github.com/GrafeoDB/grafeo/blob/v0.5.44/crates/grafeo-core/src/index/text/tokenizer.rs
[inverted]: https://github.com/GrafeoDB/grafeo/blob/v0.5.44/crates/grafeo-core/src/index/text/inverted_index.rs#L26-L199
[custom-tokenizer]: https://github.com/GrafeoDB/grafeo/blob/v0.6.0-beta.1/crates/grafeo-core/src/index/text/inverted_index.rs#L153-L162
[search]: https://github.com/GrafeoDB/grafeo/blob/v0.5.44/crates/grafeo-engine/src/database/search.rs
[operators]: https://github.com/GrafeoDB/grafeo/blob/v0.5.44/crates/grafeo-core/src/graph/lpg/store/search.rs#L232-L270
[filter-tests]: https://github.com/GrafeoDB/grafeo/blob/v0.6.0-beta.1/crates/grafeo-engine/tests/search_filters.rs
[fusion]: https://github.com/GrafeoDB/grafeo/blob/v0.6.0-beta.1/crates/grafeo-core/src/index/text/fusion.rs
