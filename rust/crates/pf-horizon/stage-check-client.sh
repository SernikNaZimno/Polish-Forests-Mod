#!/usr/bin/env bash
# Type-checks the native bundle inside the whole pinned Horizon workspace (horizon-client included): stage-client.py
# applies the bundle's module, crate and every injection to a synced copy, then `cargo check -p horizon-client`.
# From the worktree root, through the slot tool:
#   bash .../slot.sh run heavy -- bash rust/crates/pf-horizon/stage-check-client.sh > rust/pf-horizon-client-check.log 2>&1
set -euo pipefail
cd "$(dirname "$0")/../.."          # rust/
python crates/pf-horizon/stage-client.py
cargo check --manifest-path .horizon-target/client-stage/Cargo.toml -p horizon-client --target-dir .horizon-target/client "$@"
