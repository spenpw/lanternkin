//! Pictures of the home trials: trials OUT.ppm MAP X Y DIR TICKS [f:flag ...] [i:keys...]. Keys: u d l r a s, w waits;
//! a capital walks a tile.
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
    let s = h
        .to_save()
        .lines()
        .map(|l| {
            if l.starts_with("pos") {
                format!("pos {} {} {} {}", n(2), n(3), n(4), n(5))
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
    for _ in 0..170 {
        g.tick(0)
    }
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
    save_ppm(&g.cv, &a[1]);
}
