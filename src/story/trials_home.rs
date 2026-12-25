//! The trials of the three beacon Wardens, and every keepsake with its journal page (docs/STORY.md section 5).
//! Flags 197 to 204 and 234 to 239. Nooks 56 to 59. Markers on old maps: `e g i`, and `E I` on Mossmere, where skills
//! took the small ones. The save line is `keepsakes`: whether the Frog Whistle is playing, whether the Storm Glass has
//! been used since the last hearth, and the sky it is holding.
//!
//! A trial is a front door in the town, apprentices who each give a taper, a puzzle, and a back door by the Warden. The
//! last apprentice waits behind the puzzle, so that all the tapers mean the whole trial. Puzzles start afresh on every
//! visit, and are already open for anyone who comes in, or wakes up, on the far side.
//! The rules come first and know nothing of drawing; the tests at the end search every state they can be in.
use super::{Duel, Feature, Gate, Page, Patch};
use crate::battle::{Battle, Foe};
use crate::data::{look, Keeper, Prize, Weather, BRIGHT, COALHEART, EMBERSEED, HONEY};
use crate::engine::audio::{Sfx, Tune};
use crate::engine::gfx::*;
use crate::features::puzzle;
use crate::features::puzzle::Ray;
use crate::features::skills::{Thing::*, CRUMBLE, SHINE};
use crate::game::{Ev, Game, Pad};
use crate::kin;
use crate::world::maps::*;
use crate::world::tiles::{cloud, hash, put, P};
use std::sync::OnceLock;
use Ent::{If, Nook, Sign, Warp};

const POSY: usize = 197;
const TOBIT: usize = 198;
const RUNA: usize = 199;
const DUNSTAN: usize = 200;
const NETTIE: usize = 201;
const GWENNA: usize = 202;
const JEM: usize = 203;
const PERRIN: usize = 204;
/// The six keepsakes in the order of `KEEPSAKES`: 234 to 239.
pub const F_KEEPSAKE: usize = 234;
const WHISTLE: usize = F_KEEPSAKE;
const GLOVE: usize = F_KEEPSAKE + 1;
const BELL: usize = F_KEEPSAKE + 2;
const SCARF: usize = F_KEEPSAKE + 3;
const GLASS: usize = F_KEEPSAKE + 4;
const COAL: usize = F_KEEPSAKE + 5;

/// What this chunk remembers between frames. Only what `save` writes out survives closing the game.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct State {
    pub ponds: Ponds,
    pub kiln: Kiln,
    pub loft: Loft,
    /// The Frog Whistle is playing.
    pub whistle: bool,
    /// The Storm Glass: used since the last hearth, and the sky it holds for the next battle (0 none, else one more
    /// than Weather).
    pub spent: bool,
    pub sky: u8,
    /// The keepsake under the cursor.
    row: usize,
    /// When the current puzzle last did something, for show, and which damper or cleat it was, counted from 1.
    at: u64,
    pulled: u8,
    /// Where moving parts have got to: heat of the three ovens, swing of the four sets of mirrors.
    heat: [i32; 3],
    swing: [i32; 4],
}

// ---------------------------------------------------------------- the Frogwalk
/// Lily pads in the shallows. Each one sings when stepped on and sinks once you leave it, and all of them must sing.
/// Stepping into the water, or on a pad that has sunk, brings every pad back up. Nothing here is ever solid but the
/// frog in the gate.
pub struct Pond {
    pub gate: At,
    pub pads: &'static [At],
    shallows: [i32; 4],
}

type At = (i32, i32);
pub const PONDS: [Pond; 2] = [
    Pond {
        gate: (19, 7),
        shallows: [20, 5, 24, 8],
        pads: &[(23, 7), (22, 7), (22, 6), (21, 6), (21, 7)],
    },
    Pond {
        gate: (6, 7),
        shallows: [7, 4, 13, 9],
        pads: &[
            (8, 5),
            (9, 5),
            (10, 5),
            (11, 5),
            (12, 5),
            (8, 6),
            (9, 6),
            (11, 6),
            (12, 6),
            (8, 7),
            (9, 7),
            (11, 7),
            (11, 8),
        ],
    },
];

#[derive(Clone, Default, PartialEq, Eq, Hash, Debug)]
pub struct Ponds {
    /// The pads that have sung, in order.
    pub sung: [Vec<At>; 2],
    pub open: [bool; 2],
    /// How often the player has had to begin again at the second pond.
    pub slips: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tread {
    Nothing,
    Sings(usize),
    Slip,
    Done(usize),
}

impl Ponds {
    pub fn tread(&mut self, p: At) -> Tread {
        for (i, pond) in PONDS.iter().enumerate() {
            if self.open[i] {
                continue;
            }
            let pad = pond.pads.contains(&p);
            if self.sung[i].last() == Some(&p) {
                return Tread::Nothing;
            }
            let slip = !self.sung[i].is_empty() && (!pad || self.sung[i].contains(&p));
            if slip {
                self.sung[i].clear();
                self.slips += i as u32;
            }
            if pad {
                self.sung[i].push(p);
            }
            if slip {
                return Tread::Slip;
            }
            if self.sung[i].len() == pond.pads.len() {
                self.open[i] = true;
                return Tread::Done(i);
            }
            if pad {
                return Tread::Sings(self.sung[i].len());
            }
        }
        Tread::Nothing
    }
}

// ---------------------------------------------------------------- the Long Kiln
/// Three dampers share one draught: opening one heats its own oven by two notches and cools the others by one. All
/// three must be warm at once. The loaf in the middle browns with every pull, and once it burns the ovens are raked out
/// and it all starts again.
#[derive(Clone, Default, PartialEq, Eq, Hash, Debug)]
pub struct Kiln {
    pub heat: [u8; 3],
    pub pulls: u32,
    pub done: bool,
    pub burnt: u32,
}

pub const HOT: u8 = 4;
pub const WARM: u8 = 2;
/// The pull that burns the loaf. Six are enough.
pub const BURNT: u32 = 11;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pull {
    Fine,
    Dark,
    Burnt,
    Done,
}

impl Kiln {
    pub fn pull(&mut self, i: usize) -> Pull {
        for (j, h) in self.heat.iter_mut().enumerate() {
            *h = if j == i { (*h + 2).min(HOT) } else { h.saturating_sub(1) };
        }
        self.pulls += 1;
        if self.heat.iter().all(|h| *h >= WARM) {
            self.done = true;
            return Pull::Done;
        }
        if self.pulls == BURNT {
            *self = Kiln { burnt: self.burnt + 1, ..Kiln::default() };
            return Pull::Burnt;
        }
        if self.pulls + 3 == BURNT {
            Pull::Dark
        } else {
            Pull::Fine
        }
    }
}

// ---------------------------------------------------------------- the Rope Loft
/// Seven mirrors on four ropes. Hauling a rope turns every mirror tied to it. The little lamp's light must reach the
/// window.
#[derive(Clone, Default, PartialEq, Eq, Hash, Debug)]
pub struct Loft {
    pub ropes: u8,
    pub pulls: u32,
    pub done: bool,
}

const LAMP: At = (1, 9);
const WINDOW: At = (17, 6);
const CLEATS: [At; 4] = [(5, 12), (7, 12), (11, 12), (13, 12)];
/// The mirrors as the map has them: a letter for the rope, small if it leans like '/' to begin with.
fn mirror(c: char) -> Option<(usize, bool)> {
    "ABCD".find(c.to_ascii_uppercase()).map(|r| (r, c.is_ascii_lowercase()))
}

fn mirrors() -> &'static [(At, usize)] {
    static M: OnceLock<Vec<(At, usize)>> = OnceLock::new();
    M.get_or_init(|| {
        let m = &MAPS[ROPELOFT];
        (5..=10)
            .flat_map(|y| (2..=16).map(move |x| (x, y)))
            .filter_map(|p| mirror(m.raw(p.0, p.1)).map(|r| (p, r.0)))
            .collect()
    })
}

impl Loft {
    /// Whether the mirror here leans like '/'.
    fn slash(&self, p: At) -> Option<bool> {
        mirror(MAPS[ROPELOFT].raw(p.0, p.1))
            .filter(|_| (5..=10).contains(&p.1))
            .map(|(r, s)| s ^ (self.ropes >> r & 1 == 1))
    }

    /// The way the light takes, in half tiles, and whether it ends at the window.
    pub fn light(&self) -> (Vec<Ray>, bool) {
        let mut v = vec![Ray { x: LAMP.0, y: LAMP.1, d: RIGHT, out: true }];
        loop {
            let r = *v.last().expect("starts with one");
            let (x, y) = (r.x + delta(r.d).0, r.y + delta(r.d).1);
            if (x, y) == WINDOW {
                return (v, true);
            }
            if !(1..=16).contains(&x) || !(5..=10).contains(&y) || v.contains(&Ray { x, y, d: r.d, out: false }) {
                return (v, false);
            }
            v.push(Ray { x, y, d: r.d, out: false });
            let d = match self.slash((x, y)) {
                Some(true) => [RIGHT, LEFT, DOWN, UP][r.d as usize],
                Some(false) => [LEFT, RIGHT, UP, DOWN][r.d as usize],
                None => r.d,
            };
            v.push(Ray { x, y, d, out: true });
        }
    }

    pub fn haul(&mut self, r: usize) -> bool {
        self.ropes ^= 1 << r;
        self.pulls += 1;
        self.done = self.light().1;
        self.done
    }
}

// ---------------------------------------------------------------- places and people
const FROGWALK_MAP: Map = Map {
    name: "The Frogwalk",
    biome: Biome::Meadow,
    tune: Tune::Mossmere,
    roof: 0,
    lit_by: F_BEACON,
    dark: false,
    wild: &[],
    lvls: (0, 0),
    rows: &[
        "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
        "TTT2TT~~~~~~~~TTTTT~~~~~~TTTTTTT",
        "T..:.,~~~~~~~~TTTTT~~~~~~T...,TT",
        "T.,:..~~~~~~~~TTTTT~~~~~~..,...T",
        "T..:..~sssssss.,P..~~~~~~....,.T",
        "T..:,.~sssssss.....~sssss......T",
        "T..:..~sssssss..:.,~sssss.S....T",
        "T..K:::sssssss::::::sssss::::::1",
        "T....,~sssssss,....~sssss......T",
        "T.,...~sssssss~~~~~~~~~~~.,....T",
        "T...,.~~~~~~~~~~~~~~~~~~~....,.T",
        "TT..TT~~~~~~~~~~~~~~~~~~~TT..TTT",
        "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
        "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
        "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
    ],
    ents: &[
        ('1', ':', Warp(MOSS, 'E', RIGHT)),
        ('2', ':', Warp(MOSS, 'I', DOWN)),
        ('P', '.', Ent::Keeper(POSY, DOWN)),
        ('K', ':', Ent::Keeper(TOBIT, RIGHT)),
        (
            'S',
            '.',
            Sign(
                "THE FROGWALK\n\
                Step on every pad once. Each one sings, then sinks behind you.\n\
                If you get stuck, just wade off. They'll all come up and start again.",
            ),
        ),
    ],
};

