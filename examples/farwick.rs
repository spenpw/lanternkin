//! Farwick and the Granary in pictures: writes shots/f_*.ppm. With an argument, only the scenes whose name starts with
//! it.
use lanternkin::{
    battle::{Foe, Kin},
    engine::gfx::save_ppm,
    game::*,
    story::farwick as f,
    world::maps::*,
};

fn run(g: &mut Game, b: u16, n: usize) {
    for _ in 0..n {
        g.tick(b);
    }
}

fn tap(g: &mut Game, b: u16) {
    run(g, b, 2);
    run(g, 0, 4);
}

fn at(map: usize, x: i32, y: i32, d: u8, flags: &[usize], done: u8) -> Game {
    let mut h = Game::new(9, None);
    h.party = vec![Kin::new(3, 46), Kin::new(11, 44), Kin::new(16, 44), Kin::new(1, 44)];
    for f in [F_START, 81, 82, 83, 84, 8, 164, 165, 166, 167, 168, 213, 225, 226, 227, 228, 194]
        .iter()
        .chain(flags)
    {
        h.flags[*f] = true;
    }
    h.story.farwick.done = done;
    let s = h
        .to_save()
        .lines()
        .map(|l| if l.starts_with("pos") { format!("pos {map} {x} {y} {d}") } else { l.into() })
        .chain(["corrie 1".into()])
        .collect::<Vec<_>>()
        .join("\n");
    let mut g = Game::new(7, Some(&s));
    assert!(g.has_save());
    run(&mut g, 0, 5);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 190);
    g
}

fn main() {
    let only = std::env::args().nth(1).unwrap_or_default();
    let shot = |g: &Game, n: &str| save_ppm(&g.cv, &format!("shots/f_{n}.ppm"));
    let scene = |n: &str, m, x, y, d, fl: &[usize], done| {
        if n.starts_with(&only) {
            let g = at(m, x, y, d, fl, done);
            shot(&g, n);
        }
    };
    let lit = [222, 223, 229, 230, 224, 231, 232, 218, 33];
    let end: Vec<usize> = lit.iter().copied().chain([247, 233]).collect();
    scene("a_star", STAR, 31, 12, RIGHT, &[], 1);
    {
        let mut g = at(STAR, 32, 12, RIGHT, &[], 1);
        g.flags[194] = false;
        run(&mut g, 0, 5);
        if "a_fog".starts_with(&only) {
            shot(&g, "a_fog");
        }
    }
    for (i, l) in [&[][..], &lit].into_iter().enumerate() {
        let n = ["dark", "lit"][i];
        scene(&format!("b_{n}_west"), FARWICK, 4, 12, RIGHT, l, 7);
        scene(&format!("b_{n}_hearth"), FARWICK, 6, 9, UP, l, 7);
        scene(&format!("b_{n}_square"), FARWICK, 15, 14, UP, l, 7);
        scene(&format!("b_{n}_east"), FARWICK, 25, 12, RIGHT, l, 7);
        scene(&format!("b_{n}_south"), FARWICK, 13, 19, DOWN, l, 7);
        for (j, y) in [36, 33, 29, 25, 19, 14, 10, 4].into_iter().enumerate() {
            scene(
                &format!("c_{n}_{j}"),
                GRANARY,
                if y == 4 { 9 } else { 10 },
                y,
                UP,
                l,
                if y < 25 { 7 } else { 1 + i as u8 * 6 },
            );
        }
    }
    if "d".starts_with(&only) {
        let mut g = at(GRANARY, 10, 25, UP, &[222, 223], 1);
        for (i, b) in [0b10, 0b110, 0b1100, 0b1001000].into_iter().enumerate() {
            g.story.farwick.lids = f::Lids(b);
            run(&mut g, 0, 40);
            shot(&g, &format!("d_lids{i}"));
        }
    }
    if "e".starts_with(&only) {
        let mut g = at(FARWICK, 15, 13, UP, &lit, 7);
        let s = f::dawn_for_pictures();
        g.debug_event(Ev::Show(s));
        run(&mut g, 0, 33);
        let mut t = 0;
        for (i, n) in [20, 90, 150, 250, 340, 440, 560, 700].into_iter().enumerate() {
            run(&mut g, 0, n - t);
            t = n;
            shot(&g, &format!("e_show{i}"));
        }
    }
    if "w".starts_with(&only) {
        let mut g = at(GRANARY, 10, 4, UP, &[222, 223, 229, 230, 224, 231], 7);
        g.debug_event(Ev::Fight(Foe::Rare(232), vec![Kin::new(256, 44)]));
        let mut n = 0;
        for i in 0..6000 {
            let play = g.arena().is_some_and(|a| a.screen().0 == 1);
            if play {
                if n % 2 == 0 {
                    shot(&g, &format!("w_{n}"));
                }
                n += 1;
                run(&mut g, Pad::RIGHT, 1);
                run(&mut g, 0, 2);
                tap(&mut g, Pad::A);
            } else {
                g.tick(if i % 4 == 0 { Pad::A } else { 0 });
            }
            if !g.in_battle() && n > 0 {
                break;
            }
        }
    }
    scene("h_low", LOW, 10, 8, UP, &lit, 7);
    scene("h_kiln", KILN, 11, 6, UP, &lit, 7);
    scene("h_moss", MOSS, 14, 9, UP, &lit, 7);
    scene("h_wick", WICK, 12, 6, UP, &lit, 7);
    scene("i_reply", FARWICK, 15, 13, UP, &end, 7);
    if only.is_empty() || only == "j" {
        let mut g = at(FARWICK, 15, 13, UP, &lit, 7);
        tap(&mut g, Pad::START);
        for _ in 0..5 {
            tap(&mut g, Pad::DOWN);
        }
        tap(&mut g, Pad::A);
        tap(&mut g, Pad::A);
        run(&mut g, 0, 5);
        tap(&mut g, Pad::RIGHT);
        tap(&mut g, Pad::UP);
        shot(&g, "j_ledger");
    }
}
