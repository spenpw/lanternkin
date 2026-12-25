//! Static game data: types, moves, creatures, items, keepers.
pub mod roster;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ty {
    Plain,
    Moss,
    Ember,
    Tide,
    Gale,
    Stone,
    Spark,
    Gloom,
    Glow,
}
use crate::data::roster::{Role, ROSTER};
use std::sync::LazyLock;
use Ty::*;

impl Ty {
    pub fn name(self) -> &'static str {
        ["Plain", "Moss", "Ember", "Tide", "Gale", "Stone", "Spark", "Gloom", "Glow"][self as usize]
    }
    pub fn color(self) -> u32 {
        [0xb8b0a0, 0x6fb35a, 0xf07a3c, 0x4a9fd8, 0x7fd0c0, 0xa89078, 0xf2c53d, 0x7a68b8, 0xffdc8a][self as usize]
    }
    fn beats(self) -> &'static [Ty] {
        match self {
            Plain => &[],
            Moss => &[Tide, Spark],
            Ember => &[Moss, Gale],
            Tide => &[Ember, Stone],
            Gale => &[Moss, Stone],
            Stone => &[Spark, Ember],
            Spark => &[Tide, Gale],
            Gloom => &[Glow],
            Glow => &[Gloom],
        }
    }
    pub fn against(self, d: Ty) -> f32 {
        if self.beats().contains(&d) {
            1.5
        } else if self != Plain && (d == self || d.beats().contains(&self)) {
            0.6
        } else {
            1.0
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Fine,
    Scorch,
    Chill,
    Snooze,
    Daze,
}
impl Status {
    pub fn tag(self) -> &'static str {
        ["", "SCORCH", "CHILL", "SNOOZE", "DAZE"][self as usize]
    }
    pub fn color(self) -> u32 {
        [0, 0xf07a3c, 0x7fc8f0, 0xa99fc0, 0xf2c53d][self as usize]
    }
}

/// Weather over a battle.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Weather {
    #[default]
    Clear,
    Sun,
    Rain,
    Gale,
    Fog,
}
impl Weather {
    pub fn name(self) -> &'static str {
        ["", "Bright sun", "Rain", "High wind", "Fog"][self as usize]
    }
    pub fn boost(self, t: Ty) -> f32 {
        match (self, t) {
            (Weather::Sun, Ember | Glow)
            | (Weather::Rain, Tide | Spark)
            | (Weather::Gale, Gale | Moss)
            | (Weather::Fog, Gloom) => 1.25,
            (Weather::Sun, Tide) | (Weather::Rain, Ember) | (Weather::Gale, Stone) | (Weather::Fog, Glow) => 0.75,
            _ => 1.0,
        }
    }
}

