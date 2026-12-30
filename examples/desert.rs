//! Draws Solmark's great desert and everything in it, by day and by night, before and after it has its lights, into
//! shots/ds_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, shown};
use lanternkin::{
    battle::{Foe, Kin},
    engine::gfx::save_ppm,
    features::skills::*,
    flags::{desert::*, jungle::*, quay::*, river::*, solmark::*},
    game::*,
    world::maps::*,
};

const FIRST: u16 = 303;

fn main() {
    let mut g = Game::new(9, None);
    g.party = [304, 306, 308, 310].map(|kind| Kin::new(kind, 57)).to_vec();
    let before: Vec<usize> = [F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2, F_SKILL + SWIM, F_END, QUAY_LIT]
        .into_iter()
        .chain([CAST_OFF, ACROSS, LANDED, BILL, TINE, COAST_LIT, HIGH, LOG, LOCKE, RIVER_LIT])
        .chain(WALK..WALK + 5)
        .chain([TALLIERS, CONTRACT, KNOTS, KNOTS + 1, KNOTS + 2, HITCH, JUNGLE_LIT])
        .collect();
    for flag in before {
        g.flags[flag] = true;
    }
    let new = g.to_save();
    for flag in [LULLABY, CISTERN, IDA, WELL_LIT, INVITED, ASKED] {
        g.flags[flag] = true;
    }
    let asked = g.to_save();
    for flag in [TARRY, SANDS_LIT] {
        g.flags[flag] = true;
    }
    let lit = g.to_save();
    battles(&new);
    chart(&lit);
    let scenes = [
        ("a0gone", &new, 0, BLOOMS, 52, 4, UP),
        ("b0in", &new, 1, SANDS, 14, 43, UP),
        ("b1camp", &new, 0, SANDS, 28, 41, UP),
        ("b2cross", &new, 1, SANDS, 34, 35, UP),
        ("b3griddle", &new, 1, SANDS, 13, 29, UP),
        ("b4west", &new, 1, SANDS, 11, 17, UP),
        ("b5north", &new, 1, SANDS, 29, 10, UP),
        ("b6rocks", &new, 1, SANDS, 22, 8, UP),
        ("b7east", &new, 1, SANDS, 46, 22, RIGHT),
        ("b8scrub", &new, 1, SANDS, 50, 35, UP),
        ("b9top", &new, 1, SANDS, 46, 9, UP),
        ("c0west", &new, 1, RIVERBED, 6, 36, UP),
        ("c8camp", &new, 1, RIVERBED, 8, 41, UP),
        ("c1bank", &new, 1, RIVERBED, 20, 27, UP),
        ("c2roof", &new, 1, RIVERBED, 29, 23, UP),
        ("c3bed", &new, 1, RIVERBED, 40, 13, UP),
        ("c4pool", &new, 1, RIVERBED, 50, 27, UP),
        ("c5pool", &new, 1, RIVERBED, 54, 38, UP),
        ("c6north", &new, 1, RIVERBED, 8, 12, UP),
        ("c7south", &new, 1, RIVERBED, 34, 38, UP),
        ("d0south", &new, 2, NOONING, 24, 42, UP),
        ("d1pool", &new, 2, NOONING, 24, 33, UP),
        ("d8camp", &new, 2, NOONING, 16, 38, UP),
        ("d9light", &new, 2, NOONING, 27, 32, UP),
        ("d2north", &new, 2, NOONING, 17, 16, UP),
        ("d3east", &new, 2, NOONING, 41, 17, UP),
        ("d4west", &new, 2, NOONING, 8, 31, UP),
        ("d5stairs", &new, 2, NOONING, 27, 3, UP),
        ("d6wells", &new, 2, NOONING, 32, 41, UP),
        ("d7houses", &new, 2, NOONING, 45, 28, UP),
        ("e0foot", &new, 3, REDSTAIRS, 13, 43, UP),
        ("e1camp", &new, 3, REDSTAIRS, 27, 39, UP),
        ("e2turn", &new, 3, REDSTAIRS, 44, 31, UP),
        ("e3old", &new, 3, REDSTAIRS, 9, 27, UP),
        ("e4middle", &new, 3, REDSTAIRS, 24, 29, UP),
        ("e5laying", &new, 3, REDSTAIRS, 32, 20, UP),
        ("e6house", &new, 3, REDSTAIRS, 31, 9, UP),
        ("e7station", &new, 3, REDSTAIRS, 47, 8, UP),
        ("e8ledge", &new, 3, REDSTAIRS, 16, 13, UP),
        ("e9lean", &new, 3, REDSTAIRS, 32, 31, UP),
        ("f0city", &new, 0, EVERNOON, 16, 21, UP),
        ("f1city", &new, 0, EVERNOON, 5, 19, UP),
        ("f2city", &new, 0, EVERNOON, 16, 12, UP),
        ("f3city", &new, 0, EVERNOON, 27, 12, UP),
        ("f4lamp", &new, 0, EVERNOON, 16, 5, UP),
        ("f5after", &asked, 0, EVERNOON, 16, 5, UP),
        ("g0hearth", &new, 0, HNOON, 9, 7, UP),
        ("g1supper", &lit, 0, HNOON, 16, 7, UP),
        ("g2homes", &new, 0, NOONHOMES, 6, 5, UP),
        ("g3homes", &new, 0, NOONHOMES, 16, 5, UP),
        ("g4homes", &new, 0, NOONHOMES, 27, 5, UP),
        ("h0well", &new, 0, WELLHOUSE, 8, 56, UP),
        ("h1well", &new, 0, WELLHOUSE, 8, 48, UP),
        ("h2well", &new, 0, WELLHOUSE, 8, 32, UP),
        ("h3well", &new, 0, WELLHOUSE, 8, 16, UP),
        ("h4ida", &new, 0, WELLHOUSE, 8, 4, UP),
        ("i0yard", &asked, 0, HALFWAY, 6, 33, UP),
        ("i1yard", &asked, 0, HALFWAY, 6, 26, UP),
        ("i2yard", &asked, 0, HALFWAY, 6, 18, UP),
        ("i3mabel", &asked, 0, HALFWAY, 6, 4, UP),
        ("l0road", &lit, 1, SANDS, 34, 33, UP),
        ("l1town", &lit, 1, NOONING, 24, 33, UP),
        ("l6light", &lit, 1, NOONING, 27, 32, UP),
        ("l2north", &lit, 1, NOONING, 17, 16, UP),
        ("l3reach", &lit, 3, RIVERBED, 29, 23, UP),
        ("l4camp", &lit, 3, REDSTAIRS, 27, 39, UP),
        ("l5station", &lit, 1, REDSTAIRS, 47, 8, UP),
    ];
    for (name, save, mornings, map, x, y, dir) in scenes {
        for (hour, time) in [("day", 100), ("night", 450)] {
            let save = moved(&format!("{save}evening {time}\ndesert {mornings} -1\n"), map, x, y, dir);
            save_ppm(&shown(&save, 7, 460).canvas, &format!("shots/ds_{name}_{hour}.ppm"));
        }
    }
}

