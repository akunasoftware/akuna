# Local verification • 2026-12-20

Clean starting point `grep` at `b8cd61a`. Linux x86-64, Nix devshell,
Rust 1.96. The old debug binary exposed obsolete commands. Rebuild before
testing. The sibling checkout was read only. See [decisions and review](indexing.md).

## Current checklist • branch `grep`

### Workbook and ZIP verification • after `e94ba88`

- [x] Checked prior aggregate evidence against the error mapping only.
  No owner documents, filenames, logs or extra corpus scans for diagnosis.
  Both XLSX results were `Office failure`. The wrapper labels all workbook
  failures `office_oxide`, including local checks made before the engine.
  The mapper retained only a broad class. Synthetic missing directory,
  missing workbook content type, missing sheet data and missing shared
  string each collapsed to that class. The encrypted-package guard mapped
  to `Office encrypted`. Neither exact cause nor a producer can be inferred.
- [x] The prior stale ZIP reported `missing ZIP directory`. That build
  found no end-of-central-directory signature in the final 65,557 bytes.
  Truncation, non-ZIP input and an empty placeholder can all do this.
  A valid empty ZIP has a directory footer. Keep the previous record and
  subtree stale on this error. New readable failures remain path-searchable.
- [x] Disposable, verified private namespaces and checked storage as below.
  Public wheel setup separate, SHA-256 checked. No dependency changes.
  openpyxl 3.1.5 and XlsxWriter 3.2.5 generated ordinary, constant-memory
  and chart-sheet workbooks. Also varied namespaces, prefixes, optional
  fields, empty cells, shared strings, numeric padding and ZIP comments.
  Eight of eleven initially succeeded. All eleven passed after validating
  internal chart sheets then skipping drawings, trimming only scalar XML
  whitespace, and excluding impossible footer starts in the last 21 bytes.
  The three original synthetic errors mapped to parse or truncation, so
  these fixes do not establish the causes of the two preview failures.
- [x] Synthetic negative controls rejected external chart targets, wrong
  chart content types and malformed chart XML. Empty ZIP, Info-ZIP,
  streamed entries, maximum comment and embedded short signature passed.
  CLI reopen and snapshot HTTP search returned exact stale and failed
  paths. Repeated invalid scans retained previous searchable member text.
  Ran `cargo test --locked -p akuna-core --all-features --lib visible_spreadsheet_cells`,
  `cargo build --locked --profile perf -p akuna` and both smoke scripts
  with and without `--models`. All passed.
- [x] Test Steward (173) approved the malformed chart case with all prior
  assertions intact. Security (147) cleared workbook validation, ZIP
  bounds and filtered downloads. These were independent source reviews.
  `./build/scripts/ws-check.sh` passed offline with the same four yanks
  and unused license exception. `./build/scripts/ws-test.sh` passed 160
  (11 app, 1 config, 110 core, 18 doctests and 20 keyword-only tests).
  Zero failures. One pre-existing manual Magika parity ignore. No FFI changes.
- [x] Code `1902436b3d9608efd96be79c8821de3666b476bb`. Checked preview
  ownership, config and private store mounts, idle state, previous build
  and loopback sockets. Staged independently with rollback, stopped
  gracefully and restarted on the same store. Running SHA-256
  `e0211c249f8b5e5e07d47e44df1f3dce1db43e5f261e2359bb11e24e7dd5bb14`.
  Root 307 to /web, localhost /web 200, served JS and CSS matched.
  After normal reconciliation the two live Spaces still reported 865
  records and 4,259 chunks, embeddings enabled. Ready, idle and degraded,
  six skipped, two failed and one stale. Aggregate counts unchanged.
  No new source probes, log inspection or diagnostic rescans. The exact
  two workbook causes remain unavailable from permitted metadata.

### ZIP folders, worksheet extraction and file availability • after `a555856`

- [x] Owner decision supersedes type exclusions. Keep every permitted path,
  including PFX/P12 names. No purge. Filters govern visibility and access.
  One read-only ZIP layer, same paths on HTTP, MCP, live grep and retained
  search. A positive file glob can descend without granting the container.
  The whole download requires both root checks and every member. Actual
  Office/EPUB structure gates original-file exceptions. Limits in README.
- [x] Private namespaces, disposable project, HOME, XDG, temp and checked
  storage as below. Shared assets read only, Cargo offline. Rebuilt Vite
  assets with `npm run build` and compiled `cargo build --locked --profile
  perf -p akuna`. Focused `cargo test --locked -p akuna-core --all-features
  --lib visible_spreadsheet_cells` passed. Tested v1 to v2 with a stopped
  synthetic SQLite fixture, then search, unchanged refresh, reopen and
  integrity check. The new schema requires a stopped backup for rollback.
- [x] `python3 build/scripts/smoke-local.py "$BIN"` and `smoke-shared.py`
  cover ZIP listing, direct denials, original bytes, sibling CRC failure,
  scoped stale/failed counts and recovery, filtered paths and snapshots.
  The model-enabled synthetic snapshot returned real results for four
  queries in keyword, similarity and hybrid modes (12 runs). No fabricated
  passages. The permissive file policy cannot identify arbitrary secrets.
- [x] Additional synthetic probes used the XML fixture in extraction/tests.rs.
  Compared a workbook, a renamed workbook and a ZIP containing the workbook
  byte for byte. Six requests for marker-only impostors under ZIP, XLSX,
  binary and member paths returned 403, including the outer ZIP.
- [x] Capacity probes used a single repeated shared string, disabled models
  and direct SQLite lengths of saved text plus extraction JSON. Eight
  workbooks with 920 references to a 10,800-byte string each retained two
  bodies, six name-only entries. Replacing one member with bad CRC kept
  its last text and 59,626,346 bytes total. Repeat damaged and repaired
  scans each had zero updates. Two workbooks swapping 600 and 1,500 rows
  of 9,000 bytes originally lost one body for one scan. Reserve old bodies,
  reconsider early overflows after siblings release space, then embed.
  Both now fit on first refresh. Four workbooks changing from 300,700,700,700
  to 900,700,300,500 rows retained 64,814,265 bytes. All four text hits
  present immediately and on repeat, zero repeated updates. Limit is
  67,108,864 bytes for extracted output, not process memory or vectors.
- [x] Isolated Electron Chromium at 1280, 390 and 320 px. Reviewed 15
  synthetic captures under `target/isolated-storage-U4U5OMt7/reader-evidence/archive-final/`.
  Checked filtered and eligible ZIPs, permitted member, filename search,
  Escape focus after a two-button ZIP row and no duplicate name-only label.
  UX (158), Architecture (208), Security (141) and the designated Test
  Steward (159) approved. Quality (196) closed the final ordering issue.
  The malformed-package and large-workbook probes were external synthetic
  checks. No live data used for tests or screenshots.
- [x] Both smoke scripts passed with and without `--models` after the
  ordering fix. First workspace check caught a feature-specific unused
  import. Matched its guard to the two consumers. Standalone `search`
  and `search,keyword` checks passed. `./build/scripts/ws-check.sh` passed,
  cargo-deny offline on snapshot `5b2b7853b` with four existing yanks and
  one unused license exception. The first test gate exposed failed CLI
  discovery on a minimal health response. Default absent availability
  counts on input. The unchanged `wait_for_ready_and_retry_only_reads`
  regression passed in isolation. The next full pass caught a name-only
  row after a swapped ancestor failed the checked open (1 file, expected
  0). Require a checked handle before admitting any new row, including
  name-only files. The unchanged `swapped_source_and_hard_link_cannot_enter_index`
  test then passed. No diagnostic or test suppression.
- [x] Final `./build/scripts/ws-check.sh` and `./build/scripts/ws-test.sh`
  passed in the same sandbox. 11 app, 1 config, 110 all-feature core,
  18 doctests and 20 keyword-only indexing tests passed. Zero failures.
  One existing manual Magika ORT parity test ignored. No FFI changes.
  Build SHA-256 `598bb568c0605cc9cefcea883f2f39eb4f5b045180d1b8d7dedc69491eeb8c7a`.

- [x] Delivered on `grep` at `da3bb1c13822b9372965b2aba4ac3c2eb562e06c`.
  Reran both smoke scripts with and without cached models on the final
  executable. All four passed. Left the existing owner YAML unstaged.
- [x] Checked preview ownership, executable and mount identity, effective
  configuration and idle state. Staged independently, stopped gracefully,
  copied the stopped private version 1 store for rollback, then started
  the verified build against the same private store. Executable and
  embedded JS/CSS matched. Loopback only, port 9876 on IPv4 and IPv6,
  root 307 to /web, localhost /web 200. Two live Spaces, embeddings on.
