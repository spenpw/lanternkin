//! Frame cost by scene, in milliseconds.
use lanternkin::{battle::Kin, game::*, world::maps::*};
use std::time::Instant;

fn main() {
    for (n, m, x, y, fl) in [
        ("town", MOSS, 13, 6, true),
        ("town muted", MOSS, 13, 6, false),
        ("cave", CAVE, 6, 8, true),
        ("marsh fog", MARSH, 11, 12, false),
        ("shore", SHORE, 14, 6, true),
        ("light beams", GALLERY, 7, 9, true),
    ] {
        let mut h = Game::new(9, None);
        h.party = vec![Kin::new(2, 9)];
        h.flags[F_START] = true;
        for i in 0..3 {
            h.flags[F_BEACON + i] = fl;
            h.flags[lanternkin::features::puzzle::F_GALLERY + i] = fl;
        }
        let s = h
            .to_save()
            .lines()
            .map(|l| if l.starts_with("pos") { format!("pos {m} {x} {y} 1") } else { l.into() })
            .collect::<Vec<_>>()
            .join("\n");
        let mut g = Game::new(7, Some(&s));
        for _ in 0..6 {
            g.tick(0);
        }
        g.tick(Pad::A);
        let (mut worst, mut sum) = (0f64, 0f64);
        for i in 0..260 {
            let t = Instant::now();
            g.tick(0);
            let d = t.elapsed().as_secs_f64() * 1e3;
            if i < 60 {
                worst = worst.max(d)
            } else {
                sum += d
            }
        }
        println!("{n:<11} {:.2} ms/frame, map load {worst:.1} ms", sum / 200.0);
    }

    // Candlewood: a walk through the glades, then a meeting.
    let mut h = Game::new(9, None);
    h.party = vec![Kin::new(2, 9)];
    h.flags[F_START] = true;
    let (x, y) = MAPS[CANDLEWOOD].find('K').unwrap();
    let s = h
        .to_save()
        .lines()
        .map(|l| {
            if l.starts_with("pos") {
                format!("pos {CANDLEWOOD} {} {y} 3", x - 1)
            } else if l.starts_with("candlewood") {
                "candlewood 1 7 0 0 0 9000 0 0 0 1 1 1 0".into()
            } else {
                l.into()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let mut g = Game::new(7, Some(&s));
    let mut cost: Vec<(&str, f64, f64, i32)> = vec![];
    for i in 0..4000 {
        let (n, b) = match g.in_wood() {
            Some(lanternkin::features::candlewood::Inside::Walk(v)) => (v.debug(), v.coach()),
            _ => ("gate", if i % 6 < 3 { Pad::A } else { 0 }),
        };
        let t = Instant::now();
        g.tick(b);
        let d = t.elapsed().as_secs_f64() * 1e3;
        match cost.iter_mut().find(|c| c.0 == n) {
            Some(c) => {
                c.1 += d;
                c.2 = c.2.max(d);
                c.3 += 1;
            }
            None => cost.push((n, d, d, 1)),
        }
    }
    for (n, sum, worst, k) in cost {
        println!("wood {n:<6} {:.2} ms/frame, worst {worst:.1} ms", sum / k as f64);
    }
}
