//! What only one battle does, such as a legend's own rule. The tricks themselves are told where the story is.
use super::*;

/// House rules for the battle with one foe, found by its flag.
pub struct Trick {
    pub flag: usize,
    /// Both sides have just stepped out.
    pub start: fn(&mut Battle),
    /// What the foe does this turn, if not its usual choice.
    pub choose: fn(&Battle, &mut Rng) -> Option<Action>,
    /// Both have chosen. `acts` holds what. False ends the turn here, for instance because `over` is now set.
    pub before: fn(&mut Battle, Action, &mut Rng) -> bool,
    /// Added to a side's speed. 10000 always goes first.
    pub speed: fn(&Battle, usize) -> f32,
    /// Whether a side may use the move in this slot. Always leave at least the free move.
    pub allowed: fn(&Battle, usize, usize) -> bool,
    /// The turn is done, but nobody has fallen over yet. `used` and `took` say what happened.
    pub after: fn(&mut Battle, &mut Rng),
    /// The chance that this lantern works, given what it would have been.
    pub bond: fn(&Battle, usize, u32) -> u32,
    /// A line under the foe, with a bar from 0 to 1, or a number below 0 for no bar.
    pub gauge: fn(&Battle) -> Option<(String, f32)>,
}

impl Trick {
    pub const PLAIN: Trick = Trick {
        flag: 0,
        start: |_| {},
        choose: |_, _| None,
        before: |_, _, _| true,
        speed: |_, _| 0.0,
        allowed: |_, _, _| true,
        after: |_, _| {},
        bond: |_, _, c| c,
        gauge: |_| None,
    };
}
