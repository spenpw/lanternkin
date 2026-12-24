#!/bin/sh
# Cross-builds from Linux into dist/. Zig is only the linker for other platforms;
# the glibc suffix keeps the handheld binary working on older firmware.
set -e
cd "$(dirname "$0")"
export PATH="$PWD/.tools/bin:$PWD/.tools/zig:$PATH"
cargo build --release
mkdir -p dist/linux dist/windows dist/macos-arm dist/macos-intel dist/r36s/lanternkin
cp target/release/lanternkin dist/linux/
# Each target builds in its own folder, so they can run side by side.
pids=
for t in aarch64-unknown-linux-gnu.2.27 x86_64-pc-windows-gnu aarch64-apple-darwin x86_64-apple-darwin; do
  cargo zigbuild --release --target "$t" & pids="$pids $!"
done
for p in $pids; do wait "$p"; done
cp target/aarch64-unknown-linux-gnu/release/lanternkin dist/r36s/lanternkin/
cp ports/Lanternkin.sh dist/r36s/
for t in x86_64-pc-windows-gnu:windows/lanternkin.exe aarch64-apple-darwin:macos-arm/lanternkin x86_64-apple-darwin:macos-intel/lanternkin; do
  f=lanternkin; case "$t" in *windows*) f=lanternkin.exe;; esac
  cp "target/${t%%:*}/release/$f" "dist/${t##*:}"
done
