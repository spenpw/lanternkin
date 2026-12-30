//! Draws the pastimes, the market and the lit villages into shots/v_*.ppm.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, run, shown, tap};
use lanternkin::{battle::*, engine::gfx::*, game::*, world::maps::*};

fn go(m: usize, x: i32, y: i32, d: u8, fl: &[usize]) -> Game {
    let mut h = Game::new(9, None);
    h.party = vec![Kin::new(10, 12), Kin::new(7, 14), Kin::new(18, 13), Kin::new(35, 20), Kin::new(12, 13)];
    h.flags[F_START] = true;
    h.coins = 2400;
    for f in fl {
        h.flags[*f] = true;
    }
    h.village.fish = [71, 188, 0, 260, 0, 201, 0, 760, 0, 0, 333, 0, 0, 0, 1890];
    h.village.wins = [2, 1, 0];
    h.village.laps = [1502, 1610, 0];
    h.village.glass = 251;
    let s = moved(&h.to_save(), m, x, y, d);
    shown(&s, 77, 200)
}

fn shot(g: &Game, n: &str) {
    save_ppm(&g.canvas, &format!("shots/v_{n}.ppm"));
}

fn begin(g: &mut Game) {
    for _ in 0..900 {
        if g.pastime().is_some() {
            break;
        }
        tap(g, Pad::A);
    }
    assert!(g.pastime().is_some());
    run(g, 0, 40);
}

/// Follow the coach until the picture we want comes up.
fn until(g: &mut Game, max: usize, ok: impl Fn(&str) -> bool) -> bool {
    for _ in 0..max {
        let Some(p) = g.pastime() else { return false };
        let (b, now) = (p.coach(), p.debug());
        if ok(now) {
            return true;
        }
        g.tick(b);
    }
    false
}

fn main() {
    let lit = [F_BEACON, F_BEACON + 1, F_BEACON + 2, 0, 1, 2, 5, 8];
    for (n, m, x, y) in [
        ("wick", WICK, 14, 10),
        ("wick_east", WICK, 24, 8),
        ("moss", MOSS, 13, 8),
        ("kiln", KILN, 12, 7),
        ("salt", SALT, 10, 8),
        ("low", LOW, 14, 10),
        ("pier", SALT, 12, 14),
        ("loft", LOFT, 6, 5),
        ("bakery", BAKERY, 6, 5),
    ] {
        shot(&go(m, x, y, UP, &lit), n);
    }
    for (n, m, x, y) in [("fish", WICK, 16, 10), ("fish2", SALT, 12, 14), ("fish3", LOW, 15, 13)] {
        let mut g = go(
            m,
            x,
            y,
            if m == WICK {
                RIGHT
            } else if m == SALT {
                LEFT
            } else {
                DOWN
            },
            &lit,
        );
        begin(&mut g);
        shot(&g, &format!("{n}_book"));
        for s in ["lure", "bite", "reel", "card"] {
            if g.pastime().unwrap().debug() != s {
                tap(&mut g, Pad::A);
            }
            if until(&mut g, 9000, |d| d == s) {
                run(
                    &mut g,
                    if s == "reel" { Pad::A } else { 0 },
                    match s {
                        "lure" => 200,
                        "reel" => 70,
                        _ => 10,
                    },
                );
                shot(&g, &format!("{n}_{s}"));
            }
        }
        if n == "fish" {
            for _ in 0..80 {
                if until(&mut g, 4000, |d| d == "meet") {
                    run(&mut g, 0, 5);
                    shot(&g, "fish_meet");
                    break;
                }
            }
        }
    }
    let mut g = go(MOSS, 5, 8, UP, &lit);
    g.flags[lanternkin::features::village::F_POLE] = false;
    run(&mut g, 0, 10);
    shot(&g, "withy");
    tap(&mut g, Pad::A);
    // The picture of the pole is up by the last words.
    for _ in 0..900 {
        if g.idle() {
            break;
        }
        shot(&g, "pole");
        tap(&mut g, Pad::A);
        run(&mut g, 0, 20);
    }
    let mut g = go(MOSS, 9, 7, UP, &lit);
    begin(&mut g);
    tap(&mut g, Pad::DOWN);
    shot(&g, "race_pick");
    tap(&mut g, Pad::RIGHT);
    shot(&g, "race_pick2");
    for (i, w) in [170, 420, 500].into_iter().enumerate() {
        for _ in 0..w {
            let b = g.pastime().unwrap().coach();
            g.tick(b);
        }
        shot(&g, &format!("race_{i}"));
    }
    until(&mut g, 9000, |d| d == "done");
    run(&mut g, 0, 40);
    shot(&g, "race_done");
    let (x, y) = MAPS[CKILN].find('2').unwrap();
    let mut g = go(CKILN, x, y + 1, UP, &lit);
    begin(&mut g);
    shot(&g, "glass_bench");
    for s in ["work", "show"] {
        until(&mut g, 9000, |d| d == s);
        for _ in 0..if s == "work" { 330 } else { 0 } {
            let b = g.pastime().unwrap().coach();
            g.tick(b);
        }
        run(&mut g, 0, 5);
        shot(&g, &format!("glass_{s}"));
    }
    until(&mut g, 9000, |d| d == "work");
    run(&mut g, Pad::LEFT, 60);
    shot(&g, "glass_fire");
    tap(&mut g, Pad::START);
    shot(&g, "pause");
    tap(&mut g, Pad::B);
    until(&mut g, 20000, |d| d == "card");
    run(&mut g, 0, 20);
    shot(&g, "glass_card");
    let mut g = go(MOSS, 16, 6, UP, &lit);
    for _ in 0..900 {
        if !g.debug().starts_with("menus 0") {
            break;
        }
        tap(&mut g, Pad::A);
    }
    assert!(!g.debug().starts_with("menus 0"), "the market cart isn't there");
    run(&mut g, 0, 5);
    shot(&g, "market");
}
