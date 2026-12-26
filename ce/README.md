# Lanternkin on the TI-84 Plus CE: everything odd about it, and why

How the calculator edition is built, what was bent to make it fit, and what went wrong along the way. Written 2026-12-26,
against OS 5.8.2.0029 on a TI-84 Plus CE Python, FerrisCE 0.9 and CEdev 15. "Measured" means in the CEmu emulator unless it
says otherwise. Start with **Limits** and **Traps**.

## Limits

| What | How much | What enforces it |
|---|---|---|
| Free memory (RAM) when Cesium starts the game | about 148 KB on a tidy calculator | `ERROR: MEMORY`. The program, `FILEIOC` (2.6 KB) and `KEYPADC` (0.2 KB) must all fit, with a few KB over for writing a save |
| Program | 138 KB now. It starts with 143.9 KB free, and not with 139.9 | as above |
| Stack | 4 KB, for everything | the calculator restarts. `frames.py` stops a build with a frame over 900 bytes; the deepest measured is 2.7 KB in all |
| Heap | about 59 KB, separate from the free memory above | the most seen in use is 41 KB, in a battle |
| Archive (flash) | the game takes about 775 KB | files can't cross a 64 KB block, so free space lies in gaps |
| Processor | 48 MHz eZ80, 24-bit | walking runs at about 30 pictures a second, battles at 15 to 19 |

## Building

    ce/build.sh              # everything, into ce/dist: about a minute
    LK_FPS=1 ce/build.sh     # shows pictures a second, deepest stack and most heap used in the corner
    ce/tools/quick.sh        # only the program; needs the files of an earlier ce/build.sh

`FERRISCE` names the FerrisCE folder; the default is `~/.local/opt/ferrisce`. Ordinary `rustc` can't target the eZ80, whose
pointers have 24 bits, so FerrisCE brings patched copies of LLVM and rustc (Rust 1.83). It is written for Apple Silicon:

1. Clone <https://github.com/G0Osey99/FerrisCE> at `8476948` (0.9).
2. Apply `ce/tools/ferrisce-linux.patch`, for x86-64 Linux. It uses GNU tar's `--wildcards`, `LD_LIBRARY_PATH`, `g++`, the
   Linux target names, and a `libLLVM-19.so` link that `llvm-config` looks for. `compiler/README.md` there has the rest.
3. It needs ninja, about 13 GB of disk, and patience. It is not in this repository, and CI does not build the calculator edition.

What `build.sh` does that is not obvious:

- **Compiler flags.** `FERRISCE_OPT_FLAGS` turns on merging of functions and outlining and all but turns off inlining;
  `FERRISCE_LLC_FLAGS=--z80-frame-bias-policy=auto` lets short instructions reach further into a stack frame. Together they
  save about 9 KB. Setting `RUSTFLAGS` instead breaks FerrisCE's own setup.
- **Cargo doesn't notice when those flags change.** Run `touch ce/src/main.rs` to force a rebuild. The same goes for `LK_FPS`.
- **`repack.sh`** cuts the program into 15 KB pieces. See *Archive*.
- **`ce/` is outside the Cargo workspace**, since it has another compiler. `ce/ferrisce` is a link that `build.sh` makes.

## Making the program small

- **24-bit `i32`.** `lanternkin_core::int::i32` is `isize`. On the calculator, core files shadow `i32` with it
  (`#[cfg(target_arch = "ez80")] use crate::int::i32;`), which saved 9 KB because 32-bit sums are calls to library code.
  **Every new file in `core/` or `ce/` that does sums needs that line.** Values must stay within about 8.3 million; use
  `core::primitive::i32` where 32 bits matter, as in saved coins and check sums.
- **No GraphX.** CE libraries load whole into the same memory as the program, and that one takes 11 KB. `src/screen.rs` does the
  few things needed in about 1 KB by writing to the display's registers. Even *naming* `ferrisce::gfx` links GraphX again,
  so don't, and don't define your own `gfx_*` symbols either: the linker always adds its own and complains of two.
- **A function in machine code.** This rustc takes no `asm!` or `global_asm!`, so the inner loop that draws pictures is the byte
  array `ROW` in `screen.rs`, with its assembly beside it. Its jumps are all relative, so it can lie anywhere. In plain Rust,
  battles ran at 10 pictures a second instead of 15 to 19.
- **Our own `main` and trap handler** in `src/main.rs` replace `ferrisce::entry!`, so that the display is put back into the
  calculator's mode before a crash message is shown.
- **Data stays in the archive.** `core/src/book.rs` binds kin, keepers and moves into `LKBOOK`, and records are unpacked when first asked
  for; text is read where it lies. The desktop uses the tables in `data.rs`.
- **Less library code.** `plain()` checks for ASCII instead of full UTF-8 (so files hold ASCII only), word wrap works on slices,
  tests of characters use `matches!`, and menus share one `choose()` that takes a `&mut dyn FnMut`.

## Stack

- Big values go in a `Box`, and big functions are split with `#[inline(never)]`. Those marks are load-bearing: removing one can
  merge several frames into one that is too large.
- The standard library's stable sort sets 4 KB of stack aside. Use `sort` in `core/src/data.rs`.

## Pictures

- `examples/ce_assets/` paints each map as the full game does, at half size, in 204 colours of its own. It cuts it into 64x64
  squares, each squeezed with zx0, and stores equal squares once. Things that come and go are small overlays with a condition.
- `src/view.rs` keeps seven squares unpacked. A step copies the last picture along and draws only the new edge, which took
  walking from 14 to 30 pictures a second. If nothing moved, nothing is drawn.
