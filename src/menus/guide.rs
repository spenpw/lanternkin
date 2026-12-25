//! What to do next: one line in the menu for anyone who has been away, or never quite caught where the road goes.
//! It follows from the flags alone. A new chapter adds its own line to `next_step`, and the tests read every one of
//! them.
use crate::data::{keeper, KEEPERS};
use crate::features::skills::{F_GAP, ROADS, SKILLS};
use crate::game::Game;
use crate::story::{self, bushel};
use crate::world::maps::*;

/// Farwick has its lamp back, and the Bushel's story is over.
const FARWICK_LIT: usize = 232;
/// The Long Watch has been won, and Ada has had her answer.
const WATCH_WON: usize = 247;
const REPLY: usize = 233;
/// How wide the line may be in the menu.
pub const WIDTH: i32 = 190;

/// Each beacon: its Warden, their village, and how to find the apprentices.
const BEACONS: [(usize, &str, &str); 3] = [
    (2, "Mossmere", "at the Frogwalk, west of the lake"),
    (5, "Kilnrow", "in the Long Kiln, by the bakery"),
    (8, "Saltspire", "in the Rope Loft, up the east path"),
];

/// The Wardens of the isles, for when the story has gone out to sea.
const ISLES: [(usize, &str); 3] = [(20, "Rimeholm"), (24, "Thunder Flats"), (26, "Ashfall Crater")];
/// The first name of a keeper, without their trade.
fn short(k: usize) -> &'static str {
    keeper(k).map_or("", |k| k.name.rsplit(' ').next().unwrap_or(k.name))
}

pub fn next_step(g: &Game) -> String {
    let f = |i: usize| g.flags[i];
    if !f(F_START) {
        return "Nana Tallow is waiting in the lodge with the red roof.".into();
    }
    for (n, (warden, town, place)) in BEACONS.iter().enumerate() {
        if f(F_BEACON + n) {
            continue;
        }
        // Something may still lie across the road from the last beacon.
        if n > 0 {
            if let Some(r) = ROADS.iter().find(|r| !g.cleared[r.nook] && r.nook - ROADS[0].nook < [0, 2, 3][n]) {
                return format!(
                    "Ask a kin to {} the way out of {}.",
                    SKILLS[r.skill].name.to_lowercase(),
                    MAPS[r.map].name
                );
            }
        }
        let left: Vec<&str> = story::tapers(*warden).iter().filter(|t| !f(**t)).map(|t| short(*t)).collect();
        return match left.as_slice() {
            [] => format!("Face {} in {town}.", KEEPERS[*warden].name),
            all if all.len() == story::tapers(*warden).len() => {
                format!("Win a taper from each apprentice {place} in {town}.")
            }
            [one] => format!("One taper to go: {one}, {place}."),
            some => format!("Tapers to win: {}, {place}.", some.join(" and ")),
        };
    }
    if f(F_GAP) {
        return "Swim the gap in the causeway north of Saltspire.".into();
    }
    if !f(F_END) {
        return "Climb the old Tallow Light, at the end of the causeway.".into();
    }
    match ISLES.iter().find(|i| !f(i.0)) {
        Some((k, isle)) => format!("Take the ferry from Saltspire. {} waits at {isle}.", KEEPERS[*k].name),
        None if !f(FARWICK_LIT) => bushel::lead(g).into(),
        None if !f(WATCH_WON) => "Climb the Tallow Light again, by the new stairs, and keep the Long Watch.".into(),
        None if !f(REPLY) => "Take Nana's letter to Ada, under the lamp in Farwick.".into(),
        None => "Fill your journal, and see what the isles still hide.".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::gfx::{has_glyph, wrap};

    #[test]
    fn there_is_always_a_next_step_and_it_fits_the_menu() {
        let mut g = Game::new(1, None);
        let mut said: Vec<String> = vec![];
        let mut look = |g: &Game| {
            let s = next_step(g);
            assert!(s.chars().all(has_glyph) && wrap(&s, WIDTH).len() <= 2, "{s}");
            if said.last() != Some(&s) {
                assert!(!said.contains(&s), "said twice: {s}");
                said.push(s);
            }
        };
        look(&g);
        g.flags[F_START] = true;
        look(&g);
        for (n, b) in BEACONS.iter().enumerate() {
            for t in story::tapers(b.0) {
                g.flags[*t] = true;
                look(&g);
            }
            g.flags[b.0] = true;
            g.flags[F_BEACON + n] = true;
            g.flags[F_GAP] = n == 2;
            look(&g);
            for r in ROADS
                .iter()
                .filter(|r| [r.nook == ROADS[0].nook || r.nook == ROADS[1].nook, r.nook == ROADS[2].nook, false][n])
            {
                g.cleared[r.nook] = true;
                look(&g);
            }
        }
        g.flags[F_GAP] = false;
        look(&g);
        g.flags[F_END] = true;
        look(&g);
        for i in ISLES {
            g.flags[i.0] = true;
            look(&g);
        }
        for f in [FARWICK_LIT, WATCH_WON, REPLY] {
            g.flags[f] = true;
            look(&g);
        }
        assert!(said.len() > 20, "{said:#?}");
    }

    #[test]
    fn every_lead_on_the_bushel_fits_too() {
        let mut g = Game::new(1, None);
        for f in 190..FARWICK_LIT {
            assert!(wrap(bushel::lead(&g), WIDTH).len() <= 2, "{}", bushel::lead(&g));
            g.flags[f] = true;
        }
    }
}
