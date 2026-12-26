//! Draws the page of feats into shots/e_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, run, shown, tap};
use lanternkin::{battle::Kin, engine::gfx::save_ppm, game::*, world::maps::*};

fn main() {
    let shot = |g: &Game, name: &str| save_ppm(&g.canvas, &format!("shots/e_{name}.ppm"));
    let mut g = Game::new(9, None);
    g.party = vec![Kin::new(10, 32)];
    (F_START..F_BEACON + 3).for_each(|flag| g.flags[flag] = true);
    g.friend.iter_mut().take(41).for_each(|friend| *friend = true);
    g.village.fish[..9].fill(300);
    let mut g = shown(&moved(&g.to_save(), LODGE, 6, 7, DOWN), 7, 200);
    run(&mut g, Pad::DOWN, 20);
    run(&mut g, 0, 60);
    shot(&g, "news");
    g.show_page("Feats");
    run(&mut g, 0, 3);
    shot(&g, "top");
    tap(&mut g, Pad::A);
    for _ in 0..9 {
        tap(&mut g, Pad::DOWN);
    }
    shot(&g, "middle");
}
