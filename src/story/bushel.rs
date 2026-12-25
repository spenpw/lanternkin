//! The Bushel, first half: Wilf, the Cooperage, the Salt Cellar, and their people on the isles (docs/STORY.md section 3).
//! Flags 213 to 221 and 225 to 228. Markers on old maps: `( ) [ ] { }`. How to build it: see the top of mod.rs.
use super::{bare, Chunk};
use crate::audio::Tune;
use crate::maps::*;

/// What this chunk remembers between frames. Only what `save` writes out survives closing the game.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct State {}

pub static CHUNK: Chunk = Chunk {
    maps: &[
        bare("The Cooperage", Biome::Indoor, Tune::Kilnrow, F_ALWAYS),
        bare("The Salt Cellar", Biome::Cave, Tune::Cave, F_ALWAYS),
    ],
    ..Chunk::PLAIN
};
