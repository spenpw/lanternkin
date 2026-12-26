//! What a kin is born with besides its species: a trait and a temper.

/// Inborn talents. Every species has two possible; each kin is born with one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trait {
    Kindled,
    RoundShell,
    Quickstep,
    MirrorHide,
    DewDrinker,
    SunRunner,
    WindRider,
    FogBorn,
    Sunbringer,
    Rainbringer,
    Windcaller,
    Fogweaver,
    Spiny,
    Steadfast,
    Hoarder,
    Frugal,
    Lucky,
    HotTouch,
    Unshaken,
    Patient,
}

impl Trait {
    pub fn info(self) -> (&'static str, &'static str) {
        [
            ("Kindled", "Own-type moves hit harder at low HP."),
            ("Round Shell", "Halves the first hit after coming in."),
            ("Quickstep", "Speed rises on coming in."),
            ("Mirror Hide", "Hands any status straight back."),
            ("Dew Drinker", "Mends a little each turn in rain."),
            ("Sun Runner", "Half again as fast in bright sun."),
            ("Wind Rider", "Half again as fast in high wind."),
            ("Fog Born", "Hard to hit in fog."),
            ("Sunbringer", "Calls bright sun on coming in."),
            ("Rainbringer", "Calls rain on coming in."),
            ("Windcaller", "Calls high wind on coming in."),
            ("Fogweaver", "Calls fog on coming in."),
            ("Spiny", "Attackers are pricked."),
            ("Steadfast", "Cannot be scorched, chilled or the like."),
            ("Hoarder", "Comes in with 2 extra Focus."),
            ("Frugal", "Costly moves need 1 less Focus."),
            ("Lucky", "Lands brilliant hits far more often."),
            ("Hot Touch", "Any hit may scorch."),
            ("Unshaken", "Its stats cannot be lowered."),
            ("Patient", "Bracing gathers extra Focus."),
        ][self as usize]
    }
}

/// The three stats besides HP, as `Kin::stat`, moves and tempers count them.
pub const ATTACK: usize = 0;
pub const GUARD: usize = 1;
pub const SPEED: usize = 2;
pub const STAT: [&str; 3] = ["Attack", "Guard", "Speed"];

/// Tempers nudge one stat up a tenth and another down. (name, up, down); 0 attack, 1 guard, 2 speed.
pub const TEMPERS: &[(&str, usize, usize)] = &[
    ("Even", 9, 9),
    ("Bold", 0, 1),
    ("Brash", 0, 2),
    ("Sturdy", 1, 0),
    ("Stubborn", 1, 2),
    ("Eager", 2, 1),
    ("Skittish", 2, 0),
];
