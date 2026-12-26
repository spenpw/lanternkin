//! Draws the Shadow Show and its stage, into shots/sh_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, run, shown};
use lanternkin::{battle::Kin, engine::gfx::save_ppm, features::village::SHADOWS, game::*, world::maps::*};

/// Plays along until this screen has been up for some frames.
fn until(g: &mut Game, screen: &str, frames: i32) {
    let mut up = 0;
    for _ in 0..6000 {
        let Some(play) = g.pastime() else { return run(g, 0, 1) };
        up = if play.debug() == screen { up + 1 } else { 0 };
        if up > frames {
            return;
        }
        let pad = if play.debug() == "pick" && screen == "pick" { 0 } else { play.coach() };
        run(g, pad, 1);
    }
}

fn main() {
    let shot = |g: &Game, name: &str| save_ppm(&g.canvas, &format!("shots/sh_{name}.ppm"));
    let mut g = Game::new(9, None);
    g.party = [39, 15, 52].map(|kind| Kin::new(kind, 22)).to_vec();
    (0..3).for_each(|i| g.flags[F_BEACON + i] = true);
    g.flags[F_START] = true;
    let mut play = shown(&moved(&g.to_save(), WICK, 6, 12, UP), 7, 60);
    play.debug_event(Event::Play(SHADOWS));
    run(&mut play, 0, 90);
    until(&mut play, "pick", 20);
    shot(&play, "pick");
    until(&mut play, "line", 30);
    shot(&play, "line");
    until(&mut play, "drum", 8);
    shot(&play, "drum");
    until(&mut play, "card", 8);
    shot(&play, "card");
    for (day, map, x, y) in [(0, WICK, 6, 10), (1, MOSS, 6, 10), (2, KILN, 6, 12), (3, SALT, 3, 12)] {
        let mut late = Game::new(9, Some(&g.to_save()));
        late.village.pass(day * 600 + 430);
        shot(&shown(&moved(&late.to_save(), map, x, y, UP), 7, 460), &format!("stage{day}"));
    }
}
