//! Every move a kin can use. Saves and movesets know a move by its row, so new ones go at the end.
use super::types::{
    Status,
    Ty::{self, *},
    Weather,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Effect {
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

pub struct Move {
    pub name: &'static str,
    pub ty: Ty,
    pub power: i32,
    pub cost: i32,
    pub accuracy: u32,
    pub effect: Effect,
    pub desc: &'static str,
}

impl Move {
    /// Whether it is meant for somebody across the field, and may miss them.
    pub fn aimed(&self) -> bool {
        self.power > 0 || matches!(self.effect, Effect::Inflict(..) | Effect::Lower(..))
    }

    /// With two foes, whether it reaches both.
    pub fn sweeps(&self) -> bool {
        SWEEPING.contains(&self.name)
    }

    /// With a partner, whether it does them good as well.
    pub fn shares(&self) -> bool {
        SHARED.contains(&self.name)
    }
}

/// Moves that are too wide to hit only one, at least one of each type.
const SWEEPING: &[&str] = &[
    "Stampede",
    "Thorn Volley",
    "Petal Gale",
    "Spore Cloud",
    "Hot Coals",
    "Breaker",
    "Maelstrom",
    "Featherstorm",
    "Hurricane",
    "Gravel Spray",
    "Landslide",
    "Chain Arc",
    "Storm Toll",
    "Nightfall",
    "Dread Howl",
    "Prism Flash",
    "Dawnburst",
    "Noonday",
    "Whole Herd",
    "Second Sunset",
    "Seventh Wave",
    "Roof Lifter",
    "Longest Night",
    "Hundred Lanterns",
];

/// Songs, fresh air and encouragement.
const SHARED: &[&str] = &["Rally", "Hearthsong", "Soothing Rill", "Fresh Air", "Clear Light", "Inspire"];

const fn m(
    name: &'static str,
    ty: Ty,
    power: i32,
    cost: i32,
    accuracy: u32,
    effect: Effect,
    desc: &'static str,
) -> Move {
    Move { name, ty, power, cost, accuracy, effect, desc }
}

#[rustfmt::skip]
pub const MOVES: &[Move] = &[
    m("Nudge", Plain, 30, 0, 100, Effect::None, "A friendly but firm shove."), // 0
    m("Scurry", Plain, 25, 0, 100, Effect::First, "Darts in before anyone else acts."),
    m("Hunker", Plain, 0, 1, 100, Effect::Raise(1, 1), "Tucks in tight. Raises Guard."),
    m("Rally", Plain, 0, 1, 100, Effect::Raise(0, 1), "Stokes the inner light. Raises Attack."),
    m("Barrel Bump", Plain, 62, 2, 95, Effect::None, "Rolls in with full weight."),
    m("Thorn Flick", Moss, 32, 0, 100, Effect::None, "Flicks a sharp little thorn."), // 5
    m("Vine Lash", Moss, 56, 2, 100, Effect::None, "A long green swipe."),
    m("Sap Sip", Moss, 42, 2, 100, Effect::Drain, "Heals by half the harm dealt."),
    m("Thicket Surge", Moss, 92, 4, 90, Effect::None, "The whole hedge comes along."),
    m("Drowse Dust", Moss, 0, 2, 80, Effect::Inflict(Status::Snooze, 100), "Lulls the foe into a snooze."),
    m("Sunbask", Moss, 0, 3, 100, Effect::Mend(45), "Drinks in light to mend wounds."), // 10
    m("Cinder Spit", Ember, 31, 0, 100, Effect::Inflict(Status::Scorch, 10), "May leave the foe scorched."),
    m("Flame Rush", Ember, 58, 2, 95, Effect::Inflict(Status::Scorch, 15), "A blazing charge."),
    m("Kiln Blast", Ember, 95, 4, 90, Effect::None, "Opens the kiln door. Stand back."),
    m("Smother Ash", Ember, 0, 1, 90, Effect::Inflict(Status::Scorch, 100), "Hot ash that scorches each turn."),
    m("Splashlet", Tide, 32, 0, 100, Effect::None, "A cold slap of water."), // 15
    m("Undertow", Tide, 52, 2, 100, Effect::Lower(2, 1), "Drags at the feet. Lowers Speed."),
    m("Breaker", Tide, 93, 4, 90, Effect::None, "A towering wave."),
    m("Brook Chill", Tide, 38, 1, 95, Effect::Inflict(Status::Chill, 50), "Icy water that may chill."),
    m("Gust Peck", Gale, 27, 0, 100, Effect::First, "Strikes first on a quick breeze."),
    m("Cyclone Kick", Gale, 57, 2, 95, Effect::None, "A spinning kick."), // 20
    m("Skyfall", Gale, 94, 4, 88, Effect::None, "Drops out of the clouds."),
    m("Updraft", Gale, 0, 1, 100, Effect::Raise(2, 2), "Catches the wind. Speed way up."),
    m("Pebble Toss", Stone, 32, 0, 100, Effect::None, "Small rock, good aim."),
    m("Rockroll", Stone, 58, 2, 95, Effect::None, "Tumbles over the foe."),
    m("Cairnfall", Stone, 96, 4, 88, Effect::None, "Topples a whole cairn."), // 25
    m("Static Nip", Spark, 30, 0, 100, Effect::Inflict(Status::Daze, 10), "A crackling bite. May daze."),
    m("Arc Leap", Spark, 56, 2, 95, Effect::None, "Jumps like lightning."),
    m("Storm Toll", Spark, 90, 4, 88, Effect::Inflict(Status::Daze, 30), "Rings like a struck bell."),
    m("Wind Up", Spark, 0, 0, 100, Effect::Gather(3), "Gathers 3 extra Focus."),
    m("Shade Swipe", Gloom, 32, 0, 100, Effect::None, "A claw of cool shadow."), // 30
    m("Long Stare", Gloom, 0, 1, 100, Effect::Lower(0, 2), "Unsettling. Attack way down."),
    m("Nightfall", Gloom, 90, 4, 92, Effect::None, "All the lamps go out."),
    m("Snuff", Gloom, 42, 1, 100, Effect::Siphon, "Steals 1 Focus from the foe."),
    m("Glimmer", Glow, 32, 0, 100, Effect::None, "A gentle flash."),
    m("Prism Flash", Glow, 48, 2, 100, Effect::Inflict(Status::Daze, 40), "Dazing coloured light."), // 35
    m("Dawnburst", Glow, 94, 4, 90, Effect::None, "Sunrise, all at once."),
    m("Hearthsong", Glow, 0, 3, 100, Effect::Mend(50), "A warm tune that mends wounds."),
    m("Call Sun", Glow, 0, 2, 100, Effect::Sky(Weather::Sun), "Parts the clouds. Helps Ember and Glow."),
    m("Call Rain", Tide, 0, 2, 100, Effect::Sky(Weather::Rain), "Brings rain. Helps Tide and Spark."),
    m("Call Wind", Gale, 0, 2, 100, Effect::Sky(Weather::Gale), "Whips up wind. Helps Gale and Moss."), // 40
    m("Call Fog", Gloom, 0, 2, 100, Effect::Sky(Weather::Fog), "Hides the field. Helps Gloom, hurts aim."),
    m("Ripple Jab", Tide, 36, 1, 100, Effect::First, "A quick splash that lands first."),
    m("Kindle Nip", Ember, 37, 1, 100, Effect::First, "A quick hot nip that lands first."),
    m("Bell Toll", Spark, 0, 2, 90, Effect::Inflict(Status::Daze, 100), "A ringing note that dazes."),
    m("Frost Breath", Tide, 60, 3, 95, Effect::Inflict(Status::Chill, 45), "Bitter spray. Often chills."), // 45
    m("Mudslide", Stone, 54, 2, 95, Effect::Lower(2, 1), "Heavy mud. Lowers Speed."),
    m("Root Snare", Moss, 48, 2, 100, Effect::Lower(2, 1), "Roots grab hold. Lowers Speed."),
    m("Featherstorm", Gale, 60, 3, 95, Effect::Raise(2, 1), "A whirl of wings. Raises own Speed."),
    m("Ember Dance", Ember, 48, 2, 100, Effect::Raise(0, 1), "Burns brighter each time. Raises Attack."),
    m("Stonehide", Stone, 0, 2, 100, Effect::Raise(1, 2), "Hardens all over. Guard way up."), // 50
    m("Moonlull", Gloom, 0, 2, 80, Effect::Inflict(Status::Snooze, 100), "A soft dark hum brings sleep."),
    m("Clear Light", Glow, 0, 1, 100, Effect::Cleanse, "Cures own status, restores lowered stats."),
    m("Reckless Rush", Plain, 88, 2, 95, Effect::Recoil, "All in. The user is hurt too."),
    m("Ink Veil", Gloom, 42, 1, 100, Effect::Lower(0, 1), "Splashes ink. Lowers Attack."),
    m("Static Field", Spark, 48, 2, 100, Effect::Inflict(Status::Daze, 35), "Crackling air that may daze."), // 55
    m("Gem Glint", Glow, 50, 2, 100, Effect::Lower(1, 1), "Finds the weak spot. Lowers Guard."),
    m("Thorn Volley", Moss, 68, 3, 95, Effect::None, "A hail of thorns."),
    m("Tidal Pull", Tide, 40, 1, 100, Effect::Siphon, "Drags 1 Focus from the foe."),
    m("Grand Finale", Plain, 23, 1, 95, Effect::Spend, "Spends all Focus. Stronger for each."),
    m("Bramble Hug", Moss, 40, 1, 100, Effect::Drain, "A prickly cuddle. Heals by half."), // 60
    m("Petal Gale", Moss, 74, 3, 95, Effect::Lower(1, 1), "A storm of petals. Lowers Guard."),
    m("Spore Cloud", Moss, 0, 1, 85, Effect::Inflict(Status::Daze, 100), "Tickly spores that daze."),
    m("Old Growth", Moss, 104, 5, 88, Effect::Drain, "The forest itself. Heals by half."),
    m("Hot Coals", Ember, 46, 1, 95, Effect::Inflict(Status::Scorch, 20), "Scatters live coals."),
    m("Backdraft", Ember, 72, 3, 95, Effect::Lower(1, 1), "Sucks the air away. Lowers Guard."), // 65
    m("Stoke", Ember, 0, 1, 100, Effect::Raise(0, 2), "Feeds the inner fire. Attack way up."),
    m("Eruption", Ember, 118, 5, 85, Effect::Recoil, "The whole mountain. Hurts the user."),
    m("Bubble Barrage", Tide, 48, 1, 95, Effect::None, "More bubbles than expected."),
    m("Riptide", Tide, 70, 3, 95, Effect::Lower(0, 1), "Tears at the footing. Lowers Attack."),
    m("Soothing Rill", Tide, 0, 3, 100, Effect::Mend(50), "Cool water mends wounds."), // 70
    m("Maelstrom", Tide, 106, 5, 88, Effect::Lower(2, 1), "Drags the whole field down."),
    m("Wing Buffet", Gale, 46, 1, 100, Effect::None, "Two quick beats of the wing."),
    m("Slipstream", Gale, 52, 2, 100, Effect::First, "Strikes before the wind arrives."),
    m("Feather Rest", Gale, 0, 3, 100, Effect::Mend(45), "Settles down to mend wounds."),
    m("Hurricane", Gale, 108, 5, 85, Effect::Inflict(Status::Daze, 30), "Everything goes sideways."), // 75
    m("Flint Jab", Stone, 44, 1, 100, Effect::First, "A chip of flint, very fast."),
    m("Crystal Lance", Stone, 74, 3, 95, Effect::None, "A spear of clear stone."),
    m("Gravel Spray", Stone, 38, 1, 100, Effect::Lower(1, 1), "Stings the eyes. Lowers Guard."),
    m("Landslide", Stone, 112, 5, 85, Effect::None, "The hill has had enough."),
    m("Quick Charge", Spark, 40, 1, 100, Effect::First, "There and back before the blink."), // 80
    m("Chain Arc", Spark, 72, 3, 95, Effect::Inflict(Status::Daze, 20), "Leaps from foe to foe."),
    m("Overclock", Spark, 0, 2, 100, Effect::Raise(2, 2), "Runs far too fast. Speed way up."),
    m("Skybreaker", Spark, 114, 5, 85, Effect::Recoil, "One enormous bolt. Hurts the user."),
    m("Creeping Dusk", Gloom, 48, 1, 95, Effect::None, "Evening, but closer."),
    m("Dream Sip", Gloom, 58, 2, 100, Effect::Drain, "Drinks a dream. Heals by half."), // 85
    m("Dread Howl", Gloom, 0, 2, 100, Effect::Lower(1, 2), "Chills the spine. Guard way down."),
    m("Eclipse", Gloom, 108, 5, 88, Effect::Lower(0, 1), "The sun looks away."),
    m("Warm Ray", Glow, 46, 1, 100, Effect::None, "Morning light, pointed."),
    m("Halo Ring", Glow, 70, 3, 95, Effect::Raise(1, 1), "A ring of light. Raises own Guard."),
    m("Inspire", Glow, 0, 2, 100, Effect::Raise(0, 2), "Sudden courage. Attack way up."), // 90
    m("Noonday", Glow, 110, 5, 88, Effect::Inflict(Status::Scorch, 30), "No shadows anywhere."),
    m("Tail Sweep", Plain, 42, 1, 100, Effect::Lower(2, 1), "Sweeps the legs. Lowers Speed."),
    m("Headlong", Plain, 70, 3, 100, Effect::None, "Lowers head. Does not stop."),
    m("Second Wind", Plain, 0, 2, 100, Effect::Mend(35), "A deep breath mends wounds."),
    m("Stampede", Plain, 104, 5, 90, Effect::None, "Sounds like many. Is one."), // 95
    // Only ever taught, by the tutors in features/lessons.
    m("Burr Dart", Moss, 37, 1, 100, Effect::First, "Stuck on before you see it leave."),
    m("Fresh Air", Gale, 0, 1, 100, Effect::Cleanse, "Cures own status, restores lowered stats."),
    m("Rattlestone", Stone, 50, 2, 100, Effect::Inflict(Status::Daze, 35), "Clatters about the ears. May daze."),
    m("Tiptoe", Gloom, 38, 1, 100, Effect::First, "Arrives a step ahead of its shadow."),
    m("Hearth Nap", Ember, 0, 3, 100, Effect::Mend(45), "Dozes by its own warmth to mend."), // 100
    m("Wink", Glow, 36, 1, 100, Effect::First, "Gone and back in a twinkle."),
    m("Trickle Charge", Spark, 0, 3, 100, Effect::Mend(45), "Tops itself up to mend wounds."),
    m("Kettle Steam", Tide, 52, 2, 95, Effect::Inflict(Status::Scorch, 40), "Whistling steam that often scorches."),
    m("Bedrock", Stone, 0, 3, 100, Effect::Mend(45), "Sits very still to mend wounds."),
    // Only learned past level 50, by the kin that species.rs says: one to rely on, one mighty, one that takes all Focus.
    m("Old Habit", Plain, 66, 2, 100, Effect::None, "Done it a thousand times. Still works."), // 105
    m("Long Way Home", Plain, 100, 4, 92, Effect::Raise(1, 1), "Every mile of it at once. Raises own Guard."),
    m("Whole Herd", Plain, 132, 6, 88, Effect::None, "This time it really is many."),
    m("Nettle Kiss", Moss, 62, 2, 100, Effect::Lower(0, 1), "Fond, but regrettable. Lowers Attack."),
    m("Hedge Maze", Moss, 98, 4, 92, Effect::Lower(2, 1), "The way out is through. Lowers Speed."),
    m("Thousand Rings", Moss, 124, 6, 88, Effect::Drain, "Every year of the oak. Heals by half."), // 110
    m("Poker Jab", Ember, 65, 2, 100, Effect::Inflict(Status::Scorch, 20), "Straight from the grate. May scorch."),
    m("Chimney Fire", Ember, 106, 4, 90, Effect::None, "Nobody swept it. Everybody is sorry."),
    m("Second Sunset", Ember, 130, 6, 88, Effect::Inflict(Status::Scorch, 40), "One a day was plenty. Often scorches."),
    m("Cold Shoulder", Tide, 62, 2, 100, Effect::Inflict(Status::Chill, 30), "A wet one, too. May chill."),
    m("Spring Tide", Tide, 98, 4, 92, Effect::Raise(2, 1), "The moon leans in. Raises own Speed."), // 115
    m("Seventh Wave", Tide, 134, 6, 88, Effect::None, "The other six were good manners."),
    m("Crosswind", Gale, 68, 2, 95, Effect::None, "Comes from where you weren't looking."),
    m("Loose Shutters", Gale, 98, 4, 92, Effect::Inflict(Status::Daze, 25), "Bang, bang, all night long. May daze."),
    m("Roof Lifter", Gale, 138, 6, 85, Effect::None, "Somewhere, a chimney waves goodbye."),
    m("Doorstop", Stone, 64, 2, 100, Effect::Lower(2, 1), "Nobody gets past it. Lowers Speed."), // 120
    m("Arch Fall", Stone, 98, 4, 92, Effect::Lower(1, 1), "Someone took the middle one. Lowers Guard."),
    m("Mountain's Reply", Stone, 140, 6, 84, Effect::None, "You shouted at it. It has thought it over."),
    m("Loose Wire", Spark, 62, 2, 100, Effect::Inflict(Status::Daze, 25), "Don't touch it. Oh. May daze."),
    m("Twice Struck", Spark, 108, 4, 88, Effect::None, "Lightning does, as it turns out."),
    m("Grand Circuit", Spark, 130, 6, 90, Effect::Raise(2, 1), "Round the world and back. Raises own Speed."), // 125
    m("Cellar Door", Gloom, 61, 2, 100, Effect::Lower(1, 1), "It was shut a moment ago. Lowers Guard."),
    m("Borrowed Dream", Gloom, 92, 4, 92, Effect::Drain, "You won't get it back. Heals by half."),
    m("Longest Night", Gloom, 130, 6, 90, Effect::Lower(0, 1), "It is in no hurry. Lowers Attack."),
    m("Window Light", Glow, 66, 2, 100, Effect::None, "Somebody left it on for you."),
    m("Golden Hour", Glow, 94, 4, 92, Effect::Raise(0, 1), "Everyone looks their best. Raises Attack."), // 130
    m("Hundred Lanterns", Glow, 134, 6, 88, Effect::None, "All of them lit, and all of them yours."),
];
