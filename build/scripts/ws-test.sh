#!/usr/bin/env bash
# cargo test workspace. [needs: cargo]

set -euo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/ws-env.sh"

# Run all Rust tests and doctests with the complete capability set.
cargo test --workspace --all-features

# The full build excludes the lightweight reader and vector-store safeguards.
cargo test --package akuna-core --no-default-features --features keyword --lib indexing::tests
