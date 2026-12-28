//! What all of Solmark's places have in common. A map says what is special about it, and takes the rest from here.
use crate::engine::audio::Tune;
use crate::flags::{river::RIVER_LIT, solmark::COAST_LIT};
use crate::world::maps::*;

/// A room that people live in.
pub(super) const ROOM: Map = Map {
    name: "",
    biome: Biome::Indoor,
    tune: Tune::Town,
    roof: 0,
    lit_by: F_ALWAYS,
    dark: false,
    wild: &[],
    lvls: (0, 0),
    rows: &[],
    entities: &[],
};

/// Somewhere on the cold coast, under its missing light.
pub(super) const COAST: Map = Map { biome: Biome::Strand, tune: Tune::Strand, lit_by: COAST_LIT, ..ROOM };

/// Somewhere in the river country, where the reeds are the colour of straw until its light is back.
pub(super) const RIVER: Map = Map { biome: Biome::River, tune: Tune::Sedge, lit_by: RIVER_LIT, ..ROOM };
