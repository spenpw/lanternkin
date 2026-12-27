//! The list that Start opens, with what to do next below it.
use super::parts::GOLD;
use super::{choose, guide, Menu, Turn};
use crate::engine::audio::Sfx;
use crate::engine::gfx::*;
use crate::engine::pad::Pad;
use crate::features::hooks;
use crate::features::{lessons, solmark};
use crate::game::Game;
use crate::world::maps::F_BEACON;

/// Each entry, and what choosing it does. Something in the story may close one for a while: see `Feature::bars`.
const ENTRIES: [(&str, fn(&mut Game, &mut Turn)); 10] = [
    ("Kin", |g, turn| turn.open = (!g.party.is_empty()).then_some(Menu::Party(0, None))),
    ("Bag", |_, turn| turn.open = Some(Menu::Bag(0))),
    ("Craft", |_, turn| turn.open = Some(Menu::Craft(0))),
    ("Lessons", |_, turn| turn.open = Some(Menu::Lesson(lessons::Page::Book(0, None)))),
    ("Favours", |_, turn| turn.open = Some(Menu::Favours(0))),
    ("Journal", |_, turn| turn.open = Some(Menu::Journal(0))),
    ("Map", |g, turn| {
        g.chart.open(solmark::moored(g));
        turn.open = Some(Menu::Map);
    }),
    ("Save", |g, turn| {
        g.host.asked = true;
        g.autosave();
        turn.close = true;
    }),
    ("Options", |_, turn| turn.open = Some(Menu::Options(0))),
    ("Close", |_, turn| turn.close = true),
];

pub(super) fn keys(g: &mut Game, cursor: &mut usize, pad: &Pad, turn: &mut Turn) {
    turn.moved = choose(cursor, ENTRIES.len(), pad);
    turn.close |= pad.hit(Pad::START);
    if !pad.hit(Pad::A) {
        return;
    }
    let (name, open) = ENTRIES[*cursor];
    if let Some(why) = hooks::bars(g, name) {
        g.toast = (150, why.into());
        g.synth.sfx(Sfx::Bump);
        turn.close = true;
    } else {
        open(g, turn);
    }
}

pub(super) fn draw(g: &Game, c: &mut Canvas, cursor: usize) {
    c.panel(222, 6, 92, 163);
    for (i, (name, _)) in ENTRIES.iter().enumerate() {
        let y = 12 + i as i32 * 15;
        if i == cursor {
            c.select(226, y - 2, 84, 15);
        }
        c.text(236, y + 1, name, if i == cursor { AMBER } else { CREAM });
        if *name == "Journal" && g.leaves_waiting() > 0 {
            c.pip(300, y + 6, if (g.ticks / 16).is_multiple_of(2) { GOLD } else { AMBER });
        }
    }
    c.panel(6, 184, 210, 48);
    c.text(16, 190, "What next?", AMBER);
    for (i, line) in wrap(&guide::next_step(g), guide::WIDTH).iter().take(2).enumerate() {
        c.text(16, 204 + i as i32 * 13, line, CREAM);
    }
    c.panel(222, 171, 92, 40);
    c.text(232, 178, &format!("$ {}", g.coins), AMBER);
    let beacons = (0..3).filter(|i| g.flags[F_BEACON + i]).count();
    c.text(232, 193, &format!("Beacons {beacons}/3"), CREAM);
}
