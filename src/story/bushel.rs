//! The Bushel, first half: Wilf, the Cooperage, the Salt Cellar, and their people on the isles (docs/STORY.md section
//! 3). Flags 213 to 221 and 225 to 228, nooks 64 to 67. Markers on old maps: `( ) [ ] { }`. How to build it: see the
//! top of mod.rs.
//!
//! The two hideout puzzles have rules of their own, without any drawing, so that tests can try every move: `Scale` for
//! the barrels and `beam` for the salt. Neither is saved. Leaving the map puts everything back, a door once open stays
//! open until then, and it opens for good once the Peck behind it is beaten.
//!
//! For whoever builds the second half (Farwick and the Granary):
//! - Everybody here stands on their old map for good, at the markers in `FEATURE.patches`. `Patch::Swap` or `Patch::Drop`
//!   moves them on. Only the recruiting desk at Low Harbour packs itself up, once Farwick is lit (232).
//! - Skerry (228) says where Farwick is, and that shut-away light goes cold. Sprake (227) says he's off to the bigger
//!   jars.
//! - `LEDGER` is the gang's page in the journal: add a line to `now` for what becomes of someone. The last one that
//!   holds counts.
//! - `jar` and `barrel` draw the gang's furniture. `State::did(MAREN)` tells whether Skerry knows that Maren is alive,
//!   and `State::did(ADA)` whether the player has met Ada on the quay.
use super::{Duel, Feature, Gate, Line, Page, Patch};
use crate::data::MAREN as MET_MAREN;
use crate::data::*;
use crate::engine::audio::{Sfx, Tune};
use crate::engine::gfx::*;
use crate::features::skills::{self, CRUMBLE, SHINE};
use crate::flags::{
    bushel::*,
    corrie::BASKET as CORRIE_FLATS,
    farwick::{self, DOOR_OPEN as LAST_DOOR, LIT as FARWICK_LIT},
    nooks::bushel as nooks,
};
use crate::game::{Ev, Game, Pad};
use crate::world::maps::*;
use crate::world::tiles::{self, P};
use std::sync::LazyLock;

// Beaten.
// Other people's flags that matter here.
const MOSS_LIT: usize = F_BEACON;
const KILN_LIT: usize = F_BEACON + 1;
const SALT_LIT: usize = F_BEACON + 2;

// Small things done, one bit each, on the `bushel` line of the save.
/// Mossmere has its measure of light back.
pub const HOME: u8 = 1;
/// Skerry's parcel at Kilnrow has been opened.
pub const PARCEL: u8 = 2;
/// Ada has been met on the quay.
pub const ADA: u8 = 4;
/// Skerry knows that Maren is alive.
pub const MAREN: u8 = 8;

/// What this chunk remembers between frames. Only what `save` writes out survives closing the game.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct State {
    pub done: u8,
    /// The puzzle of whichever hideout the player is in, and whether its door is open.
    pub scale: Scale,
    pub turned: u32,
    pub open: bool,
    // For show: how far the scale leans and the door is up, a wash of light, and the journal's cursor.
    lean: i32,
    lift: i32,
    wash: i32,
    cur: usize,
}

impl State {
    pub fn did(&self, what: u8) -> bool {
        self.done & what != 0
    }
}

// ---------------------------------------------------------------- the scale in the Cooperage
/// Barrels: where each stands at first, its weight in pints, and what is chalked on it.
const BARRELS: [((i32, i32), i32, &str); 5] = [
    ((4, 7), 4, "4 PINTS"),
    ((16, 7), 6, "6 PINTS"),
    ((2, 15), 3, "3 PINTS"),
    ((18, 14), 8, "HEAVY, SORRY"),
    ((14, 15), 1, "1 PINT. ALMOST NOTHING."),
];

/// What Tibb's strongbox weighs.
const BOX: i32 = 17;
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Scale {
    pub stands: [Option<u8>; 5],
    pub arms: Option<u8>,
    pub pan: Vec<u8>,
}

impl Default for Scale {
    fn default() -> Self {
        Scale { stands: [Some(0), Some(1), Some(2), Some(3), Some(4)], arms: None, pan: vec![] }
    }
}

impl Scale {
    pub fn weight(&self) -> i32 {
        self.pan.iter().map(|b| BARRELS[*b as usize].1).sum()
    }

    /// It takes three barrels to fill the pan, and only a full pan that weighs the same lifts the latch.
    pub fn level(&self) -> bool {
        self.pan.len() == 3 && self.weight() == BOX
    }

    /// Picks up or puts down at a stand. False if nothing moves.
    pub fn stand(&mut self, i: usize) -> bool {
        if self.arms.is_some() == self.stands[i].is_some() {
            return false;
        }
        std::mem::swap(&mut self.arms, &mut self.stands[i]);
        true
    }

    /// Puts a barrel on the pan, or takes the last one off again.
    pub fn load(&mut self) -> bool {
        match self.arms {
            Some(b) if self.pan.len() < 3 => {
                self.pan.push(b);
                self.arms = None;
                true
            }
            Some(_) => false,
            None => {
                self.arms = self.pan.pop();
                self.arms.is_some()
            }
        }
    }
}

// ---------------------------------------------------------------- the light in the Salt Cellar
/// Blocks of salt: where, whether it is clouded and so shares light out, and whether it leans like '/' at first.
const SALTS: [((i32, i32), bool, bool); 8] = [
    ((10, 9), false, true),
    ((14, 9), false, true),
    ((12, 10), false, false),
    ((12, 13), false, true),
    ((14, 13), false, false),
    ((12, 7), true, false),
    ((14, 7), true, false),
    ((10, 13), true, false),
];

const JARS: [(i32, i32); 4] = [(12, 6), (14, 6), (4, 7), (4, 13)];
const LAMP: (i32, i32) = (4, 10);
/// The doorway that wants light, in either hideout: it is in the same place in both.
const DOOR: (i32, i32) = (10, 5);
/// A whole measure of light. Clouded salt sends half of what it gets on, and half to the side.
const WHOLE: i32 = 8;
/// Where the light goes: stretches of beam with their strength, what reaches each jar, and what reaches the door.
#[derive(Default, Debug, PartialEq)]
pub struct Beam {
    pub runs: Vec<((i32, i32), (i32, i32), i32)>,
    pub jars: [i32; 4],
    pub door: i32,
}

pub fn beam(turned: u32) -> Beam {
    let m = &MAPS[CELLAR];
    let (mut out, mut q) = (Beam::default(), vec![(LAMP, RIGHT, WHOLE)]);
    while let Some((from, d, force)) = q.pop() {
        let mut p = from;
        loop {
            p = (p.0 + delta(d).0, p.1 + delta(d).1);
            if p == DOOR {
                out.door += force;
                break;
            }
            if let Some(j) = JARS.iter().position(|j| *j == p) {
                out.jars[j] += force;
                break;
            }
            if let Some(i) = SALTS.iter().position(|s| s.0 == p) {
                let slash = SALTS[i].2 ^ (turned >> i & 1 == 1);
                let side = if slash { [RIGHT, LEFT, DOWN, UP] } else { [LEFT, RIGHT, UP, DOWN] }[d as usize];
                // The last glimmer is too small to share.
                if !SALTS[i].1 {
                    q.push((p, side, force));
                } else if force > 1 {
                    q.extend([(p, d, force / 2), (p, side, force / 2)]);
                }
                break;
            }
            if solid(m.tile(p.0, p.1)) {
                break;
            }
        }
        out.runs.push((from, p, force));
    }
    out
}

// ---------------------------------------------------------------- things to look at
static BARREL: Thing = Thing {
    solid: true,
    draw: |_, c, at, _| {
        barrel(c, 0, 0, "");
        if at.1 > 8 {
            barrel(c, 0, -13, "");
        }
    },
    act: |g, _| g.say("A barrel, sealed with wax. It's faintly warm."),
};

static STAND: Thing = Thing {
    solid: true,
    draw: |g, c, at, _| {
        c.fine(3, 22, 26, 8, INK);
        c.fine(4, 22, 24, 6, 0x8a5a40);
        c.fine(4, 22, 24, 2, 0xb87850);
        if let Some(b) = stand_at(at).and_then(|i| g.story.bushel.scale.stands[i]) {
            barrel(c, 0, -2, chalk(b));
        }
    },
    act: |g, at| {
        let Some(i) = stand_at(at) else { return };
        if g.flags[TIBB] {
            return g.say("The Pints have gone back to keeping pickles in it.");
        }
        let s = &mut g.story.bushel.scale;
        let full = s.arms.is_some();
        if !s.stand(i) {
            return g.say(if full {
                "You can't carry two. You can hardly carry one."
            } else {
                "An empty stand, with a ring where a barrel stood."
            });
        }
        let up = s.arms;
        g.synth.sfx(if up.is_some() { Sfx::Roll } else { Sfx::Thud });
        if let Some(b) = up {
            g.toast = (150, format!("\"{}\"", BARRELS[b as usize].2));
        }
    },
};

static PAN: Thing = Thing {
    solid: true,
    draw: |_, _, _, _| {},
    act: |g, at| {
        if at.0 == 11 {
            return g.say(
                "Tibb's strongbox. The tag says: 'SEVENTEEN PINTS EXACTLY. DO NOT OPEN. DO NOT SHAKE. DO NOT ASK.'",
            );
        }
        if g.flags[TIBB] {
            return g.say("The scale is level, and the door is open. It looks relieved.");
        }
        if g.story.bushel.open {
            return g.say("The scale hangs level. Best not to breathe on it.");
        }
        let (had, s) = (g.story.bushel.scale.arms, &mut g.story.bushel.scale);
        if !s.load() {
            return g.say(if had.is_some() {
                "Three barrels fill the pan. Take one off first."
            } else {
                "A great brass scale, chained to the door. It wants three barrels on the left to balance the \
                strongbox on the right."
            });
        }
        let (n, by, level) = (s.pan.len(), BOX - s.weight(), s.level());
        g.synth.sfx(if had.is_some() { Sfx::Clunk } else { Sfx::Roll });
        if level {
            return unlock(g, "The scale hangs level. The door swings up!");
        }
        g.toast = (
            180,
            if n < 3 {
                format!("{n} of 3 barrels. {} pints short.", by)
            } else if by > 0 {
                format!("{by} pint{} too light.", if by > 1 { "s" } else { "" })
            } else {
                format!("{} pint{} too heavy.", -by, if by < -1 { "s" } else { "" })
            },
        );
    },
};

/// The whole scale, drawn with its middle.
static POST: Thing = Thing { solid: true, draw: |g, c, _, t| scale(g, c, t), act: |g, _| (PAN.act)(g, (9, 8)) };
static HATS: Thing = Thing {
    solid: true,
    draw: |_, c, _, _| {
        c.fine(14, -8, 5, 38, INK);
        c.fine(15, -7, 3, 36, 0x8a5a40);
        c.fine(6, 28, 20, 3, INK);
        for (x, y) in [(2, -10), (18, -4), (3, 6)] {
            hat(c, x, y);
        }
    },
    act: |g, _| {
        g.say(
            "Three spare basket hats on a coat stand. The small one has 'WILF' inked inside, and 'NOT YOURS, WILF' \
            inked under that.",
        )
    },
};

static NOTICE: Thing = Thing {
    solid: true,
    draw: |_, c, _, _| paper(c),
    act: |g, _| {
        g.say(if g.map == COOPERAGE {
            "THE BUSHEL. HOUSE RULES.\n\
            Waste not, dark not. Wipe your feet. Baskets ON in the corridors.\n\
            Would whoever keeps drawing a smile on the logo please stop. It is a serious basket. O. Tibb, Peck."
        } else {
            "THE BUSHEL. SALT CELLAR.\n\
            Fair shares for all. One lamp, four jars, no favourites. If your jar looks dim, that's what fair looks \
            like.\n\
            All deliveries: RING. M. Skerry, Peck."
        });
    },
};

static SHELF: Thing = Thing {
    solid: true,
    draw: |g, c, at, t| shelf(c, at, t, if g.map == CELLAR { 3 } else { 6 }),
    act: |g, _| {
        g.say(if g.map == CELLAR {
            "Row on row of jars, a spoonful of light in each. You couldn't read by any of them."
        } else {
            "Jars of light, corked and dated. The labels are in very small, very tidy writing."
        })
    },
};

static COLD: Thing = Thing {
    solid: true,
    draw: |_, c, at, t| {
        c.ellipse(8, 14, 7, 2, INK, 0.3);
        jar(c, 8, 10, 0, true, t + at.0 * 9);
    },
    act: |g, _| {
        g.synth.sfx(Sfx::Flicker);
        g.say(if g.map == FOUNDRY {
            "The oldest jars of all. They're cold enough to hurt, and grey fog turns over slowly behind the glass."
        } else {
            "This jar has gone cold. Behind the glass, something grey turns over in its sleep.\n\
            The label says it was full of light once. Nobody seems to have looked in here since."
        });
    },
};

static SALT_BLOCK: Thing = Thing {
    solid: true,
    draw: |g, c, at, t| salt(g, c, at, t),
    act: |g, at| {
        let Some(i) = SALTS.iter().position(|s| s.0 == at) else { return };
        if g.flags[SKERRY] || g.story.bushel.open {
            return g.say("The light has found its way through. Best leave it be.");
        }
        g.story.bushel.turned ^= 1 << i;
        g.synth.sfx(Sfx::Turn);
        match beam(g.story.bushel.turned).door {
            WHOLE => unlock(g, "All of the light at once. The door gives way!"),
            0 => {
                if SALTS[i].1 {
                    g.toast = (120, "Clouded salt. It shares light out.".into())
                }
            }
            n => g.toast = (180, format!("The door glows a little. {n} parts of {WHOLE}.")),
        }
    },
};