const KILN_MAP: Map = Map {
    name: "The Long Kiln",
    biome: Biome::Cave,
    tune: Tune::Kilnrow,
    roof: 0,
    lit_by: F_BEACON + 1,
    dark: false,
    wild: &[],
    lvls: (0, 0),
    rows: &[
        "########2########",
        "####ooooooooo####",
        "####ooooooooo####",
        "####oooNooooo####",
        "###########o#####",
        "#qqAqqqqBqqqqCqq#",
        "#qqqqqqqqqqqqqqq#",
        "#qqqqqqqqqqqqqqq#",
        "#qqqqqqqLqqqqqqq#",
        "#qqqqq5q6q7qqqqq#",
        "#qqqqqqqqqqqqqqq#",
        "########o########",
        "####DoooooOoOo###",
        "####ooooooooo####",
        "############o####",
        "###ooOoooOooooR##",
        "#godoooooooooo###",
        "####ooooooSoo####",
        "########1########",
    ],
    ents: &[
        ('1', 'o', Warp(KILN, 'i', DOWN)),
        ('2', 'V', Warp(KILN, 'g', DOWN)),
        ('R', 'o', Ent::Keeper(RUNA, LEFT)),
        ('D', 'o', Ent::Keeper(DUNSTAN, RIGHT)),
        ('N', 'o', Ent::Keeper(NETTIE, RIGHT)),
        ('A', 'q', Ent::Thing(&OVEN)),
        ('B', 'q', Ent::Thing(&OVEN)),
        ('C', 'q', Ent::Thing(&OVEN)),
        ('L', 'q', Ent::Thing(&LOAF)),
        ('O', 'o', Ent::Thing(&BUSY)),
        ('5', 'q', Ent::Thing(&DAMPER)),
        ('6', 'q', Ent::Thing(&DAMPER)),
        ('7', 'q', Ent::Thing(&DAMPER)),
        ('d', 'o', Nook(56, Snag(SHINE))),
        ('g', 'o', Nook(57, Find(&[Prize::Item(COALHEART, 1), Prize::Item(EMBERSEED, 2)]))),
        (
            'S',
            'o',
            Sign(
                "THE LONG KILN\n\
                Three ovens, one draught. Open a damper and its own oven heats by two notches. The other two cool by \
                one.\n\
                The inner door opens when all three are warm at once. That's two notches, or more. Mind the loaf.",
            ),
        ),
    ],
};

const LOFT_MAP: Map = Map {
    name: "The Rope Loft",
    biome: Biome::Indoor,
    tune: Tune::Saltspire,
    roof: 0,
    lit_by: F_BEACON + 2,
    dark: false,
    wild: &[],
    lvls: (0, 0),
    rows: &[
        "||||||||||||||||||",
        "|X___________P__Z|",
        "|________________2",
        "|Z_______________|",
        "|||||||||_||||||||",
        "|________________|",
        "|_____C_d______a_O",
        "|________________|",
        "|_____A________B_|",
        "|Y______C________|",
        "|___B____________|",
        "|________________|",
        "|Z___5_6___7_8__X|",
        "|||||||||_||||||||",
        "|XZ__J___________|",
        "||||||||||||||_|||",
        "|_________G______|",
        "|X_______________|",
        "|_S________ZX|q|||",
        "||||1||||||||__g||",
        "||||||||||||||||||",
    ],
    ents: &[
        ('1', 'x', Warp(SALT, 'i', LEFT)),
        ('2', 'x', Warp(SALT, 'e', LEFT)),
        ('G', '_', Ent::Keeper(GWENNA, RIGHT)),
        ('J', '_', Ent::Keeper(JEM, RIGHT)),
        ('P', '_', Ent::Keeper(PERRIN, DOWN)),
        ('A', '_', Ent::Thing(&MIRROR)),
        ('a', '_', Ent::Thing(&MIRROR)),
        ('B', '_', Ent::Thing(&MIRROR)),
        ('C', '_', Ent::Thing(&MIRROR)),
        ('d', '_', Ent::Thing(&MIRROR)),
        ('q', '_', Nook(58, Snag(CRUMBLE))),
        ('5', '_', Ent::Thing(&CLEAT)),
        ('6', '_', Ent::Thing(&CLEAT)),
        ('7', '_', Ent::Thing(&CLEAT)),
        ('8', '_', Ent::Thing(&CLEAT)),
        ('Y', '_', Ent::Thing(&LITTLE_LAMP)),
        ('O', '|', Ent::Thing(&PORTHOLE)),
        ('X', '_', Ent::Thing(&CRATE)),
        ('Z', '_', Ent::Thing(&COIL)),
        ('g', '_', Nook(59, Find(&[Prize::Item(HONEY, 3), Prize::Item(BRIGHT, 2)]))),
        (
            'S',
            '_',
            Sign(
                "THE ROPE LOFT\n\
                One rope, many mirrors. Haul on a rope, and every mirror tied to it swings round.\n\
                Nobody goes up until there's a light in the window. House rule. Don't ask.",
            ),
        ),
    ],
};

const PEOPLE: [Keeper; 8] = [
    Keeper {
        name: "Reedcutter Posy",
        look: look::wear(look::LONG, [0xc9803a, 0x6f9a4a, 0xf0c49c, 0x5a4a3a]),
        intro: "Oh! You sang the little ones across! Brindle says we're to test everybody. Brindle says it from \
            indoors, mostly.",
        beaten: "That was lovely. I'd cheer, but the frogs get jealous.",
        after: "We say Brindle's resting. Tobit and I do the lamps, the reeds and the shouting. It's no trouble. \
            Don't mention it to Brindle.",
        pay: 120,
        skill: 25,
        team: &[(40, 8), (50, 8)],
        beacon: None,
    },
    Keeper {
        name: "Frogherd Tobit",
        look: look::wear(look::CAP, [0x6f8f4a, 0x4a78a0, 0xb98058, 0x4a4438]),
        intro: "Bogbaron moved for you? He didn't move for the mayor! He sat on the mayor! Right. My turn.",
        beaten: "Well, he's a good judge. I'll tell him you won. He'll be unbearable.",
        after: "Brindle's not lazy, you know. Just scared, and scared of us noticing. So we don't notice. Go easy up \
            there.",
        pay: 140,
        skill: 30,
        team: &[(59, 9), (8, 9)],
        beacon: None,
    },
    Keeper {
        name: "Stoker Runa",
        look: look::wear(look::BUN, [0x2f2a34, 0xb0502e, 0x9a6444, 0x3a3444]),
        intro: "Shut that door! You're letting the warm out! Oh, a visitor. Stand there and be warm at me.",
        beaten: "Phew! Now that's what I call a draught.",
        after: "An oven's like a friend. Get it good and hot, and it'll stay warm while you see to the others.",
        pay: 220,
        skill: 40,
        team: &[(56, 14), (101, 14)],
        beacon: None,
    },
    Keeper {
        name: "Brickie Dunstan",
        look: look::wear(look::HARD, [0xc8553a, 0x7a6a5a, 0xe4b48c, 0x4a3f3a]),
        intro:
            "I laid every brick in this tunnel. Twice. The first time I was facing the wrong way. Mind the left wall!",
        beaten: "Flattened. Course by course.",
        after: "The dampers are through there. Nettie's behind the door with the dough. If the door won't shift, it \
            isn't stuck. It's cold.",
        pay: 240,
        skill: 42,
        team: &[(167, 15), (65, 15)],
        beacon: None,
    },
    Keeper {
        name: "Proofer Nettie",
        look: look::wear(look::BUN, [0xe6c070, 0xf0e4d0, 0xf4cda8, 0x8a5a48]),
        intro: "Look at that crust! You did that? Nobody touches my loaf and leaves without a bout. It's how I say \
            thank you.",
        beaten: "Risen to the occasion! Both of you.",
        after: "Sable lets us think we run the ovens. We let Sable think we don't know. Everyone's very warm about it.",
        pay: 260,
        skill: 45,
        team: &[(131, 15), (13, 16)],
        beacon: None,
    },
    Keeper {
        name: "Splicer Gwenna",
        look: look::wear(look::SHORT, [0x8a3a2a, 0x3f6f8f, 0xc98f68, 0x2f3f55]),
        intro: "Two ropes make one, if you ask them properly. Let's see how you hold together!",
        beaten: "You don't fray easily. I'll give you that.",
        after: "Marlo comes up here and stares at the rope. We say it's for hauling nets. It's true, too. Mostly.",
        pay: 300,
        skill: 50,
        team: &[(146, 20), (93, 20)],
        beacon: None,
    },
    Keeper {
        name: "Lookout Jem",
        look: look::wear(look::HOOD, [0x3f5f8a, 0xe0b84a, 0x7a5038, 0x3a3f5a]),
        intro: "Sail ho! No? Lamplighter ho, then! I've been waiting three years to shout something!",
        beaten: "Man overboard! It's me. I'm the man.",
        after: "Every night at eight I look out for a sail. Then I look at Marlo not looking. Somebody should.",
        pay: 320,
        skill: 55,
        team: &[(18, 20), (63, 21)],
        beacon: None,
    },
    Keeper {
        name: "Wicktrimmer Perrin",
        look: look::wear(look::BUN, [0xb8b4c4, 0x5a4a78, 0xe8c0a0, 0x3f3a55]),
        intro: "So now you know. A small light in the window, every night for three years, and never a word to \
            Marlo. Can you keep a secret? Show me.",
        beaten: "Yes. It's safe with you.",
        after: "It isn't much of a lamp. But if anyone out there ever looked back, there was something to see.",
        pay: 340,
        skill: 58,
        team: &[(148, 20), (39, 21)],
        beacon: None,
    },
];

/// Who gives tapers for which Warden.
const TRIALS: [&[usize]; 3] = [&[POSY, TOBIT], &[RUNA, DUNSTAN, NETTIE], &[GWENNA, JEM, PERRIN]];
const WARDENS: [usize; 6] = [2, 5, 8, 20, 24, 26];

const fn apprentice(flag: usize) -> Duel {
    let k = &PEOPLE[flag - POSY];
    let who = Keeper {
        name: k.name,
        look: k.look,
        intro: k.intro,
        beaten: k.beaten,
        after: k.after,
        pay: k.pay,
        skill: k.skill,
        team: k.team,
        beacon: None,
    };
    Duel { then: Some(taper), ..Duel::new(flag, who, (75, 100)) }
}

/// What every apprentice hands over. The flag is already set, so this only counts.
fn taper(g: &mut Game) {
    let Some(w) = [FROGWALK, KILNWAY, ROPELOFT].iter().position(|m| *m == g.map) else {
        return;
    };
    let all = TRIALS[w];
    let have = all.iter().filter(|f| g.flags[**f]).count();
    let warden = ["Brindle", "Sable", "Marlo"][w];
    g.say(&if g.flags[WARDENS[w]] {
        "You were given a lit taper! It's a little late, but it burns all the same.".to_string()
    } else if have < all.len() {
        format!("You were given a lit taper! That's {have} of {}.", all.len())
    } else {
        format!(
            "You were given a lit taper! That's all {}. Now Warden {warden} will face you.\n\
            The way out at the back leads straight up to the beacon.",
            if have == 2 { "two" } else { "three" }
        )
    });
}

pub static FEATURE: Feature = Feature {
    maps: &[FROGWALK_MAP, KILN_MAP, LOFT_MAP],
    patches: &[
        Patch::Add(MOSS, &[(0, 7)], 'E', ':', Warp(FROGWALK, '1', LEFT)),
        // The back doors open once the last apprentice is beaten. Until then they look like the rock they're in.
        Patch::Add(MOSS, &[(12, 1)], 'I', 'V', If(When::after(&[TOBIT]), '#', &Warp(FROGWALK, '2', DOWN))),
        Patch::Add(KILN, &[(13, 0)], 'i', 'V', Warp(KILNWAY, '1', UP)),
        Patch::Add(KILN, &[(19, 0)], 'g', 'V', If(When::after(&[NETTIE]), '#', &Warp(KILNWAY, '2', DOWN))),
        Patch::Add(SALT, &[(25, 8)], 'i', ':', Warp(ROPELOFT, '1', UP)),
        Patch::Add(SALT, &[(24, 12)], 'e', '=', If(When::after(&[PERRIN]), '~', &Warp(ROPELOFT, '2', LEFT))),
    ],
    duels: &[
        apprentice(POSY),
        apprentice(TOBIT),
        apprentice(RUNA),
        apprentice(DUNSTAN),
        apprentice(NETTIE),
        apprentice(GWENNA),
        apprentice(JEM),
        apprentice(PERRIN),
    ],
    gates: &[
        Gate {
            keeper: 2,
            when: When::after(TRIALS[0]),
            text: "You've come about the light. I'm Brindle, the Warden. I'm... resting. Posy and Tobit see to \
                things now.\n\
                They're at the Frogwalk, past the gap in the trees on the west side of the lake. Bring me a lit \
                taper from each of them. Then I'll have to face you, won't I?",
        },
        Gate {
            keeper: 5,
            when: When::after(TRIALS[1]),
            text: "I'm Sable. I don't fight cold. Go through the Long Kiln first, and bring me a lit taper from each \
                of my three.\n\
                It's the tunnel in the north cliff, next to the bakery door. If you come out warm, we'll talk.",
        },
        Gate {
            keeper: 8,
            when: When::after(TRIALS[2]),
            text: "Marlo. Warden of nothing much, these days. If you want a bout, see the Rope Loft first, up the \
                path at the east end of town.\n\
                Gwenna, Jem and Perrin will each give you a taper. They keep busy up there. I've never asked what \
                with.",
        },
    ],
    pages: &[Page {
        title: "Keepsakes",
        open: |g| (WHISTLE..=COAL).any(|f| g.flags[f]),
        draw: draw_page,
        keys: page_keys,
    }],
    arrive,
    step,
    tick,
    poke,
    floor,
    paint,
    blocks: |g, x, y| gate_shut(g, (x, y)),
    ready,
    quiet: |g| g.flags[WHISTLE] && g.story.trials_home.whistle,
    spare: |g| g.flags[GLOVE] as i32,
    save: |g| {
        let k = &g.story.trials_home;
        if k.whistle || k.spent || k.sky > 0 {
            format!("keepsakes {} {} {}\n", k.whistle as u8, k.spent as u8, k.sky)
        } else {
            String::new()
        }
    },
    load: |g, key, n| {
        if let ("keepsakes", &[a, b, c, ..]) = (key, n) {
            let k = &mut g.story.trials_home;
            (k.whistle, k.spent, k.sky) = (a == 1, b == 1, if (0..=5).contains(&c) { c as u8 } else { 0 });
        }
    },
    ..Feature::PLAIN
};

