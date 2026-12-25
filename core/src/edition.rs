//! What sets the editions of the game apart. The rules are the same in all of them; an edition says who and what is in it.
use crate::battle::Trick;
use crate::data::{Keeper, KEEPERS};

pub struct Edition {
    pub name: &'static str,
    /// Who a keeper's number belongs to.
    pub keeper: fn(usize) -> Option<&'static Keeper>,
    /// House rules for the battle about this flag.
    pub trick: fn(usize) -> Option<&'static Trick>,
}

/// The first story, for small machines. The full game is `story::DELUXE` in the main crate.
pub static LITE: Edition = Edition { name: "Lite", keeper: |k| KEEPERS.get(k), trick: |_| None };
