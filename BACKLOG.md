# Backlog

Next up is at the top.

4. **Legendary kin.** Rare, one-of-a-kind kin with their own legends, build-up, places and battles, going well beyond
   today's isle guardians.
5. **The rest of the story.** Corrie, the six beacon trials, the Bushel's first half and the Wardens' lessons are in. Still to come:
   Farwick and the Granary, where the gang's part ends, following `docs/STORY.md`.
9. **The final four.** Four masters and then a champion, fought back to back with no going home to heal in between.
   Decide where it sits in the story, next to Umbrahart and the Endless Trial. Corrie is there too. See `docs/STORY.md`.
10. **More for the other villages.** Fishing, the Lily Dash, glassblowing, changing markets, two new houses and dressed-up
    lit villages are in. Still to come:
    - A pastime for each village without one, such as a kin contest.
    - More houses to go into, and more people whose lines and favours change as the story moves on.
11. **More music.** Every village and most places now have their own tune. Still to come: themes for the gang, the rival,
    legendary kin and the final four.

Agreed on 24 December 2026. Every one of these must belong to Tarnholm: lanterns, light,
the Hush and kin. The names here are working names.

17. **Kin looking for a new hearth.** Villagers swap a kin of yours for one that is hard to find, each with a reason of its own.
19. **The Warming House.** Two kin left by its hearth may bring a glowing egg, which hatches as you carry it by lantern light. The baby
    takes after its parents and can know a move it wouldn't normally learn.
20. **Lamplighting hour.** Day turns to dusk and night, some kin only come out in the dark, and villages light their lamps. A village
    whose beacon is out has much darker nights.
21. **Two lanterns.** Two-on-two battles, with moves that hit both or help a partner. The largest of these.
22. **The Shuttered Hall.** Battles with special rules behind each shuttered window: borrowed teams, one type only, small kin only.
23. **Your own hearth.** A house to fill with furniture, trophies and your blown-glass lanterns, with your kin wandering about.
24. **Glow gardens.** Plant berries that ripen by lamplight, come back later, and use them for healing or cooking treats.
25. **The Shadow Show.** Kin perform in front of a lantern and are judged on their shadows: style, not strength. Perhaps the pastime
    item 10 is looking for.
26. **Lantern slides (photo mode).** Pose with the team and keep the picture as a slide.
27. **Pass the lantern (New Game+).** Start again with the journal and one favourite kin, against tougher teams.
28. **Letters between lanterns.** Swap codes with friends to trade kin, or to battle a friend's team played by the game. No server.
29. **The Lampmaker's Wardrobe.** Make the hero your own. Choose skin, hair and a coat colour at the start, and change them later at a tailor's
    in the villages. Shops sell hats, coats, scarves and satchels, each village with its own style, and new lanterns to carry with
    their own shape and colour of light. Some are won, not sold. It shows everywhere: walking, swimming, flying, fishing and on the
    bicycle. Looks only, no advantage in battle.
30. **A thorough code review and tidy-up.** Asked for by the owner: highly modular, with clear responsibilities, so that new things are easy
    to add. Do it straight after the branches now in progress have landed, before the next wave. Start with `src/game.rs`, which holds
    saving, menus, dialogue, walking and drawing in one file: split it by responsibility, give features one common way to plug
    in (the story's chunks are a good model), and find rules that are copied or belong elsewhere. Behaviour and saves must not change,
    and the tests must show it.
    It must also be pleasant for a person to read and contribute to: ordinary formatting (`cargo fmt`) and line lengths, names that say
    what they are instead of single letters, small functions, a short note at the top of each module, and a CONTRIBUTING guide that walks
    through adding a kin, a map, a person and a feature. Checks on pull requests should keep it that way.
31. **A guided first hour.** Walk through the opening as a new player would: does each new thing get introduced when it's useful, one at a time?
