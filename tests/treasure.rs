//! Following a treasure map, through the buttons.
mod common;

use common::{boot, moved, tap};
use lanternkin::{battle::Kin, game::*, world::maps::*};

#[test]
fn a_whole_map_leads_to_a_chest_that_is_dug_up_once() {
    let mut g = Game::new(4, None);
    g.party = vec![Kin::new(10, 12)];
    g.flags[F_START] = true;
    g.been.fill(true);
    let save = moved(&g.to_save(), WICK, 14, 10, DOWN);
    for dug in 0..12 {
        let mut g = boot(&format!("{save}treasure {dug} 0 3\n"), 5, 200);
        let (map, x, y) = g.treasure.cross().expect("a cross");
        assert!(!g.blocked(map, x, y));
        // Whatever lies beyond the cross, standing on it and pressing A is enough.
        g = boot(&moved(&g.to_save(), map, x, y, (dug % 4) as u8), 6, 200);
        assert_eq!((g.map, g.x, g.y), (map, x, y));
        let (coins, things) = (g.coins, g.bag.iter().sum::<i32>() + g.charms.iter().sum::<i32>());
        for _ in 0..200 {
            tap(&mut g, Pad::A);
            if g.idle() && g.treasure.dug() > dug {
                break;
            }
        }
        assert!(g.idle(), "{}", g.debug());
        assert_eq!((g.treasure.dug(), g.treasure.cross()), (dug + 1, None));
        assert!(g.coins >= coins + 300);
        assert!(g.bag.iter().sum::<i32>() + g.charms.iter().sum::<i32>() > things);
    }
}
