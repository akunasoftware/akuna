# Akuna Search — `akuna grep`

## Goal

Indexless search first.
A small `akuna grep` command covering the useful subset of `ripgrep-all`, built entirely from our own tooling.

- Traversal, detection, dispatch, extraction: ours (`akuna-core`).
- Matching machinery: upstream ripgrep crates, nothing else.
- No `rga` adapter system, no `rg` fork, no external processes.

## Ownership

All behavior lives in the library.
The app binary does clap parsing and one library call, nothing more.

```text
akuna-core/src/search/          capability root
├── mod.rs                      WalkOptions + walk helper, SearchError
├── error.rs                    SearchError enum
└── grep/
    ├── mod.rs                  GrepOptions, GrepSearcher, dispatch
    └── tests.rs

akuna/src/cli/grep.rs           clap args → library call
```

Placement rule:

- `search/` root holds only pieces a second search algorithm would reuse.
- Today that is exactly the traversal rules (`WalkOptions` + `walk`).
- Everything grep-specific stays in `search/grep/`.
- Lift anything else out of `grep/` only when a second consumer actually lands.

## What already exists (do not rebuild)

Detection and extraction are implemented and feature-gated in core:

- `detection::FileTypeDetector` — Magika model + extension rule fast path.
  `identify_bytes` / `identify_file`, blocking.
- `extraction::{extract_file, extract_bytes}` —
  mime-dispatched pdf / office / epub / html / markdown / OCR pipeline.
  `ExtractionConfig { return_content: true }` yields flattened
  `ExtractionResult.text`.

The grep layer consumes these as-is.
It adds no new extraction or detection abstractions.

## Pipeline

```text
paths / stdin
    │
    ▼
walk (ignore crate, WalkOptions)
    │
    ▼
dispatch
    │
    ├── known text extension ─► search_path (streams / mmaps the file)
    │
    ├── unknown extension ───► detect (Magika model on a byte sample)
    │                             ├── is_text ──► search_path
    │                             └── other ───► extract_file → text bytes
    │                                               │
    │                                               ▼
    │                                          search_slice, display label
    │                                          = source path
    └── unsupported ────────► skip silently

all branches ─► grep-printer ─► stdout
```

Dispatch note:

- Extension rules are cheap and text-only; the model only sees files with
  unknown extensions, so source trees rarely pay for inference.
- Image OCR is opt-in from the CLI (`--ocr`); without it images skip
  like any unsupported type. The library default keeps OCR on.
- Text files stream; extraction only runs on non-text files.
- `extract_file` re-detects internally, so non-text files detect twice.
  Accepted cost; detection is cheap relative to extraction.
  `ponytail:` ceiling — dedupe only if measurement shows it hot.

## Search engine

Upstream crates, wired once:

| Crate           | Use                                     |
| --------------- | --------------------------------------- |
| `grep-regex`    | `RegexMatcherBuilder` pattern flags     |
| `grep-searcher` | `Searcher` over path / reader / slice    |
| `grep-printer`  | `Standard` and `Summary` output formats  |

Shapes:

- `GrepOptions` — flat fields, working `Default`, no builders.
- `GrepSearcher` — actor built from options; owns matcher + searcher.
- One search call per file:
  - text file → `searcher.search_path(matcher, path, sink)`
  - extracted text → `searcher.search_slice(matcher, bytes, sink)`
- Display identity via `printer.sink_with_path(matcher, path)`:
  - real files keep their original path
  - stdin prints `<stdin>`
  - no temporary paths ever leak.
- Output modes:
  - default → `Standard`
  - `-l` / `-c` → `Summary`.

## CLI surface

```text
akuna grep <PATTERN> [PATH...]
```

```bash
akuna grep "foobar" .
akuna grep -i "invoice" ~/Documents
cat report.pdf | akuna grep "revenue"
```

Flags:

```text
-i, --ignore-case
-S, --smart-case            (loses to -i when both given)
-F, --fixed-strings
-w, --word-regexp

-n, --line-number           (default: on for terminal output)
-N, --no-line-number
-C, --context <N>
-B, --before-context <N>
-A, --after-context <N>

-g, --glob <GLOB>           (repeatable)

--hidden
--no-ignore
--follow

-l, --files-with-matches
-c, --count

--ocr                       (opt-in: OCR image files before searching)
--color <WHEN>              auto | never | always (default auto)
```

Path defaults follow `rg`:

- no paths + terminal stdin → search `.`
- no paths + piped stdin → search stdin.

No `--type`: it needs a type registry we do not have yet.
No wider `rg` compatibility; each flag above is a flat options field.

## stdin

Only used when stdin is piped, never a terminal.
Bytes are read once, then dispatched by content:

```text
stdin bytes → identify_bytes → is_text ? search_slice(raw)
                                 : extract_bytes → search_slice(text)
```

Labeling follows `rg`:

- plain matches print bare lines
- `-l` / `-c` label stdin `(stdin)`
- files always print their source path.

## Concurrency

Unit of work: one file.

- Bounded `spawn_blocking` + `JoinSet`, worker count from
  `available_parallelism`.
- Same proven pattern as the removed `index` command, moved into the library.
- Printing serialized behind one stdout lock; search and extraction run
  parallel.
- One global worker limit.
  No per-stage limits until measurement demands them.

## Line semantics

Line numbers refer to the extracted text, not the source document.
Fine for now; do not block on source-coordinate mapping.
`ponytail:` ceiling — a page/offset mapping lands with provenance-aware
output, if ever needed.

## Rejected abstractions

Recorded so they are not reintroduced:

- `SearchInput` / `SearchableDocument` / `SearchableContent` streaming layer —
  extraction returns `String`; `search_slice` takes `&[u8]`.
- `TextExtractor` trait + `ExtractionInput` — duplicates the existing
  extraction pipeline.
- `VirtualPath` — display label is a `&Path` argument today.
- `GrepEngine` owning matcher + searcher + printer — printer is stdout-bound
  and per-call; the actor builds sinks per search.
- Umbrella `grep` crate — individual crates are explicit.

## Dependencies

Workspace level, consumed by core's `search` feature:

```toml
grep-matcher = "0.1.9"
grep-regex = "0.1.14"
grep-searcher = "0.1.17"
grep-printer = "0.3.1"
ignore       = "0.4"   # moves from app to core (search feature)
```

`search = ["extraction", "dep:ignore", "dep:grep-matcher", ...]`;
added to `full`; app consumes `full`.

## Removals

- The `akuna index` command is deleted.
  Indexless search replaces it.
  The app loses its `ignore` dependency when the walker moves to core.
