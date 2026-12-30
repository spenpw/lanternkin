//! What the tests and the picture-making examples share: pressing buttons for a number of frames,
//! and starting a game anywhere on the map from a save.
//!
//! Integration tests say `mod common;`. Examples and the unit tests inside the crate reach this
//! same file through `#[path]`.
#![allow(dead_code)] // Each test program is built on its own and uses only some of these.

pub mod voyage;

use lanternkin::battle::{arena::Arena, Foe};
use lanternkin::data::{LANTERN, MOVES};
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

/// Pick the next button for the battle screen: steer to the strongest affordable move. Like most people, the bot offers
/// a lantern to a tired wild kin while there is room beside it.
pub fn fight(a: &Arena, lanterns: i32) -> u16 {
    let steer = |cur: usize, to: usize, cols: usize| {
        if cur == to {
            Pad::A
        } else if cur / cols < to / cols && cur % cols > to % cols {
            Pad::LEFT
        } else if cur / cols < to / cols {
            Pad::DOWN
        } else if cur / cols > to / cols {
            Pad::UP
        } else if cur < to {
            Pad::RIGHT
        } else {
            Pad::LEFT
        }
    };
    let place = a.whose();
    let k = a.battle.kin(place);
    let befriend = a.battle.foe == Foe::Wild
        && lanterns > 0
        && a.battle.mine.len() < 4
        && a.battle.kin(1).hp * 2 <= a.battle.kin(1).max_hp();
    match a.screen() {
        // After a fall: on to who is next.
        (6, _) => Pad::B,
        (0, _) => Pad::A,
        (1, c) => steer(c, if befriend { 2 } else { 0 }, 3),
        (4, c) if befriend => {
            if c == LANTERN {
                Pad::A
            } else {
                Pad::DOWN
            }
        }
        (2, c) => {
            let best = (0..k.moves.len())
                .filter(|&i| a.battle.affordable(place, i))
                .max_by_key(|&i| (a.battle.estimate(place, &MOVES[k.moves[i] as usize]) * 10.0) as i32);
            steer(c, best.unwrap(), 2)
        }
        (3, c) => {
            if a.battle.may_step_in(c) {
                Pad::A
            } else {
                Pad::DOWN
            }
        }
        // Whichever of a pair it points at will do.
        (5, _) => Pad::A,
        _ => Pad::B,
    }
}
