//! How long each kin takes to paint at battle and icon size.
use lanternkin::{data, kin_art};
use std::time::Instant;
fn main() {
    for size in [96, 26] {
        let mut t: Vec<(f64, usize)> = (0..data::SPECIES.len())
            .map(|k| {
                let s = Instant::now();
                let _ = kin_art::render(k, size);
                (s.elapsed().as_secs_f64() * 1e3, k)
            })
            .collect();
        t.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!(
            "size {size}: mean {:.1} ms, slowest {:.1?}",
            t.iter().map(|v| v.0).sum::<f64>() / t.len() as f64,
            &t[..4]
        );
    }
}
