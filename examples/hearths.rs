//! Draws everybody who has a kin to swap, before and after, and the choice after a fall, into shots/he_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, run, shown};
use lanternkin::{battle::Foe, battle::Kin, engine::gfx::save_ppm, flags::farwick::LIT, game::*, world::maps::*};

fn main() {
    let mut g = Game::new(9, None);
    g.party = [13, 116].map(|kind| Kin::new(kind, 12)).to_vec();
    for flag in [F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2, F_END, LIT] {
        g.flags[flag] = true;
    }
    let save = g.to_save();
    let given = format!("{save}hearths 117 -79 60 150 162 17\n");
    for (name, map, x, y, dir) in [
        ("wick", WICK, 6, 13, UP),
        ("moss", MOSS, 17, 2, UP),
        ("kiln", KILN, 2, 9, LEFT),
        ("salt", SALT, 2, 2, UP),
        ("low", LOW, 18, 14, UP),
        ("farwick", FARWICK, 7, 6, UP),
    ] {
        for (when, save) in [("before", &save), ("after", &given)] {
            let g = shown(&moved(save, map, x, y, dir), 7, 460);
            save_ppm(&g.canvas, &format!("shots/he_{name}_{when}.ppm"));
        }
    }
    // And what there is to choose when a kin gutters out against a wild one.
    let mut g = shown(&moved(&save, WICK, 6, 13, UP), 7, 60);
    g.debug_event(Event::Fight(Foe::Wild, vec![Kin::new(58, 60)]));
    for _ in 0..4000 {
        if g.arena().is_some_and(|a| a.screen().0 == 6) {
            break;
        }
        run(&mut g, Pad::A, 1);
        run(&mut g, 0, 7);
    }
    save_ppm(&g.canvas, "shots/he_fallen.ppm");
}
