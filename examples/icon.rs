//! Writes the app icon as raw RGBA: icon.rs SIZE PATH [round]. See packaging/icons.py.
use lanternkin::kin_art;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n = a[1].parse::<i32>().unwrap();
    let round = a.get(3).is_some();
    let s = kin_art::render(2, 46);
    let at = |x: f32, y: f32| -> Option<u32> {
        let (dx, dy) = (x - 64.0, y - 64.0);
        if round {
            let (cx, cy) = ((dx.abs() - 38.0).max(0.0), (dy.abs() - 38.0).max(0.0));
            if cx * cx + cy * cy > 26.0 * 26.0 {
                return None;
            }
        }
        let (sx, sy) = ((x - 18.0).floor() as i32, (y - 18.0).floor() as i32);
        if (0..92).contains(&sx) && (0..92).contains(&sy) {
            let p = s.px[(sy * 92 + sx) as usize];
            if p != 0 {
                return Some(p & 0xffffff);
            }
        }
        let r = (dx * dx + dy * dy).sqrt();
        Some(if r < 36.0 {
            0xffd27a
        } else if r < 50.0 {
            0xd98a5a
        } else if r < 64.0 {
            0x7a4a78
        } else {
            0x2a2350
        })
    };
    // Each pixel averages an 8 by 8 grid, so every size comes out even.
    const K: i32 = 8;
    let mut v = Vec::with_capacity((n * n * 4) as usize);
    for y in 0..n {
        for x in 0..n {
            let (mut sum, mut hit) = ([0u32; 3], 0);
            for j in 0..K {
                for i in 0..K {
                    let f = |p: i32, q: i32| (p as f32 + (q as f32 + 0.5) / K as f32) * 128.0 / n as f32;
                    if let Some(c) = at(f(x, i), f(y, j)) {
                        hit += 1;
                        for (k, t) in sum.iter_mut().enumerate() {
                            *t += c >> (16 - 8 * k) & 255;
                        }
                    }
                }
            }
            for t in sum {
                v.push((t / hit.max(1)) as u8);
            }
            v.push((hit * 255 / (K * K) as u32) as u8);
        }
    }
    std::fs::write(&a[2], v).unwrap();
}