- [x] Normal warm reconciliation was active at 51 s and settled by 55 s
  after startup. These are sampling bounds for this run. Ready, degraded,
  865 records (previously 839), 4,259 chunks with 4,259 nonempty vectors.
  Of 865, 834 had text, 20 had empty text without a status, six were
  explicitly name-only, two archive roots, two failed and one stale.
  The two archive roots had 19 indexed members in total, 16 with text,
  three name-only. These members are included in the totals. Six skips
  split equally among name only, no extracted text and unsupported format.
- [ ] Two workbook extraction failures and one stale archive remain. The
  archive reader reported a missing ZIP directory. The sanitized host log
  established the Office engine for both workbooks, not the precise cause.
  No inference of encryption or corruption. No real source inspection or
  extra scan. Further diagnosis needs safe error categories or equivalent
  disposable examples. Counts came from scoped health and aggregate-only
  queries against the owned preview's private store mounted read only in
  a separate namespace. No owner files, network or binding settings changed.

### Long document checkpoints • after `9096707`

- [x] Reproduced the risk suggested by the earlier live 44 s counter gap.
  The live counter stayed at 633 from seconds 161 through 205. The
  synthetic case demonstrates one possible cause. No live load test.
- [x] Core uses the same ordered model batches of 32 for new content and
  retained migration. Multithreaded progress mode runs one long-document
  batch at a time with a shared immutable model. The storage owner serves
  committed reads while waiting, checks cancellation and invalidation,
  and joins any active inference before returning. No second writer.
  The Space-scoped embedded count can advance before publication.
  Tokenization, one in-flight batch, small single-batch files and storage
  publication can still delay cancellation. No hard latency guarantee.
- [x] Synthetic reproduction with `cargo build --locked --profile perf -p akuna`
  in the private sandbox below. CPU Flex, cached MiniLM-L6, OCR off.
  Use `isolated_project` from `build/scripts/smoke-local.py` with `--models`.
  Save one file containing `amber harbor`. Build another with
  `' '.join(['bright coastal guide with quiet water and green hills near port']*2150)+' distant lighthouse'`.
  For migration run `index` with both files and embeddings disabled, then
  omit the model. For ingestion run `index` on the anchor with Auto, then
  add the long file. Launch `serve --listen 127.0.0.1:0`. Signal only that
  child at 1.4 s during preparation or indexing, verify graceful exit,
  descriptor removal and unchanged ordered SQLite chunks, then restart.
  At 1.4 s request keyword amber and indexed and live root directories
  concurrently, sampling health every 80 ms, at most six reads per lane.

  | Operation | Retained before → after | New file before → after |
  | --- | ---: | ---: |
  | Longest sampled keyword read | 6419 → 45 ms | 7099 → 44 ms |
  | Longest sampled indexed directory | 6419 → 33 ms | 7106 → 39 ms |
  | SIGINT to clean exit | 7.039 → 1.517 s | 6.786 → 1.316 s |
  | Complete run with probes | 7.900 → 8.545 s | 8.529 → 8.457 s |
  | Peak process RSS | 438852 → 412432 KiB | 431356 → 400332 KiB |

  Single matched samples against `c6a3e79`. Before, only one blocked read
  per saved lane fit. Batch boundaries alone still left a 4.77 s queue.
  With the shared extraction wait loop all 24 saved reads returned during
  inference. Live reads ≤1.9 ms and health ≤2.79 ms after. No throughput
  gain claimed. Both paths published all 107 vectors. Exact SHA-256 of
  ordered Space, path, ordinal, offsets and vector bytes across builds
  `f2a2c8408454c963119954233d23109e009a49184b2d11b66e4db3bf409c1b05`.
  Keyword and similarity responses for lighthouse matched exactly.
  Reopen reported two unchanged files and the same digest.
- [x] Test Steward approved `interrupt_embedding_inside_one_retained_file`
  with no conditions. Source removed after initial publication. Checked
  saved folder and keyword access during migration, cancellation before
  completing the file, original chunk count and text after reopen.
- [x] Code `905bb7cc5d18bfeca18d32b85e3e710aac0777e9`. Quality cleared
  the inference change. Performance recommended preserving batch geometry.
  UX acceptance of the previous reader stands. Rebuilt the embedded UI
  with Vite. No new visual review of the added progress counter.
- [x] Ran both workspace gates in the same isolated environment as below.
  `ws-check.sh` passed with four existing yanks and the unused license
  exception on cached RustSec `5b2b7853b`. `ws-test.sh` passed 159
  (11 + 1 + 109 + 0 + 11 + 7 + 20), zero failures, one existing manual
  Magika ignore. No FFI changes. The optimized build passed local and
  shared smoke scripts with and without `--models`. A second run sampled
  at one-second intervals from 1.4 s through 6.4 s. All 24 saved reads
  completed during inference in ≤43.9 ms. Live ≤1.4 ms. SIGINT 1.520
  and 1.518 s. Total 8.799 and 8.697 s. Same digests and clean reopen.
- [x] Replaced only the owned preview after verifying its PID, inactive
  progress, exact config mount, private storage and loopback sockets.
  Kept prior executable for rollback. PID 68872 at handback, SHA-256
  `b68f2f173759a702c58c2281e392daa4b2fcda77af6c79bdfd6bb904cc3205f7`.
  Running binary and served JS/CSS matched. Root 307 to /web, localhost
  200. Same two live Spaces, 839 files, 4,209 populated vectors, 384
  dimensions, one fingerprint. Ready, idle and degraded as before.
- [x] Normal restart only. Filter validated with a synthetic ZIP. Kept
  only sanitized detection categories and counts. Model label by extension
  for unsupported failures was ZIP × .zip (2), XLSX × .xlsx (2),
  ODT × .odt (1), GIF × .gif (1), CRT × .pfx (1). Last pair is a possible
  type mismatch. No file inspection to establish ground truth. No
  detector or parser execution errors in those seven. Dispatch in
  `extraction/document.rs` has no extractor for those detected types.
  One .zip row retained both before and after, missing type metadata and
  pipeline. No retained rows for the other four extensions. Aggregates
  cannot attribute the ZIP row to a failure or prove its freshness.
  Recommend visible skips for known generic archives, separate warnings
  for stale retained results and degradation for real processing errors.
  Document formats merit separate support decisions. No policy change.
- [x] Coeus check. KVM guest loopback 127.0.0.1 and ::1 only. Guest
  `getent ahostsv4 coeus` returned no record. With forced guest loopback
  resolution, Host coeus:9876 returned 403. Origin http://coeus:9876 on
  localhost also returned 403. The remote-peer guard test passed even with
  spoofed forwarding headers. Runtime and Security concurred. The guest
  cannot verify the host's listening address, forwarding or phone DNS.
  Use an authenticated private tunnel to host localhost or shared HTTPS
  hosting with identity checks. No trusted LAN proxy, config, firewall or
  listener changes. No release, publication or push.

### Integration reopened after `aec4c3b`

- [x] Reconciled the interrupted run. One owned optimized preview on loopback
  9876, no remaining test runner. Owner-authorized YAML, two writable Space
  mounts, YAML and models read-only, dedicated private preview storage.
  No real mutations for tests. Synthetic demo below is historical.
- [x] Baseline preview completed, degraded with seven source failures.
  Read-only aggregate diagnostics over the preview's retained pipeline
  recorded 839 files. Detection 7.31 s, parsing 8.03 s, recognition 1320.05 s
  across 279 calls, median 4092 ms, p95 13369 ms. 285 images with 191
  distinct source hashes. Mixed historical builds, not a wall-clock benchmark.
  CPU Flex, no graphics device or mapped Vulkan driver. No embeddings.
- [x] Test Steward approved tied-file pagination including 31 offset,
  offline folders, nested HTTP/MCP parity and access denial. UX provisional
  assent. Akuna Performance is the continuing read-only performance reviewer.
  Private thread references stay out of this repository.
- [x] Synthetic Chromium at 1280, 390 and 320 px. Independent siblings,
  escaped CSV download, source/preview, code, diagnostics, 61 results,
  image OCR and zero live requests from snapshots. A delayed old listing
  reproduced stale results, then converged on the new revision. Initial
  10,000-child display dropped from 807 ms to 51 ms with 100 rows.
- [x] Ongoing reviewers are Akuna Performance, UX, Code Quality and the
  designated Test Steward. Steward approved staging and cookie coverage,
  deterministic keyword and separate Auto fixtures, ordered BM25 scores,
  OCR reuse with provenance, and interrupted 175-file warm rename recovery.
  Quality pass 6 clear. UX approved desktop and mobile. Reviews read-only.
