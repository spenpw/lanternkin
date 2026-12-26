//! Draws the cooking pot and its page into shots/c_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, run, shown, tap};
use lanternkin::{battle::Kin, engine::gfx::save_ppm, game::*, world::maps::*};

fn main() {
    let shot = |g: &Game, name: &str| save_ppm(&g.canvas, &format!("shots/c_{name}.ppm"));
    let mut g = Game::new(9, None);
    g.party = vec![Kin::new(10, 12), Kin::new(7, 14), Kin::new(18, 13)];
    g.party[0].bond = 130;
    g.party[1].temper = 1;
    g.mats = [9, 14, 0, 12];
    g.bag[1] = 2;
    g.flags[F_START] = true;
    let mut g = shown(&moved(&g.to_save(), HMOSS, 7, 2, UP), 7, 200);
    shot(&g, "room");
    tap(&mut g, Pad::A);
    run(&mut g, 0, 5);
    tap(&mut g, Pad::DOWN);
    tap(&mut g, Pad::A);
    tap(&mut g, Pad::UP);
    shot(&g, "pick");
    tap(&mut g, Pad::A);
    tap(&mut g, Pad::DOWN);
    run(&mut g, 0, 20);
    shot(&g, "who");
    tap(&mut g, Pad::A);
    run(&mut g, 0, 90);
    shot(&g, "eaten");
}