static SHARE: Thing = Thing {
    solid: true,
    draw: |g, c, at, t| {
        let n = JARS.iter().position(|j| *j == at).map_or(0, |j| beam(g.story.bushel.turned).jars[j]);
        c.ellipse(8, 14, 7, 2, INK, 0.3);
        if n > 0 {
            c.ellipse(8, 5, 6 + n, 6 + n, 0xffe08a, 0.10 + n as f32 * 0.03);
        }
        jar(c, 8, 8, n, false, t);
    },
    act: |g, at| {
        let n = JARS.iter().position(|j| *j == at).map_or(0, |j| beam(g.story.bushel.turned).jars[j]);
        let s = match n {
            0 => "An empty jar. It doesn't seem to mind.".to_string(),
            WHOLE => "The whole measure, all in one jar. It's too bright to look at.".into(),
            _ => {
                format!("{n} part{} of {WHOLE}. It's light, but you couldn't read by it.", if n > 1 { "s" } else { "" })
            }
        };
        g.say(&s);
    },
};

static OLD_LAMP: Thing = Thing {
    solid: true,
    draw: |_, c, _, t| {
        c.ellipse(8, 3, 12, 12, 0xffe08a, 0.24);
        c.rounded(6, 14, 20, 17, 4, INK);
        c.rounded(8, 16, 16, 13, 3, 0xb07a40);
        c.fine(8, 17, 16, 2, 0xe0b060);
        c.rounded(7, -10, 18, 26, 6, INK);
        c.rounded(9, -8, 14, 22, 5, 0xffe27a);
        c.rounded(12, -5 + t / 9 % 2, 8, 15, 4, 0xfffbe0);
        c.fine(5, -13, 22, 4, INK);
        c.fine(6, -12, 20, 2, 0xb07a40);
        c.fine(23, 0, 8, 6, INK);
        c.fine(23, 1, 8, 4, 0xffe27a);
    },
    act: |g, _| g.say("A ship's lamp with a full measure of light in it. It used to hang on the front of a boat."),
};

static BOAT: Thing = Thing {
    solid: true,
    draw: |_, c, at, _| {
        if at.0 == 6 {
            boat(c)
        }
    },
    act: |g, _| {
        g.say(
            "A ferry boat, keel up on two trestles. The paint is fresh and the oars are oiled, but the dust on the \
            floor all around has no footprints in it.\n\
            It hasn't been near water in three years.",
        )
    },
};

static STALL: Thing = Thing {
    solid: true,
    draw: |g, c, at, t| {
        if at.0 == 8 {
            cart(c, !g.flags[SPRAKE], t)
        }
    },
    act: |g, _| {
        if g.flags[SPRAKE] {
            return g
                .say("Every bottle is uncorked and empty. The apple trees nearby look very pleased with themselves.");
        }
        if !g.flags[DORRIE] {
            return g.say("BOTTLED LIGHT, 300 COINS. NO REFUNDS. NO QUESTIONS. NO SITTING ON THE CART.");
        }
        if g.party.iter().any(|k| k.alive()) {
            g.duel(SPRAKE);
        }
    },
};

static LIDS: Thing = Thing {
    solid: true,
    draw: |_, c, _, _| {
        c.ellipse(8, 14, 9, 3, INK, 0.3);
        for (x, y) in [(2, 20), (16, 21), (8, 15), (3, 9), (15, 10), (9, 4), (8, -2)] {
            c.rounded(x, y, 16, 8, 4, INK);
            c.rounded(x + 1, y + 1, 14, 5, 3, 0x9aa0ac);
            c.fine(x + 4, y + 1, 7, 1, 0xdfe4ea);
        }
    },
    act: |g, _| {
        g.say("Jar lids, still warm from the press. Five hundred of them. That's a lot of dark to be ready for.")
    },
};

static CRACK: Thing = Thing {
    solid: true,
    draw: |_, c, _, t| {
        let k = 0.7 + 0.3 * (t as f32 * 0.05).sin();
        c.ellipse(8, 9, 12, 9, 0xff7a30, 0.18 * k);
        for (i, w) in [3, 7, 12, 18, 22, 24, 21, 15, 9, 4].into_iter().enumerate() {
            let y = 6 + i as i32 * 2;
            c.fine(16 - w / 2 - 2, y, w + 4, 2, 0x3a2024);
            c.fine(16 - w / 2, y, w, 2, mix(0xf06a2a, 0xffd36b, k * (1.0 - (i as f32 - 4.5).abs() / 6.0)));
        }
        // What is left of a ladle.
        c.fine(19, -2, 3, 14, INK);
        c.fine(20, -1, 1, 12, 0xb8bccb);
        c.fine(18, 11, 5, 2, 0xffd36b);
    },
    act: |g, _| {
        g.say("A crack in the ground, full of lava. The handle of a ladle is sticking out of it. Only the handle.")
    },
};

static DESK: Thing = Thing {
    solid: true,
    draw: |_, c, _, _| {
        c.fine(0, 6, 32, 25, INK);
        c.fine(1, 7, 30, 14, 0xc88d58);
        c.fine(1, 7, 30, 2, 0xecc08c);
        c.fine(1, 21, 30, 9, 0xa0683f);
        c.fine(5, 9, 12, 9, INK);
        c.fine(6, 10, 10, 7, 0xfdf3e0);
        for i in 0..3 {
            c.fine(7, 11 + i * 2, 7, 1, 0x8a7fa0);
        }
        chalk_basket(c, 24, 25, 0xfdf3e0);
        jar(c, 12, 5, 5, false, 0);
    },
    act: |g, _| {
        g.say(
            "JOIN THE BUSHEL! Free hat. Free ladle. Free lamp (one per Pint, no swapping).\n\
            'Afraid of the dark? So are we. Let's be afraid of it together.'",
        )
    },
};

fn stand_at(at: (i32, i32)) -> Option<usize> {
    BARRELS.iter().position(|b| b.0 == at)
}

fn chalk(b: u8) -> &'static str {
    ["4", "6", "3", "!", "1"][b as usize]
}

fn unlock(g: &mut Game, s: &str) {
    g.story.bushel.open = true;
    g.synth.sfx(Sfx::Solve);
    g.toast = (180, s.into());
    g.autosave();
}

// ---------------------------------------------------------------- people
const fn who(
    name: &'static str,
    look: Look,
    intro: &'static str,
    beaten: &'static str,
    after: &'static str,
    pay: i32,
    skill: u32,
    team: &'static [(u16, u8)],
) -> Keeper {
    Keeper { name, look, intro, beaten, after, pay, skill, team, beacon: None }
}

const PINT: (u32, u32) = (75, 100);
const PECK: (u32, u32) = (55, 90);
pub(super) const LOOK_WILF: Look = look::pint(0xf2c69c);
pub(super) const LOOK_MAGS: Look = look::pint(0xc98f68);
pub(super) const LOOK_ORRIN: Look = look::pint(0xe8b890);
const LOOK_BODKIN: Look = look::pint(0x9a6a4a);
const LOOK_LETTICE: Look = look::pint(0xf4cda8);
const LOOK_DORRIE: Look = look::pint(0x7a5038);
const LOOK_CLEM: Look = look::pint(0xd8a078);
const LOOK_HOBDAY: Look = look::pint(0xe0a080);

const DUELS: &[Duel] = &[
    Duel {
        late: true,
        then: Some(label),
        ..Duel::new(
            WILF,
            who(
                "Pint Wilf",
                LOOK_WILF,
                "Don't come any closer! I've got a ladle!\n\
                It's not stealing. It's saving. The basket's so nobody knows it's me. It's Wilf.\n\
                ...I wasn't meant to say that bit.",
                "Oh, no. I've spilled it. That was nearly a whole cup of pond!",
                "I only joined for the free lamp. You get your own lamp, and you're allowed to sleep with it on.\n\
                Please don't tell Peck Tibb I dropped the label. He'll make me fill in the dropped-label form.",
                120,
                20,
                &[(167, 11)],
            ),
            PINT,
        )
    },
    Duel {
        late: true,
        ..Duel::new(
            MAGS,
            who(
                "Pint Mags",
                LOOK_MAGS,
                "Oi! No basket, no barrels! That's the rule. It's on the wall and everything.",
                "Fine. Take a barrel. I've carried them up and down these steps since spring, so see how YOU like it.",
                "The three-pint one's behind me. The door only opens when that scale is level. Peck Tibb says a \
                thief would never think of weighing things.",
                220,
                30,
                &[(126, 9), (131, 12)],
            ),
            PINT,
        )
    },
    Duel {
        late: true,
        ..Duel::new(
            ORRIN,
            who(
                "Pint Orrin",
                LOOK_ORRIN,
                "Stop there! You'll want a visitor's form. We haven't got one. Nobody's ever visited.",
                "Good bout! Is that what visitors are like? You should come more often.",
                "I did the chalk on that heavy one. I couldn't find the number, so I wrote sorry instead.\n\
                Peck Tibb asked, 'Sorry to WHOM, Orrin?' It's eight. It's eight pints. I looked it up.",
                220,
                25,
                &[(42, 12)],
            ),
            PINT,
        )
    },
    Duel {
        late: true,
        tune: Some(Tune::Warden),
        then: Some(measure),
        ..Duel::new(
            TIBB,
            who(
                "Peck Tibb",
                look::TIBB,
                "Halt! This light is the property of the Bushel. Four pints, two gills and a flicker.\n\
                ...Three pints. You've let some out by opening the door. Do you know how much paperwork a flicker is?",
                "Oh dear. I'll have to carry the one.",
                "I weigh everything, you know. It all comes out even. And then I go home, and it's very quiet, and \
                nobody's asked me to anything.\n\
                Do they have parties, in Mossmere? No reason.",
                600,
                60,
                &[(172, 13), (75, 14)],
            ),
            PECK,
        )
    },
    Duel {
        late: true,
        ..Duel::new(
            BODKIN,
            who(
                "Pint Bodkin",
                LOOK_BODKIN,
                "Shh! I'm on lookout. ...You're what I was meant to look out for, aren't you?",
                "I'll put down that you were very quiet.",
                "Lettice and I take turns. One looks out, one looks in. It gets boring looking in. It's just Lettice.",
                380,
                45,
                &[(146, 19), (20, 19)],
            ),
            PINT,
        )
    },
    Duel {
        late: true,
        ..Duel::new(
            LETTICE,
            who(
                "Pint Lettice",
                LOOK_LETTICE,
                "Do you know what my gran did when the beacon went out? She sat down. She never got up again until \
                spring. So don't tell me it's only a lamp!",
                "...She'd have liked you. She liked anyone who argued.",
                "That door wants a whole measure of light, all at once. Clouded salt shares it out, and clear salt \
                doesn't.\n\
                Peck Skerry had us build it that way to make a point. I think the point is that we haven't got a key.",
                380,
                45,
                &[(190, 20), (170, 20)],
            ),
            PINT,
        )
    },
    Duel {
        late: true,
        tune: Some(Tune::Warden),
        then: Some(sea),
        ..Duel::new(
            SKERRY,
            who(
                "Peck Skerry",
                look::SKERRY,
                "So you're the one who lights things. Sit down, if you like. I don't bite. I count.\n\
                A beacon needs somebody up there every night, for ever. One bad cold, one long nap, and a whole \
                coast goes dark. You've seen it. You walked through it.\n\
                So we take a spoonful from every lamp and put it by. When the dark comes back, everybody gets some. \
                Tell me which part of that is wicked.\n\
                Take your time. ...No? Then let's have the bout.",
                "You didn't answer the question. You're only strong. But you'll do.",
                "Three years ago somebody asked me to row out into the Hush. I looked at the water, and I looked at \
                her, and I said no.\n\
                She was right to go, and I was right to stay, and I have been awake ever since.",
                900,
                72,
                &[(147, 21), (145, 21), (150, 22)],
            ),
            PECK,
        )
    },
    Duel {
        late: true,
        sight: 2,
        ..Duel::new(
            WILF_AGAIN,
            who(
                "Pint Wilf",
                LOOK_WILF,
                "Oh, it's you! I've been promoted! I'm Acting Deputy Under-Peck for Ice.\n\
                It's the worst thing that's ever happened to me. There isn't any light in ice. I've been licking it \
                to check.",
                "Can I put that down as a work injury?",
                "My ladle's stuck, and I'm not allowed to come home without the ladle.\n\
                It gets dark here at half past two. Half past TWO.",
                700,
                60,
                &[(168, 26), (118, 26)],
            ),
            PINT,
        )
    },
    Duel {
        late: true,
        ..Duel::new(
            DORRIE,
            who(
                "Pint Dorrie",
                LOOK_DORRIE,
                "Queue starts here! One bottle each, no pushing. It's all proper Bushel business. I think. Nobody's \
                shown me the form.",
                "Hang on. If we SELL it, then who's saving it?",
                "Three hundred a bottle, and Ada says we never sell a drop! I asked him, and he gave me an apple.\n\
                It was a nice apple. That's not the point.",
                750,
                62,
                &[(223, 28), (132, 28)],
            ),
            PINT,
        )
    },
    Duel {
        late: true,
        sight: 0,
        tune: Some(Tune::Warden),
        then: Some(refund),
        ..Duel::new(
            SPRAKE,
            who(
                "Peck Sprake",
                look::SPRAKE,
                "Bottled light! Lovely and bright! Fresh off the post this morning, madam, and it'll last you... oh. \
                It's you.\n\
                Look, those three think they're saving the world. I'm just a man with a cart. Everyone's afraid of \
                the dark, and I'm the only one of us who thought to charge for it.",
                "No refunds! No... all right, SOME refunds. Mind the hat.",
                "Don't look at me like that. I gave most of it back. I'm only packing up.\n\
                There are bigger jars than these where I'm going, and nobody counting them but old Tibb.",
                1500,
                74,
                &[(235, 29), (193, 29), (134, 30)],
            ),
            PECK,
        )
    },
    Duel {
        late: true,
        ..Duel::new(
            CLEM,
            who(
                "Pint Clem",
                LOOK_CLEM,
                "Mind the lids! They're hot! They're all hot! I've picked up every single one to check!",
                "Ow. Ow. Good bout. Ow.",
                "Five hundred lids. I asked what for, and Peck Skerry looked at me for ages.\n\
                Then she said, 'I'm starting to wonder, Clem.' She's never wondered before. She's more of a knower.",
                900,
                66,
                &[(239, 32), (171, 32)],
            ),
            PINT,
        )
    },
    Duel {
        late: true,
        tune: Some(Tune::Warden),
        then: Some(cold),
        ..Duel::new(
            SKERRY_AGAIN,
            who(
                "Peck Skerry",
                look::SKERRY,
                "You found me. I'm glad, I think. I've been standing in front of these jars all morning, working up \
                to it.\n\
                No speeches this time. If I'm wrong, I want to be beaten properly first.",
                "Good. That's that, then.",
                "I've told Ada twice. She asked me if I'd eaten.\nEvery boat that comes in, I still count the heads.",
                1700,
                80,
                &[(147, 33), (180, 33), (150, 34), (93, 34)],
            ),
            PECK,
        )
    },
    Duel {
        late: true,
        ..Duel::new(
            HOBDAY,
            who(
                "Pint Hobday",
                LOOK_HOBDAY,
                "It GLOWS, doesn't it? It's a whole mountain full of light, and nobody's guarding it! So I got my \
                ladle out, and... well.\n\
                This is my third ladle.",
                "I'm not cut out for this. I'm mostly singed.",
                "Peck Tibb wrote back. 'Dear Pint Hobday. Lava is not light. Please stop sending me your eyebrows.'",
                950,
                68,
                &[(102, 33), (240, 33)],
            ),
            PINT,
        )
    },
];

