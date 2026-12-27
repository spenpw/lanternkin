//! Draws the Long Sound: the beach, the streams and the islets, into shots/so_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, shown};
use lanternkin::{battle::Kin, engine::gfx::save_ppm, features::skills::*, game::*, world::maps::*};

fn main() {
    let mut g = Game::new(9, None);
    g.party = [11, 13, 39].map(|kind| Kin::new(kind, 24)).to_vec();
    for flag in [F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2, F_SKILL + SWIM] {
        g.flags[flag] = true;
    }
    let save = g.to_save();
    for (name, map, x, y, dir, wait) in [
        ("door", SALT, 23, 11, RIGHT, 460),
        ("beach", SOUND, 5, 12, RIGHT, 460),
        ("stream", SOUND, 8, 3, RIGHT, 160),
        ("islet", SOUND, 23, 12, RIGHT, 460),
        ("bar", SOUND, 45, 16, RIGHT, 460),
        ("race", SOUND, 49, 7, RIGHT, 460),
    ] {
        save_ppm(&shown(&moved(&save, map, x, y, dir), 7, wait).canvas, &format!("shots/so_{name}.ppm"));
    }
}
