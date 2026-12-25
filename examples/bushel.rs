//! The Bushel's hideouts, scenes and journal page in pictures: writes shots/b_*.ppm.
use lanternkin::{battle::Kin, engine::gfx::save_ppm, game::*, story::bushel as b, world::maps::*};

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
    h.party = vec![Kin::new(3, 36), Kin::new(11, 30)];
    for f in [F_START, F_BEACON].iter().chain(flags) {
        h.flags[*f] = true;
    }
    h.story.bushel.done = done;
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

fn shot(g: &Game, n: &str) {
    save_ppm(&g.cv, &format!("shots/b_{n}.ppm"));
}

fn main() {
    let lit = [82, 83, 84, 8, 2, 5];
    let all: Vec<usize> = lit.into_iter().chain([213, 214, 215, 225, 216, 217, 226]).collect();
    let end: Vec<usize> = all.iter().copied().chain([218, 219, 220, 221, 227, 228, 33]).collect();
    let scene = |n: &str, m, x, y, d, f: &[usize], done| {
        let g = at(m, x, y, d, f, done);
        shot(&g, n);
    };
    scene("wilf", WHISPER, 12, 14, UP, &[], 0);
    scene("pond", WHISPER, 13, 13, UP, &[213], 0);
    scene("moss_dim", MOSS, 13, 8, UP, &[213], 0);
    let mut g = at(MOSS, 16, 8, UP, &[213, 225], 0);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 45);
    shot(&g, "moss_wash");
    for _ in 0..40 {
        tap(&mut g, Pad::A);
    }
    run(&mut g, 0, 300);
    shot(&g, "moss_home");
    scene("kiln_chalk", KILN, 7, 2, UP, &[82], 0);
    scene("kiln_door", KILN, 7, 2, UP, &[82, 213], 0);
    scene("coop_in", COOPERAGE, 10, 16, UP, &[213], 0);
    scene("coop_hall", COOPERAGE, 7, 9, UP, &[213], 0);
    let mut g = at(COOPERAGE, 15, 7, RIGHT, &[213, 214, 215], 0);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 10);
    shot(&g, "coop_carry");
    for (i, n) in [1u8, 2, 3].into_iter().enumerate() {
        let s = &mut g.story.bushel.scale;
        s.arms = None;
        for t in &mut s.stands {
            if *t == Some(n) {
                *t = None;
            }
        }
        s.pan.push(n);
        run(&mut g, 0, 90);
        shot(&g, &format!("coop_pan{i}"));
    }
    let mut g = at(COOPERAGE, 10, 9, UP, &[213, 214, 215], 0);
    g.story.bushel.open = true;
    run(&mut g, 0, 80);
    shot(&g, "coop_open");
    scene("coop_west", COOPERAGE, 5, 14, LEFT, &[213, 214, 215], 0);
    scene("coop_east", COOPERAGE, 17, 15, LEFT, &[213, 214, 215], 0);
    let mut g = at(COOPERAGE, 10, 4, DOWN, &[213, 214, 215], 0);
    run(&mut g, 0, 30);
    shot(&g, "coop_tibb");
    scene("coop_after", COOPERAGE, 10, 5, DOWN, &[213, 214, 215, 225], 0);
    scene("shore", SHORE, 27, 2, UP, &[82, 225], 0);
    scene("cell_in", CELLAR, 10, 26, UP, &[82, 213, 225], 0);
    scene("cell_rock", CELLAR, 10, 23, UP, &[82, 213, 225], 0);
    scene("cell_mid", CELLAR, 10, 20, UP, &[82, 213, 225, 216, 217], 0);
    let mut g = at(CELLAR, 10, 14, UP, &[82, 213, 225, 216, 217], 0);
    shot(&g, "cell_beam");
    for (i, k) in [0, 1, 3, 4].into_iter().enumerate() {
        g.story.bushel.turned ^= 1 << k;
        run(&mut g, 0, 5);
        shot(&g, &format!("cell_beam{i}"));
    }
    g.story.bushel.open = true;
    run(&mut g, 0, 40);
    shot(&g, "cell_beam9");
    scene("cell_top", CELLAR, 12, 2, DOWN, &[82, 213, 225, 216, 217], 0);
    scene("cell_done", CELLAR, 11, 3, LEFT, &all, 0);
    scene("kiln_back", KILN, 12, 6, UP, &all, 1);
    let mut g = at(SALT, 14, 12, RIGHT, &all, 1);
    shot(&g, "ada");
    tap(&mut g, Pad::A);
    run(&mut g, 0, 170);
    shot(&g, "ada_talk");
    scene("low", LOW, 10, 9, UP, &all, 1);
    scene("rime", RIME, 24, 16, DOWN, &all, 1);
    scene("cider", CIDER, 13, 10, RIGHT, &all, 1);
    scene("cider_after", CIDER, 16, 10, UP, &end, 1);
    scene("foundry", FOUNDRY, 14, 10, UP, &all, 1);
    let mut g = at(FOUNDRY, 16, 9, UP, &end, 1);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 200);
    shot(&g, "foundry_talk");
    scene("ash", ASH, 21, 21, UP, &all, 1);
    let mut g = at(WICK, 6, 9, DOWN, &all, 1);
    tap(&mut g, Pad::START);
    for _ in 0..5 {
        tap(&mut g, Pad::DOWN);
    }
    tap(&mut g, Pad::A);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 5);
    shot(&g, "page0");
    for _ in 0..6 {
        tap(&mut g, Pad::DOWN);
    }
    shot(&g, "page1");
    for _ in 0..3 {
        tap(&mut g, Pad::DOWN);
    }
    shot(&g, "page2");
    println!("{:?}", b::beam(0));
}
