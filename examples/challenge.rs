//! Draws a keeper looking round, noticing the player and walking over, into shots/ch_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, run, shown};
use lanternkin::{battle::Kin, engine::gfx::save_ppm, game::*, world::maps::*};

fn main() {
    let shot = |g: &Game, name: &str| save_ppm(&g.canvas, &format!("shots/ch_{name}.ppm"));
    let mut g = Game::new(9, None);
    g.party = vec![Kin::new(10, 12)];
    g.flags[F_START] = true;
    let (x, y) = MAPS[FERN].find('4').expect("Rambler Odd");
    // Just outside their view, and then up into it.
    let mut g = shown(&moved(&g.to_save(), FERN, x + 3, y + 1, UP), 7, 70);
    shot(&g, "outside");
    for _ in 0..200 {
        if !g.idle() && !g.debug().contains("prog") {
            break;
        }
        g.tick(if g.y > y { Pad::UP } else { 0 });
        if g.debug().contains("events 0") {
            continue;
        }
        break;
    }
    run(&mut g, 0, 10);
    shot(&g, "noticed");
    run(&mut g, 0, 42);
    shot(&g, "coming");
    run(&mut g, 0, 60);
    shot(&g, "here");
}
