//! Portraits at battle size: closeup kin kin ... (six to a page), written to shots/close.ppm
use lanternkin::{engine::gfx::*, kin};

fn main() {
    let mut c = Canvas::new();
    c.clear(0x9cc49a);
    for (i, k) in std::env::args().skip(1).filter_map(|s| s.parse::<usize>().ok()).enumerate() {
        c.blit(&kin::art::finish(k, 104, false), 1 + (i % 3) as i32 * 106, 6 + (i / 3) as i32 * 112, false);
        c.blit(&kin::art::finish(k, 24, false), 82 + (i % 3) as i32 * 106, 94 + (i / 3) as i32 * 112, false);
    }
    save_ppm(&c, "shots/close.ppm");
}
