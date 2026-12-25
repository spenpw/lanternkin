//! The bicycle in pictures, driven through the buttons: writes shots/b_*.ppm.
use lanternkin::{battle::Kin, engine::gfx::save_ppm, features::bicycle::*, game::*, world::maps::*};

fn run(g: &mut Game, b: u16, n: usize) {
    for _ in 0..n {
        g.tick(b);
    }
}

fn tap(g: &mut Game, b: u16) {
    run(g, b, 2);
    run(g, 0, 4);
}

fn at(map: usize, x: i32, y: i32, d: u8, lead: u8, flags: &[usize]) -> Game {
    let mut h = Game::new(9, None);
    h.party = vec![Kin::new(lead as _, 30)];
    for f in (0..34).chain([F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2, F_RUN]).chain(flags.iter().copied()) {
        h.flags[f] = true;
    }
    let s = h
        .to_save()
        .lines()
        .map(|l| if l.starts_with("pos") { format!("pos {map} {x} {y} {d}") } else { l.into() })
        .collect::<Vec<_>>()
        .join("\n");
    let mut g = Game::new(7, Some(&s));
    run(&mut g, 0, 5);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 190);
    g
}

fn main() {
    let shot = |g: &Game, n: &str| save_ppm(&g.cv, &format!("shots/b_{n}.ppm"));
    let own = [F_BIKE];
    let mut g = at(MOSS, 17, 8, RIGHT, 0, &[]);
    shot(&g, "hesper");
    run(&mut g, Pad::RIGHT, 14);
    run(&mut g, 0, 30);
    shot(&g, "hail");
    run(&mut g, 0, 160);
    shot(&g, "offer");
    while !g.flags[F_BIKE] {
        tap(&mut g, Pad::A);
    }
    run(&mut g, 0, 150);
    shot(&g, "own");
    let still = |lead: u8, n: &str| {
        for (d, w) in [(UP, "u"), (DOWN, "d"), (LEFT, "l"), (RIGHT, "r")] {
            let mut g = at(WICK, 6, 8, d, lead, &own);
            tap(&mut g, Pad::B);
            run(&mut g, 0, 90);
            shot(&g, &format!("{n}_{w}"));
        }
    };
    still(0, "still");
    still(48, "big");
    let mut g = at(WICK, 6, 8, RIGHT, 2, &own);
    run(&mut g, 0, 80);
    shot(&g, "hint");
    for (i, n) in [1usize, 2, 3, 4].into_iter().enumerate() {
        let mut g = at(SHORE, 7, 6, RIGHT, 10, &own);
        tap(&mut g, Pad::B);
        run(&mut g, Pad::RIGHT, 20 * n + i);
        shot(&g, &format!("shore{i}"));
    }
    let mut g = at(RIME, 20, 2, DOWN, 28, &own);
    tap(&mut g, Pad::B);
    run(&mut g, Pad::DOWN, 45);
    shot(&g, "rime");
    let mut g = at(DOWNS, 28, 13, LEFT, 28, &own);
    shot(&g, "down0");
    tap(&mut g, Pad::B);
    run(&mut g, Pad::LEFT, 55);
    shot(&g, "down");
    let mut g = at(FERN, 10, 24, UP, 4, &own);
    tap(&mut g, Pad::B);
    run(&mut g, Pad::UP, 34);
    shot(&g, "fern");
    let mut g = at(CAVE, 3, 13, RIGHT, 4, &own);
    shot(&g, "cave0");
    tap(&mut g, Pad::B);
    run(&mut g, Pad::RIGHT, 5);
    shot(&g, "cave1");
    let mut g = at(CAVE, 5, 3, RIGHT, 4, &own);
    tap(&mut g, Pad::B);
    run(&mut g, Pad::RIGHT, 38);
    shot(&g, "cave2");
    let mut g = at(KILN, 11, 12, LEFT, 4, &own);
    shot(&g, "barm");
    tap(&mut g, Pad::A);
    run(&mut g, 0, 200);
    for _ in 0..40 {
        if g.wheels.errand.is_some() {
            break;
        }
        tap(&mut g, Pad::A);
        run(&mut g, 0, 6);
    }
    tap(&mut g, Pad::B);
    run(&mut g, Pad::UP, 30);
    run(&mut g, Pad::LEFT, 20);
    shot(&g, "buns");
    let mut g = at(WICK, 11, 6, UP, 4, &[]);
    shot(&g, "tansy");
    let mut g = at(WICK, 11, 6, UP, 4, &own);
    tap(&mut g, Pad::B);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 10);
    shot(&g, "bell");
    tap(&mut g, Pad::START);
    for _ in 0..8 {
        tap(&mut g, Pad::DOWN);
    }
    tap(&mut g, Pad::A);
    for _ in 0..4 {
        tap(&mut g, Pad::DOWN);
    }
    shot(&g, "options");
    let mut g = at(HMOSS, 6, 5, UP, 4, &own);
    tap(&mut g, Pad::B);
    run(&mut g, 0, 10);
    shot(&g, "indoors");
}
