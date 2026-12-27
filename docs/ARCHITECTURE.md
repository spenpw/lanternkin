# How the code fits together

The game is a library that knows no files, keys or windows. `game::Game` gets the buttons sixty times a second with
`tick`, and hands back a picture (`canvas`), sound (`synth`) and now and then a save as text (`save_out`). Two shells
run it: `src/main.rs` with SDL2 on desktops and handhelds, and `src/platform/web.rs` with `web/` in a browser.

```
main.rs, platform/   web/          the shells
        |
      game/  ---- menus/           the loop, and what opens over it
        |
    features/  story/              what the game is made of, asked through hooks
        |
  battle/  world/  kin/            battles on screen, places, creatures
        |
      engine/                      pictures, sound, buttons
        |
      core/                        rules, kin, tables, chance: a crate of its own
```

Each row leans on the ones below it. That is a habit, not something the compiler checks: a table may name a function
that takes a `Game`, for one. Only `core/` is held to it: it is a crate that can't see the others.

## Editions

The game comes in more than one edition, and they share their rules. `core/` has what all of them need, and uses nothing of
the standard library but `alloc`, so that very small machines can run it too. An `Edition` (`core/src/edition.rs`) says what
is in a game: how far kin grow, who its keepers are and which battles have rules of their own. `LITE` is the first story
only. `story::DELUXE` is everything, and is what this crate plays. Every `Battle` is given its edition.

Put rules in the core, and content in an edition.

Lite doesn't run the code in `game/`. `core/src/tale.rs` tells its story from small files, which
`examples/lite_files/story.rs` makes out of the full game's own maps and words, so the two never have to be written twice.
`core/src/save.rs` is its save, which has to go on opening. Lite is finished: `tests/lite.rs` plays it to the end with each
starter, and fails if something meant for the full game changes it. New people, doors and paths go in as patches, which Lite
never sees.

## Modules

| Folder | What is in it |
|---|---|
| `engine/` | `gfx/` (canvas, font, colours, and the painter that turns shapes into pixel art), `audio` (the synth), `score` (tunes); `pad` and `rng` come from the core |
| `core/src/data/` | Tables only: types, moves, species, roster, items, favours, keepers, looks |
| `core/src/kin.rs` | One creature that belongs to somebody |
| `kin/` | `art` paints and caches creatures; `kit/` has the body plans and parts |
| `world/` | `maps` says what a map is, `home` and `isles` draw them, `patches` changes them from outside. `tiles/`, `houses` and `trees` paint them, `worldmap/` is the map screen |
| `core/src/battle/` | Rules without drawing. `turn` runs a turn and lists `Step`s; `strike`, `power`, `foe`, `pair`, `lantern` and `glow` are its parts. A `Trick` is what only one battle does |
| `battle/` | `arena/` plays the steps back on screen and takes commands |
| `core/src/` | `tale` (Lite's story), `save` (Lite's save), `reader` (its files), `walk` (directions, solid ground and a walker), `pad`, `rng` |
| `game/` | `mod` has the state and `tick`. `walking`, `talking`, `events`, `fights`, `travel`, `saving` and `title` are what can go on, `drawing`, `scene` and `figures` how it looks |
| `menus/` | One page per file. `mod` opens and closes them, `parts` is shared |
| `features/` | One feature per file or folder. `mod` has the `Feature` table and the list, `hooks` asks each in turn |
| `story/` | The new story in chunks, which are features too. `mod` is their guide, `proving` an example that only exists in tests |
| `platform/` | `host` (messages between game and shell), `web`, and `main.rs`'s own parts: `sdl`, `input`, `bindings`, `savefile` |
| `flags.rs` | Every story flag and nook number |

## A frame

`Game::tick` reads the buttons, then does one thing according to `mode`: title, open world, battle, pastime, Candlewood or a scene. In the
open world, words on screen come first, then an open menu, the step under way, the next queued `Event`, and last the
buttons for walking and talking. Features are asked at each point through
`features/hooks.rs`. Then `game/drawing.rs` paints, from the ground up.

## Things to keep

- **Saves.** Lines of a key and numbers. Keys are only ever added, and numbers of maps, kin, moves, items and flags never
  change, so new rows go at the end. `tests/old_save.txt` has to go on loading.
- **The same seed plays the same game.** All chance comes from `Rng`, and the order of the calls counts. `tests/golden.rs`
  notices any difference.
- **The core has no input or output** and one dependency, `libloading`, which only the desktop shell uses.
- **Speed and size.** Whole maps and kin are painted once and cached. The browser file is about 2.6 MB.

## Reading the code

Short names mean the same everywhere: `g` the game, `c` the canvas, `x y w h` a place and a size, `t` time in frames,
`i` an index. Colours are `0xRRGGBB`. Places on screen are in units of 320 by 240, except where a comment says real
pixels: `RES` of those make one unit. In painted shapes, single letters such as `E` and `L` are the kinds of shape listed
in `engine/gfx/painter.rs`.

`#[rustfmt::skip]` protects maps and tables that read better by the row.
