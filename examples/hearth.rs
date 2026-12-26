//! Draws the player's own cottage, outside, empty and full, with its pages, into shots/he_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, press, run, shown};
use lanternkin::{battle::Kin, engine::gfx::save_ppm, game::*, world::maps::*};

fn main() {
    let shot = |g: &Game, name: &str| save_ppm(&g.canvas, &format!("shots/he_{name}.ppm"));
    let mut g = Game::new(9, None);
    g.party = vec![Kin::new(10, 12)];
    g.lodge = [74, 38, 76, 14, 72].map(|kind| Kin::new(kind, 9)).to_vec();
    g.flags[F_START] = true;
    g.coins = 5000;
    let bare = g.to_save();
    let (x, y) = MAPS[DOWNS].find('9').expect("the door");
    let mut g = shown(&moved(&bare, DOWNS, x + 3, y + 1, UP), 7, 200);
    shot(&g, "outside");
    // Buy it, and look at the catalogue.
    let until_page = |g: &mut Game| {
        for _ in 0..30 {
            if g.debug().contains("menus 1") {
                break;
            }
            press(g, Pad::A);
            run(g, 0, 20);
        }
    };
    until_page(&mut g);
    for _ in 0..4 {
        press(&mut g, Pad::DOWN);
    }
    run(&mut g, 0, 20);
    shot(&g, "catalogue");

    (0..4).for_each(|i| g.flags[F_BEACON + i] = true);
    g.village.glass = 290;
    g.village.wins = [1; 3];
    g.village.fish = [300; 15];
    let save = g.to_save();
    let mut lines: Vec<String> = save
        .lines()
        .filter(|l| !l.starts_with("cottage") && !l.starts_with("furniture"))
        .map(String::from)
        .collect();
    lines.push(format!("cottage{}", " 12".repeat(23)));
    let mut stands = String::from("furniture");
    for piece in 2..23 {
        let i = piece - 2;
        stands += &format!(" {piece} {} {}", 1 + i % 7 * 2, 3 + i / 7 * 2);
    }
    for (x, y) in (6..10).flat_map(|x| (3..6).map(move |y| (x, y))) {
        stands += &format!(" {} {x} {y}", (x + y) % 2);
    }
    lines.push(stands);
    let full = lines.join("\n") + "\n";
    let mut g = shown(&moved(&full, MYHOUSE, 7, 8, LEFT), 7, 400);
    shot(&g, "full");
    press(&mut g, Pad::A);
    for _ in 0..12 {
        press(&mut g, Pad::DOWN);
    }
    run(&mut g, 0, 20);
    shot(&g, "store");
}