// ---------------------------------------------------------------- how the trials meet the game
const KILN_DOOR: At = (11, 4);
const NET: At = (9, 4);
fn gate_shut(g: &Game, p: At) -> bool {
    let s = &g.story.trials_home;
    match g.map {
        FROGWALK => (0..2).any(|i| PONDS[i].gate == p && !s.ponds.open[i]),
        KILNWAY => p == KILN_DOOR && !s.kiln.done,
        ROPELOFT => p == NET && !s.loft.done,
        _ => false,
    }
}

fn arrive(g: &mut Game) {
    let (x, y) = (g.x, g.y);
    // Back at the hearth and in good health: the Storm Glass clears.
    if (g.map, x, y) == g.home && g.party.iter().all(|k| k.hp == k.max_hp()) {
        g.story.trials_home.spent = false;
    }
    let s = &mut g.story.trials_home;
    // Whatever lies between here and the front door is already open.
    match g.map {
        FROGWALK => {
            s.ponds = Ponds {
                open: [x <= PONDS[0].gate.0, x <= PONDS[1].gate.0],
                slips: s.ponds.slips,
                ..Ponds::default()
            };
            s.ponds.tread((x, y));
        }
        KILNWAY => {
            s.kiln = Kiln { done: y <= KILN_DOOR.1, burnt: s.kiln.burnt, ..Kiln::default() };
            if s.kiln.done {
                s.kiln.heat = [WARM + 1; 3];
            }
            s.heat = s.kiln.heat.map(|h| h as i32 * 8);
        }
        ROPELOFT => {
            s.loft = Loft { done: y <= NET.1, ..Loft::default() };
            if s.loft.done {
                s.loft.ropes = ANSWER;
            }
            s.swing = std::array::from_fn(|r| (s.loft.ropes >> r & 1) as i32 * 8);
        }
        _ => return,
    }
    (s.at, s.pulled) = (0, 0);
}

/// The ropes that want hauling. A test checks that nothing else will do.
const ANSWER: u8 = 0b1110;

fn step(g: &mut Game) -> bool {
    if g.map != FROGWALK {
        return false;
    }
    let now = g.ticks;
    let s = &mut g.story.trials_home;
    let hint = s.ponds.slips;
    match s.ponds.tread((g.x, g.y)) {
        Tread::Nothing => return false,
        Tread::Sings(n) => g.synth.note(NOTES[n - 1]),
        Tread::Slip => {
            g.synth.sfx(Sfx::Splash);
            if s.ponds.slips != hint {
                g.toast = match s.ponds.slips {
                    3 | 8 => (240, "Try the pad with only one neighbour.".into()),
                    _ => (100, "Splash! They all come up again.".into()),
                };
            }
        }
        Tread::Done(_) => {
            g.synth.sfx(Sfx::Solve);
            g.toast = (150, "Bogbaron joins in, and hops aside!".into());
        }
    }
    s.at = now;
    false
}

const NOTES: [f32; 13] = [262., 294., 330., 392., 440., 523., 587., 659., 784., 880., 1047., 1175., 1319.];

fn tick(g: &mut Game) {
    if matches!(g.ev.front(), Some(Ev::Heal)) {
        g.story.trials_home.spent = false;
    }
    let s = &mut g.story.trials_home;
    let goal = |k: i32, to: i32| k + (to - k).signum();
    match g.map {
        KILNWAY => {
            for i in 0..3 {
                s.heat[i] = goal(s.heat[i], s.kiln.heat[i] as i32 * 8);
            }
        }
        ROPELOFT => {
            for r in 0..4 {
                s.swing[r] = goal(s.swing[r], (s.loft.ropes >> r & 1) as i32 * 8);
            }
        }
        _ => {}
    }
}

fn poke(g: &mut Game, x: i32, y: i32) -> bool {
    if gate_shut(g, (x, y)) {
        g.say(match g.map {
            FROGWALK => {
                "Bogbaron is enormous, damp, and sitting exactly in the way. He's listening for something.\n\
                If all the pads by him sang, he might join in."
            }
            KILNWAY => {
                "An iron door, stone cold. It's made to swell up and lift when all three ovens are warm at once."
            }
            _ => {
                "A cargo net, hanging right across the way. Its line runs to the shutter on the window. It wants \
                some light."
            }
        });
        return true;
    }

    // A keepsake waits with every Warden you've beaten, however long ago that was.
    let Some(e @ &Ent::Keeper(k, _)) = g.here(g.map, x, y) else { return false };
    let Some(i) = WARDENS[..3].iter().position(|w| *w == k) else { return false };
    if !g.flags[k] || g.flags[F_KEEPSAKE + i] {
        return false;
    }
    g.flags[F_KEEPSAKE + i] = true;
    if i == 0 {
        g.story.trials_home.whistle = true;
    }
    g.synth.sfx(Sfx::Level);
    g.say(
        [
            "Warden Brindle: I want you to have this. I used to blow it on the hill when the dark got too noisy. \
            Everything just... lets you be.",
            "Warden Sable: Here. My spare. You'll get a little more out of everything you make, and keep all your \
            fingers too.",
            "Warden Marlo: Take this. It rang my sister out of the harbour. It ought to be ringing somebody home.",
        ][i],
    );
    g.say(&format!(
        "You received the {}! {}\n\
        Keepsakes have a page of their own, at the back of your journal. Open the journal and press A.",
        KEEPSAKES[i].0, KEEPSAKES[i].1
    ));
    // A lesson they still owe comes in the same breath.
    g.lesson_gift(e);
    g.autosave();
    true
}

// ---------------------------------------------------------------- keepsakes
/// Name, what it does, and who has it. In the order of their flags.
const KEEPSAKES: [(&str, &str, &str); 6] = [
    (
        "Frog Whistle",
        "While it plays, wild kin leave you alone.",
        "Warden Brindle in Mossmere has something for you.",
    ),
    (
        "Kiln Glove",
        "Whenever you craft, you make one extra.",
        "Warden Sable in Kilnrow has something for you.",
    ),
    (
        "Harbour Bell",
        "Ring it outdoors, and you're back at the last hearth you rested at.",
        "Warden Marlo in Saltspire has something for you.",
    ),
    (
        "Quiet Scarf",
        "In battle, you can tell a wild kin's temper and trait before you offer a lantern.",
        "Warden Frith in Rimeholm has something for you.",
    ),
    (
        "Storm Glass",
        "Shows the sky where you are. Once between rests, it can choose the sky for your next battle.",
        "Warden Tolla on Thunder Flats has something for you.",
    ),
    (
        "Crater Coal",
        "Tucked into a lantern, it makes every wild kin a little easier to befriend.",
        "Warden Cole at Ashfall Crater has something for you.",
    ),
];

fn ready(g: &mut Game, b: &mut Battle) {
    if b.foe == Foe::Wild || matches!(b.foe, Foe::Rare(_)) {
        if g.flags[SCARF] {
            b.reveal = true;
        }
        if g.flags[COAL] {
            b.warmth = b.warmth * 115 / 100;
        }
    }

    // Some battles bring their own sky, and no glass can argue with those.
    let own = b.trick.is_some() || b.foe.flag().and_then(super::duel).is_some_and(|d| d.sky.is_some());
    let s = &mut g.story.trials_home;
    if g.flags[GLASS] && s.sky > 0 && !own {
        b.set_sky(SKIES[s.sky as usize - 1]);
        (s.sky, s.spent) = (0, true);
    }
}

const SKIES: [Weather; 5] = [Weather::Clear, Weather::Sun, Weather::Rain, Weather::Gale, Weather::Fog];
fn sky_name(w: Weather) -> &'static str {
    if w == Weather::Clear {
        "Clear"
    } else {
        w.name()
    }
}

/// The bell carries over open country, but not out of a trial, a lair, or the Long Watch.
fn rings(g: &Game) -> bool {
    crate::features::skills::open_sky(g.map) && (g.map < FROGWALK || g.map == FARWICK) && !g.flags[246] && g.in_world()
}

fn page_keys(g: &mut Game, p: &Pad) {
    let n = KEEPSAKES.len();
    let row = g.story.trials_home.row;
    let to = (row + n + p.hit(Pad::DOWN) as usize - p.hit(Pad::UP) as usize) % n;
    if to != row {
        g.story.trials_home.row = to;
        g.synth.sfx(Sfx::Blip);
    }
    if !p.hit(Pad::A) {
        return;
    }
    if !g.flags[F_KEEPSAKE + to] {
        return g.synth.sfx(Sfx::Bump);
    }
    let ring = rings(g);
    let s = &mut g.story.trials_home;
    match F_KEEPSAKE + to {
        WHISTLE => {
            s.whistle = !s.whistle;
            if s.whistle {
                g.synth.note(1047.);
            } else {
                g.synth.sfx(Sfx::Back);
            }
            g.autosave();
        }
        BELL if ring => {
            let (m, x, y) = g.home;
            g.open(
                &format!("Ring the Harbour Bell, and go back to {}?", MAPS[m].name),
                Some(vec![Ev::Do(|g| g.synth.sfx(Sfx::Bell)), Ev::Go(m, x, y, UP)]),
            );
        }
        BELL => {
            g.synth.sfx(Sfx::Bump);
            g.open("The bell only gives a dull clunk. It wants open sky, and nothing left half done.", None);
        }
        GLASS if !s.spent => {
            s.sky = (s.sky + 1) % 6;
            g.synth.sfx(Sfx::Turn);
            g.autosave();
        }
        _ => g.synth.sfx(Sfx::Bump),
    }
}

fn draw_page(g: &Game, c: &mut Canvas, t: i32) {
    let s = &g.story.trials_home;
    c.panel(8, 24, 304, 138);
    for (i, k) in KEEPSAKES.iter().enumerate() {
        let (y, have) = (31 + i as i32 * 21, g.flags[F_KEEPSAKE + i]);
        if i == s.row {
            c.select(12, y - 1, 296, 20);
        }
        if have {
            c.blit(&art().icons[i], 18, y + (i == s.row && t / 16 % 2 == 0) as i32, false);
        } else {
            c.text(24, y + 5, "?", 0x7a6f98);
        }
        c.text(46, y + 4, if have { k.0 } else { "- - -" }, if have { CREAM } else { 0x7a6f98 });
        if !have {
            continue;
        }
        let (now, col) = match F_KEEPSAKE + i {
            WHISTLE => {
                if s.whistle {
                    ("Playing", AMBER)
                } else {
                    ("Quiet", DIM)
                }
            }
            BELL => {
                if rings(g) {
                    ("Ready", AMBER)
                } else {
                    ("Not here", DIM)
                }
            }
            GLASS if s.spent => ("Rest first", DIM),
            GLASS if s.sky > 0 => (sky_name(SKIES[s.sky as usize - 1]), AMBER),
            GLASS => ("Resting", DIM),
            _ => ("Always", DIM),
        };
        c.text_right(298, y + 4, now, col);
    }
    c.panel(8, 166, 304, 50);
    let have = g.flags[F_KEEPSAKE + s.row];
    let k = &KEEPSAKES[s.row];
    for (j, l) in wrap(if have { k.1 } else { k.2 }, 284).iter().take(2).enumerate() {
        c.text(18, 176 + j as i32 * 15, l, CREAM);
    }
    let sky = format!("A: choose the next sky   Now: {}", sky_name(super::sky(g.map)));
    c.text(
        12,
        222,
        match F_KEEPSAKE + s.row {
            _ if !have => "B: back",
            WHISTLE => "A: play or stop   B: back",
            BELL => "A: ring   B: back",
            GLASS => &sky,
            _ => "It works by itself.   B: back",
        },
        DIM,
    );
}