// ---------------------------------------------------------------- scenes. Results first, then the words.
fn label(g: &mut Game) {
    g.say(
        "As he backs away, a luggage label flutters off his coat.\n\
        'IF FOUND, PLEASE RETURN TO: THE COOPERAGE, KILNROW. KNOCK ON THE CLIFF.'\n\
        The pond gives a small, pleased shimmer. Something has gone back where it belongs.",
    );
}

fn measure(g: &mut Game) {
    g.say(
        "Tibb unlocks the strongbox. Inside, wrapped in a clean handkerchief, is a jar of soft green light.\n\
        You took back Mossmere's missing measure!\n\
        Peck Tibb: Any lamp post will do. It knows the way. You'll sign for it? ...You'll at least WAVE for it?",
    );
    if g.flags[KILN_LIT] {
        g.say(
            "Peck Tibb: You won't find Kilnrow's here. That's Peck Skerry's, by the sea. She has a cave at the top \
            of Gullstep Shore. She has a boat, too, but we don't talk about the boat.",
        );
    } else {
        g.say(
            "Peck Tibb: There's another store, down by the sea. But that road's fogged until the Kiln Light burns, \
            so I needn't have told you. Oh dear.",
        );
    }
}

fn sea(g: &mut Game) {
    g.say(
        "Peck Skerry: Kilnrow's light goes home tonight. I'll carry it up myself. I don't want it said that we don't \
        give things back.\n\
        We've more of us out on the isles, and I'm bound there too. When you find one of us with a ladle, be kind. \
        Most of them just don't want to sit in the dark.\n\
        And if Marlo still looks out from that beacon... no. Never mind. Go on.",
    );
}

fn refund(g: &mut Game) {
    g.say(
        "Dorrie climbs onto the cart and starts pulling corks. One after another, the bottles sigh, and small lights \
        go wandering off between the apple trees.\n\
        Pint Dorrie: You can't SELL it! It isn't even ours! Ada's going to be so quiet about this!\n\
        Far away over the water, the lamp posts at Low Harbour brighten.",
    );
}

fn cold(g: &mut Game) {
    let known = g.flags[MET_MAREN];
    if known {
        g.story.bushel.done |= MAREN;
    }
    if known {
        alive(g);
    }
    g.say(
        "Peck Skerry: Now come and look at this. These are the first jars we ever filled.\n\
        The jars are cold. Inside, grey fog turns over slowly, like somebody trying to get comfortable.\n\
        Peck Skerry: Light doesn't keep. Not shut away on its own. It goes cold, and then it goes THIS. You've met \
        it before. You had a nicer name for it.\n\
        We haven't been saving for the dark. We've been making it.",
    );
    g.say(
        "She lifts the basket off her head, looks at it, and hangs it on a jar.\n\
        Peck Skerry: I'm out. The rest of it is in Farwick, a village past Starfall that isn't on anyone's map. \
        That's rather the point of it.\n\
        Ada keeps the oldest one of all with her, and she never lets go of it. Be careful with her. She isn't \
        wicked. She's just been waiting a very long time.",
    );
}

fn alive(g: &mut Game) {
    g.say(
        "You tell her about the woman under the stars at Starfall, who sailed into the Hush and saw a light, and \
        followed it out.\n\
        Peck Skerry: ...What was her name?\n\
        Peck Skerry: Say it again.\n\
        Peck Skerry: I said no to her. I've been so sure, for three years, that saying no was the worst thing I ever \
        did. And she's up there looking at STARS.",
    );
}

fn recruit(g: &mut Game, _: (i32, i32)) {
    if g.flags[SKERRY_AGAIN] {
        return g.say(
            "Peck Skerry handed her hat in. Her actual hat! I don't know which box to put it in. There isn't a box \
            for that.\n\
            Still recruiting, though. I think. Is it all right to be recruiting?",
        );
    }
    g.say("Evening! Are you afraid of the dark? You are? So are we! Sign here for your free lamp.");
    g.ev.push_back(Ev::Ask(
        "Will you join the Bushel?".into(),
        vec![Ev::Say(
            "Lovely! Name? ...Occupation?\n\
            ...'Lamplighter.'\n\
            I'm sorry, there's a separate list for that. You're on it. You're all of it, actually. Somebody has \
            drawn a picture."
                .into(),
        )],
    ));
}

fn old_woman(g: &mut Game, _: (i32, i32)) {
    if g.story.bushel.did(ADA) {
        return g.say("Mind how you go, dear. And carry a spare. Always carry a spare.");
    }
    g.story.bushel.done |= ADA;
    g.say(
        "An old woman with a covered basket is looking up at the Salt Light. She has been standing here for some \
        time.\n\
        'Was it you who lit it? How kind. Thank you, dear. I do mean that.'\n\
        'I grew up with one just like it in my window. You don't think about it, do you? You think it's part of the \
        sky.'",
    );
    g.say(
        "A thread of light slips out from under the lid of her basket. She tucks it back in, the way you'd tuck in a \
        child.\n\
        'Oh, nothing. Just something I'm keeping safe.'\n\
        'It won't last, you know. They never do. But it's very pretty while somebody remembers.'",
    );
    g.autosave();
}

// ---------------------------------------------------------------- lamp posts, and who has been at them
/// Whether somebody has had a ladle in this place's lamps.
fn dim(g: &Game, map: usize) -> bool {
    match map {
        MOSS => g.flags[MOSS_LIT] && !g.story.bushel.did(HOME),
        KILN => g.flags[KILN_LIT] && !g.flags[SKERRY],
        LOW => g.flags[SKERRY] && !g.flags[SPRAKE],
        _ => false,
    }
}

/// Whether a basket is chalked beside them.
fn chalked(g: &Game, map: usize) -> bool {
    match map {
        MOSS => g.flags[MOSS_LIT],
        KILN => g.flags[KILN_LIT],
        SALT => g.flags[SALT_LIT],
        LOW => g.flags[SPRAKE],
        _ => false,
    }
}

fn posts(map: usize) -> Vec<(i32, i32)> {
    let m = &MAPS[map];
    (0..m.h())
        .flat_map(|y| (0..m.w()).map(move |x| (x, y)))
        .filter(|p| m.tile(p.0, p.1) == 'L')
        .collect()
}

/// A at a lamp post. False leaves it to the game.
fn post(g: &mut Game) -> bool {
    let (dim, wilf, tibb) = (dim(g, g.map), g.flags[WILF], g.flags[TIBB]);
    let s = match g.map {
        MOSS if dim && tibb => {
            g.story.bushel.done |= HOME;
            g.story.bushel.wash = 1;
            g.synth.sfx(Sfx::Beacon);
            g.say(
                "You take the lid off the jar. The green light climbs the post like a cat going home, and every lamp \
                in Mossmere takes a long, deep breath.\n\
                Somewhere on the lake, eleven frogs start to sing.",
            );
            g.ev.extend([Ev::Pay(300), Ev::Give(EMBERSEED, 2)]);
            g.autosave();
            return true;
        }
        MOSS if dim && wilf => {
            "This lamp post is barely glowing. Its missing measure must be with the others, at the Cooperage in \
            Kilnrow."
        }
        MOSS if dim => {
            "This lamp post is barely glowing. A little basket is chalked on it, with a line of very neat writing: \
            'ONE MEASURE, WITH THANKS.'\n\
            Below that, in much worse writing: 'gone to Wisperwood for more. W.'"
        }
        MOSS if chalked(g, MOSS) => {
            "The lamp post hums, full to the brim. Under the chalked basket it now says: 'RETURNED. ONE FLICKER \
            SHORT. SORRY. O. TIBB.'"
        }
        KILN if dim => {
            if tibb {
                "This lamp post is barely glowing. A little basket is chalked on it: 'THREE GILLS, WITH THANKS. \
                STORED BY THE SEA. M. SKERRY.'"
            } else {
                "This lamp post is barely glowing. A little basket is chalked on it: 'THREE GILLS, WITH THANKS.'"
            }
        }
        KILN if chalked(g, KILN) && !g.story.bushel.did(PARCEL) => {
            g.story.bushel.done |= PARCEL;
            g.say(
                "The lamp post is bright again. Under the chalked basket it says: 'RETURNED, WITH INTEREST. M. \
                SKERRY.'\n\
                A parcel is tied to the post with a very good knot. That must be the interest.",
            );
            g.ev.extend([Ev::Give(BRIGHT, 2), Ev::Give(HONEY, 2)]);
            g.autosave();
            return true;
        }
        KILN if chalked(g, KILN) => "The lamp post is bright again. 'RETURNED, WITH INTEREST. M. SKERRY.'",
        SALT if chalked(g, SALT) => {
            "A basket is chalked here too, but it has been crossed out. The writing under it is small and \
            old-fashioned.\n\
            'NOT THIS ONE. SOMEBODY IS WAITING FOR IT. A.F.'"
        }
        LOW if dim => {
            "This lamp post is barely glowing. There's no chalk on it, and no thank you either. Somebody just helped \
            themselves.\n\
            A handbill is stuck to the back: 'BOTTLED LIGHT! CIDER ISLE, BY THE ROAD. ASK FOR BARNABY.'"
        }
        LOW if chalked(g, LOW) => {
            "The lamp post is bright again. A basket is chalked on it, with a note: 'We're sorry about him. Dorrie.'"
        }
        _ => return false,
    };
    g.say(s);
    true
}

/// What people in the villages say about it. Nothing here gets in the way of a lesson they have to give.
fn gossip(g: &Game, x: i32, y: i32) -> Option<&'static str> {
    if g.lesson(x, y).is_some() {
        return None;
    }
    let dim = dim(g, g.map);
    Some(match (g.map, g.m().raw(x, y)) {
        (MOSS, '5') if dim && g.flags[TIBB] => {
            "Is that our light, in that jar? Oh, you clever thing. Any of the lamp posts will do."
        }
        (MOSS, '5') if dim => {
            "The lake's back, but have you seen our lamp posts? Hardly a glimmer. They were fine the night you lit \
            the beacon.\n\
            I saw someone up there at dusk with a basket on his head. Not carrying one. WEARING one."
        }
        (MOSS, '6') if dim && !g.flags[WILF] => {
            "A lad went by with a basket on his head and a soup ladle, off down Fernway to Whisperwood. I said good \
            morning. He said, 'No, it isn't me.'"
        }
        (KILN, '5') if dim && g.flags[WILF] && !g.flags[TIBB] => {
            "There's a hollow bit in the cliff, up by the Hearthhouse. Somebody goes in and out of it at night, and \
            you can hear them counting."
        }
        (KILN, '6') if dim && g.flags[TIBB] => {
            "I saw a woman with a blue band on her basket going south, to the top of Gullstep Shore. She carried \
            those jars as if they were asleep."
        }
        _ => return None,
    })
}

