//! Candlewood: an old wood of kin so shy that lantern light scares them.
//!
//! You leave your team and your lantern with the keeper and go in with one candle. The visit lasts as long as the
//! candle. There are no battles: a kin is won over by letting it see your light from far off, then shading the flame
//! and creeping close while it isn't looking, and showing it the light again once you are beside it.
//!
//! `Wood` is everything that is saved, `Visit` a walk among the glades, `Meeting` the few minutes with one shy kin. All
//! three are plain rules with no drawing in them; `candle_art.rs` draws them. The world outside stands still meanwhile
//! and the team never leaves `Game::party`, so nothing in here can lose anything.
//!
//! Nothing is decided by a hidden roll. Which glades wake and how long each kin looks away follow from the visit's
//! number, every look is announced by a raised head, and `Meeting::blame` always knows what frightened a kin.
mod gate;
mod glades;
mod meeting;
mod visit;
pub use {gate::*, glades::*, meeting::*, visit::*};
pub mod art;
use crate::battle::{Kin, Rng};
use crate::data::{Look, LAST_WICK, SPECIES};
use crate::engine::audio::{Sfx, Synth, Tune};
use crate::game::{Ev, Game, Go, Pad};
use crate::world::maps::{Ent::*, *};
use std::collections::VecDeque;

/// The keeper has explained the wood.
pub const F_TOLD: usize = 186;

/// The keepsake for winning over all twelve has been handed over.
pub const F_KEEPSAKE: usize = 187;

/// What a candle costs. The first one is free.
pub const FEE: i32 = 120;

/// How long a candle burns, in frames: two and a half minutes.
pub const WAX: i32 = 9000;

/// How much faster it burns when you run.
pub const DRAUGHT: i32 = 4;
pub const LVLS: (u8, u8) = (12, 16);

/// Most of each food you can carry.
pub const POUCH: i32 = 3;
pub const KEEPER: Look = [0xdcd4e4, 0x5a6a58, 0xe4b894, 0x4a4038];

// ---------------------------------------------------------------------------- what is saved
/// A visit that isn't over yet, as it is written in the save.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lit {
    pub wax: i32,
    pub at: usize,
    /// One bit for each kin that has run off or come along, and for each bush picked.
    pub gone: i32,
    pub picked: i32,
    pub food: [i32; 3],
    /// Kin won over on this visit, one bit each.
    pub won: i32,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Wood {
    /// Visits begun.
    pub visits: i32,
    pub seed: i32,
    /// One bit for each kin met, won over, and fed what it likes.
    pub met: i32,
    pub won: i32,
    pub fed: i32,
    pub lit: Option<Lit>,
}

const ALL: i32 = (1 << SHY.len()) - 1;

impl Wood {
    pub fn to_save(&self) -> String {
        let mut s = format!("candlewood {} {} {} {} {}", self.visits, self.seed, self.met, self.won, self.fed);
        if let Some(l) = self.lit {
            s += &format!(
                " {} {} {} {} {} {} {} {}",
                l.wax, l.at, l.gone, l.picked, l.food[0], l.food[1], l.food[2], l.won
            );
        }
        s + "\n"
    }

    pub fn load(&mut self, n: &[i32]) {
        if n.len() < 5 {
            return;
        }
        *self = Wood {
            visits: n[0].clamp(0, 999_999),
            seed: n[1] & 0xffffff,
            met: n[2] & ALL,
            won: n[3] & ALL,
            fed: n[4] & ALL,
            lit: None,
        };
        if n.len() == 13 && self.visits > 0 && n[5] > 0 {
            self.lit = Some(Lit {
                wax: n[5].min(WAX),
                at: (n[6].max(0) as usize).min(STUMP),
                gone: n[7] & ALL,
                picked: n[8] & ALL,
                food: [n[9], n[10], n[11]].map(|f| f.clamp(0, POUCH)),
                won: n[12] & ALL,
            });
        }
    }

    /// What the next candle costs.
    pub fn fee(&self) -> i32 {
        if self.visits == 0 {
            0
        } else {
            FEE
        }
    }

    /// The glades awake now, or on the next visit if none is under way.
    pub fn tonight(&self) -> [usize; 3] {
        awake(self.seed, self.visits - self.lit.is_some() as i32)
    }

    pub fn all_won(&self) -> bool {
        self.won == ALL
    }

    /// Lights a new candle. The price has been paid already.
    pub fn light(&mut self, rng: &mut Rng) {
        if self.seed == 0 {
            self.seed = (rng.next() & 0xffffff) as i32 | 1;
        }
        self.visits += 1;
        self.lit = Some(Lit { wax: WAX, at: STUMP, gone: 0, picked: 0, food: [1; 3], won: 0 });
    }
}
