#!/bin/bash
# Link the calculator edition as an app, which runs from flash and leaves the memory free, and pack it into an installer.
# Run ce/build.sh first. APPTOOLS is a clone of https://github.com/alessiodam/CE_app_tools (GPL-3), which is only copied
# into the build folder. EXPERIMENTAL: the installer writes to the calculator's flash, so try it in an emulator.
set -euo pipefail
cd "$(dirname "$0")"
SDK=$(realpath "${FERRISCE:-$HOME/.local/opt/ferrisce}")
TOOLS=$(realpath "${APPTOOLS:-$HOME/.local/opt/ce-apptools/CE_app_tools}")
ASM=target/ez80-none-elf/release/ce/LANTERN.s
[ -f "$ASM" ] || { echo "Run ce/build.sh first."; exit 1; }
B=target/app; rm -rf "$B"; mkdir -p "$B/ce/src" "$B/app_tools"
ln -s "$(realpath "$SDK/.tools/CEdev")" "$B/CEdev"
cp -r "$TOOLS/app.mk" "$TOOLS/src" "$TOOLS/installer" "$B/app_tools/"
# Real calculators stop answering when sent pieces near 64 KB.
sed -i 's/^PART_MAX = 65500$/PART_MAX = 30000/' "$B/app_tools/installer/pack.py"
grep -q '^PART_MAX = 30000$' "$B/app_tools/installer/pack.py"
cp "$ASM" "$B/ce/src/rust.s"
cp "$SDK"/compiler/rt/*.s "$B/ce/src/"
echo 'typedef int empty_unit;' > "$B/ce/src/stub.c"
cat > "$B/ce/makefile" <<'M'
NAME = LANTERN
PROGRAM = LKSETUP
DESCRIPTION = "Lanternkin installer"
APPLICATION = YES
APPLICATION_DESCRIPTION = "Lanternkin"
APP_TOOLS = ../app_tools
APP_PARTS = LKAPP
APP_INLINE_MAX = 25000
CFLAGS = -Wall -Wextra -Oz
CEDEV_TOOLCHAIN = ../CEdev
include $(CEDEV_TOOLCHAIN)/meta/makefile.mk
include $(APP_TOOLS)/app.mk
M
PATH="$PWD/$B/CEdev/bin:$PWD/$B/CEdev/binutils/bin:$PATH" make -C "$B/ce"
ls -l "$B/ce/bin"
