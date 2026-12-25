//! Making items and charms from what bested kin leave behind.
use super::parts::{blank, window, FAINT};
use super::{choose, Turn};
use crate::data::*;
use crate::engine::audio::Sfx;
use crate::engine::gfx::*;
use crate::engine::pad::Pad;
use crate::features::hooks;
use crate::game::Game;

const MOST: i32 = 99;
/// Every recipe, then every charm but the first, which is none at all.
const ROWS: usize = RECIPES.len() + CHARMS.len() - 1;

#[derive(Clone, Copy)]
enum Good {
    Item(usize),
    Charm(usize),
}

/// A row of the list.
struct Recipe {
    good: Good,
    name: &'static str,
    about: &'static str,
    /// How many it makes.
    made: i32,
    needs: [i32; 4],
}

fn recipe(row: usize) -> Recipe {
    if let Some(&(item, made, needs)) = RECIPES.get(row) {
        let Item { name, desc: about, .. } = ITEMS[item];
        Recipe { good: Good::Item(item), name, about, made, needs }
    } else {
        let charm = row - RECIPES.len() + 1;
        let about = &CHARMS[charm];
        Recipe {
            good: Good::Charm(charm),
            name: about.name,
            about: about.desc,
            made: 1,
            needs: about.mats,
        }
    }
}

fn owned(g: &Game, good: Good) -> i32 {
    match good {
        Good::Item(item) => g.bag[item],
        Good::Charm(charm) => g.charms[charm],
    }
}

fn affordable(g: &Game, needs: &[i32; 4]) -> bool {
    g.mats.iter().zip(needs).all(|(have, need)| have >= need)
}

pub(super) fn keys(g: &mut Game, cursor: &mut usize, pad: &Pad, turn: &mut Turn) {
    turn.moved = choose(cursor, ROWS, pad);
    if !pad.hit(Pad::A) {
        return;
    }
    let Recipe { good, made, needs, .. } = recipe(*cursor);
    if owned(g, good) + made > MOST || !affordable(g, &needs) {
        return g.synth.sfx(Sfx::Bump);
    }
    for (have, need) in g.mats.iter_mut().zip(needs) {
        *have -= need;
    }
    let more = hooks::spare(g);
    let count = match good {
        Good::Item(item) => &mut g.bag[item],
        Good::Charm(charm) => &mut g.charms[charm],
    };
    *count = (*count + made + more).min(MOST);
    g.synth.sfx(Sfx::Level);
}

pub(super) fn draw(g: &Game, c: &mut Canvas, cursor: usize) {
    blank(c, "Crafting");
    c.panel(8, 24, 304, 26);
    for (i, name) in MATS.iter().enumerate() {
        c.text(18 + i as i32 * 74, 32, &format!("{name} {}", g.mats[i]), CREAM);
    }
    c.panel(8, 54, 304, 120);
    let top = window(cursor, ROWS, 7);
    for row in top..(top + 7).min(ROWS) {
        let Recipe { good, name, made, needs, .. } = recipe(row);
        let y = 61 + (row - top) as i32 * 16;
        if row == cursor {
            c.select(12, y - 3, 296, 16);
        }
        let name = if made > 1 { format!("{name} x{made}") } else { name.to_string() };
        c.text(22, y, &name, if affordable(g, &needs) { CREAM } else { FAINT });
        c.text_right(298, y, &format!("have {}", owned(g, good)), DIM);
    }
    let chosen = recipe(cursor);
    c.panel(8, 178, 304, 40);
    let mut x = 18;
    for (i, need) in chosen.needs.into_iter().enumerate().filter(|(_, need)| *need > 0) {
        let words = format!("{} {}/{need}", MATS[i], g.mats[i].min(need));
        c.text(x, 184, &words, if g.mats[i] >= need { AMBER } else { RED });
        x += text_w(&words) + 14;
    }
    c.text(18, 200, &wrap(chosen.about, 286)[0], DIM);
    c.text(12, 224, "A: make   B: back   Bested kin leave materials", DIM);
}
