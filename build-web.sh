#!/bin/sh
# Builds the browser/PWA version into dist/web, or the folder given.
set -e
cd "$(dirname "$0")"
out=${1:-dist/web}
cargo rustc --release --lib --target wasm32-unknown-unknown --crate-type cdylib
mkdir -p "$out"
cp web/index.html web/shell.js web/sw.js web/manifest.webmanifest web/icon-*.png "$out"/
cp target/wasm32-unknown-unknown/release/lanternkin.wasm "$out"/
ls -lh "$out"/lanternkin.wasm
