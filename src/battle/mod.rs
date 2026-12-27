//! Battle rules. Nothing here draws: a turn yields a list of `Step`s, and `arena` plays them back.
//!
//! `turn` is the order of things, `strike` what a move does, `power` the sums behind it, `foe` how the other side
//! chooses, `pair` two against two, `glow` what a win is worth and `lantern` how a wild kin becomes a friend. What only one battle does, such as
//! a legend's own rule, is no concern of these: that is a story::Trick.
pub mod arena;
mod foe;
mod glow;
mod lantern;
mod pair;
mod power;
mod strike;
mod turn;

use crate::data::*;
pub use crate::engine::rng::Rng;
pub use crate::kin::{Kin, MAX_LEVEL};
use crate::story::{self, Trick};
pub use glow::glow_pct;
pub use pair::{Ally, FOE_TOO, PLACES, PLAYER_TOO};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Foe {
    Wild,
    Keeper(usize),
    Boss,
    /// One of a kind; the number is its story flag.
    Rare(usize),
    /// A round of the endless trial.
    Trial(u32),
    /// Behind one of the windows of the Shuttered Hall.
    Window(usize),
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

/// The two sides of a battle, and the first place of each. See `pair` for the second ones.
pub const PLAYER: usize = 0;
pub const FOE: usize = 1;

/// The color of getting better.
const HEALING: u32 = 0x9ff0b0;

/// Something to show, in order. A number that comes first is the place it is about.
#[derive(Clone, Debug)]
pub enum Step {
    Say(String),
    /// Who hits whom, and with what.
    Strike(usize, usize, Ty),
    Aura(usize, u32),
    Hp(usize, i32),
    Focus(usize, i32),
    Mood(usize, Status),
    Faint(usize),
    Enter(usize, usize),
    /// Nobody is left for this place.
    Leave(usize),
    Lantern(u32, bool),
    Xp(usize, f32),
    Level(usize, u8),
    Sky(Weather),
}

#[derive(Clone, Copy, Default)]
pub struct Side {
    /// Whether anybody is out here at all. Whoever just guttered out still is, until someone else steps in.
    pub out: bool,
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
    pub sides: [Side; PLACES],
    /// Two against two.
    pub pair: bool,
    /// Whom each place aims at, where there is a choice.
    pub aim: [usize; PLACES],
    /// How many of `mine` are the player's. The rest came with an ally.
    own: usize,
    beside: Option<pair::Beside>,
    pub steps: Vec<Step>,
    pub over: Option<Outcome>,
    pub need_swap: bool,
    /// For each foe, which of my kin have faced it. They earn full glow when it is beaten.
    pub fought: Vec<Vec<bool>>,
    flee_tries: u32,
    /// Tried to flee since the last kin guttered out, and couldn't.
    stumbled: bool,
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
    pub acts: [Option<Action>; PLACES],
    pub used: [Option<u8>; PLACES],
    pub took: [i32; PLACES],
    /// The trick's own memory.
    pub notes: [i32; 8],
    /// How many more things may be taken from the bag, where that is counted.
    pub ration: Option<i32>,
    /// Shows a wild kin's temper and trait.
    pub reveal: bool,
    /// How well lanterns work, in per cent. With 0 they don't: this one can't be befriended.
    pub warmth: i32,
    /// Strong types are weak, and weak ones strong.
    pub turned: bool,
    /// Nobody learns anything from it.
    pub for_show: bool,
}

const MAX_FOCUS: i32 = 6;

impl Battle {
    pub fn new(foe: Foe, mine: Vec<Kin>, theirs: Vec<Kin>) -> Self {
        Self::under(Weather::Clear, foe, mine, theirs)
    }

    pub fn under(sky: Weather, foe: Foe, mine: Vec<Kin>, theirs: Vec<Kin>) -> Self {
        let mut battle = Self::set_up(sky, foe, mine, theirs, None);
        battle.begin();
        battle
    }

    /// Two against two. The player brings both kin, or one if there is an ally to bring the other.
    pub fn pair(sky: Weather, foe: Foe, mine: Vec<Kin>, theirs: Vec<Kin>, ally: Option<Ally>) -> Self {
        let mut battle = Self::set_up(sky, foe, mine, theirs, ally);
        battle.pair = true;
        let first = battle.sides[PLAYER].at;
        let beside = match battle.beside {
            Some(_) => Some(battle.own),
            None => (first + 1..battle.own).find(|&i| battle.mine[i].alive()),
        };
        for (place, at) in [(PLAYER_TOO, beside), (FOE_TOO, (battle.theirs.len() > 1).then_some(1))] {
            battle.sides[place] = Side { out: at.is_some(), at: at.unwrap_or(0), ..battle.sides[FOE] };
        }
        battle.begin();
        battle
    }

    fn set_up(sky: Weather, foe: Foe, mut mine: Vec<Kin>, theirs: Vec<Kin>, ally: Option<Ally>) -> Self {
        let at = mine.iter().position(|kin| kin.alive()).expect("battle needs a healthy kin");
        let own = mine.len();
        let beside = ally.map(|ally| {
            mine.extend(ally.team);
            pair::Beside { name: ally.name, skill: ally.skill }
        });
        let side = Side { out: true, focus: 2, ..Default::default() };
        Battle {
            foe,
            sides: [Side { at, ..side }, side, Side::default(), Side::default()],
            pair: false,
            aim: [FOE, PLAYER, FOE_TOO, PLAYER_TOO],
            own,
            beside,
            steps: vec![],
            over: None,
            need_swap: false,
            fought: vec![vec![false; mine.len()]; theirs.len()],
            grew: vec![false; mine.len()],
            edge: 0,
            mine,
            flee_tries: 0,
            stumbled: false,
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
            acts: [None; PLACES],
            used: [None; PLACES],
            took: [0; PLACES],
            notes: [0; 8],
            ration: None,
            reveal: false,
            warmth: 100,
            turned: false,
            for_show: false,
        }
    }

    /// Says who is there, and lets everybody step out.
    fn begin(&mut self) {
        let (foe, sky, name) = (self.foe, self.sky, self.kin(FOE).name());
        if self.kin(FOE).gild {
            self.say("Something glitters...");
        }
        self.say(match foe {
            Foe::Window(_) if self.sides[FOE_TOO].out => {
                format!("The shutter flies open! There stand {name} and {}!", self.kin(FOE_TOO).name())
            }
            Foe::Window(_) => format!("The shutter flies open! There stands {name}!"),
            Foe::Keeper(_) if self.sides[FOE_TOO].out => {
                format!("{} call on {name} and {}!", self.rival(), self.kin(FOE_TOO).name())
            }
            Foe::Rare(_) => format!("The air goes very still. {name} is watching you."),
            Foe::Trial(round) => format!("Round {round}! {name} steps out of the lamplight!"),
            Foe::Wild => format!("A wild {name} wanders into the light!"),
            Foe::Keeper(_) => format!("{} calls on {name}!", self.rival()),
            Foe::Boss => "The Hush gathers itself into the shape of a stag. Umbrahart!".into(),
        });
        if sky != Weather::Clear {
            self.steps.push(Step::Sky(sky));
        }
        for place in [FOE, FOE_TOO, PLAYER, PLAYER_TOO] {
            if self.sides[place].out {
                self.enter(place, self.sides[place].at);
            }
        }
        if let Some(trick) = self.trick {
            (trick.start)(self);
        }
    }

    /// The weather this battle settles back to, from now on.
    pub fn set_sky(&mut self, sky: Weather) {
        if sky == self.home_sky && sky == self.sky {
            return;
        }
        (self.home_sky, self.sky, self.sky_left) = (sky, sky, 0);
        self.steps.push(Step::Sky(sky));
    }

    /// Everybody on the side this place belongs to.
    pub fn team(&self, place: usize) -> &[Kin] {
        if place % 2 == PLAYER {
            &self.mine
        } else {
            &self.theirs
        }
    }

    /// The kin that is out at this place.
    pub fn kin(&self, place: usize) -> &Kin {
        &self.team(place)[self.sides[place].at]
    }
    pub(crate) fn kin_mut(&mut self, place: usize) -> &mut Kin {
        let team = if place % 2 == PLAYER { &mut self.mine } else { &mut self.theirs };
        &mut team[self.sides[place].at]
    }
    pub(crate) fn say(&mut self, message: impl Into<String>) {
        self.steps.push(Step::Say(message.into()))
    }

    /// What the messages call the kin a side has out.
    pub(crate) fn label(&self, side: usize) -> String {
        let name = self.kin(side).name();
        if side % 2 == PLAYER || matches!(self.foe, Foe::Boss | Foe::Rare(_)) {
            name.into()
        } else if self.foe == Foe::Wild {
            format!("Wild {name}")
        } else {
            format!("Rival {name}")
        }
    }

    /// Sends a kin out, with everything that comes along with it.
    pub(crate) fn enter(&mut self, side: usize, at: usize) {
        let kin = &self.team(side)[at];
        let (talent, charm) = (kin.talent(), kin.charm);
        let focus = 2 + if talent == Trait::Hoarder { 2 } else { 0 } + if charm == FOCUS_KNOT { 1 } else { 0 };
        self.sides[side] = Side { out: true, at, focus, fresh: true, ribbon: charm == RIBBON, ..Default::default() };
        for (mine, foe) in [(PLAYER, FOE), (PLAYER, FOE_TOO), (PLAYER_TOO, FOE), (PLAYER_TOO, FOE_TOO)] {
            if self.standing(mine) && self.sides[foe].out {
                self.fought[self.sides[foe].at][self.sides[mine].at] = true;
            }
        }
        let name = self.kin(side).name();
        match (side, self.beside) {
            (PLAYER_TOO, Some(ally)) => self.say(format!("{} calls on {name}!", ally.name)),
            (PLAYER | PLAYER_TOO, _) => self.say(format!("Shine, {name}!")),
            _ => {}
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
            Foe::Window(_) => "The Hall".into(),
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
