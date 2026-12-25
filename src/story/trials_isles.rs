//! The trials of the three isle Wardens (docs/STORY.md section 5). Their keepsakes belong to trials_home.rs.
//! Flags 205 to 212. Markers on old maps: `j l m`. How to build it: see the top of mod.rs.
use super::{bare, Chunk};
use crate::audio::Tune;
use crate::maps::*;

/// What this chunk remembers between frames. Only what `save` writes out survives closing the game.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct State {}

pub static CHUNK: Chunk = Chunk {
    maps: &[
        bare("The Quiet Hall", Biome::Snow, Tune::Rime, F_ALWAYS),
        bare("The Rod Yard", Biome::Flats, Tune::Flats, F_ALWAYS),
        bare("The Sleeping Stair", Biome::Ash, Tune::Ash, F_ALWAYS),
    ],
    ..Chunk::PLAIN
};
