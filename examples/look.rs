//! One screen from any spot: look OUT.ppm MAP X Y [flag...]
#[path = "../tests/common/mod.rs"]
mod common;

use common::{moved, shown};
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
    let s = moved(&h.to_save(), n(2) as usize, n(3), n(4), 1);
    let g = shown(&s, 7, 200);
    save_ppm(&g.canvas, &a[1]);
}
