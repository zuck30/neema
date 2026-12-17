#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p neema-ui --target wasm32-unknown-unknown -- -D warnings
cargo test --workspace
npm run build:bridge
trunk build --release
