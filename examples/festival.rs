//! Draws the four festivals and the wish-catching into shots/f_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, run, shown, tap};
use lanternkin::{battle::Kin, engine::gfx::save_ppm, features::village::DAY, game::*, world::maps::*};

fn main() {
    let shot = |g: &Game, name: &str| save_ppm(&g.canvas, &format!("shots/f_{name}.ppm"));
    let mut g = Game::new(9, None);
    g.party = vec![Kin::new(10, 12)];
    (F_START..F_BEACON + 3).for_each(|flag| g.flags[flag] = true);
    for (i, (map, x, y)) in [(WICK, 13, 11), (MOSS, 10, 11), (KILN, 10, 10), (SALT, 9, 7)].into_iter().enumerate() {
        g.village = Game::new(9, None).village;
        g.village.pass((i as i32 * 7 + 5) * DAY);
        let mut g = shown(&moved(&g.to_save(), map, x, y, UP), 7, 260);
        shot(&g, MAPS[map].name);
        if i > 0 {
            continue;
        }
        while g.pastime().is_none() {
            tap(&mut g, Pad::A);
        }
        run(&mut g, 0, 40);
        shot(&g, "start");
        for frame in 0..2300 {
            let coach = g.pastime().map_or(0, |play| play.coach());
            g.tick(coach);
            if frame == 900 || frame == 1700 {
                shot(&g, &format!("catch{frame}"));
            }
        }
        shot(&g, "card");
    }
}
