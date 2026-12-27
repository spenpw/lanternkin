//! Draws the coast with its light back, the Lamplighters' Walk and Solmark's river country, by day and by night, into
//! shots/rv_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, shown};
use lanternkin::{
    battle::{Foe, Kin},
    engine::gfx::save_ppm,
    features::skills::*,
    features::solmark::raft::Mooring,
    flags::{quay::*, river::*, solmark::*},
    game::*,
    world::maps::*,
};

const FIRST: u16 = 279;

fn main() {
    let mut g = Game::new(9, None);
    g.party = [280, 282, 284, 286].map(|kind| Kin::new(kind, 54)).to_vec();
    for flag in [
        F_START,
        F_BEACON,
        F_BEACON + 1,
        F_BEACON + 2,
        F_SKILL + SWIM,
        F_END,
        QUAY_LIT,
        CAST_OFF,
        ACROSS,
        LANDED,
        BILL,
    ] {
        g.flags[flag] = true;
    }
    for flag in WALK..WALK + 5 {
        g.flags[flag] = true;
    }
    let dark = g.to_save();
    g.flags[COAST_LIT] = true;
    let mut at_mooring = |mooring: Mooring| {
        mooring.settle(&mut g.flags);
        g.to_save()
    };
    let (low, middle, top) = (at_mooring(Mooring::Low), at_mooring(Mooring::Middle), at_mooring(Mooring::Top));
    g.flags[RIVER_LIT] = true;
    let lit = g.to_save();
    Mooring::Low.settle(&mut g.flags);
    let lit_low = g.to_save();
    let night = |save: &str| format!("{save}evening 450\n");
    battles(&low);
    chart(&lit);
    let scenes = [
        ("a0square", low.clone(), DIMHAVEN, 24, 18, UP),
        ("a1square", night(&low), DIMHAVEN, 24, 18, UP),
        ("a2tower", low.clone(), DIMHAVEN, 6, 10, LEFT),
        ("a3tower", night(&low), DIMHAVEN, 6, 10, LEFT),
        ("a4top", low.clone(), CUPBOARD, 8, 5, UP),
        ("a5tine", dark.clone(), DIMHOMES, 18, 5, RIGHT),
        ("a6lock", low.clone(), LOCKMOUTH, 25, 3, UP),
        ("a7crates", low.clone(), LARDER, 25, 7, DOWN),
        ("b0walk", dark.clone(), LAMPWALK, 7, 62, UP),
        ("b1walk", dark.clone(), LAMPWALK, 7, 50, UP),
        ("b2walk", dark.clone(), LAMPWALK, 7, 39, UP),
        ("b3walk", dark.clone(), LAMPWALK, 7, 28, UP),
        ("b4walk", dark.clone(), LAMPWALK, 7, 16, UP),
        ("b5pilot", dark, LAMPWALK, 6, 7, UP),
        ("c0road", low.clone(), SEDGEWAYS, 28, 35, UP),
        ("c1low", low.clone(), SEDGEWAYS, 37, 26, LEFT),
        ("c2low", night(&low), SEDGEWAYS, 37, 26, LEFT),
        ("c3lit", night(&lit_low), SEDGEWAYS, 37, 26, LEFT),
        ("c4gone", top.clone(), SEDGEWAYS, 37, 26, LEFT),
        ("c5holm", middle.clone(), SEDGEWAYS, 29, 14, RIGHT),
        ("c6holm", low.clone(), SEDGEWAYS, 26, 14, LEFT),
        ("c7mill", low.clone(), SEDGEWAYS, 8, 14, UP),
        ("c8flood", low.clone(), SEDGEWAYS, 45, 9, UP),
        ("c9reeds", low.clone(), SEDGEWAYS, 50, 20, UP),
        ("d0mill", low.clone(), MILL, 11, 14, UP),
        ("d1mill", low.clone(), MILL, 15, 5, UP),
        ("e0town", low.clone(), RAFTERING, 36, 15, LEFT),
        ("e1town", low.clone(), RAFTERING, 17, 13, UP),
        ("e2town", night(&low), RAFTERING, 17, 13, UP),
        ("e3town", night(&lit), RAFTERING, 17, 13, UP),
        ("e4town", lit.clone(), RAFTERING, 17, 13, UP),
        ("e5west", middle.clone(), RAFTERING, 3, 14, UP),
        ("e6north", top.clone(), RAFTERING, 24, 3, UP),
        ("e7south", low.clone(), RAFTERING, 18, 24, UP),
        ("e8garden", low.clone(), RAFTERING, 30, 20, UP),
        ("e9corner", low.clone(), RAFTERING, 2, 19, UP),
        ("f0hearth", low.clone(), HRAFT, 10, 7, UP),
        ("f1homes", low.clone(), RAFTHOMES, 5, 5, UP),
        ("f2homes", low.clone(), RAFTHOMES, 17, 5, UP),
        ("f3homes", low.clone(), RAFTHOMES, 28, 5, UP),
        ("g0land", top.clone(), WATERSTAIR, 16, 28, DOWN),
        ("g1land", night(&lit), WATERSTAIR, 16, 28, DOWN),
        ("g2barge", top.clone(), WATERSTAIR, 33, 23, UP),
        ("g3barge", night(&top), WATERSTAIR, 33, 23, UP),
        ("g4gates", top.clone(), WATERSTAIR, 22, 14, UP),
        ("g5house", top.clone(), WATERSTAIR, 15, 8, UP),
        ("g6roots", top.clone(), WATERSTAIR, 42, 5, UP),
        ("g7wall", top.clone(), WATERSTAIR, 9, 10, UP),
        ("g8east", top.clone(), WATERSTAIR, 45, 17, UP),
        ("g9rock", top.clone(), WATERSTAIR, 6, 19, LEFT),
        ("h0hold", top.clone(), EVENING, 12, 6, UP),
        ("h1log", top.clone(), EVENING, 22, 4, UP),
        ("i0sluice", top.clone(), SLUICES, 7, 58, UP),
        ("i1sluice", top.clone(), SLUICES, 7, 48, UP),
        ("i2sluice", top.clone(), SLUICES, 7, 37, UP),
        ("i3sluice", top.clone(), SLUICES, 7, 25, UP),
        ("i4sluice", top.clone(), SLUICES, 7, 13, UP),
        ("i5locke", top, SLUICES, 6, 5, UP),
        ("i6after", lit, SLUICES, 6, 5, UP),
    ];
    for (name, save, map, x, y, dir) in scenes {
        save_ppm(&shown(&moved(&save, map, x, y, dir), 7, 460).canvas, &format!("shots/rv_{name}.ppm"));
    }
}

