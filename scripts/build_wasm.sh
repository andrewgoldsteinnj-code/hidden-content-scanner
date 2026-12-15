#!/usr/bin/env bash
# Builds site/scanner.wasm. Needs rustup target wasm32-unknown-unknown. No crates are downloaded.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release --target wasm32-unknown-unknown --lib --locked
cp target/wasm32-unknown-unknown/release/hidden_content_scanner.wasm site/scanner.wasm
ls -l site/scanner.wasm
