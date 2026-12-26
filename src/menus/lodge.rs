//! The kin lodge: who travels and who rests.
use super::parts::{blank, icon};
use super::{choose, Turn};
use crate::engine::audio::Sfx;
use crate::engine::gfx::*;
use crate::engine::pad::Pad;
use crate::game::Game;

/// The two sides.
const TRAVELLING: usize = 0;
const RESTING: usize = 1;

pub(super) fn keys(g: &mut Game, side: &mut usize, cursor: &mut usize, pad: &Pad, turn: &mut Turn) {
    let party = g.party.len();
    if pad.hit(Pad::LEFT | Pad::RIGHT) && (*side == RESTING || !g.lodge.is_empty()) {
        (*side, *cursor, turn.moved) = (1 - *side, 0, true);
    }
    turn.moved |= choose(cursor, if *side == TRAVELLING { party } else { g.lodge.len() }, pad);
    if !pad.hit(Pad::A) {
        return;
    }

    // Somebody who can still fight has to stay in the party.
    let others = g.party.iter().enumerate().any(|(i, kin)| i != *cursor && kin.alive());
    if *side == TRAVELLING && party > 1 && others {
        let kin = g.party.remove(*cursor);
        g.lodge.push(kin);
        g.synth.sfx(Sfx::Ok);
    } else if *side == RESTING && party < 6 && *cursor < g.lodge.len() {
        let mut kin = g.lodge.remove(*cursor);
        kin.by_fire = false;
        g.party.push(kin);
        g.synth.sfx(Sfx::Ok);
    } else {
        g.synth.sfx(Sfx::Bump);
    }
    let left = if *side == TRAVELLING { g.party.len() } else { g.lodge.len() };
    if left == 0 {
        *side = TRAVELLING;
    }
    *cursor = (*cursor).min(left.max(1) - 1);
}

pub(super) fn draw(g: &Game, c: &mut Canvas, side: usize, cursor: usize) {
    blank(c, "Kin lodge");
    for (this, title, list) in [(TRAVELLING, "Travelling", &g.party), (RESTING, "Resting", &g.lodge)] {
        let x = 8 + this as i32 * 154;
        c.panel(x, 24, 150, 192);
        c.text(x + 10, 30, title, AMBER);
        let top = if this == side { cursor.saturating_sub(5) } else { 0 };
        for (i, kin) in list.iter().enumerate().skip(top).take(6) {
            let y = 44 + (i - top) as i32 * 28;
            if this == side && i == cursor {
                c.select(x + 4, y, 142, 28);
            }
            c.blit(&icon(kin), x + 8, y, false);
            c.text(x + 38, y + 4, kin.name(), CREAM);
            let mut about = format!("Lv{}", kin.level);
            if kin.nick.is_some() {
                about = format!("{about} {}", kin.species().name);
            }
            if kin.by_fire {
                about = format!("Lv{} by the fire", kin.level);
            }
            c.text(x + 38, y + 16, &about, DIM);
        }
    }
    c.text(12, 222, "A: move   Left/Right: switch side   B: done", DIM);
}
