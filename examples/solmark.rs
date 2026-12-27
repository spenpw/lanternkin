//! Draws the crossing and Solmark's cold coast, by day and by night, into shots/sl_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, shown};
use lanternkin::{
    battle::{Foe, Kin},
    data::*,
    engine::gfx::save_ppm,
    features::skills::*,
    flags::{quay::*, solmark::*},
    game::*,
    world::maps::*,
};

fn main() {
    let mut g = Game::new(9, None);
    g.party = [267, 270, 272, 274].map(|kind| Kin::new(kind, 52)).to_vec();
    for flag in [F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2, F_SKILL + SWIM, F_END, QUAY_LIT] {
        g.flags[flag] = true;
    }
    let ready = g.to_save();
    (g.flags[CAST_OFF], g.flags[AT_SEA]) = (true, true);
    let at_sea = g.to_save();
    (g.flags[AT_SEA], g.flags[ACROSS], g.flags[LANDED]) = (false, true, true);
    let day = g.to_save();
    let night = |save: &str| format!("{save}evening 450\n");
    chart(&day);
    battles(&day);
    let scenes = [
        ("a0pier", ready, QUAY, 46, 31, DOWN),
        ("a1sea", night(&at_sea), CANDLE, 12, 9, DOWN),
        ("a2bow", night(&at_sea), CANDLE, 22, 11, UP),
        ("a3below", at_sea, BELOWDECK, 9, 5, UP),
        ("a4moored", day.clone(), CANDLE, 14, 8, UP),
        ("b0land", day.clone(), DIMHAVEN, 25, 33, UP),
        ("b1land", night(&day), DIMHAVEN, 25, 33, UP),
        ("b2front", day.clone(), DIMHAVEN, 25, 24, UP),
        ("b3square", day.clone(), DIMHAVEN, 24, 18, UP),
        ("b4square", night(&day), DIMHAVEN, 24, 18, UP),
        ("b5tower", day.clone(), DIMHAVEN, 6, 10, LEFT),
        ("b6tower", night(&day), DIMHAVEN, 5, 9, UP),
        ("b7east", day.clone(), DIMHAVEN, 37, 12, UP),
        ("b8homes", day.clone(), DIMHAVEN, 8, 21, UP),
        ("b9beach", day.clone(), DIMHAVEN, 38, 23, DOWN),
        ("c0hearth", day.clone(), HDIM, 10, 7, UP),
        ("c1count", day.clone(), DIMHOMES, 5, 5, UP),
        ("c2tine", day.clone(), DIMHOMES, 16, 5, UP),
        ("c3candle", day.clone(), DIMHOMES, 27, 5, UP),
        ("c4family", day.clone(), DIMHOMES, 38, 5, UP),
        ("d0jars", day.clone(), CUPBOARD, 8, 23, UP),
        ("d1stairs", day.clone(), CUPBOARD, 8, 14, UP),
        ("d2top", day.clone(), CUPBOARD, 8, 5, UP),
        ("e0road", day.clone(), SHIVER, 4, 12, RIGHT),
        ("e1cave", day.clone(), SHIVER, 14, 8, UP),
        ("e2cave", night(&day), SHIVER, 15, 6, UP),
        ("e3beach", day.clone(), SHIVER, 22, 15, DOWN),
        ("e4cliff", day.clone(), SHIVER, 33, 6, UP),
        ("e5wreck", day.clone(), SHIVER, 55, 14, DOWN),
        ("e6north", day.clone(), SHIVER, 48, 4, UP),
        ("e7floe", day.clone(), SHIVER, 36, 19, DOWN),
        ("f0larder", day.clone(), LARDER, 14, 16, UP),
        ("f1pool", day.clone(), LARDER, 14, 11, UP),
        ("f2crates", day.clone(), LARDER, 25, 7, DOWN),
        ("g0south", day.clone(), LOCKMOUTH, 30, 26, UP),
        ("g1lock", day.clone(), LOCKMOUTH, 25, 6, UP),
        ("g2lock", night(&day), LOCKMOUTH, 25, 6, UP),
        ("g3bank", day.clone(), LOCKMOUTH, 12, 9, UP),
        ("g4west", day.clone(), LOCKMOUTH, 8, 17, UP),
        ("g5mouth", day.clone(), LOCKMOUTH, 22, 22, LEFT),
    ];
    for (name, save, map, x, y, dir) in scenes {
        save_ppm(&shown(&moved(&save, map, x, y, dir), 7, 460).canvas, &format!("shots/sl_{name}.ppm"));
    }
}

/// The third page of the map screen: on landing, and once the whole coast is known.
fn chart(save: &str) {
    for (name, map, x, y, known) in [("h0new", DIMHAVEN, 25, 33, DIMHAVEN), ("h1all", LOCKMOUTH, 25, 6, N_MAPS)] {
        let been: String = (0..N_MAPS).map(|map| if map < known { '1' } else { '0' }).collect();
        let without: String = save.lines().filter(|l| !l.starts_with("been ")).map(|l| format!("{l}\n")).collect();
        let mut g = shown(&moved(&format!("{without}been {been}\n"), map, x, y, UP), 7, 460);
        for button in [Pad::START].into_iter().chain([Pad::DOWN; 6]).chain([Pad::A]) {
            common::tap(&mut g, button);
            common::run(&mut g, 0, 10);
        }
        save_ppm(&g.canvas, &format!("shots/sl_{name}.ppm"));
    }
}

/// Every new kin, across from the player and on their side, and the two Douters at the top of the lighthouse.
fn battles(save: &str) {
    let new = FIRST_OF_SOLMARK as u16..SPECIES.len() as u16;
    for (i, kind) in new.clone().enumerate() {
        let map = [SHIVER, LARDER, LOCKMOUTH, CUPBOARD][i % 4];
        let mut g = shown(&moved(save, map, 14, 11, UP), 7, 460);
        g.party[0] = Kin::new(new.start + (i as u16 + 5) % new.len() as u16, 50);
        g.debug_event(Event::Fight(Foe::Wild, vec![Kin::new(kind, 50)]));
        common::run(&mut g, 0, 420);
        save_ppm(&g.canvas, &format!("shots/sl_k{i:02}.ppm"));
    }
    let mut g = shown(&moved(save, CUPBOARD, 7, 7, UP), 7, 460);
    g.debug_event(Event::Do(|g| g.duel(PAIR)));
    for _ in 0..20 {
        common::tap(&mut g, Pad::A);
        common::run(&mut g, 0, 40);
    }
    save_ppm(&g.canvas, "shots/sl_kpair.ppm");
}
