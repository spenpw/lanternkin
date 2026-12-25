//! Draws Candlewood into shots/cw_*.ppm: the gate, every glade, every mood, and the other screens.
use lanternkin::{battle::*, engine::gfx::*, features::candlewood::*, game::*, world::maps::*};

fn run(g: &mut Game, b: u16, n: usize) {
    for _ in 0..n {
        g.tick(b);
    }
}

fn tap(g: &mut Game, b: u16) {
    run(g, b, 2);
    run(g, 0, 4);
}

fn shot(g: &Game, n: &str) {
    save_ppm(&g.cv, &format!("shots/cw_{n}.ppm"));
}

/// A game standing somewhere, with a line of Candlewood's own in its save.
fn go(m: usize, x: i32, y: i32, d: u8, wood: &str) -> Game {
    let mut h = Game::new(9, None);
    h.party = vec![Kin::new(10, 12), Kin::new(7, 14), Kin::new(18, 13)];
    for f in [F_START, F_BEACON, F_TOLD] {
        h.flags[f] = true;
    }
    h.coins = 900;
    let s = h
        .to_save()
        .lines()
        .map(|l| {
            if l.starts_with("pos") {
                format!("pos {m} {x} {y} {d}")
            } else if l.starts_with("candlewood") {
                wood.into()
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

fn visit(g: &Game) -> &Visit {
    match g.in_wood() {
        Some(Inside::Walk(v)) => v,
        _ => panic!("not in the wood: {}", g.debug()),
    }
}

fn enter(g: &mut Game) {
    for _ in 0..900 {
        if g.in_wood().is_some() {
            break;
        }
        tap(g, Pad::A);
    }
    run(g, 0, 60);
}

fn main() {
    let (kx, ky) = MAPS[CANDLEWOOD].find('K').unwrap();
    let g = go(WHISPER, 13, 3, UP, "candlewood 0 0 0 0 0");
    shot(&g, "whisper");
    let mut g = go(CANDLEWOOD, kx - 1, ky, RIGHT, "candlewood 0 0 0 0 0");
    shot(&g, "gate");
    tap(&mut g, Pad::A);
    run(&mut g, 0, 90);
    shot(&g, "keeper");
    enter(&mut g);
    shot(&g, "stump");
    // Each glade in turn, by way of a visit saved inside it.
    for at in 0..6 {
        let n = (2..200).find(|n| awake(7, n - 1).contains(&at)).unwrap();
        let mut g = go(
            CANDLEWOOD,
            kx - 1,
            ky,
            RIGHT,
            &format!("candlewood {n} 7 4095 0 0 {} {at} 0 0 1 1 1 0", 9000 - at * 1300),
        );
        enter(&mut g);
        run(&mut g, 0, 120);
        shot(&g, &format!("glade{at}"));
        if at == 0 {
            tap(&mut g, Pad::START);
            run(&mut g, 0, 9);
            shot(&g, "pause");
            tap(&mut g, Pad::B);
        }
        if at == 1 {
            tap(&mut g, Pad::A);
            run(&mut g, 0, 120);
            shot(&g, "shaded");
            tap(&mut g, Pad::A);
        }
        for _ in 0..3000 {
            if visit(&g).debug() == "meet" {
                break;
            }
            let b = visit(&g).coach();
            g.tick(b);
        }
        let mut seen: Vec<(Mood, bool)> = vec![];
        run(&mut g, 0, 30);
        for _ in 0..5000 {
            let v = visit(&g);
            if let Stage::Meet(m) = &v.stage {
                let k = (m.mood(v.shaded), v.shaded);
                if !seen.contains(&k) && v.veil.is_none() {
                    seen.push(k);
                    let n = format!("m{at}_{:?}{}", k.0, k.1 as u8);
                    run(&mut g, 0, 3);
                    shot(&g, &n);
                }
            }
            let v = visit(&g);
            if v.debug() == "friend" {
                run(&mut g, 0, 40);
                shot(&g, &format!("friend{at}"));
                break;
            }
            let b = v.coach();
            g.tick(b);
        }
    }

    // Somebody clumsy.
    for (n, b) in [("glare", Pad::RIGHT), ("afraid", Pad::RIGHT)] {
        let mut g = go(CANDLEWOOD, kx - 1, ky, RIGHT, "candlewood 1 7 4095 7 0 5000 0 0 0 1 0 2 0");
        enter(&mut g);
        for _ in 0..3000 {
            if !visit(&g).awake.contains(&0) || visit(&g).debug() == "meet" {
                break;
            }
            let b = visit(&g).coach();
            g.tick(b);
        }
        run(&mut g, 0, 30);
        for _ in 0..900 {
            let v = visit(&g);
            let Stage::Meet(m) = &v.stage else { break };
            if n == "glare" && m.mood(v.shaded) == Mood::Dazzled || m.mood(v.shaded) == Mood::Afraid {
                break;
            }
            g.tick(b);
        }
        run(&mut g, b, 4);
        shot(&g, n);
        for _ in 0..900 {
            if visit(&g).veil.is_some() {
                break;
            }
            g.tick(b);
        }
        run(&mut g, 0, 30);
        shot(&g, &format!("{n}_bolt"));
        run(&mut g, 0, 90);
        shot(&g, &format!("{n}_after"));
    }
    let (bx, by) = MAPS[CANDLEWOOD].find('B').unwrap();
    let mut g = go(CANDLEWOOD, bx - 1, by, RIGHT, "candlewood 9 7 2047 1365 1911");
    enter(&mut g);
    shot(&g, "book");
    for _ in 0..3 {
        tap(&mut g, Pad::RIGHT);
    }
    shot(&g, "book2");
    for _ in 0..2 {
        tap(&mut g, Pad::DOWN);
    }
    shot(&g, "book3");
}
