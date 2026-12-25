//! The nine types and how they match up, the ways a kin can be unwell, and the weather.
use Ty::*;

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

    /// What a move of this type does to a kin of that one: half as much again, about half, or neither.
    pub fn against(self, target: Ty) -> f32 {
        if self.beats().contains(&target) {
            1.5
        } else if self != Plain && (target == self || target.beats().contains(&self)) {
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

    /// What this weather does for moves of a type.
    pub fn boost(self, ty: Ty) -> f32 {
        match (self, ty) {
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
pub fn reaction(status: Status, ty: Ty) -> Option<&'static str> {
    match (status, ty) {
        (Status::Scorch, Gale) => Some("Wildfire! The wind fans the scorch."),
        (Status::Chill, Stone) => Some("Shatter! The chill cracks."),
        (Status::Snooze, Gloom) => Some("Nightmare! The shadow finds a dream."),
        (Status::Daze, Spark) => Some("Overload! The daze bursts into sparks."),
        _ => None,
    }
}
