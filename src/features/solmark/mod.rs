//! Solmark, the second land: where its maps are, and what is different over there.
//!
//! Nobody walks to Solmark. A ship goes (`voyage`), and everything here follows from that: whoever is over there comes
//! home the same way, no kin can fly that far, and what lives there lives nowhere else. First comes its cold coast
//! (`coast`), which is dark until its light is found (`light`). Then the river country: the land on either side (`river`), a
//! town that moves (`raft`), and the hall of its Warden (`sluices`). Then the jungle: the ground (`jungle`), the town in the
//! trees (`treetop`), and the hall of its Warden (`ropewalk`). docs/SECOND_LAND.md has the plan for the rest.
//!
//! To add a region: give it a file like `coast.rs`, count its maps in `maps::in_solmark`, and put them on the third page of the map
//! screen (`worldmap::PLACES`).
mod art;
mod coast;
mod jungle;
mod jungle_art;
mod jungle_people;
mod light;
mod people;
mod places;
mod puzzles;
pub mod raft;
mod river;
mod river_art;
mod river_people;
mod ropewalk;
mod sluices;
mod treetop;
mod voyage;

use crate::game::Game;
use crate::kin::Kin;
use crate::story::{second_best, HOME_TOP};
use crate::world::maps::*;

pub use coast::FEATURE as COAST;
pub use jungle::FEATURE as JUNGLE;
pub use light::FEATURE as LIGHT;
pub use raft::FEATURE as RAFT;
pub use river::FEATURE as RIVER;
pub use ropewalk::FEATURE as ROPEWALK_HALL;
pub use sluices::FEATURE as SLUICE_HOUSE;
pub use treetop::FEATURE as TREETOP;
pub(crate) use voyage::moored;
pub use voyage::FEATURE as VOYAGE;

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
