//! The Long Watch: five masters between dusk and sunrise (docs/STORY.md section 7).
//! Flags 242 to 247. Markers on old maps: `*`, `'` and the backtick. The save line is `climb`. How to build it: see the top of mod.rs.
use super::{bare, Chunk};
use crate::audio::Tune;
use crate::maps::*;

/// What this chunk remembers between frames. Only what `save` writes out survives closing the game.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct State {}

pub static CHUNK: Chunk = Chunk {
    maps: &[
        bare("The Long Watch", Biome::Tower, Tune::Tallow, F_ALWAYS),
        bare("The Lamp Room", Biome::Tower, Tune::Dawn, F_ALWAYS),
    ],
    ..Chunk::PLAIN
};
