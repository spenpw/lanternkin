//! Contact sheets of every creature: sheet [first] [count] [gilded]
use lanternkin::{data, engine::gfx::*, kin};

fn main() {
    let a: Vec<usize> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect();
    let (from, n, gild) = (a.first().copied().unwrap_or(0), a.get(1).copied().unwrap_or(12), a.get(2) == Some(&1));
    let mut c = Canvas::new();
    for page in 0..n.div_ceil(12) {
        c.clear(0x7fae8a);
        for i in 0..12 {
            let k = from + page * 12 + i;
            if k >= data::SPECIES.len() || k >= from + n {
                break;
            }
            let (x, y) = ((i % 4) as i32 * 80, (i / 4) as i32 * 80);
            c.blit(&kin::art::finish(k, 72, gild), x + 4, y, false);
            c.text(x + 2, y + 70, &format!("{k} {}", data::SPECIES[k].name), CREAM);
        }
        save_ppm(&c, &format!("shots/sheet_{:03}.ppm", from + page * 12));
    }
}
