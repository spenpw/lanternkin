# Backlog

Next up is at the top.

1. **Map.** See where you are on Tarnholm and the outer isles, and how places connect.
2. **Bug: Linux saves don't come back.** Reported with the `.deb` on a second dev box: after saving, the next launch
   offers no Continue. Not reproduced yet; save, close and relaunch works on a clean Debian 12.
   - On that box `~/.local/share/lanternkin` doesn't exist and `XDG_DATA_HOME` is unset in the terminal, so the save was
     never written there: either the write failed or it went to another folder.
   - The game says "Game saved." even when writing the file fails. Show the failure and its reason on screen.
   - A save that can't be read is treated as no save, and a new game then overwrites it. Say so, and keep a copy.
   - Saves belong in `$XDG_DATA_HOME/lanternkin`, or `~/.local/share/lanternkin` if that isn't set.
3. **Legendary kin.** Rare, one-of-a-kind kin with their own legends, build-up, places and battles, going well beyond
   today's isle guardians.
4. **More storyline, with a villain gang.** An original crew with grunts, bosses, hideouts and a scheme that runs through
   the whole story, plus other groups and rivals. The gang could be after the legendary kin, tying in with item 3.
