[![License](https://img.shields.io/badge/license-MIT-0f766e?style=for-the-badge)](./LICENSE)
[![Last Commit](https://img.shields.io/github/last-commit/akunasoftware/akuna?style=for-the-badge)](https://github.com/akunasoftware/akuna/commits/main)

<h1>
  <img src="./assets/icon-gradient.svg" alt="" width="36" align="left">
  Akuna
</h1>

<p align="center">
  <strong><font color="#00bba7"><em>Knowledge</em></font> is about more than <font color="#155dfc"><em>memory</em></font>.</strong>
</p>

This project aims to service a gap in available context engineering tooling.

Fully featured, while preserving the following key values:

- **Permissive**
  - Open source licensed core
  - All dependencies permissive FOSS
- **Fully Platform Native**
  - AI/ML features can run locally
  - No external runtimes (no pytorch, onnx etc.)
  - Support all common operating systems & device architectures
- **Resource Conscious**
  - Tiny bundle size
  - Respectful of memory & CPU footprint
- **Batteries Included**
  - Sensible defaults everywhere, for painless start
  - Simple top level interfaces, no domain familiarity required

## Try it locally

Build the native package with `nix build .#default` from the checkout.
Run `python3 build/scripts/smoke-local.py ./result/bin/akuna` to check the
installed CLI with a disposable project on Linux or macOS.

From a new directory with the built `akuna` on your PATH, run the following.
From this checkout, `nix develop` and `akd --help` build the CLI at
`target/debug/akuna`. Use its absolute path when switching directories.

```sh
mkdir notes .akuna
printf 'The observatory uses a cobalt lens.\n' > notes/optics.txt
cat > .akuna/config.akuna.yaml <<'YAML'
index:
  spaces:
    - name: notes
      type: local
      path: notes
      ocr: false
YAML
akuna extract notes/optics.txt --text
akuna grep cobalt notes
akuna index
akuna spaces
akuna files --space notes
akuna search cobalt
akuna read --space notes optics.txt
akuna index --space notes optics.txt
akuna search optics --space notes --path '**/*.txt' --limit 5
akuna serve
```

`extract` and `grep` work without configuration. For other commands, the nearest
ancestor with `.akuna/*.akuna.yaml` or `*.akuna.json` wins, falling back to
`~/.akuna`. Files merge in filename order. Lists append and duplicate settings
conflict. Interactive setup offers a project or user config, a schema for
editors, and one Space for the displayed working directory. Project paths
resolve from the project root and user paths from home. In trusted Space
roots and `index.data_dir`, a leading `~` or `~/` selects the current
user's home, for example `path: ~/sample/notes`. Environment variables
stay literal. Space-relative requests never expand home or variables.

Run `index` before searching. Use `spaces` for counts and `files --space NAME`
for paths. Pages default to 30 files. Set `--offset` and `--limit` (1–100)
to browse larger Spaces. Use `read --space NAME PATH` with the exact
Space and path from a hit to print the full saved text, even offline.
Run `index` again to pick up changes. A path after `--space NAME` is relative
to that Space. Missing files are removed on successful scans. Failed reads
retain earlier content and produce a nonzero exit with a failure summary.
Use Space `globs` such as `["**/*.md", "**/*.txt"]` to select document types.

### What gets indexed

Every permitted file has a searchable path, including in snapshots.
**Name/path only** means there is no extracted passage. Unsupported formats
(including ODT), unrecognized binaries, GIFs and images with OCR off can
still be found. GIF preview works without OCR. Files ending in `.pfx` or
`.p12` (any case) bypass content extraction in Space indexing and grep.
That rule does not identify every sensitive file. Originals remain subject
to live access. Use explicit filters to keep sensitive paths out of a Space.

XLSX extraction reads visible worksheet names and readable cells, including
shared and inline strings. It omits hidden sheets, rows, columns, formulas
and embedded objects. It runs no formulas and follows no external links.
Encrypted, malformed and truncated workbooks report errors. The reader
limits each workbook to 128 MiB expanded, 32 MiB per part and 16 MiB text.

Refresh reports and `/health` (MCP `get_index_status`) distinguish `skipped`
and `skip_reasons` from `failed` (no good extraction) and `stale` (last
saved version retained). A known name-only replacement drops old text.
Read and parser errors keep the last good version, degrade live health and
make CLI indexing fail. Skips alone do neither. Health counts cover only
visible Spaces. A refresh report covers its reconciled scope.

### ZIP folders

Open `pack.zip` as a folder, then use the ordinary file operations with
`pack.zip/docs/a.txt`. For example, call `list_live_directory` with
`{"space":"notes","path":"pack.zip/docs"}`, then `download_live_file`
with the member path. HTTP uses the same paths on `/api/live/directory`
and `/api/live/file`. Search, Space grep and the indexed reader use those
paths too. Snapshots retain indexed names and text, never original bytes.
Members are read-only. Replacing or deleting the whole ZIP requires the
ordinary source write grant. Refreshing a member reconciles its whole ZIP.

Filters apply to the container and each member. A positive glob such as
`**/*.txt` allows traversal to matching members without granting the ZIP
file itself. **Download ZIP** requires the file, folder and every member
to be permitted and safely readable. A permitted member may still be
downloaded separately. A directory named `pack.zip` stays a real directory.

Only one ZIP level is opened, in memory. Nested archives keep their names.
Classic single-volume ZIPs support up to 32 MiB input, 2,048 entries and
a 2 MiB central directory. Member paths allow 32 components and 1,024
bytes. Absolute paths, traversal, links, duplicates and file/directory
collisions invalidate the directory. Processing allows 8 MiB per member,
64 MiB expanded member bytes and a separate 64 MiB for extracted text and
serialized results per archive. Encrypted or over-budget members remain
name-only. A damaged directory preserves the previous subtree. A failed
member read preserves that member while healthy siblings update.

### Index storage

The project default is `.akuna/data`. User configuration defaults to the
platform's local data directory under `akuna/index` (on Linux,
`$XDG_DATA_HOME/akuna/index` or `~/.local/share/akuna/index`).
`index.data_dir` overrides this root. Keep it private and out of version
control. It contains retained text, including content from offline sources.

New indexes use `sqlite/content.sqlite3` and `lexical/` under this root.
SQLite keeps its WAL, shared memory and journal beside the database.
Older indexes keep using `content.sqlite3` at the root. No files move.
Opening a version 1 database adds availability status in a version 2
transaction. Back up the stopped index before upgrading if you need rollback.
Use matching clients. Older binaries cannot recognize the new layout.
If both databases exist or a sidecar is orphaned, stop all clients, preserve
the whole root and restore one consistent backup. Never move a live database.

### Search methods

Full is the default. Omit `index.embedding_model` (or set `auto`) to
prefer an already cached MiniLM-L12, then MiniLM-L6. This order is a
policy choice. Auto never fetches embedding or reranking weights. It uses
BM25 and vector retrieval together, reranking with cached BGE reranker-base
or combining ranks by reciprocal rank fusion if that reranker is absent.
Without a supported cached embedder, Full uses lexical retrieval. The
search trace records the selected model and skipped stages. Corrupt
models fail visibly. Set `embedding_model: disabled` for keyword-only
ingestion even with cached models.

Indexing or starting a live server with new cached assets prepares vectors
from saved text. Auto search keeps using lexical results until the vectors
are current. It never replaces an incompatible vector set implicitly.
Restore the original cache or choose a checkpoint explicitly to migrate.
Using `disabled` and refreshing explicitly removes vectors from that scope.

Keyword search includes filenames, prefixes and typos.
Results quote up to 400 characters around a matching term. The reader
uses the hit's `preview_start` byte offset in the retained UTF-8 text to
distinguish repeated passages.
Set `index.analysis: english` for stemming. Path globs ignore case and match
the entire relative path. `*.txt` matches only the root, `**/*.txt` reaches
subdirectories.

To require a specific checkpoint add `embedding_model: mini_lm_l6` alongside `spaces`
under `index` and run `akuna index` again. To retain the previous implicit
checkpoint, set `embedding_model: mini_lm_l12`. Choose `--mode keyword`,
`--mode similarity` or `--mode hybrid`. With a checkpoint configured, search
defaults to hybrid. Explicit hybrid requires the reranker. The reranker
needs room for the complete query and document text. For very long input,
shorten the query or use similarity search. Search and hosting only use
cached models. Standalone `akuna index` can populate an explicitly named embedding and the OCR
cache. For explicit hybrid, also prepare the reranker through the library's
[`TextReranker::new` example](src-crates/core/src/reranking/mod.rs) or the
workspace model tests. Missing assets produce an error. Use `--mode keyword`
for explicit lexical retrieval. Inference runs locally with Burn.
OCR defaults on per Space.

### Web reader

Open [http://127.0.0.1:9876/web](http://127.0.0.1:9876/web) with the
default listener. Search all indexed text or pick a Space to
page through saved files. Open a hit to read the last indexed text.
Escape closes the reader and restores focus to the result.

**Full** uses the offline library default described above. **Lexical**
selects keyword retrieval even on a model-backed index. **Semantic**
uses similarity alone. Explicit model requests fail if unavailable.
Set the Space selector alongside the query to limit the next search.
Only the submitted query changes results. Use **Back to results** after
browsing elsewhere, or clear search to restore the previous location.

Expand **Pipeline** for measured core time and stage outputs. Preparation
includes repair and embedding maintenance. Counts are chunks until final
file ranking. A skipped stage has a reason instead of a duration. HTTP
returns the hit array and a JSON `X-Search-Stats` header from the same
execution. Rust callers can use `Indexer::search_with_stats`.

Select a Space for **Folders**, or toggle its arrow to expand branches
without navigating. Live folders list current originals on demand where
permitted. Otherwise folders show immediate children from indexed paths.
**Indexed files** pages through saved files. Snapshots use saved paths
and text only. Search pages contain up to 30 distinct files. Hybrid
ranking considers up to 50 chunks from each retriever. Previous and Next
in the reader move within the loaded results page.

**Extracted** shows indexed text with the matching passage. **Original**
fetches the current file, which can differ. **Download original** retrieves
the exact live bytes. Both respect Space permissions and filters.
Inline originals support UTF-8 text and PNG, JPEG, WebP and GIF up to 8 MiB.
Other formats, including PDF, use downloads. Markup stays plain text.
Recognized code and configuration files get lightweight syntax coloring
and JSON or JavaScript syntax diagnostics up to 100,000 characters. Copy preserves the text.
The reader never edits files.

The executable embeds the Svelte 5 reader, styles and notices. No CDN,
JavaScript server, runtime asset directory or Node installation is needed
to serve it. See [reader builds](src-web/README.md) for frontend changes.

### Shared access

`akuna serve --shared /etc/library/sharing.yaml` enables an OAuth resource
server behind a trusted HTTPS gateway. No Space grants by
default. Under `spaces`, set `handbook: {read: authenticated}` for trusted
members or `announcements: {read: public}` for anonymous readers. Neither
permits writes or refresh. See [setup, Entra example and client flows](docs/shared-hosting.md).

### Listeners and local clients

`serve` and `serve --snapshot` share one runtime across the reader (`/web`),
HTTP API (`/api/openapi.json`) and MCP (`/mcp`). Port 9876 is the default.
Bare metal and VMs bind localhost (`127.0.0.1` and `::1`). Containers bind
`0.0.0.0` and `::` with separate IPv4 and IPv6 sockets. Detection checks
`/.dockerenv`, `/run/.containerenv`, the presence of `container` in the
environment and container markers in PID 1 or current-process cgroups.

Optional top-level settings in `.akuna/config.akuna.yaml`:

```yaml
server:
  interfaces: [localhost]
  port: 9876
  host_address: http://localhost:9876
```

- Omit `interfaces` for automatic selection. Explicit lists accept IPs
  and hostnames. Only automatic defaults tolerate an unavailable family.
  All listeners must bind before indexing starts. A busy port fails startup.
- `--listen 127.0.0.1:19876` overrides both interfaces and port with one
  socket. Port zero selects one available port across listeners. Example:
  `akuna serve --listen 127.0.0.1:0`.
- Omit `host_address` to advertise a bound loopback URL locally or the
  HTTPS resource in shared mode. Set it to an exact canonical HTTP(S)
  origin including any nonstandard external port. It controls printed
  client URLs and allowed Host and Origin values, never listener selection
  or permissions. CLI discovery always uses an actual local loopback URL.
- Local mode requires a loopback or wildcard listener and trusts only
  loopback TCP peers. Never proxy untrusted traffic to it. Forward VM
  host loopback to guest loopback and preserve Host and Origin. Forwarding
  headers cannot confer trust. Docker bridge peers require
  [shared hosting](docs/shared-hosting.md) even with loopback publishing.

The optional [Vite frontend](src-web/README.md) uses port 9877 during development.

Open the reader immediately. Status is
available while the storage owner starts. `ready` means retained reads are
available. A first scan can return empty then partial results as batches
commit. Reindexing keeps previous results searchable until publication.

`progress` gives the active phase, Space and real counts when available.
Discovery and extraction interleave, so there is no estimated total.
During model preparation and indexing, `embedded` counts completed
embedding windows for the active Space and pass. A window can finish
before its file is published. Keyword searches and indexed folders read
the last committed version while long documents are embedded.
When progress clears, check `degraded` and `last_error` for unresolved failures.
`revision` changes when visible content is published. Compare it only
within one service instance and access context.

**Breaking API change.** Restart the service with the matching CLI. Update
HTTP clients, MCP prompts and tool allowlists. The old names have no aliases.
MCP `list_spaces`
returns the Space list under `sources`.

| Operation | HTTP | MCP tool |
| --- | --- | --- |
| Readiness, progress and failures | `GET /health` | `get_index_status` |
| Configured Spaces and counts | `GET /api/spaces` | `list_spaces` |
| Total counts | `GET /api/index/metrics` | `get_index_metrics` |
| Indexed directory, including snapshots | `GET /api/index/directory?space=notes` with optional `&path=folder` | `list_indexed_directory` |
| Indexed files in one Space | `GET /api/index/files` | `list_indexed_files` |
| Saved text | `GET /api/index/text` | `read_indexed_text` |
| Saved chunks | `GET /api/index/chunks` | `list_indexed_chunks` |
| Ranked search | `POST /api/index/search` | `search_index` |
| Refresh from sources | `POST /api/index/refresh` | `refresh_index` |
| Grep current sources | `POST /api/live/grep` | `grep_live_files` |

Use query parameters for HTTP GET, JSON for these POSTs and matching
arguments for MCP. Search with `{"query":"cobalt"}`. Optional `options.space`
selects a Space and `options.path` is a glob. Search hits give the `space`
and exact relative `path` for saved text and chunks. Use the zero-based
chunk ordinal as `offset`. File and chunk lists accept `offset` and `limit`.

Refresh with `{}` for all Spaces or provide `space` and an optional relative
`path`. Grep accepts `{"space":"notes","options":{"pattern":"cobalt"}}`.
Omit `space` to grep all configured Spaces.

The live service watches external edits and batches nearby events. It
checks for new or removed ancestor ignore files every two seconds. In a
Space with `follow: true`, a target can have several indexed paths, so a
change can rescan that Space. The watcher uses the targets' real paths.
An unavailable root keeps its saved text and degrades
health until recovery. Watching starts before reconciliation to catch edits
made during startup. Failed watch registrations and incomplete scans retry
every 30 seconds. A recovered watch triggers a full scan of its Space even
if an edit elsewhere restored it. Individual file failures remain visible
until an edit, removal or refresh resolves them. One unsupported file
does not trigger periodic rescans of the collection.

CLI catalog, search, read and index commands reuse the running service.
Both live and snapshot local `serve` publish `serve.json` in the index root.
The CLI checks the loopback URL, service identity, configuration and readiness
before forwarding. The host publishes after opening the index, then
removes its own descriptor before releasing the lease on shutdown.
After a crash the next host replaces stale metadata. Standalone stdio MCP
does not publish a descriptor.

Without a service, each command opens the index
exclusively because even a read can repair derived data. Allow up to two
seconds for another command to finish or a matching service to become
ready. For sustained traffic, run `serve` and wait for a ready `/health`.
Starting a host waits up to half a second for a transient owner.

The CLI can rediscover once after a transport failure or HTTP 503 on a
read within that two-second window. It never resends a dispatched refresh.
Forwarded requests have a five-minute timeout. If a refresh loses its
reply, check the index before retrying because the host may still finish.
Restart after configuration changes. Use HTTP MCP while
the service owns the index, or launch `akuna mcp` for standalone stdio.
Both `serve --snapshot` and `mcp --snapshot` expose status and indexed
reads. They omit live access, refresh and source watching.

Ctrl+C stops admission and interrupts scans at safe boundaries. A running
decoder, tokenizer, inference batch, native watch setup, storage repair
or publication can delay exit. Long documents stop between model batches.
Applied file changes finish reconciliation. Interrupting a forwarded CLI
request stops the wait. The server may still finish it.

In local mode, loopback clients can read
indexed content without authentication. Use only on a trusted machine.

### Live files over HTTP and MCP

Direct access to originals defaults to `disabled` for every Space. Set
`source_access: read_only` for listing and downloads or `read_write` for
edits. Restart the host after changing configuration. Any local client
that can reach the service can use these permissions. Enable writes only
for trusted folders on a trusted machine.

```yaml
index:
  spaces:
    - name: notes
      path: notes
      source_access: read_write
```

Use a Space name and an exact UTF-8 relative path with forward slashes.
The parent directory must exist. Listing returns immediate children in
path order, including empty directories. Hidden, ignore and glob settings
apply. Direct access excludes symlinks even with `follow: true`, hard-linked
files, special files, index storage, nested Space roots and control paths
such as `.git`, `.ignore`, `.gitignore` and `.akuna`. Use distinct roots.
Live file operations support Linux and macOS. Snapshots omit these routes
and tools. Saved text stays available offline via `GET /api/index/text`
and `read_indexed_text`.

| Operation | HTTP | MCP tool |
| --- | --- | --- |
| List root or folder | `GET /api/live/directory?space=notes` with optional `&path=folder` | `list_live_directory` |
| Read original | `GET /api/live/file?space=notes&path=folder/note.txt` | `read_live_text` for UTF-8 or `download_live_file` for bytes |
| Create without overwrite | `POST /api/live/file` | `create_live_file` |
| Replace existing file | `PUT /api/live/file` | `replace_live_file` |
| Delete file only | `DELETE /api/live/file` | `delete_live_file` |

For each HTTP file method, URL-encode `space` and `path` as query parameters.
GET streams an attachment. POST and PUT take raw bytes with
`Content-Type: application/octet-stream` (4 MiB maximum). DELETE takes no
body. Success returns 201 for create and 200 otherwise. Invalid paths,
denied access, missing files and create conflicts return 400, 403, 404
and 409 respectively. Replacement publishes a new file with the original
ordinary permission bits. Ownership, ACLs and extended attributes may change.

For MCP, pass `{"space":"notes","path":"folder/note.txt"}` to read or
delete. To create or replace, include `"content":"hello"` for text or
`"content":"AP8=","encoding":"base64"` for binary. HTTP MCP requests
must fit 4 MiB including JSON and encoding. `read_live_text` accepts up to 1 MiB.
`download_live_file` returns up to 1 MiB in `content_base64`. Decode each part
and append the bytes. Repeat with `offset` set to the previous `next_offset`
until it is null. Keep the source unchanged across chunks.

Each mutation refreshes the affected path before replying. Check
`applied` and `refresh.failures`. HTTP 422 or MCP `isError: true` with
`applied: true` means the original **already changed**. For example, an
invalid workbook remains on disk while search keeps any last good text.
Fix the reported issue and retry `refresh_index` or
`POST /api/index/refresh` instead of repeating the mutation.
`/health` tracks unresolved refresh failures.

## Core Features

Use [`akuna-core`](src-crates/core/README.md) directly from Rust. Run the
[self-contained example](src-crates/core/examples/local_search.rs) with
`cargo run -p akuna-core --features keyword --example local_search`.
Use `keyword` alone for persistent UTF-8 search without ML dependencies.
The `indexing` feature adds document extraction, OCR and model-aware search.

Every AI/ML model in this library is ported to full Rust-native inference using [Burn](https://burn.dev), meaning native hardware acceleration and simple packaging when using this library in your own projects.

| Feature                                           | Kind          | Models / Formats                                                             |
| ------------------------------------------------- | ------------- | ---------------------------------------------------------------------------- |
| [`extraction`](./src-crates/core/src/extraction/) | Text & Code   | `html` / `xhtml` / `xml` / `rss` / `rtf` / `md` / `csv` etc.                 |
|                                                   | Office        | `pdf` / `doc` / `docx` / `pptx` / `xlsx` / `epub`                            |
|                                                   | Images (OCR)  | `png` / `jpg` / `heic` / `webp`                                              |
| [`search`](./src-crates/core/src/search/)         | Grep          | regex over plain text + extracted documents (`akuna grep`)                   |
| [`ocr`](./src-crates/core/src/ocr/)               | Detection     | `PP-OCRv6` — tiny / small / medium                                           |
|                                                   | Recognition   | `PP-OCRv6` — tiny / small / medium                                           |
|                                                   | Layout        | `PP-DocLayoutV3`                                                             |
| [`detection`](./src-crates/core/src/detection/)   | File Types    | `Magika` — 200+ types: documents, images, audio/video, archives, fonts, code |
| [`embedding`](./src-crates/core/src/embedding/)   | MiniLM        | `MiniLM-L6` / `MiniLM-L12`                                                   |
|                                                   | BGE (en v1.5) | `bge-small` / `bge-base` / `bge-large`                                       |
|                                                   | MPNet         | `all-mpnet-base-v2`                                                          |
|                                                   | BGE-M3        | `bge-m3`                                                                     |
| [`reranking`](./src-crates/core/src/reranking/)   | Reranker      | `bge-reranker-base`                                                          |

## Workspace Crates

| Crate        | Path                                       | Purpose                                                                       |
| ------------ | ------------------------------------------ | ----------------------------------------------------------------------------- |
| `akuna`      | [`./src-crates/app/`](./src-crates/app/)   | CLI, local HTTP and MCP service, and embedded web reader.                     |
| `akuna-core` | [`./src-crates/core/`](./src-crates/core/) | Core rust library. Knowledge tooling library with feature-gated modules.      |
| `akuna-ffi`  | [`./src-crates/ffi/`](./src-crates/ffi/)   | Foreign-language bindings for `akuna-core` (for use in python, js etc.)       |

### Project Direction

> In a world where everything is a subscription, will we have to rent our own knowledge?

This was the question that started this project. This project aims to bring the knowledge-building & retention local, so that it is not captured and sold back to us as a subscription.

- Vision language model inference for smarter OCR
- Summarisation model inference for text-content summary
- Syntax-tree-aware extraction (document parts based on actual tree not just arbitrary chunking)
- Entity recognition & reification (extract recognisable structured data from textual content)
- Abstracted storage standards for graph & vector databases (simple api to many backends)
- Live 'alpha' building, to autonomously boost contents' meaning & usefulness (the real end goal...)