// ---------------------------------------------------------------- pictures
struct Art {
    pad: [Sprite; 3],
    frog: Sprite,
    bloom: Sprite,
    oven: Sprite,
    damper: [Sprite; 2],
    slab: Sprite,
    cleat: Sprite,
    crate_: Sprite,
    coil: Sprite,
    port: Sprite,
    icons: [Sprite; 6],
    water: Vec<[Sprite; 2]>,
}

fn art() -> &'static Art {
    static A: OnceLock<Art> = OnceLock::new();
    A.get_or_init(|| {
        let paint = |n: i32, pal: &[u32], sh: &[S]| {
            let mut p = Painter::new(n * RES, n as f32, pal);
            p.draw(sh);
            p.finish()
        };
        use S::*;
        Art {
            pad: [lily(0x55a85a, 0x86cc70), lily(0xc4dc5c, 0xfff2a0), lily(0x3f9474, 0x5fae84)],
            frog: paint(
                12,
                &[0x6fc05a, 0xe4f4b8, 0x4a8f48],
                &[
                    E(2.8, 8.8, 1.8, 1.4, 0., 2),
                    E(9.2, 8.8, 1.8, 1.4, 0., 2),
                    E(6., 7.2, 3.9, 3.1, 0., 0),
                    M(6., 8.8, 2.4, 1.4, 0., 1),
                    E(3.9, 4.2, 1.4, 1.4, 0., 0),
                    E(8.1, 4.2, 1.4, 1.4, 0., 0),
                    I(3.9, 4., 0.8),
                    I(8.1, 4., 0.8),
                ],
            ),
            bloom: paint(
                12,
                &[0xf6a5c0, 0xffe08a, 0xffd8e6],
                &[
                    E(2.8, 6.8, 2.3, 1.2, 30., 0),
                    E(9.2, 6.8, 2.3, 1.2, -30., 0),
                    E(4.4, 5., 1.4, 2.6, -24., 0),
                    E(7.6, 5., 1.4, 2.6, 24., 0),
                    E(6., 5., 1.5, 3., 0., 2),
                    E(6., 7.4, 1.8, 1., 0., 1),
                ],
            ),
            oven: paint(
                34,
                &[0xb4634a, 0x7c4038, 0xd98a62, 0x2a1a24, 0x6a5a68],
                &[
                    E(17., 30.6, 14.6, 2.6, 0., 4),
                    P(&[(3., 30.), (3., 16.), (7., 9.), (27., 9.), (31., 16.), (31., 30.)], 0),
                    E(17., 13., 12.4, 7.6, 0., 0),
                    P(&[(13., 7.), (13.6, 0.8), (20.4, 0.8), (21., 7.)], 1),
                    M(17., 1.8, 3.2, 0.6, 0., 2),
                    M(8., 12., 2.4, 0.3, 0., 1),
                    M(26., 12., 2.4, 0.3, 0., 1),
                    M(6., 17., 2.2, 0.3, 0., 1),
                    M(28., 17., 2.2, 0.3, 0., 1),
                    M(6., 22., 2., 0.3, 0., 1),
                    M(28., 22., 2., 0.3, 0., 1),
                    M(6., 27., 2., 0.3, 0., 1),
                    M(28., 27., 2., 0.3, 0., 1),
                    E(17., 22.4, 9., 8., 0., 2),
                ],
            ),
            damper: [false, true].map(|down| {
                let (x, y) = if down { (15.6, 9.4) } else { (13.6, 2.6) };
                paint(
                    18,
                    &[0x7a6a78, 0x4a3f50, 0xc89c5a, 0xe8584f],
                    &[
                        E(9., 14.6, 6.4, 2.8, 0., 0),
                        M(9., 14., 4.2, 0.9, 0., 1),
                        L(9., 13.6, 1.2, x, y, 0.9, 2),
                        E(x, y, 1.8, 1.8, 0., 3),
                    ],
                )
            }),
            slab: paint(
                24,
                &[0x9a8fa4, 0x6a5e74],
                &[P(&[(2., 13.), (22., 13.), (21., 22.), (3., 22.)], 1), E(12., 12.6, 10.6, 4., 0., 0)],
            ),
            cleat: paint(
                18,
                &[0x9c6844, 0x6a4430, 0xc89c5a],
                &[E(9., 15.4, 4.4, 1.6, 0., 1), L(9., 15., 2.2, 9., 6., 2., 0), L(3.6, 6.4, 1.2, 14.4, 6.4, 1.2, 2)],
            ),
            crate_: paint(
                20,
                &[0xb8834f, 0x7a5034, 0xd8a870],
                &[
                    P(&[(2., 5.), (18., 5.), (18., 19.), (2., 19.)], 0),
                    M(10., 6., 8., 0.8, 0., 2),
                    M(10., 18., 8., 0.8, 0., 1),
                    M(3.4, 12., 0.8, 7., 0., 1),
                    M(16.6, 12., 0.8, 7., 0., 1),
                    M(10., 12., 8., 0.7, 40., 1),
                ],
            ),
            coil: paint(
                18,
                &[0xd8b878, 0x9a7444],
                &[
                    E(9., 13.4, 7.4, 3.2, 0., 0),
                    M(9., 13.6, 6., 0.4, 0., 1),
                    E(9., 11., 6.6, 3., 0., 0),
                    M(9., 11.4, 5.4, 0.4, 0., 1),
                    E(9., 8.8, 5.8, 2.6, 0., 0),
                    M(9., 8.6, 3., 1.1, 0., 1),
                ],
            ),
            port: paint(
                18,
                &[0xc89c5a, 0x2f3f66, 0x5f86b0],
                &[E(9., 9., 8.2, 8.2, 0., 0), M(9., 9., 6., 6., 0., 1), M(9., 11.6, 5., 2.6, 0., 2)],
            ),
            icons: [
                paint(
                    18,
                    &[0x6fc05a, 0xe4f4b8, 0xc89c5a],
                    &[
                        L(4., 13., 2., 14.6, 13., 1.8, 2),
                        E(8., 8., 5., 4., 0., 0),
                        M(8., 10., 3., 1.6, 0., 1),
                        E(5., 4.4, 1.7, 1.7, 0., 0),
                        E(11., 4.4, 1.7, 1.7, 0., 0),
                        I(5., 4.2, 0.9),
                        I(11., 4.2, 0.9),
                    ],
                ),
                paint(
                    18,
                    &[0xc8653f, 0xf0d8a0, 0x8f3f34],
                    &[
                        L(9., 14., 4., 9., 7., 4.2, 0),
                        L(4., 11., 1.6, 3., 8., 1.6, 0),
                        E(9., 15., 4.8, 1.8, 0., 1),
                        M(9., 7.4, 2., 2., 0., 2),
                    ],
                ),
                paint(
                    18,
                    &[0xd8a44a, 0x8a5a34, 0xfff0b0],
                    &[
                        E(9., 15., 1.7, 1.7, 0., 1),
                        L(9., 5., 2.6, 9., 11., 5., 0),
                        L(3.4, 13., 1.2, 14.6, 13., 1.2, 0),
                        E(9., 2.4, 1.4, 1.4, 0., 1),
                        M(7., 8., 0.8, 2.6, 12., 2),
                    ],
                ),
                paint(
                    18,
                    &[0xa9c4e8, 0x5f7fb8, 0xf4fcff],
                    &[
                        L(3., 6., 2.4, 15., 6., 2.4, 0),
                        L(12., 7., 2.2, 13., 15., 2.2, 0),
                        M(6., 6., 0.8, 2.6, 0., 1),
                        M(10.5, 6., 0.8, 2.6, 0., 1),
                        M(13., 12., 2.6, 0.7, 0., 1),
                        M(13., 15.6, 2.6, 0.7, 0., 2),
                    ],
                ),
                paint(
                    18,
                    &[0x8fb8d8, 0x4a5f90, 0xffe45c, 0xc89c5a],
                    &[
                        E(9., 15.4, 5., 1.6, 0., 3),
                        E(9., 8., 5.8, 6.2, 0., 0),
                        M(9., 10.4, 4.6, 2.8, 0., 1),
                        P(&[(9.6, 4.), (6.8, 9.), (8.8, 9.), (7.8, 13.), (11.6, 7.6), (9.4, 7.6)], 2),
                    ],
                ),
                paint(
                    18,
                    &[0x4a3a48, 0xff9030, 0xffe08a],
                    &[
                        P(&[(3., 12.), (6., 5.), (12., 4.), (15.6, 9.), (14., 15.), (6., 15.6)], 0),
                        M(8., 10., 3., 0.9, 40., 1),
                        M(11.6, 9., 2.4, 0.7, -50., 1),
                        M(9.4, 11., 1., 1., 0., 2),
                    ],
                ),
            ],
            water: PONDS
                .iter()
                .map(|p| {
                    [0, 1].map(|f| {
                        shallows((p.shallows[2] - p.shallows[0] + 1) * 32, (p.shallows[3] - p.shallows[1] + 1) * 32, f)
                    })
                })
                .collect(),
        }
    })
}

/// A flat leaf with a notch and pale veins.
fn lily(c: u32, vein: u32) -> Sprite {
    let mut s = Sprite { w: P, h: P, px: vec![0; (P * P) as usize] };
    for y in 0..P {
        for x in 0..P {
            let (u, v) = ((x as f32 - 15.5) / 14.5, (y as f32 - 16.0) / 11.5);
            let (r, a) = (u.hypot(v), v.atan2(u));
            if r > 1.0 || (a - 0.9).abs() < 0.2 && r > 0.25 {
                continue;
            }
            let ray = (a * 3.5 + 0.4).sin().abs() < 0.13 && r > 0.2 && r < 0.86;
            put(
                &mut s,
                x,
                y,
                if r > 0.93 {
                    if v > 0.25 {
                        mix(c, INK, 0.5)
                    } else {
                        mix(c, INK, 0.25)
                    }
                } else if ray {
                    vein
                } else if u + v < -0.75 {
                    ramp(c, 3)
                } else {
                    c
                },
            );
        }
    }
    s
}

/// Knee-deep water over sand, with rounded edges.
fn shallows(w: i32, h: i32, phase: i32) -> Sprite {
    let mut s = Sprite { w, h, px: vec![0; (w * h) as usize] };
    for y in 0..h {
        for x in 0..w {
            let (ex, ey) = (x.min(w - 1 - x), y.min(h - 1 - y));
            let e = if ex < 14 && ey < 14 {
                14.0 - (((14 - ex) * (14 - ex) + (14 - ey) * (14 - ey)) as f32).sqrt()
            } else {
                ex.min(ey) as f32
            } - cloud(x, y, 12) * 3.0;
            if e < 0.0 {
                continue;
            }
            let row = y.div_euclid(16);
            let along = (x + phase * 5 + row * 29).rem_euclid(58);
            let crest = y.rem_euclid(16) - 7 - (along - 7).abs() / 4;
            let g = cloud(x + phase * 4, y, 26);
            put(
                &mut s,
                x,
                y,
                if e < 2.0 {
                    0xe4f8f0
                } else if along < 15 && crest == 0 {
                    0xc4eee8
                } else if e < 5.0 {
                    0x9adcd6
                } else if g > 0.66 {
                    0x7cccd0
                } else if g < 0.3 {
                    0x6cbcc8
                } else {
                    0x74c4cc
                },
            );
        }
    }
    s
}

