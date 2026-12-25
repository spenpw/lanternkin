//! The last four legends, and Stillwick (docs/STORY.md section 6).
//! Flags 96 to 99, already in use, and 241. Markers on old maps: `+ - / ;`. How to build it: see the top of mod.rs.
use super::{bare, Chunk};
use crate::audio::Tune;
use crate::maps::*;

/// What this chunk remembers between frames. Only what `save` writes out survives closing the game.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct State {}

/// Their journal pages: see the top of legends_a.rs.
pub static LEGENDS: &[super::legends_a::Legend] = &[];
/// What the hint stone (`legends_a::STONE`) says in each of these lairs.
pub fn stone(_map: usize) -> &'static str { "The letters have worn away." }

pub static CHUNK: Chunk = Chunk {
    maps: &[
        bare("Breath Rock", Biome::Flats, Tune::Flats, F_ALWAYS),
        bare("The Mountain's Temper", Biome::Ash, Tune::Ash, F_ALWAYS),
        bare("Eleven Minutes Past", Biome::Foundry, Tune::Foundry, F_ALWAYS),
        bare("The First Star", Biome::Star, Tune::Star, F_ALWAYS),
    ],
    ..Chunk::PLAIN
};
