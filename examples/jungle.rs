//! Draws the way into Solmark's jungle and everything in it, before and after it has its light, by day and by night, into
//! shots/jg_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, shown};
use lanternkin::{
    battle::{Foe, Kin},
    engine::gfx::save_ppm,
    features::skills::*,
    flags::{jungle::*, quay::*, river::*, solmark::*},
    game::*,
    world::maps::*,
};

const FIRST: u16 = 291;

fn main() {
    let mut g = Game::new(9, None);
    g.party = [292, 294, 296, 301].map(|kind| Kin::new(kind, 56)).to_vec();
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
    ] {
        g.flags[flag] = true;
    }
    for flag in (WALK..WALK + 5).chain([BILL, TINE, COAST_LIT, HIGH, LOG, LOCKE]) {
        g.flags[flag] = true;
    }
    // `LOCKE` lights the river as soon as a save loads, so the picture of the roots needs one without it.
    g.flags[LOCKE] = false;
    let shut = g.to_save();
    g.flags[LOCKE] = true;
    g.flags[RIVER_LIT] = true;
    let open = g.to_save();
    for flag in [TALLIERS, CONTRACT, KNOTS, KNOTS + 1, KNOTS + 2, ROLLS, ROLLS + 1] {
        g.flags[flag] = true;
    }
    let read = g.to_save();
    g.flags[HITCH] = true;
    g.flags[JUNGLE_LIT] = true;
    let lit = g.to_save();
    let night = |save: &str| format!("{save}evening 450\n");
    battles(&open);
    chart(&lit);
    let scenes = [
        ("a0roots", shut, WATERSTAIR, 42, 5, UP),
        ("a1open", open.clone(), WATERSTAIR, 42, 5, UP),
        ("b0in", open.clone(), TANGLE, 42, 37, UP),
        ("b1road", open.clone(), TANGLE, 32, 31, LEFT),
        ("b2pond", open.clone(), TANGLE, 20, 33, UP),
        ("b3west", open.clone(), TANGLE, 10, 30, UP),
        ("b4sway", open.clone(), TANGLE, 10, 22, UP),
        ("b5knot", read.clone(), TANGLE, 12, 17, DOWN),
        ("b6house", open.clone(), TANGLE, 7, 10, UP),
        ("b7hedge", open.clone(), TANGLE, 5, 14, LEFT),
        ("b8arm", open.clone(), TANGLE, 26, 12, RIGHT),
        ("b9hack", open.clone(), TANGLE, 38, 10, DOWN),
        ("c0rolled", open.clone(), TANGLE, 41, 18, RIGHT),
        ("c1down", read.clone(), TANGLE, 41, 18, RIGHT),
        ("c2south", open.clone(), TANGLE, 40, 25, UP),
        ("c3north", open.clone(), TANGLE, 47, 3, UP),
        ("c4night", night(&open), TANGLE, 32, 31, LEFT),
        ("c5lit", night(&lit), TANGLE, 32, 31, LEFT),
        ("c6lit", lit.clone(), TANGLE, 47, 6, UP),
        ("d0house", open.clone(), SWALLOWED, 14, 15, UP),
        ("d1house", open.clone(), SWALLOWED, 18, 11, UP),
        ("d2house", open.clone(), SWALLOWED, 23, 11, DOWN),
        ("d3house", open.clone(), SWALLOWED, 5, 4, UP),
        ("e0south", open.clone(), OVERLEAF, 22, 29, UP),
        ("e1town", open.clone(), OVERLEAF, 23, 15, UP),
        ("e2town", night(&open), OVERLEAF, 23, 15, UP),
        ("e3town", night(&lit), OVERLEAF, 23, 15, UP),
        ("e4town", lit.clone(), OVERLEAF, 23, 15, UP),
        ("e5hearth", open.clone(), OVERLEAF, 8, 8, UP),
        ("e6west", open.clone(), OVERLEAF, 5, 18, UP),
        ("e7north", open.clone(), OVERLEAF, 27, 3, UP),
        ("e8office", open.clone(), OVERLEAF, 40, 14, UP),
        ("e9east", open.clone(), OVERLEAF, 39, 22, UP),
        ("f0garden", open.clone(), OVERLEAF, 9, 26, UP),
        ("f1third", open.clone(), OVERLEAF, 37, 6, UP),
        ("f2knot", read.clone(), OVERLEAF, 17, 18, UP),
        ("g0hearth", open.clone(), HLEAF, 9, 7, UP),
        ("g1homes", open.clone(), LEAFHOMES, 5, 5, UP),
        ("g2homes", open.clone(), LEAFHOMES, 16, 5, UP),
        ("g3homes", open.clone(), LEAFHOMES, 28, 5, UP),
        ("g4office", open.clone(), ROPEOFFICE, 9, 5, UP),
        ("h0in", open.clone(), BLOOMS, 8, 35, UP),
        ("h1sign", open.clone(), BLOOMS, 13, 28, UP),
        ("h2pond", open.clone(), BLOOMS, 18, 14, UP),
        ("h3rolled", open.clone(), BLOOMS, 24, 12, RIGHT),
        ("h4rolled", open.clone(), BLOOMS, 33, 12, UP),
        ("h5down", read.clone(), BLOOMS, 32, 12, LEFT),
        ("h6meadow", open.clone(), BLOOMS, 36, 29, UP),
        ("h7knot", read.clone(), BLOOMS, 52, 21, UP),
        ("h8walk", open.clone(), BLOOMS, 44, 13, UP),
        ("h9dune", open.clone(), BLOOMS, 52, 5, UP),
        ("i0lit", lit.clone(), BLOOMS, 36, 29, UP),
        ("i1night", night(&lit), BLOOMS, 24, 12, UP),
        ("i2north", open.clone(), BLOOMS, 13, 5, UP),
        ("j0rope", open.clone(), ROPEWALK, 7, 55, UP),
        ("j1rope", open.clone(), ROPEWALK, 7, 49, UP),
        ("j2rope", open.clone(), ROPEWALK, 7, 38, UP),
        ("j3rope", open.clone(), ROPEWALK, 7, 26, UP),
        ("j4rope", open, ROPEWALK, 7, 14, UP),
        ("j5hitch", read, ROPEWALK, 6, 5, UP),
        ("j6after", lit, ROPEWALK, 6, 5, UP),
    ];
    for (name, save, map, x, y, dir) in scenes {
        save_ppm(&shown(&moved(&save, map, x, y, dir), 7, 460).canvas, &format!("shots/jg_{name}.ppm"));
    }
}

