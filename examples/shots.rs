//! Drives the real game with button input and captures screens.
use lanternkin::{battle::Kin, engine::gfx::save_ppm, game::*, world::maps::*};

fn run(g: &mut Game, b: u16, n: usize) {
    for _ in 0..n {
        g.tick(b);
    }
}

fn tap(g: &mut Game, b: u16) {
    run(g, b, 2);
    run(g, 0, 4);
}

fn main() {
    let mut g = Game::new(5, None);
    let mut i = 0;
    let mut shot = |g: &Game| {
        save_ppm(&g.cv, &format!("shots/s{i:02}.ppm"));
        i += 1;
    };
    run(&mut g, 0, 90);
    shot(&g);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 120);
    shot(&g);
    for _ in 0..12 {
        tap(&mut g, Pad::A);
        run(&mut g, 0, 5);
    }
    run(&mut g, 0, 200);
    shot(&g);
    let go = |g: &mut Game, m: usize, x: i32, y: i32, d: u8, fl: &[usize]| {
        let mut h = Game::new(9, None);
        tap(&mut h, Pad::A);
        run(&mut h, 0, 40);
        for _ in 0..14 {
            tap(&mut h, Pad::A);
            run(&mut h, 0, 5);
        }
        h.party = vec![Kin::new(2, 9), Kin::new(10, 8), Kin::new(7, 14)];
        for f in fl {
            h.flags[*f] = true;
        }
        let s = h
            .to_save()
            .lines()
            .map(|l| {
                if l.starts_with("pos") {
                    format!("pos {m} {x} {y} {d}")
                } else {
                    l.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        *g = Game::new(77, Some(&s));
        run(g, 0, 5);
        tap(g, Pad::A);
        run(g, 0, 60);
    };
    go(&mut g, LODGE, 6, 4, UP, &[]);
    shot(&g);
    go(&mut g, FERN, 10, 14, UP, &[F_START]);
    run(&mut g, Pad::UP, 40);
    shot(&g);
    go(&mut g, MOSS, 13, 6, UP, &[F_START]);
    shot(&g);
    go(&mut g, MOSS, 13, 6, UP, &[F_START, F_BEACON, 2]);
    shot(&g);
    go(&mut g, CAVE, 6, 8, DOWN, &[F_START]);
    shot(&g);
    go(&mut g, KILN, 12, 9, DOWN, &[F_START, 82]);
    shot(&g);
    go(&mut g, SHORE, 14, 9, LEFT, &[F_START, 83]);
    shot(&g);
    go(&mut g, SALT, 14, 11, DOWN, &[F_START, 83]);
    shot(&g);
    go(&mut g, MARSH, 11, 12, UP, &[F_START]);
    shot(&g);
    go(&mut g, TALLOW, 7, 6, UP, &[F_START]);
    shot(&g);
    go(&mut g, HMOSS, 6, 4, UP, &[F_START]);
    shot(&g);
    tap(&mut g, Pad::START);
    shot(&g);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 5);
    shot(&g);
    tap(&mut g, Pad::A);
    tap(&mut g, Pad::A);
    shot(&g);
    // a wild battle
    go(&mut g, FERN, 17, 4, UP, &[F_START, 0, 1]);
    let mut n = 0;
    while !g.in_battle() && n < 9000 {
        let b = if n / 60 % 2 == 0 { Pad::LEFT } else { Pad::RIGHT };
        g.tick(b);
        n += 1;
    }
    run(&mut g, 0, 330);
    shot(&g);
    tap(&mut g, Pad::A);
    shot(&g);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 75);
    shot(&g);
}
