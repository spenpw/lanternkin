//! The map screen at several points in the story: chart OUT_DIR
use lanternkin::{battle::Kin, engine::gfx::*, game::*, world::maps::*};

fn run(g: &mut Game, b: u16, n: usize) {
    for _ in 0..n {
        g.tick(b);
    }
}

fn tap(g: &mut Game, b: u16) {
    run(g, b, 2);
    run(g, 0, 10);
}

fn main() {
    let dir = std::env::args().nth(1).expect("output directory");
    std::fs::create_dir_all(&dir).unwrap();
    let on = |f: &[usize]| f.to_vec();
    // The save holds no list of places visited, so this also shows how an old save is filled in.
    let open = |m: usize, x: i32, y: i32, flags: Vec<usize>| {
        let mut h = Game::new(9, None);
        h.party = vec![Kin::new(3, 30)];
        for f in flags {
            h.flags[f] = true;
        }
        for q in [0, 1, 4] {
            h.quests[q] = (1, 0);
        }
        if m == LODGE {
            h.quests = Default::default();
        }
        let s = h
            .to_save()
            .lines()
            .filter(|l| !l.starts_with("been"))
            .map(|l| if l.starts_with("pos") { format!("pos {m} {x} {y} 1") } else { l.into() })
            .collect::<Vec<_>>()
            .join("\n");
        let mut g = Game::new(7, Some(&s));
        g.drawing = false;
        run(&mut g, 0, 5);
        tap(&mut g, Pad::A);
        run(&mut g, 0, 200);
        tap(&mut g, Pad::START);
        for _ in 0..6 {
            tap(&mut g, Pad::DOWN);
        }
        tap(&mut g, Pad::A);
        run(&mut g, 0, 40);
        g.drawing = true;
        g.tick(0);
        g
    };
    let shot = |g: &Game, n: &str| save_ppm(&g.cv, &format!("{dir}/{n}.ppm"));
    let every: Vec<usize> = (0..34).chain(40..90).chain(92..150).collect();
    shot(&open(LODGE, 6, 4, on(&[F_START])), "c0_start");
    shot(&open(HMOSS, 6, 4, on(&[F_START, 0, 1])), "c1_hearth");
    let mut g = open(KILN, 12, 9, on(&[F_START, F_BEACON, 0, 1, 2, 10, 17]));
    shot(&g, "c2_kiln");
    tap(&mut g, Pad::DOWN);
    shot(&g, "c3_unexplored");
    let mut g = open(SALT, 14, 11, on(&[F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2, 10, 12, 14, 16, 17]));
    shot(&g, "c4_salt");
    run(&mut g, Pad::DOWN, 2);
    run(&mut g, 0, 9);
    shot(&g, "c5_turning");
    run(&mut g, 0, 40);
    shot(&g, "c6_sea");
    let mut g = open(CIDER, 12, 13, every.clone());
    shot(&g, "c7_isles");
    tap(&mut g, Pad::DOWN);
    tap(&mut g, Pad::DOWN);
    run(&mut g, 0, 40);
    shot(&g, "c8_done");
}
