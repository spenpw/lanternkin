//! What the game is made of, in tables: species, moves, items, favours and keepers. Rules that use them live elsewhere.
//!
//! Saves refer to nearly everything here by its row. New rows go at the end, and no row is ever removed.
use crate::prelude::*;

mod favours;
mod items;
mod keepers;
mod looks;
mod moves;
pub mod roster;
mod species;
mod traits;
mod types;
pub use {favours::*, items::*, keepers::*, looks::*, moves::*, species::*, traits::*, types::*};

/// A name with "a" or "an" in front.
pub fn a(name: &str) -> String {
    format!("{} {name}", if name.starts_with(['A', 'E', 'I', 'O', 'U']) { "an" } else { "a" })
}