- [x] Private mount, PID and network namespaces, loopback only. Resolved
  disposable project, storage, HOME, XDG and temporary paths per child.
  Source tree, registry and shared model hub read-only. No browser or
  mutation test touched the owner preview. VM reboot required restoring
  the prior verified baseline from its independent copy.
- [x] Optimized CPU runs, same synthetic fixtures and model cache. Serial
  OCR dominated. Old sibling used four workers and plain Kreuzberg output,
  with different quality settings and unknown equivalent OCR coverage.
  For six unique plus three duplicate 1920×2200 images with 32 lines each,
  serial 18.64 s / 492 MiB, per-Space reuse 13.42 s / 494 MiB, two in
  flight 13.07 s / 872 MiB, both 8.75 s / 870 MiB. Identical text and
  structured parts digests (51010c1757 and 7da189fdaa75 prefixes).
  No wider pool. A running OCR call must finish before shutdown.
- [x] Separate mixed 60 text/code plus two small OCR files. Debug baseline
  cold 12.95 s, optimized baseline 1.12 s, final sample 1.49 s. No claimed
  speedup for this mix. Reindex p95 in ms for catalog/live/file/indexed
  reads was 541/1003/1003/540 with only one or two samples per endpoint
  before, then 1.84/2.58/2.48/21.23 over 20 each. Independent live reads,
  bounded preparation, serialized publication. No extrapolation to owner
  wall time or claim that seven failed items account for hours.
- [x] Five optimized runs with 2,000 × 8 KiB text files, disabled embeddings.
  Median cold/warm/one replacement/full reconciliation of 200 edits in ms
  went from 502/102/236/237 to 283/48/165/187. Targeted single edit 139 ms
  via index --space Docs section-00/paper-0000.txt. Watcher convergence
  393 ms including debounce. Discarded 52 ms prototype. Deleted postings
  changed BM25 scores in five of six queries and ordering in one. Append
  only for additions, rebuild on replace/delete. All six matched clean
  SQLite rebuild after reopen. Repair advances scoped publication revisions.
  Only an empty Space publishes early. Interrupting a resumed partial fill
  retains committed work but can require preparing the remaining files again.
- [x] Cached MiniLM-L6 and BGE pair, embedder alone (rank fusion), empty
  cache (lexical), disabled, explicit overrides, and missing cache with
  existing vectors. Auto never downloads. Timed migration used 256 × 512
  words and one OCR image. 769 vectors in 71.91 s, first committed lexical
  response 655 ms, 255 reads p95 206 ms, peak 212728 KiB. Catalog matched
  metrics, retained extraction JSON identical. Mid-migration SIGINT 314 ms,
  exit 0, unchanged store, restart converged. Removing a Space with an
  incompatible fingerprint left independent hybrid results usable. Restoring
  it showed degradation only to authorized readers through unrelated updates.
  Restoring the matching fingerprint recovered without changing vector bytes.
- [x] Chromium evidence in target/isolated-storage-U4U5OMt7/reader-evidence/
  under before, final, cold and sessions. 1280/390/320 px. CDP verified local
  DejaVu Sans and Sans Mono. Search result 35 of 65 retained page/focus
  through publication. Independent draft, Back, nested scroll restored at
  490 px. Delayed reorder kept result 5 then 6 until close. Synthetic broker
  session replacement and logout while both live responses stalled returned
  409 on health, cleared the viewer and tree, and rejected stale replies.
  Root plus five branches each listed twice across revisions 0/1/2/4,
  including final convergence after an external create. First painted row
  observed at 78 ms desktop and 83 ms mobile during cold indexing.
- [x] Integration commit `c6a3e7905901bf53e885c3699962c20364a60510`.
  Vite via `npm run build` on a disposable copy. Rust `cargo build --locked
  --profile perf -j6 -p akuna`. Standalone mounted source copy excluded
  project config, stores and environment files. Before starting children,
  verify private namespaces, loopback only, disposable resolved paths and
  read-only model cache as above. Run these in that sandbox only.

  ```sh
  BIN="$CARGO_TARGET_DIR/perf/akuna"
  for script in build/scripts/smoke-{local,shared}.py; do
      python3 "$script" "$BIN"
      python3 "$script" "$BIN" --models
  done
  ./build/scripts/ws-check.sh
  ./build/scripts/ws-test.sh
  ```

  Both smoke variants passed. Both gates passed. Offline cargo-deny with
  --disable-fetch and cached RustSec `5b2b7853b` reported four existing
  yanks and an unused license exception. Test groups 11 + 1 + 108 + 0 +
  11 + 7 + 20 = 158 passed, 0 failed, 1 existing manual Magika parity
  ignore. No FFI changes. No push or publication.
- [x] Owner preview gracefully replaced after verifying PID, executable,
  loopback sockets, exact YAML mount and private store. Prior independent
  executable kept for rollback. PID 39274 at swap, executable SHA-256
  `313ec1df0b80a45167648f18d4f23c5866f297a55aac4e35fe5f3bbeebeadedb`.
  GET /web 200, HEAD / 307 to /web, embedded JS and CSS byte-identical.
  IPv4 and IPv6 loopback only. Both configured Spaces writable, owner YAML
  unstaged. No test writes to owner sources. Separate transient user unit,
  no boot persistence. No forwarding tested beyond VM loopback.
- [x] Live aggregate handback. Omitted model, complete cached MiniLM-L6
  and BGE reranker-base, no MiniLM-L12. Full uses the cached pair. Verified
  the pair with synthetic queries only. No real-content searches or tests.
  Live preparation reached 450 files at 106 s. At 636 files the old 839
  lexical chunks were still intact, no partial vectors. Final reconciliation
  observed between 292 and 302 s from launch, two Spaces, 839 files,
  4,209 chunks, all 4,209 with 1,536-byte vectors (384 float32 values),
  one fingerprint. Peak RSS 481108 KiB. These are in-place migration
  measurements, not cold ingestion. Readiness stayed true. Health degraded
  after reconciliation. The diagnostic filter counted seven source errors,
  all "No extractor available for this file type". No raw output retained.
  Extraction and embedding fingerprints include the package version.
  Revisit on version changes. No evidence of model failures. Retries are not
  evidence of a completed extraction. No unsupported files discarded.
- [x] Working tree after notes commit expected to contain only the existing
  unstaged owner YAML, including the two authorized read/write settings.
  No private names, queries, paths or credentials in captures or notes.

- [x] `bed12be` demo handback. Checked the running executable against
  the independent staged copy and locked app build. The transient user
  service owns only `127.0.0.1:9876` and `[::1]:9876`. Bare `serve`,
  private synthetic `/tmp/project/.akuna/config.akuna.yaml`, no server
  overrides, explicit `/tmp/project/store`. All demo input hashes matched.
  Healthy, root redirected to the reader, 10 files in three Spaces and
  four cobalt matches. No boot persistence, restart policy or scheduler.
- [x] Fresh packaged keyword consumer at `bed12be`. See the independent
  resolution check below. No dependency or release policy changes.

- [x] Environment-aware listeners after `c01b517`. Steward approved the
  final ownership, discovery, override and config coverage. Offline
  `./build/scripts/ws-check.sh` and `./build/scripts/ws-test.sh` passed
  (154 passed, zero failures, one existing manual Magika ignore, same
  four yanks and license exception at RustSec `5b2b7853b`). No FFI changes.
  Both `python3 build/scripts/smoke-{local,shared}.py` scripts passed with
  the locked debug binary in disposable private filesystem/PID/network
  namespaces. Shared HTTP and MCP checked the resource port and denied
  mismatches. Local wildcard tests injected nonlocal and missing peers
  with spoofed forwarding headers. No external traffic or real gateway.
- [x] Private Linux socket probes used `serve` with no flags, an empty
  `container` variable and each container marker separately. Checked
  /proc TCP listeners on loopback vs wildcard v4 and v6 at 9876. Cgroup
  detection reviewed against legacy source. Repeated with port zero,
  duplicate localhost addresses, snapshot wildcards and IPv4/IPv6
  `--listen` overrides. Verified HTTP root 307, web, MCP initialize, CLI
  search via loopback discovery, SIGINT cleanup, occupied second socket
  rollback and invalid origins. IPv6-disabled hosts and host forwarding
  remain untested.

