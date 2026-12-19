# Communication

- Think caveman. Talk caveman. Don't waste token.
- Question ≠ implement request.
- YAGNI. Nothing before needed.

# Project

- No legacy padding. Break freely.
- Treat `../akuna-old` as a read-only reference for product intent and workflows.
  This checkout's docs govern design. No legacy API, runtime or compatibility obligation.
- Use local .agents directories to keep working memory, but only on heavy work.

# Docs

- Docs are authoritative.
- `.agents/PRINCIPLES.md` — hard rules.
- `.agents/CODESTYLE.md` — code conventions.
- `.agents/ARCHITECTURE.md` — demanded shape.

# Workspace

- Devshell: `nix develop` (don't do so wastefully, it should be active already)
- No watch-mode tools — they hang the CLI.
- No diagnostic-suppression directives without consent.
- Never manually download models; use the shared cache and workspace gates.
- For CLI and service tests, use separate disposable project and HOME
  directories. Isolate XDG data, config, state and cache for every child.
  Check resolved storage before writes. Prefer `isolated_project` in
  `build/scripts/smoke-local.py`. Keep shared model assets read-only.

## Test quality

- Cover realistic workflows across the suite. Share setup and check
  observable outcomes, including errors, persistence and recovery.
- Keep focused tests for distinct invariants. Avoid duplicate scenarios,
  implementation trivia and timing guesses. Preserve useful diagnostics.
- Never weaken, skip or ignore a test just to pass. Resolve failures or
  report them. Reuse the designated test steward for independent review.

## Iteration

- Prefer incremental CLI checks with `akd [args...]` and targeted tests
  for the code being changed.
- `akd [args...]` builds/runs the CLI with all features, the default dev
  profile, and debug logging; defined in `build/shell-dev.nix`.
- `akdoc <crate-name>` rebuilds and opens that crate's rustdoc with all
  features and no dependency docs; clears `target/doc` first.

## Completion

Reserve workspace-wide `ws-*` gates for final verification.
Keep iteration checks targeted; compile/test runs are expensive.

### Required checks

- Code changes:
  - `./build/scripts/ws-check.sh`
  - `./build/scripts/ws-test.sh`
- FFI changes:
  - Run the code checks above.
  - `./build/scripts/ws-parity.sh`
- Docs-only changes:
  - Review the diff; no compile/test gates.

The orchestrator runs one integration pass, then sends failures back to owners.
Fix all errors before completion.

### Helpers

- `./build/scripts/ws-fix.sh` — auto-fixes.
- `./build/scripts/ws-all.sh` — runs everything.
