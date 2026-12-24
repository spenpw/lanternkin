#!/bin/sh
# Cross-builds from Linux into dist/. Zig is only the linker for other platforms;
# the glibc suffix keeps the Linux and handheld binaries working on older systems.
set -e
cd "$(dirname "$0")"
export PATH="$PWD/.tools/bin:$PWD/.tools/zig:$PATH"
mkdir -p dist/linux dist/windows dist/macos-arm dist/macos-intel dist/r36s/lanternkin
# Each target builds in its own folder, so they can run side by side.
pids=
for t in x86_64-unknown-linux-gnu.2.27 aarch64-unknown-linux-gnu.2.27 x86_64-pc-windows-gnu aarch64-apple-darwin x86_64-apple-darwin; do
  cargo zigbuild --release --target "$t" & pids="$pids $!"
done
for p in $pids; do wait "$p"; done
cp target/x86_64-unknown-linux-gnu/release/lanternkin dist/linux/
cp target/aarch64-unknown-linux-gnu/release/lanternkin dist/r36s/lanternkin/
cp ports/Lanternkin.sh dist/r36s/
for t in x86_64-pc-windows-gnu:windows/lanternkin.exe aarch64-apple-darwin:macos-arm/lanternkin x86_64-apple-darwin:macos-intel/lanternkin; do
  f=lanternkin; case "$t" in *windows*) f=lanternkin.exe;; esac
  cp "target/${t%%:*}/release/$f" "dist/${t##*:}"
done
# The commit count makes each package newer than the last, so installing one upgrades.
if command -v cargo-deb >/dev/null; then
  cargo deb -q --no-build --target x86_64-unknown-linux-gnu --deb-revision "$(git rev-list --count HEAD)" -o dist/linux/lanternkin.deb
else
  echo "cargo-deb not installed, so dist/linux/lanternkin.deb was not rebuilt" >&2
fi