- [x] Reader entry point after `a7f8abd`. The old demo returned 404 at
  `/`. In isolated live and snapshot runs, local, public and authorized
  shared GET and HEAD returned 307 with fixed `Location: /web`. Following
  GET reached the reader with 200. Redirect-like parameters were discarded.
  Foreign Host and Origin, invalid tokens and anonymous private requests
  stayed denied. POST returned 405 and unrelated paths returned 404.
  Offline `ws-check.sh` and `ws-test.sh` passed. 152 tests passed, zero
  failed and the existing manual Magika parity test remained ignored.
- [x] Integrated code `df327d5`. Final offline `./build/scripts/ws-check.sh`
  and `./build/scripts/ws-test.sh` passed. 152 passed, zero failures, one
  existing manual Magika ignore. This includes 18 keyword-only tests.
  Same four yank warnings and unused license exception. No FFI changes.
  Local smoke and shared smoke with and without cached models passed.
  No remaining committee blockers. Only the owner's pre-existing project
  config remains unstaged after the notes checkpoint. No push or release.
- [x] Rechecked the isolated demo on VM loopback at handback. The same
  process held 9876, health was ready without degradation, `/web` loaded
  and all three synthetic Spaces, ten files and four cobalt hits remained
  available. Left that requested demo running. All test hosts stopped.
- [x] Storage, discovery, WAL recovery and contention (`84be9b5`, `37525f1`),
  watcher catch-up and real Linux queue overflow (`1b391b0`, `b984862`).
  See measured scenarios below. Discovery now drops under the lease.
- [x] Original mark and favicon (`44d8eaa`), synthetic root and nested
  lockfile exclusions (`598dc1a`). Later owner config edits remain local.
- [x] Live and indexed trees, viewer tabs, downloads, code coloring and JSON
  diagnostics, Full/lexical/semantic choice and measured traces (`fd18e3a`).
- [x] Independent Rust library and keyword-only dependency checks recorded
  below. Keep hosting, signals and broker I/O in the app.
- [x] Trusted home paths (`923d085`). With a temporary project and separate HOME, a
  nested working directory and `path: ~/sample/notes`, the old resolver
  prefixed the project, reported one failure and found only the relative
  Space. Fixed build indexed both files with zero failures. Reopening
  via CLI found each unique term in its own Space. Live smoke exercised
  read-only home access and literal HTTP/MCP request paths. No changes to
  the owner's config or referenced sources. No environment interpolation.
- [x] Shared HTTP, MCP and web (`dbbf271`). Tested live and snapshot, default deny,
  anonymous public, authenticated, stable individual and tenant group
  grants, group overage, named refresh, denied writes, persisted edits,
  no cookie authority for MCP, session replay and stream expiry. The
  designated test steward approved after adding mutation persistence,
  browser exchange/logout and a paused-clock mid-download expiry check.
- [x] Private Chromium and a disposable HTTPS `oidc-provider` 9.16.2
  exercised discovery, dynamic client registration, exact callback,
  S256 authorization code login, consent, resource binding, scoped
  search and download, sign-out and stale-cookie rejection. Synthetic
  account and broker claims only. TLS used an ephemeral pinned fixture
  certificate. Test proxy, browser, host and provider stopped.
- [ ] Real upstream federation, tenant membership, consent policy and
  production gateway are operator prerequisites. No live Entra tenant,
  provider registration, credentials or deployment used. See
  [shared hosting](../../docs/shared-hosting.md).
- [x] Background indexing, scoped progress, coherent reads, Ctrl+C and
  restart. See lifecycle verification below.
- [x] Reader and authorization committee concurrence at `b703f30`.
  The owner also reported endorsement of ports, shutdown, locking, watch
  recovery, search and local integration. Platform containment was resolved
  in `df327d5`.
- [x] Watch recovery on unrelated events (`f753e1e`), Rust and Vite
  development listeners (`e786da5`). The only unrelated working-tree
  change at these checkpoints was the owner's private project config.
- [x] Final review. The test steward approved all conditions and found
  no weakened expectations. Architecture concurred on platform containment,
  retry classification, coverage and integration with no remaining blockers.
  Lifecycle concurred and withdrew the forced-exit suggestion. Shutdown
  remains cooperative. Reader UX and authorization concurred at `b703f30`.

## Initial shared hosting checks • `dbbf271`

Runtime tests below use the same private namespace preflight
as storage verification. Only public package setup had network access
in a separate sandbox without project sources. Use the isolated target's
debug binary with `python3 build/scripts/smoke-shared.py "$BIN"` and
`--models` (read-only cache). Both passed, including scoped vector and
hybrid counts. Ordinary local smoke passed. First workspace check scanned
unrelated dependency setup sources in the target directory. Mounted them
outside the workspace view for the integration gates. Both `ws-check.sh`
and `ws-test.sh` passed (141 passed, zero failures, one existing manual
Magika ignore, same advisory warnings as below). No FFI changes.

## Watch recovery and development ports • after `b703f30`

- Legacy `fa0b752`: `src-crates/common/src/config/server.rs` sets 9876
  for Rust, `src-web/package.json` sets strict Vite 9877 and
  `src-web/src/routes/+layout.svelte` points dev requests to 9876.
  Built pages use their own origin. The desktop dev URL also used 9877.
  `docker-compose.yaml` maps a separate instance to host 9875.
  `src-docs/package.json` runs Zudoku on 9878. Neither extra service exists
  here. See [reader development](../../src-web/README.md) for commands.
- Observed only the expected loopback sockets in a private network.
  Rust served `/web`, OpenAPI and MCP on 9876. Vite served source modules
  on 9877. Chromium searched and opened extracted and original text on
  both. A disposable CSS edit hot-reloaded without replacing the document.
  The guarded read proxy denied foreign origins, wrong ports, mutations,
  refresh and MCP. With Rust down, settings failed explicitly. Shared
  hosting omitted the settings route. A local snapshot searched offline
  through Vite and denied originals. The production rebuild matched all
  checked-in assets.
- Repeated with 19876/19877 and an OS-assigned Rust port. Confirmed
  printed URLs, discovery identity, CLI forwarding, port conflicts,
  invalid backend and equal-port refusal, descriptor removal and closed
  listeners. The 9876 VM host forward was outside the test network.
  Both gates passed with 147 tests, one existing ignore and no failures.
- Only the owner-requested interactive preview used VM loopback. It used
  an independent binary copy at `e786da5`, private mounts, HOME, XDG,
  temporary storage and ten synthetic files. Verified process identity,
  listener, discovery, `/web` and four cobalt results. No real sources,
  credentials, public bind or network configuration changes.
- Injected a failed Linux watch registration for Space A only in a
  disposable host process. Changed A while unwatched, then restored
  registration on a B edit. Before the fix, health cleared with stale
  retained text and zero hits. Afterward A refreshed in full and returned
  one hit. On shared HTTP and MCP, members saw A's failure persist
  through an unrelated successful B edit, then clear after recovery.
  Public B readers saw neither the failure nor the private hit.
- A separate failure with no further edits recovered on the periodic
  retry after 30.02 s. It found the missed edit without manual refresh.
  A malformed PNG previously reopened all 40 healthy files and the PNG
  over 33 seconds. The same inotify observation now counted zero file
  opens. Health remained degraded until an external deletion resolved it.
  Incomplete traversal and failed registrations still schedule retries.
- Verified a deletion during the first precommit callback returned the
  explicit rescan-required error. No entry or hit survived reopening.
  Holding Tantivy's writer lock let SQLite commit but prevented lexical
  publication. Catalog, text and search refused the mixed state. With
  sources moved offline, releasing the derived lock let that same owner
  repair search from SQLite and return only the new text.
- Shared mode requires anchored opens on Linux or Apple targets. Both
  live and snapshot rejected synthetic `single-link-v1` and `local-only`
  entries. Local reads still worked. Full Linux reindex produced
  `anchored-v2` provenance and the shared snapshot searched offline.
  Tested on Linux only. The platform guard on other targets was reviewed
  in source. No claim of a native non-Linux execution.

## Lifecycle and access review • `923d085`, `dbbf271`, `b703f30`

Same private mount, PID and loopback namespaces as below. Each run used
an isolated project, HOME, XDG and temporary directories, checked storage
and read-only models. No owner stores, services or sources. Reproduce the
aggregate workflows there with the built binary and the following commands.

```sh
python3 build/scripts/smoke-local.py "$BIN"
python3 build/scripts/smoke-shared.py "$BIN"
python3 build/scripts/smoke-shared.py "$BIN" --models
./build/scripts/ws-check.sh
./build/scripts/ws-test.sh
```

