//! Farwick, the Granary, Ada Farthing and Wickerlorn (docs/STORY.md sections 1, 3 and 6).
//! Flags 222 to 224, 229 to 233 and 240. Markers on old maps: `< > ?`. How to build it: see the top of mod.rs.
use super::{bare, Chunk};
use crate::audio::Tune;
use crate::maps::*;

/// What this chunk remembers between frames. Only what `save` writes out survives closing the game.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct State {}

pub static CHUNK: Chunk = Chunk {
    maps: &[
        bare("Farwick", Biome::Star, Tune::Night, 232),
        bare("The Granary", Biome::Indoor, Tune::Hush, F_ALWAYS),
    ],
    ..Chunk::PLAIN
};
