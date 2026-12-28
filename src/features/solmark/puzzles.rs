//! What Solmark's puzzle halls have in common: their gates and their mirrors. Each hall gives them letters of its own.
use crate::features::puzzle::Piece::*;
use crate::world::maps::Entity::{self, Piece};

/// Gates that levers flip, by mark: those that start shut, and those that start open.
pub(super) const SHUT: [Entity; 3] = [Piece(Gate(1, false)), Piece(Gate(2, false)), Piece(Gate(3, false))];
pub(super) const OPEN: [Entity; 3] = [Piece(Gate(1, true)), Piece(Gate(2, true)), Piece(Gate(3, true))];

/// Every kind of mirror. The first two start out leaning like a slash, and the first and third must end up so.
pub(super) const MIRRORS: [Entity; 4] = [
    Piece(Mirror(true, true)),
    Piece(Mirror(true, false)),
    Piece(Mirror(false, true)),
    Piece(Mirror(false, false)),
];
