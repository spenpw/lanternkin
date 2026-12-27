//! The list of favours that people have asked.
use super::parts::{blank, window};
use super::{choose, Turn};
use crate::data::*;
use crate::engine::gfx::*;
use crate::engine::pad::Pad;
use crate::features::feats::FAVOURS_AT_HOME;
use crate::flags::solmark::LANDED;
use crate::game::Game;

/// The favours asked so far. Their state is 0 unasked, 1 under way, 2 done.
fn asked(g: &Game) -> Vec<usize> {
    (0..QUESTS.len()).filter(|&favour| g.quests[favour].0 > 0).collect()
}

/// How many there are to be asked. Those across the sea count once somebody has been there.
fn to_be_asked(g: &Game) -> usize {
    if g.flags[LANDED] {
        QUESTS.len()
    } else {
        FAVOURS_AT_HOME
    }
}

pub(super) fn keys(g: &mut Game, cursor: &mut usize, pad: &Pad, turn: &mut Turn) {
    turn.moved = choose(cursor, asked(g).len(), pad);
}

pub(super) fn draw(g: &Game, c: &mut Canvas, cursor: usize) {
    let done = |favour: usize| g.quests[favour].0 == 2;
    let asked = asked(g);
    blank(c, "Favours");
    let count = (0..QUESTS.len()).filter(|&favour| done(favour)).count();
    c.text_right(308, 8, &format!("Done {count}/{}", to_be_asked(g)), CREAM);
    c.panel(8, 24, 304, 120);
    c.panel(8, 148, 304, 86);
    if asked.is_empty() {
        c.text(22, 40, "Nobody has asked for help yet.", CREAM);
        c.text(18, 160, "Look for people with an ! above their heads.", DIM);
        return;
    }
    let top = window(cursor, asked.len(), 7);
    for (row, &favour) in asked.iter().enumerate().skip(top).take(7) {
        let y = 31 + (row - top) as i32 * 16;
        if row == cursor {
            c.select(12, y - 3, 296, 16);
        }
        c.text(22, y, QUESTS[favour].name, CREAM);
        let (have, need) = g.progress(favour);
        let (words, color) = match () {
            _ if done(favour) => ("Done", DIM),
            _ if have >= need => ("Ready!", AMBER),
            _ => ("", CREAM),
        };
        c.text_right(298, y, words, color);
    }
    let chosen = asked[cursor.min(asked.len() - 1)];
    c.text(18, 156, QUESTS[chosen].place, AMBER);
    for (i, line) in wrap(QUESTS[chosen].ask, 286).iter().take(3).enumerate() {
        c.text(18, 171 + i as i32 * 14, line, CREAM);
    }
    let how_far = if done(chosen) { "All done.".into() } else { g.goal_line(chosen) };
    c.text(18, 217, &how_far, DIM);
}