fn poke(g: &mut Game, x: i32, y: i32) -> bool {
    match (g.map, (x, y)) {
        (MOSS | KILN | SALT | LOW, _) if g.tile(g.map, x, y) == 'L' => return post(g),
        (KILN, (7, 0)) if !g.flags[WILF] => g.say(
            "A little basket is chalked on the cliff. If you knock, it sounds hollow. If you knock twice, somebody \
            inside says, 'No, it doesn't.'",
        ),
        (SHORE, (27, 0)) if !(g.flags[TIBB] && g.flags[KILN_LIT]) => {
            g.say("The bushes have been tied back with string, very neatly, to look as if they haven't.")
        }
        (COOPERAGE | CELLAR, DOOR) if !passable(g) => g.say(if g.map == COOPERAGE {
            "A door made of barrel staves. A chain runs from it, over a pulley, to the big brass scale."
        } else {
            "A door cut from one slab of salt, with a round eye in the middle. It looks as if it wants light. A lot \
            of it, all at once."
        }),
        (CELLAR, (10, 22))
            if !g.cleared[nooks::CELLAR_ROCK] && !g.cut_off() && !(g.knows(CRUMBLE) && g.helper(CRUMBLE).is_ok()) =>
        {
            // Nobody to crumble it: there is a bell.
            g.ev.push_back(Ev::Ask(
                "A great stone, cracked right through. None of your kin can break it just now, but there's a bell on \
                a string and a card: 'DELIVERIES.'\n\
                Ring it?"
                    .into(),
                vec![Ev::Do(|g| {
                    g.cleared[nooks::CELLAR_ROCK] = true;
                    g.synth.sfx(Sfx::Bell);
                    g.say(
                        "'Who is it?'\n\
                        '...'\n\
                        'Is it a delivery?'\n\
                        'Ooh, FINALLY.' With a great deal of grunting, somebody on the other side rolls the stone \
                        out of the way, and runs off to tell somebody else.",
                    );
                    g.autosave();
                })],
            ));
        }
        (RIME, (26, 17)) if g.flags[SKERRY] => g.say(
            "A soup ladle, frozen into the ice up to its handle. Somebody has drawn a small sad face next to it with \
            one finger.",
        ),
        (FOUNDRY, _)
            if matches!(g.here(FOUNDRY, x, y), Some(Ent::Keeper(SKERRY_AGAIN, _)))
                && g.flags[SKERRY_AGAIN]
                && g.flags[MET_MAREN] =>
        {
            if g.story.bushel.did(MAREN) {
                g.say(
                    "Peck Skerry: I'm going to row to Saltspire and knock on a door. I've been down to the jetty \
                    four times now.\n\
                    I got as far as the boat, the last time. I'd forgotten that I like boats.",
                );
            } else {
                g.story.bushel.done |= MAREN;
                alive(g);
                g.autosave();
            }
        }
        _ => return gossip(g, x, y).map(|s| g.say(s)).is_some(),
    }
    true
}

fn passable(g: &Game) -> bool {
    g.story.bushel.open || g.flags[if g.map == COOPERAGE { TIBB } else { SKERRY }]
}

fn arrive(g: &mut Game) {
    // A save made beyond a door is a save from after it opened.
    let open = matches!(g.map, COOPERAGE | CELLAR) && (g.y <= DOOR.1 || passable_for_good(g));
    let s = &mut g.story.bushel;
    *s = State { done: s.done, cur: s.cur, open, lift: open as i32 * 24, ..State::default() };
    // The strongbox has balanced ever since.
    if g.map == COOPERAGE && open {
        g.story.bushel.scale = Scale { stands: [Some(0), None, None, None, Some(4)], arms: None, pan: vec![1, 2, 3] };
        g.story.bushel.lean = 0;
    } else {
        g.story.bushel.lean = 40;
    }
    if g.map == CELLAR && open {
        g.story.bushel.turned = ANSWER;
    }
}

fn passable_for_good(g: &Game) -> bool {
    g.flags[if g.map == COOPERAGE { TIBB } else { SKERRY }]
}

/// The blocks to turn so that the whole measure reaches the door.
const ANSWER: u32 = 0b11011;

fn tick(g: &mut Game) {
    let s = &mut g.story.bushel;
    if s.wash > 0 {
        s.wash = (s.wash + 1) % 260;
    }
    if !matches!(g.map, COOPERAGE | CELLAR) {
        return;
    }
    let want = ((BOX - s.scale.weight()) * 40 / BOX).clamp(-24, 40);
    s.lean += (want - s.lean).signum();
    s.lift += (s.open as i32 * 24 - s.lift).signum();
}

// ---------------------------------------------------------------- drawing. `c` works in real pixels here: 32 to a
// tile.
/// A barrel whose foot stands on this tile.
pub fn barrel(c: &mut Canvas, x: i32, y: i32, mark: &str) {
    c.ellipse(x / 2 + 8, y / 2 + 14, 7, 2, INK, 0.3);
    c.rounded(x + 3, y - 6, 26, 36, 8, INK);
    c.rounded(x + 5, y - 4, 22, 32, 7, 0xa0683f);
    for (i, k) in [0x8a5636, 0xb87848, 0xc88d58, 0xb87848, 0x94603c].into_iter().enumerate() {
        c.fine(x + 6 + i as i32 * 4, y, 4, 26, k);
        c.fine(x + 6 + i as i32 * 4, y, 1, 26, 0x7a4a30);
    }
    for h in [3, 20] {
        c.fine(x + 4, y + h, 24, 4, 0x4a4458);
        c.fine(x + 5, y + h, 22, 2, 0x8f8aa0);
    }
    c.rounded(x + 6, y - 5, 20, 7, 3, 0x7a4a30);
    c.rounded(x + 8, y - 4, 16, 4, 2, 0xd8a068);
    if !mark.is_empty() {
        let o = c.org;
        c.org = (o.0 + x, o.1 + y);
        c.text_flat(8, 5, mark, 0x3a2430);
        c.org.0 -= 1;
        c.org.1 -= 1;
        c.text_flat(8, 5, mark, 0xfff8e8);
        c.org = o;
    }
}

/// A stoppered jar holding so many parts of light out of eight, centred on a point in logical pixels. A cold one holds
/// fog.
pub fn jar(c: &mut Canvas, x: i32, y: i32, light: i32, cold: bool, t: i32) {
    let (x, y) = (x * 2, y * 2);
    c.rounded(x - 9, y - 9, 18, 21, 5, INK);
    c.rounded(
        x - 7,
        y - 7,
        14,
        17,
        4,
        if cold {
            0x59607c
        } else {
            mix(0x6a7898, 0xffe27a, (light as f32 / 6.0).min(1.0))
        },
    );
    if cold {
        for i in 0..3 {
            let a = t as f32 * 0.03 + i as f32 * 2.1;
            c.rounded(
                x - 4 + (a.sin() * 3.0) as i32,
                y - 4 + i * 4,
                8,
                4,
                2,
                [0x9aa2bc, 0xb8bed2, 0x858db0][i as usize],
            );
        }
    } else if light > 0 {
        let r = 2 + light / 2;
        c.rounded(x - r, y + 1 - r + t / 24 % 2, r * 2, r * 2, r, 0xfffbe0);
    }
    c.fine(x - 5, y - 5, 2, 9, if cold { 0x8f97b4 } else { 0xf0f4ff });
    c.fine(x - 7, y - 13, 14, 6, INK);
    c.fine(x - 6, y - 12, 12, 4, 0x9a6440);
    c.fine(x - 6, y - 12, 12, 1, 0xc89060);
}

fn shelf(c: &mut Canvas, at: (i32, i32), t: i32, light: i32) {
    c.fine(0, -20, 32, 51, INK);
    c.fine(1, -19, 30, 49, 0x7a5040);
    c.fine(3, -17, 26, 45, 0x3a2830);
    for r in 0..2 {
        for i in 0..2 {
            let h = tiles::hash(at.0 * 2 + i, at.1 + r) as i32 & 7;
            jar(c, 5 + i * 6, -1 + r * 12, (light - h / 3).max(1), false, t + h * 7);
        }
        c.fine(2, 5 + r * 24, 28, 3, 0xa87450);
    }
}

fn hat(c: &mut Canvas, x: i32, y: i32) {
    c.rounded(x, y, 14, 11, 5, INK);
    c.rounded(x + 1, y + 1, 12, 9, 4, 0xcf9f5c);
    for i in 0..3 {
        c.fine(x + 3 + i * 3, y + 2, 1, 7, 0x8f6a44);
    }
    c.fine(x - 1, y + 8, 16, 3, INK);
    c.fine(x, y + 8, 14, 2, 0xdcb070);
}

fn paper(c: &mut Canvas) {
    c.fine(3, -12, 26, 40, INK);
    c.fine(4, -11, 24, 38, 0x8a5a40);
    c.fine(7, -8, 18, 28, 0xfdf3e0);
    chalk_basket(c, 16, -1, 0x5a4a60);
    for i in 0..4 {
        c.fine(9, 6 + i * 3, 14 - i % 2 * 4, 1, 0x8a7fa0);
    }
}

/// The gang's mark: an upturned basket in a few strokes.
fn chalk_basket(c: &mut Canvas, x: i32, y: i32, k: Rgb) {
    for (dx, dy, w) in [(-3, -5, 6), (-5, -4, 3), (2, -4, 3), (-7, 3, 14)] {
        c.fine(x + dx, y + dy, w, 1, k);
    }
    for (dx, h) in [(-6, 6), (5, 6), (-2, 6), (2, 6)] {
        c.fine(x + dx, y - 3, 1, h, k);
    }
    c.fine(x - 5, y, 10, 1, k);
}

fn scale(g: &Game, c: &mut Canvas, _t: i32) {
    let s = &g.story.bushel;
    // Lean is how far the box side hangs below the pan side.
    let dy = s.lean / 3;
    c.ellipse(8, 14, 8, 3, INK, 0.3);
    // The foot and the post.
    c.rounded(4, 22, 24, 9, 3, INK);
    c.rounded(5, 23, 22, 6, 2, 0xb07a40);
    c.fine(6, 23, 20, 1, 0xe8c070);
    c.fine(13, -34, 6, 58, INK);
    c.fine(14, -33, 4, 56, 0xd09a48);
    c.fine(14, -33, 1, 56, 0xf4d488);
    // The beam, in short steps from one end to the other.
    for i in -30..=30 {
        let y = -30 + i * dy / 30;
        c.fine(16 + i, y - 2, 1, 6, INK);
        c.fine(16 + i, y - 1, 1, 4, if i % 10 == 0 { 0xf4d488 } else { 0xd09a48 });
    }
    c.rounded(10, -39, 12, 12, 6, INK);
    c.rounded(12, -37, 8, 8, 4, 0xf4d488);
    for (side, up) in [(-1, -dy), (1, dy)] {
        let (x, top, y) = (16 + side * 30, -28 + up, 8 + up);
        for i in 0..18 {
            let w = i * 12 / 18;
            let yy = top + i * (y - top) / 18;
            c.fine(x - w, yy, 1, 2, 0x5a4a50);
            c.fine(x + w, yy, 1, 2, 0x5a4a50);
        }
        c.rounded(x - 17, y, 34, 7, 3, INK);
        c.rounded(x - 16, y + 1, 32, 4, 2, 0xd09a48);
        c.fine(x - 13, y + 1, 26, 1, 0xf4d488);
        if side > 0 {
            c.fine(x - 11, y - 16, 22, 17, INK);
            c.fine(x - 10, y - 15, 20, 15, 0x6a7890);
            c.fine(x - 10, y - 15, 20, 3, 0x95a4bc);
            c.fine(x - 3, y - 9, 6, 6, 0xf4d488);
            c.fine(x - 1, y - 7, 2, 3, INK);
        } else {
            for (i, b) in s.scale.pan.iter().enumerate() {
                let o = c.org;
                c.org = (o.0 + x - 26 + [0, 22, 11][i], o.1 + y - 29 - [0, 0, 21][i]);
                small_barrel(c, chalk(*b));
                c.org = o;
            }
        }
    }
}

fn small_barrel(c: &mut Canvas, mark: &str) {
    c.rounded(5, 6, 20, 24, 6, INK);
    c.rounded(6, 7, 18, 22, 5, 0xb87848);
    c.fine(6, 11, 18, 2, 0x5f5870);
    c.fine(6, 23, 18, 2, 0x5f5870);
    c.text_flat(8, 6, mark, 0xfff8e8);
}

fn salt(g: &Game, c: &mut Canvas, at: (i32, i32), t: i32) {
    let Some(i) = SALTS.iter().position(|s| s.0 == at) else { return };
    let slash = SALTS[i].2 ^ (g.story.bushel.turned >> i & 1 == 1);
    let lit = beam(g.story.bushel.turned).runs.iter().any(|r| r.1 == at);
    let cloudy = SALTS[i].1;
    let (edge, body, high) = if cloudy {
        (0x8f7f98, 0xc9b6c4, 0xeadfe6)
    } else {
        (0x6a9ab8, 0xb4e0ec, 0xf4ffff)
    };
    c.ellipse(8, 14, 7, 2, INK, 0.3);
    c.rounded(4, 23, 24, 8, 3, INK);
    c.rounded(5, 24, 22, 5, 2, 0x7a6f8c);
    if lit {
        c.ellipse(8, 6, 10, 10, 0xffe9a0, 0.22 + 0.04 * (t as f32 * 0.08).sin());
    }

    // A thin slab standing on its edge, leaning one way or the other: first its outline, then the salt.
    let x = |k: i32| if slash { 3 + k } else { 28 - k };
    for k in 0..26 {
        c.fine(x(k) - 2, 11 - k, 5, 15, INK);
    }
    for k in 0..26 {
        let y = 13 - k;
        c.fine(
            x(k),
            y,
            1,
            11,
            if k < 2 || k > 23 {
                edge
            } else if (k + 4) % 9 < 2 {
                high
            } else {
                body
            },
        );
        c.fine(x(k), y, 1, 2, high);
        c.fine(x(k), y + 9, 1, 2, edge);
        if cloudy && k % 4 < 2 {
            c.fine(x(k), y + 3 + k * 5 % 4, 1, 3, 0x9a8298);
        }
    }
}

fn boat(c: &mut Canvas) {
    // Three tiles wide, keel up.
    c.ellipse(24, 14, 25, 3, INK, 0.3);
    for x in [14, 74] {
        c.fine(x, 14, 8, 16, INK);
        c.fine(x + 1, 15, 6, 13, 0x8a5a40);
    }
    for i in 0..22 {
        let w = 46 - (22 - i) * (22 - i) / 16;
        c.fine(
            48 - w,
            -6 + i,
            w * 2,
            1,
            if i == 0 || i == 21 {
                INK
            } else if i < 4 {
                0x7fb0d0
            } else if i % 6 == 0 {
                0x2f5f88
            } else {
                0x4a86b4
            },
        );
        c.fine(48 - w - 1, -6 + i, 2, 1, INK);
        c.fine(48 + w - 1, -6 + i, 2, 1, INK);
    }
    c.fine(20, -9, 56, 4, INK);
    c.fine(21, -8, 54, 2, 0xe8dcd0);
    c.fine(2, 18, 92, 3, INK);
    c.fine(3, 18, 90, 1, 0xd8b088);
}

