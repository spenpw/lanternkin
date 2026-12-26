//! Draws battles of two against two and the pairs who ask for them, into shots/pa_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, press, run, shown};
use lanternkin::{battle::Kin, engine::gfx::save_ppm, flags::pairs::*, game::*, world::maps::*};

/// Lets the words go by until there is something to choose.
fn wait_for_orders(g: &mut Game) {
    for _ in 0..4000 {
        if g.arena().is_some_and(|a| a.screen().0 != 0) {
            return;
        }
        run(g, Pad::A, 1);
        run(g, 0, 7);
    }
}

fn main() {
    let shot = |g: &Game, name: &str| save_ppm(&g.canvas, &format!("shots/pa_{name}.ppm"));
    let mut g = Game::new(9, None);
    g.party = [13, 39, 38, 91].map(|kind| Kin::new(kind, 22)).to_vec();
    (g.flags[F_START], g.flags[F_BEACON]) = (true, true);
    let save = g.to_save();

    for (name, map, x, y) in [
        ("twins", FERN, 12, 15),
        ("nets", SHORE, 32, 3),
        ("sisters", MARSH, 4, 13),
        ("flames", RIME, 14, 17),
        ("quill", SALT, 22, 3),
    ] {
        shot(&shown(&moved(&save, map, x, y, LEFT), 7, 460), name);
    }

    let mut battle = shown(&moved(&save, SHORE, 5, 8, UP), 7, 60);
    battle.duel(SISTERS);
    wait_for_orders(&mut battle);
    run(&mut battle, 0, 10);
    shot(&battle, "command");
    press(&mut battle, Pad::A);
    run(&mut battle, 0, 4);
    shot(&battle, "moves");
    press(&mut battle, Pad::A);
    run(&mut battle, 0, 4);
    shot(&battle, "aim");
    press(&mut battle, Pad::RIGHT);
    press(&mut battle, Pad::A);
    run(&mut battle, 0, 4);
    shot(&battle, "second");
    press(&mut battle, Pad::A);
    press(&mut battle, Pad::A);
    press(&mut battle, Pad::A);
    for _ in 0..600 {
        if battle.arena().is_some_and(|a| a.striking()) {
            break;
        }
        run(&mut battle, 0, 1);
    }
    run(&mut battle, 0, 5);
    shot(&battle, "strike");

    let mut tandem = shown(&moved(&save, SALT, 11, 8, UP), 7, 60);
    tandem.duel(TANDEM);
    wait_for_orders(&mut tandem);
    run(&mut tandem, 0, 10);
    shot(&tandem, "tandem");
}
