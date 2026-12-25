//! The first four legends and the journal's legend pages (docs/STORY.md section 6).
//! Flags 92 to 95, already in use. Markers on old maps: `v y z`. The guardians' old spots are cleared with `Patch::Drop`. How to build it: see the top of mod.rs.
use super::{bare, Chunk};
use crate::audio::Tune;
use crate::maps::*;

/// What this chunk remembers between frames. Only what `save` writes out survives closing the game.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct State {}

pub static CHUNK: Chunk = Chunk {
    maps: &[
        bare("The Frostlight Shelf", Biome::Snow, Tune::Fell, F_ALWAYS),
        bare("The Lamp Below", Biome::Cave, Tune::Vault, F_ALWAYS),
        bare("First Winter's Bed", Biome::Snow, Tune::Rime, F_ALWAYS),
        bare("The Walking Wood", Biome::Forest, Tune::Whisper, F_ALWAYS),
    ],
    ..Chunk::PLAIN
};