fn cart(c: &mut Canvas, open: bool, t: i32) {
    // Centred on its middle tile, three tiles wide.
    c.ellipse(8, 14, 25, 3, INK, 0.3);
    for x in [-26, 42] {
        c.rounded(x, 12, 18, 18, 9, INK);
        c.rounded(x + 3, 15, 12, 12, 6, 0x8a5a40);
        c.rounded(x + 7, 19, 4, 4, 2, 0xf0cfa4);
    }
    c.fine(-31, 0, 94, 20, INK);
    c.fine(-30, 1, 92, 6, 0xdca86c);
    c.fine(-30, 7, 92, 11, 0x9a4a5a);
    for i in 0..6 {
        c.fine(-28 + i * 16, 8, 6, 9, 0xe0b030);
    }
    for x in [-29, 58] {
        c.fine(x, -40, 4, 42, INK);
        c.fine(x + 1, -39, 2, 40, 0xd8b088);
    }
    for i in 0..12 {
        let k = if i % 2 == 0 { 0xe0b030 } else { 0xfdf3e0 };
        c.fine(-34 + i * 8 + 2, -44, 8, 12, k);
        c.fine(-34 + i * 8 + 3, -32, 6, 3, k);
    }
    c.fine(-33, -46, 98, 2, INK);
    for i in 0..7 {
        if open || i % 3 != 1 {
            let h = tiles::hash(i, 5) as i32 & 31;
            if open {
                c.ellipse(-10 + i * 6, -4, 5, 5, 0xffe08a, 0.16);
            }
            jar(c, -11 + i * 6, -6, if open { 4 } else { 0 }, false, t + h);
        }
    }
}

fn at_tile(c: &mut Canvas, x: i32, y: i32, f: impl FnOnce(&mut Canvas)) {
    let o = c.org;
    c.org = (o.0 + x * P, o.1 + y * P);
    f(c);
    c.org = o;
}

/// Below everyone: chalk marks, doors, beams of light, and the pond that got its light back.
fn floor(g: &Game, c: &mut Canvas, t: i32) {
    match g.map {
        MOSS | KILN | SALT | LOW if chalked(g, g.map) => {
            for (x, y) in posts(g.map) {
                at_tile(c, x, y + 1, |c| {
                    chalk_basket(c, 24, 9, 0xfdf3e0);
                    if g.map == SALT {
                        for i in -7..8 {
                            c.fine(24 + i, 8 + i / 2, 2, 1, 0xfdf3e0);
                        }
                    }
                });
            }
        }
        WHISPER if g.flags[WILF] => {
            for i in 0..9 {
                let (x, y) = (10 + i % 3, 10 + i / 3);
                if g.tile(WHISPER, x, y) != '~' {
                    continue;
                }
                let a = t as f32 * 0.04 + i as f32 * 1.9;
                at_tile(c, x, y, |c| {
                    c.ellipse(
                        8 + (a.cos() * 4.0) as i32,
                        8 + (a.sin() * 3.0) as i32,
                        5,
                        3,
                        0xbfffd0,
                        0.25 + 0.15 * (a * 1.7).sin(),
                    );
                    c.fine(16 + (a.cos() * 9.0) as i32, 15 + (a.sin() * 6.0) as i32, 3, 2, 0xf0ffe0);
                });
            }
        }
        RIME if g.flags[SKERRY] => at_tile(c, 26, 17, |c| {
            c.rounded(2, 12, 28, 16, 8, 0xdff2fa);
            c.rounded(5, 14, 22, 11, 5, 0xf6fdff);
            c.fine(8, 20, 7, 1, 0xa9d4e8);
            c.fine(18, 23, 5, 1, 0xa9d4e8);
            c.fine(15, -4, 4, 22, INK);
            c.fine(16, -3, 2, 20, 0xb8bccb);
            c.fine(16, -3, 1, 20, 0xf0f2fa);
        }),
        _ => {}
    }
    match g.map {
        KILN => at_tile(c, 7, 0, |c| {
            if g.flags[WILF] {
                // A barrel lid for a door, standing ajar.
                c.rounded(1, 7, 13, 25, 6, INK);
                c.rounded(3, 9, 9, 21, 4, 0xa0683f);
                c.fine(5, 10, 1, 19, 0x7a4a30);
                c.fine(9, 10, 1, 19, 0x7a4a30);
                c.fine(3, 14, 9, 2, 0x8f8aa0);
                c.fine(3, 24, 9, 2, 0x8f8aa0);
            } else {
                chalk_basket(c, 16, 17, 0xfdf3e0)
            }
        }),
        COOPERAGE | CELLAR => {
            let up = if g.flags[if g.map == COOPERAGE { TIBB } else { SKERRY }] {
                24
            } else {
                g.story.bushel.lift
            };
            if g.map == CELLAR {
                let b = beam(g.story.bushel.turned);
                for (a, z, n) in &b.runs {
                    ray(c, *a, *z, *n, t);
                }
                if up > 0 {
                    ray(c, (10, 6), (10, 3), WHOLE, t);
                }
                at_tile(c, 10, 5, |c| {
                    if up < 24 {
                        let h = 32 - up * 28 / 24;
                        c.fine(0, 0, 32, h, INK);
                        c.fine(2, 0, 28, h - 2, 0xc4dce8);
                        for i in 0..3 {
                            c.fine(6 + i * 8, 0, 2, h - 2, 0xa4c4d6);
                        }
                        if h > 26 {
                            c.rounded(8, 7, 16, 16, 8, INK);
                            c.rounded(10, 9, 12, 12, 6, mix(0x4a5a78, 0xffe27a, b.door as f32 / 8.0));
                        }
                    }
                });
            } else {
                at_tile(c, 10, 5, |c| {
                    if up < 24 {
                        let h = 32 - up * 28 / 24;
                        c.fine(0, 0, 32, h, INK);
                        for i in 0..5 {
                            c.fine(1 + i * 6, 0, 5, h - 2, if i % 2 == 0 { 0xa0683f } else { 0xb87848 });
                        }
                        for y in [6, 21] {
                            if h > y + 5 {
                                c.fine(1, y, 30, 4, 0x4a4458);
                                c.fine(1, y, 30, 2, 0x8f8aa0);
                            }
                        }
                    }
                });
                // The chain from the scale to the door.
                for i in 0..13 {
                    at_tile(c, 10, 6, |c| c.fine(15 - i % 2, i * 3 - 4 - up / 3, 3, 2, 0x6a5f70));
                }
            }
        }
        _ => {}
    }
}

/// A stretch of light from one tile's middle to another's, as bright as its share.
fn ray(c: &mut Canvas, a: (i32, i32), z: (i32, i32), n: i32, t: i32) {
    let mid = |p: (i32, i32)| (p.0 * P + 16, p.1 * P + 10);
    // Light ends at the wall, not inside it.
    let wall = z != DOOR && MAPS[CELLAR].raw(z.0, z.1) == '%';
    let (a, mut z) = (mid(a), mid(z));
    if wall {
        z = (z.0 + (a.0 - z.0).signum() * 17, z.1 + (a.1 - z.1).signum() * 12);
    }
    for (w, col, k) in [(n + 5, 0xffd070, 26 + n * 8), (n / 2 + 1, 0xfff2b0, 70 + n * 20)] {
        let pulse = if n == WHOLE { (t / 14 % 2) * 6 } else { 0 };
        let (x0, x1, y0, y1) = (a.0.min(z.0), a.0.max(z.0), a.1.min(z.1), a.1.max(z.1));
        let (x0, x1, y0, y1) = if y0 == y1 {
            (x0, x1, y0 - w / 2, y0 - w / 2 + w - 1)
        } else {
            (x0 - w / 2, x0 - w / 2 + w - 1, y0, y1)
        };
        for y in y0..=y1 {
            for x in x0..=x1 {
                c.blend_dot(x, y, col, (k + pulse) as u32);
            }
        }
    }
}

/// Above everyone: dim lamps, the barrel in your arms, and light coming home.
fn paint(g: &Game, c: &mut Canvas, t: i32) {
    if dim(g, g.map) {
        for (x, y) in posts(g.map) {
            at_tile(c, x, y, |c| {
                c.ellipse(8, -5, 11, 11, 0x4a5a78, 0.10);
                c.ellipse(8, -4, 4, 5, 0x4a4468, 0.74);
                c.fine(15, -8, 3, 4, if t / 20 % 5 == 0 { 0xc09a50 } else { 0xffd86a });
            });
        }
    }
    let w = g.story.bushel.wash;
    if w > 0 && g.map == MOSS {
        for (i, (x, y)) in posts(MOSS).into_iter().enumerate() {
            at_tile(c, x, y, |c| {
                for r in 0..3 {
                    let a = w - r * 26 - i as i32 * 30;
                    if (1..130).contains(&a) {
                        c.ellipse(8, -4, a * 2 / 3, a / 2, 0xd8ffb0, 0.20 * (1.0 - a as f32 / 130.0));
                    }
                }
            });
        }
    }
    if let (COOPERAGE, Some(b)) = (g.map, g.story.bushel.scale.arms) {
        let k = if g.prog > 0 { g.prog } else { 48 };
        let (x, y) = (g.from.0 * P + (g.x - g.from.0) * P * k / 48, g.from.1 * P + (g.y - g.from.1) * P * k / 48);
        let o = c.org;
        c.org = (o.0 + x, o.1 + y - 40 + (g.prog / 12 % 2));
        small_barrel(c, chalk(b));
        c.org = o;
    }
}

// ---------------------------------------------------------------- the page in the journal
/// Someone in the ledger, and how things stand with them: the last line that holds counts.
pub struct Member {
    pub name: &'static str,
    pub rank: &'static str,
    pub look: Look,
    pub now: &'static [(When, &'static str)],
}

const fn after(f: &'static [usize]) -> When {
    When::after(f)
}

pub static LEDGER: &[Member] = &[
    Member {
        name: "Wilf",
        rank: "Pint",
        look: LOOK_WILF,
        now: &[
            (after(&[WILF]), "Afraid of the dark. Joined for the free lamp. Bad at secrets."),
            (after(&[SKERRY]), "Promoted, and posted to Rimeholm to scoop light out of the ice."),
            (
                after(&[WILF_AGAIN]),
                "Acting Deputy Under-Peck for Ice. Wants to go home. Can't, because of a ladle.",
            ),
            (
                after(&[LAST_DOOR]),
                "Opened the last door in the Granary, without being told to. Then apologised to the door.",
            ),
            (after(&[FARWICK_LIT]), "Ada's assistant in Farwick. Sleeps under the lamp. Nobody minds."),
        ],
    },
    Member {
        name: "Mags",
        rank: "Pint",
        look: LOOK_MAGS,
        now: &[
            (after(&[MAGS]), "Carries the barrels at the Cooperage. Has opinions about the stairs."),
            (
                after(&[farwick::MAGS]),
                "Carries the jars at the Granary. Has more opinions, because it has more stairs.",
            ),
            (after(&[FARWICK_LIT]), "Minds the lamp posts in Mossmere. Has only broken the one."),
        ],
    },
    Member {
        name: "Orrin",
        rank: "Pint",
        look: LOOK_ORRIN,
        now: &[
            (after(&[ORRIN]), "Chalks the labels at the Cooperage. Sorry about the heavy one."),
            (
                after(&[farwick::ORRIN]),
                "Gave you a visitor's form at the Granary. It was the first one ever filled in.",
            ),
            (
                after(&[FARWICK_LIT]),
                "Home in Wickhollow, chalking a number on every lamp post. The numbers don't come out right.",
            ),
        ],
    },
    Member {
        name: "Tibb",
        rank: "Peck, red band",
        look: look::TIBB,
        now: &[
            (
                after(&[TIBB]),
                "Keeps the books and weighs light to the nearest flicker. Would like to be asked to a party.",
            ),
            (
                after(&[farwick::TIBB]),
                "Moved to the Granary with all his books. Says the lids are safe with him. They weren't.",
            ),
            (
                after(&[FARWICK_LIT]),
                "Checks every lamp in Low Harbour, twice a night. Has been to a party. Is still talking about it.",
            ),
        ],
    },
    Member {
        name: "Bodkin",
        rank: "Pint",
        look: LOOK_BODKIN,
        now: &[(after(&[BODKIN]), "Lookout at the Salt Cellar. Looks out. Doesn't always notice.")],
    },
    Member {
        name: "Lettice",
        rank: "Pint",
        look: LOOK_LETTICE,
        now: &[(
            after(&[LETTICE]),
            "Joined because of her gran, who sat in the dark from one autumn to the next spring.",
        )],
    },
    Member {
        name: "Skerry",
        rank: "Peck, blue band",
        look: look::SKERRY,
        now: &[
            (
                after(&[SKERRY]),
                "A boatwoman who hasn't rowed in three years. Hard to argue with. Bound for the isles.",
            ),
            (
                after(&[SKERRY_AGAIN]),
                "Has handed in her hat. She found out what becomes of light that is shut away.",
            ),
            (after(&[FARWICK_LIT]), "Rowing again. She brings the people of Farwick home, one boat at a time."),
        ],
    },
    Member {
        name: "Dorrie",
        rank: "Pint",
        look: LOOK_DORRIE,
        now: &[
            (
                after(&[DORRIE]),
                "Kept the queue for Sprake's cart on Cider Isle, until she asked who was saving it.",
            ),
            (after(&[SPRAKE]), "Gave everybody's light back. Has opened a complaints book."),
        ],
    },
    Member {
        name: "Sprake",
        rank: "Peck, yellow band",
        look: look::SPRAKE,
        now: &[
            (
                after(&[SPRAKE]),
                "Sold bottled light that went out in a week. Packing up for somewhere with bigger jars.",
            ),
            (after(&[farwick::SPRAKE]), "Caught leaving the Granary with the best jars under his coat."),
            (
                after(&[FARWICK_LIT]),
                "Polishes lamp posts in Kilnrow, and is paid by the shine. They have never been shinier.",
            ),
        ],
    },
    Member {
        name: "Clem",
        rank: "Pint",
        look: LOOK_CLEM,
        now: &[(after(&[CLEM]), "Makes lids at the Old Foundry. Has touched all five hundred.")],
    },
    Member {
        name: "Hobday",
        rank: "Pint",
        look: LOOK_HOBDAY,
        now: &[
            (after(&[HOBDAY]), "Tried to scoop lava at Ashfall Crater. Down to no ladles and one eyebrow."),
            (after(&[HOBDAY, FARWICK_LIT]), "Minds the lamp on the crater path. The eyebrow is growing back."),
        ],
    },
    Member {
        name: "Ada",
        rank: "Who the Bushel does it for",
        look: look::ADA,
        now: &[
            (
                after(&[farwick::ADA]),
                "Waited forty years for somebody to light a lamp. Asks everyone if they've eaten.",
            ),
            (after(&[FARWICK_LIT]), "Keeper of the Farwick lamp. She has never once been late."),
            (after(&[farwick::REPLY]), "Has had an answer. She is writing back."),
        ],
    },
];