fn at_tile(c: &mut Canvas, p: At, f: impl FnOnce(&mut Canvas)) {
    let o = c.org;
    c.org = (o.0 + p.0 * P, o.1 + p.1 * P);
    f(c);
    c.org = o;
}

/// How far something that began at `s.at` has come, from 0 to 1 over `len` frames.
fn since(g: &Game, len: i32) -> f32 {
    let at = g.story.trials_home.at;
    if at == 0 {
        1.0
    } else {
        ((g.ticks - at.min(g.ticks)) as f32 / len as f32).min(1.0)
    }
}

fn facing(g: &Game) -> At {
    (g.x + delta(g.dir).0, g.y + delta(g.dir).1)
}

fn floor(g: &Game, c: &mut Canvas, t: i32) {
    match g.map {
        FROGWALK => draw_ponds(g, c, t),
        KILNWAY => draw_kiln(g, c, t),
        ROPELOFT => draw_loft(g, c, t),
        _ => {}
    }
}

fn draw_ponds(g: &Game, c: &mut Canvas, t: i32) {
    let (a, s) = (art(), &g.story.trials_home);
    // The garden that was here before the lake moved in: lilies out in the deep.
    let m = g.m();
    for y in 0..m.h() {
        for x in 0..m.w() {
            if m.raw(x, y) == '~' && hash(x * 3, y * 5) % 5 == 0 {
                at_tile(c, (x, y), |c| {
                    c.blit(&a.pad[2], 0, 0, x % 2 == 0);
                    if hash(x, y) % 3 == 0 {
                        c.blit(&a.bloom, 2, -1, false);
                    }
                });
            }
        }
    }
    for (i, p) in PONDS.iter().enumerate() {
        at_tile(c, (p.shallows[0], p.shallows[1]), |c| c.blit(&a.water[i][(t / 32 % 2) as usize], 0, 0, false));
        let (sung, open) = (&s.ponds.sung[i], s.ponds.open[i]);
        for (n, &q) in p.pads.iter().enumerate() {
            let here = (g.x, g.y) == q || (g.prog > 0 && g.from == q);
            let sang = open || sung.contains(&q);
            at_tile(c, q, |c| {
                if sang && !open && !here {
                    // Sunk: a dim shape and a few bubbles.
                    c.ellipse(8, 8, 6, 5, 0x4f9fac, 0.55);
                    for b in 0..2 {
                        let k = (t + n as i32 * 17 + b * 31) % 60;
                        c.ellipse(5 + b * 5, 11 - k / 10, 1, 1, 0xe4f8f0, 0.7 - k as f32 / 100.0);
                    }
                    return;
                }
                c.ellipse(8, 10, 7, 5, 0x2f7f90, 0.35);
                c.blit(&a.pad[sang as usize], 0, here as i32, false);
                if sang {
                    c.ellipse(8, 8, 9, 7, 0xffe98a, 0.18 + 0.05 * (t as f32 * 0.08 + n as f32).sin());
                }
                if !here {
                    c.blit(
                        &a.frog,
                        2,
                        -2 - ((t / 14 + n as i32 * 3) % 9 == 0 || open && (t / 10 + n as i32) % 4 == 0) as i32,
                        n % 2 == 1,
                    );
                }
            });
        }
        // Bogbaron, on a pad of his own. Once he has sung he sits to one side.
        let k = if open && s.ponds.sung[i].len() == p.pads.len() {
            since(g, 34)
        } else {
            open as i32 as f32
        };
        let (dy, up) = (-(k * 40.0) as i32, ((k * std::f32::consts::PI).sin() * 14.0) as i32);
        let puff = !open && t / 40 % 3 == 0;
        at_tile(c, p.gate, |c| {
            if !open || k < 1.0 {
                c.ellipse(8, 11, 13, 5, INK, 0.25);
            }
            if k >= 1.0 {
                c.ellipse(8, -29, 16, 7, 0x3f7f86, 0.7);
                c.ellipse(8, -30, 15, 6, 0x4f9f54, 1.0);
                c.ellipse(8, -30, 12, 4, 0x5fae5c, 1.0);
            }
            c.blit(&kin::art::sprite(61, 40), -12, -25 + dy - up - puff as i32, i == 1);
        });
    }
}

fn draw_kiln(g: &Game, c: &mut Canvas, t: i32) {
    let s = &g.story.trials_home;
    c.fade(0xc86030, 0.27);
    // Flues under the floor, from each damper to its oven. The one that was just opened glows along its length.
    let lately = since(g, 40);
    for (i, d) in [(6, 9), (8, 9), (10, 9)].into_iter().enumerate() {
        let ox = 3 + i as i32 * 5;
        let hot = s.heat[i];
        let col = mix(0x4a3a4c, 0xff8a3a, hot as f32 / 40.0);
        let mut run = |x0: i32, y0: i32, x1: i32, y1: i32| {
            let (x, y, w, h) = (x0.min(x1), y0.min(y1), (x1 - x0).abs(), (y1 - y0).abs());
            c.fine(x - 4, y - 4, w + 8, h + 8, 0x3a2f42);
            c.fine(x - 2, y - 2, w + 4, h + 4, col);
        };
        let (dx, dy) = (d.0 * P + 16, d.1 * P + 16);
        let bend = 7 * P + 16;
        run(dx, bend, dx, dy);
        run(ox * P + 16, bend, dx, bend);
        run(ox * P + 16, 5 * P + 30, ox * P + 16, bend);
        for k in 0..3 {
            let q = (t * 2 + k * 34) % 100;
            if hot > 0 {
                let (len1, len2) = (dy - bend, (ox * P + 16 - dx).abs());
                let l = q * (len1 + len2 + 48) / 100;
                let (x, y) = if l < len1 {
                    (dx, dy - l)
                } else if l < len1 + len2 {
                    (dx + (l - len1) * (ox * P + 16 - dx).signum(), bend)
                } else {
                    (ox * P + 16, bend - (l - len1 - len2))
                };
                c.fine(x - 1, y - 1, 3, 3, 0xffe0a0);
            }
        }
    }

    // The inner door swells and lifts.
    let k = if s.kiln.done { lately } else { 0.0 };
    at_tile(c, KILN_DOOR, |c| {
        if k < 1.0 {
            let h = ((1.0 - k) * 34.0) as i32;
            c.fine(0, -4, P, h, INK);
            c.fine(1, -3, P - 2, h - 2, 0x6a5e74);
            for x in [5, 15, 25] {
                c.fine(x, -3, 2, h - 2, 0x4a3f50);
            }
            for y in (2..h - 6).step_by(10) {
                for x in [3, 12, 20, 28] {
                    c.fine(x - 1, y, 2, 2, 0xb8a8bc);
                }
            }
            if h > 20 {
                c.fine(10, 10, 12, 4, 0xc89c5a);
            }
        }
    });
    for (x, y) in [(10, 13), (12, 13), (5, 15), (9, 15)] {
        glow(c, x * 16 + 8, y * 16 + 12, 0.10 + 0.02 * (t as f32 * 0.05 + x as f32).sin());
    }
    for x in [3, 8, 13] {
        glow(c, x * 16 + 8, 6 * 16, s.heat[(x as usize - 3) / 5] as f32 * 0.005);
    }
}

/// Firelight on the floor, fading outwards.
fn glow(c: &mut Canvas, x: i32, y: i32, k: f32) {
    for r in [26, 21, 16, 11, 6] {
        c.ellipse(x, y, r, r / 2 + 1, 0xffa040, k);
    }
}

/// The colour of each rope and the shape on its tag: the same marks the old gates wear.
fn rope_colour(r: usize) -> u32 {
    puzzle::art::MARK[r]
}

fn draw_loft(g: &Game, c: &mut Canvas, t: i32) {
    let m = g.m();
    c.fade(0x4a6f9a, 0.16);
    // Nets and floats along the walls.
    for y in 0..m.h() - 1 {
        for x in 1..m.w() - 1 {
            if m.raw(x, y) == '|' && m.raw(x, y + 1) != '|' && hash(x / 3, y) % 2 == 0 {
                at_tile(c, (x, y), |c| {
                    for k in 0..P {
                        for w in [0, 8, 16, 24] {
                            let sag = ((k as f32 / 32.0 * 3.14).sin() * 3.0) as i32;
                            let q = (k + w) % 32;
                            if q < 20 {
                                c.dot(k, 2 + q + sag, 0x8a7050);
                                c.dot(P - 1 - k, 2 + q + sag, 0x8a7050);
                            }
                        }
                    }
                    if x % 3 == 1 {
                        c.ellipse(8, 11, 3, 3, INK, 1.0);
                        c.ellipse(8, 11, 2, 2, [0xe8584f, 0xf0c040, 0xf4f4f4][(hash(x, y) % 3) as usize], 1.0);
                    }
                });
            }
        }
    }

    // The way out: open sky and a line down to the beach.
    at_tile(c, (17, 2), |c| {
        c.fine(0, 0, P, P, 0x6fa8d8);
        c.fine(0, 18, P, 14, 0x4a86c0);
        for k in 0..3 {
            c.fine(6 + k * 8, 22 + k * 3, 6, 1, 0xbfe4f4);
        }
        for k in 0..P {
            c.fine(k, 6 + k / 2, 2, 3, if k / 3 % 2 == 0 { 0xd8b878 } else { 0x9a7444 });
        }
        c.fine(0, 0, P, 2, 0x5f4030);
        c.fine(0, 30, P, 2, 0x5f4030);
    });
    // Ropes run flat along the boards from each cleat to its mirrors. The one in hand stands out.
    let look = facing(g);
    for pass in 0..2 {
        for (r, &cl) in CLEATS.iter().enumerate() {
            let near = look == cl;
            if near != (pass == 1) {
                continue;
            }
            let (col, w) = (rope_colour(r), if near { 4 } else { 2 });
            let off = [-6, 6, -6, 6][r];
            for &(p, q) in mirrors() {
                if q != r {
                    continue;
                }
                let (x0, y0, x1, y1) = (cl.0 * P + 16 + off, cl.1 * P + 10, p.0 * P + 16, p.1 * P + 22 + r as i32 * 2);
                let mut seg = |x: i32, y: i32, ww: i32, h: i32| {
                    if near {
                        c.fine(x - 1, y - 1, ww + 2, h + 2, INK);
                    }
                    c.fine(x, y, ww, h, mix(col, 0x6a4a34, if near { 0.0 } else { 0.25 }));
                    let long = ww.max(h);
                    for k in (0..long).step_by(8) {
                        if ww > h {
                            c.fine(x + k, y, 2, h, ramp(col, 0));
                        } else {
                            c.fine(x, y + k, ww, 2, ramp(col, 0));
                        }
                    }
                };
                seg(x0, y1, w, y0 - y1);
                seg(x0.min(x1), y1, (x1 - x0).abs(), w);
                if near {
                    c.ellipse(p.0 * 16 + 8, p.1 * 16 + 11, 11, 7, col, 0.45 + 0.12 * (t as f32 * 0.12).sin());
                }
            }
        }
    }
}