All passed. Offline deny used advisory snapshot `5b2b7853b` with the same
four yanks and unused license exception. 147 passed, zero failed, one
existing manual Magika parity ignore, including 16 keyword-only tests.
No FFI changes. The test steward approved the staged scenarios including
interruption, scoped failures, valid-cookie restart and grant changes.
The lifecycle reviewers endorsed one lease, core checkpoints, early
status and app-level signals. UX and security reviewers concurred on
the earlier identity, passage and broker flow fixes.

Additional one-off observations below are samples, not timing thresholds.

- With 360 files, cold and warm searches previously returned 503 until
  reconciliation completed. The new host served partial and previous
  results during indexing. With 2,000 files, HTTP saw 192 committed and
  MCP observed 240 processed during the first scan. It finished in 2.26 s.
  Warm CLI, HTTP and MCP searches saw the previous 2,000. External edit,
  rename and deletion during reindex converged to 1,999 in 1.41 s and
  survived restart. Watches start before scanning. Retained reads run
  between files. Source mutations and embedding commits invalidate older
  staged work. Incomplete walks do not infer deletion.
- Sent SIGINT only to fixture children. The 1,400-file baseline serve
  finished all files before exiting in 615 ms. CLI died by signal in
  3 ms with zero committed. Now serve exited cleanly in 7 ms and CLI
  reported interruption in 15 ms. A separate run measured 15 ms for
  serve and 7 ms for CLI. Both released the lease, reopened at
  64 committed and recovered 1,400. A separate 2,300-directory run stopped
  after observing discovery at 255 entries, zero processed, in 15 ms.
  A forwarded refresh with a stalled reply body exited in 3 ms after one
  dispatch. Verified stale discovery replacement and successor preservation.
  Native watch setup, synchronous repair, extraction, inference, publishing
  and admitted operations can still delay shutdown. No forced exit.
- One public file plus 1,300 new team files. Both HTTP and stateless MCP
  saw team progress as a member. Anonymous status stayed unchanged through
  convergence, including revision. An applied unsupported image degraded
  only authorized status on both transports and deletion cleared it.
  Exact, fuzzy, similarity and hybrid hits, order, scores, excerpts and
  non-timing stats matched before and after hidden rivals. An empty cache
  produced an offline error. Explicit keyword worked and left it empty.
  Hosted grep passes the cache restriction into its blocking worker.
- Tested bare home, home-based storage, literal `~other` and `$HOME`,
  and symlink refusal. A swapped link after discovery could not redirect
  extraction. Private hard links and symlinks stayed out of public results.
  A changed root failed before access in live and snapshot mode. An entry
  tagged with legacy provenance failed the shared snapshot check.
- Synthetic broker tests covered rejection of app, guest, wrong tenant,
  overage group grants, broker outage, revocation, changed grants and
  context replacement. A previously valid session failed after restart,
  expired its cookie and allowed fresh login. Chromium with the disposable
  DCR/S256 provider cleared a second tab's private viewer on logout.
  Changing synthetic group claims cleared both tabs during a stalled
  catalog response. The aborted response broke the fixture proxy pipe
  as expected. A per-file symlink 403 kept extracted text accessible.
- Private Chromium at 1280×800 and 390×844 observed startup progress and
  completion over 2,301 files. An edit while reading left the modal stable,
  then updated results on close. Refresh rebuilt the renamed folder trail.
  These checks used a disposable browser profile and synthetic loopback
  services. Closed browsers and stopped hosts, broker and proxy.

## Folder reader and measured search • from `83ffb43`

Reused the private namespaces and read-only caches below. The shared
preview cannot join that network. With owner approval, ran Electron 44
Chromium 152 inside the sandbox, with a disposable profile and no Node
integration in the page. Tested desktop 1280×800 and mobile-width 390×844
against separate live, snapshot and MiniLM-L6 snapshot runs. These are
viewport checks, not a physical touch device or another browser engine.

- Clicked through the sidebar into `Docs & #/Config`, searched, switched
  methods and verified the trace changed on an empty query result and
  the next hit. Full ran hybrid with the model and reported lexical with
  skipped stages without one. Tested lexical and semantic overrides.
  Inspected the ranked hit, search mark, Escape focus restoration, live
  and saved folders, denied originals, inert markup, exact JSON text and
  syntax diagnostic, PNG decoding, PDF fallback and byte-exact downloads.
  The deliberately unextractable image degraded live indexing as expected.
  Snapshots made zero live requests. Fixture hosts and renderers stopped.
- Built twice with Vite and compared all outputs. Ran the rebuilt
  `smoke-local.py --models` offline and repeated plain smoke after the
  steward requested distinct checks for zero eligible chunks versus zero
  lexical matches. Both passed. The steward approved the revised suite.
- Both workspace gates passed in the isolated build target. 140 passed,
  zero failures, one existing manual Magika ignore. Same cached RustSec
  snapshot and warnings as below.

## SQLite layout, discovery and original logo • from `b984862`

Private mount, PID and network namespaces with loopback only. Separate
disposable projects, HOME, XDG and temp paths. Checked resolved storage,
mounted tools, registry and model hub read-only and excluded host config
and stores. Used the Nix devshell tools, offline Cargo and the cached
RustSec snapshot `5b2b7853b`. No FFI changes.

Local commits `84be9b5`, `44d8eaa` and `598dc1a`. Ran
`cargo build --locked --offline -p akuna` and
`python3 build/scripts/smoke-local.py target/debug/akuna` (passed).
`./build/scripts/ws-check.sh` passed with Cargo deny in offline mode
(four existing yanks and an unused license exception). Twice the reused
build target failed in rustdoc with E0463 for tokenizers, although the
standalone doctest run passed. With a fresh `CARGO_TARGET_DIR`,
`./build/scripts/ws-test.sh` passed 140 tests including 13 keyword checks,
zero failures and one existing ignored manual Magika comparison. No
dependency or test policy change. Separate probes rejected an empty database
and symlinks at the SQLite directory, database and all three sidecar paths.

- The prior debug CLI indexed a disposable document and committed an edit
  while serving. Killed only that fixture host, leaving a 28,872-byte WAL.
  With sources offline, the rebuilt CLI read the new text from the legacy
  root. Snapshot hosting replaced stale discovery, served the new hit and
  cleaned up. No `sqlite/` appeared. Both descriptors had mode 0644 under
  the test umask. The steward approved the final test diff after adding a
  real WAL-only refresh and checking orphan bytes after refusal.
- `serve::run` binds loopback and starts the worker before publishing.
  `Registration::publish` creates `serve.<pid>-<unix-nanos>.tmp` exclusively
  under the data root, writes pretty JSON and one LF, syncs, closes and
  renames it to `serve.json`. The version 3 fields remain `index`, `version`,
  `url`, `instance_id`. `RemoteClient::discover` validates the descriptor,
  checks `/health` identity and readiness and compares the resolved config.
  The worker now removes matching metadata before dropping its index lease.
- Two Vite builds agreed. The served SVG matched legacy `fa0b752` and
  the README asset (Git blob `a672e448`). Rendered the HTTP response
  with resvg at 16, 26, 32 and 128 px. Live and snapshot smoke checked
  the image policy, MIME type, header asset reference and favicon.
- In a synthetic copy of the project example with explicit isolated storage,
  `index`, `files --space project` and `search cobalt` initially found
  `Cargo.lock`, `nested/deep/example.lock` and `nested/deep/keep.txt`.
  Adding `globs: ["!*.lock"]` removed two indexed entries and retained
  only `keep.txt`. All three synthetic source files stayed unchanged.

## Linux inotify overflow • `1b391b0`

One bounded run of the debug CLI on Linux x86-64. Verified private mount,
PID and network namespaces, loopback only, read-only executable and tools,
and separate project, HOME, XDG and temporary directories on a 32 MiB
tmpfs. The fixture used explicit `/tmp/project/store` storage inside the
sandbox. The host home, user store and model cache were outside the sandbox.
Only the fixture's service was reachable.

- Started `akuna serve --listen 127.0.0.1:0` under `strace -ff -xx -s 1024`
  tracing reads and inotify setup/removal. Verified one inotify descriptor
  and distinct watches for two disposable keyword Spaces. After verifying
  baseline results, paused only the child tracer for 25.4 ms. Alternated
  16,416 read-only opens of two existing files in `noise`, then edited,
  deleted and created one file each in `docs` before resuming the tracer.
  The kernel queue limit stayed at 16,384. No system settings changed.
