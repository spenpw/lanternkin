//! Draws the Shuttered Hall, its door in Kilnrow and a battle behind one of its windows, into shots/hl_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, run, shown};
use lanternkin::{battle::Foe, battle::Kin, engine::gfx::save_ppm, game::*, world::maps::*};

fn main() {
    let shot = |g: &Game, name: &str| save_ppm(&g.canvas, &format!("shots/hl_{name}.ppm"));
    let mut g = Game::new(9, None);
    g.party = [13, 39, 38, 91].map(|kind| Kin::new(kind, 22)).to_vec();
    (g.flags[F_START], g.flags[F_BEACON], g.flags[F_BEACON + 1]) = (true, true, true);
    let save = g.to_save();
    shot(&shown(&moved(&save, KILN, 15, 4, UP), 7, 460), "door");
    shot(&shown(&moved(&save, SHUTTERS, 8, 5, UP), 7, 460), "new");
    let some = format!("{save}hall 1 2 1 1 1 0 1 0 1 0 0 0\n");
    shot(&shown(&moved(&some, SHUTTERS, 8, 5, UP), 7, 460), "some");
    let mut battle = shown(&moved(&save, SHUTTERS, 8, 5, UP), 7, 60);
    let foes = [102, 93].map(|kind| Kin::new(kind, 30)).to_vec();
    battle.debug_event(Event::Fight(Foe::Window(4), foes));
    for _ in 0..4000 {
        if battle.arena().is_some_and(|a| a.screen().0 != 0) {
            break;
        }
        run(&mut battle, Pad::A, 1);
        run(&mut battle, 0, 7);
    }
    shot(&battle, "battle");
}