fn paint(g: &Game, c: &mut Canvas, t: i32) {
    // Something for you: a mark over a Warden with a keepsake to give.
    for (i, w) in WARDENS[..3].iter().enumerate() {
        if g.map != [MOSS, KILN, SALT][i] || !g.flags[*w] || g.flags[F_KEEPSAKE + i] || !g.idle() {
            continue;
        }
        let Some(p) = g.m().find('4') else { continue };
        if g.lesson(p.0, p.1).is_some() {
            continue;
        }
        at_tile(c, p, |c| {
            let y = -25 - (t / 16) % 2;
            c.rounded(2, y * 2 - 2, 28, 28, 9, INK);
            for i in 0..6 {
                c.fine(10 + i, y * 2 + 25 + i, 12 - i * 2, 2, INK);
            }
            c.rounded(4, y * 2, 24, 24, 8, 0xffd86a);
            for i in 0..4 {
                c.fine(12 + i, y * 2 + 23 + i, 8 - i * 2, 2, 0xffd86a);
            }
            c.text_flat(8, y + 2, "!", 0x7a2f3a);
        });
    }
    match g.map {
        // Two front doors at the edge of town, where the trees would hide them.
        MOSS => at_tile(c, (0, 7), |c| {
            arch(c, 0x7a9a4a, |c| {
                c.blit(&art().bloom, 2, -13, false);
            })
        }),
        SALT => at_tile(c, (25, 8), |c| {
            arch(c, 0xb08050, |c| {
                c.ellipse(8, -8, 5, 4, INK, 1.0);
                c.ellipse(8, -8, 4, 3, 0xe4c890, 1.0);
                c.ellipse(8, -8, 2, 1, 0x7a5034, 1.0);
            })
        }),
        FROGWALK => {
            // Water about the ankles, and the note that is still in the air.
            let k = if g.prog > 0 { g.prog } else { 48 };
            let (px, py) = (g.from.0 * P + (g.x - g.from.0) * P * k / 48, g.from.1 * P + (g.y - g.from.1) * P * k / 48);
            let wet = |p: At| g.m().raw(p.0, p.1) == 's' && !PONDS.iter().any(|q| q.pads.contains(&p));
            let o = c.org;
            c.org = (o.0 + px, o.1 + py);
            if wet((g.x, g.y)) && (g.prog == 0 || g.prog > 24) || g.prog > 0 && g.prog <= 24 && wet(g.from) {
                c.ellipse(8, 14, 7, 2, 0x74c4cc, 0.8);
                c.ellipse(8, 13, 6 + t / 12 % 3, 1, 0xe4f8f0, 0.5);
            }
            let q = since(g, 45);
            if q < 1.0 && g.story.trials_home.ponds.sung.iter().any(|v| v.contains(&(g.x, g.y))) {
                let (x, y) = (24 + (q * 8.0) as i32, -20 - (q * 26.0) as i32);
                c.fine(x - 1, y - 1, 5, 17, INK);
                c.fine(x, y, 3, 15, 0xffe98a);
                c.fine(x, y, 9, 4, INK);
                c.fine(x, y, 8, 3, 0xffe98a);
                c.rounded(x - 7, y + 10, 11, 9, 4, INK);
                c.rounded(x - 6, y + 11, 9, 7, 3, 0xffe98a);
            }
            c.org = o;
        }
        ROPELOFT => {
            let s = &g.story.trials_home;
            let (rays, home) = s.loft.light();
            let shown = if s.at == 0 {
                rays.len()
            } else {
                ((g.ticks - s.at) as usize * 2).clamp(1, rays.len())
            };
            for r in &rays[..shown] {
                at_tile(c, (r.x, r.y), |c| puzzle::art::beam(c, *r, t));
            }
            let e = rays[shown - 1];
            at_tile(c, (e.x, e.y), |c| {
                let (dx, dy) = if e.out { delta(e.d) } else { (0, 0) };
                c.ellipse(8 + dx * 8, 6 + dy * 8, 5, 5, 0xffe9a0, 0.4);
                c.ellipse(8 + dx * 8, 6 + dy * 8, 2, 2, 0xfffbe0, 0.7);
            });
            at_tile(c, LAMP, |c| c.ellipse(8, 5, 11, 11, 0xffe08a, 0.24));
            if home && shown == rays.len() {
                at_tile(c, WINDOW, |c| {
                    c.ellipse(8, 8, 20, 20, 0xffe08a, 0.24 + 0.04 * (t as f32 * 0.07).sin());
                    c.ellipse(8, 8, 9, 9, 0xfff6c0, 0.35);
                });
            }
            // The net rolls up into the beams.
            let k = if s.loft.done { since(g, 50) } else { 0.0 };
            at_tile(c, NET, |c| {
                let h = 6 + ((1.0 - k) * 38.0) as i32;
                for y in 0..h {
                    for x in 0..P {
                        if (x + y) % 8 < 2 || (x - y).rem_euclid(8) < 2 {
                            c.dot(x, y - 12, if (x + y) % 8 == 1 { 0x6f5636 } else { 0xc8a468 });
                        }
                    }
                }
                c.fine(0, h - 14, P, 4, INK);
                c.fine(0, h - 13, P, 2, 0xd8b878);
                for x in [2, 13, 24] {
                    c.ellipse((x + 3) / 2, (h - 11) / 2, 2, 2, 0xe8584f, 1.0);
                }
            });
        }
        _ => {}
    }
}

/// A timber gateway a tile wide, with something hung over it.
fn arch(c: &mut Canvas, wood: u32, badge: impl FnOnce(&mut Canvas)) {
    c.fine(-2, -14, 36, 46, INK);
    for y in -12..32 {
        c.fine(4, y, 24, 1, mix(0x140f26, 0x3f3a4c, (y + 12) as f32 / 60.0));
    }
    c.fine(4, 24, 24, 8, 0x6f5a48);
    for x in [0, 26] {
        c.fine(x, -12, 6, 44, wood);
        c.fine(x, -12, 2, 44, ramp(wood, 3));
        c.fine(x + 5, -12, 1, 44, ramp(wood, 1));
    }
    c.fine(-6, -20, 44, 10, INK);
    c.fine(-4, -18, 40, 6, wood);
    c.fine(-4, -18, 40, 2, ramp(wood, 3));
    badge(c);
}

// ---------------------------------------------------------------- things to pull and look at
fn shade(c: &mut Canvas, w: i32) {
    c.ellipse(8, 13, w, 3, INK, 0.28);
}

/// A brick oven with a fire of 0 to 32 in it.
fn oven(c: &mut Canvas, heat: i32, t: i32) {
    c.blit(&art().oven, -9, -18, false);
    let mouth = |c: &mut Canvas, r: i32, col: u32| {
        for y in -r..12 {
            let w = if y < 0 { ((r * r - y * y) as f32).sqrt() as i32 } else { r };
            c.fine(16 - w, 11 + y, w * 2, 1, col);
        }
    };
    mouth(c, 15, 0x5a2f34);
    mouth(c, 13, mix(0x1c1220, 0x8a2f24, heat as f32 / 32.0));
    if heat > 0 {
        for (dx, k) in [(-7, 0), (7, 5), (0, 9)] {
            puzzle::art::flame(c, 16 + dx, 22, 3 + heat / 5, mix(0xe8503a, 0xffb040, heat as f32 / 32.0), t + k * 7);
        }
    }
}

static BUSY: Thing = Thing {
    solid: true,
    draw: |_, c, p, t| oven(c, 14, t + p.0 * 13),
    act: |g, p| {
        g.say(if p.0 % 2 == 0 {
            "This one's full of bricks. They've been in since Tuesday."
        } else {
            "This one's full of buns. They're all looking at you."
        })
    },
};

static OVEN: Thing = Thing {
    solid: true,
    draw: |g, c, p, t| {
        let s = &g.story.trials_home;
        let i = (p.0 as usize - 3) / 5;
        let heat = s.heat[i];
        oven(c, heat, t);
        // Four little lamps count the notches. Warm is where the brass bar is.
        for k in 0..HOT as i32 {
            let (x, on) = (k * 11 - 5, heat >= (k + 1) * 8 - 3);
            c.rounded(x, -20, 10, 10, 4, INK);
            c.rounded(
                x + 1,
                -19,
                8,
                8,
                3,
                if !on {
                    0x4a3a4c
                } else if heat >= 13 {
                    0xffd84a
                } else {
                    0xe8584f
                },
            );
        }
        c.fine(-5, -8, 21, 3, if heat >= 13 { 0xffd84a } else { 0xc89c5a });
        if heat >= 13 {
            for k in 0..2 {
                let q = (t + k * 24 + i as i32 * 9) % 48;
                c.ellipse(8 + (q / 12) % 2, -19 - q / 5, 3 + q / 16, 2 + q / 20, 0xf0e4e8, 0.4 - q as f32 * 0.008);
            }
        }
    },
    act: |g, p| {
        let h = g.story.trials_home.kiln.heat[(p.0 as usize - 3) / 5];
        g.say(match h {
            0 => "Stone cold. Two of its four lamps have to light before it's warm.",
            1 => "Hardly lukewarm. One more notch would do it.",
            2 => "Warm! Just. If another damper is opened, it will slip back.",
            3 => "Good and warm, with a little to spare.",
            _ => "Roaring hot. It won't take any more, and it will stay warm for a while.",
        });
    },
};

static DAMPER: Thing = Thing {
    solid: true,
    draw: |g, c, p, _| {
        let i = (p.0 as usize - 6) / 2;
        let s = &g.story.trials_home;
        shade(c, 7);
        c.blit(&art().damper[(s.pulled as usize == i + 1 && since(g, 16) < 1.0) as usize], -1, -4, false);
    },
    act: |g, p| {
        let (i, now) = ((p.0 as usize - 6) / 2, g.ticks);
        let s = &mut g.story.trials_home;
        if s.kiln.done {
            return g.say("All three ovens are humming along. Best leave them to it.");
        }
        let r = s.kiln.pull(i);
        (s.at, s.pulled) = (now, i as u8 + 1);
        let burnt = s.kiln.burnt;
        g.synth.sfx(Sfx::Clunk);
        match r {
            Pull::Fine => {}
            Pull::Dark => g.toast = (80, "The loaf is getting dark!".into()),
            Pull::Done => {
                g.synth.sfx(Sfx::Solve);
                g.toast = (150, "All warm! The inner door lifts.".into());
            }
            Pull::Burnt => {
                g.toast.0 = 0;
                g.synth.sfx(Sfx::Puff);
                g.say(&format!(
                    "The loaf goes up in smoke! \"Never mind, love!\" somebody calls through the door. \"There's \
                    always more dough!\"\n\
                    The ovens are raked out cold, and a fresh loaf slides in.{}",
                    if burnt >= 2 {
                        "\n\
                        \"Get two of them good and hot, one after the other,\" adds the voice, \"and leave the last \
                        till last!\""
                    } else {
                        ""
                    }
                ));
            }
        }
    },
};

static LOAF: Thing = Thing {
    solid: true,
    draw: |g, c, _, t| {
        let k = &g.story.trials_home.kiln;
        c.ellipse(8, 14, 11, 4, INK, 0.28);
        c.blit(&art().slab, -4, -7, false);
        let n = if k.done { 5 } else { k.pulls as i32 };
        let col = if n < 5 {
            mix(0xf6e8c8, 0xe0a04c, n as f32 / 5.0)
        } else {
            mix(0xe0a04c, 0x4a2c28, (n - 5) as f32 / 5.0)
        };
        c.ellipse(8, 4, 8, 5, INK, 1.0);
        c.ellipse(8, 4, 7, 4, col, 1.0);
        c.ellipse(7, 2, 5, 2, ramp(col, 3), 0.7);
        for x in [6, 13, 20] {
            c.fine(x, 3, 3, 7, mix(col, INK, 0.35));
        }
        let smoke = if k.done { 0 } else { n - 6 };
        for q in 0..smoke.max(0) {
            let v = (t + q * 19) % 60;
            c.ellipse(5 + q * 2 + v / 20 % 2, -v / 4, 2 + v / 20, 2 + v / 24, 0x6a5a68, 0.5 - v as f32 * 0.008);
        }
        if k.burnt > 0 && k.pulls == 0 && since(g, 60) < 1.0 {
            let v = (since(g, 60) * 20.0) as i32;
            for q in 0..4 {
                c.ellipse(q * 5, 2 - v - q % 2 * 4, 6, 5, 0x3a2f38, 0.6 - v as f32 * 0.028);
            }
        }
    },
    act: |g, _| {
        let k = &g.story.trials_home.kiln;
        if k.done {
            return g.say("Golden all over, and it sounds hollow when you knock. Perfect.");
        }
        let s = match k.pulls {
            0 => "A loaf of raw dough on the middle slab. Every pull on a damper will bake it a little.",
            1..=6 => "The loaf is turning a nice even gold.",
            _ => "The loaf is getting very dark. It can't take many more pulls.",
        };
        let begun = k.pulls > 0;
        g.say(s);
        if begun {
            g.ev.push_back(Ev::Ask(
                "Rake the ovens out, and start again with fresh dough?".into(),
                vec![Ev::Do(|g| {
                    let s = &mut g.story.trials_home;
                    s.kiln = Kiln { burnt: s.kiln.burnt, ..Kiln::default() };
                    g.synth.sfx(Sfx::Puff);
                })],
            ));
        }
    },
};

