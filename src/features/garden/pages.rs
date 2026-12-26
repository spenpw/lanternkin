//! What to plant in a bed, and the basket of berries in the journal, from which kin are fed.
use super::berries::{draw_berry, Berry, BERRIES, N};
use crate::data::TEMPERS;
use crate::engine::audio::Sfx;
use crate::engine::gfx::*;
use crate::engine::pad::Pad;
use crate::game::Game;
use crate::kin::Kin;
use crate::menus::{blank, choose, icon, Turn};

const FAINT: Rgb = 0x7a6f98;
const ROW: i32 = 22;

/// One frame of choosing what goes into this bed.
pub(crate) fn seed_keys(g: &mut Game, bed: usize, cursor: &mut usize, pad: &Pad, turn: &mut Turn) {
    turn.moved = choose(cursor, N, pad);
    if pad.hit(Pad::A) {
        turn.leave = g.plant(bed, *cursor);
        g.synth.sfx(if turn.leave { Sfx::Ok } else { Sfx::Bump });
    }
}

pub(crate) fn draw_seeds(g: &Game, c: &mut Canvas, cursor: usize) {
    blank(c, "What shall grow here?");
    draw_berries(g, c, cursor, (8, 304));
    let berry = &BERRIES[cursor];
    draw_about(c, berry, &format!("Ripe after {} steps, or half as many at night.", berry.takes));
    c.text(12, 222, "A: plant one   B: nothing", DIM);
}

fn draw_berries(g: &Game, c: &mut Canvas, cursor: usize, (x, w): (i32, i32)) {
    c.panel(x, 24, w, 124);
    for (i, berry) in BERRIES.iter().enumerate() {
        let (y, have) = (31 + i as i32 * ROW, g.garden.basket[i]);
        if i == cursor {
            c.select(x + 4, y - 1, w - 8, ROW - 1);
        }
        draw_berry(c, x + 18, y + 9, 5, if have > 0 { berry.tint } else { FAINT });
        c.text(x + 32, y + 5, berry.name, if have > 0 { CREAM } else { FAINT });
        c.text_right(x + w - 12, y + 5, &format!("x{have}"), if have > 0 { AMBER } else { FAINT });
    }
}

fn draw_about(c: &mut Canvas, berry: &Berry, more: &str) {
    c.panel(8, 152, 304, 62);
    let lines = wrap(berry.about, 280);
    for (i, line) in lines.iter().enumerate() {
        c.text(18, 160 + i as i32 * 14, line, CREAM);
    }
    c.text(18, 195, more, DIM);
}

/// The basket. A chooses a berry, and then who eats it.
pub(super) fn basket_keys(g: &mut Game, pad: &Pad) {
    let mut cursor = g.garden.cursor;
    // After the party comes a row for thinking better of it.
    let rows = if g.garden.feeding.is_some() { g.party.len() + 1 } else { N };
    if choose(&mut cursor, rows, pad) {
        g.synth.sfx(Sfx::Blip);
        g.garden.said.clear();
    }
    cursor = cursor.min(rows - 1);
    g.garden.cursor = cursor;
    if !pad.hit(Pad::A) {
        return;
    }
    let sound = match g.garden.feeding {
        None if g.garden.basket[cursor] > 0 && !g.party.is_empty() => {
            (g.garden.feeding, g.garden.cursor) = (Some(cursor), 0);
            Sfx::Ok
        }
        None => Sfx::Bump,
        Some(kind) if cursor == g.party.len() => {
            (g.garden.feeding, g.garden.cursor) = (None, kind);
            Sfx::Back
        }
        Some(kind) => {
            if g.feed(kind, cursor) {
                if g.garden.basket[kind] == 0 {
                    (g.garden.feeding, g.garden.cursor) = (None, kind);
                }
                Sfx::Heal
            } else {
                g.garden.said = "It would do nothing for that one just now.".into();
                Sfx::Bump
            }
        }
    };
    g.synth.sfx(sound);
}

pub(super) fn draw_basket(g: &Game, c: &mut Canvas, _: i32) {
    let (chosen, eater) = match g.garden.feeding {
        Some(kind) => (kind, Some(g.garden.cursor)),
        None => (g.garden.cursor.min(N - 1), None),
    };
    draw_berries(g, c, chosen, (8, 142));
    c.panel(154, 24, 158, 124);
    for (i, kin) in g.party.iter().enumerate() {
        let y = 28 + i as i32 * 16;
        if eater == Some(i) {
            c.select(158, y - 1, 150, 16);
        }
        c.text(164, y + 2, kin.name(), if kin.alive() { CREAM } else { RED });
        c.text_right(304, y + 2, &shape(chosen, kin), DIM);
    }
    if eater.is_some() {
        let y = 28 + g.party.len() as i32 * 16;
        if eater == Some(g.party.len()) {
            c.select(158, y - 1, 150, 16);
        }
        c.text(164, y + 2, "Nobody", DIM);
    }
    draw_about(c, &BERRIES[chosen], "");
    if !g.garden.said.is_empty() {
        for (i, line) in wrap(&g.garden.said, 280).iter().take(2).enumerate() {
            c.text(18, 182 + i as i32 * 14, line, AMBER);
        }
    }
    if let Some(kin) = eater.and_then(|i| g.party.get(i)) {
        c.blit(&icon(kin), 280, 156, false);
    }
    c.text(12, 222, if eater.is_some() { "A: feed" } else { "A: choose who eats it   B: back" }, DIM);
}

/// Whatever about a kin matters for this berry.
fn shape(berry: usize, kin: &Kin) -> String {
    match berry {
        3 => format!("{} hearts", crate::features::friendship::hearts(kin)),
        4 => TEMPERS[kin.temper as usize % TEMPERS.len()].0.into(),
        _ => format!("{}/{}", kin.hp, kin.max_hp()),
    }
}
