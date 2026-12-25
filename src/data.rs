//! The core's data, with everyone the full story adds.
pub use lanternkin_core::data::*;

/// A keeper's number is also the flag that says they are beaten. Below 40 they are listed in the core; the rest belong
/// to the new story, in the files under src/story/.
pub fn keeper(k: usize) -> Option<&'static Keeper> { KEEPERS.get(k).or_else(|| crate::story::duel(k).map(|d| &d.who)) }