- Treetops hide people by masks, a bit for each dot; each walker remembers the ground under them.
- **Colour numbers are shared between files.** 0 to 3 are fixed, 4 to 27 the player (or windows, in battle), 28 to 51 the kin
  that follows, and 52 to 255 the map. In battle: 52 to 127 backdrop, 128 to 159 foe, 160 to 191 own kin. `ce_assets/main.rs`
  and `src/paint.rs` must agree, and the square size must match `src/view.rs`.
- Unlit places, caves and sunrise change only the palette.
- `convbin` refuses to squeeze very small inputs ("Input too large"), so overlays are padded with 200 zeros.
- `LK_LOOK=1` makes `ce_assets` also write what it painted to `shots/`. It needs `CONVBIN`, as `build.sh` sets.

## Story and saves

- `core/src/tale.rs` runs small scripts (`op`) that `ce_assets/story.rs` writes from the full game's maps and words, so both tell
  one story. It draws nothing: `World::next` hands out a `Cmd` and the target shows it.
- Closing the game runs the rest of a script unseen (`World::finish`), so no save is ever half-way through one.
- Saves are `LKSAVE`, `LKSAVE2` and `LKSAVE3`, marked `LKS3` with a check sum. `LKS1` and `LKS2` still open; keep it that way.
- **Archive pointers go stale.** `archive::file` returns a slice of flash. Saving can move files about, so everything that holds
  such slices is dropped first, and the game starts over from the save.

## Archive

- A file can't cross a 64 KB block. With 149 KB free, a 27 KB file still didn't fit: every gap was under 24 KB. That shows as
  transfer error 305, "out of memory". Hence `KINS` (12 KB), 15 KB program pieces, and `FILE` (28 KB) for the maps, which go first.
- `Pic::load` looks through files 0 to 9, so there may be ten `LKKIN` files at most. There are nine.
- Real calculators stop answering when sent the toolchain's own 64 KB pieces.

## Sending it

`tilp` gives up after two seconds, while the calculator may take 20 to tidy its archive. `tools/send.c` waits three minutes, and
`tools/recv.c` run with no arguments lists files and free space. Both use tilp's libraries (`libticables2`, `libtifiles2`, `libticalcs2`).

    send LKMAP*.8xv LKBACK*.8xv LKBOOK.8xv LKTALE.8xv LKHERO.8xv LKLAND*.8xv LKPET*.8xv LKKIN*.8xv LANTERN.8xp.?.8xv LANTERN.8xp

- List first and compare sizes: replacing files frees the old ones, but only a tidy-up makes that space usable.
- Send from the home screen. Say yes to garbage collection or defragmenting.
- After any failure, nothing works until the cable is unplugged and plugged in again.
- Check with `recv` afterwards. Never delete `LKSAVE*`.
- The calculator also needs the CE C libraries, Cesium, and on this OS arTIfiCE to start native programs at all.

## Testing

- `.tools/ptest.sh` includes `tests/lite.rs`, where a bot plays the whole story with each starter. `LK_SAVES=DIR` keeps its saves.
- `ce/check` fights sample battles on the calculator; every line should say "same". Run it after touching the compiler flags,
  `int`, or battle rules. Build it with the same flags as `build.sh`.
- CEmu needs a ROM dumped from your own calculator. **Never commit one, or an emulator image made from it.** With little archive free, the
  dump had to be made in halves.
- **Test from Cesium with as little memory as a real calculator has.** The emulator has more free, and another shell hid a launch
  failure. `tools/cesium.sh` starts it that way; add a filler AppVar in RAM until Cesium shows about 148,000 bytes free.
- To move a test save, use `tools/sv.py`. A kin over level 50 makes a save invalid, on purpose.

The scripts in `ce/tools` are kept as they were used. They expect CEmu's headless autotester in `~/.local/opt/cemu`, a booted
image in `run/boot.ce`, games in `~/ti84-games`, and scratch space in `/tmp/lk`, so expect to change paths.

| Script | For |
|---|---|
| `fight.sh`, `cesium.sh` | start the game from arTIfiCE or Cesium, then press keys and take screenshots |
| `go.sh`, `sv.py` | the same with short commands and a chosen save; move a save elsewhere and set flags |
| `sheets.sh`, `sheet.py`, `png.py` | put screenshots together in one picture |
| `quick.sh`, `sizes.sh` | build only the program; list its largest parts |
| `send.c`, `recv.c` | talk to a real calculator |

## Traps, in short

1. `ERROR: MEMORY` at launch: count the libraries too, not only the program.
2. Transfer error 305 with plenty free: the gaps are too small. Make smaller files; don't delete more.
3. Flags changed and nothing happened: touch `ce/src/main.rs`.
4. The calculator restarts: the stack overflowed.
5. A new file made the program grow by a lot: the `int::i32` line is missing.
6. GraphX is back in the program: something named `ferrisce::gfx`.

## State of things

- The whole first story plays to its end in the emulator, and `tests/lite.rs` proves that it can be finished.
- The version with `screen.rs` was sent to a real calculator on 2026-12-26, and all files arrived. **Nobody has confirmed yet
  that it starts and looks right there.** Earlier versions, with GraphX and four places, did run on it.
- `app.sh` makes an app that runs from flash and needs almost no free memory. It worked in the emulator with an earlier version, and
  has never been put on a real calculator: its installer writes to flash.
- Still to do: Lite on desktop, and two apt packages (`BACKLOG.md`, item 31).