/// Status reactions: striking an afflicted kin with the right type sets off a burst and clears the status.
pub fn reaction(st: Status, t: Ty) -> Option<&'static str> {
    match (st, t) {
        (Status::Scorch, Gale) => Some("Wildfire! The wind fans the scorch."),
        (Status::Chill, Stone) => Some("Shatter! The chill cracks."),
        (Status::Snooze, Gloom) => Some("Nightmare! The shadow finds a dream."),
        (Status::Daze, Spark) => Some("Overload! The daze bursts into sparks."),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fx {
    None,
    Inflict(Status, u32),
    Raise(usize, i32),
    Lower(usize, i32),
    Mend(i32),
    Drain,
    Gather(i32),
    Siphon,
    First,
    Sky(Weather),
    Cleanse,
    Recoil,
    /// Burns every point of Focus; power grows with each.
    Spend,
}
/// A name with "a" or "an" in front.
pub fn a(name: &str) -> String {
    format!("{} {name}", if name.starts_with(['A', 'E', 'I', 'O', 'U']) { "an" } else { "a" })
}
pub const STAT: [&str; 3] = ["Attack", "Guard", "Speed"];

pub struct Move {
    pub name: &'static str,
    pub ty: Ty,
    pub pow: i32,
    pub cost: i32,
    pub acc: u32,
    pub fx: Fx,
    pub desc: &'static str,
}
const fn m(name: &'static str, ty: Ty, pow: i32, cost: i32, acc: u32, fx: Fx, desc: &'static str) -> Move {
    Move { name, ty, pow, cost, acc, fx, desc }
}

#[rustfmt::skip]
pub const MOVES: &[Move] = &[
    m("Nudge", Plain, 30, 0, 100, Fx::None, "A friendly but firm shove."), // 0
    m("Scurry", Plain, 25, 0, 100, Fx::First, "Darts in before anyone else acts."),
    m("Hunker", Plain, 0, 1, 100, Fx::Raise(1, 1), "Tucks in tight. Raises Guard."),
    m("Rally", Plain, 0, 1, 100, Fx::Raise(0, 1), "Stokes the inner light. Raises Attack."),
    m("Barrel Bump", Plain, 62, 2, 95, Fx::None, "Rolls in with full weight."),
    m("Thorn Flick", Moss, 32, 0, 100, Fx::None, "Flicks a sharp little thorn."), // 5
    m("Vine Lash", Moss, 56, 2, 100, Fx::None, "A long green swipe."),
    m("Sap Sip", Moss, 42, 2, 100, Fx::Drain, "Heals by half the harm dealt."),
    m("Thicket Surge", Moss, 92, 4, 90, Fx::None, "The whole hedge comes along."),
    m("Drowse Dust", Moss, 0, 2, 80, Fx::Inflict(Status::Snooze, 100), "Lulls the foe into a snooze."),
    m("Sunbask", Moss, 0, 3, 100, Fx::Mend(45), "Drinks in light to mend wounds."), // 10
    m("Cinder Spit", Ember, 31, 0, 100, Fx::Inflict(Status::Scorch, 10), "May leave the foe scorched."),
    m("Flame Rush", Ember, 58, 2, 95, Fx::Inflict(Status::Scorch, 15), "A blazing charge."),
    m("Kiln Blast", Ember, 95, 4, 90, Fx::None, "Opens the kiln door. Stand back."),
    m("Smother Ash", Ember, 0, 1, 90, Fx::Inflict(Status::Scorch, 100), "Hot ash that scorches each turn."),
    m("Splashlet", Tide, 32, 0, 100, Fx::None, "A cold slap of water."), // 15
    m("Undertow", Tide, 52, 2, 100, Fx::Lower(2, 1), "Drags at the feet. Lowers Speed."),
    m("Breaker", Tide, 93, 4, 90, Fx::None, "A towering wave."),
    m("Brook Chill", Tide, 38, 1, 95, Fx::Inflict(Status::Chill, 50), "Icy water that may chill."),
    m("Gust Peck", Gale, 27, 0, 100, Fx::First, "Strikes first on a quick breeze."),
    m("Cyclone Kick", Gale, 57, 2, 95, Fx::None, "A spinning kick."), // 20
    m("Skyfall", Gale, 94, 4, 88, Fx::None, "Drops out of the clouds."),
    m("Updraft", Gale, 0, 1, 100, Fx::Raise(2, 2), "Catches the wind. Speed way up."),
    m("Pebble Toss", Stone, 32, 0, 100, Fx::None, "Small rock, good aim."),
    m("Rockroll", Stone, 58, 2, 95, Fx::None, "Tumbles over the foe."),
    m("Cairnfall", Stone, 96, 4, 88, Fx::None, "Topples a whole cairn."), // 25
    m("Static Nip", Spark, 30, 0, 100, Fx::Inflict(Status::Daze, 10), "A crackling bite. May daze."),
    m("Arc Leap", Spark, 56, 2, 95, Fx::None, "Jumps like lightning."),
    m("Storm Toll", Spark, 90, 4, 88, Fx::Inflict(Status::Daze, 30), "Rings like a struck bell."),
    m("Wind Up", Spark, 0, 0, 100, Fx::Gather(3), "Gathers 3 extra Focus."),
    m("Shade Swipe", Gloom, 32, 0, 100, Fx::None, "A claw of cool shadow."), // 30
    m("Long Stare", Gloom, 0, 1, 100, Fx::Lower(0, 2), "Unsettling. Attack way down."),
    m("Nightfall", Gloom, 90, 4, 92, Fx::None, "All the lamps go out."),
    m("Snuff", Gloom, 42, 1, 100, Fx::Siphon, "Steals 1 Focus from the foe."),
    m("Glimmer", Glow, 32, 0, 100, Fx::None, "A gentle flash."),
    m("Prism Flash", Glow, 48, 2, 100, Fx::Inflict(Status::Daze, 40), "Dazing coloured light."), // 35
    m("Dawnburst", Glow, 94, 4, 90, Fx::None, "Sunrise, all at once."),
    m("Hearthsong", Glow, 0, 3, 100, Fx::Mend(50), "A warm tune that mends wounds."),
    m("Call Sun", Glow, 0, 2, 100, Fx::Sky(Weather::Sun), "Parts the clouds. Helps Ember and Glow."),
    m("Call Rain", Tide, 0, 2, 100, Fx::Sky(Weather::Rain), "Brings rain. Helps Tide and Spark."),
    m("Call Wind", Gale, 0, 2, 100, Fx::Sky(Weather::Gale), "Whips up wind. Helps Gale and Moss."), // 40
    m("Call Fog", Gloom, 0, 2, 100, Fx::Sky(Weather::Fog), "Hides the field. Helps Gloom, hurts aim."),
    m("Ripple Jab", Tide, 36, 1, 100, Fx::First, "A quick splash that lands first."),
    m("Kindle Nip", Ember, 37, 1, 100, Fx::First, "A quick hot nip that lands first."),
    m("Bell Toll", Spark, 0, 2, 90, Fx::Inflict(Status::Daze, 100), "A ringing note that dazes."),
    m("Frost Breath", Tide, 60, 3, 95, Fx::Inflict(Status::Chill, 45), "Bitter spray. Often chills."), // 45
    m("Mudslide", Stone, 54, 2, 95, Fx::Lower(2, 1), "Heavy mud. Lowers Speed."),
    m("Root Snare", Moss, 48, 2, 100, Fx::Lower(2, 1), "Roots grab hold. Lowers Speed."),
    m("Featherstorm", Gale, 60, 3, 95, Fx::Raise(2, 1), "A whirl of wings. Raises own Speed."),
    m("Ember Dance", Ember, 48, 2, 100, Fx::Raise(0, 1), "Burns brighter each time. Raises Attack."),
    m("Stonehide", Stone, 0, 2, 100, Fx::Raise(1, 2), "Hardens all over. Guard way up."), // 50
    m("Moonlull", Gloom, 0, 2, 80, Fx::Inflict(Status::Snooze, 100), "A soft dark hum brings sleep."),
    m("Clear Light", Glow, 0, 1, 100, Fx::Cleanse, "Cures own status, restores lowered stats."),
    m("Reckless Rush", Plain, 88, 2, 95, Fx::Recoil, "All in. The user is hurt too."),
    m("Ink Veil", Gloom, 42, 1, 100, Fx::Lower(0, 1), "Splashes ink. Lowers Attack."),
    m("Static Field", Spark, 48, 2, 100, Fx::Inflict(Status::Daze, 35), "Crackling air that may daze."), // 55
    m("Gem Glint", Glow, 50, 2, 100, Fx::Lower(1, 1), "Finds the weak spot. Lowers Guard."),
    m("Thorn Volley", Moss, 68, 3, 95, Fx::None, "A hail of thorns."),
    m("Tidal Pull", Tide, 40, 1, 100, Fx::Siphon, "Drags 1 Focus from the foe."),
    m("Grand Finale", Plain, 23, 1, 95, Fx::Spend, "Spends all Focus. Stronger for each."),
    m("Bramble Hug", Moss, 40, 1, 100, Fx::Drain, "A prickly cuddle. Heals by half."), // 60
    m("Petal Gale", Moss, 74, 3, 95, Fx::Lower(1, 1), "A storm of petals. Lowers Guard."),
    m("Spore Cloud", Moss, 0, 1, 85, Fx::Inflict(Status::Daze, 100), "Tickly spores that daze."),
    m("Old Growth", Moss, 104, 5, 88, Fx::Drain, "The forest itself. Heals by half."),
    m("Hot Coals", Ember, 46, 1, 95, Fx::Inflict(Status::Scorch, 20), "Scatters live coals."),
    m("Backdraft", Ember, 72, 3, 95, Fx::Lower(1, 1), "Sucks the air away. Lowers Guard."), // 65
    m("Stoke", Ember, 0, 1, 100, Fx::Raise(0, 2), "Feeds the inner fire. Attack way up."),
    m("Eruption", Ember, 118, 5, 85, Fx::Recoil, "The whole mountain. Hurts the user."),
    m("Bubble Barrage", Tide, 48, 1, 95, Fx::None, "More bubbles than expected."),
    m("Riptide", Tide, 70, 3, 95, Fx::Lower(0, 1), "Tears at the footing. Lowers Attack."),
    m("Soothing Rill", Tide, 0, 3, 100, Fx::Mend(50), "Cool water mends wounds."), // 70
    m("Maelstrom", Tide, 106, 5, 88, Fx::Lower(2, 1), "Drags the whole field down."),
    m("Wing Buffet", Gale, 46, 1, 100, Fx::None, "Two quick beats of the wing."),
    m("Slipstream", Gale, 52, 2, 100, Fx::First, "Strikes before the wind arrives."),
    m("Feather Rest", Gale, 0, 3, 100, Fx::Mend(45), "Settles down to mend wounds."),
    m("Hurricane", Gale, 108, 5, 85, Fx::Inflict(Status::Daze, 30), "Everything goes sideways."), // 75
    m("Flint Jab", Stone, 44, 1, 100, Fx::First, "A chip of flint, very fast."),
    m("Crystal Lance", Stone, 74, 3, 95, Fx::None, "A spear of clear stone."),
    m("Gravel Spray", Stone, 38, 1, 100, Fx::Lower(1, 1), "Stings the eyes. Lowers Guard."),
    m("Landslide", Stone, 112, 5, 85, Fx::None, "The hill has had enough."),
    m("Quick Charge", Spark, 40, 1, 100, Fx::First, "There and back before the blink."), // 80
    m("Chain Arc", Spark, 72, 3, 95, Fx::Inflict(Status::Daze, 20), "Leaps from foe to foe."),
    m("Overclock", Spark, 0, 2, 100, Fx::Raise(2, 2), "Runs far too fast. Speed way up."),
    m("Skybreaker", Spark, 114, 5, 85, Fx::Recoil, "One enormous bolt. Hurts the user."),
    m("Creeping Dusk", Gloom, 48, 1, 95, Fx::None, "Evening, but closer."),
    m("Dream Sip", Gloom, 58, 2, 100, Fx::Drain, "Drinks a dream. Heals by half."), // 85
    m("Dread Howl", Gloom, 0, 2, 100, Fx::Lower(1, 2), "Chills the spine. Guard way down."),
    m("Eclipse", Gloom, 108, 5, 88, Fx::Lower(0, 1), "The sun looks away."),
    m("Warm Ray", Glow, 46, 1, 100, Fx::None, "Morning light, pointed."),
    m("Halo Ring", Glow, 70, 3, 95, Fx::Raise(1, 1), "A ring of light. Raises own Guard."),
    m("Inspire", Glow, 0, 2, 100, Fx::Raise(0, 2), "Sudden courage. Attack way up."), // 90
    m("Noonday", Glow, 110, 5, 88, Fx::Inflict(Status::Scorch, 30), "No shadows anywhere."),
    m("Tail Sweep", Plain, 42, 1, 100, Fx::Lower(2, 1), "Sweeps the legs. Lowers Speed."),
    m("Headlong", Plain, 70, 3, 100, Fx::None, "Lowers head. Does not stop."),
    m("Second Wind", Plain, 0, 2, 100, Fx::Mend(35), "A deep breath mends wounds."),
    m("Stampede", Plain, 104, 5, 90, Fx::None, "Sounds like many. Is one."), // 95
    // Only ever taught, by the tutors in lessons.rs.
    m("Burr Dart", Moss, 37, 1, 100, Fx::First, "Stuck on before you see it leave."),
    m("Fresh Air", Gale, 0, 1, 100, Fx::Cleanse, "Cures own status, restores lowered stats."),
    m("Rattlestone", Stone, 50, 2, 100, Fx::Inflict(Status::Daze, 35), "Clatters about the ears. May daze."),
    m("Tiptoe", Gloom, 38, 1, 100, Fx::First, "Arrives a step ahead of its shadow."),
    m("Hearth Nap", Ember, 0, 3, 100, Fx::Mend(45), "Dozes by its own warmth to mend."), // 100
    m("Wink", Glow, 36, 1, 100, Fx::First, "Gone and back in a twinkle."),
    m("Trickle Charge", Spark, 0, 3, 100, Fx::Mend(45), "Tops itself up to mend wounds."),
    m("Kettle Steam", Tide, 52, 2, 95, Fx::Inflict(Status::Scorch, 40), "Whistling steam that often scorches."),
    m("Bedrock", Stone, 0, 3, 100, Fx::Mend(45), "Sits very still to mend wounds."),
];

pub struct Species {
    pub name: &'static str,
    pub ty: Ty,
    pub ty2: Option<Ty>,
    pub traits: [Trait; 2],
    /// hp, attack, guard, speed
    pub base: [i32; 4],
    pub evo: Option<(u8, u16)>,
    /// Other forms a heartstone can bring out: (item, species).
    pub alt: Vec<(usize, u16)>,
    pub learn: Vec<(u8, u8)>,
    pub catch: u32,
    pub note: &'static str,
}
type Hand = (&'static str, Ty, [i32; 4], Option<(u8, u16)>, &'static [(u8, u8)], u32, &'static str);
const fn s(
    name: &'static str,
    ty: Ty,
    base: [i32; 4],
    evo: Option<(u8, u16)>,
    learn: &'static [(u8, u8)],
    catch: u32,
    note: &'static str,
) -> Hand {
    (name, ty, base, evo, learn, catch, note)
}

/// Every kin: the hand-drawn fifty, then the roster built from the creature kit.
pub static SPECIES: LazyLock<Vec<Species>> = LazyLock::new(|| {
    let mut v: Vec<Species> = HAND
        .iter()
        .zip(MAKEUP)
        .map(|(h, m)| Species {
            name: h.0,
            ty: h.1,
            ty2: m.0,
            traits: [m.1, m.2],
            base: h.2,
            evo: h.3,
            alt: vec![],
            learn: h.4.to_vec(),
            catch: h.5,
            note: h.6,
        })
        .collect();
    let mut from = 0; // level at which the row above blazes up into this one
    for (i, r) in ROSTER.iter().enumerate() {
        let id = HAND.len() + i;
        let total = [0, 192, 238, 284, 318, 340][r.tier as usize] as f32;
        let share = match r.role {
            Role::Even => [1.05, 1.0, 1.0, 0.95],
            Role::Swift => [0.92, 1.0, 0.85, 1.23],
            Role::Fierce => [1.02, 1.22, 0.95, 0.81],
            Role::Sturdy => [1.05, 0.92, 1.35, 0.68],
            Role::Hearty => [1.38, 0.95, 1.02, 0.65],
            Role::Glass => [0.85, 1.22, 0.75, 1.18],
        };
        let base = std::array::from_fn(|j| (total / 4.0 * share[j]) as i32 + (id * 7 + j * 5) as i32 % 5 - 2);
        let (a, b) = (trait_pool(r.ty), trait_pool(r.ty2.unwrap_or(r.ty)));
        let first = a[id % 4];
        let second = *b.iter().cycle().skip(id / 4 % 4 + 1).find(|t| **t != first).unwrap();
        v.push(Species {
            name: r.name,
            ty: r.ty,
            ty2: r.ty2,
            traits: [first, second],
            base,
            evo: (r.up > 0).then_some((r.up, (id + 1) as u16)),
            alt: vec![],
            learn: study(id, r.ty, r.ty2.unwrap_or(r.ty), from),
            catch: [0, 68, 45, 28, 15, 14][r.tier as usize],
            note: r.note,
        });
        from = r.up;
    }
    for &(from, stone, to) in HEARTS {
        v[from].alt.push((stone, to));
    }
    v
});

/// Heartstone changes: (from, stone, into).
#[rustfmt::skip]
const HEARTS: &[(usize, usize, u16)] = &[
    (72, COALHEART, 141), (72, DAYHEART, 246), (206, BOLTHEART, 184), (192, GALEHEART, 193), (98, NIGHTHEART, 234),
    (181, CRAGHEART, 227), (183, NIGHTHEART, 229),
    (110, FERNHEART, 224), (51, CRAGHEART, 173), (51, NIGHTHEART, 196), (164, DAYHEART, 201), (119, COALHEART, 212),
    (114, COALHEART, 240), (210, NIGHTHEART, 236), (174, BOLTHEART, 242),
    (84, DAYHEART, 249), (169, COALHEART, 218), (42, RILLHEART, 150), (122, FERNHEART, 91), (18, GALEHEART, 157),
    (59, RILLHEART, 187), (34, BOLTHEART, 238),
];

fn trait_pool(t: Ty) -> [Trait; 4] {
    match t {
        Plain => [Lucky, Steadfast, Quickstep, Hoarder],
        Moss => [Spiny, WindRider, Patient, DewDrinker],
        Ember => [HotTouch, SunRunner, Kindled, Sunbringer],
        Tide => [DewDrinker, Rainbringer, Frugal, Unshaken],
        Gale => [WindRider, Windcaller, Quickstep, Lucky],
        Stone => [RoundShell, Unshaken, Spiny, Steadfast],
        Spark => [Quickstep, Hoarder, Kindled, Rainbringer],
        Gloom => [FogBorn, Fogweaver, MirrorHide, Lucky],
        Glow => [Sunbringer, MirrorHide, Kindled, Frugal],
    }
}
/// Moves by type: free, quick or cheap, middling, clever, mighty, ultimate.
fn school(t: Ty) -> [&'static [u8]; 6] {
    match t {
        Plain => [&[0, 1], &[92], &[4, 53], &[2, 3, 94], &[93, 53], &[95, 59]],
        Moss => [&[5], &[60, 7], &[6, 47], &[9, 62, 10], &[8, 57, 61], &[63]],
        Ember => [&[11], &[43, 64], &[12, 49], &[14, 66, 38], &[13, 65], &[67]],
        Tide => [&[15], &[42, 18, 58], &[16, 68], &[39, 70, 45], &[17, 69], &[71]],
        Gale => [&[19], &[72], &[20, 73], &[22, 40, 74], &[21, 48], &[75]],
        Stone => [&[23], &[76, 78], &[24, 46], &[50, 2], &[25, 77], &[79]],
        Spark => [&[26], &[80], &[27, 55], &[29, 44, 82], &[28, 81], &[83]],
        Gloom => [&[30], &[54, 33, 84], &[85, 84], &[31, 51, 41, 86], &[32], &[87]],
        Glow => [&[34], &[88], &[35, 56], &[52, 90, 37, 38], &[36, 89], &[91]],
    }
}
/// What a roster kin learns, and when. `from` is the level it blazed up at, or 0 for a first form.
fn study(id: usize, a: Ty, b: Ty, from: u8) -> Vec<(u8, u8)> {
    let (x, y) = (school(a), school(b));
    let pick = |s: &[u8], k: usize| s[(id / 3 + k) % s.len()];
    let w = (id % 3) as u8;
    if from == 0 {
        vec![
            (1, pick(school(Plain)[0], id)),
            (1 + w, pick(x[0], 0)),
            (6 + w, pick(x[1], 0)),
            (9 + w, pick(x[3], 0)),
            (13 + w, pick(y[2], 1)),
            (18 + w, pick(x[2], 0)),
            (22 + w, pick(y[3], 1)),
            (27 + w, pick(x[4], 0)),
            (33 + w, pick(y[4], 1)),
            (40 + w, pick(x[5], 0)),
        ]
    } else {
        vec![
            (from + 1, pick(y[2], 0)),
            (from + 4 + w, pick(x[4], 1)),
            (from + 8 + w, pick(y[3], 0)),
            (from + 12 + w, pick(y[5], 0)),
        ]
    }
}

#[rustfmt::skip]
const HAND: &[Hand] = &[
    s("Cobbin", Stone, [54,48,58,38], Some((14,1)), &[(1,0),(1,23),(6,2),(9,24),(13,3)], 45,
        "It gathers river cobbles for its back and is terribly proud of the arrangement."),
    s("Cairnox", Stone, [76,72,82,42], None, &[(16,4),(20,25),(24,2)], 25,
        "Travellers once followed Cairnox over the fells. Each stone on its back marks a journey."),
    s("Crickle", Spark, [46,52,42,62], Some((14,3)), &[(1,1),(1,26),(6,29),(9,27),(13,3)], 45,
        "Fiddles its legs to make sparks. The tune is always slightly flat."),
    s("Boltrill", Spark, [64,76,56,82], None, &[(16,1),(20,28),(24,35)], 25,
        "Its bow draws lightning down in time with the music. Never clap off-beat."),
    s("Tuffet", Gale, [50,50,46,56], Some((14,5)), &[(1,0),(1,19),(6,22),(9,20),(13,3)], 45,
        "Wears a scrap of cloud as a scarf. It rains a little when the chick is sad."),
    s("Galemantle", Gale, [70,74,60,76], None, &[(16,2),(20,21),(24,37)], 25,
        "It spreads its cloak of storm cloud over smaller birds in bad weather."),
    s("Thistlepip", Moss, [44,46,40,50], Some((13,7)), &[(1,0),(3,5),(7,1),(10,6)], 85,
        "Naps inside thistle blooms. Pickers have learned to knock first."),
    s("Brambadger", Moss, [70,72,66,50], None, &[(14,3),(18,8),(22,7)], 40,
        "Its mane fruits in autumn. It shares the berries, but only if asked nicely."),
    s("Loamling", Moss, [56,40,60,24], Some((16,9)), &[(1,5),(5,2),(8,7),(12,9)], 70,
        "Whatever is planted in its shell grows, including things nobody planted."),
    s("Bowerback", Moss, [92,60,82,28], None, &[(17,10),(21,8)], 30,
        "A whole orchard rides on its shell. Beekeepers follow it politely."),
    s("Rillet", Tide, [50,48,46,54], Some((15,11)), &[(1,0),(3,15),(7,18),(11,16)], 70,
        "The lamp on its tail guides minnows home through dark water."),
    s("Weirwyrm", Tide, [74,72,64,66], None, &[(16,3),(20,17),(25,37)], 25,
        "It curls around old sluice gates and minds the level of the river."),
    s("Ashlet", Ember, [44,54,42,54], Some((15,13)), &[(1,0),(3,11),(7,14),(11,12)], 70,
        "Hatches from coals left in a hearth overnight. Expects breakfast."),
    s("Kilnhen", Ember, [74,74,66,48], None, &[(16,2),(20,13)], 30,
        "Bakes a small loaf in its belly each morning. The crust is excellent."),
    s("Dimlet", Gloom, [46,48,46,46], Some((15,15)), &[(1,0),(4,30),(8,31),(11,33)], 75,
        "Swaddles itself in scraps of evening to stay cosy."),
    s("Gloamoth", Gloom, [64,72,56,78], None, &[(16,9),(20,32)], 30,
        "The lamps on its wings look like windows. Lost walkers find that comforting."),
    s("Glimble", Glow, [54,48,52,40], Some((17,17)), &[(1,0),(4,34),(9,35),(13,2)], 60,
        "Drifts along at knee height, humming. It is ticklish underneath."),
    s("Lumedusa", Glow, [82,68,68,52], None, &[(18,37),(21,36)], 25,
        "Old halls hung them from the rafters by invitation. They liked the dancing."),
    s("Kytling", Gale, [48,56,44,70], None, &[(1,0),(4,19),(9,20),(14,22),(19,21)], 60,
        "A kite that got away and never stopped being pleased about it."),
    s("Druzel", Stone, [52,54,72,30], None, &[(1,0),(5,23),(9,2),(12,24),(20,25)], 55,
        "Taps on cave walls and listens. The crystals ring back with gossip."),
    s("Barnabub", Tide, [60,56,72,34], None, &[(1,0),(5,15),(10,2),(13,16),(20,17)], 55,
        "Moved into a bell buoy and rings it whenever company calls."),
    s("Waxipede", Ember, [58,64,48,44], None, &[(1,0),(5,11),(9,14),(12,12),(20,13)], 50,
        "Each segment burns at its own pace. It only counts birthdays by the tallest."),
    s("Ampibbit", Spark, [64,60,56,46], None, &[(1,0),(5,26),(10,29),(13,27),(20,28)], 50,
        "Its throat charges as it croaks. A full chorus can light a harbour."),
    s("Hushling", Gloom, [50,58,46,58], None, &[(1,30),(8,33),(14,31),(20,32)], 45,
        "A scrap of fog that forgot what it was lost from. Fond of warm pockets."),
    s("Umbrahart", Gloom, [138,76,72,60], None, &[(1,30),(1,33),(1,31),(1,32)], 0,
        "The heart of the Hush. Its antler lamps have been dark for a hundred years."),
    s("Dawnhart", Glow, [90,82,72,72], None, &[(1,34),(1,35),(1,37),(1,36)], 20,
        "Where it walks at first light, the frost forgets to settle."),
    s("Truffin", Moss, [54,46,48,40], Some((16,27)), &[(1,0),(3,5),(7,9),(11,47)], 70,
        "Roots about for truffles and is always surprised to find the one on its own head."),
    s("Mycoboar", Moss, [84,74,70,46], None, &[(16,54),(20,57),(24,53)], 30,
        "The mushrooms on its back glow when it is pleased. A forest at night is full of pleased boars."),
    s("Drizzlamb", Tide, [50,42,50,50], Some((17,29)), &[(1,0),(3,15),(7,39),(11,18),(14,20)], 60,
        "A lamb that wandered into a raincloud and came out wearing it."),
    s("Nimbram", Tide, [78,64,72,62], None, &[(17,45),(20,44),(24,17)], 25,
        "Farmers leave gates open for Nimbram in dry summers and close them again quickly."),
    s("Matchit", Ember, [44,54,40,62], Some((16,31)), &[(1,1),(3,11),(7,43),(11,49)], 65,
        "Strikes its tail on tree bark. Woodland kin have asked it, kindly, to stop."),
    s("Bonfurl", Ember, [64,78,54,86], None, &[(17,48),(20,38),(24,13)], 25,
        "Glides from hilltop to hilltop at midsummer, lighting each bonfire as it lands."),
    s("Tickadee", Gale, [44,50,46,64], Some((18,33)), &[(1,19),(4,26),(8,29),(12,20)], 60,
        "Someone built the first one. Nobody knows who built the rest."),
    s("Belfrey", Gale, [72,66,68,70], None, &[(18,44),(21,48),(25,28)], 25,
        "It strikes the hour from inside its own chest. Never late, never sorry."),
    s("Pewterpup", Stone, [54,54,60,42], Some((18,35)), &[(1,0),(4,23),(8,2),(12,46)], 60,
        "Rusts a little when left out in the rain, and sulks until polished."),
    s("Forgehound", Stone, [78,82,78,56], None, &[(18,12),(21,50),(25,25)], 25,
        "Blacksmiths once shared their fires with it. It still brings them horseshoes."),
    s("Blotlet", Gloom, [48,50,44,56], Some((18,37)), &[(1,0),(4,30),(8,54),(12,58)], 60,
        "Leaves a small neat puddle wherever it naps. Some of them look like maps."),
    s("Quillpus", Gloom, [72,74,62,64], None, &[(18,41),(21,17),(25,32)], 25,
        "Has written nine books and lent out all of them. It remembers who has which."),
    s("Wickub", Glow, [52,54,48,54], Some((20,39)), &[(1,0),(4,34),(9,3),(13,56)], 50,
        "Its tuft goes out when it sneezes. It pretends not to notice."),
    s("Chandelion", Glow, [80,82,68,68], None, &[(20,38),(23,12),(27,36)], 20,
        "Great halls were built tall so that Chandelion could sit in them comfortably."),
    s("Sedgeling", Moss, [48,48,44,56], Some((17,41)), &[(1,19),(4,15),(8,5),(12,47)], 65,
        "Stands very still and believes that makes it a reed. The fish are not so sure."),
    s("Herondell", Moss, [72,72,60,70], None, &[(17,42),(20,10),(24,57)], 25,
        "Ducklings nest among its feathers. It walks carefully all spring."),
    s("Steepotter", Tide, [66,58,62,54], None, &[(1,15),(5,43),(10,37),(15,16),(20,45)], 45,
        "It will not discuss anything important until the tea has steeped."),
    s("Dustbun", Gloom, [46,50,44,72], None, &[(1,1),(5,30),(9,22),(13,51),(18,33)], 60,
        "Lives under wardrobes. Multiplies when nobody is looking."),
    s("Cawlico", Gloom, [58,66,50,68], None, &[(1,30),(6,19),(10,31),(15,20),(20,59)], 50,
        "Sewn from the scraps of nine scarecrows. It holds no grudges, but it does remember."),
    s("Geminnow", Stone, [50,60,64,60], None, &[(1,15),(6,23),(11,56),(16,42),(21,24)], 45,
        "Cut like a jewel and twice as vain. Always turns its best facet to the light."),
    s("Thrumbee", Spark, [56,62,50,66], None, &[(1,26),(6,5),(10,55),(15,57),(20,28)], 50,
        "The hum of one can light a reading lamp. A hive could run a tram."),
    s("Menhirk", Stone, [90,64,88,20], None, &[(1,23),(6,50),(12,34),(17,56),(22,25)], 35,
        "It stood in one place for four thousand years and then thought better of it."),
    s("Auroryx", Glow, [84,84,74,88], None, &[(1,34),(1,48),(1,56),(1,40),(26,36)], 18,
        "Seen on the high fell on the coldest nights, running just ahead of the lights."),
    s("Fathomaw", Tide, [110,88,82,44], None, &[(1,15),(1,58),(1,54),(1,45),(1,41),(28,17)], 18,
        "It swallowed a lighthouse lamp so the deep would have one too."),
];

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
use Trait::*;
/// Second type and the two possible traits, by species.
#[rustfmt::skip]
const MAKEUP: &[(Option<Ty>, Trait, Trait)] = &[
    (None, RoundShell, Spiny), (Some(Ember), RoundShell, Steadfast), (None, Quickstep, Kindled),
    (None, Lucky, Rainbringer), (None, WindRider, Kindled), (Some(Tide), WindRider, Rainbringer),
    (None, Spiny, Lucky), (Some(Stone), Spiny, Unshaken), (None, RoundShell, Patient),
    (Some(Stone), DewDrinker, RoundShell), (None, DewDrinker, Kindled), (Some(Gale), DewDrinker, Unshaken),
    (None, HotTouch, Kindled), (Some(Stone), HotTouch, Sunbringer), (None, FogBorn, Hoarder),
    (Some(Gale), FogBorn, Lucky), (None, Patient, MirrorHide), (Some(Tide), MirrorHide, Sunbringer),
    (None, WindRider, Windcaller), (Some(Glow), Steadfast, MirrorHide), (Some(Stone), RoundShell, DewDrinker),
    (Some(Glow), Kindled, HotTouch), (Some(Tide), Rainbringer, Frugal), (None, FogBorn, Fogweaver),
    (None, Fogweaver, Fogweaver), (None, Sunbringer, Steadfast),
    (Some(Gloom), Hoarder, Patient), (Some(Gloom), Hoarder, Spiny), (Some(Gale), Rainbringer, DewDrinker),
    (Some(Gale), Rainbringer, Unshaken), (None, Quickstep, HotTouch), (Some(Gale), SunRunner, HotTouch),
    (Some(Spark), Quickstep, Windcaller), (Some(Spark), Windcaller, Steadfast), (None, Steadfast, Kindled),
    (Some(Ember), Steadfast, HotTouch), (Some(Tide), FogBorn, Frugal), (Some(Tide), Frugal, Fogweaver),
    (None, SunRunner, Kindled), (Some(Ember), Sunbringer, SunRunner), (Some(Tide), Patient, DewDrinker),
    (Some(Tide), DewDrinker, WindRider), (Some(Ember), HotTouch, Patient), (Some(Gale), Quickstep, FogBorn),
    (Some(Gale), Lucky, MirrorHide), (Some(Tide), MirrorHide, Lucky), (Some(Moss), Hoarder, WindRider),
    (Some(Glow), Unshaken, RoundShell), (Some(Gale), Windcaller, SunRunner), (Some(Gloom), Fogweaver, Hoarder),
];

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

pub struct Charm {
    pub name: &'static str,
    pub desc: &'static str,
    pub mats: [i32; 4],
}
const fn ch(name: &'static str, desc: &'static str, mats: [i32; 4]) -> Charm {
    Charm { name, desc, mats }
}
pub const WARM_STONE: u8 = 1;
pub const THORN_BAND: u8 = 2;
pub const SWIFT_BELL: u8 = 3;
pub const OAK_BUTTON: u8 = 4;
pub const WHETSTONE: u8 = 5;
pub const FOCUS_KNOT: u8 = 6;
pub const LAST_WICK: u8 = 7;
pub const PRISM: u8 = 8;
pub const RIBBON: u8 = 9;
pub const LOCKET: u8 = 10;
pub const VANE: u8 = 11;
pub const CLOVER: u8 = 12;
#[rustfmt::skip]
pub const CHARMS: &[Charm] = &[
    ch("No charm", "Nothing held.", [0; 4]),
    ch("Warm Stone", "Mends a little HP every turn.", [2, 5, 0, 3]),
    ch("Thorn Band", "Attackers are hurt when they strike.", [6, 0, 0, 3]),
    ch("Swift Bell", "Speed up by a fifth.", [0, 2, 6, 0]),
    ch("Oak Button", "Guard up by a fifth.", [4, 0, 0, 5]),
    ch("Whetstone", "Attack up by a sixth.", [0, 4, 0, 6]),
    ch("Focus Knot", "Comes in with 1 extra Focus.", [4, 0, 5, 0]),
    ch("Last Wick", "Survives one knockout blow from full HP.", [3, 6, 0, 3]),
    ch("Prism Shard", "Strong match-ups hit a fifth harder.", [0, 0, 5, 6]),
    ch("Clear Ribbon", "Shrugs off the first status each time in.", [5, 0, 5, 0]),
    ch("Glow Locket", "Gains half again as much glow.", [5, 5, 5, 5]),
    ch("Weather Vane", "Weather it calls lasts far longer.", [0, 3, 6, 2]),
    ch("Clover Pin", "Brilliant hits land more often.", [7, 0, 3, 0]),
];
pub const MATS: [&str; 4] = ["Petal", "Cinder", "Shell", "Shard"];
/// Which crafting material a type leaves behind.
pub fn mat_of(t: Ty) -> usize {
    match t {
        Moss | Glow | Plain => 0,
        Ember | Spark => 1,
        Tide | Gale => 2,
        Stone | Gloom => 3,
    }
}
/// Item recipes: item, how many it makes, materials.
pub const RECIPES: &[(usize, i32, [i32; 4])] = &[
    (DEW, 2, [2, 0, 1, 0]),
    (HONEY, 1, [3, 0, 1, 0]),
    (BALM, 2, [2, 0, 2, 0]),
    (EMBERSEED, 1, [2, 4, 0, 1]),
    (LANTERN, 3, [2, 2, 0, 0]),
    (BRIGHT, 1, [0, 2, 0, 3]),
];

pub enum Goal {
    Bring(usize, i32),
    Befriend(u16),
    Friends(usize),
    Defeat(Ty, i32),
    Blaze(i32),
}
pub enum Prize {
    Item(usize, i32),
    Charm(u8),
}
pub struct Quest {
    pub name: &'static str,
    pub place: &'static str,
    pub ask: &'static str,
    pub goal: Goal,
    pub done: &'static str,
    pub prize: Prize,
    pub coins: i32,
}
pub const QUESTS: &[Quest] = &[
    Quest {
        name: "Thistle Tea",
        place: "Fernway",
        ask: "My tea has gone weak as rain. Would you bring me 4 Petals? Moss and Glow kin leave them behind.",
        goal: Goal::Bring(0, 4),
        done: "Oh, that's a proper brew! Here, take some honey for the road.",
        prize: Prize::Item(HONEY, 3),
        coins: 60,
    },
    Quest {
        name: "Night Light",
        place: "Mossmere",
        ask: "My little one can't sleep without a night light. Befriend a Dimlet and show us how you did it?",
        goal: Goal::Befriend(14),
        done: "Look at it snuggle in! You must take this knot. I tied it while I waited.",
        prize: Prize::Charm(FOCUS_KNOT),
        coins: 80,
    },
    Quest {
        name: "Stone Practice",
        place: "Kilnrow",
        ask: "I grind blades, but there's no challenge left. Best 6 Stone kin, then tell me about it.",
        goal: Goal::Defeat(Stone, 6),
        done: "Six! I can hear it in your voice. Take my second-best whetstone.",
        prize: Prize::Charm(WHETSTONE),
        coins: 120,
    },
    Quest {
        name: "Cold Ovens",
        place: "Kilnrow",
        ask: "The bakery ovens keep dying. 6 Cinders would see us through the week.",
        goal: Goal::Bring(1, 6),
        done: "Feel that heat! This stone's been in the oven forty years. It never cools now.",
        prize: Prize::Charm(WARM_STONE),
        coins: 100,
    },
    Quest {
        name: "Ten Friends",
        place: "Mossmere Hearth",
        ask: "I keep a guest book for kin. Befriend 10 different kinds and I'll put you on the first page.",
        goal: Goal::Friends(10),
        done: "Ten names, ten pawprints. These lanterns are for the next ten.",
        prize: Prize::Item(BRIGHT, 5),
        coins: 150,
    },
    Quest {
        name: "Storm Study",
        place: "Gullstep Shore",
        ask: "I'm charting how storms move. Best 5 Spark kin so I can watch the sky while you do.",
        goal: Goal::Defeat(Spark, 5),
        done: "Marvellous readings! Take my spare vane. The weather will listen to you now.",
        prize: Prize::Charm(VANE),
        coins: 160,
    },
    Quest {
        name: "Growing Up",
        place: "Saltspire",
        ask: "I paint kin at the moment they blaze up. Help 3 of yours do it and describe each one to me.",
        goal: Goal::Blaze(3),
        done: "Hold still, I'm getting the last one down... There. This locket held my first sketch.",
        prize: Prize::Charm(LOCKET),
        coins: 200,
    },
    Quest {
        name: "The Lost Lamb",
        place: "Whisperwood",
        ask: "One of my flock walked into a cloud and never walked out. If you befriend a Drizzlamb, I'll know it's \
            safe.",
        goal: Goal::Befriend(28),
        done: "That's her! She likes you better. That's all right. Take my coat button to remember us.",
        prize: Prize::Charm(OAK_BUTTON),
        coins: 120,
    },
    Quest {
        name: "Echoes Below",
        place: "Sunken Vault",
        ask: "The shadows down here repeat everything I say. Best 8 Gloom kin and maybe I'll get some peace.",
        goal: Goal::Defeat(Gloom, 8),
        done: "...Hello? Hello! No echo! Here, I chipped this off the ceiling.",
        prize: Prize::Charm(PRISM),
        coins: 300,
    },
    Quest {
        name: "Island Naturalist",
        place: "Wickhollow",
        ask: "My life's work is a book of every kin on Tarnholm. I've drawn four. Could you befriend 30 kinds?",
        goal: Goal::Friends(30),
        done: "Thirty! I shall need a bigger book. This wick has never once gone out. It's yours.",
        prize: Prize::Charm(LAST_WICK),
        coins: 800,
    },
];

pub struct Item {
    pub name: &'static str,
    pub price: i32,
    pub desc: &'static str,
}
const fn it(name: &'static str, price: i32, desc: &'static str) -> Item {
    Item { name, price, desc }
}
pub const DEW: usize = 0;
pub const HONEY: usize = 1;
pub const BALM: usize = 2;
pub const EMBERSEED: usize = 3;
pub const LANTERN: usize = 4;
pub const BRIGHT: usize = 5;
pub const FERNHEART: usize = 6;
pub const COALHEART: usize = 7;
pub const RILLHEART: usize = 8;
pub const GALEHEART: usize = 9;
pub const CRAGHEART: usize = 10;
pub const BOLTHEART: usize = 11;
pub const NIGHTHEART: usize = 12;
pub const DAYHEART: usize = 13;
pub const N_ITEMS: usize = 14;
/// Items that make sense in the middle of a battle come first.
pub const N_BATTLE: usize = 6;
#[rustfmt::skip]
pub const ITEMS: &[Item] = &[
    it("Dewdrop", 60, "Restores 25 HP to one kin."),
    it("Honeyglow", 180, "Restores 70 HP to one kin."),
    it("Clear Balm", 80, "Cures scorch, chill, snooze and daze."),
    it("Emberseed", 300, "Rekindles a guttered kin with half its HP."),
    it("Paper Lantern", 80, "Offer it to a wild kin to befriend it. Works best on tired kin."),
    it("Glass Lantern", 220, "A brighter invitation. Wild kin find it hard to refuse."),
    it("Fern Heart", 1800, "A heartstone as green as deep woods. Certain kin blaze up into something new near it."),
    it("Coal Heart", 1800, "A heartstone that never cools. Certain kin blaze up into something new near it."),
    it("Rill Heart", 1800, "A heartstone with water moving inside. Certain kin blaze up into something new near it."),
    it("Gale Heart", 1800, "A heartstone that hums in the wind. Certain kin blaze up into something new near it."),
    it("Crag Heart", 1800, "A heartstone heavier than it looks. Certain kin blaze up into something new near it."),
    it("Bolt Heart", 1800, "A heartstone that snaps at your fingers. Certain kin blaze up into something new near it."),
    it("Night Heart", 1800, "A heartstone that drinks the light. Certain kin blaze up into something new near it."),
    it("Day Heart", 1800, "A heartstone that is always warm. Certain kin blaze up into something new near it."),
];

/// Overworld costume: hat/hair, coat, skin, trousers. The top byte of the first says how hair and hat are cut.
pub type Look = [u32; 4];
pub mod look {
    use super::Look;
    pub const HERO: Look = [0x3d4f8f, 0xe0a030, 0xf2c69c, 0x4a3f66];
    pub const ELDER: Look = [0xe8e4f0, 0x7a5fa0, 0xe0b08a, 0x4a3f66];
    pub const MOSS: Look = [0x7a4a30, 0x4f9a58, 0xc98f68, 0x4a4a3a];
    pub const MINER: Look = [0xf0c040, 0x9a5a48, 0xd8a078, 0x3f3f55];
    pub const SAILOR: Look = [0xf4f4f4, 0x3f7fc0, 0x9a6a4a, 0x2f3f66];
    pub const ROSE: Look = [0xb04a3a, 0xe87f9a, 0xf4cda8, 0x6a4a70];
    pub const INDIGO: Look = [0x2a2448, 0x5f6fc0, 0x7a5038, 0x3a3560];
    pub const KEEPER: Look = [0xd8b060, 0x3f8f8a, 0xe8b890, 0x5a4a40];

    // Cuts for new people: `look::wear(look::BUN, [hair, coat, skin, trousers])`. SHORT is plain short hair.
    pub const SHORT: u32 = 0;
    pub const CAP: u32 = 1;
    pub const HARD: u32 = 2;
    pub const HOOD: u32 = 3;
    pub const LONG: u32 = 4;
    pub const BUN: u32 = 5;
    pub(crate) const PINT: u32 = 6;
    const RED: u32 = 7;
    const SEA: u32 = 8;
    const MUSTARD: u32 = 9;
    pub(crate) const ADA_CUT: u32 = 10;
    pub(crate) const SATCHEL: u32 = 11;
    pub(crate) const SATCHEL_BASKET: u32 = 12;
    pub const fn wear(cut: u32, l: Look) -> Look {
        [l[0] & 0xffffff | cut << 24, l[1], l[2], l[3]]
    }
    /// A look's cut and its plain colours.
    pub(crate) fn cut(l: Look) -> (u32, Look) {
        let old = match l {
            SAILOR => CAP,
            MINER => HARD,
            INDIGO => HOOD,
            ROSE => LONG,
            ELDER => BUN,
            _ => l[0] >> 24,
        };
        (old, [l[0] & 0xffffff, l[1], l[2], l[3]])
    }
    /// The coloured band on a Peck's basket.
    pub(crate) fn band(cut: u32) -> Option<u32> {
        match cut {
            RED => Some(0xc8453c),
            SEA => Some(0x3f86b8),
            MUSTARD => Some(0xe0b030),
            _ => None,
        }
    }

    // The Bushel. A Pint's hair is hidden, so vary skin with `pint`.
    const SACKING: u32 = 0x8a7a58;
    pub const fn pint(skin: u32) -> Look {
        wear(PINT, [0x6a4a34, SACKING, skin, 0x3a3444])
    }
    pub const TIBB: Look = wear(RED, [0x5a5a66, SACKING, 0xf0c8a4, 0x3a3444]);
    pub const SKERRY: Look = wear(SEA, [0x2f2a3a, SACKING, 0x9a6a4a, 0x2f3f55]);
    pub const SPRAKE: Look = wear(MUSTARD, [0x9a4a2a, SACKING, 0xe8b890, 0x3a3444]);
    pub const ADA: Look = wear(ADA_CUT, [0xa6a4b0, 0x6f3f68, 0xe6b894, 0x4a3f56]);
    pub const CORRIE: Look = wear(SATCHEL, [0xd9b878, 0x4f8f5c, 0xf2c8a0, 0x54463c]);
    pub const CORRIE_BASKET: Look = wear(SATCHEL_BASKET, [0xd9b878, 0x4f8f5c, 0xf2c8a0, 0x54463c]);
}

pub struct Keeper {
    pub name: &'static str,
    pub look: Look,
    pub intro: &'static str,
    pub beaten: &'static str,
    pub after: &'static str,
    pub pay: i32,
    pub skill: u32,
    pub team: &'static [(u16, u8)],
    pub beacon: Option<usize>,
}
pub const KEEPERS: &[Keeper] = &[
    Keeper {
        name: "Rambler Odd",
        look: look::KEEPER,
        intro: "Hold up! That lantern is brand new. Let's see how it burns!",
        beaten: "Ha! Bright as a button.",
        after: "Weaken a wild kin first, then offer a lantern. Tired kin like the company.",
        pay: 90,
        skill: 20,
        team: &[(6, 4)],
        beacon: None,
    },
    Keeper {
        name: "Picker Wren",
        look: look::ROSE,
        intro: "These thistles are mine! Well, theirs. We'll defend them anyway!",
        beaten: "Pricked my own thumb.",
        after: "Brace when a big hit is coming. You take half, and gather Focus too.",
        pay: 110,
        skill: 25,
        team: &[(10, 5), (6, 5)],
        beacon: None,
    },
    Keeper {
        name: "Warden Brindle",
        look: look::MOSS,
        intro: "I'm Brindle, Warden of the Moss Light. The Hush took my flame, and I've been too scared to climb \
            back up. Show me your light is stronger than my fear!",
        beaten: "...Oh. It's warm. I'd forgotten.",
        after: "The Moss Light is yours to thank. Prune clears the brambles, and Shine clears the dark in Cinder \
            Hollow. Mind your toes!",
        pay: 400,
        skill: 70,
        team: &[(26, 11), (40, 11), (8, 11), (6, 12)],
        beacon: Some(0),
    },
    Keeper {
        name: "Digger Tam",
        look: look::MINER,
        intro: "Who's there? Oh, a lamplighter! I've been fighting my own shadow for an hour.",
        beaten: "Right. You're definitely not my shadow.",
        after: "Druzel hate a splash of water. So do I, come to think of it.",
        pay: 180,
        skill: 35,
        team: &[(19, 9), (12, 9)],
        beacon: None,
    },
    Keeper {
        name: "Digger Ossie",
        look: look::MINER,
        intro: "Careful! One spark down here and... actually, sparks are great. Have some!",
        beaten: "Fizzled out.",
        after: "Kilnrow's just past the ridge. Follow the smell of bread.",
        pay: 200,
        skill: 40,
        team: &[(21, 11), (2, 10)],
        beacon: None,
    },
    Keeper {
        name: "Warden Sable",
        look: look::INDIGO,
        intro:
            "Sable, Warden of the Kiln Light. A flame without fuel is only a wish. What do YOU burn for, lamplighter?",
        beaten: "Hah! That's the good stuff. That's oak.",
        after: "Two beacons lit. Crumble sees to rocks, Fly sees to Nana Tallow. The sea is south, and louder than \
            you remember.",
        pay: 700,
        skill: 78,
        team: &[(34, 17), (19, 17), (13, 18), (35, 18)],
        beacon: Some(1),
    },
    Keeper {
        name: "Netmender Iola",
        look: look::SAILOR,
        intro: "Tide's out, so I've time for a bout!",
        beaten: "Swept clean off my feet.",
        after: "Barnabub ring before a storm. Mine's been ringing all week.",
        pay: 260,
        skill: 50,
        team: &[(20, 15), (10, 14)],
        beacon: None,
    },
    Keeper {
        name: "Kiteflyer Pim",
        look: look::ROSE,
        intro: "My kite says you look strong. My kite is an excellent judge!",
        beaten: "My kite would like a rematch. Later.",
        after: "Kytling are fast, but one good spark brings them down.",
        pay: 280,
        skill: 50,
        team: &[(18, 16), (4, 14), (18, 16)],
        beacon: None,
    },
    Keeper {
        name: "Warden Marlo",
        look: look::SAILOR,
        intro: "Marlo, Warden of the Salt Light. My sister sailed into the Hush. I kept no light to guide her home. \
            If you can beat me, light it for her.",
        beaten: "There. She'll see that from anywhere.",
        after: "The causeway runs north, and the old Tallow Light stands at the end. That's where the Hush sleeps. \
            Swim if you must.",
        pay: 1000,
        skill: 90,
        team: &[(20, 21), (37, 21), (22, 22), (11, 24)],
        beacon: Some(2),
    },
    Keeper {
        name: "Lost Lamplighter",
        look: look::INDIGO,
        intro: "I came to end the Hush, years ago. Now I only walk in circles. Turn back, or prove you won't join me!",
        beaten: "...I remember the way home now.",
        after: "It isn't wicked, you know. The Hush. It's just very, very lonely.",
        pay: 400,
        skill: 70,
        team: &[(23, 20), (44, 20), (23, 20), (16, 21)],
        beacon: None,
    },
    Keeper {
        name: "Forager Hazel",
        look: look::MOSS,
        intro: "Shh! You'll scare the mushrooms. Never mind, now you have to battle me.",
        beaten: "The mushrooms saw everything.",
        after: "Watch for reactions. Chill something, then hit it with Stone. Crack!",
        pay: 200,
        skill: 45,
        team: &[(26, 11), (40, 11), (14, 12)],
        beacon: None,
    },
    Keeper {
        name: "Woodcarver Finn",
        look: look::KEEPER,
        intro: "I whittle kin all day. Let me see how yours is put together!",
        beaten: "Better joinery than mine.",
        after: "Every kin is born with one of two traits. It's worth meeting the same sort twice.",
        pay: 220,
        skill: 50,
        team: &[(30, 12), (6, 13)],
        beacon: None,
    },
    Keeper {
        name: "Climber Bram",
        look: look::MINER,
        intro: "Air's thin up here! Good. Fewer excuses.",
        beaten: "I'll blame the altitude anyway.",
        after: "In high wind, Gale kin fly and Stone kin sulk.",
        pay: 320,
        skill: 60,
        team: &[(34, 17), (32, 17), (47, 18)],
        beacon: None,
    },
    Keeper {
        name: "Skywatcher Una",
        look: look::ELDER,
        intro: "The lights came down to the summit last night. Prove you'll be gentle with them.",
        beaten: "Yes. You'll do.",
        after: "Something runs up here when it's coldest. Don't chase. Just hold up your lantern.",
        pay: 360,
        skill: 70,
        team: &[(29, 18), (33, 19), (38, 18)],
        beacon: None,
    },
    Keeper {
        name: "Diver Coll",
        look: look::SAILOR,
        intro: "Took me an hour to swim down here. I'm not leaving without a battle!",
        beaten: "Worth getting wet for.",
        after: "Bracing before a big hit turns the whole fight around.",
        pay: 420,
        skill: 70,
        team: &[(45, 22), (37, 23), (20, 22)],
        beacon: None,
    },
    Keeper {
        name: "Archivist Nerith",
        look: look::INDIGO,
        intro: "This vault holds the first lamp ever lit on Tarnholm, and the one who swallowed it. I must be \
            certain of you.",
        beaten: "Then go on. It has been waiting for company.",
        after: "Speak softly to it. It's older than the island.",
        pay: 700,
        skill: 72,
        team: &[(37, 22), (47, 22), (39, 24)],
        beacon: None,
    },
    Keeper {
        name: "Shepherd Lottie",
        look: look::ROSE,
        intro: "My flock says you're new. My flock is very observant. Quick bout?",
        beaten: "Baa! ...Sorry. Habit.",
        after: "Tall grass hides different kin in every part of the island. It pays to wander.",
        pay: 100,
        skill: 20,
        team: &[(112, 4), (110, 4)],
        beacon: None,
    },
    Keeper {
        name: "Lampwright Orla",
        look: look::KEEPER,
        intro: "I come down here to think, and the walls keep glittering at me. Distract me!",
        beaten: "Properly distracted. Thank you.",
        after: "Rain feeds Tide and Spark. Bright sun feeds Ember and Glow. Plan around the sky.",
        pay: 240,
        skill: 45,
        team: &[(172, 12), (167, 12)],
        beacon: None,
    },
    Keeper {
        name: "Digger Pell",
        look: look::MINER,
        intro: "Shh, hear that ticking? That's either a Coglet or my last nerve. En garde!",
        beaten: "Definitely my last nerve.",
        after: "Wind on a scorched kin starts a Wildfire. Handy, if a bit alarming.",
        pay: 260,
        skill: 50,
        team: &[(176, 12), (92, 12), (95, 13)],
        beacon: None,
    },
    Keeper {
        name: "Skater Nils",
        look: look::SAILOR,
        intro: "I haven't felt my toes since spring. A battle might help!",
        beaten: "Still can't feel them. Lovely battle, though.",
        after: "Warden Frith lives at the far end of the snow. Bring something that likes the cold.",
        pay: 600,
        skill: 65,
        team: &[(80, 24), (210, 25), (155, 26)],
        beacon: None,
    },
    Keeper {
        name: "Warden Frith",
        look: look::ELDER,
        intro: "I keep the quiet of Rimeholm. I have kept it so long that I forgot what it was for. Remind me!",
        beaten: "Ah. It was for moments like this one.",
        after: "One bank of fog on the Nightgarden road lifts for you. Go warmly.",
        pay: 1200,
        skill: 78,
        team: &[(213, 26), (211, 27), (214, 28)],
        beacon: None,
    },
    Keeper {
        name: "Presser Bea",
        look: look::MOSS,
        intro: "Hungry? Win and I'll give you an apple. Lose and I'll give you a smaller apple.",
        beaten: "Biggest apple in the basket. Go on.",
        after: "Applejack roll downhill on purpose. Don't stand at the bottom.",
        pay: 650,
        skill: 65,
        team: &[(220, 27), (223, 27), (124, 28)],
        beacon: None,
    },
    Keeper {
        name: "Beekeeper Sorrel",
        look: look::KEEPER,
        intro: "The hives hummed you were coming. They never hum for just anyone!",
        beaten: "They're humming even louder now.",
        after: "The oldest tree on the isle has eyes. Say good evening to it.",
        pay: 700,
        skill: 70,
        team: &[(222, 28), (128, 28), (221, 30)],
        beacon: None,
    },
    Keeper {
        name: "Ranger Cass",
        look: look::MINER,
        intro: "Storm's an hour off. Plenty of time to lose a battle in!",
        beaten: "That was me. I lost it. Fair enough.",
        after: "Charged up by rain, a Spark kin can flatten nearly anything. Bring Stone.",
        pay: 750,
        skill: 70,
        team: &[(181, 29), (182, 29), (185, 30)],
        beacon: None,
    },
    Keeper {
        name: "Warden Tolla",
        look: look::ROSE,
        intro: "I count the seconds between the flash and the boom. With you I got to zero. Come on, then!",
        beaten: "Zero again! You're right on top of us.",
        after: "The fog lets go where you've earned it. One bank is yours.",
        pay: 1500,
        skill: 70,
        team: &[(230, 29), (181, 29), (226, 31)],
        beacon: None,
    },
    Keeper {
        name: "Ashwalker Dov",
        look: look::INDIGO,
        intro: "Every step here was fire once. So was I. Let's see what's left!",
        beaten: "Embers. That's plenty.",
        after: "Tide moves land softly in this sun. Try Stone instead.",
        pay: 800,
        skill: 72,
        team: &[(215, 31), (219, 31), (102, 35)],
        beacon: None,
    },
    Keeper {
        name: "Warden Cole",
        look: look::MINER,
        intro: "The mountain and I have an agreement. It sleeps, and I don't let anyone boring near it.",
        beaten: "You are the opposite of boring. Pass.",
        after: "The last fog knows your name now. Walk on.",
        pay: 1700,
        skill: 94,
        team: &[(132, 34), (218, 34), (58, 35), (103, 35), (216, 36)],
        beacon: None,
    },
    Keeper {
        name: "Tinker Jory",
        look: look::MINER,
        intro: "Nobody's worked this foundry in a century, but something keeps polishing it. Is it you?",
        beaten: "Not you, then. The mystery deepens.",
        after: "Heartstones came from places like this. They still turn up in the slag.",
        pay: 850,
        skill: 75,
        team: &[(237, 33), (241, 33), (172, 34)],
        beacon: None,
    },
    Keeper {
        name: "Foreman Hetta",
        look: look::ELDER,
        intro: "Shift's not over till somebody guts out! Lamp up!",
        beaten: "That's the whistle. Good shift.",
        after: "The great clock at the back never stopped. It's only waiting to be asked the time.",
        pay: 1100,
        skill: 85,
        team: &[(238, 35), (240, 35), (87, 35), (239, 34)],
        beacon: None,
    },
    Keeper {
        name: "Gardener Mirelle",
        look: look::MOSS,
        intro: "These flowers only open in the dark. So do some people. Shall we?",
        beaten: "Oh! You've made the moonbells ring.",
        after: "Glow moves cut through Gloom, and Gloom cuts right back. Hit first.",
        pay: 900,
        skill: 78,
        team: &[(232, 34), (235, 34), (231, 35)],
        beacon: None,
    },
    Keeper {
        name: "Lullaby Ansel",
        look: look::INDIGO,
        intro: "I sing the garden to sleep. You're making it restless. Let's settle it.",
        beaten: "Now I'm wide awake. Wonderful.",
        after: "If they nod off, hit them with Gloom. Bad dreams are a reaction too.",
        pay: 1000,
        skill: 82,
        team: &[(162, 35), (236, 36), (187, 36), (73, 37)],
        beacon: None,
    },
    Keeper {
        name: "Stargazer Wyn",
        look: look::ELDER,
        intro: "I've charted every star but one, and it's walking up the hill holding a lantern.",
        beaten: "Charted. You're very bright.",
        after: "Something keeps watch at the top of the crater. It has been waiting a long time.",
        pay: 1200,
        skill: 82,
        team: &[(166, 39), (247, 38), (198, 39), (200, 39), (244, 40)],
        beacon: None,
    },
    Keeper {
        name: "Dreamer Ilex",
        look: look::ROSE,
        intro: "I came here in a dream and never quite woke up. Fight me? It might do the trick.",
        beaten: "Still dreaming. But a better one.",
        after: "Voidle aren't scary. They're just very, very far away.",
        pay: 1300,
        skill: 84,
        team: &[(248, 39), (246, 40), (162, 39), (73, 40)],
        beacon: None,
    },
    Keeper {
        name: "Sister Maren",
        look: look::SAILOR,
        intro: "I sailed into the Hush and came out here, under these stars. Marlo's sister, yes. Show me the light \
            that found me!",
        beaten: "So that's the light I saw. Tell Marlo the tea can go on.",
        after: "I'll take the morning ferry home. Save me a seat by the beacon.",
        pay: 2500,
        skill: 90,
        team: &[(94, 41), (204, 40), (209, 40), (249, 40), (244, 42)],
        beacon: None,
    },
];

/// The first 256 kin live wild, grow from those that do, or are met in the first story. The two after them are legends
/// of the new one. They stay out of the grass, the trials and the journal's count until the player has seen them.
pub const N_COMMON: usize = 256;
pub const WICKERLORN: u16 = 256;
pub const STILLWICK: u16 = 257;

/// A keeper's number is also the flag that says they are beaten. Below 40 they are listed here; the rest belong to the
/// new story, in the files under src/story/.
pub fn keeper(k: usize) -> Option<&'static Keeper> {
    KEEPERS.get(k).or_else(|| crate::story::duel(k).map(|d| &d.who))
}

impl Species {
    pub fn types(&self) -> [Ty; 2] {
        [self.ty, self.ty2.unwrap_or(self.ty)]
    }
    /// How hard a type of move lands on this species.
    pub fn takes(&self, t: Ty) -> f32 {
        (t.against(self.ty) * self.ty2.map_or(1.0, |u| t.against(u))).clamp(0.4, 2.0)
    }
}
pub fn learnset(sp: usize) -> Vec<(u8, u8)> {
    let mut v = SPECIES
        .iter()
        .position(|s| matches!(s.evo, Some((_, to)) if to as usize == sp) || s.alt.iter().any(|a| a.1 as usize == sp))
        .map_or(vec![], learnset);
    v.extend_from_slice(&SPECIES[sp].learn);
    v.sort_by_key(|m| m.0);
    v
}
