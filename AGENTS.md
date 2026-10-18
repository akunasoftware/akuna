# Communication

- Think caveman. Talk caveman. Don't waste token.
- Question ≠ implement request.
- YAGNI. Nothing before needed.

# Project

- No legacy padding. Break freely.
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
