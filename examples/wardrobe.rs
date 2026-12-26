//! Draws the wardrobe into shots/w_*.ppm: every hat, head of hair and lantern, the page, the tailor and the bicycle.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, run, shown, tap};
use lanternkin::{
    battle::Kin,
    engine::gfx::*,
    features::{
        bicycle::F_BIKE,
        wardrobe::{art, pieces::*},
    },
    game::*,
    world::{maps::*, tiles},
};

fn at(map: usize, x: i32, y: i32, dir: u8) -> Game {
    let mut g = Game::new(9, None);
    g.party = vec![Kin::new(10, 12)];
    g.flags[F_START] = true;
    g.flags[F_BIKE] = true;
    g.coins = 900;
    shown(&moved(&g.to_save(), map, x, y, dir), 7, 200)
}

fn shot(g: &Game, name: &str) {
    save_ppm(&g.canvas, &format!("shots/w_{name}.ppm"));
}

/// A row for each outfit: from behind, from the front and from the side, with the lantern.
fn sheet(name: &str, outfits: &[Outfit]) {
    let mut c = Canvas::new();
    c.clear(0x6aa870);
    for (i, outfit) in outfits.iter().enumerate() {
        let figure = tiles::hero(outfit);
        let (x, y) = (10 + (i as i32 % 3) * 104, 14 + (i as i32 / 3) * 36);
        for (side, dir) in figure.iter().enumerate() {
            c.org = ((x + side as i32 * 32) * RES, y * RES);
            c.blit(&dir[0], 0, 0, false);
            art::lantern(&mut c, outfit, [(18, 15), (3, 15), (16, 16)][side]);
        }
        c.org = (0, 0);
    }
    save_ppm(&c, &format!("shots/w_{name}.ppm"));
}

fn main() {
    let with = |changes: &[(usize, usize)]| {
        let mut outfit = Outfit::default();
        changes.iter().for_each(|(slot, piece)| outfit.0[*slot] = *piece as u8);
        outfit
    };
    let hats: Vec<Outfit> = (0..SLOTS[HAT].1.len()).map(|hat| with(&[(HAT, hat), (LANTERN, hat % 6)])).collect();
    sheet("hats", &hats);
    let hair: Vec<Outfit> = (0..16)
        .map(|i| {
            with(&[
                (HAIR, i % 4),
                (HAIR_COLOUR, i / 2),
                (SKIN, i % 7),
                (HAT, i / 4),
                (SCARF, i % 6),
                (BAG, i % 3),
                (COAT, i % 9),
            ])
        })
        .collect();
    sheet("hair", &hair);

    let mut g = at(LODGE, 12, 2, UP);
    shot(&g, "mirror");
    let mut g2 = at(HKILN, 3, 3, UP);
    shot(&g2, "tailor");
    tap(&mut g2, Pad::A);
    // Every word takes two presses. The page then waits for its own.
    while g2.debug().contains("menus 0") {
        tap(&mut g2, Pad::A);
    }
    run(&mut g2, 0, 10);
    for _ in 0..4 {
        tap(&mut g2, Pad::UP);
    }
    tap(&mut g2, Pad::LEFT);
    run(&mut g2, 0, 30);
    shot(&g2, "page");
    let smart =
        with(&[(HAT, 5), (HAIR, 3), (HAIR_COLOUR, 2), (SCARF, 2), (COAT, 2), (SKIN, 3), (LANTERN, 1), (BAG, 1)]);
    g.dress(smart);
    let mut world = at(FERN, 10, 14, UP);
    world.dress(smart);
    for (i, way) in [Pad::DOWN, Pad::RIGHT, Pad::UP].into_iter().enumerate() {
        run(&mut world, way, 30);
        shot(&world, &format!("walk{i}"));
    }
    tap(&mut world, Pad::B);
    for (i, way) in [Pad::DOWN, Pad::LEFT, Pad::UP].into_iter().enumerate() {
        run(&mut world, way, 30);
        shot(&world, &format!("ride{i}"));
    }
}
