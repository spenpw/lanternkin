//! Frame cost by scene, in milliseconds.
use lanternkin::{battle::Kin, game::*, maps::*};
use std::time::Instant;
fn main() {
    for (n, m, x, y, fl) in [("town", MOSS, 13, 6, true), ("town muted", MOSS, 13, 6, false), ("cave", CAVE, 6, 8, true), ("marsh fog", MARSH, 11, 12, false), ("shore", SHORE, 14, 6, true), ("light beams", GALLERY, 7, 9, true)] {
        let mut h = Game::new(9, None);
        h.party = vec![Kin::new(2, 9)];
        h.flags[F_START] = true;
        for i in 0..3 { h.flags[F_BEACON + i] = fl; h.flags[lanternkin::puzzle::F_GALLERY + i] = fl; }
        let s = h.to_save().lines().map(|l| if l.starts_with("pos") { format!("pos {m} {x} {y} 1") } else { l.into() }).collect::<Vec<_>>().join("\n");
        let mut g = Game::new(7, Some(&s));
        for _ in 0..6 { g.tick(0); }
        g.tick(Pad::A);
        let (mut worst, mut sum) = (0f64, 0f64);
        for i in 0..260 { let t = Instant::now(); g.tick(0); let d = t.elapsed().as_secs_f64() * 1e3; if i < 60 { worst = worst.max(d) } else { sum += d } }
        println!("{n:<11} {:.2} ms/frame, map load {worst:.1} ms", sum / 200.0);
    }
}
