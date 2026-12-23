#!/usr/bin/env bash
# Builds the native mod folder (pf-content build --native) and type-checks its source as ONE crate against the mod
# API of the Horizon checkout in rust/.horizon, the way the launcher sees it: the pure crates as modules, no file
# read at compile time, the API as the only dependency. The launcher's own build (horizon-launcher native-build) is
# the player's step; this check needs no game and no launcher.
#
# Usage (from anywhere): bash rust/crates/pf-horizon-mod/check-package.sh
# Needs rust/.horizon at the commit pf-content's native.rs pins (git clone of Horizon, detached).
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
rust="$(cd "$here/../.." && pwd)"
repo="$(cd "$rust/.." && pwd)"
out="$rust/target/horizon-mod-native"
check="$rust/.horizon-target/pkgcheck"

api="$rust/.horizon/crates/horizon-mod-api"
[ -d "$api" ] || { echo "check-package: no Horizon checkout at rust/.horizon" >&2; exit 2; }
pin="$(sed -n 's/^pub const HORIZON: &str = "\(.*\)";$/\1/p' "$rust/crates/pf-content/src/native.rs")"
have="$(git -C "$rust/.horizon" rev-parse HEAD)"
[ "$pin" = "$have" ] || { echo "check-package: rust/.horizon is at $have, the mod pins $pin" >&2; exit 2; }

(cd "$rust" && cargo run -q -p pf-content --release -- build --repo "$repo" --out "$out" --native)

mkdir -p "$check"
# The launcher's manifest with the API by its place in the checkout, and the folder's src/ as the crate.
to_native() { if command -v cygpath >/dev/null 2>&1; then cygpath -m "$1"; else printf '%s' "$1"; fi; }
cat > "$check/Cargo.toml" <<TOML
[package]
name = "mod-polishforests"
version = "0.0.0"
edition = "2024"

[lib]
path = "$(to_native "$out/polishforests/src/lib.rs")"

[dependencies]
horizon-mod-api = { path = "$(to_native "$api")" }

[workspace]
TOML
cp "$here/Cargo.lock" "$check/Cargo.lock" 2>/dev/null || true
(cd "$rust" && cargo check --manifest-path "$check/Cargo.toml" --target-dir "$rust/.horizon-target/modcheck")
echo "check-package: the packed source type-checks against Horizon $have"
