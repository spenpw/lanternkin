//! Draws the bottom of the sea, and who lives there, into shots/de_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, shown};
use lanternkin::{
    battle::Kin,
    engine::gfx::save_ppm,
    features::skills::*,
    flags::{deeps::*, sound::*},
    game::*,
    world::maps::*,
};

fn main() {
    let mut g = Game::new(9, None);
    g.party = [11, 13, 39].map(|kind| Kin::new(kind, 24)).to_vec();
    for flag in [F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2, F_SKILL + SWIM, KETTLE, DIVE, BRYN, RHOSWEN] {
        g.flags[flag] = true;
    }
    let dark = g.to_save();
    for lamp in 0..5 {
        g.flags[LAMP_LIT + lamp] = true;
    }
    g.flags[CALM] = true;
    let lit = g.to_save();
    for (name, save, map, x, y, dir) in [
        ("0patch", &dark, SOUND, 43, 9, DOWN),
        ("1down", &dark, LAMPROAD, 7, 20, DOWN),
        ("2road", &dark, LAMPROAD, 6, 8, UP),
        ("3hall", &dark, SUNKEN, 13, 8, UP),
        ("4lit", &lit, LAMPROAD, 26, 11, UP),
        ("5hall", &lit, SUNKEN, 23, 9, RIGHT),
    ] {
        save_ppm(&shown(&moved(save, map, x, y, dir), 7, 460).canvas, &format!("shots/de_{name}.ppm"));
    }
}
