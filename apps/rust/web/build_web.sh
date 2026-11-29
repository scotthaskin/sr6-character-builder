#!/usr/bin/env bash
# Builds the web app (the engine as WebAssembly + this front end) into web/dist-web/, a static site: open it from any
# web server (python3 -m http.server -d web/dist-web), or publish it (GitHub Pages). Needs the wasm32-unknown-unknown
# Rust target and wasm-bindgen-cli of the same version as the wasm-bindgen crate (in .toolchain/wasm-bindgen; README).
set -euo pipefail
HERE="$(cd "$(dirname "$0")/.." && pwd)"          # apps/rust
cd "$HERE"
T="$HERE/.toolchain"
export RUSTUP_HOME="$T/rustup" PATH="$T/wasm-bindgen/bin:$T/node/bin:$T/cargo/bin:$PATH"
OUT="$HERE/web/dist-web"
rm -rf "$OUT" && mkdir -p "$OUT/pkg"
CARGO_TARGET_DIR="$HERE/target/wasm" cargo build --lib --release --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir "$OUT/pkg" "$HERE/target/wasm/wasm32-unknown-unknown/release/sr6.wasm"
(cd web && { [ -d node_modules ] || npm ci --no-audit --no-fund; } && npm run build-web --silent)
cp "$HERE/../../shared/sr6data.json" "$OUT/"
cp "$HERE/resources/icon.png" "$OUT/favicon.png"          # the tab icon
echo "Built the web app in $OUT ($(du -sh "$OUT" | cut -f1))"