- **Direct evidence.** Decoded 535 read buffers from Akuna's inotify fd 18.
  Exactly 16,384 consecutive `IN_OPEN` records on watch 3 preceded one
  `IN_Q_OVERFLOW` record (wd -1, mask 0x4000, zero cookie and no name).
  The original `docs` watch 2 delivered no mutation records. Within 460 ms
  of resuming, both Space counts, indexed paths, saved text and exact search
  previews matched the fixture. Both stale queries returned no hits. The
  deleted text returned 404. A later edit delivered modify and close-write
  on watch 5 and converged in 314 ms. Health was ready and non-degraded at
  each checkpoint. No refresh request or restart. Service and tracer exited
  cleanly, discovery disappeared and the private tmpfs was discarded.
- **Inference.** The observed recovery matches notify's overflow-to-rescan
  mapping and Akuna's full reconciliation and rearm. The trace observed
  kernel records and API results, not internal Rust calls. Timings include
  tracing, polling and verification. This single run establishes recovery
  for a signaled Linux overflow. Silent loss and other platforms remain open.

## Watcher checkpoint

Local Linux x86-64, `grep` from `6de4440`. The lead alone ran tests and
builds. Verified private mount, PID and network namespaces, loopback only,
disposable HOME, XDG directories, temp paths and storage, and read-only
dependencies and models. No user store was mounted.

- A temporary two-Space driver used the smoke harness with a real live
  service. The baseline passed 29/32 checks. New grandparent ignore rules
  went unseen. Editing or deleting a target left stale alias results.
  Health stayed green. Linux inotify registered an external symlink target
  even though search correctly excluded its contents.
- The same matrix passed 32/32 three times after the fix. No external
  watch appeared in the fixture process's inotify descriptors. Checked
  exact search previews, paths, catalog counts, saved text and removals.
  Across 87 change checkpoints, median convergence was 422 ms, p95 497 ms
  and maximum 2,152 ms including polling and verification. These are
  observations, not deadlines.
- Included 40 rapid replacements, 80-file create/edit/delete bursts,
  nested and cross-Space moves, ignores, globs, links, root and parent
  loss, rearm, restart and snapshot reopen. During edits, 30 concurrent
  searches and 34 refreshes on a separate Space's anchor succeeded.
  No manual or API refresh covered the changed files. Normal events had
  a four-second polling budget and large bursts had twelve seconds.
- Native subscriptions avoid following directory links. A following Space
  widens edits to cover aliases. A two-second metadata check discovers
  ancestor ignore-file presence changes without watching every ancestor.
  The committed test uses synthetic rescan and error hints. See the Linux
  overflow follow-up above for the separate kernel-level check.
- A separate Linux probe replaced a root with a symlink. Health degraded,
  saved text remained available and the fixture's inotify descriptors
  excluded the outside directory. Restoring the root and editing worked.
  Creating and editing a grandparent `.gitignore` also converged.
- The independent test steward approved the final test diff. The locking
  workflow now observes contention before releasing a lease. It checks
  transient and competing hosts, retry recovery and exhaustion, and one
  refresh dispatch. Both first-use choices wrote only their expected
  store. A disposable writable model hub was rejected before CLI launch.
  The interrupted-wait check may see an already elapsed deadline on a
  slow runner. External watch registration was measured outside CI.

Reproduce the committed workflow in the isolated environment above.
The larger stress matrix used a temporary driver with the same executable.

```sh
cargo build --locked --offline -p akuna
cargo test --offline -p akuna --bin akuna serve::
python3 build/scripts/smoke-local.py target/debug/akuna
python3 build/scripts/smoke-local.py target/debug/akuna --models
./build/scripts/ws-check.sh
./build/scripts/ws-test.sh
```

Both smoke modes and workspace gates passed. Final totals were 138 passed,
zero failed and one existing manual Magika comparison ignored. Existing
yanked dependency and unused license exception warnings remain. Optional
SOPS keys were unavailable. No FFI changes. All fixture services stopped.

## Containment incident • 2026-12-19 11:44 UTC

One reviewer ran the initial standalone CLI battery at `567a67f` with
`HOME` equal to its temporary project, inherited `XDG_DATA_HOME` and no
`index.data_dir`. The project configuration therefore matched the user
configuration path. The user branch in `src-crates/app/src/config/mod.rs`
selected the existing `~/.local/share/akuna/index`. Earlier metadata
observations put its creation at 08:58 UTC and modification at 11:44 UTC.

The reviewer's log reports `index` (one update), 61 `search cobalt`
attempts, `spaces`, `read --space docs lens.txt`, `index` (one unchanged),
another search and one more `index` from a second fixture. The last update
count was not one. The harness stopped before its lexical repair scenario.
These observations are excluded from the test results.

- The only configured source was a disposable directory. The default
  refresh wrote a test entry for `docs/lens.txt`. It could replace that
  key and remove other saved `docs` entries absent from the fixture.
  The previous contents and removal count are unknown. No source mutation
  command ran. See `indexing/refresh.rs` and `indexing/storage.rs` in core.
- Other Spaces were outside the source deletion scope. The shared lexical
  index and revision can change. With a different embedding fingerprint,
  `ensure_embeddings_current` in `indexing/search.rs` can regenerate chunks
  and replace vectors with keyword chunks across Spaces using retained text.
- After the initial metadata check, no further store access, repair or
  cleanup. No user content was examined to assess impact. Options for
  owner review are a consistent pre-incident backup examined in isolation,
  or a separate rebuild from available originals and the intended config.
  Reindexing cannot recover missing originals or historical snapshots.
  Preserve the existing store pending an explicit recovery decision.

All baseline workers exited. No affected process remained at containment.
Rechecks used private Linux mount, PID and network namespaces with no user
store mounted. HOME, XDG paths and temporary storage were disposable.
The tools, dependency sources and shared model cache were mounted read-only.
The check gate had network access for dependency checks. Build outputs
went to the workspace target directory. The committed smoke harness creates
separate project and home directories, checks paths before launching the
CLI and pins storage except when testing first-use defaults. A poisoned
environment probe confirmed user-mode creation stayed disposable and an
inherited project configuration stopped the harness.

## Shared index checkpoint

`grep` from `567a67f`. Tested source `37525f181e4e`. Three independent reviewers
ran the same debug CLI against separate disposable fixtures. Each scenario
shared one store across clients. Counts below exclude the containment incident.

| Scenario | Baseline | Fixed |
| --- | ---: | ---: |
| Standalone warm searches | 24/60 | 60/60 |
| Standalone searches during lexical repair | 24/60 | 60/60 |
| Missing store rejected without creation | 60/60 | 60/60 |
| Startup searches / successful server launches | 14/20, 2/4 | 20/20, 4/4 |
| Ready live and snapshot searches | 40/40 | 40/40 |
| Shutdown / after forced exit | 16/20, 16/20 | 20/20, 20/20 |
| Published before ready / in-flight shutdown | 6/15, 4/15 | 15/15, 15/15 |
| Searches racing standalone refresh / refreshes | 5/16, 5/8 | 16/16, 8/8 |
| Ready HTTP, MCP and CLI during writes and refresh | 184/184 | 184/184 |
| Same-path creates with exactly one winner | 8/8 | 8/8 |

- Linux x86-64. Two Tokio and two Rayon threads per CLI. Pairs at
  0/3/30/150 ms, six simultaneous and six staggered at 0/0/3/15/30/150 ms,
  three repeats. Four lifecycle rounds included 300 ms and three more
  covered initial refresh and in-flight shutdown. Compared actual paths,
  previews, catalog and saved text. Fixed warm/repair p95 was 227/359 ms, with a
  374 ms maximum. Early failures made baseline latency misleading.
- Two additional cold and two stale startup fixtures with 81 files went
  from 8/24 to 24/24 correct searches. A 230 ms held lease went from
  0/2 to 2/2. Persistent contention returned errors in 2.02–2.04 s.
  All four competing hosts and all four config mismatches still failed.
  The competing host now takes about 570 ms instead of 35–38 ms.
- Mixed runs checked 120 searches, 48 mutations, 16 refreshes, eight
  watcher updates and 24 more reads during same-path races. Checked
  actual original and saved bytes, reopen, SQLite integrity and foreign
  keys. No hangs or lost accepted writes observed in these fixtures.
  External keyword Rust probe confirmed five busy `try_open` calls,
  blocking `open` on another thread, latest text after release and reopen.
- Committee agreed on bounded app-side acquisition. The library keeps
  its exclusive lease because opens can repair derived state. A short
  host wait handles a CLI that wins startup. CLI clients rediscover
  every 20 ms for up to two seconds. One interrupted read can retry.
  Refreshes never replay. Slow operations can outlive the five-minute
  HTTP deadline. Missing databases still require initial indexing.
  No fairness guarantee under sustained contention. Prefer `serve`.
