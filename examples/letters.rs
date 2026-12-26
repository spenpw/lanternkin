//! Draws a letter arriving, sealed and opened into shots/l_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, run, shown, tap};
use lanternkin::{battle::Kin, engine::gfx::save_ppm, game::*, world::maps::*};

fn main() {
    let shot = |g: &Game, name: &str| save_ppm(&g.canvas, &format!("shots/l_{name}.ppm"));
    let mut g = Game::new(9, None);
    g.party = vec![Kin::new(10, 12)];
    g.flags[F_START] = true;
    g.flags[F_BEACON] = true;
    let save = moved(&g.to_save(), WICK, 14, 9, LEFT);
    let mut g = shown(&format!("{save}letters 0 0 249\n"), 7, 200);
    run(&mut g, Pad::LEFT, 40);
    run(&mut g, 0, 90);
    shot(&g, "gull");
    let mut g = shown(&format!("{save}letters {} {} 0\n", (1 << 14) - 1, (1 << 13) - 3), 7, 200);
    g.show_page("Letters");
    run(&mut g, 0, 3);
    shot(&g, "nana");
    tap(&mut g, Pad::DOWN);
    shot(&g, "sealed");
    tap(&mut g, Pad::A);
    shot(&g, "opened");
    for _ in 0..12 {
        tap(&mut g, Pad::DOWN);
    }
    tap(&mut g, Pad::A);
    shot(&g, "last");
}
