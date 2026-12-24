#!/bin/sh
# Builds the browser/PWA version into dist/web, or the folder given.
set -e
cd "$(dirname "$0")"
out=${1:-dist/web}
cargo rustc --release --lib --target wasm32-unknown-unknown --crate-type cdylib
mkdir -p "$out"
cp web/index.html web/shell.js web/sw.js web/manifest.webmanifest web/icon-*.png "$out"/
cp target/wasm32-unknown-unknown/release/lanternkin.wasm "$out"/
# The page compares its own build number with version.txt to offer updates.
build=$(cat "$out"/lanternkin.wasm "$out"/index.html "$out"/shell.js "$out"/sw.js | sha256sum | cut -c1-12)
sed -i "s/@BUILD@/$build/" "$out"/shell.js
echo "$build" > "$out"/version.txt
ls -lh "$out"/lanternkin.wasm
