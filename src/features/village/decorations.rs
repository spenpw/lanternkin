//! What the beacons bring to a village: flags, market carts, and the page that lists a cart's goods.
use super::*;
use crate::flags::quay::QUAY_LIT;
use crate::world::maps::QUAY;

// ---------------------------------------------------------------------------- what beacons bring to a village
/// Strings of flags and lamps: map, left post, row, tiles across, and the flag that puts them up.
pub const BUNTING: &[(usize, i32, i32, i32, usize)] = &[
    (WICK, 9, 9, 3, F_BEACON),
    (WICK, 9, 12, 3, F_BEACON + 2),
    (MOSS, 11, 7, 3, F_BEACON),
    (MOSS, 11, 12, 3, F_BEACON),
    (KILN, 10, 11, 3, F_BEACON + 1),
    (KILN, 10, 15, 3, F_BEACON + 1),
    (SALT, 10, 4, 3, F_BEACON + 2),
    (SALT, 10, 7, 3, F_BEACON + 2),
    (LOW, 11, 5, 3, F_ALWAYS),
    (LOW, 11, 13, 3, F_END),
    (QUAY, 15, 16, 3, QUAY_LIT),
    (QUAY, 15, 23, 3, QUAY_LIT),
    (QUAY, 33, 12, 3, QUAY_LIT),
    (QUAY, 33, 19, 3, QUAY_LIT),
];

/// Hung between two posts, `n` tiles apart. Drawn with the origin at the left post's tile.
pub fn bunting(c: &mut Canvas, n: i32, t: i32) {
    let w = n * 32;
    for x in [14, w + 14] {
        c.fine(x - 1, -46, 6, 74, INK);
        c.fine(x, -46, 4, 73, 0x9a6a48);
        c.fine(x, -46, 1, 73, 0xc89468);
        c.fine(x - 2, -50, 8, 6, 0xffc14d);
    }
    for i in 0..=w {
        let k = i as f32 / w as f32;
        c.fine(16 + i, -42 + (k * (1.0 - k) * 56.0) as i32, 1, 2, INK);
    }
    for i in 0..n * 2 {
        let k = (i as f32 + 0.5) / (n * 2) as f32;
        let (x, y) = (16 + (k * w as f32) as i32, -40 + (k * (1.0 - k) * 56.0) as i32);
        let sway = ((t + i * 23) as f32 * 0.05).sin() * 1.6;
        if i % 3 == 1 {
            c.ellipse(x / 2, y / 2 + 5, 8, 8, 0xffe08a, 0.25);
            c.rounded(x - 5, y, 10, 13, 4, INK);
            c.rounded(x - 3, y + 2, 6, 9, 3, 0xffe890);
            continue;
        }
        let col = [0xe8584f, 0x6fc4d8, 0xffc14d, 0x8fd078][i as usize % 4];
        for q in 0..13 {
            let h = 7 - q * 7 / 13;
            let sx = (sway * q as f32 / 6.0) as i32;
            c.fine(x - h - 1 + sx, y + q, h * 2 + 2, 1, INK);
            if q < 12 && h > 0 {
                c.fine(x - h + sx, y + q, h * 2, 1, if q < 3 { ramp(col, 3) } else { col });
            }
        }
    }
}

/// A market cart three tiles wide with someone behind it. Origin at the left tile.
pub fn stall(c: &mut Canvas, who: &Sprite, i: usize, t: i32) {
    let col = [0x4f9a68, 0xd98a3f, 0x4a7fc0, 0x9a70c0][i % 4];
    c.ellipse(24, 14, 25, 4, INK, 0.28);
    for x in [2, 88] {
        c.fine(x, -44, 6, 72, INK);
        c.fine(x + 1, -44, 4, 71, 0x8a5a40);
    }
    c.fine(6, -30, 84, 30, mix(0x5a3a48, INK, 0.3));
    c.blit(who, 12, -13, false);
    c.fine(0, 4, 96, 25, INK);
    c.fine(2, 6, 92, 21, 0xa0683f);
    for x in 0..8 {
        c.fine(2 + x * 12, 6, 1, 21, 0x7a4e36);
    }
    c.fine(-2, 0, 100, 7, INK);
    c.fine(0, 1, 96, 5, 0xd8a870);
    c.fine(0, 1, 96, 1, 0xf4d0a0);
    // Wares along the counter.
    for (k, (x, col)) in [(8, 0xe8584f), (17, 0x8fd078), (26, 0xffc14d), (66, 0x6fc4d8), (76, 0xf08fb0), (85, 0xc9b8ff)]
        .into_iter()
        .enumerate()
    {
        let h = 7 + k as i32 % 2 * 3;
        c.rounded(x - 5, 2 - h, 10, h + 1, 4, INK);
        c.rounded(x - 4, 3 - h, 8, h - 1, 3, col);
        c.fine(x - 2, 4 - h, 2, 2, 0xffffff);
    }
    for x in [20, 78] {
        c.rounded(x - 14, 12, 26, 18, 3, INK);
        c.rounded(x - 12, 14, 22, 14, 2, 0xc89c5a);
        c.fine(x - 12, 20, 22, 1, 0x8a5a40);
    }
    for y in 0..18 {
        for s in 0..8 {
            let (x, hem) = (-6 + s * 13 + (18 - y) / 6, 14 + if (y + s) % 2 == 0 { 0 } else { 2 });
            if y <= hem + 2 {
                c.fine(
                    x,
                    -58 + y,
                    14,
                    1,
                    if y == 0 || y == 17 {
                        INK
                    } else if s % 2 == 0 {
                        if y < 4 {
                            ramp(col, 3)
                        } else {
                            col
                        }
                    } else if y < 4 {
                        0xffffff
                    } else {
                        0xf0e4d0
                    },
                );
            }
        }
    }
    let g = 0.24 + 0.05 * (t as f32 * 0.07).sin();
    c.ellipse(24, -17, 9, 8, 0xffe08a, g);
    c.rounded(43, -40, 11, 13, 4, INK);
    c.rounded(45, -38, 7, 9, 3, 0xfff0b0);
}

/// The market page.
pub fn draw_market(c: &mut Canvas, goods: &[Lot], cur: usize, coins: i32) {
    page(c, "Market cart");
    c.text_right(308, 8, &format!("$ {coins}"), AMBER);
    c.panel(8, 24, 304, 118);
    for (i, l) in goods.iter().enumerate() {
        let y = 34 + i as i32 * 21;
        if i == cur {
            c.select(12, y - 5, 296, 20);
        }
        c.text(22, y, &l.good.name(), if l.left > 0 { CREAM } else { 0x7a6f98 });
        c.text_right(214, y, &if l.left > 0 { format!("{} left", l.left) } else { "Sold out".into() }, DIM);
        c.text_right(
            298,
            y,
            &format!("$ {}", l.price),
            if l.left == 0 {
                0x7a6f98
            } else if coins >= l.price {
                AMBER
            } else {
                RED
            },
        );
    }
    c.panel(8, 146, 304, 68);
    for (j, s) in wrap(&goods[cur].good.desc(), 280).iter().take(3).enumerate() {
        c.text(18, 156 + j as i32 * 15, s, CREAM);
    }
    c.text(12, 222, "A: buy one   B: done   New goods as you travel", DIM);
}