static MIRROR: Thing = Thing {
    solid: true,
    draw: |g, c, p, _| {
        let Some((r, s)) = mirror(g.m().raw(p.0, p.1)) else { return };
        let e = g.story.trials_home.swing[r];
        shade(c, 8);
        c.blit(puzzle::art::glass(if s { 8 - e } else { e } as usize), 0, -8, false);
        tag(c, r, 16, 38);
    },
    act: |g, p| {
        let r = mirror(g.m().raw(p.0, p.1)).map_or(0, |m| m.0);
        g.say(&format!(
            "A mirror on a turntable, tied to the {} rope. It only turns when somebody hauls.",
            ROPES[r]
        ));
    },
};

const ROPES: [&str; 4] = ["yellow lantern", "red ring", "blue diamond", "green triangle"];
/// A small dark tag with a rope's mark on it, centred here.
fn tag(c: &mut Canvas, r: usize, x: i32, y: i32) {
    static TAGS: OnceLock<[Sprite; 4]> = OnceLock::new();
    let s = &TAGS.get_or_init(|| {
        std::array::from_fn(|r| {
            let mut s = Sprite { w: 14, h: 14, px: vec![0; 196] };
            puzzle::art::mark(&mut s, 7, 7, r);
            s
        })
    })[r];
    c.rounded(x - 8, y - 8, 16, 16, 5, INK);
    c.rounded(x - 7, y - 7, 14, 14, 4, 0x352c4c);
    let o = c.org;
    c.org = (o.0 + x - 7, o.1 + y - 7);
    c.blit(s, 0, 0, false);
    c.org = o;
}

static CLEAT: Thing = Thing {
    solid: true,
    draw: |g, c, p, _| {
        let Some(r) = CLEATS.iter().position(|q| *q == p) else { return };
        let s = &g.story.trials_home;
        let tug = (s.pulled == r as u8 + 1 && since(g, 14) < 1.0) as i32;
        shade(c, 7);
        c.blit(&art().cleat, -1, -4, false);
        for k in 0..4 {
            c.fine(9, 6 + k * 5 + tug * 2, 15, 4, INK);
            c.fine(10, 6 + k * 5 + tug * 2, 13, 3, if k % 2 == 0 { rope_colour(r) } else { ramp(rope_colour(r), 1) });
        }
        tag(c, r, 16, 34);
    },
    act: |g, p| {
        let Some(r) = CLEATS.iter().position(|q| *q == p) else { return };
        let now = g.ticks;
        let s = &mut g.story.trials_home;
        if s.loft.done {
            return g.say("The light's in the window. Nobody up here would thank you for moving it.");
        }
        let won = s.loft.haul(r);
        (s.at, s.pulled) = (now, r as u8 + 1);
        let (pulls, wrong) = (s.loft.pulls, s.loft.ropes ^ ANSWER);
        g.synth.sfx(Sfx::Reel);
        g.synth.sfx(Sfx::Turn);
        if won {
            g.synth.sfx(Sfx::Solve);
            g.toast = (150, "A light in the window! The net goes up.".into());
        } else if pulls % 12 == 0 {
            g.toast =
                (200, format!("A whisper from above: \"Try the {}!\"", ROPES[wrong.trailing_zeros() as usize & 3]));
        }
    },
};

static LITTLE_LAMP: Thing = Thing {
    solid: true,
    draw: |_, c, _, _| {
        shade(c, 7);
        c.blit(puzzle::art::lens(RIGHT), -3, -7, false);
    },
    act: |g, _| {
        g.say(
            "A very small lamp, polished every day. There's a fresh wick, and a saucer to hide it under if the \
            Warden comes up.",
        )
    },
};

static PORTHOLE: Thing = Thing {
    solid: true,
    draw: |_, c, _, _| c.blit(&art().port, -1, -1, false),
    act: |g, _| g.say("A round window, looking out to sea. The glass is very clean on this side."),
};

static CRATE: Thing = Thing {
    solid: true,
    draw: |_, c, _, _| {
        shade(c, 9);
        c.blit(&art().crate_, -2, -5, false);
    },
    act: |g, _| g.say("A crate of net floats. Someone has drawn a face on every one."),
};

