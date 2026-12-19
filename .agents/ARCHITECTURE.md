# Architecture

Demanded shape. Code aligns to this.

## Purpose

One embedded package: the whole knowledge-tooling toolset, usable from any
language, anywhere.

## Split

- `src-crates/core` — the library. All capabilities, all intelligence.
- `src-crates/app` — the product. CLI on the library.
- `src-crates/ffi` — the bindings. Dumb mirror.
- `build/` — packaging, devshell, `ws-*` gate scripts.

## Library boundary

Core owns reusable workflows, domain types, defaults, validation and policy.
A Rust caller must be able to run a workflow without the app or its transports.
Keep flags, terminal and network I/O, presentation, configuration discovery,
request budgets and service lifecycle in the app. CLI, HTTP and MCP adapters
call the same core operations. Test policy in core and wiring at the boundary.

## Retained index lifecycle

One root lease and one writer. Core owns traversal, cooperative cancellation,
progress and coherent publication. The app installs signals, schedules work
and serves status outside the queue. Watch before reconciling. Admit bounded
retained reads between units of work. Publish growing batches on first fill,
keep the previous result during reindexing and never infer removal from a
partial walk. Finish applied changes and publication before releasing ownership.
Remove matching discovery metadata under the lease.

## Hosted access

Keep trusted local CLI, stdio and loopback peers separate from opt-in
shared hosting. Bind all interfaces before starting one runtime and lease.
Keep the advertised origin separate from the local CLI discovery address.
Wildcard binding grants no access. Local HTTP requires a loopback TCP peer.
The app validates broker credentials, resolves per-Space
grants once per request and applies them across HTTP, web and stateless MCP.
Core applies permitted Space sets before retrieval, scoring and counts.
Default deny. Broad authenticated or public reading requires an explicit
Space grant. Live access remains capped by source policy and hosting mode.
See [shared hosting](../docs/shared-hosting.md).

## Web reader

The owner chose Svelte 5 and Vite for the first reader milestone. Keep
the UI in `src-web` as a thin client of the same loopback HTTP API. The app
embeds the checked-in build so Cargo and Nix can ship a single executable
without a frontend build or runtime. CI checks that a locked rebuild agrees.
Keep indexed text separate from live originals. Snapshots have no live access.
Editing is deferred. UI dependencies stay out of core and bindings.

## Structure

- Capability = independently feature-flagged library module; `full`
  aggregates; product and bindings consume `full`.
- Capabilities get module tests; bindings get parity suites, never unit
  tests. Python parity suites compare custom implementations against named
  upstream Python references; core owns behavioral tests.
- Content-processing engine invocations each leave one metered audit
  record: duration, engine, output counts.
- Model configs, tokenizers, and weights are fetched into a configurable
  cache; inference runs entirely in the embedded stack.

## Traversal and filtering

The goal is to match or exceed legacy Akuna’s filtering capabilities.
Use ripgrep’s `ignore` walker and native filtering and matching APIs wherever
possible to keep traversal and filtering simple, reliable and fast.
Share filtering semantics across consumers. Limit custom code to necessary
Akuna-specific behavior and preserve Space access and containment checks.
