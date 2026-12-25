//! The trials of the three beacon Wardens, and every keepsake with its journal page (docs/STORY.md section 5).
//! Flags 197 to 204 and 234 to 239. Markers on old maps: `e g i`. The save line is `keepsakes`. How to build it: see the top of mod.rs.
use super::{bare, Chunk};
use crate::audio::Tune;
use crate::maps::*;

/// What this chunk remembers between frames. Only what `save` writes out survives closing the game.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct State {}

pub static CHUNK: Chunk = Chunk {
    maps: &[
        bare("The Frogwalk", Biome::Meadow, Tune::Mossmere, F_BEACON),
        bare("The Long Kiln", Biome::Cave, Tune::Kilnrow, F_BEACON + 1),
        bare("The Rope Loft", Biome::Indoor, Tune::Saltspire, F_BEACON + 2),
    ],
    ..Chunk::PLAIN
};