/// The third page of the map screen, with the cursor on the town.
fn chart(save: &str) {
    for (name, map, x, y) in [("j0sedge", SEDGEWAYS, 28, 35), ("j1town", RAFTERING, 17, 13)] {
        let been = "1".repeat(N_MAPS);
        let without: String = save.lines().filter(|l| !l.starts_with("been ")).map(|l| format!("{l}\n")).collect();
        let mut g = shown(&moved(&format!("{without}been {been}\n"), map, x, y, UP), 7, 460);
        for button in [Pad::START].into_iter().chain([Pad::DOWN; 6]).chain([Pad::A]) {
            common::tap(&mut g, button);
            common::run(&mut g, 0, 10);
        }
        save_ppm(&g.canvas, &format!("shots/rv_{name}.ppm"));
    }
}

/// Every new kin, across from the player and on their side, and the four battles with something special about them.
fn battles(save: &str) {
    for i in 0..12u16 {
        let map = [SEDGEWAYS, MILL, WATERSTAIR, SLUICES][i as usize % 4];
        let mut g = shown(&moved(save, map, 11, 13, UP), 7, 460);
        g.party[0] = Kin::new(FIRST + (i + 5) % 12, 52);
        g.debug_event(Event::Fight(Foe::Wild, vec![Kin::new(FIRST + i, 50)]));
        common::run(&mut g, 0, 420);
        save_ppm(&g.canvas, &format!("shots/rv_k{i:02}.ppm"));
    }
    let special: [(fn(&mut Game), usize, &str); 4] = [
        (|g| g.duel(TINE), LAMPWALK, "tine"),
        (|g| g.duel(LOCKE), SLUICES, "locke"),
        (|g| g.duel(OXBOWS), SEDGEWAYS, "oxbows"),
        (|g| g.duel(DIMMERS), EVENING, "dimmers"),
    ];
    for (start, map, name) in special {
        let mut g = shown(&moved(save, map, if map == EVENING { 12 } else { 7 }, 5, UP), 7, 460);
        g.debug_event(Event::Do(start));
        for _ in 0..24 {
            common::tap(&mut g, Pad::A);
            common::run(&mut g, 0, 40);
        }
        save_ppm(&g.canvas, &format!("shots/rv_l{name}.ppm"));
    }
}
