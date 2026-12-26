//! Draws the same places through the day, with their beacons lit and out, into shots/ev_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, shown};
use lanternkin::{battle::Kin, engine::gfx::save_ppm, game::*, world::maps::*};

fn main() {
    let mut g = Game::new(9, None);
    g.party = vec![Kin::new(10, 12)];
    g.flags[F_START] = true;
    let hours = [("day", 100), ("dusk", 375), ("night", 450), ("dawn", 575)];
    for (name, map, x, y) in
        [("wick", WICK, 16, 9), ("moss", MOSS, 12, 9), ("fern", FERN, 10, 16), ("salt", SALT, 12, 9)]
    {
        for lit in [false, true] {
            for (when, hour) in hours {
                let mut g = Game::new(9, Some(&g.to_save()));
                (0..4).for_each(|i| g.flags[F_BEACON + i] = lit);
                g.village.pass(hour);
                let g = shown(&moved(&g.to_save(), map, x, y, DOWN), 7, 200);
                save_ppm(&g.canvas, &format!("shots/ev_{name}_{}_{when}.ppm", if lit { "lit" } else { "out" }));
            }
        }
    }
}
