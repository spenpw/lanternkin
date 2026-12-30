//! Solmark, the second land: where its maps are, and what is different over there.
//!
//! Nobody walks to Solmark. A ship goes (`voyage`), and everything here follows from that: whoever is over there comes
//! home the same way, no kin can fly that far, and what lives there lives nowhere else. First comes its cold coast
//! (`coast`), which is dark until its light is found (`light`). Then the river country: the land on either side (`river`), a
//! town that moves (`raft`), and the hall of its Warden (`sluices`). Then the jungle: the ground (`jungle`), the town in the
//! trees (`treetop`), and the hall of its Warden (`ropewalk`). Then the great desert: its road and river bed (`desert`), the town
//! in the middle (`nooning`), the way up out of it (`red_stairs`), a city underneath (`evernoon`), the halls of its two
//! Wardens (`wellhouse`, `halfway`), what the sun does there (`hours`), and a `caravan`. docs/SECOND_LAND.md has the plan for
//! the rest.
//!
//! To add a region: give it a file like `coast.rs`, count its maps in `maps::in_solmark`, and put them on the third page of the map
//! screen (`worldmap::PLACES`).
mod art;
pub(crate) mod caravan;
mod coast;
mod desert;
mod desert_art;
mod desert_people;
mod evernoon;
mod evernoon_art;
mod halfway;
mod hours;
mod jungle;
mod jungle_art;
mod jungle_people;
mod light;
mod nooning;
mod nooning_people;
mod people;
mod places;
mod puzzles;
pub mod raft;
mod red_stairs;
mod river;
mod river_art;
mod river_people;
mod ropewalk;
mod sluices;
mod treetop;
mod voyage;
mod wellhouse;

use crate::game::Game;
use crate::kin::Kin;
use crate::story::{second_best, HOME_TOP};
use crate::world::maps::*;

pub use caravan::FEATURE as CARAVAN;
pub use coast::FEATURE as COAST;
pub use desert::FEATURE as DESERT;
pub use evernoon::FEATURE as EVERNOON_CITY;
pub use halfway::FEATURE as HALFWAY_HOUSE;
pub use hours::FEATURE as HOURS;
pub use jungle::FEATURE as JUNGLE;
pub use light::FEATURE as LIGHT;
pub use nooning::FEATURE as NOONING_TOWN;
pub use raft::FEATURE as RAFT;
pub use red_stairs::FEATURE as RED_STAIRS;
pub use river::FEATURE as RIVER;
pub use ropewalk::FEATURE as ROPEWALK_HALL;
pub use sluices::FEATURE as SLUICE_HOUSE;
pub use treetop::FEATURE as TREETOP;
pub(crate) use voyage::moored;
pub use voyage::FEATURE as VOYAGE;
pub use wellhouse::FEATURE as WELL_HOUSE;

/// What the great desert remembers besides flags.
#[derive(Default)]
pub struct Desert {
    hours: hours::Hours,
    /// Which end each rope of the Well House is at, one bit for each.
    buckets: u32,
    /// Footprints in the yard of the Halfway House that the player is in. Not saved.
    tracks: Vec<(i32, i32)>,
    /// Whether it was day when the doors of Evernoon last moved. Not saved.
    doors: Option<bool>,
}

/// How many levels the wild kin of Solmark have gained on what their map says: one for each that the player's
/// second-strongest kin is past the end of Tarnholm's story. At home nothing ever changes.
pub(crate) fn further_on(g: &Game) -> u8 {
    if !in_solmark(g.map) {
        return 0;
    }
    second_best(g.party.iter().map(|kin| kin.level)).unwrap_or(HOME_TOP).saturating_sub(HOME_TOP)
}

/// Whoever steps out of the grass over here keeps up with the player.
fn wild(g: &mut Game, kin: Kin) -> Kin {
    match further_on(g) {
        0 => kin,
        more => Kin::wild(kin.kind, kin.level + more, &mut g.rng),
    }
}
