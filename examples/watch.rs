//! The Long Watch in pictures: writes shots/w_*.ppm. With an argument, only the scenes whose name starts with it.
use lanternkin::{battle::Kin, engine::gfx::save_ppm, game::*, story::watch as w, world::maps::*};

fn run(g: &mut Game, b: u16, n: usize) {
    for _ in 0..n {
        g.tick(b);
    }
}

fn tap(g: &mut Game, b: u16) {
    run(g, b, 2);
    run(g, 0, 4);
}

fn at(map: usize, x: i32, y: i32, d: u8, flags: &[usize]) -> Game {
    let mut h = Game::new(9, None);
    h.party = [3, 11, 16, 1].iter().map(|s| Kin::new(*s, 48)).collect();
    for f in [F_START, 81, 82, 83, 84, 2, 5, 8, 20, 24, 26, 164, 165, 166, 167, 168, 196, 232]
        .iter()
        .chain(flags)
    {
        h.flags[*f] = true;
    }
    h.story.watch.used[0] = flags.contains(&246) as i32 * 2;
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
    run(&mut g, 0, 40);
    g
}

fn main() {
    let only = std::env::args().nth(1).unwrap_or_default();
    let shot = |g: &Game, n: &str| save_ppm(&g.cv, &format!("shots/w_{n}.ppm"));
    let scene = |n: &str, m, x, y, d, f: &[usize], wait| {
        if n.starts_with(&only) {
            let mut g = at(m, x, y, d, f);
            run(&mut g, 0, wait);
            shot(&g, n);
        }
    };
    scene("a_door", TALLOW, 6, 3, UP, &[], 160);
    {
        let mut g = at(TALLOW, 6, 3, UP, &[]);
        g.flags[232] = false;
        run(&mut g, 0, 160);
        if "a_shut".starts_with(&only) {
            shot(&g, "a_shut");
        }
    }
    scene("b_foot", LONGWATCH, 9, 43, UP, &[], 160);
    let up = [246, 242, 243, 244, 245];
    for (i, y) in [35, 26, 17, 8].into_iter().enumerate() {
        scene(&format!("c_{i}_before"), LONGWATCH, 9, y, UP, &up[..i + 1], 10);
        scene(&format!("c_{i}_after"), LONGWATCH, 11, y - 2, UP, &up[..i + 2], 160);
        scene(&format!("d_{i}_stairs"), LONGWATCH, 9, y - 6, UP, &up[..i + 2], 160);
    }
    scene("e_room", LAMPROOM, 9, 11, UP, &up, 160);
    if "f_nana".starts_with(&only) {
        let mut g = at(LAMPROOM, 9, 9, UP, &up);
        tap(&mut g, Pad::A);
        run(&mut g, 0, 200);
        shot(&g, "f_nana0");
        tap(&mut g, Pad::A);
        tap(&mut g, Pad::A);
        run(&mut g, 0, 60);
        shot(&g, "f_nana1");
    }
    if "g_tin".starts_with(&only) {
        let mut g = at(LAMPROOM, 9, 9, UP, &[247]);
        run(&mut g, 0, 300);
        shot(&g, "g_tin");
    }

    // Every battle, once both sides are out.
    for (i, (x, y, m)) in
        [(9, 32, LONGWATCH), (9, 23, LONGWATCH), (9, 14, LONGWATCH), (9, 5, LONGWATCH), (9, 9, LAMPROOM)]
            .into_iter()
            .enumerate()
    {
        let n = format!("h_battle{i}");
        if !n.starts_with(&only) {
            continue;
        }
        let mut g = at(m, x, y, UP, &up[..i.min(4) + 1]);
        for t in 0..9000 {
            if g.arena().is_some_and(|a| a.screen().0 == 1) {
                break;
            }
            g.tick(if t % 4 == 0 { Pad::A } else { 0 });
        }
        run(&mut g, 0, 30);
        shot(&g, &n);
        if i == 1 {
            tap(&mut g, Pad::RIGHT);
            tap(&mut g, Pad::RIGHT);
            tap(&mut g, Pad::A);
            shot(&g, "h_bag");
        }
    }
    if "k_morning".starts_with(&only) {
        let mut g = at(TALLOW, 6, 3, UP, &[247]);
        g.debug_event(Ev::Show(w::morning_for_pictures()));
        run(&mut g, 0, 33);
        let mut t = 0;
        for (i, n) in [20, 150, 280, 420, 560, 680, 780, 1000].into_iter().enumerate() {
            run(&mut g, 0, n - t);
            t = n;
            shot(&g, &format!("k_morning{i}"));
        }
    }
}
