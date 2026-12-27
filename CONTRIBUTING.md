# Contributing

Lanternkin is one Rust crate with no engine and no asset files. [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) says what
lives where. You need Rust from [rustup.rs](https://rustup.rs), and SDL2 to play on a desktop.

```sh
cargo run --release                  # play
cargo test --workspace --lib         # the quick tests, about half a minute
.tools/ptest.sh                      # every test, side by side
cargo fmt --all && cargo clippy --workspace --all-targets   # both should have nothing left to say
```

Everything here is original: please don't bring in names, creatures, maps or text from other games.

## Four small changes

Each builds on the one before. The tests check most mistakes and say what is wrong, so run `cargo test --workspace --lib` often.

### A kin

Kin are rows at the end of `ROSTER` in `core/src/data/roster.rs`. A kin's number is its place in the whole list, so add yours
last: old saves count on the numbers.

```rust
    r("Teasel", Moss, Plain, Hearty, 1, 0, 0.8, "quad flop spike blush", [0x8a9a5a, 0xb070c0, 0xffe07a],
        "Naps in hedges and always wakes up on the wrong side."),
```

That is: name, two types (`Plain` twice is just Plain), how its strength is shared, tier 1 to 5, the level it blazes up
into the next row (0 for never), size, its body, three colours, and a journal note. The first word of the body is a plan
from `src/kin/kit/plans.rs`, and the others add ears, tails, markings and so on from the files beside it. Have a look:

```sh
mkdir -p shots
cargo run --release --example closeup 258 0 1       # Teasel's number, and two others to compare
python3 .tools/png.py shots/close.png 1 shots/close.ppm
```

Kin after number 255 are extras. They don't live in the grass and the journal doesn't count them until they are met, so
somebody has to bring yours into the story, as below.

### A map

Maps are drawn in letters. `src/world/tiles/mod.rs` says what ground each letter stands on, and `solid` in
`src/world/maps.rs` which of them can be walked on. Numbers and other spare letters are doors, people and things, listed
under `entities` with the tile beneath them.

1. In `src/world/maps.rs`, take the next number and raise `N_MAPS`:

   ```rust
   pub const HOLLOW: usize = 57;
   pub const N_MAPS: usize = 58;
   ```

2. Draw it in a file of its own, `src/features/teatime.rs`. A `Patch` opens the way in from a map that is already there:

   ```rust
   //! A quiet hollow east of Wickhollow, where Wren pours tea.
   use crate::data::look;
   use crate::engine::audio::Tune;
   use crate::features::Feature;
   use crate::flags::teatime::F_TEASEL;
   use crate::game::{Event, Game};
   use crate::world::maps::{Entity::*, *};
   use crate::world::patches::Patch;

   pub static FEATURE: Feature = Feature {
       maps: &[TEA_HOLLOW],
       patches: &[Patch::Add(WICK, &[(31, 7)], '9', ':', Warp(HOLLOW, '1', RIGHT))],
       ..Feature::PLAIN
   };

   const TEA_HOLLOW: Map = Map {
       name: "Tea Hollow",
       biome: Biome::Meadow,
       tune: Tune::Town,
       roof: 0,
       lit_by: F_START,
       dark: false,
       wild: &[],
       lvls: (0, 0),
       rows: &[
           "TTTTTTTTTTTT",
           "T..,...,...T",
           "T.....2....T",
           "1::::::....T",
           "T..,.....,.T",
           "T..........T",
           "T....,.....T",
           "TTTTTTTTTTTT",
       ],
       entities: &[('1', ':', Warp(WICK, '9', LEFT)), ('2', '.', Actor(look::ROSE, DOWN, pour))],
   };
   ```

3. In `src/features/mod.rs`, add `pub mod teatime;` and, at the end of `FEATURES`, `&teatime::FEATURE,`. Maps are
   numbered in that order.
4. Give it a place on the map screen: a line in `PLACES` in `src/world/worldmap/mod.rs`.

   ```rust
   at(0, HOLLOW, 128, 136, 14),
   ```

### A person

Somebody who only talks needs no code: `Npc(look::MOSS, DOWN, &[(F_ALWAYS, "Hello."), (F_END, "Well done!")])` among the
`entities` says the last line whose flag is set. An `Actor` runs a function instead. Wren, marked `2` above, looks after
the party and gives a kin away once.

To remember that, take a free number in `src/flags.rs`. A test finds clashes.

```rust
    teatime {
        /// Wren's Teasel has come along.
        F_TEASEL = 85;
    }
```

Then, in `teatime.rs`:

```rust
fn pour(g: &mut Game, _: (i32, i32)) {
    g.mend_all();
    g.say("Wren: Sit down, all of you. There's tea for everyone.");
    if g.flags[F_START] && !g.flags[F_TEASEL] {
        g.flags[F_TEASEL] = true;
        g.say("Wren: This one has been hoping for a lantern to follow.");
        g.events.push_back(Event::Join(258, 5));
    }
}
```

Set flags before the words. Whatever still waits in the queue is saved with the game, but a flag set later might not be.

See it in place, with the player at 7, 3 on map 57:

```sh
cargo run --release --example look shots/tea.ppm 57 7 3
python3 .tools/png.py shots/tea.png 1 shots/tea.ppm
```

### A feature

`teatime.rs` already is one. A `Feature` is a list of tables and hooks, and the game asks every feature at the right
moments, so nothing else has to know about yours. To warm up everyone who comes in, without a word to Wren, fill in one
more:

```rust
    arrive: |g| {
        if g.map == HOLLOW {
            g.mend_all();
        }
    },
```

`src/features/mod.rs` says what each hook is for, and `src/story/mod.rs` how to build keepers, scenes and puzzles.
Something to remember that is more than a flag goes in a struct of your own, with `save`, `load` and `forget`. Save keys
are only ever added.

## Testing

- Most files end in their own tests. `tests/` has the longer ones, with bots that play the whole story.
  `tests/common/mod.rs` has helpers to start a game somewhere and press buttons.
- `tests/golden.rs` plays all over the game and compares pictures, sound and saves with `tests/golden.txt`. If it fails
  and you didn't mean to change what the player sees, something went wrong. If you did, look at the pictures and then
  record the new ones: `GOLDEN=record cargo test --test golden`. Commit the file with your change.
  A new map or a way into it is such a change, so this test speaks up after the walk-through above.
- Other pictures: `examples/` holds small programs that write screens to files. The first line of each says how to use
  it, and `.tools/sheets.sh OUT FROM COUNT` draws a page of kin.
- `cargo run --release --example bench` shows how long a frame takes. The browser and small handhelds have to keep up.

## How changes go in

- Every feature or fix gets its own branch and a pull request into `main`. Nothing is pushed straight to `main`.
- Before opening one: `cargo fmt --all`, `cargo clippy --workspace --all-targets` and `.tools/ptest.sh` for the game, and
  `./build-web.sh shots/staging && .tools/webcheck.sh` if the browser version changed.
- Say in the pull request what changes for the player, and take finished items off `BACKLOG.md` in the same branch.
- GitHub tests and builds every branch. Merging into `main` publishes to GitHub Pages.
- To release: raise `version` in `Cargo.toml` through a pull request, then tag that commit on `main`, such as `git tag v0.2.0 && git push origin v0.2.0`.
  GitHub builds every download and attaches it to a release. The tag has to match the version.
