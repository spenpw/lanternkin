//! The menu's "What next?" line at a few points in the story: writes shots/g_*.ppm.
use lanternkin::{battle::Kin, engine::gfx::save_ppm, game::*, world::maps::*};

fn main() {
    for (i, flags) in [
        &[F_START][..],
        &[F_START, 197],
        &[F_START, 2, F_BEACON],
        &[F_START, 2, 5, F_BEACON, F_BEACON + 1, F_BEACON + 2, 8, F_END],
    ]
    .iter()
    .enumerate()
    {
        let mut h = Game::new(3, None);
        h.party = vec![Kin::new(0, 9)];
        for f in *flags {
            h.flags[*f] = true;
        }
        let mut g = Game::new(3, Some(&format!("{}\ncorrie 1\n", h.to_save())));
        for b in [0, 0, Pad::A] {
            g.tick(b);
        }
        for _ in 0..200 {
            g.tick(0);
        }
        g.tick(Pad::START);
        g.tick(0);
        save_ppm(&g.canvas, &format!("shots/g_{i}.ppm"));
    }
}
