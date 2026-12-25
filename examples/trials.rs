//! Pictures of the home trials: trials OUT.ppm MAP X Y DIR TICKS [f:flag ...] [i:keys...]. Keys: u d l r a s, w waits;
//! a capital walks a tile.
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
    for f in a[7..].iter().filter_map(|s| s.strip_prefix("f:")) {
        h.flags[f.parse::<usize>().unwrap()] = true;
    }
    let s = moved(&h.to_save(), n(2) as usize, n(3), n(4), n(5) as u8);
    let mut g = shown(&s, 7, 170);
    for k in a[7..].iter().filter_map(|s| s.strip_prefix("i:")).flat_map(|s| s.chars()) {
        let b = match k.to_ascii_lowercase() {
            'u' => 1,
            'd' => 2,
            'l' => 4,
            'r' => 8,
            'a' => 16,
            'b' => 32,
            's' => 64,
            _ => 0,
        };
        if k.is_ascii_uppercase() {
            let p = (g.x, g.y);
            for _ in 0..40 {
                g.tick(b);
                if (g.x, g.y) != p {
                    break;
                }
            }
            for _ in 0..16 {
                g.tick(0);
            }
        } else if b == 0 {
            for _ in 0..60 {
                g.tick(0);
            }
        } else {
            for _ in 0..2 {
                g.tick(b);
            }
            for _ in 0..5 {
                g.tick(0);
            }
        }
    }
    for _ in 0..n(6) {
        g.tick(0)
    }
    save_ppm(&g.canvas, &a[1]);
}
