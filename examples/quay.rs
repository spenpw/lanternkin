//! Draws Lanternquay before and after its light comes back, into shots/qu_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, shown};
use lanternkin::{
    battle::Kin,
    engine::gfx::save_ppm,
    features::skills::*,
    flags::{deeps::CALM, quay::*},
    game::*,
    world::maps::*,
};

fn main() {
    let mut g = Game::new(9, None);
    g.party = [11, 13, 39].map(|kind| Kin::new(kind, 24)).to_vec();
    for flag in [F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2, F_SKILL + SWIM, CALM, DECKHAND] {
        g.flags[flag] = true;
    }
    let dark = g.to_save();
    for flag in TANSY..=QUAY_LIT {
        g.flags[flag] = true;
    }
    let lit = g.to_save();
    for (name, save, map, x, y, dir) in [
        ("0light", &dark, QUAY, 46, 9, UP),
        ("1light", &lit, QUAY, 46, 9, UP),
        ("2market", &dark, QUAY, 16, 19, UP),
        ("3market", &lit, QUAY, 16, 19, UP),
        ("4pier", &lit, QUAY, 45, 30, DOWN),
        ("5stage", &lit, QUAY, 35, 13, UP),
        ("6hearth", &lit, HQUAY, 10, 7, UP),
        ("7play", &lit, PLAYHOUSE, 9, 4, UP),
        ("8yard", &lit, SHIPYARD, 5, 5, UP),
        ("9lodge", &lit, LODGING, 10, 5, UP),
        ("alight", &dark, QUAYLIGHT, 8, 6, UP),
        ("blight", &lit, QUAYLIGHT, 8, 23, UP),
    ] {
        save_ppm(&shown(&moved(save, map, x, y, dir), 7, 460).canvas, &format!("shots/qu_{name}.ppm"));
    }
}