- In an isolated Nix devshell with the shared model cache read-only, run
  `cargo build --locked -p akuna`, `python3 build/scripts/smoke-local.py`
  and the same command with `--models`. Both passed. The committed smoke
  covers release, timeout, repair and hosted bursts. The broader reviewer
  scripts were temporary (`python3 <scenario>.py target/debug/akuna`).
  `cargo test -p akuna --bin akuna serve::tests` passed readiness, bounded
  HTTP 503 retry and single refresh dispatch.
  `./build/scripts/ws-check.sh` and `./build/scripts/ws-test.sh` passed.
  137 tests passed, zero failed and one manual Magika comparison was ignored.
  Existing yanked crate and unused license exception warnings remain.
  Optional SOPS keys were unavailable. No FFI changes or parity gate.
  All test services stopped.

## Svelte reader checkpoint

`grep` from `dead06c`. Tested source `e09e60c7deb1`. The owner chose Svelte 5
and Vite after three reviewers preferred extending the native reader.
Use [reader build instructions](../../src-web/README.md) for changes.
The app embeds the locked output. CI checks regeneration. No core, FFI,
CLI command, OpenAPI or MCP changes. Live file editing stays deferred.

- Node 24, Svelte 5.61.1 and Vite 8.4.4. A clean `npm ci --ignore-scripts`
  and `npm run build` reproduced JS, CSS and MIT notices byte for byte.
  `ws-check.sh` and `ws-test.sh` passed (136 passed, 0 failed, one manual
  Magika comparison ignored). Existing yanked packages, unused license
  exception and missing optional SOPS keys remain. Plain and model smoke
  passed. The installed Linux x86-64 Nix package passed plain smoke.
  Its sole file was `bin/akuna` with all three assets verified byte for
  byte inside it. `nix-store -qR` showed no Node runtime.
- T3 incognito on loopback, disposable projects. Three Spaces exercised
  disabled, read-only and read-write policies. Verified indexed file pages
  of 30 and 2, scoped and global search, keyboard opening and Escape focus
  restoration, nested and empty directories, and retry after a 404. Search
  requests the top 30 hits. Only the indexed file list paginates. A Space
  name containing `</script>` rendered literally. Disabled Space controls
  stayed hidden and direct directory and original requests returned 403.
- Downloaded `東京 #+&?.txt` (687 bytes, CRLF) and `Signal #+&?.png`
  (68 bytes) with browser links under `Coast + sea`. Both matched with
  `cmp`. The PNG also exercised degraded indexing with OCR disabled.
  Browser sanitized `?` in local names. Preview fonts showed boxes for
  Japanese characters, but the DOM, requests and source bytes were correct.
- After replacing the text on disk, snapshot search still showed the full
  indexed original with a 400-character highlight and no live controls.
  Replacement query returned no matches. Direct live request returned 404.
  Checked desktop and 320–390 CSS pixel widths. No physical mobile device,
  other browser engine or remote CI run. Closed test tabs and stopped services.

## Browser verification at `99c1ed6`

Passed in a T3 incognito tab on Linux using the local debug CLI. In a
temporary project, I indexed two text files with OCR off, replaced one
file on disk and ran `akuna serve --snapshot --listen 127.0.0.1:0`.

- Opened `/web`, selected Space `demo` and saw both files. Searched
  `cobalt` through the form and opened the only hit, `東京 #+&?.txt`.
- The visible `demo · Indexed text` dialog matched all 666 original
  characters, including `Saved ending: indigo 6719.` beyond the 400-character
  highlight. Searching `apricot` returned zero hits. The replacement text
  `Live replacement: apricot 8254.` stayed on disk throughout the check.
- Browser resource timing showed HTTP 200 for `/health`, `/api/spaces`,
  `/api/index/files`, both `/api/index/search` calls and `/api/index/text`.
  The text request preserved the encoded Space-relative filename.
- Closed the tab. Service exited 0 and removed its descriptor. Temporary
  project removed. Snapshot keyword flow only. No live watcher, model
  search or cross-browser checks in this run. No regression or code change.

## Indexed and live API checkpoint

