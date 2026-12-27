//! What all of Solmark's places have in common. A map says what is special about it, and takes the rest from here.
use crate::engine::audio::Tune;
use crate::flags::solmark::COAST_LIT;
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
