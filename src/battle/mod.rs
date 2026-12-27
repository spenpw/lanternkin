//! Battles on screen. The rules are in core/src/battle, and `arena` plays back the `Step`s that they list.
pub mod arena;

pub use lanternkin_core::battle::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::SPECIES;
    use crate::engine::gfx::{text_w, wrap};
    use crate::story::DELUXE;

    /// The message box shows three lines.
    #[test]
    fn a_full_party_of_long_names_fits_the_message_box() {
        let widest = (0..SPECIES.len()).max_by_key(|&i| text_w(SPECIES[i].name)).unwrap() as u16;
        let mut foe = Kin::new(6, 50);
        foe.hp = 1;
        let mut b = Battle::new(&DELUXE, Foe::Trial(9), vec![Kin::new(widest, 49); 6], vec![foe]);
        let mut dice = Rng(5);
        while b.over.is_none() {
            b.turn(Action::Move(0), &mut dice);
        }
        let said = |step: &Step| if let Step::Say(text) = step { Some(text.clone()) } else { None };
        let glow: Vec<String> = b.steps.iter().filter_map(said).filter(|text| text.contains("glow")).collect();
        assert_eq!(glow.len(), 2, "one for the kin on the field and one for all the others");
        for text in glow {
            assert!(wrap(&text, 296).len() <= 3, "{text}");
        }
    }
}
