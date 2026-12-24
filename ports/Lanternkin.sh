#!/bin/bash
# Launcher for R36S and similar handhelds (ArkOS, ROCKNIX, muOS...). Copy next to the
# "lanternkin" folder inside your ports folder.
for d in /opt/system/Tools/PortMaster /opt/tools/PortMaster "${XDG_DATA_HOME:-$HOME/.local/share}/PortMaster" /roms/ports/PortMaster; do
  [ -f "$d/control.txt" ] && controlfolder="$d" && break
done
if [ -n "$controlfolder" ]; then
  source "$controlfolder/control.txt"
  type get_controls >/dev/null 2>&1 && get_controls
  [ -n "$sdl_controllerconfig" ] && export SDL_GAMECONTROLLERCONFIG="$sdl_controllerconfig"
fi
cd "$(dirname "$(readlink -f "$0")")/lanternkin" || exit 1
export LANTERNKIN_HOME="$PWD"
chmod +x ./lanternkin 2>/dev/null
./lanternkin --fullscreen > log.txt 2>&1
type pm_finish >/dev/null 2>&1 && pm_finish
exit 0
