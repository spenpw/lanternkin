//! Draws the Lantern Garden by day and night, its pages and its gate, into shots/ga_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, press, run, shown};
use lanternkin::{battle::Kin, engine::gfx::save_ppm, game::*, world::maps::*};

fn main() {
    let shot = |g: &Game, name: &str| save_ppm(&g.canvas, &format!("shots/ga_{name}.ppm"));
    let mut g = Game::new(9, None);
    g.party = [10, 74, 38].map(|kind| Kin::new(kind, 12)).to_vec();
    g.party[1].hp = 5;
    (g.flags[F_START], g.flags[F_BEACON]) = (true, true);
    let beds = "beds 0 0 0 1 200 0 2 700 0 3 900 0 4 1200 0 0 500 0 1 450 0 2 800 0 -1 0 0 3 500 0 4 1000 0 -1 0 0\n";
    let save = format!("{}garden 1 3 2 1 4 0\n{beds}", g.to_save());
    let mut day = shown(&moved(&save, GARDEN, 8, 7, DOWN), 7, 200);
    shot(&day, "day");
    press(&mut day, Pad::A);
    run(&mut day, 0, 20);
    shot(&day, "seeds");
    let mut basket = shown(&moved(&save, GARDEN, 8, 6, DOWN), 7, 200);
    basket.show_page("Berry basket");
    press(&mut basket, Pad::A);
    press(&mut basket, Pad::DOWN);
    press(&mut basket, Pad::A);
    run(&mut basket, 0, 20);
    shot(&basket, "basket");
    let mut late = Game::new(9, Some(&save));
    late.village.pass(450);
    shot(&shown(&moved(&late.to_save(), GARDEN, 8, 6, DOWN), 7, 200), "night");
    shot(&shown(&moved(&save, MOSS, 21, 16, DOWN), 7, 200), "gate");
}
