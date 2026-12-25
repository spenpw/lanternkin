//! One screen from any spot: look OUT.ppm MAP X Y [flag...]
use lanternkin::{battle::*, engine::gfx::*, game::*, world::maps::*};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n = |i: usize| a[i].parse::<i32>().unwrap();
    let mut h = Game::new(9, None);
    h.party = vec![Kin::new(100, 30)];
    h.flags[F_START] = true;
    for f in &a[5..] {
        h.flags[f.parse::<usize>().unwrap()] = true;
    }
    let s = h
        .to_save()
        .lines()
        .map(|l| {
            if l.starts_with("pos") {
                format!("pos {} {} {} 1", n(2), n(3), n(4))
            } else {
                l.into()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let mut g = Game::new(7, Some(&s));
    for _ in 0..5 {
        g.tick(0)
    }
    g.tick(16);
    for _ in 0..200 {
        g.tick(0)
    }
    save_ppm(&g.cv, &a[1]);
}
