//! What sets the editions of the game apart. The rules are the same in all of them. An edition says who and what is in it.
use crate::battle::Trick;
use crate::data::{Keeper, KEEPERS};

pub struct Edition {
    pub name: &'static str,
    /// No kin grows past this level.
    pub top_level: u8,
    /// Who a keeper's number belongs to.
    pub keeper: fn(usize) -> Option<&'static Keeper>,
    /// House rules for the battle about this flag.
    pub trick: fn(usize) -> Option<&'static Trick>,
}

/// The first story only, for small machines. The full game is `story::DELUXE` in the crate above.
pub static LITE: Edition = Edition {
    name: "Lite",
    top_level: 50,
    keeper: |number| KEEPERS.get(number),
    trick: |_| None,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::{Action, Battle, Foe, Rng};
    use crate::data::Weather;
    use crate::kin::{Kin, MAX_LEVEL};
    use crate::prelude::*;

    static TALL: Edition = Edition { name: "Tall", top_level: MAX_LEVEL, ..LITE };

    #[test]
    fn a_kin_stops_growing_where_its_edition_says() {
        let grown = |edition: &'static Edition, level: u8| {
            let mut mine = Kin::new(3, level);
            mine.xp = mine.xp_need();
            let mut foe = Kin::new(6, 40);
            foe.hp = 1;
            let mut battle = Battle::under(edition, Weather::Clear, Foe::Wild, vec![mine], vec![foe]);
            let mut dice = Rng(3);
            while battle.over.is_none() {
                battle.turn(Action::Move(0), &mut dice);
            }
            battle.mine[0].level
        };
        assert_eq!([48, 49, 50].map(|level| grown(&LITE, level)), [49, 50, 50]);
        assert_eq!([49, 50, 79, 80].map(|level| grown(&TALL, level)), [50, 51, 80, 80]);
    }

    #[test]
    fn lite_has_the_first_keepers_and_no_others() {
        assert!((0..KEEPERS.len()).all(|number| (LITE.keeper)(number).is_some()));
        assert!((LITE.keeper)(KEEPERS.len()).is_none());
        assert!((0..400).all(|flag| (LITE.trick)(flag).is_none()));
    }
}
