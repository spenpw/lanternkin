//! Draws scrolls, tutors and every page about teaching moves into shots/l_*.ppm.
use lanternkin::{battle::*, engine::gfx::save_ppm, features::lessons::*, game::*, world::maps::*};

fn run(g: &mut Game, b: u16, n: usize) {
    for _ in 0..n {
        g.tick(b);
    }
}

fn tap(g: &mut Game, b: u16) {
    run(g, b, 2);
    run(g, 0, 4);
}

fn taps(g: &mut Game, b: u16, n: usize) {
    for _ in 0..n {
        tap(g, b);
    }
}

fn shot(g: &Game, n: &str) {
    save_ppm(&g.cv, &format!("shots/l_{n}.ppm"));
}

fn go(m: usize, x: i32, y: i32, d: u8, have: usize) -> Game {
    let mut h = Game::new(9, None);
    h.party = vec![
        Kin::new(1, 24),
        Kin::new(2, 11),
        Kin::new(127, 30),
        Kin::new(142, 28),
        Kin::new(59, 16),
        Kin::new(36, 13),
    ];
    h.flags[..3].fill(true);
    for f in F_START..F_END {
        h.flags[f] = true;
    }
    (h.coins, h.mats) = (1240, [6, 3, 2, 1]);
    h.party[4].teach(92, Some(1));
    for i in 0..have {
        h.lessons[i * 7 % N] = true;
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
    let mut g = Game::new(77, Some(&s));
    run(&mut g, 0, 5);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 200);
    g
}

fn menu(g: &mut Game) {
    for _ in 0..400 {
        if g.debug().starts_with("menus 1") {
            break;
        }
        tap(g, Pad::A);
    }
    run(g, 0, 10);
}

fn main() {
    std::fs::create_dir_all("shots").unwrap();
    // Every scroll and tutor where it stands.
    for m in 0..MAPS.len() {
        for (i, (x, y, s)) in standing(m, &[false; N]).enumerate() {
            let d = [LEFT, RIGHT, DOWN, UP]
                .into_iter()
                .find(|&d| {
                    let (a, b) = (x + delta(d).0, y + delta(d).1);
                    !solid(MAPS[m].tile(a, b)) && MAPS[m].ent(a, b).is_none()
                })
                .unwrap();
            let g = go(m, x + delta(d).0, y + delta(d).1, d ^ 1, 0);
            shot(&g, &format!("{}_{m:02}_{i}", if let Spot::Tutor(_) = s { "at_tutor" } else { "at" }));
        }
    }
    let mut g = go(FERN, 13, 21, UP, 0);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 200);
    shot(&g, "get1");
    taps(&mut g, Pad::A, 2);
    run(&mut g, 0, 200);
    shot(&g, "get2");
    let mut g = go(MOSS, 13, 9, DOWN, 11);
    tap(&mut g, Pad::START);
    taps(&mut g, Pad::DOWN, 3);
    shot(&g, "main");
    tap(&mut g, Pad::A);
    tap(&mut g, Pad::DOWN);
    shot(&g, "book");
    taps(&mut g, Pad::DOWN, 13);
    shot(&g, "book_unknown");
    taps(&mut g, Pad::UP, 14);
    for i in 0..11 {
        tap(&mut g, Pad::A);
        shot(&g, &format!("who{i:02}"));
        if i == 0 {
            tap(&mut g, Pad::A);
            shot(&g, "slot");
            tap(&mut g, Pad::A);
            run(&mut g, 0, 200);
            shot(&g, "done");
            taps(&mut g, Pad::A, 3);
            run(&mut g, 0, 90);
        }
        tap(&mut g, Pad::B);
        tap(&mut g, Pad::DOWN);
    }
    let mut g = go(MOSS, 13, 9, DOWN, 11);
    tap(&mut g, Pad::START);
    taps(&mut g, Pad::A, 2);
    shot(&g, "act");
    taps(&mut g, Pad::DOWN, 3);
    tap(&mut g, Pad::A);
    shot(&g, "for_kin");
    for (t, tu) in TUTORS.iter().enumerate() {
        let mut g = go(tu.at.0, tu.at.1, tu.at.2 + 1, UP, 0);
        tap(&mut g, Pad::A);
        run(&mut g, 0, 240);
        if t == 0 {
            shot(&g, "tutor_talk");
        }
        menu(&mut g);
        shot(&g, &format!("tutor{t}"));
        if t == 0 {
            tap(&mut g, Pad::A);
            shot(&g, "tutor_who");
        }
    }
    for m in [HMOSS, HKILN, HLOW] {
        let mut g = go(m, 11, 4, UP, 0);
        menu(&mut g);
        taps(&mut g, Pad::DOWN, 7);
        shot(&g, &format!("shop{m}"));
    }
}