/// The third page of the map screen, with the cursor on two of the new places.
fn chart(save: &str) {
    for (name, map, x, y) in [("k0sands", SANDS, 14, 43), ("k1nooning", NOONING, 24, 42)] {
        let been = "1".repeat(N_MAPS);
        let without: String = save.lines().filter(|l| !l.starts_with("been ")).map(|l| format!("{l}\n")).collect();
        let mut g = shown(&moved(&format!("{without}been {been}\n"), map, x, y, UP), 7, 460);
        for button in [Pad::START].into_iter().chain([Pad::DOWN; 6]).chain([Pad::A]) {
            common::tap(&mut g, button);
            common::run(&mut g, 0, 10);
        }
        save_ppm(&g.canvas, &format!("shots/ds_{name}.ppm"));
    }
}

/// Every new kin, across from the player and on their side, and the battles with something special about them.
fn battles(save: &str) {
    for i in 0..14u16 {
        let map = [SANDS, RIVERBED, REDSTAIRS, EVERNOON][i as usize % 4];
        let (x, y) = [(34, 35), (29, 23), (24, 29), (16, 21)][i as usize % 4];
        let mut g = shown(&moved(save, map, x, y, UP), 7, 460);
        g.party[0] = Kin::new(FIRST + (i + 5) % 14, 56);
        g.debug_event(Event::Fight(Foe::Wild, vec![Kin::new(FIRST + i, 52)]));
        common::run(&mut g, 0, 420);
        save_ppm(&g.canvas, &format!("shots/ds_m{i:02}.ppm"));
    }
    let special: [(fn(&mut Game), usize, (i32, i32), &str); 4] = [
        (|g| g.duel(IDA), WELLHOUSE, (8, 4), "ida"),
        (|g| g.duel(TARRY), HALFWAY, (6, 4), "mabel"),
        (|g| g.duel(LULLABY), EVERNOON, (16, 5), "lull"),
        (|g| g.duel(PLATELAYERS), REDSTAIRS, (31, 20), "bolt"),
    ];
    for (start, map, (x, y), name) in special {
        let mut g = shown(&moved(save, map, x, y, UP), 7, 460);
        g.debug_event(Event::Do(start));
        for _ in 0..24 {
            common::tap(&mut g, Pad::A);
            common::run(&mut g, 0, 40);
        }
        save_ppm(&g.canvas, &format!("shots/ds_n{name}.ppm"));
    }
}
