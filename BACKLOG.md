# Backlog

Next up is at the top.

1. **Map.** See where you are on Tarnholm and the outer isles, and how places connect.
2. **Bug: Linux saves don't come back.** Reported with the `.deb` on a second dev box: after saving, the next launch
   offers no Continue. Not reproduced yet; save, close and relaunch works on a clean Debian 12.
   - The game says "Game saved." even when writing the file fails. Show the failure and its reason on screen.
   - A save that can't be read is treated as no save, and a new game then overwrites it. Say so, and keep a copy.
   - Saves belong in `$XDG_DATA_HOME/lanternkin`, or `~/.local/share/lanternkin` if that isn't set.
