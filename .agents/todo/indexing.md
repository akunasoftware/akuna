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
- `ws-check.sh` remains blocked by ZIP 8.6 advisories
  (`RUSTSEC-2026-0367`, `0368`, `0369`).
  Burn-store 0.21 requires ZIP 8; ZIP 9 needs a broader Burn-stack upgrade.
  Rustls was minimally updated from 0.23.45 to patched 0.23.46.

## Open decisions

- Relative space-path base and whether indexing accepts zero spaces.
- Core/product config ownership and independent indexing feature gating.
- Keep ML calls synchronous pending `concurrency-design.md`.

## Sources

- Prior user decisions: OpenCode session `ses_ece0ec838ffeqe85Iod81Mo7mu`.
- Scope correction: session `ses_eb8a3ce54ffeaukt97OrY6OF0o`.
- WIP/context reviews: `ses_eb8a3a36bffe1xaCi7PQ8jj6pa` and
  `ses_eb8a2f2f5ffe6MVM5vFps6OQFY`.
