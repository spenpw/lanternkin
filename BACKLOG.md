# Backlog

Next up is at the top.

1. **Map.** See where you are on Tarnholm and the outer isles, and how places connect.
2. **Show the controls, per platform.** Each platform's shell owns its list; the shared game code holds no key names.
   - Desktop: the window has no other interface, so `main.rs` passes its list in for the game to draw, on first launch and
     under Options. Show gamepad buttons when a gamepad is in use.
   - R36S: the same screen, with its button names.
   - Web: in the page's own Settings menu, for keyboard and gamepad. Touch buttons are already labelled.
3. **Safer saves.** (The Linux "no Continue" report turned out to be fine.)
   - The game says "Game saved." even when writing the file fails. Show the failure and its reason on screen.
   - A save that can't be read is treated as no save, and a new game then overwrites it. Say so, and keep a copy.
4. **Legendary kin.** Rare, one-of-a-kind kin with their own legends, build-up, places and battles, going well beyond
   today's isle guardians.
5. **More storyline, with a villain gang.** An original crew with grunts, bosses, hideouts and a scheme that runs through
   the whole story, plus other groups and rivals. The gang could be after the legendary kin, tying in with item 4.
6. **Puzzles.** Things to work out in caves, ruins and hideouts, such as boulders, switches, light beams and riddles.
   Each needs a way to reset, and must never leave a player or a save stuck. The gang's hideouts and the legendary kin's
   lairs are natural homes for the best ones.
