//! Draws the title screen at each point of the story into shots/title_*.ppm.
use lanternkin::{
    battle::Kin,
    engine::gfx::save_ppm,
    features::wardrobe::pieces::Outfit,
    game::*,
    world::maps::{F_BEACON, F_END, F_START},
};

fn main() {
    let watch_won = 247;
    let stages: [(&str, &[usize]); 5] = [
        ("new", &[]),
        ("start", &[F_START]),
        ("two", &[F_START, F_BEACON, F_BEACON + 1]),
        ("end", &[F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2, F_END]),
        ("watch", &[F_START, F_BEACON, F_BEACON + 1, F_BEACON + 2, F_END, watch_won]),
    ];
    for (i, (name, flags)) in stages.into_iter().enumerate() {
        let mut g = Game::new(9, None);
        flags.iter().for_each(|flag| g.flags[*flag] = true);
        g.party = [10, 7, 18, 35, 100, 143].iter().take(1 + i).map(|kind| Kin::new(*kind, 12)).collect();
        if i == 4 {
            g.party.push(Kin::new(143, 30));
            g.dress(Outfit([3, 2, 1, 4, 2, 10, 0, 4]));
        }
        let save = g.to_save();
        let mut g = Game::new(9, (i > 0).then_some(save.as_str()));
        for _ in 0..150 {
            g.tick(0);
        }
        save_ppm(&g.canvas, &format!("shots/title_{name}.ppm"));
    }
}