/// The third page of the map screen, with the cursor on two of the new places.
fn chart(save: &str) {
    for (name, map, x, y) in [("k0tangle", TANGLE, 42, 37), ("k1blooms", BLOOMS, 8, 35)] {
        let been = "1".repeat(N_MAPS);
        let without: String = save.lines().filter(|l| !l.starts_with("been ")).map(|l| format!("{l}\n")).collect();
        let mut g = shown(&moved(&format!("{without}been {been}\n"), map, x, y, UP), 7, 460);
        for button in [Pad::START].into_iter().chain([Pad::DOWN; 6]).chain([Pad::A]) {
            common::tap(&mut g, button);
            common::run(&mut g, 0, 10);
        }
        save_ppm(&g.canvas, &format!("shots/jg_{name}.ppm"));
    }
}

/// Every new kin, across from the player and on their side, and the battles with something special about them.
fn battles(save: &str) {
    for i in 0..12u16 {
        let map = [TANGLE, SWALLOWED, BLOOMS, OVERLEAF][i as usize % 4];
        let (x, y) = [(42, 33), (14, 15), (18, 14), (23, 15)][i as usize % 4];
        let mut g = shown(&moved(save, map, x, y, UP), 7, 460);
        g.party[0] = Kin::new(FIRST + (i + 5) % 12, 54);
        g.debug_event(Event::Fight(Foe::Wild, vec![Kin::new(FIRST + i, 50)]));
        common::run(&mut g, 0, 420);
        save_ppm(&g.canvas, &format!("shots/jg_m{i:02}.ppm"));
    }
    let special: [(fn(&mut Game), usize, (i32, i32), &str); 3] = [
        (|g| g.duel(HITCH), ROPEWALK, (6, 5), "hitch"),
        (|g| g.duel(SAWYERS), TANGLE, (36, 12), "hack"),
        (|g| g.duel(TALLIERS), ROPEOFFICE, (9, 5), "hem"),
    ];
    for (start, map, (x, y), name) in special {
        let mut g = shown(&moved(save, map, x, y, UP), 7, 460);
        g.debug_event(Event::Do(start));
        for _ in 0..24 {
            common::tap(&mut g, Pad::A);
            common::run(&mut g, 0, 40);
        }
        save_ppm(&g.canvas, &format!("shots/jg_n{name}.ppm"));
    }
}
