//! Draws a talk with the kin that follows, and the hearts on its page, into shots/h_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, run, shown, tap};
use lanternkin::{battle::Kin, engine::gfx::save_ppm, game::*, world::maps::*};

fn main() {
    let shot = |g: &Game, name: &str| save_ppm(&g.canvas, &format!("shots/h_{name}.ppm"));
    for (name, bond, hp) in [("new", 20, 99), ("friend", 170, 99), ("tired", 90, 3)] {
        let mut g = Game::new(9, None);
        g.party = vec![Kin::new(10, 12), Kin::new(7, 14)];
        g.party[0].bond = bond;
        g.party[0].hp = g.party[0].hp.min(hp);
        g.flags[F_START] = true;
        let mut g = shown(&moved(&g.to_save(), WICK, 11, 9, UP), 7, 200);
        run(&mut g, Pad::UP, 13);
        run(&mut g, 0, 20);
        tap(&mut g, Pad::DOWN);
        run(&mut g, 0, 10);
        tap(&mut g, Pad::A);
        run(&mut g, 0, 50);
        shot(&g, name);
        while !g.idle() {
            tap(&mut g, Pad::A);
        }
        tap(&mut g, Pad::START);
        for _ in 0..3 {
            tap(&mut g, Pad::A);
            run(&mut g, 0, 5);
        }
        shot(&g, &format!("{name}_page"));
    }
}
