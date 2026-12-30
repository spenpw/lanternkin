//! What to do next: one line in the menu for anyone who has been away, or never quite caught where the road goes.
//! It follows from the flags alone. A new chapter adds its own line to `next_step`, and the tests read every one of
//! them.
use crate::data::KEEPERS;
use crate::features::skills::{F_GAP, ROADS, SKILLS};
use crate::features::solmark::caravan::caravan_today;
use crate::flags::{desert::*, jungle::*, quay::QUAY_LIT, river::*, solmark::*};
use crate::game::Game;
use crate::story::{self, bushel, keeper};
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

/// What there is to do across the sea, for whoever is there just now.
fn in_solmark_now(g: &Game) -> Option<String> {
    if !g.flags[ACROSS] {
        return None;
    }
    let done = |flag: usize| g.flags[flag];
    let step = match () {
        _ if !done(LANDED) => "Go ashore, and see what kind of land this is.",
        _ if !done(BILL) => "Find out where Dimhaven's lamps went. The Reeve ought to know.",
        _ if !done(COAST_LIT) && !g.been[LAMPWALK] => "Ask Gaffer Tine in Dimhaven what isn't on the bill.",
        _ if !done(WALK + 4) => "Follow the Lamplighters' Walk, under Tine's house.",
        _ if !done(COAST_LIT) => "Gaffer Tine waits at the end of the Walk. See if he'll be Warden.",
        _ if !g.been[SEDGEWAYS] => "The river lock is open at last. Take the road north.",
        _ if !g.been[RAFTERING] => "The river road is flooded. Look for the town that floats.",
        _ if !g.been[WATERSTAIR] => "Ask Bess Quant to take the town up to the Water Stair.",
        _ if !done(LOG) => "A grey barge lies at the Water Stair. Read its log.",
        _ if !done(RIVER_LIT) => "Hester Locke is at the top of the Sluice House.",
        _ if !g.been[TANGLE] => "The jungle road is open, behind the Water Stair. Go north.",
        _ if !g.been[OVERLEAF] => "Cross the Tangle by the Long Sway, and climb to Overleaf.",
        _ if !done(CONTRACT) => "Overleaf's contract hangs in the Rope Office. Read both sides.",
        _ if !(KNOTS..KNOTS + 3).all(done) => "Look for grey thread in the three great knots of the jungle.",
        _ if !done(JUNGLE_LIT) => "Tell the Warden in the Ropewalk, in the Blooms, what you found.",
        _ => return in_the_great_desert(g),
    };
    Some(step.into())
}

/// The same in the great desert, from the road out of the jungle to the end of the line.
fn in_the_great_desert(g: &Game) -> Option<String> {
    let done = |flag: usize| g.flags[flag];
    Some(match () {
        _ if !g.been[SANDS] => "The dune has gone. Take the road out of the top of the Blooms.".into(),
        _ if !g.been[NOONING] => "Follow the brass posts over the Long Sands, north to Nooning.".into(),
        _ if !done(CISTERN) && !g.been[EVERNOON] => {
            "Ida's well has a bottom. There's a roof in the bed of the Dry Reach.".into()
        }
        _ if !done(CISTERN) => "See what hangs behind the last lamp in Evernoon. Sleep opens doors.".into(),
        _ if !done(WELL_LIT) => "Tell Ida Welling, in Nooning's Well House, where the river went.".into(),
        _ if !done(INVITED) => "Tarrant the cook has something for you, at Nooning's hearth.".into(),
        _ if !done(ASKED) => format!("Take the invitation to Mabel Tarry: {}.", caravan_today(g)),
        _ if !done(SANDS_LIT) => "Mabel Tarry waits in the Halfway House, up the Red Stairs.".into(),
        _ => "The train to the canyon isn't running yet. See the desert, or sail home.".into(),
    })
}

/// The first name of a keeper, without their trade.
fn short(number: usize) -> &'static str {
    keeper(number).map_or("", |keeper| keeper.name.rsplit(' ').next().unwrap_or(keeper.name))
}

/// What to do next in the story, for the main menu.
pub fn next_step(g: &Game) -> String {
    let done = |flag: usize| g.flags[flag];
    if !done(F_START) {
        return "Nana Tallow is waiting in the lodge with the red roof.".into();
    }
    for (beacon, (warden, town, place)) in BEACONS.iter().enumerate() {
        if done(F_BEACON + beacon) {
            continue;
        }
        // Something may still lie across the road from the last beacon.
        if beacon > 0 {
            let on_the_way = &ROADS[..[0, 2, 3][beacon]];
            if let Some(road) = on_the_way.iter().find(|road| !g.cleared[road.nook]) {
                return format!(
                    "Ask a kin to {} the way out of {}.",
                    SKILLS[road.skill].name.to_lowercase(),
                    MAPS[road.map].name
                );
            }
        }
        let tapers = story::tapers(*warden);
        let left: Vec<&str> = tapers.iter().filter(|taper| !done(**taper)).map(|taper| short(*taper)).collect();
        return match left.as_slice() {
            [] => format!("Face {} in {town}.", KEEPERS[*warden].name),
            all if all.len() == tapers.len() => {
                format!("Win a taper from each apprentice {place} in {town}.")
            }
            [one] => format!("One taper to go: {one}, {place}."),
            some => format!("Tapers to win: {}, {place}.", some.join(" and ")),
        };
    }
    if done(F_GAP) {
        return "Swim the gap in the causeway north of Saltspire.".into();
    }
    if !done(F_END) {
        return "Climb the old Tallow Light, at the end of the causeway.".into();
    }
    if let Some(step) = in_solmark_now(g) {
        return step;
    }
    match ISLES.iter().find(|(warden, _)| !done(*warden)) {
        Some((warden, isle)) => format!("Take the ferry from Saltspire. {} waits at {isle}.", KEEPERS[*warden].name),
        None if !done(FARWICK_LIT) => bushel::lead(g).into(),
        None if !done(WATCH_WON) => "Climb the Tallow Light again, by the new stairs, and keep the Long Watch.".into(),
        None if !done(REPLY) => "Take Nana's letter to Ada, under the lamp in Farwick.".into(),
        None if done(QUAY_LIT) && !done(CAST_OFF) => {
            "The Second Candle is ready to sail, at the far pier in Lanternquay.".into()
        }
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
        for f in [QUAY_LIT, ACROSS, LANDED, BILL] {
            g.flags[f] = true;
            look(&g);
        }
        g.been[LAMPWALK] = true;
        look(&g);
        for f in [WALK + 4, COAST_LIT] {
            g.flags[f] = true;
            look(&g);
        }
        for map in [SEDGEWAYS, RAFTERING, WATERSTAIR] {
            g.been[map] = true;
            look(&g);
        }
        for f in [LOG, RIVER_LIT] {
            g.flags[f] = true;
            look(&g);
        }
        for map in [TANGLE, OVERLEAF] {
            g.been[map] = true;
            look(&g);
        }
        g.flags[CONTRACT] = true;
        look(&g);
        g.flags[KNOTS..KNOTS + 3].fill(true);
        look(&g);
        g.flags[JUNGLE_LIT] = true;
        look(&g);
        for map in [SANDS, NOONING, EVERNOON] {
            g.been[map] = true;
            look(&g);
        }
        for f in [CISTERN, WELL_LIT, INVITED] {
            g.flags[f] = true;
            look(&g);
        }
        for stop in 1..4 {
            g.flags[CAMPS + stop - 1] = false;
            g.flags[CAMPS + stop] = true;
            look(&g);
        }
        for f in [ASKED, SANDS_LIT] {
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
