//! Pieces that several pages share.
use crate::data::*;
use crate::engine::gfx::*;
use crate::kin::{self, Kin};
use std::rc::Rc;

/// The text of something the player doesn't have, or hasn't seen.
pub(super) const FAINT: Rgb = 0x7a6f98;
/// Gold, for what glitters.
pub(super) const GOLD: Rgb = 0xffe9a0;

/// An empty full-screen page with its title.
pub(super) fn blank(c: &mut Canvas, title: &str) {
    c.clear(0x352c63);
    for i in 0..15 {
        c.rect(0, i * 16, W, 8, 0x3a3069);
    }
    c.text(12, 8, title, AMBER);
}

/// The first row to show of a long list, so that the cursor stays in view.
pub(super) fn window(cursor: usize, len: usize, rows: usize) -> usize {
    cursor.saturating_sub(rows / 2).min(len.saturating_sub(rows))
}

pub(super) fn icon(kin: &Kin) -> Rc<Sprite> {
    kin::art::finish(kin.kind as usize, 26, kin.gild)
}

/// How wide the names of a species' types are.
pub fn types_w(species: &Species) -> i32 {
    text_w(species.ty.name()) + species.ty2.map_or(0, |ty| text_w(ty.name()) + 8)
}

pub fn draw_types(c: &mut Canvas, x: i32, y: i32, species: &Species) {
    c.text(x, y, species.ty.name(), species.ty.color());
    if let Some(second) = species.ty2 {
        let x = x + text_w(species.ty.name());
        c.text(x + 2, y, "/", DIM);
        c.text(x + 8, y, second.name(), second.color());
    }
}

/// A full-screen list of up to six kin.
pub fn draw_party(c: &mut Canvas, party: &[Kin], cursor: usize, title: &str, ticks: u64) {
    blank(c, title);
    for (i, kin) in party.iter().enumerate() {
        let y = 24 + i as i32 * 35;
        c.panel(8, y, 304, 34);
        if i == cursor {
            c.select(11, y + 4, 298, 27);
        }
        let bob = if i == cursor && (ticks / 12).is_multiple_of(2) { 1 } else { 0 };
        let faded = if kin.alive() { 0.0 } else { 0.6 };
        c.blit_fx(&icon(kin), 15, y + 4 - bob, false, INK, faded, 28);
        c.text(48, y + 6, kin.name(), CREAM);
        draw_types(c, 48, y + 18, kin.species());
        c.text(136, y + 6, &format!("Lv{}", kin.level), AMBER);
        if kin.alive() {
            c.text(136, y + 18, kin.status.tag(), kin.status.color());
        } else {
            c.text(136, y + 18, "GUTTERED", RED);
        }
        c.hp_bar(204, y + 10, 94, kin.hp as f32 / kin.max_hp() as f32);
        c.text_right(299, y + 18, &format!("{}/{}", kin.hp, kin.max_hp()), CREAM);
    }
}