static COIL: Thing = Thing {
    solid: true,
    draw: |_, c, _, _| {
        shade(c, 8);
        c.blit(&art().coil, -1, -3, false);
    },
    act: |g, _| g.say("A coil of rope as thick as your arm. It smells of tar and summer."),
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::{Kin, Outcome};
    use std::collections::{HashMap, HashSet, VecDeque};

    // ------------------------------------------------------------ the rules alone
    const WADES: [&[At]; 2] = [
        &[(23, 7), (22, 7), (22, 6), (21, 6), (21, 7)],
        &[
            (11, 8),
            (11, 7),
            (11, 6),
            (12, 6),
            (12, 5),
            (11, 5),
            (10, 5),
            (9, 5),
            (8, 5),
            (8, 6),
            (9, 6),
            (9, 7),
            (8, 7),
        ],
    ];
    #[test]
    fn each_pond_can_be_sung_and_wading_out_always_starts_it_again() {
        for (i, walk) in WADES.iter().enumerate() {
            let fresh = || Ponds { open: [i == 1, false], ..Ponds::default() };
            let mut p = fresh();
            for (n, q) in walk.iter().enumerate() {
                let r = p.tread(*q);
                assert_eq!(r, if n + 1 == walk.len() { Tread::Done(i) } else { Tread::Sings(n + 1) });
                if n > 0 {
                    assert_eq!((q.0 - walk[n - 1].0).abs() + (q.1 - walk[n - 1].1).abs(), 1);
                }
            }
            // Every state that walking from pad to pad can lead to. From each, any step off the unsung pads leaves the
            // pond as new.
            let (mut seen, mut todo, mut done) = (HashSet::new(), vec![fresh()], 0);
            while let Some(p) = todo.pop() {
                if !seen.insert(p.sung[i].clone()) {
                    continue;
                }
                if p.open[i] {
                    done += 1;
                    continue;
                }
                let next: Vec<At> = match p.sung[i].last() {
                    Some(q) => (0..4).map(|d| (q.0 + delta(d).0, q.1 + delta(d).1)).collect(),
                    None => PONDS[i].pads.to_vec(),
                };
                for q in next {
                    let mut n = p.clone();
                    match n.tread(q) {
                        Tread::Slip => assert!(n.sung[i].len() <= 1 && !n.open[i]),
                        Tread::Sings(_) | Tread::Done(_) => todo.push(n),
                        Tread::Nothing => panic!("a step that does nothing at {q:?}"),
                    }
                }
            }
            assert!(done > 0);
            println!("pond {i}: {} states, {done} ways to finish", seen.len());
        }
    }

    #[test]
    fn the_kiln_can_be_warmed_from_every_state() {
        // Every state there is, and how few pulls it takes from each.
        let (mut all, mut todo) = (HashMap::new(), vec![Kiln::default()]);
        while let Some(k) = todo.pop() {
            let key = Kiln { burnt: 0, ..k };
            if all.contains_key(&key) {
                continue;
            }
            let next: Vec<Kiln> = if key.done {
                vec![]
            } else {
                (0..3)
                    .map(|i| {
                        let mut n = key.clone();
                        n.pull(i);
                        n.burnt = 0;
                        n
                    })
                    .collect()
            };
            todo.extend(next.clone());
            all.insert(key, next);
        }
        let mut far: HashMap<Kiln, u32> = all.keys().filter(|k| k.done).map(|k| (k.clone(), 0)).collect();
        for d in 1.. {
            let ring: Vec<Kiln> = all
                .iter()
                .filter(|(k, next)| !far.contains_key(k) && next.iter().any(|n| far.contains_key(n)))
                .map(|(k, _)| k.clone())
                .collect();
            if ring.is_empty() {
                break;
            }
            far.extend(ring.into_iter().map(|k| (k, d)));
        }
        assert_eq!(far.len(), all.len(), "a state with no way to finish");
        assert_eq!(far[&Kiln::default()], 6);
        assert!(all.keys().all(|k| k.done || k.pulls < BURNT));
        println!("kiln: {} states, at worst {} pulls from done", all.len(), far.values().max().unwrap());
        // Pulling the same damper for ever only ever burns loaves.
        let mut k = Kiln::default();
        for _ in 0..BURNT {
            k.pull(0);
        }
        assert_eq!(k, Kiln { burnt: 1, ..Kiln::default() });
    }

    #[test]
    fn one_set_of_ropes_lights_the_window_and_every_haul_can_be_undone() {
        let good: Vec<u8> = (0..16).filter(|r| Loft { ropes: *r, ..Loft::default() }.light().1).collect();
        assert_eq!(good, [ANSWER]);
        assert_eq!(mirrors().len(), 7);
        for r in 0..4 {
            assert!(mirrors().iter().any(|m| m.1 == r), "rope {r} turns nothing");
        }
        for ropes in 0..16 {
            for r in 0..4 {
                let mut l = Loft { ropes, ..Loft::default() };
                l.haul(r);
                l.haul(r);
                assert_eq!(l.ropes, ropes);
            }
            let mut l = Loft { ropes, ..Loft::default() };
            for r in 0..4 {
                if (ropes ^ ANSWER) >> r & 1 == 1 {
                    l.haul(r);
                }
            }
            assert!(l.done || ropes == ANSWER);
        }
    }

    // ------------------------------------------------------------ played with buttons
    fn at(m: usize, p: At, flags: &[usize]) -> Game {
        let mut g = Game::new(9, None);
        g.party = vec![Kin::new(1, 40)];
        g.flags[F_START] = true;
        for f in flags {
            g.flags[*f] = true;
        }
        (g.map, g.x, g.y, g.dir) = (m, p.0, p.1, UP);
        resume(&g.to_save())
    }

    fn resume(s: &str) -> Game {
        let mut g = Game::new(9, Some(&format!("{s}\ncorrie 1\n")));
        assert!(g.has_save(), "refused: {s}");
        g.drawing = false;
        press(&mut g, Pad::A);
        run(&mut g, 40);
        g
    }

    fn run(g: &mut Game, n: i32) {
        for _ in 0..n {
            g.tick(0);
        }
    }

    fn press(g: &mut Game, b: u16) {
        g.tick(b);
        g.tick(0);
    }

    /// Reads on until all is quiet, winning whatever battle comes up.
    fn read(g: &mut Game) {
        for _ in 0..6000 {
            if g.in_battle() {
                g.finish(Outcome::Won);
            }
            if g.idle() {
                return;
            }
            press(g, Pad::A);
        }
        panic!("still busy: {}", g.debug())
    }

    const KEYS: [u16; 4] = [Pad::DOWN, Pad::UP, Pad::LEFT, Pad::RIGHT];
    fn key(d: At) -> u16 {
        KEYS[[DOWN, UP, LEFT, RIGHT].iter().position(|k| delta(*k) == d).unwrap()]
    }

    fn walk(g: &mut Game, b: u16) {
        let from = (g.map, g.x, g.y);
        for _ in 0..40 {
            g.tick(b);
            if (g.map, g.x, g.y) != from {
                break;
            }
        }
        run(g, 16);
        for _ in 0..200 {
            if g.idle() || g.in_battle() {
                break;
            }
            g.tick(0);
        }
        read(g);
    }

    /// Every tile that can be walked to from here on this map, with the tile before it.
    fn reach(g: &Game, from: At) -> HashMap<At, At> {
        let (mut seen, mut q) = (HashMap::from([(from, from)]), VecDeque::from([from]));
        while let Some(p) = q.pop_front() {
            if p != from && matches!(g.here(g.map, p.0, p.1), Some(Warp(..))) {
                continue;
            }
            for d in 0..4 {
                let n = (p.0 + delta(d).0, p.1 + delta(d).1);
                if n.0 < 0
                    || n.1 < 0
                    || n.0 >= g.m().w()
                    || n.1 >= g.m().h()
                    || g.blocked(g.map, n.0, n.1)
                    || seen.contains_key(&n)
                {
                    continue;
                }
                seen.insert(n, p);
                q.push_back(n);
            }
        }
        seen
    }

    fn go(g: &mut Game, to: At) {
        let m = g.map;
        for _ in 0..200 {
            if g.map != m || (g.x, g.y) == to {
                return;
            }
            let r = reach(g, (g.x, g.y));
            let mut p = to;
            assert!(r.contains_key(&p), "no way from {:?} to {to:?} on {}", (g.x, g.y), g.m().name);
            while r[&p] != (g.x, g.y) {
                p = r[&p];
            }
            let d = (p.0 - g.x, p.1 - g.y);
            walk(g, key(d));
        }
        panic!("never got to {to:?}");
    }

    /// Goes next to something, faces it, and presses A.
    fn touch(g: &mut Game, to: At) {
        let r = reach(g, (g.x, g.y));
        let d = (0..4)
            .map(delta)
            .filter(|d| r.contains_key(&(to.0 - d.0, to.1 - d.1)))
            .min_by_key(|d| (to.0 - d.0 - g.x).abs() + (to.1 - d.1 - g.y).abs())
            .unwrap_or_else(|| panic!("can't touch {to:?}"));
        go(g, (to.0 - d.0, to.1 - d.1));
        for _ in 0..3 {
            g.tick(key(d));
        }
        run(g, 16);
        press(g, Pad::A);
    }

    fn find(g: &Game, f: impl Fn(&Ent) -> bool) -> At {
        let m = g.m();
        (0..m.h())
            .flat_map(|y| (0..m.w()).map(move |x| (x, y)))
            .find(|p| g.here(g.map, p.0, p.1).is_some_and(&f))
            .expect("not on this map")
    }

    fn keeper(g: &Game, k: usize) -> At {
        find(g, |e| matches!(e, Ent::Keeper(n, _) if *n == k))
    }

    fn solve(g: &mut Game) {
        match g.map {
            FROGWALK => {
                for (i, w) in WADES.iter().enumerate() {
                    assert!(gate_shut(g, PONDS[i].gate));
                    go(g, if i == 0 { (24, 7) } else { (11, 9) });
                    for q in *w {
                        let d = (q.0 - g.x, q.1 - g.y);
                        walk(g, key(d));
                    }
                    assert!(!gate_shut(g, PONDS[i].gate));
                    // Posy stands between the two ponds.
                    if i == 0 && !g.flags[POSY] {
                        let p = keeper(g, POSY);
                        touch(g, p);
                        read(g);
                    }
                }
            }
            KILNWAY => {
                for x in [6, 6, 8, 8, 6, 10] {
                    touch(g, (x, 9));
                    read(g);
                }
            }
            _ => {
                for r in 1..4 {
                    touch(g, CLEATS[r]);
                    read(g);
                }
            }
        }
    }

    /// Town, front door, and the tile the player is put on.
    fn town(w: usize) -> (usize, usize) {
        [(MOSS, FROGWALK), (KILN, KILNWAY), (SALT, ROPELOFT)][w]
    }

    fn door(g: &Game, to: usize, back: bool) -> At {
        let c = if back { '2' } else { '1' };
        find(g, |e| matches!(e, Warp(m, k, _) if *m == to && *k == c))
    }

    fn entrance(w: usize) -> At {
        [(30, 7), (8, 17), (4, 18)][w]
    }

    #[test]
    fn every_trial_plays_from_the_town_to_the_warden() {
        for w in 0..3 {
            let (out, trial) = town(w);
            let mut g = at(out, [(3, 9), (13, 3), (22, 8)][w], &[]);
            // The Warden sends newcomers to the trial, and doesn't fight.
            let who = keeper(&g, WARDENS[w]);
            touch(&mut g, who);
            for _ in 0..3000 {
                if g.idle() {
                    break;
                }
                assert!(!g.in_battle(), "fought without tapers");
                press(&mut g, Pad::A);
            }
            assert!(!g.flags[WARDENS[w]]);
            let d = door(&g, trial, false);
            go(&mut g, d);
            assert_eq!(g.map, trial, "went in by the front door");
            let last = *TRIALS[w].last().unwrap();
            let k = keeper(&g, last);
            assert!(
                !(0..4).map(delta).any(|d| reach(&g, (g.x, g.y)).contains_key(&(k.0 + d.0, k.1 + d.1))),
                "the last one is behind the puzzle"
            );
            for f in TRIALS[w] {
                if *f == if w == 0 { POSY } else { last } {
                    solve(&mut g);
                }
                if !g.flags[*f] {
                    let p = keeper(&g, *f);
                    touch(&mut g, p);
                    read(&mut g);
                }
                assert!(g.flags[*f], "{f}");
            }
            let d = find(&g, |e| matches!(e, Warp(_, k, _) if *k == ['I', 'g', 'e'][w]));
            go(&mut g, d);
            assert_eq!(g.map, out, "out at the back");
            // Straight up to the Warden, who fights now.
            let who = keeper(&g, WARDENS[w]);
            touch(&mut g, who);
            for _ in 0..3000 {
                if g.in_battle() {
                    break;
                }
                press(&mut g, Pad::A);
            }
            assert_eq!(g.arena().unwrap().b.foe, Foe::Keeper(WARDENS[w]));
            g.finish(Outcome::Won);
            read(&mut g);
            assert!(g.flags[WARDENS[w]]);
            // Another word brings the keepsake, once.
            let who = keeper(&g, WARDENS[w]);
            assert!(!g.flags[F_KEEPSAKE + w]);
            touch(&mut g, who);
            assert!(
                g.flags[F_KEEPSAKE + w] && resume(&g.to_save()).flags[F_KEEPSAKE + w],
                "kept before a word is read"
            );
            read(&mut g);
        }
    }

    #[test]
    fn nobody_is_ever_shut_in() {
        for w in 0..3 {
            let (_, trial) = town(w);
            let mut tried = HashSet::new();
            for solved in [false, true] {
                let mut g = at(trial, entrance(w), TRIALS[w]);
                if solved {
                    solve(&mut g);
                }
                let tiles = reach(&g, (g.x, g.y));
                assert!(!solved || tiles.len() > 60, "{}", tiles.len());
                // Wherever the game is closed, it opens with a way out, puzzle untouched, before and after the last
                // apprentice.
                for p in tiles.keys() {
                    if matches!(g.here(trial, p.0, p.1), Some(Warp(..))) || !tried.insert(*p) {
                        continue;
                    }
                    for flags in [TRIALS[w], &[]] {
                        let h = at(trial, *p, flags);
                        assert_eq!((h.map, h.x, h.y), (trial, p.0, p.1));
                        assert!(
                            reach(&h, *p).keys().any(|q| matches!(h.here(trial, q.0, q.1), Some(Warp(..)))),
                            "shut in at {p:?} on map {trial}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_warden_already_beaten_never_asks_for_tapers() {
        for w in 0..3 {
            let (out, _) = town(w);
            let mut g = at(out, [(3, 9), (13, 3), (22, 8)][w], &[WARDENS[w]]);
            let who = keeper(&g, WARDENS[w]);
            touch(&mut g, who);
            assert!(g.flags[F_KEEPSAKE + w], "the gift comes at the first word");
            read(&mut g);
            let coins = g.coins;
            touch(&mut g, who);
            read(&mut g);
            assert_eq!(g.coins, coins);
        }
    }

    // ------------------------------------------------------------ keepsakes
    #[test]
    fn keepsakes_do_what_the_page_says() {
        let all: Vec<usize> = (WHISTLE..=COAL).collect();
        let mut g = at(MOSS, (3, 9), &all);
        assert!(!crate::features::hooks::quiet(&g));
        let tap = |g: &mut Game, row: usize| {
            g.story.trials_home.row = row;
            let mut p = Pad::default();
            p.feed(Pad::A);
            page_keys(g, &p);
        };
        tap(&mut g, 0);
        assert!(crate::features::hooks::quiet(&g));
        assert_eq!((FEATURE.spare)(&g), 1);
        let wild = || Battle::under(Weather::Rain, Foe::Wild, vec![Kin::new(3, 20)], vec![Kin::new(6, 20)]);
        let (mut b, before) = (wild(), wild().warmth);
        ready(&mut g, &mut b);
        assert!(b.reveal && b.warmth == before * 115 / 100 && b.sky == Weather::Rain);
        // The glass: three taps for rain... then one battle, then nothing until a rest.
        for _ in 0..2 {
            tap(&mut g, 4);
        }
        assert_eq!(g.story.trials_home.sky, 2);
        let h = resume(&g.to_save());
        assert!(h.story.trials_home.sky == 2 && h.story.trials_home.whistle);
        let mut b = wild();
        ready(&mut g, &mut b);
        assert_eq!((b.sky, g.story.trials_home.spent, g.story.trials_home.sky), (Weather::Sun, true, 0));
        tap(&mut g, 4);
        assert_eq!(g.story.trials_home.sky, 0, "still resting");
        assert!(resume(&g.to_save()).story.trials_home.spent);
        g.ev.push_back(Ev::Heal);
        read(&mut g);
        assert!(!g.story.trials_home.spent);
        // Without them, nothing changes.
        let mut g = at(MOSS, (3, 9), &[]);
        let mut b = wild();
        ready(&mut g, &mut b);
        assert!(!b.reveal && b.warmth == before && (FEATURE.spare)(&g) == 0);
        for r in 0..6 {
            tap(&mut g, r);
        }
        assert!(g.idle() && !crate::features::hooks::quiet(&g) && g.story.trials_home.sky == 0);
    }

    #[test]
    fn the_bell_goes_home_from_open_country_only() {
        let mut g = at(MOSS, (3, 9), &[BELL]);
        let home = g.home;
        assert!(rings(&g));
        // Through the menus: the journal, its back page, down to the bell, A, and yes.
        press(&mut g, Pad::START);
        for _ in 0..5 {
            press(&mut g, Pad::DOWN);
        }
        press(&mut g, Pad::A);
        press(&mut g, Pad::A);
        press(&mut g, Pad::RIGHT);
        for _ in 0..2 {
            press(&mut g, Pad::DOWN);
        }
        press(&mut g, Pad::A);
        for _ in 0..400 {
            if (g.map, g.x, g.y) == home && g.idle() {
                break;
            }
            press(&mut g, Pad::A);
        }
        assert_eq!((g.map, g.x, g.y), home, "{}", g.debug());
        assert!(g.idle());
        for (m, p) in [(FROGWALK, entrance(0)), (KILNWAY, entrance(1)), (ROPELOFT, entrance(2))] {
            assert!(!rings(&at(m, p, &[BELL])));
        }
        // A climb only lasts while the player is on those stairs, so a save can't put one here.
        let mut g = at(MOSS, (3, 9), &[BELL]);
        g.flags[246] = true;
        assert!(!rings(&g));
    }

    #[test]
    fn the_save_line_survives_anything() {
        let mut g = at(MOSS, (3, 9), &[GLASS]);
        assert!(!g.to_save().contains("keepsakes"), "nothing to say, nothing said");
        g.story.trials_home.sky = 5;
        let s = g.to_save();
        assert!(s.contains("keepsakes 0 0 5\n"), "{s}");
        for (line, sky) in [
            ("keepsakes 0 0 99", 0),
            ("keepsakes", 0),
            ("keepsakes x y z", 0),
            ("keepsakes 1 1 -3", 0),
            ("keepsakes 1 0 5 7 7", 5),
        ] {
            assert_eq!(resume(&s.replace("keepsakes 0 0 5", line)).story.trials_home.sky, sky, "{line}");
        }
    }

    #[test]
    fn words_fit_and_the_font_has_them() {
        let sky = SKIES.map(sky_name);
        for w in sky {
            assert!(text_w(&format!("A: choose the next sky   Now: {w}")) <= 304, "{w}");
        }
        for k in KEEPSAKES {
            for s in [k.1, k.2] {
                assert!(wrap(s, 284).len() <= 2, "{s}");
            }
        }
        for t in [
            "Try the pad with only one neighbour.",
            "Bogbaron joins in, and hops aside!",
            "A light in the window! The net goes up.",
            "A whisper from above: \"Try the yellow lantern!\"",
        ] {
            assert!(text_w(t) <= 300, "{t}");
        }
        assert!(include_str!("trials_home.rs").is_ascii());
    }
}