static PORTRAITS: LazyLock<Vec<Sprite>> =
    LazyLock::new(|| LEDGER.iter().map(|m| tiles::person(m.look, false)[1][0].clone()).collect());
fn known(g: &Game, m: &Member) -> Option<&'static str> {
    m.now.iter().rev().find(|l| l.0.holds(&g.flags)).map(|l| l.1)
}

/// Where to look next. It answers for every order in which an old save can take the scenes.
pub fn lead(g: &Game) -> &'static str {
    let f = |i: usize| g.flags[i];
    if !f(WILF) {
        "Someone in a basket hat was seen in Whisperwood."
    } else if !f(TIBB) {
        "Wilf's label says: the Cooperage, Kilnrow. Knock on the cliff."
    } else if !g.story.bushel.did(HOME) {
        "Take Mossmere's light home. Any lamp post there will do."
    } else if !f(KILN_LIT) {
        "Another store lies by the sea, beyond the fog at Kilnrow."
    } else if !f(SKERRY) {
        "Peck Skerry keeps a cave at the top of Gullstep Shore."
    } else if !f(SALT_LIT) {
        "The Bushel has gone out to the isles. The ferry leaves from Saltspire."
    } else if !f(SPRAKE) {
        "Someone sells bottled light by the road on Cider Isle."
    } else if !f(SKERRY_AGAIN) {
        "Five hundred jar lids were ordered from the Old Foundry."
    } else if f(233) {
        "Every lamp has somebody. That was the whole idea."
    } else if f(FARWICK_LIT) {
        "Farwick is lit. Ada still wonders who had her letters. Somebody at the Tallow Light would know."
    } else if !f(F_END) && !(f(WILF_AGAIN) && f(CLEM) && f(HOBDAY)) {
        "There are basket hats in snow, in ash and by the foundry, too."
    } else if !f(F_END) {
        "The way to Farwick is lost in fog, and only the Tallow Light reaches that far."
    } else if !f(CORRIE_FLATS) && !(f(WILF_AGAIN) && f(CLEM) && f(HOBDAY)) {
        "One basket hat is on Thunder Flats, and more are in snow, in ash and by the foundry."
    } else if !f(CORRIE_FLATS) {
        "Someone in a basket hat is counting jars on Thunder Flats. You know that satchel."
    } else if !(f(WILF_AGAIN) && f(CLEM) && f(HOBDAY)) {
        "Farwick lies past Starfall. There are basket hats in snow, in ash and by the foundry, too."
    } else {
        "Farwick. Past Starfall, and not on anyone's map."
    }
}

const PAGE: Page = Page {
    title: "The Bushel",
    open: |g| g.flags[WILF],
    draw: |g, c, t| {
        let cur = g.story.bushel.cur.min(LEDGER.len() - 1);
        c.panel(8, 24, 116, 172);
        for (i, m) in LEDGER.iter().enumerate() {
            let y = 30 + i as i32 * 13;
            if i == cur {
                c.select(12, y - 1, 108, 13);
            }
            let on = known(g, m).is_some();
            c.text(20, y, if on { m.name } else { "- - -" }, if on { CREAM } else { 0x7a6f98 });
        }
        c.panel(128, 24, 184, 172);
        let m = &LEDGER[cur];
        c.ellipse(220, 66, 34, 30, 0xffe08a, 0.10);
        c.ellipse(220, 66, 22, 20, 0xffe08a, 0.12);
        c.ellipse(220, 78, 9, 3, INK, 0.4);
        match known(g, m) {
            Some(s) => {
                big(c, &PORTRAITS[cur], 220, 58 - t / 30 % 2);
                c.text_center(220, 100, m.name, AMBER);
                c.text_center(220, 114, m.rank, DIM);
                for (j, l) in wrap(s, 166).iter().take(5).enumerate() {
                    c.text(138, 131 + j as i32 * 13, l, CREAM);
                }
            }
            None => {
                c.text_big(220, 50, "?", 4, DIM);
                c.text_center(220, 114, "Not met yet", DIM);
            }
        }
        c.panel(8, 200, 304, 36);
        for (j, l) in wrap(lead(g), 284).iter().take(2).enumerate() {
            c.text(18, 206 + j as i32 * 13, l, AMBER);
        }
    },
    keys: |g, p| {
        let (n, cur) = (LEDGER.len(), &mut g.story.bushel.cur);
        if p.hit(Pad::DOWN) {
            *cur = (*cur + 1) % n;
        }
        if p.hit(Pad::UP) {
            *cur = (*cur + n - 1) % n;
        }
    },
};

/// A sprite at twice its size, centred on a point.
fn big(c: &mut Canvas, s: &Sprite, x: i32, y: i32) {
    for sy in 0..s.h {
        for sx in 0..s.w {
            let p = s.px[(sy * s.w + sx) as usize];
            if p != 0 {
                c.fine(x * 2 + (sx * 2 - s.w), y * 2 + (sy * 2 - s.h), 2, 2, p & 0xffffff);
            }
        }
    }
}

// ---------------------------------------------------------------- everything
use Ent::{Actor, If, Keeper as K, Nook, Npc, Thing as It, Warp};

