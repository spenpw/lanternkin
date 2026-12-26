//! Follows Shepherd Lottie on her beat, into shots/pa_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, run, shown};
use lanternkin::{battle::Kin, engine::gfx::save_ppm, game::*, world::maps::*};

fn main() {
    let mut g = Game::new(9, None);
    g.party = vec![Kin::new(10, 12)];
    g.flags[F_START] = true;
    let (x, y) = MAPS[DOWNS].find('A').expect("Shepherd Lottie");
    let mut g = shown(&moved(&g.to_save(), DOWNS, x - 4, y + 1, DOWN), 7, 60);
    run(&mut g, Pad::LEFT, 14);
    for shot in 0..8 {
        run(&mut g, 0, 45);
        save_ppm(&g.canvas, &format!("shots/pa_{shot}.ppm"));
    }
}
