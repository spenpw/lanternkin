# The second land

A plan. Its first three steps are built, the rest is not. All names are working names.

Decided on 27 December 2026: the player's team comes along, everything there is more advanced, and the land is larger than the
first one.

## Size

| | So far, isles included | The second land |
|---|---|---|
| Outdoor ground | about 24,000 tiles | at least 36,000 |
| Towns | 7 | 10, two of them cities like Lanternquay |
| Beacons and Wardens | 3, and Lanternquay's | 8 |
| New kin | 266 in all before the crossing | at least 80 more |
| Level cap | 50 | 80 |

## Solmark

It used to be the brightest country in the world. Now every lamp is out, and the Hush had nothing to do with it: the light was
bought. Quart Marrable said that somebody across the water pays in advance. This is who.

**The Nightwright** is building one lamp so great that no other will ever be needed. Town after town has sold its light for the
promise of it. Some are glad they did. The lamp doesn't work, and only the Nightwright knows.

Decided on 27 December 2026: **the small green night light stays in the story.** It is on the Douters' list of what is still wanted,
"with a chipped handle. Any price. DO NOT PUT IT OUT." It is a thread that runs to the end, and hints that the Nightwright has a
personal reason for buying the lights. Each region may add one small hint. Nobody says yet whose it was, or why it matters.

## The country

1. **The landing.** A cold coast, a harbour town that has forgotten what a lighthouse is for.
2. **The river country.** Reeds, locks and houseboats. A town that floats, and moves.
3. **The jungle.** Rope bridges, giant flowers, a town up in the trees.
4. **The great desert.** The heart of it, four maps across: dunes, a buried city, an oasis town, a caravan that is somewhere else
   every day. Hot by day and cold by night, with different kin in each.
5. **The canyon.** A town built into both walls, and a railway between them.
6. **The high mountains.** Snow, a monastery, caves of ice, a pass that opens late.
7. **The glass sea.** Where the desert was once so bright that it melted.
8. **The capital.** The biggest city in the game, dark from end to end, with the great lamp in the middle.

## More advanced

- Wild kin from about level 40 and Wardens from about 45 up to 75. Levels follow the player's team, as they do for latecomers now.
- Full teams of six. Every Warden has a rule of their own, as the windows of the Shuttered Hall do.
- Two-on-two battles are part of the story, not only an extra.
- New moves for the higher levels, a third form for some kin that stop at two, and new field skills: to dig and to climb.
- Puzzle halls before every Warden, longer than those at home.
- A second Long Watch at the end.

## Rules

- The Second Candle sails once Tarnholm's story is over and Lanternquay is lit, and sails back whenever the player likes.
- Nobody is ever stranded there: a hearth, flying and the ship home all work from the first town on.
- Kin already owned stay useful. Nothing over there replaces the team that made the journey.
- Old saves keep working.

## Order of work

Each step is a pull request of its own, and each can be played when it lands.

1. **Room to grow.** Done. Level cap 80, moves for the higher levels, all battles checked for fairness again. At home nobody
   goes past level 50 before the player does: `HOME_TOP` in `src/story/teams.rs`.
2. **The crossing.** Done, in `src/features/solmark`. The Second Candle sails from the far pier in Lanternquay, a night the
   first time and in a moment after that. The third page of the map screen, and the cold coast: the town of Dimhaven, the Shiver
   and Lockmouth, about 5,000 tiles out of doors, with 13 new kin.
3. **The river country and the jungle.** Wardens one to three. In two halves:
   - **The coast's light and the river country.** Done. Under Dimhaven there's the Lamplighters' Walk (`light.rs`), with Gaffer
     Tine, Warden of the coast, at the end of it. `COAST_LIT` lights every lamp there and opens the lock. Beyond it are the
     Sedgeways, the Drowned Mill and the Water Stair (`river.rs`), about 5,400 tiles out of doors with 12 new kin; Little
     Raftering, the town that floats and moves (`raft.rs`); and Hester Locke, Warden of the river, in the Sluice House
     (`sluices.rs`).
   - **The jungle.** Done. `RIVER_LIT` takes the roots off the road at the top of the Water Stair. Beyond them are the Tangle, the
     Swallowed House and the Blooms (`jungle.rs`), and Overleaf, the town up in the trees (`treetop.rs`): about 6,000 tiles out of
     doors with 12 new kin. Rafe Hitch, Warden of the jungle, is in the Ropewalk (`ropewalk.rs`). The dune (`D`)
     on the road at the top of the Blooms goes home once there's a light in Overleaf.
4. **The great desert.** Done. `JUNGLE_LIT` opens the road. The Long Sands and the Dry Reach (`desert.rs`), Nooning, the town
   round the pool (`nooning.rs`), and the Red Stairs (`red_stairs.rs`) are about 10,900 tiles out of doors with 14 new kin. Under the
   Reach lies Evernoon, a city whose doors go by the sun (`evernoon.rs`). Ida Welling, Warden of the pool, is in the Well House
   (`wellhouse.rs`), and Mabel Tarry, Warden of the sand, in the Halfway House (`halfway.rs`). Day and night change what can be
   crossed and who is about (`hours.rs`), and Tarry's Caravan is somewhere else every morning (`caravan.rs`). The road ends
   at a station without a railway: two boards (`TUNNEL_BOARDS`, tile `z`) are across the tunnel at the top of the Red Stairs. Whoever builds the
   canyon takes them away with a `Patch`, and gives the stationmaster (`c`) a train to shout about.
5. **The canyon and the mountains.** Wardens six and seven.
6. **The glass sea and the capital.** The last Warden, the Nightwright, the ending, the second Long Watch.
