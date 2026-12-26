//! Draws the treasure map, torn and whole, and the spot itself into shots/t_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, run, shown, tap};
use lanternkin::{battle::Kin, engine::gfx::save_ppm, game::*, world::maps::*};

fn main() {
    let shot = |g: &Game, name: &str| save_ppm(&g.canvas, &format!("shots/t_{name}.ppm"));
    let mut g = Game::new(9, None);
    g.party = vec![Kin::new(10, 12)];
    g.flags[F_START] = true;
    g.been.fill(true);
    let save = moved(&g.to_save(), WICK, 14, 10, DOWN);
    let mut g = shown(&format!("{save}treasure 0 0 2\n"), 7, 200);
    g.show_page("Treasure map");
    run(&mut g, 0, 3);
    shot(&g, "torn");
    for dug in 0..4 {
        let mut g = shown(&format!("{save}treasure {dug} 0 3\n"), 7, 200);
        g.show_page("Treasure map");
        run(&mut g, 0, 3);
        shot(&g, &format!("whole{dug}"));
    }
    let mut g = shown(&format!("{save}treasure 1 0 3\n"), 7, 200);
    let (m, x, y) = g.treasure.cross().expect("a cross");
    g = shown(&moved(&g.to_save(), m, x - 1, y, RIGHT), 7, 200);
    shot(&g, "ground");
    tap(&mut g, Pad::A);
    run(&mut g, 0, 90);
    shot(&g, "dug");
}