/// The gang has gone out to the isles.
const ABROAD: When = When::after(&[SKERRY]);
pub static FEATURE: Feature = Feature {
    maps: &[
        Map {
            name: "The Cooperage",
            biome: Biome::Indoor,
            tune: Tune::Kilnrow,
            roof: 0,
            lit_by: TIBB,
            dark: false,
            wild: &[],
            lvls: (0, 0),
            rows: &[
                "|||||||||||||||||||||",
                "||||||jjkkkkkjj||||||",
                "||||||_________||||||",
                "||||||cc__T__cc||||||",
                "||||||p_______p||||||",
                "||||||||||_||||||||||",
                "|B_________________B|",
                "|___s___________s___|",
                "|________lml________|",
                "|___________________|",
                "|B_________________B|",
                "||||_|||||_|||||_||||",
                "|k_____k|___|k_____k|",
                "|___M___|H__|___O___|",
                "|______B|___|_____s_|",
                "|_s____B|__N|_s_____|",
                "|||||||||___||||X||||",
                "|||||||||___|||C_f|||",
                "||||||||||1||||||||||",
            ],
            ents: &[
                ('1', 'x', Warp(KILN, '(', DOWN)),
                ('T', '_', K(TIBB, DOWN)),
                ('M', '_', K(MAGS, UP)),
                ('O', '_', K(ORRIN, UP)),
                ('B', '_', It(&BARREL)),
                ('s', '_', It(&STAND)),
                ('l', '_', It(&PAN)),
                ('m', '_', It(&POST)),
                ('j', '_', It(&SHELF)),
                ('H', '_', It(&HATS)),
                ('N', '_', It(&NOTICE)),
                ('X', '_', Nook(nooks::COOPERAGE_DARK, skills::Thing::Snag(SHINE))),
                ('C', '_', It(&COLD)),
                (
                    'f',
                    '_',
                    Nook(
                        nooks::COOPERAGE_BOX,
                        skills::Thing::Find(&[Prize::Charm(WARM_STONE), Prize::Item(BRIGHT, 1)]),
                    ),
                ),
            ],
        },
        Map {
            name: "The Salt Cellar",
            biome: Biome::Cave,
            tune: Tune::Cave,
            roof: 0,
            lit_by: SKERRY,
            dark: false,
            wild: &[],
            lvls: (0, 0),
            rows: &[
                "%%%%%%%%%%%%%%%%%%%%%",
                "%%%%%%jjjjCjjjj%%%%%%",
                "%%%%%ooooooooooo%%%%%",
                "%%%%%obbboSooofo%%%%%",
                "%%%%%%ooooooooo%%%%%%",
                "%%%%%%%%%%q%%%%%%%%%%",
                "%%%%qqqqqqqqJqJqq%%%%",
                "%%%%JqqqqqqqMqMqq%%%%",
                "%%%%qqqqqqqqqqqqq%%%%",
                "%%%%qqqqqqMqqqMqq%%%%",
                "%%%%>qqqqqqqMqqqq%%%%",
                "%%%%qqqqqqqqqqqqq%%%%",
                "%%%%qqqqqqqqqqqqq%%%%",
                "%%%%JqqqqqMqMqMqq%%%%",
                "%%%%qqqqqqqqqqqqq%%%%",
                "%%%%%%%%%%o%%%%%%%%%%",
                "%%%%^oooooooooooo%%%%",
                "%%%ooooooooooooLoo%%%",
                "%%%oKKoooooooooooo%%%",
                "%%%oooBooooooooKKo%%%",
                "%%%%oooooooooooo^%%%%",
                "%%%%%%%%%%o%%%%%%%%%%",
                "%%%%%%%%%%R%%%%%%%%%%",
                "%%%%%%%%%%o%%%%%%%%%%",
                "%%%%%%oooooooN%%%%%%%",
                "%%%%~~~oooooooo%%%%%%",
                "%%%~~~~~ooooooo^%%%%%",
                "%%%%~~~~ooooooo%%%%%%",
                "%%%%%%%%%ooo%%%%%%%%%",
                "%%%%%%%%%%1%%%%%%%%%%",
            ],
            ents: &[
                ('1', 'o', Warp(SHORE, '(', DOWN)),
                ('S', 'o', K(SKERRY, DOWN)),
                ('B', 'o', K(BODKIN, RIGHT)),
                ('L', 'o', K(LETTICE, LEFT)),
                ('J', 'q', It(&SHARE)),
                ('M', 'q', It(&SALT_BLOCK)),
                ('>', 'q', It(&OLD_LAMP)),
                ('b', 'o', It(&BOAT)),
                ('j', 'o', It(&SHELF)),
                ('K', 'o', It(&BARREL)),
                ('N', 'o', It(&NOTICE)),
                ('C', 'o', It(&COLD)),
                ('R', 'o', Nook(nooks::CELLAR_ROCK, skills::Thing::Snag(CRUMBLE))),
                (
                    'f',
                    'o',
                    Nook(nooks::CELLAR_BOX, skills::Thing::Find(&[Prize::Item(RILLHEART, 1), Prize::Item(HONEY, 2)])),
                ),
            ],
        },
    ],
    patches: &[
        // Act 1 to 3: a pond, a cliff, a cave and a quay.
        Patch::Add(WHISPER, &[(12, 12)], '(', ':', If(When::before(&[SKERRY]), ':', &K(WILF, RIGHT))),
        Patch::Add(KILN, &[(7, 0)], '(', 'V', If(When::after(&[WILF]), '#', &Warp(COOPERAGE, '1', UP))),
        Patch::Add(SHORE, &[(27, 0)], '(', 'V', If(When::after(&[TIBB, KILN_LIT]), 'T', &Warp(CELLAR, '1', UP))),
        Patch::Add(
            SALT,
            &[(15, 12)],
            '(',
            's',
            If(When::after(&[SALT_LIT, SKERRY]).until(&[CORRIE_FLATS]), 's', &Actor(look::ADA, RIGHT, old_woman)),
        ),
        // Act 5: the isles.
        Patch::Add(
            LOW,
            &[(10, 8)],
            '(',
            '.',
            If(ABROAD.until(&[FARWICK_LIT]), '.', &Actor(look::pint(0xb07a58), DOWN, recruit)),
        ),
        Patch::Add(LOW, &[(9, 8)], '[', '.', If(ABROAD.until(&[FARWICK_LIT]), '.', &It(&DESK))),
        Patch::Add(RIME, &[(25, 17)], '(', '.', If(ABROAD, '.', &K(WILF_AGAIN, UP))),
        Patch::Add(CIDER, &[(11, 8)], '(', '.', If(ABROAD, '.', &K(DORRIE, RIGHT))),
        Patch::Add(CIDER, &[(10, 8)], ')', '.', If(ABROAD, '.', &K(SPRAKE, DOWN))),
        Patch::Add(CIDER, &[(7, 8), (8, 8), (9, 8)], '[', '.', If(ABROAD, '.', &It(&STALL))),
        Patch::Add(
            CIDER,
            &[(7, 9)],
            '{',
            '.',
            If(
                ABROAD,
                '.',
                &Npc(
                    look::KEEPER,
                    UP,
                    &[
                        (
                            F_ALWAYS,
                            "I bought a bottle of light last market day. It was lovely for a week. Now it's a \
                            bottle.\n\
                            He says I must have been looking at it too much.",
                        ),
                        (
                            SPRAKE,
                            "I got my money back! Well. I got somebody's money back.\n\
                            My light's gone up that apple tree, and it won't come down. It looks happy.",
                        ),
                    ],
                ),
            ),
        ),
        Patch::Add(
            CIDER,
            &[(5, 9)],
            '}',
            '.',
            If(
                ABROAD,
                '.',
                &Npc(
                    look::ELDER,
                    RIGHT,
                    &[
                        (
                            F_ALWAYS,
                            "Three hundred coins, for something that used to come out of the lamp posts for nothing? \
                            ...Two bottles, please. It's for my stairs.",
                        ),
                        (
                            SPRAKE,
                            "I've put a candle on the stairs instead. My grandmother would have thought of that \
                            straight away.",
                        ),
                    ],
                ),
            ),
        ),
        Patch::Add(FOUNDRY, &[(12, 11)], '(', '.', If(ABROAD, '.', &K(CLEM, DOWN))),
        Patch::Add(FOUNDRY, &[(16, 8)], ')', '.', If(ABROAD, '.', &K(SKERRY_AGAIN, DOWN))),
        Patch::Add(FOUNDRY, &[(18, 8), (17, 7), (13, 11)], '[', '.', If(ABROAD, '.', &It(&LIDS))),
        Patch::Add(FOUNDRY, &[(14, 8), (15, 7)], '{', '.', If(ABROAD, '.', &It(&COLD))),
        Patch::Add(ASH, &[(21, 20)], '(', '.', If(ABROAD, '.', &K(HOBDAY, RIGHT))),
        Patch::Add(ASH, &[(20, 20)], '[', '.', If(ABROAD, '.', &It(&CRACK))),
    ],
    duels: DUELS,
    gates: &[Gate {
        keeper: SPRAKE,
        when: When::after(&[DORRIE]),
        text: "Form a queue, form a queue! See the young lady with the ladle. We're a respectable business.",
    }],
    lines: &[
        Line {
            map: SALT,
            mark: '4',
            when: When::after(&[MARLO, SKERRY]),
            text: "Skerry? In a basket? ...She was our boatwoman. Best on the coast. She told Maren it wasn't safe, \
                and it wasn't.\n\
                I never blamed her for a minute. I never said so, either. I thought she'd know.",
        },
        Line {
            map: SALT,
            mark: '4',
            when: When::after(&[MARLO, SKERRY_AGAIN, MET_MAREN]),
            text: "Maren's coming home! And there's a letter from Skerry. It just says, 'Is it all right if I come \
                too?'\n\
                I've written YES so big that it won't fit in the envelope.",
        },
    ],
    pages: &[PAGE],
    arrive,
    tick,
    poke,
    floor,
    paint,
    blocks: |g, x, y| matches!(g.map, COOPERAGE | CELLAR) && (x, y) == DOOR && !passable(g),
    save: |g| {
        if g.story.bushel.done > 0 {
            format!("bushel {}\n", g.story.bushel.done)
        } else {
            String::new()
        }
    },
    load: |g, k, n| {
        if let ("bushel", Some(v)) = (k, n.first()) {
            g.story.bushel.done = (*v).clamp(0, 255) as u8;
        }
    },
    ..Feature::PLAIN
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::{Foe, Kin, Outcome};
    use std::collections::{HashMap, HashSet, VecDeque};

    const BTN: [u16; 4] = [Pad::UP, Pad::DOWN, Pad::LEFT, Pad::RIGHT];
    /// Has crumbled, shone and pruned before.
    const ABLE: &[u16] = &[5, 19, 11];
    /// Suits nothing at all.
    const DUFFER: &[u16] = &[4];
    const LIT: &[usize] = &[F_START, MOSS_LIT, KILN_LIT, SALT_LIT];

    fn resume(s: &str) -> Game {
        let mut g = Game::new(9, Some(&format!("{s}\ncorrie 1\n")));
        assert!(g.has_save(), "refused: {s}");
        g.drawing = false;
        press(&mut g, Pad::A);
        run(&mut g, 0, 40);
        g
    }

    fn save_at(g: &Game, map: usize, x: i32, y: i32, d: u8) -> String {
        g.to_save()
            .lines()
            .map(|l| if l.starts_with("pos") { format!("pos {map} {x} {y} {d}") } else { l.into() })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn at(map: usize, x: i32, y: i32, d: u8, team: &[u16], flags: &[&[usize]]) -> Game {
        let mut g = Game::new(9, None);
        g.party = team.iter().map(|s| Kin::new(*s, 30)).collect();
        for f in flags.concat() {
            g.flags[f] = true;
        }
        g.flags[F_START] = true;
        g.coins = 1000;
        resume(&save_at(&g, map, x, y, d))
    }

    fn run(g: &mut Game, b: u16, n: i32) {
        for _ in 0..n {
            g.tick(b);
        }
    }

    fn press(g: &mut Game, b: u16) {
        g.tick(b);
        g.tick(0);
    }

    /// Reads on and says yes until the world is quiet. Wins any battle, and returns whom against.
    fn read(g: &mut Game) -> Vec<Foe> {
        let mut met = vec![];
        for _ in 0..20_000 {
            if g.in_battle() {
                let f = g.arena().unwrap().b.foe;
                if f != Foe::Wild {
                    met.push(f);
                }
                g.finish(Outcome::Won);
            }
            if g.idle() {
                return met;
            }
            press(g, Pad::A);
        }
        panic!("still busy: {}", g.debug())
    }

    fn near(p: (i32, i32), q: (i32, i32)) -> Option<u8> {
        (0..4).find(|d| (p.0 + delta(*d).0, p.1 + delta(*d).1) == q)
    }

    /// Everywhere to walk to from here without leaving the map.
    fn region(g: &Game) -> HashMap<(i32, i32), Vec<u8>> {
        let (mut seen, mut q) = (HashMap::from([((g.x, g.y), vec![])]), VecDeque::from([(g.x, g.y)]));
        while let Some(p) = q.pop_front() {
            if matches!(g.here(g.map, p.0, p.1), Some(Warp(..))) && p != (g.x, g.y) {
                continue;
            }
            for d in 0..4 {
                let n = (p.0 + delta(d).0, p.1 + delta(d).1);
                if !seen.contains_key(&n) && !g.blocked(g.map, n.0, n.1) {
                    let mut v = seen[&p].clone();
                    v.push(d);
                    seen.insert(n, v);
                    q.push_back(n);
                }
            }
        }
        seen
    }

    /// Walks there on the buttons, beating whoever steps in.
    fn walk(g: &mut Game, to: (i32, i32)) -> Vec<Foe> {
        let (map, mut met) = (g.map, vec![]);
        while g.map == map && (g.x, g.y) != to {
            let d = region(g)
                .get(&to)
                .unwrap_or_else(|| panic!("no way to {to:?} from {},{} on {}", g.x, g.y, g.m().name))[0];
            let was = (g.x, g.y);
            for _ in 0..40 {
                g.tick(BTN[d as usize]);
                if (g.x, g.y) != was {
                    break;
                }
            }
            run(g, 0, 40);
            met.extend(read(g));
        }
        met
    }

    /// Goes to something and presses A.
    fn touch(g: &mut Game, to: (i32, i32)) -> Vec<Foe> {
        let r = region(g);
        let (p, _) = r
            .iter()
            .filter(|(p, _)| near(**p, to).is_some())
            .min_by_key(|(p, v)| (v.len(), **p))
            .unwrap_or_else(|| panic!("can't get to {to:?} on {}", g.m().name));
        let mut met = walk(g, *p);
        let d = near((g.x, g.y), to).unwrap();
        for _ in 0..6 {
            if g.dir == d {
                break;
            }
            g.tick(BTN[d as usize]);
            g.tick(0);
        }
        run(g, 0, 20);
        press(g, Pad::A);
        met.extend(read(g));
        met
    }

    fn mark(map: usize, c: char) -> (i32, i32) {
        MAPS[map].find(c).unwrap()
    }

    #[test]
    fn the_scale_can_always_be_solved() {
        let start = Scale::default();
        let (mut seen, mut q, mut from) =
            (HashSet::from([start.clone()]), VecDeque::from([start]), HashMap::<Scale, Vec<Scale>>::new());
        let mut good = vec![];
        while let Some(s) = q.pop_front() {
            // No barrel is ever lost or doubled, and there is always something to do.
            let mut all: Vec<u8> = s.stands.iter().flatten().chain(&s.arms).chain(&s.pan).copied().collect();
            all.sort();
            assert_eq!(all, [0, 1, 2, 3, 4]);
            if s.level() {
                good.push(s);
                continue;
            }
            let mut n = 0;
            for i in 0..6 {
                let mut t = s.clone();
                if if i < 5 { t.stand(i) } else { t.load() } {
                    n += 1;
                    from.entry(t.clone()).or_default().push(s.clone());
                    if seen.insert(t.clone()) {
                        q.push_back(t);
                    }
                }
            }
            assert!(n > 0, "nothing to do: {s:?}");
        }
        // One set of three does it, in any order.
        assert!(
            good.iter().all(|s| {
                let mut p = s.pan.clone();
                p.sort();
                p == [1, 2, 3]
            }) && !good.is_empty()
        );
        let (mut can, mut q) = (good.iter().cloned().collect::<HashSet<_>>(), good);
        while let Some(s) = q.pop() {
            for p in from.get(&s).into_iter().flatten() {
                if can.insert(p.clone()) {
                    q.push(p.clone());
                }
            }
        }
        assert_eq!(can.len(), seen.len(), "somewhere the scale can no longer be balanced");
    }

    #[test]
    fn the_salt_has_one_answer_and_is_never_stuck() {
        assert_eq!(beam(0).door, 0);
        assert!(
            beam(0).jars.iter().all(|j| (1..WHOLE).contains(j)),
            "at first everybody has a little: {:?}",
            beam(0).jars
        );
        assert_eq!(beam(ANSWER).door, WHOLE);
        let on_path = ANSWER | 1 << 2;
        for t in 0..1u32 << SALTS.len() {
            let b = beam(t);
            assert!(b.door + b.jars.iter().sum::<i32>() <= WHOLE, "light out of nowhere: {b:?}");
            assert_eq!(b.door == WHOLE, t & on_path == ANSWER, "{t:b}");
        }
        for (p, ..) in SALTS {
            assert_eq!(MAPS[CELLAR].raw(p.0, p.1), 'M');
        }
        for p in JARS {
            assert_eq!(MAPS[CELLAR].raw(p.0, p.1), 'J');
        }
        assert_eq!(MAPS[CELLAR].find('>'), Some(LAMP));
        // Turning a block never moves it, so each can be reached and turned back from wherever the player stands.
        let g = at(CELLAR, 10, 14, UP, ABLE, &[LIT, &[TIBB]]);
        let r = region(&g);
        for (p, ..) in SALTS {
            assert!(r.keys().any(|q| near(*q, p).is_some()));
        }
        assert!(!r.contains_key(&DOOR) && MAPS[COOPERAGE].tile(DOOR.0, DOOR.1) == '_');
        for (i, b) in BARRELS.iter().enumerate() {
            assert_eq!(MAPS[COOPERAGE].raw(b.0 .0, b.0 .1), 's', "barrel {i}");
        }
    }

    /// A save made on any tile of a hideout, in any state, leads back out, with nothing learned and nobody to help.
    #[test]
    fn nobody_is_shut_in_a_hideout() {
        for (map, before) in [(COOPERAGE, &[WILF][..]), (CELLAR, &[WILF, TIBB])] {
            for rest in [&[][..], &[MAGS, ORRIN, BODKIN, LETTICE, TIBB, SKERRY]] {
                let g = at(map, 10, MAPS[map].h() - 2, UP, DUFFER, &[LIT, before, rest]);
                let m = &MAPS[map];
                for y in 0..m.h() {
                    for x in 0..m.w() {
                        if solid(m.tile(x, y)) || m.ent(x, y).is_some() {
                            continue;
                        }
                        let mut h = resume(&save_at(&g, map, x, y, DOWN));
                        assert_eq!((h.x, h.y), (x, y));
                        for _ in 0..2 {
                            if region(&h).contains_key(&mark(map, '1')) {
                                break;
                            }
                            let snag = m.ents.iter().find(|e| {
                                matches!(e.2, Nook(i, skills::Thing::Snag(_)) if !h.cleared[i])
                                    && region(&h).keys().any(|p| near(*p, mark(map, e.0)).is_some())
                            });
                            touch(
                                &mut h,
                                mark(map, snag.unwrap_or_else(|| panic!("shut in at {x},{y} on {}", m.name)).0),
                            );
                        }
                        assert!(region(&h).contains_key(&mark(map, '1')), "{} {x},{y}", m.name);
                    }
                }
            }
        }
    }

    #[test]
    fn from_the_pond_to_the_cave() {
        let mut g = at(WHISPER, 18, 13, LEFT, ABLE, &[&[F_START, MOSS_LIT], &[10, 11]]);
        g.flags[skills::F_SKILL + SHINE] = true;
        assert!(dim(&g, MOSS) && (PAGE.open)(&g) == false && g.blocked(KILN, 7, 0));
        assert_eq!(walk(&mut g, (13, 12)), [Foe::Keeper(WILF)]);
        assert!(g.flags[WILF] && !g.blocked(KILN, 7, 0));
        assert_eq!(lead(&g), "Wilf's label says: the Cooperage, Kilnrow. Knock on the cliff.");
        // In through the cliff. The door is shut until the scale hangs level.
        let mut g = resume(&save_at(&g, KILN, 7, 1, UP));
        walk(&mut g, (7, 0));
        assert_eq!((g.map, g.x, g.y), (COOPERAGE, 10, 17));
        for c in ['H', 'N', 'C'] {
            if c != 'C' {
                touch(&mut g, mark(COOPERAGE, c));
            }
        }
        touch(&mut g, (10, 8));
        touch(&mut g, (11, 8));
        assert!(!region(&g).contains_key(&DOOR));
        assert_eq!(touch(&mut g, (2, 15)), [Foe::Keeper(MAGS)]);
        assert_eq!(g.story.bushel.scale.arms, Some(2));
        touch(&mut g, (4, 7));
        assert_eq!(g.story.bushel.scale.arms, Some(2), "one at a time");
        touch(&mut g, (9, 8));
        assert_eq!(touch(&mut g, (18, 14)), [Foe::Keeper(ORRIN)]);
        touch(&mut g, (9, 8));
        touch(&mut g, (4, 7));
        touch(&mut g, (9, 8));
        assert!(!g.story.bushel.open && g.toast.1 == "2 pints too light.", "{}", g.toast.1);
        // Take the wrong one off, put it down anywhere, and fetch the right one.
        touch(&mut g, (9, 8));
        touch(&mut g, (2, 15));
        assert_eq!(g.story.bushel.scale.stands[2], Some(0));
        // Half-way out the door is still shut, and a reload puts every barrel back.
        let h = resume(&g.to_save());
        assert_eq!(h.story.bushel.scale, Scale::default());
        touch(&mut g, (16, 7));
        touch(&mut g, (9, 8));
        assert!(g.story.bushel.open);
        // The dark cupboard, for a kin that shines.
        let mut met = touch(&mut g, mark(COOPERAGE, 'X'));
        touch(&mut g, mark(COOPERAGE, 'C'));
        touch(&mut g, mark(COOPERAGE, 'f'));
        assert!(
            g.cleared[nooks::COOPERAGE_DARK] && g.cleared[nooks::COOPERAGE_BOX] && g.charms[WARM_STONE as usize] == 1
        );
        // Tibb sees you through the doorway. The win is kept even if the game closes there.
        met.extend(walk(&mut g, (10, 4)));
        assert_eq!(met, [Foe::Keeper(TIBB)]);
        let h = resume(&g.to_save());
        assert!(h.flags[TIBB] && (h.x, h.y) == (10, 4) && region(&h).contains_key(&mark(COOPERAGE, '1')));
        assert!(g.story.bushel.scale.level());
        for p in [(9, 8), (4, 7), mark(COOPERAGE, 'T'), mark(COOPERAGE, 'M'), mark(COOPERAGE, 'j')] {
            touch(&mut g, p);
        }
        walk(&mut g, mark(COOPERAGE, '1'));
        assert_eq!((g.map, g.x, g.y), (KILN, 7, 1));
        // Home it goes. Once.
        let mut g = resume(&save_at(&g, MOSS, 16, 8, UP));
        let coins = g.coins;
        touch(&mut g, (16, 7));
        touch(&mut g, (16, 7));
        assert!(g.coins == coins + 300 && !dim(&g, MOSS) && g.story.bushel.did(HOME));
        let g = resume(&g.to_save());
        assert!(!dim(&g, MOSS) && lead(&g).contains("fog at Kilnrow") && g.blocked(SHORE, 27, 0));
    }

    #[test]
    fn the_salt_cellar_with_and_without_help() {
        for (team, skill) in [(ABLE, true), (ABLE, false), (DUFFER, true)] {
            let mut g = at(SHORE, 27, 1, UP, team, &[&[F_START, MOSS_LIT, KILN_LIT, WILF, TIBB]]);
            g.flags[skills::F_SKILL + CRUMBLE] = skill;
            assert!(dim(&g, KILN));
            walk(&mut g, (27, 0));
            assert_eq!((g.map, g.x, g.y), (CELLAR, 10, 28));
            touch(&mut g, mark(CELLAR, 'N'));
            assert!(!region(&g).contains_key(&(10, 20)));
            touch(&mut g, (10, 22));
            assert!(g.cleared[nooks::CELLAR_ROCK]);
            let mut met = walk(&mut g, (11, 18));
            // Both lookouts can be dodged, and still be talked to.
            met.extend(touch(&mut g, mark(CELLAR, 'B')));
            met.extend(touch(&mut g, mark(CELLAR, 'L')));
            assert_eq!(met, [Foe::Keeper(BODKIN), Foe::Keeper(LETTICE)]);
            for p in JARS.into_iter().chain([LAMP]) {
                touch(&mut g, p);
            }
            touch(&mut g, SALTS[7].0);
            touch(&mut g, SALTS[7].0);
            for i in (0..SALTS.len()).filter(|i| ANSWER >> i & 1 == 1) {
                assert!(!g.story.bushel.open);
                touch(&mut g, SALTS[i].0);
            }
            assert!(g.story.bushel.open);
            assert_eq!(walk(&mut g, (10, 4)), [Foe::Keeper(SKERRY)]);
            for c in ['S', 'b', 'C', 'j', 'f'] {
                touch(&mut g, mark(CELLAR, c));
            }
            assert!(g.cleared[nooks::CELLAR_BOX] && !dim(&g, KILN));
            let mut g = resume(&g.to_save());
            walk(&mut g, mark(CELLAR, '1'));
            assert_eq!((g.map, g.x, g.y), (SHORE, 27, 1));
            // Interest, once.
            let mut g = resume(&save_at(&g, KILN, 12, 6, UP));
            let had = g.bag[BRIGHT];
            touch(&mut g, (12, 5));
            touch(&mut g, (12, 5));
            assert_eq!(g.bag[BRIGHT], had + 2);
        }
    }

    #[test]
    fn the_isles() {
        let gone: &[usize] = &[WILF, TIBB, SKERRY, F_END];
        let new = |map, x, y| at(map, x, y, DOWN, ABLE, &[LIT, gone, &(0..32).collect::<Vec<_>>()]);
        assert!(new(WHISPER, 13, 13).here(WHISPER, 12, 12).is_none(), "Wilf has been posted elsewhere");
        let mut g = new(RIME, 24, 14);
        assert_eq!(touch(&mut g, (25, 17)), [Foe::Keeper(WILF_AGAIN)]);
        touch(&mut g, (25, 17));
        // Sprake sends you to the queue first.
        let mut g = new(CIDER, 10, 10);
        assert!(touch(&mut g, (10, 8)).is_empty() && touch(&mut g, (8, 8)).is_empty());
        assert_eq!(walk(&mut g, (12, 8)), [Foe::Keeper(DORRIE)]);
        assert!(dim(&g, LOW));
        assert_eq!(touch(&mut g, (8, 8)), [Foe::Keeper(SPRAKE)]);
        assert!(!dim(&g, LOW));
        for p in [(7, 9), (5, 9), (8, 8), (10, 8), (11, 8)] {
            assert!(touch(&mut g, p).is_empty());
        }
        let mut g = new(ASH, 24, 22);
        assert_eq!(walk(&mut g, (24, 20)), [Foe::Keeper(HOBDAY)]);
        touch(&mut g, (20, 20));
        touch(&mut g, (21, 20));
        let mut g = new(FOUNDRY, 12, 14);
        assert_eq!(walk(&mut g, (12, 13)), [Foe::Keeper(CLEM)]);
        assert_eq!(touch(&mut g, (16, 8)), [Foe::Keeper(SKERRY_AGAIN)]);
        for p in [(18, 8), (14, 8), (12, 11), (16, 8)] {
            touch(&mut g, p);
        }
        // Not told yet. Told later, once.
        assert!(!g.story.bushel.did(MAREN));
        g.flags[MET_MAREN] = true;
        touch(&mut g, (16, 8));
        assert!(g.story.bushel.did(MAREN) && resume(&g.to_save()).story.bushel.did(MAREN));
        touch(&mut g, (16, 8));
        // Told at once by someone who has met her already.
        let mut g = new(FOUNDRY, 16, 10);
        g.flags[MET_MAREN] = true;
        touch(&mut g, (16, 8));
        assert!(g.story.bushel.did(MAREN));
        let mut g = new(LOW, 10, 10);
        for p in [(10, 8), (9, 8), (11, 6)] {
            touch(&mut g, p);
        }
        g.flags[SKERRY_AGAIN] = true;
        touch(&mut g, (10, 8));
        g.flags[FARWICK_LIT] = true;
        assert!(!g.blocked(LOW, 10, 8) && !g.blocked(LOW, 9, 8));
        let mut g = new(SALT, 14, 11);
        touch(&mut g, (15, 12));
        touch(&mut g, (15, 12));
        touch(&mut g, (9, 4));
        touch(&mut g, (21, 12));
        assert!(g.story.bushel.did(ADA));
        g.flags[CORRIE_FLATS] = true;
        assert!(!g.blocked(SALT, 15, 12));
    }

    /// The gang can be met in order from any point an old save may be at, and there is always a next lead that is true.
    #[test]
    fn old_saves_meet_the_gang_in_order() {
        let past: Vec<usize> = (0..34).chain(92..100).collect();
        for lit in [
            &[F_START, MOSS_LIT][..],
            &[F_START, MOSS_LIT, KILN_LIT],
            LIT,
            &[F_START, MOSS_LIT, KILN_LIT, SALT_LIT, F_END],
        ] {
            let mut g = at(WICK, 6, 9, DOWN, ABLE, &[lit, if lit.len() > 4 { &past } else { &[] }]);
            let open = |g: &Game, m: usize, p: (i32, i32)| matches!(g.here(m, p.0, p.1), Some(Warp(..)));
            assert!(g.story.bushel == State { lean: 40, ..State::default() } && !g.to_save().contains("bushel"));
            assert!(
                matches!(g.here(WHISPER, 12, 12), Some(K(WILF, _)))
                    && !open(&g, KILN, (7, 0))
                    && !open(&g, SHORE, (27, 0))
            );
            for (m, p) in [(RIME, (25, 17)), (CIDER, (10, 8)), (FOUNDRY, (16, 8)), (ASH, (21, 20))] {
                assert!(g.here(m, p.0, p.1).is_none(), "too early");
            }
            let mut leads = vec![lead(&g)];
            g.flags[WILF] = true;
            leads.push(lead(&g));
            assert!(open(&g, KILN, (7, 0)) && !open(&g, SHORE, (27, 0)));
            g.flags[TIBB] = true;
            leads.push(lead(&g));
            assert_eq!(open(&g, SHORE, (27, 0)), g.flags[KILN_LIT]);
            g.story.bushel.done |= HOME;
            leads.push(lead(&g));
            g.flags[KILN_LIT] = true;
            g.flags[SKERRY] = true;
            for (m, p) in [(RIME, (25, 17)), (CIDER, (10, 8)), (FOUNDRY, (16, 8)), (ASH, (21, 20))] {
                assert!(matches!(g.here(m, p.0, p.1), Some(K(..))));
            }
            g.flags[SALT_LIT] = true;
            leads.push(lead(&g));
            for f in [SPRAKE, SKERRY_AGAIN, WILF_AGAIN, CLEM, HOBDAY] {
                g.flags[f] = true;
                if f != WILF_AGAIN && f != CLEM {
                    leads.push(lead(&g));
                }
            }
            let n = leads.len();
            assert_eq!(leads.iter().collect::<HashSet<_>>().len(), n, "{leads:?}");
        }
        // A strong party is met by stronger people, never by the ones from the first act.
        let mut g = at(WICK, 6, 9, DOWN, ABLE, &[LIT]);
        g.party = vec![Kin::new(3, 48), Kin::new(1, 45)];
        for d in DUELS {
            let t = d.line_up(&g);
            assert!(t.iter().all(|k| k.1 >= 43 && k.1 <= 46), "{}: {t:?}", d.who.name);
        }
    }

    /// Somebody who saved on a spot where one of the gang now stands is moved a step aside, and can walk on.
    #[test]
    fn saves_made_where_they_stand_still_load() {
        for flags in [&[F_START, MOSS_LIT][..], &[F_START, MOSS_LIT, KILN_LIT, SALT_LIT, F_END, WILF, TIBB, SKERRY]] {
            let g = at(WICK, 6, 9, DOWN, ABLE, &[flags]);
            for p in FEATURE.patches {
                let Patch::Add(map, spots, ..) = p else { continue };
                for s in spots.iter().filter(|s| !solid(MAPS[*map].tile(s.0, s.1))) {
                    let h = resume(&save_at(&g, *map, s.0, s.1, DOWN));
                    assert!(
                        h.map == *map && !h.blocked(h.map, h.x, h.y) && region(&h).len() > 12,
                        "{} {s:?}: at {},{}",
                        MAPS[*map].name,
                        h.x,
                        h.y
                    );
                }
            }
        }
    }

    /// A loss is a loss like any other, and they are still there afterwards.
    #[test]
    fn losing_takes_nothing_but_a_tenth() {
        let mut g = at(COOPERAGE, 10, 4, UP, ABLE, &[&[F_START, MOSS_LIT, WILF]]);
        press(&mut g, Pad::A);
        for _ in 0..2000 {
            if g.in_battle() {
                break;
            }
            press(&mut g, Pad::A);
        }
        g.finish(Outcome::Lost);
        read(&mut g);
        assert_eq!((g.map, g.coins, g.flags[TIBB]), (LODGE, 900, false));
        assert_eq!(g.story.bushel.scale, Scale::default());
        let g = resume(&g.to_save().replace("\nparty", "\nbushel oops\nbushel -4 9\nparty"));
        assert_eq!(g.story.bushel.done, 0);
    }

    #[test]
    fn the_ledger_fits_its_page() {
        for m in LEDGER {
            for (_, s) in m.now {
                assert!(s.chars().all(has_glyph) && wrap(s, 166).len() <= 4, "{s}");
            }
            assert!(text_w(m.name) < 90 && text_w(m.rank) < 160);
        }
        let mut g = at(WICK, 6, 9, DOWN, ABLE, &[LIT, &[WILF]]);
        g.drawing = true;
        press(&mut g, Pad::START);
        for _ in 0..5 {
            press(&mut g, Pad::DOWN);
        }
        press(&mut g, Pad::A);
        press(&mut g, Pad::A);
        press(&mut g, Pad::RIGHT);
        for _ in 0..12 {
            press(&mut g, Pad::DOWN);
        }
        assert_eq!(g.story.bushel.cur, 0);
        for _ in 0..3 {
            press(&mut g, Pad::B);
        }
        assert!(g.idle());
    }
}