Branch `grep` from `10b0502`. Use `git log -1 --format=%H -- src-crates/app/src/serve/transports.rs`
for the implementation commit. The owner approved explicit [HTTP paths and
MCP names](../../README.md#local-clients) over preserving shorter names.
No aliases. Restart matching clients and service with descriptor version 3.
CLI commands, payloads, storage and Space permissions stay unchanged.

- `./build/scripts/ws-check.sh` and `./build/scripts/ws-test.sh` passed.
  124 workspace and 12 keyword tests passed, one manual ORT test ignored.
  Existing yanks, unused license exception and optional SOPS warning remain.
- `python3 build/scripts/smoke-local.py` passed with and without `--models`.
  Verified OpenAPI, all 14 MCP tools, six snapshot tools, stdio discovery,
  remote CLI, reader URLs, binary CRUD, isolation and partial failures.
  A disposable probe confirmed 404 for all 13 retired HTTP operations
  and CLI rejection of a version 2 descriptor. Services stopped.
- After clarifying MCP retry wording, app formatting, Clippy, all six app
  tests, build and plain smoke passed again. No FFI change.

## Keyword library checkpoint

Branch `grep` from `0b17e27`. Tested code `49fd66ede8c129c08aa4283aa6a61ccf70cd9d69`,
packaged with source license and attribution at `801e07b63b26721ecbf5881ee2db464017142e03`.
Clean before the notes commit. Check the current SHA and tree with
`git log -1 --format=%H` and `git status --short --branch`. No FFI change,
running services, pushes or publication.

- `./build/scripts/ws-check.sh` and `./build/scripts/ws-test.sh` passed.
  Full workspace 124 passed, 0 failed, 1 ignored (manual Magika ORT).
  The new separate keyword indexing run passed 12, including invalid
  inputs and refusal of model-backed writes. The check gate inspects
  the keyword normal/build graph. Optional SOPS credentials unavailable.
  Cargo deny reported the existing unused libbz2 exception and four yanks.
- Standalone core tests including doctests passed with defaults (11)
  and `--no-default-features --features keyword` (24). Keyword Clippy
  and `keyword,search` check passed. `cargo build -p akuna --all-features`
  and `python3 build/scripts/smoke-local.py --models` passed using the
  shared cache and disposable projects, including CLI, HTTP and MCP.
- `cargo package --locked --offline -p akuna-core` verified 109 files,
  3.1 MiB compressed. Checked the VCS SHA, normalized features, example,
  README, licenses and bundled assets. The unpacked crate passed
  `cargo check --locked --offline --all-features` and
  `cargo run --locked --offline --features keyword --example local_search`.
- External temporary Cargo binary, only dependency the unpacked core
  with defaults off and `features = ["keyword"]`. Seeded its lock from
  the archive after the fresh resolution failure below. From the consumer,
  `cargo tree --locked --offline --edges normal,build --prefix none`
  gave 157 distinct dependency name/version pairs on Linux excluding
  probe and core, versus 535 for standalone `indexing`. No Burn, WGPU,
  tokenizers, hf-hub, ONNX, sqlite-vec, Tokio, app or FFI in the lean graph.
  The example also builds dev dependencies including Magika and ORT.
- Alternated that binary and the full CLI on a disposable Space. Keyword
  refresh, CLI read/search/re-extraction, lightweight edit and CLI reopen
  agreed. Full HTML extraction survived a lightweight refresh unchanged.
  With MiniLM-L6, lightweight keyword reads worked while refresh and
  delete failed with and without the model setting. Compared source bytes
  and every SQLite row including 1,536 vector bytes before and after.
  Full similarity and hybrid worked. Removing the setting and refreshing
  in the full CLI cleared vectors and restored lightweight writes.

### Independent resolution check at `bed12be`

- `cargo package --locked --offline -p akuna-core` verified 0.2.0 in the
  isolated source mount without Git metadata (107 files, 3.1 MiB compressed).
  Unpacked the archive outside the workspace excluding its Cargo.lock.
  A new Rust 2024 binary had one path dependency on that copy, defaults off,
  only `keyword`. No consumer lock or shared build directory existed.
- The earlier cache lacked non-yanked releases. This cache needed only
  `tracing-attributes 0.1.32` added separately from static.crates.io.
  Verified its SHA-256 against the registry checksum. No private uploads.
  All resolution, builds and execution ran offline in a private Linux
  filesystem, PID and network namespace with disposable HOME, XDG, temp,
  project and explicit storage paths.
- `cargo generate-lockfile --offline` selected `pin-project-lite 0.2.19`
  and `serde`, `serde_core`, `serde_derive` 1.0.230. All 186 registry
  checksums matched cached index records with no yanked entries.
  `cargo tree --locked --offline --edges normal,build --prefix none`
  showed 156 distinct transitive name/version pairs on Linux. No app,
  FFI, Tokio, Burn, WGPU, sqlite-vec, ONNX, tokenizers, hf-hub or Magika.
- `cargo build --locked --offline` and `cargo run --locked --offline`
  passed. Indexed and searched cobalt, reopened and read retained text,
  replaced it with saffron, confirmed old hits disappeared, deleted the
  fixture, refreshed and confirmed absence after another reopen. The four
  workspace lock warnings did not block fresh keyword resolution against
  this index snapshot. No live registry, other target or full-feature
  fresh resolution claim.

### Release checks still open

Compared the Magika sources with the cached 1.1.0 crate. Its Apache
license is now bundled. The cached crate had no NOTICE. ONNX bytes
match. PP-OCRv6 dictionary revisions are recorded in `pp_ocr/spec.rs`.
Local evidence cannot establish model/dictionary redistribution rights
or verify the OCR files against those upstream revisions. Review those
terms, source modification notices and registry name/permissions before
distribution. No further local runtime blocker identified.

## Prior Rust library boundary

Branch `grep`. Tested source commit `facdb62bf7605be12805f0bedc9957c16c31335a`.
Three read-only reviews covered commands and transports, consumer usability,
and features and packaging. All approved the final split. Configured grep,
Space selection, path checks, metrics and page limits belong to core.
The app keeps terminal choices, discovery, lifecycle and response limits.
Bare CLI extraction returns all fields. CLI grep requires `--ocr` for OCR.
Rust extraction defaults to metadata and Rust grep enables OCR. These
existing differences are intentional. See [architecture](../ARCHITECTURE.md).

For configured grep, use `Indexer::grep` with `indexing` and `search`.
It replaces the public `GrepSearcher::search_space` method. `search::walk`
reports setup and entry errors. Review caught lost queued grep matches on
a partial walk. Both root orders now return valid matches and an error.
The indexer rejects unresolved storage aliases and extracts from the
same bytes it hashes. No new runtime, FFI change or facade.

### Checks

- `ws-check.sh` and `ws-test.sh` exited zero. **124 passed, 0 failed,
  1 ignored** (5 app, 1 CLI integration, 100 core and 18 doctests passed).
  Only the manual Magika ORT comparison was ignored. Plain and model
  smoke passed, including HTTP/MCP grep and metrics agreement. SOPS still
  lacked optional local credentials. No FFI changes, so no parity gate.
- Targeted indexing and walk tests including partial grep passed (17).
  Targeted Clippy, standalone `ml`, embedding/reranking doctests (5) and
  the Rust example passed. The gate now checks `ml` independently.
  Config-only normal/build dependencies fell from 128 to 41 unique
  name/version pairs on this host, excluding core. The new `keyword`
  feature above addresses the previous indexing dependency gap.
- Offline Cargo packaging verified 108 files, 3.1 MiB compressed. Checked
  the example, README, license, detection weights and OCR YAMLs in the
  archive. A temporary Rust binary outside the workspace depended only on
  the unpacked core with `indexing`. It used the packaged lockfile and a
  standard-library executor for local text. Extraction, refresh, lease
  contention, create/delete, search, reopen and retained read passed.
  The CLI reopened the same store unchanged and agreed on totals, hit
  identity and text. Normal async use should follow the Tokio example.
- Run `cargo run -p akuna-core --features indexing --example local_search`,
  `cargo package --offline -p akuna-core` and the workspace commands below.

## Prior live files checkpoint

Tested source `915c967` and notes `041d4f7`. Commits use a command-scoped
Codex identity because Git had no configured author.

The original checkpoint `5ecd8f9` passed both workspace gates with 116
passing tests and one ignored. Subsequent commits added retained CLI
reads (`864a9e6`), matched passages and reader navigation (`221e76e`),
CLI browsing (`d533376`) and interactive setup and installed-package smoke
coverage (`b7f3270`). The owner then prioritized scoped source operations.

The first integration check stopped at RUSTSEC-2026-0486. Raised only
`rustix` from 1.1.4 to 1.1.6 via Cargo. The subsequent
`ws-check.sh` and `ws-test.sh` both exited zero. **120 passed, 0 failed,
1 ignored** across 5 app tests, 1 CLI integration test, 96 passing core
tests and 18 doctests.
The ignored test is the manual Magika ORT reference comparison.
SOPS could not decrypt the optional environment file on this machine.
Public fixtures and shared model cache access worked without it.

## Reproduce

From the repository root in `nix develop`, run

```sh
akd --help
cargo test -p akuna-core --all-features indexing::tests
cargo test -p akuna --all-features
cargo clippy -p akuna-core -p akuna --all-features --all-targets
cargo build -p akuna --all-features
python3 build/scripts/smoke-local.py
python3 build/scripts/smoke-local.py --models
./build/scripts/ws-check.sh
./build/scripts/ws-test.sh
out=$(nix build --no-link --print-out-paths .#default)
python3 build/scripts/smoke-local.py "$out/bin/akuna"
```

Smoke uses Python 3.10+ on POSIX, disposable projects and ephemeral
loopback ports. Run with assertions enabled. For `--models`, mount the
populated shared hub read-only at `$HOME/.cache/huggingface/hub` inside
the isolated environment. The smoke harness refuses a writable mount.
Use the workspace gates for cache population. No manual model setup.

## Results

- Nine targeted indexing tests and app/core Clippy passed. Verified the
  config schema against interactive setup. A Node DOM stub checked reader
  highlighting and scrolling before the browser check above.
- Disposable Spaces exercised HTTP and streamable MCP create, read,
  update, delete, root and nested listing, byte-exact chunked Base64
  downloads, raw attachments, same-path isolation, default denial and
  read-only access. Both clients checked search immediately after mutations,
  without manual refresh. HTTP checked catalog membership and MCP checked
  retained text. Standalone live stdio MCP also passed CRUD, download and
  search in a separate temporary project.
- Unsupported bytes proved HTTP 422 and MCP structured errors with
  `applied: true`, successful downloads despite failed extraction, and
  health recovery on delete. Tests rejected overwrite, missing update,
  directory deletion, escapes, symlinks, hard links, storage, hidden,
  ignored and excluded paths. Snapshots omitted the new routes and tools.
- Linux x86-64 Nix build and installed CLI smoke passed at `915c967`.
  The preceding package checkpoint also passed its earlier smoke suite.
- Both interactive choices indexed one file on first run and reopened with
  a searchable result. Tested with isolated home and project directories.
- Plain and model-enabled smoke passed. Checked persistent reopen, CLI
  forwarding and config disagreement, HTTP search, grep, content, chunks,
  OpenAPI, foreign Origin rejection, streamable MCP search and tool lists,
  stdio MCP initialization and tool discovery, watcher edit/delete/create,
  shutdown and descriptor cleanup. Removed derived storage from its normal
  location and served a snapshot with the original sources offline.
- A separate temporary project passed mixed JSON/YAML ancestor discovery,
  hidden and ignored file exclusion, root and recursive globs, English
  stemming, scoped rename, newly excluded entries and reopen repair after
  a simulated SQLite revision advance and a missing Tantivy term segment.
- An image with OCR disabled alongside a valid change returned a failure summary
  and nonzero exit. The earlier good text remained searchable while the
  other file updated. With source files offline, enabling MiniLM-L6 built
  vectors from retained text. Disabling it and refreshing preserved the
  entries and cleared vector blobs. A separate fresh model-backed index
  ranked the astronaut document above the orchard for `lunar astronaut`
  in both similarity and default hybrid modes. These two-document checks
  give no large-corpus relevance evidence.
- Reproduced two service errors after the initial gates. A successful refresh
  of an unrelated file cleared degradation. A 550-word hybrid query produced
  HTTP 500 and degraded the service. After correction, the smoke test verified
  degradation persists until the failed file is removed and oversized hybrid
  requests return HTTP 400 without changing health.
- No FFI changes. The parity gate did not apply.

## Limits and next evidence

Loopback binding only. Shared mode requires an explicitly trusted gateway. Source operations assume trusted local writers.
A client using several MCP download calls must keep the original stable.
Atomic replacement preserves ordinary Unix mode bits and creates a new
inode. Do not rely on preservation of ownership, ACLs or extended attributes.
Watcher reconciliation can span all Spaces on ambiguous moves.

No outstanding Linux blocker for this scope. Check the macOS package job
for filesystem behavior on case-insensitive volumes when CI runs. No
other OS, GPU, cross-browser, large-corpus or distribution verification here.
No release or remote action requested.
