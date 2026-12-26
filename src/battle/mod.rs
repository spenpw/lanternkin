//! Battle rules. Nothing here draws: a turn yields a list of `Step`s, and `arena` plays them back.
//!
//! `turn` is the order of things, `strike` what a move does, `power` the sums behind it, `foe` how the other side
//! chooses, `glow` what a win is worth and `lantern` how a wild kin becomes a friend. What only one battle does, such as
//! a legend's own rule, is no concern of these: that is a story::Trick.
pub mod arena;
mod foe;
mod glow;
mod lantern;
mod power;
mod strike;
mod turn;

use crate::data::*;
pub use crate::engine::rng::Rng;
pub use crate::kin::{Kin, MAX_LEVEL};
use crate::story::{self, Trick};
pub use glow::glow_pct;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Foe {
    Wild,
    Keeper(usize),
    Boss,
    /// One of a kind; the number is its story flag.
    Rare(usize),
    /// A round of the endless trial.
    Trial(u32),
}

impl Foe {
    pub fn wild(self) -> bool {
        matches!(self, Foe::Wild | Foe::Rare(_))
    }

    /// The story flag this battle is about, if any.
    pub fn flag(self) -> Option<usize> {
        match self {
            Foe::Keeper(f) | Foe::Rare(f) => Some(f),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Outcome {
    Won,
    Lost,
    Fled,
    Caught,
}

#[derive(Clone, Copy, Debug)]
pub enum Action {
    Move(usize),
    Brace,
    Item(usize, usize),
    Swap(usize),
    Flee,
}

/// The two sides of a battle. The other one is always `1 - side`.
pub const PLAYER: usize = 0;
pub const FOE: usize = 1;

/// The color of getting better.
const HEALING: u32 = 0x9ff0b0;

/// Something to show, in order. A number that comes first is the side it is about.
#[derive(Clone, Debug)]
pub enum Step {
    Say(String),
    Strike(usize, Ty),
    Aura(usize, u32),
    Hp(usize, i32),
    Focus(usize, i32),
    Mood(usize, Status),
    Faint(usize),
    Enter(usize, usize),
    Lantern(u32, bool),
    Xp(f32),
    Level(u8),
    Sky(Weather),
}

#[derive(Clone, Copy, Default)]
pub struct Side {
    /// Which of its kin is out.
    pub at: usize,
    /// How far Attack, Guard and Speed were raised or lowered.
    pub stage: [i32; 3],
    pub focus: i32,
    pub brace: bool,
    /// Not hit since it came out.
    pub fresh: bool,
    /// Its Clear Ribbon is still whole.
    pub ribbon: bool,
}

pub struct Battle {
    pub foe: Foe,
    pub mine: Vec<Kin>,
    pub theirs: Vec<Kin>,
    pub sides: [Side; 2],
    pub steps: Vec<Step>,
    pub over: Option<Outcome>,
    pub need_swap: bool,
    /// For each foe, which of my kin have faced it. They earn full glow when it is beaten.
    pub fought: Vec<Vec<bool>>,
    flee_tries: u32,
    pub sky: Weather,
    sky_left: i32,
    /// Weather native to the place, which returns when called weather passes.
    home_sky: Weather,
    foe_swaps: u32,
    foe_heals: u32,
    phase: u32,
    /// Species beaten, for quests and materials.
    pub downed: Vec<u16>,
    /// Which of my kin gained a level.
    pub grew: Vec<bool>,
    /// Added to the rival's skill by the difficulty setting.
    pub edge: i32,

    // What a trick (see story::Trick) needs to know, kept for every battle. Index 0 is the player.
    pub trick: Option<&'static Trick>,
    /// Turns finished so far.
    pub turns: i32,
    /// What each side chose this turn, the move it really got to use, and the HP that moves took from it.
    pub acts: [Option<Action>; 2],
    pub used: [Option<u8>; 2],
    pub took: [i32; 2],
    /// The trick's own memory.
    pub notes: [i32; 8],
    /// How many more things may be taken from the bag, where that is counted.
    pub ration: Option<i32>,
    /// Shows a wild kin's temper and trait.
    pub reveal: bool,
    /// How well lanterns work, in per cent. With 0 they don't: this one can't be befriended.
    pub warmth: i32,
}

const MAX_FOCUS: i32 = 6;

impl Battle {
    pub fn new(foe: Foe, mine: Vec<Kin>, theirs: Vec<Kin>) -> Self {
        Self::under(Weather::Clear, foe, mine, theirs)
    }

    pub fn under(sky: Weather, foe: Foe, mine: Vec<Kin>, theirs: Vec<Kin>) -> Self {
        let at = mine.iter().position(|kin| kin.alive()).expect("battle needs a healthy kin");
        let side = Side { focus: 2, ..Default::default() };
        let mut battle = Battle {
            foe,
            sides: [Side { at, ..side }, side],
            steps: vec![],
            over: None,
            need_swap: false,
            fought: vec![vec![false; mine.len()]; theirs.len()],
            grew: vec![false; mine.len()],
            edge: 0,
            mine,
            flee_tries: 0,
            sky,
            sky_left: 0,
            home_sky: sky,
            foe_swaps: 0,
            foe_heals: 0,
            phase: 0,
            downed: vec![],
            theirs,
            trick: foe.flag().and_then(story::trick),
            turns: 0,
            acts: [None; 2],
            used: [None; 2],
            took: [0; 2],
            notes: [0; 8],
            ration: None,
            reveal: false,
            warmth: 100,
        };
        let name = battle.kin(FOE).name();
        if battle.kin(FOE).gild {
            battle.say("Something glitters...");
        }
        battle.say(match foe {
            Foe::Rare(_) => format!("The air goes very still. {name} is watching you."),
            Foe::Trial(round) => format!("Round {round}! {name} steps out of the lamplight!"),
            Foe::Wild => format!("A wild {name} wanders into the light!"),
            Foe::Keeper(_) => format!("{} calls on {name}!", battle.rival()),
            Foe::Boss => "The Hush gathers itself into the shape of a stag. Umbrahart!".into(),
        });
        if sky != Weather::Clear {
            battle.steps.push(Step::Sky(sky));
        }
        battle.enter(FOE, 0);
        battle.enter(PLAYER, at);
        if let Some(trick) = battle.trick {
            (trick.start)(&mut battle);
        }
        battle
    }

    /// The weather this battle settles back to, from now on.
    pub fn set_sky(&mut self, sky: Weather) {
        if sky == self.home_sky && sky == self.sky {
            return;
        }
        (self.home_sky, self.sky, self.sky_left) = (sky, sky, 0);
        self.steps.push(Step::Sky(sky));
    }

    /// The kin a side has out.
    pub fn kin(&self, side: usize) -> &Kin {
        if side == PLAYER {
            &self.mine[self.sides[PLAYER].at]
        } else {
            &self.theirs[self.sides[FOE].at]
        }
    }
    pub(crate) fn kin_mut(&mut self, side: usize) -> &mut Kin {
        if side == PLAYER {
            &mut self.mine[self.sides[PLAYER].at]
        } else {
            &mut self.theirs[self.sides[FOE].at]
        }
    }
    pub(crate) fn say(&mut self, message: impl Into<String>) {
        self.steps.push(Step::Say(message.into()))
    }

    /// What the messages call the kin a side has out.
    pub(crate) fn label(&self, side: usize) -> String {
        let name = self.kin(side).name();
        if side == PLAYER || matches!(self.foe, Foe::Boss | Foe::Rare(_)) {
            name.into()
        } else if self.foe == Foe::Wild {
            format!("Wild {name}")
        } else {
            format!("Rival {name}")
        }
    }

    /// Sends a kin out, with everything that comes along with it.
    pub(crate) fn enter(&mut self, side: usize, at: usize) {
        let kin = if side == PLAYER { &self.mine[at] } else { &self.theirs[at] };
        let (talent, charm) = (kin.talent(), kin.charm);
        let focus = 2 + if talent == Trait::Hoarder { 2 } else { 0 } + if charm == FOCUS_KNOT { 1 } else { 0 };
        self.sides[side] = Side { at, focus, fresh: true, ribbon: charm == RIBBON, ..Default::default() };
        if self.kin(PLAYER).alive() {
            self.fought[self.sides[FOE].at][self.sides[PLAYER].at] = true;
        }
        if side == PLAYER {
            let name = self.kin(PLAYER).name();
            self.say(format!("Shine, {name}!"));
        }
        self.steps.push(Step::Enter(side, at));
        self.steps.push(Step::Focus(side, focus));
        let label = self.label(side);
        let sky = match talent {
            Trait::Sunbringer => Weather::Sun,
            Trait::Rainbringer => Weather::Rain,
            Trait::Windcaller => Weather::Gale,
            Trait::Fogweaver => Weather::Fog,
            _ => Weather::Clear,
        };
        if sky != Weather::Clear && sky != self.sky {
            self.say(format!("{label}'s {}!", talent.info().0));
            self.call_sky(sky, charm == VANE);
        }
        if talent == Trait::Quickstep {
            self.sides[side].stage[SPEED] = 1;
            self.say(format!("{label}'s Quickstep! It darts in."));
        }
    }

    /// Weather that lasts for some turns.
    pub(crate) fn call_sky(&mut self, sky: Weather, long: bool) {
        self.sky = sky;
        self.sky_left = if long { 9 } else { 5 };
        self.steps.push(Step::Sky(sky));
        self.say(match sky {
            Weather::Sun => "The sun blazes down.",
            Weather::Rain => "Rain begins to fall.",
            Weather::Gale => "A high wind picks up.",
            Weather::Fog => "Fog rolls across the field.",
            _ => "The sky clears.",
        });
    }
    pub(crate) fn set_focus(&mut self, side: usize, focus: i32) {
        self.sides[side].focus = focus.clamp(0, MAX_FOCUS);
        self.steps.push(Step::Focus(side, self.sides[side].focus));
    }
    pub(crate) fn mend(&mut self, side: usize, by: i32) {
        let kin = self.kin_mut(side);
        kin.hp = (kin.hp + by).min(kin.max_hp());
        let hp = kin.hp;
        self.steps.push(Step::Aura(side, HEALING));
        self.steps.push(Step::Hp(side, hp));
    }

    /// Whoever sends the other side's kin.
    fn rival(&self) -> String {
        match self.foe {
            Foe::Keeper(who) => keeper(who).map_or("Someone", |keeper| keeper.name).into(),
            _ => "The trial".into(),
        }
    }

    pub(crate) fn hurt(&mut self, side: usize, by: i32) {
        let kin = self.kin_mut(side);
        kin.hp = (kin.hp - by).max(0);
        let hp = kin.hp;
        self.steps.push(Step::Hp(side, hp));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Level with their foes and far from the next level, so xp is exactly what was earned.
    fn trio() -> Battle {
        Battle::new(
            Foe::Keeper(8),
            vec![Kin::new(0, 40), Kin::new(2, 40), Kin::new(4, 40)],
            vec![Kin::new(6, 40), Kin::new(8, 40)],
        )
    }

    fn beat(battle: &mut Battle) -> Vec<i32> {
        let old: Vec<i32> = battle.mine.iter().map(|k| k.xp).collect();
        battle.steps.clear();
        battle.kin_mut(FOE).hp = 0;
        battle.settle();
        battle.mine.iter().zip(old).map(|(k, x)| k.xp - x).collect()
    }

    fn said(battle: &Battle) -> Vec<String> {
        battle
            .steps
            .iter()
            .filter_map(|s| if let Step::Say(t) = s { t.contains("glow").then(|| t.clone()) } else { None })
            .collect()
    }

    #[test]
    fn glow_goes_to_those_who_faced_each_foe() {
        // Alone: full for the one out, half for reserves, and everyone is told.
        let mut b = trio();
        assert_eq!(beat(&mut b), [375, 187, 187]);
        assert_eq!(said(&b), ["Cobbin gained 375 glow.", "Crickle and Tuffet gained 187 glow each."]);
        // The one still out faces the next foe too; a switch adds the newcomer.
        b.enter(PLAYER, 1);
        assert_eq!(beat(&mut b), [375, 375, 187]);

        // The keeper swaps before and after my switch, so each foe was faced by different kin.
        let mut b = trio();
        b.enter(FOE, 1); // Cobbin has faced both
        b.enter(PLAYER, 1); // Crickle only the second
        b.enter(PLAYER, 2); // Tuffet only the second
        b.mine[2].hp = 0;
        b.enter(PLAYER, 1);
        assert_eq!(beat(&mut b), [375, 375, 0]); // Tuffet guttered out; the first foe returns to face Crickle
        assert_eq!(b.sides[FOE].at, 0);
        assert_eq!(beat(&mut b), [375, 375, 0]);

        // Someone who only faced the foe that is still standing gets a reserve's share for the other.
        let mut b = trio();
        b.enter(PLAYER, 1);
        b.enter(FOE, 1);
        b.enter(PLAYER, 2);
        assert_eq!(beat(&mut b), [187, 375, 375]);
        assert_eq!(beat(&mut b), [375, 375, 375]);
    }

    #[test]
    fn glow_respects_lockets_the_level_cap_and_fallen_kin() {
        let mut b = trio();
        b.mine[1].charm = LOCKET;
        b.mine[2].level = MAX_LEVEL;
        assert_eq!(beat(&mut b), [375, 280, 0]);
        assert_eq!(said(&b), ["Cobbin gained 375 glow.", "Crickle gained 280 glow."]);
        // Both fall at once: no glow for the fallen, and it hasn't faced whoever comes next.
        let mut b = trio();
        b.mine[0].hp = 0;
        assert_eq!(beat(&mut b), [0, 187, 187]);
        assert!(b.need_swap && !b.fought[1][0]);
    }

    #[test]
    fn glow_slows_down_when_ahead_and_speeds_up_when_behind() {
        assert_eq!(
            [(20, 20), (21, 20), (22, 20), (30, 20), (19, 20), (16, 20), (14, 20), (5, 20), (2, 50)]
                .map(|(f, m)| glow_pct(f, m, false)),
            [100, 115, 130, 130, 85, 40, 10, 10, 10]
        );
        assert_eq!(
            [(20, 20), (22, 20), (19, 20), (18, 20), (5, 20)].map(|(f, m)| glow_pct(f, m, true)),
            [100, 130, 85, 70, 70]
        );
        // The same foe: a kin ten levels above it, one level with it, and one far below.
        let mut b = Battle::new(
            Foe::Keeper(8),
            vec![Kin::new(0, 30), Kin::new(2, 20), Kin::new(4, 19)],
            vec![Kin::new(6, 20), Kin::new(8, 20)],
        );
        for k in &mut b.mine {
            k.xp = -9999;
        }
        assert_eq!(beat(&mut b), [19, 97, 111]);
        // Wild kin are worth meeting at any level.
        let mut b = Battle::new(Foe::Wild, vec![Kin::new(0, 49)], vec![Kin::new(6, 2)]);
        assert_eq!(beat(&mut b), [15]);
    }

    /// The message box shows three lines.
    #[test]
    fn a_full_party_of_long_names_fits_the_message_box() {
        let widest = (0..SPECIES.len()).max_by_key(|&i| crate::engine::gfx::text_w(SPECIES[i].name)).unwrap() as u16;
        let mut b = Battle::new(Foe::Trial(9), vec![Kin::new(widest, 49); 6], vec![Kin::new(6, 50)]);
        beat(&mut b);
        for t in said(&b) {
            assert!(crate::engine::gfx::wrap(&t, 296).len() <= 3, "{t}");
        }
    }
}
