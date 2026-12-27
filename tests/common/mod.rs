//! What the tests and the picture-making examples share: pressing buttons for a number of frames,
//! and starting a game anywhere on the map from a save.
//!
//! Integration tests say `mod common;`. Examples and the unit tests inside the crate reach this
//! same file through `#[path]`.
#![allow(dead_code)] // Each test program is built on its own and uses only some of these.

pub mod voyage;

use lanternkin::game::{Game, Pad};
use lanternkin::world::maps::MAPS;

/// The button that walks each way, by the direction's number: up, down, left, right.
pub const BUTTONS: [u16; 4] = [Pad::UP, Pad::DOWN, Pad::LEFT, Pad::RIGHT];

/// Holds the buttons down for so many frames.
pub fn run(g: &mut Game, buttons: u16, frames: usize) {
    for _ in 0..frames {
        g.tick(buttons);
    }
}

/// Presses a button the way a thumb does, and gives the game a moment to answer.
pub fn tap(g: &mut Game, buttons: u16) {
    run(g, buttons, 2);
    run(g, 0, 3);
}

/// Presses a button for the shortest time there is.
pub fn press(g: &mut Game, buttons: u16) {
    g.tick(buttons);
    g.tick(0);
}

/// The same save, but standing somewhere else.
pub fn moved(save: &str, map: usize, x: i32, y: i32, dir: u8) -> String {
    let line = |l: &str| {
        if l.starts_with("pos ") {
            format!("pos {map} {x} {y} {dir}\n")
        } else {
            format!("{l}\n")
        }
    };
    save.lines().map(line).collect()
}

/// Starts from a save, gets past the title, and waits so many frames for the world to be there.
/// Corrie counts as met, or her greeting could come in between. Nothing is drawn from here on.
pub fn resume(save: &str, seed: u64, wait: usize) -> Game {
    let mut g = Game::new(seed, Some(&format!("{save}\ncorrie 1\n")));
    assert!(g.has_save(), "refused: {save}");
    g.drawing = false;
    run(&mut g, 0, 5);
    tap(&mut g, Pad::A);
    run(&mut g, 0, wait);
    g
}

/// The same, sure that the player can walk by then.
pub fn boot(save: &str, seed: u64, wait: usize) -> Game {
    let g = resume(save, seed, wait);
    assert!(g.idle(), "{}", g.debug());
    g
}

/// The same for making pictures: from here on every frame is drawn.
pub fn shown(save: &str, seed: u64, wait: usize) -> Game {
    let mut g = resume(save, seed, wait);
    g.drawing = true;
    g.tick(0);
    g
}

/// Where a map has a letter for the first time.
pub fn mark(map: usize, letter: char) -> (i32, i32) {
    MAPS[map].find(letter).unwrap_or_else(|| panic!("no {letter} on {}", MAPS[map].name))
}
