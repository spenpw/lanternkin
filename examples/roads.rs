//! Skills in the main story, in pictures: the three Wardens' scenes and what stands across the road after each. Writes
//! shots/r_*.ppm.
use lanternkin::flags;
use lanternkin::{battle::Kin, engine::gfx::save_ppm, features::skills::*, game::*, world::maps::*};

fn run(g: &mut Game, b: u16, n: usize) {
    for _ in 0..n {
        g.tick(b);
    }
}

fn tap(g: &mut Game, b: u16) {
    run(g, b, 2);
    run(g, 0, 4);
}

fn at((map, x, y, d): (usize, i32, i32, u8), team: &[u16], flags: &[usize], taught: usize) -> Game {
    let mut h = Game::new(9, None);
    h.party = team.iter().map(|&s| Kin::new(s, 70)).collect();
    for f in [F_START].iter().chain(flags) {
        h.flags[*f] = true;
    }
    for n in 0..taught {
        h.cleared[flags::nooks::skills::TAUGHT + n] = true;
        for (k, _) in SKILLS.iter().enumerate().filter(|k| taught_by(k.0) == n) {
            h.flags[F_SKILL + k] = true;
        }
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

fn shot(g: &Game, n: &str) {
    save_ppm(&g.cv, &format!("shots/r_{n}.ppm"));
}

fn main() {
    let (moss, kiln, salt) = (F_BEACON, F_BEACON + 1, F_BEACON + 2);
    for (name, n, p, flags) in [
        ("brindle", 0, (MOSS, 13, 5, UP), vec![]),
        ("sable", 1, (KILN, 20, 4, UP), vec![moss]),
        ("marlo", 2, (SALT, 21, 11, DOWN), vec![moss, kiln]),
    ] {
        let mut g = at(p, &[5, 19, 11], &flags, n);
        run(&mut g, [Pad::UP, Pad::DOWN][p.3 as usize], 30);
        let (mut said, mut demo) = (0, 0);
        for _ in 0..60_000 {
            if g.in_battle() || !g.flags[F_BEACON + n] {
                let b = if g.ticks % 4 < 2 { Pad::A } else { 0 };
                g.tick(b);
                continue;
            }
            if g.idle() {
                break;
            }
            // Read a page slowly, take its picture, and go on.
            if g.debug().contains("dialog true") {
                run(&mut g, 0, 170);
                shot(&g, &format!("{name}_say{said}"));
                said += 1;
                run(&mut g, Pad::A, 1);
                g.tick(0);
                continue;
            }
            g.tick(0);
            if let Some(f) = g.demo() {
                if [12, 34, 52].contains(&f) {
                    shot(&g, &format!("{name}_show{demo}"));
                    demo += 1;
                }
            }
        }
        println!("{name}: {said} pages, {demo} pictures, {:?}", (0..N_SKILLS).map(|k| g.knows(k)).collect::<Vec<_>>());
    }
    let talk = |n: &str, mut g: Game| {
        shot(&g, n);
        tap(&mut g, Pad::A);
        run(&mut g, 0, 200);
        shot(&g, &format!("{n}_ask"));
        g
    };
    talk("moss_before", at((MOSS, 22, 9, RIGHT), &[4], &[], 0));
    let mut g = talk("moss_after", at((MOSS, 22, 9, RIGHT), &[6], &[moss], 1));
    tap(&mut g, Pad::A);
    run(&mut g, 0, 200);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 28);
    shot(&g, "moss_burst");
    run(&mut g, 0, 200);
    shot(&g, "moss_clear");
    talk("moss_none", at((MOSS, 22, 9, RIGHT), &[4], &[moss], 1));
    talk("moss_spare", at((MOSS, 4, 8, LEFT), &[4], &[moss], 1));
    talk("dark", at((CAVE, 8, 3, RIGHT), &[4], &[moss], 1));
    talk("dark_near", at((CAVE, 9, 3, RIGHT), &[12], &[moss], 1));
    talk("kiln_before", at((KILN, 11, 15, DOWN), &[4], &[moss], 1));
    let mut g = talk("kiln_after", at((KILN, 11, 15, DOWN), &[19], &[moss, kiln], 2));
    tap(&mut g, Pad::A);
    run(&mut g, 0, 200);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 28);
    shot(&g, "kiln_burst");
    run(&mut g, 0, 200);
    shot(&g, "kiln_clear");
    let mut g = talk("gap", at((MARSH, 11, 11, UP), &[10], &[moss, kiln, salt, F_GAP], 3));
    tap(&mut g, Pad::A);
    run(&mut g, 0, 200);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 60);
    shot(&g, "gap_swim");
    let mut g = talk("winch", at((MARSH, 12, 8, RIGHT), &[10], &[moss, kiln, salt, F_GAP], 3));
    for _ in 0..4 {
        tap(&mut g, Pad::A);
        run(&mut g, 0, 200);
    }
    shot(&g, "mended");
    let mut g = at((KILN, 11, 9, DOWN), &[5], &[moss, kiln], 2);
    g.fly_to(WICK);
    for i in 0..9 {
        run(&mut g, 0, 260);
        shot(&g, &format!("nana{i}"));
        tap(&mut g, Pad::A);
    }
}
