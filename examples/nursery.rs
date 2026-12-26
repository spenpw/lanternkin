//! Draws the Warming House outside and in, its list, the egg's page and a hatching, into shots/nu_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, press, run, shown};
use lanternkin::{battle::Kin, engine::gfx::save_ppm, game::*, world::maps::*};

fn main() {
    let shot = |g: &Game, name: &str| save_ppm(&g.canvas, &format!("shots/nu_{name}.ppm"));
    let mut g = Game::new(9, None);
    g.party = [10, 74, 38, 76].map(|kind| Kin::new(kind, 12)).to_vec();
    g.flags[F_START] = true;
    let save = g.to_save();
    let (x, y) = MAPS[WICK].find('9').expect("the door");
    shot(&shown(&moved(&save, WICK, x, y + 1, UP), 7, 200), "outside");

    let (x, y) = MAPS[WARMHOUSE].find('2').expect("Dorrit");
    let mut g = shown(&moved(&save, WARMHOUSE, x + 1, y, LEFT), 7, 200);
    shot(&g, "empty");
    press(&mut g, Pad::A);
    for _ in 0..12 {
        if g.debug().contains("menus 1") {
            break;
        }
        press(&mut g, Pad::A);
        run(&mut g, 0, 30);
    }
    press(&mut g, Pad::DOWN);
    press(&mut g, Pad::A);
    press(&mut g, Pad::A);
    run(&mut g, 0, 5);
    shot(&g, "list");
    // The same house once an egg is there, and then with the egg on the road.
    let save = g.to_save().replace("fireside 0", "fireside 400");
    shot(&shown(&save, 7, 200), "egg");
    let with_egg = |left: i32| format!("{save}egg 74 9 9 9 9 0 0 0 3 {left}\n");
    let mut g = shown(&with_egg(150), 7, 100);
    g.show_page("Glowing egg");
    run(&mut g, 0, 30);
    shot(&g, "page");
    let mut g = shown(&moved(&with_egg(0), FERN, 10, 16, DOWN), 7, 100);
    run(&mut g, Pad::DOWN, 20);
    let mut taken = 0;
    for frame in 0..900 {
        g.tick(if g.debug().contains("dialog true") && frame % 20 == 0 { Pad::A } else { 0 });
        if frame % 60 == 59 && taken < 9 {
            shot(&g, &format!("hatch{taken}"));
            taken += 1;
        }
    }
}
