//! Field skills in pictures, driven through the buttons: writes shots/k_*.ppm and prints who suits what.
use lanternkin::{battle::Kin, data::SPECIES, engine::gfx::save_ppm, features::skills::*, game::*, world::maps::*};

fn run(g: &mut Game, b: u16, n: usize) {
    for _ in 0..n {
        g.tick(b);
    }
}

fn tap(g: &mut Game, b: u16) {
    run(g, b, 2);
    run(g, 0, 4);
}

fn at(map: usize, x: i32, y: i32, d: u8, team: &[u16], flags: &[usize]) -> Game {
    let mut h = Game::new(9, None);
    h.party = team.iter().map(|&s| Kin::new(s, 30)).collect();
    for f in [F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2].iter().chain(flags) {
        h.flags[*f] = true;
    }
    h.been.iter_mut().for_each(|b| *b = true);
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
    for (k, s) in SKILLS.iter().enumerate() {
        let who: Vec<&str> = (0..SPECIES.len()).filter(|&i| suits(i, k)).map(|i| SPECIES[i].name).collect();
        println!("{} {}: {}\n", s.name, who.len(), who.join(" "));
    }
    println!(
        "None: {}",
        (0..SPECIES.len())
            .filter(|&i| skills_of(i).is_empty())
            .map(|i| SPECIES[i].name)
            .collect::<Vec<_>>()
            .join(" ")
    );
    let all: Vec<usize> = (0..N_SKILLS).map(|k| F_SKILL + k).collect();
    let shot = |g: &Game, n: &str| save_ppm(&g.cv, &format!("shots/k_{n}.ppm"));
    let mut g = at(MOSS, 4, 8, LEFT, &[5, 11], &[]);
    shot(&g, "teacher");
    tap(&mut g, Pad::A);
    run(&mut g, 0, 150);
    shot(&g, "lesson");
    let mut g = at(FERN, 14, 8, RIGHT, &[121, 11, 5], &all);
    shot(&g, "bramble");
    tap(&mut g, Pad::A);
    for _ in 0..4 {
        run(&mut g, 0, 120);
        if g.idle() {
            break;
        }
        tap(&mut g, Pad::A);
        run(&mut g, 0, 8);
        if g.debug().contains("dialog false") {
            break;
        }
    }
    shot(&g, "prune1");
    run(&mut g, 0, 14);
    shot(&g, "prune2");
    run(&mut g, 0, 200);
    shot(&g, "prune3");
    let g1 = at(CAVE, 12, 13, UP, &[66], &[]);
    shot(&g1, "crack");
    let g1 = at(CAVE, 18, 18, RIGHT, &[66], &[]);
    shot(&g1, "dark");
    let g1 = at(CAVE, 18, 18, RIGHT, &[100], &all);
    shot(&g1, "shine");
    let g1 = at(KILN, 22, 15, DOWN, &[66], &[]);
    shot(&g1, "kiln");
    for (n, team, d) in [
        ("otter", 150u16, RIGHT),
        ("fish", 143, LEFT),
        ("frog", 60, DOWN),
        ("serp", 11, RIGHT),
        ("log", 68, RIGHT),
        ("rillet", 10, UP),
        ("puddlet", 59, RIGHT),
        ("whale", 49, RIGHT),
        ("ram", 29, RIGHT),
    ] {
        let mut g = at(SHORE, 27, 15, d, &[team], &all);
        shot(&g, &format!("swim_{n}"));
        run(&mut g, [Pad::UP, Pad::DOWN, Pad::LEFT, Pad::RIGHT][d as usize], 4);
    }
    let g1 = at(SHORE, 26, 20, RIGHT, &[150], &all);
    shot(&g1, "rock");
    let g1 = at(SHORE, 30, 25, UP, &[150], &all);
    shot(&g1, "rock2");
    let g1 = at(DOWNS, 18, 4, UP, &[150], &all);
    shot(&g1, "pocket");
    let g1 = at(ASH, 25, 17, UP, &[150], &all);
    shot(&g1, "ash");
    let g1 = at(RIME, 31, 9, UP, &[150], &all);
    shot(&g1, "rime");
    for (n, m, x, y) in [
        ("whisper", WHISPER, 13, 11),
        ("gro", GROTTO, 20, 14),
        ("fell", FELL, 22, 18),
        ("night", NIGHT, 10, 10),
        ("star", STAR, 12, 12),
        ("found", FOUNDRY, 10, 10),
        ("vault", VAULT, 10, 10),
        ("cider", CIDER, 10, 10),
        ("low", LOW, 23, 13),
    ] {
        let g1 = at(m, x, y, LEFT, &[150], &all);
        shot(&g1, &format!("m_{n}"));
    }
    let mut g = at(FELL, 5, 17 - 2, RIGHT, &[5, 150, 58], &all);
    tap(&mut g, Pad::START);
    for _ in 0..5 {
        tap(&mut g, Pad::DOWN);
    }
    tap(&mut g, Pad::A);
    run(&mut g, 0, 10);
    tap(&mut g, Pad::LEFT);
    run(&mut g, 0, 20);
    shot(&g, "map");
    tap(&mut g, Pad::A);
    run(&mut g, 0, 90);
    shot(&g, "ask");
    tap(&mut g, Pad::A);
    for (i, n) in [30usize, 50, 60, 30].into_iter().enumerate() {
        run(&mut g, 0, n);
        shot(&g, &format!("fly{i}"));
    }
    run(&mut g, 0, 160);
    shot(&g, "landed");
    tap(&mut g, Pad::START);
    tap(&mut g, Pad::A);
    tap(&mut g, Pad::A);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 5);
    shot(&g, "info");
    for _ in 0..6 {
        tap(&mut g, Pad::DOWN);
    }
    shot(&g, "info2");
    tap(&mut g, Pad::LEFT);
    shot(&g, "info3");
}
