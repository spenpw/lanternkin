//! Field skills: what kin can do outside battle. Pruning, shining, crumbling, flying and swimming.
//!
//! A skill is learned once, by the player, from a Warden whose beacon has just been lit (`WARDENS`). After that any kin
//! that suits it can do it, and it never takes up a battle move. `suits` works that out from a kin's types and build,
//! so new kin need nothing. Somebody in the same village (`LESSONS`) reminds people how it goes, teaches it to anyone
//! whose save is from before the Wardens did, and gives a kin to anyone who has none that can do it.
//!
//! The road on from each beacon needs what was just learned: `ROADS`, and the gap in the causeway (`F_GAP`). These
//! stand on ground that used to be open, so for a beacon that was lit before there were any, `settle` clears them on
//! loading.
//!
//! To add something to open: draw a marker over a wall, tree or water tile and give it an `Ent::Nook` with the next
//! free number. Rules, all checked by `tests/skills.rs`:
//! - Only solid tiles may become nooks or new ground, so an old save never wakes up inside a hedge.
//! - Nothing a skill opens may lead past fog, a Warden or a keeper's line of sight that the road would not lead past.
//! - Nobody can be stranded: hedges and rocks stay open for good, and anyone cut off from every way out is always
//!   offered driftwood, or finds that the rock gives way from their side.
//! - Water carries you only where `WATERS` lists the map, and only once its light is back.
pub mod art;
use crate::battle::{Foe, Kin};
use crate::data::*;
use crate::engine::audio::Sfx;
use crate::game::{Ev, Game, Go};
use crate::world::maps::*;

pub const PRUNE: usize = 0;
pub const SHINE: usize = 1;
pub const CRUMBLE: usize = 2;
pub const FLY: usize = 3;
pub const SWIM: usize = 4;
pub const N_SKILLS: usize = 5;
/// Set once each skill is learned: 164 to 168.
pub const F_SKILL: usize = 164;
/// The sea has the middle of the causeway. Set as Marlo teaches swimming and unset at the winch, so saves from before
/// never see it.
pub const F_GAP: usize = 169;
/// Room in the save for this many nooks.
pub const N_NOOKS: usize = 96;

pub struct Skill {
    pub name: &'static str,
    pub who: &'static str,
    pub how: &'static str,
}
pub const SKILLS: [Skill; N_SKILLS] = [
    Skill {
        name: "Prune",
        who: "A Moss kin could, or one with claws or antlers.",
        how: "Clears overgrown paths. Face one and press A.",
    },
    Skill {
        name: "Shine",
        who: "A Glow, Ember or Spark kin could, or one that carries a lamp.",
        how: "Brightens caves, and clears the deepest dark.",
    },
    Skill {
        name: "Crumble",
        who: "A Stone kin could, or one that is big and heavy.",
        how: "Breaks cracked rocks. Face one and press A.",
    },
    Skill {
        name: "Fly",
        who: "A Gale kin could, or one with wings, if it's big enough to carry you.",
        how: "Pick a village you know on the map and press A.",
    },
    Skill {
        name: "Swim",
        who: "A Tide kin could, as long as it isn't an Ember one too. So could a fish or a frog.",
        how: "Carries you over water. Face it and press A.",
    },
];

#[derive(Clone, Copy)]
pub enum Thing {
    /// In the way until this skill clears it.
    Snag(usize),
    /// A treasure in a place that skills lead to.
    Find(&'static [Prize]),
}

/// Who teaches what: map, marker, the flag that makes them ready to, the skill, and what they say.
/// Then the kin they give to anyone who has none to do it with, and what they say about that.
pub struct Lesson {
    pub map: usize,
    pub who: char,
    pub after: usize,
    pub skill: usize,
    pub says: &'static str,
    pub spare: Option<(u16, u8, &'static str)>,
}
pub const LESSONS: [Lesson; N_SKILLS] = [
    Lesson {
        map: MOSS,
        who: '5',
        after: F_BEACON,
        skill: PRUNE,
        says: "The light's back, and so are the brambles. They had the run of the place while nobody could see \
            them.\n\
            A Moss kin can talk a hedge into moving over, and anything with claws or antlers can give it a trim. \
            Here's how you ask.",
        spare: Some((
            6,
            9,
            "Nobody to prune with? Take my Thistlepip. It's been trimming my roses into shapes I can't explain to \
            visitors.",
        )),
    },
    Lesson {
        map: MOSS,
        who: '6',
        after: F_BEACON,
        skill: SHINE,
        says: "The fog's gone from the east road! But there are corners of Cinder Hollow so dark that a lantern only \
            annoys them.\n\
            A Glow, Ember or Spark kin can shine right through. You just have to ask it nicely. Like this.",
        spare: Some((
            12,
            9,
            "Nothing bright to walk with? This Ashlet hatched in my campfire, and it's bored of me. It shines \
            beautifully.",
        )),
    },
    Lesson {
        map: KILN,
        who: '5',
        after: F_BEACON + 1,
        skill: CRUMBLE,
        says: "The Kiln Light! I can see what I'm mining at last. Now, a stone with a crack in it is a door that \
            doesn't know it yet.\n\
            Stone kin can crumble one, and so can anything big and heavy. Tap, listen, stand well back. Try it on \
            the one down by the south wall.",
        spare: Some((
            19,
            13,
            "Nobody strong enough? Borrow my Druzel, then. Keep it, even. It's already eaten the good chairs.",
        )),
    },
    Lesson {
        map: KILN,
        who: '6',
        after: F_BEACON + 1,
        skill: FLY,
        says: "With the light on, you can see the rooftops from the air again! My Ashlet can't fly, bless him. He \
            only falls.\n\
            But Gale kin can, and big ones with wings. Look at your map, pick a village you've been to, and hold on \
            to your hat.",
        spare: None,
    },
    Lesson {
        map: SALT,
        who: '6',
        after: F_BEACON + 2,
        skill: SWIM,
        says: "Three years I've sat by this water, and nobody dared put a toe in it. The Hush lay right on top. Look \
            at it sparkle now!\n\
            Any Tide kin will carry you. Let it find its own pace, and keep your elbows in. There's more out there \
            than you'd think.",
        spare: Some((
            10,
            14,
            "No swimmers? Then take this Rillet. It follows me home every evening, and I live in one room.",
        )),
    },
];

/// What each Warden says and does once their beacon burns: a word first, then for each skill what they say, whose kin
/// shows it, and the skill itself, then a last word. Someone who lit the beacon before there were lessons only hears
/// `late`.
pub struct Warden {
    pub keeper: usize,
    pub first: &'static str,
    pub shows: [Option<(&'static str, u16, usize)>; 2],
    pub last: &'static str,
    pub late: &'static str,
}
pub const WARDENS: [Warden; 3] = [
    Warden {
        keeper: 2,
        first: "Look at that. Green, all the way down to the frogs. I'd stopped believing in green.",
        shows: [
            Some((
                "Brambles have swallowed the east road, though, and they won't move for shouting. I've tried \
                shouting.\n\
                They'll listen to kin. Watch my Thistlepip.",
                6,
                PRUNE,
            )),
            Some((
                "And this is Wick. Wick is a night light. I'm a grown Warden and I sleep with a night light, and now \
                you know.\n\
                There's a dark in Cinder Hollow that no lantern can touch. Wick can, and so can anything bright.",
                16,
                SHINE,
            )),
        ],
        last: "Prune for the road, Shine for the hollow, and Kilnrow on the far side. I'll stay and mind the lamp. \
            The hill doesn't scare me any more. ...Hardly.",
        late: "You lit my lamp, and I let you walk off without a lesson. I was busy crying. Here.",
    },
    Warden {
        keeper: 5,
        first: "There she burns. Now, the south road. Half the cliff came down on it the winter this light went out, \
            and I've glared at it every morning since.",
        shows: [
            Some((
                "Glaring doesn't work on stone. But every rock has a crack, and a crack is an invitation. Pewterpup, \
                show them.",
                34,
                CRUMBLE,
            )),
            Some((
                "One more. From up here you can see every village with its lamps lit. So can anything with wings.\n\
                Nana Tallow taught me my letters. She shouldn't hear about this from a bread cart. Fly home and tell \
                her yourself.",
                160,
                FLY,
            )),
        ],
        last: "Crumble for the road, Fly for your Nana. Then the shore, and Marlo. Go gently with Marlo.",
        late: "You left in a hurry last time, with half of what I owed you. Stand still and burn quietly for a moment.",
    },
    Warden {
        keeper: 8,
        first: "She'll see that. Wherever she is, she'll see that.\n\
            You'll be wanting the old causeway. The sea took the middle of it the night my sister sailed, and I \
            never mended it. I told myself nobody ought to go out there.",
        shows: [
            Some(("I was wrong. I taught her to swim, so I can teach you. In you get, Weirwyrm.", 11, SWIM)),
            None,
        ],
        last: "Go north, and swim the gap. On the far side there's a winch that draws new planks across, if the salt \
            hasn't eaten it.\n\
            Keep to the old posts. The Hush still has the rest of that water.",
        late: "I never thanked you properly. I'm not good at it. I'm good at swimming, so have that instead.",
    },
];

/// Something across the main road, by its nook: the skill it needs, and why it is there.
pub struct Road {
    pub nook: usize,
    pub map: usize,
    pub skill: usize,
    pub what: &'static str,
}
pub const ROADS: [Road; 3] = [
    Road {
        nook: 48,
        map: MOSS,
        skill: PRUNE,
        what: "Brambles have swallowed the whole east road. With nobody about in the fog, they grew exactly as they \
            pleased.",
    },
    Road {
        nook: 49,
        map: CAVE,
        skill: SHINE,
        what: "The Hush left some of its dark down here, and it has made itself at home. Your lantern won't go in.",
    },
    Road {
        nook: 50,
        map: KILN,
        skill: CRUMBLE,
        what: "Half the cliff is lying on the south road. Three winters of fog got into the stone. The biggest rock \
            is cracked right through.",
    },
];
/// Two more numbers in the same row of the save: Nana Tallow has been told, and which of the three Wardens have taught
/// what they know.
pub const N_NANA: usize = 52;
pub const N_TAUGHT: usize = 53;
const HUSH_WATER: &str = "The Hush lies low on this water. No kin will swim here until the light is back.";
const GAP: &str = "The sea has taken the middle of the causeway. Only a few old posts still stand.";

/// The winch on the far side of the gap: a way back for anyone, whatever state their kin are in.
pub static WINCH: crate::world::maps::Thing = crate::world::maps::Thing {
    solid: true,
    draw: crate::features::skills::art::winch,
    act: |g, _| {
        if !g.flags[F_GAP] {
            return g.say("The winch has done its work. The planks are down, and they'll hold.");
        }
        g.flags[F_GAP] = false;
        g.synth.sfx(Sfx::Thud);
        g.say(
            "You lean on the old winch. It groans, thinks about it, and turns.\n\
            New planks rattle out across the gap, one by one. The causeway is whole again!",
        );
        g.autosave();
    },
};
/// The snapped ends of the planks, and the mended stretch itself, which needs no drawing.
pub static STUMPS: crate::world::maps::Thing =
    crate::world::maps::Thing { solid: false, draw: crate::features::skills::art::stumps, act: |_, _| {} };
pub static PLANKS: crate::world::maps::Thing =
    crate::world::maps::Thing { solid: false, draw: |_, _, _, _| {}, act: |_, _| {} };

/// For a save that lit a beacon before its Warden taught anything: the road on from it was open, and stays open.
pub(crate) fn settle(g: &mut Game) {
    for n in 0..3 {
        if g.flags[F_BEACON + n] && !g.cleared[N_TAUGHT + n] {
            for r in &ROADS {
                if taught_by(r.skill) == n {
                    g.cleared[r.nook] = true;
                }
            }
        }
    }
}
/// Which Warden teaches a skill.
pub fn taught_by(skill: usize) -> usize {
    WARDENS
        .iter()
        .position(|w| w.shows.iter().flatten().any(|s| s.2 == skill))
        .expect("every skill is taught")
}

/// Water that can be swum, and the kin met on it as (kind, how common). They are as strong as the wild kin ashore.
pub const WATERS: &[(usize, &[(usize, u32)])] = &[
    (WICK, &[]),
    (MOSS, &[]),
    (SALT, &[]),
    (LOW, &[]),
    (CIDER, &[]),
    (FERN, &[(59, 12), (110, 8)]),
    (DOWNS, &[(110, 12), (59, 10)]),
    (WHISPER, &[(10, 12), (59, 8), (92, 6)]),
    (CAVE, &[(10, 12), (45, 8), (92, 8)]),
    (GROTTO, &[(45, 12), (142, 12), (92, 8)]),
    (VAULT, &[(152, 12), (203, 8), (93, 10), (143, 4)]),
    (SHORE, &[(142, 14), (149, 10), (153, 10), (144, 8), (185, 3)]),
    (FELL, &[(11, 8), (60, 10), (142, 8)]),
    (MARSH, &[(190, 12), (195, 8), (60, 8)]),
    (RIME, &[(81, 12), (210, 10), (152, 6)]),
    (FLATS, &[(185, 12), (93, 10), (22, 8)]),
    (NIGHT, &[(190, 12), (195, 10), (145, 6)]),
    (STAR, &[(204, 12), (143, 4), (148, 8)]),
];
/// Where you land, and the only places flying goes: just outside the door of each village's hearth.
pub const VILLAGES: [(usize, char); 5] = [(WICK, '2'), (MOSS, '2'), (KILN, '2'), (SALT, '2'), (LOW, '5')];

// ---------------------------------------------------------------- who can do what
/// Whether a kin suits a skill, from its types and the way it is built.
pub fn suits(sp: usize, skill: usize) -> bool {
    let s = &SPECIES[sp];
    let (recipe, size) = crate::kin::art::build_of(sp);
    let plan = recipe.split(' ').next().unwrap_or("");
    let has = |l: &[&str]| recipe.split(' ').any(|f| l.contains(&f));
    let is = |t: Ty| s.types().contains(&t);
    match skill {
        PRUNE => {
            is(Ty::Moss)
                || ["prowl", "stag", "crab", "hermit"].contains(&plan)
                || has(&["antler", "horn", "tusk", "nub"])
        }
        SHINE => {
            is(Ty::Glow) || is(Ty::Ember) || is(Ty::Spark) || has(&["lamp", "droplamp", "lantern", "lure", "angler"])
        }
        CRUMBLE => is(Ty::Stone) || ["hulk", "brute", "golem", "menhir"].contains(&plan) || has(&["club"]),
        // A brick oven has wings, but no illusions.
        FLY => {
            size >= 0.82
                && !has(&["oven"])
                && (is(Ty::Gale)
                    || ["bird", "flyer", "moth", "owl", "bee", "heron", "kite", "glider"].contains(&plan)
                    || has(&["bat", "wing", "gauze"]))
        }
        SWIM => {
            !is(Ty::Ember) && is(Ty::Tide)
                || (["fish", "gemfish", "whale", "frog", "newt"].contains(&plan) && !(is(Ty::Ember) && is(Ty::Stone)))
        }
        _ => false,
    }
}
pub fn skills_of(sp: usize) -> Vec<usize> {
    (0..N_SKILLS).filter(|&k| suits(sp, k)).collect()
}

// ---------------------------------------------------------------- places
/// Water, or somewhere that is water for part of the story. `Game::wet` knows which it is now.
pub fn swimmable(map: usize, x: i32, y: i32) -> bool {
    (MAPS[map].tile(x, y) == '~' || matches!(MAPS[map].ent(x, y), Some(Ent::If(_, '~', _))))
        && WATERS.iter().any(|w| w.0 == map)
}
/// Whether somebody could be here in a save: on dry ground, or out on the water.
pub fn stands(map: usize, x: i32, y: i32) -> bool {
    !solid(MAPS[map].tile(x, y)) || swimmable(map, x, y)
}
pub fn lives_in_water(map: usize, sp: usize) -> bool {
    WATERS.iter().any(|w| w.0 == map && w.1.iter().any(|k| k.0 == sp))
}
pub fn landing(map: usize) -> Option<(i32, i32)> {
    VILLAGES.iter().find(|v| v.0 == map).and_then(|v| MAPS[map].find(v.1)).map(|(x, y)| (x, y + 1))
}
/// Nobody takes off under a roof, underground, or from the middle of a puzzle.
pub fn open_sky(map: usize) -> bool {
    !matches!(MAPS[map].biome, Biome::Indoor | Biome::Cave | Biome::Tower)
        && !MAPS[map].ents.iter().any(|e| matches!(e.2, Ent::Piece(_)))
}

pub enum Act {
    /// Number, tile, helper in the party (none if it simply gives way), frame.
    Clear(usize, (i32, i32), Option<usize>, i32),
    Wade(i32, i32),
    /// Village, helper, frame.
    Fly(usize, usize, i32),
    Learn(usize),
    /// A Warden's own kin shows how: which, the skill, from where to where, frame.
    Demo(u16, usize, [(i32, i32); 2], i32),
}
pub(crate) const SMASH: i32 = 22;
const CLEARED: i32 = 58;
const DEMO: i32 = 84;
pub(crate) const FLIGHT: i32 = 190;

/// How skills meet the rest of the game. `game.rs` calls these.
impl Game {
    pub fn knows(&self, skill: usize) -> bool {
        self.flags[F_SKILL + skill]
    }
    /// The first kin in the party that suits a skill. Err holds one that would, if it weren't worn out.
    pub fn helper(&self, skill: usize) -> Result<usize, Option<usize>> {
        let mut able = (0..self.party.len()).filter(|&i| suits(self.party[i].sp as usize, skill));
        let first = able.clone().next();
        able.find(|&i| self.party[i].alive()).ok_or(first)
    }
    /// Water to swim in, at this point in the story.
    pub fn wet(&self, map: usize, x: i32, y: i32) -> bool {
        self.tile(map, x, y) == '~' && WATERS.iter().any(|w| w.0 == map)
    }
    pub fn afloat(&self) -> bool {
        self.wet(self.map, self.x, self.y)
    }
    /// How far a Warden's demonstration has got, for the screenshot gallery.
    pub fn demo(&self) -> Option<i32> {
        if let Some(Ev::Skill(Act::Demo(.., t))) = self.ev.front() {
            Some(*t)
        } else {
            None
        }
    }
    fn gap(&self, x: i32, y: i32) -> bool {
        self.flags[F_GAP] && matches!(self.m().ent(x, y), Some(Ent::If(_, '~', _)))
    }
    /// Out on the water already, and there is more of it that way. In the gap, only the line of old posts is free of
    /// the Hush.
    pub fn paddles(&self, x: i32, y: i32) -> bool {
        self.afloat()
            && self.wet(self.map, x, y)
            && (!self.gap(self.x, self.y) || self.gap(x, y) || self.flags[self.m().lit_by])
    }
    /// Something that explains itself when walked into, as fog does.
    pub(crate) fn across_the_road(&self, x: i32, y: i32) -> bool {
        match self.m().ent(x, y) {
            Some(Ent::Nook(i, _)) => !self.cleared[*i] && ROADS.iter().any(|r| r.nook == *i),
            _ => self.gap(x, y) || self.gap(self.x, self.y) && self.wet(self.map, x, y),
        }
    }
    /// No door, road or jetty can be walked to from here.
    pub fn cut_off(&self) -> bool {
        let (mut seen, mut q) = (vec![(self.x, self.y)], vec![(self.x, self.y)]);
        while let Some(p) = q.pop() {
            for d in 0..4 {
                let n = (p.0 + delta(d).0, p.1 + delta(d).1);
                if seen.contains(&n) || self.blocked(self.map, n.0, n.1) {
                    continue;
                }
                if matches!(self.m().ent(n.0, n.1), Some(Ent::Warp(..))) {
                    return false;
                }
                seen.push(n);
                q.push(n);
            }
        }
        true
    }
    /// The lesson somebody standing here is ready to give.
    pub(crate) fn lesson(&self, x: i32, y: i32) -> Option<&'static Lesson> {
        let c = self.m().raw(x, y);
        LESSONS
            .iter()
            .find(|l| l.map == self.map && l.who == c && self.flags[l.after] && !self.knows(l.skill))
    }
    /// The villager standing here, if they have a kin to give: nobody the player owns could do what they teach.
    fn spare(&self, x: i32, y: i32) -> Option<&'static Lesson> {
        let c = self.m().raw(x, y);
        LESSONS.iter().find(|l| {
            l.map == self.map
                && l.who == c
                && l.spare.is_some()
                && self.flags[l.after]
                && self.knows(l.skill)
                && !self.party.iter().chain(&self.lodge).any(|k| suits(k.sp as usize, l.skill))
        })
    }
    /// The Warden standing here, if their beacon burns and they still have something to teach.
    fn owing(&self, x: i32, y: i32) -> Option<usize> {
        let Some(Ent::Keeper(k, _)) = self.here(self.map, x, y) else { return None };
        WARDENS.iter().enumerate().position(|(n, w)| {
            w.keeper == *k
                && self.flags[F_BEACON + n]
                && !self.cleared[N_TAUGHT + n]
                && w.shows.iter().flatten().any(|s| !self.knows(s.2))
        })
    }
    /// A villager with a skill to teach or a kin to give, right now.
    pub(crate) fn offers(&self, x: i32, y: i32) -> bool {
        self.lesson(x, y).is_some() || self.spare(x, y).is_some()
    }
    /// Whether whoever stands here has something new to do with skills.
    pub(crate) fn beckons(&self, x: i32, y: i32) -> bool {
        self.lesson(x, y).is_some_and(|l| !self.cleared[N_TAUGHT + taught_by(l.skill)])
            || self.spare(x, y).is_some()
            || self.owing(x, y).is_some()
    }
    /// A Warden has just been beaten, and their beacon is about to burn. Whatever this decides is decided at once: the
    /// skills count as learned if the game closes before the end, see `Game::to_save`.
    pub(crate) fn warden_teaches(&mut self, n: usize) {
        self.cleared[N_TAUGHT + n] = true;
        if n == 2 {
            self.flags[F_GAP] = true;
        }
        self.wardens_scene(n, WARDENS[n].first, WARDENS[n].last);
    }
    fn wardens_scene(&mut self, n: usize, first: &str, last: &str) {
        let w = &WARDENS[n];
        let name = KEEPERS[w.keeper].name;
        self.say(&format!("{name}: {first}"));
        // Beside the Warden, on whichever side nobody is standing.
        let at = self
            .m()
            .ents
            .iter()
            .find(|e| matches!(e.2, Ent::Keeper(k, _) if k == w.keeper))
            .and_then(|e| self.m().find(e.0));
        for &(says, sp, skill) in w.shows.iter().flatten() {
            if self.knows(skill) {
                continue;
            }
            self.say(&format!("{name}: {says}"));
            if let Some((x, y)) = at {
                // A swimmer heads for the water, if there is any near.
                let sea = (2..6).find(|&d| skill == SWIM && self.wet(self.map, x + d, y));
                let side = sea.unwrap_or(if (self.x, self.y) == (x + 1, y) { -1 } else { 1 });
                self.ev.push_back(Ev::Skill(Act::Demo(sp, skill, [(x, y), (x + side, y)], 0)));
            }
            self.ev.push_back(Ev::Skill(Act::Learn(skill)));
        }
        if !last.is_empty() {
            self.say(&format!("{name}: {last}"));
        }
    }
    /// What A does in front of anything to do with skills. False if there is nothing of the kind here.
    pub(crate) fn field_skill(&mut self, x: i32, y: i32) -> bool {
        if let Some(l) = self.lesson(x, y) {
            self.say(l.says);
            self.ev.push_back(Ev::Skill(Act::Learn(l.skill)));
            return true;
        }
        if let Some(&Lesson { spare: Some((sp, lvl, says)), .. }) = self.spare(x, y) {
            self.say(says);
            if self.party.len() >= 6 {
                self.say(
                    "You've a full party already, so it'll wait for you at the hearth lodge. Ask at any hearth to \
                    swap.",
                );
            }
            self.ev.push_back(Ev::Join(sp, lvl));
            return true;
        }
        if let Some(n) = self.owing(x, y) {
            // A move of theirs, if that is still owed too.
            if let Some(e) = self.here(self.map, x, y) {
                self.lesson_gift(e);
            }
            self.wardens_scene(n, WARDENS[n].late, "");
            return true;
        }
        if self.wet(self.map, x, y) {
            if !self.afloat() {
                return self.shore(x, y);
            }
            if !self.paddles(x, y) {
                self.say("The Hush still lies thick on the open water. Your kin keeps close to the old posts.");
                return true;
            }
        }
        let Some(&Ent::Nook(id, t)) = self.m().ent(x, y) else { return false };
        if self.cleared[id] {
            return false;
        }
        match t {
            Thing::Find(loot) => {
                self.cleared[id] = true;
                for p in loot {
                    self.ev.push_back(match *p {
                        Prize::Item(it, n) => Ev::Give(it, n),
                        Prize::Charm(c) => Ev::Charm(c),
                    });
                }
            }
            Thing::Snag(k) => {
                let road = ROADS.iter().find(|r| r.nook == id);
                let what = if let Some(r) = road {
                    r.what
                } else {
                    match k {
                        PRUNE => "Brambles have grown right across the way.",
                        SHINE => "The dark here is old and thick. Your lantern won't go in.",
                        _ => "A great stone, cracked right through.",
                    }
                };
                let how = match k {
                    PRUNE => "prune it back",
                    SHINE => "shine a way through",
                    _ => "crumble it",
                };
                if self.cut_off() {
                    self.say(match k {
                        PRUNE => "From this side, the brambles pull apart easily.",
                        SHINE => "From this side, the dark just sighs and thins away.",
                        _ => "From this side, one good push is enough.",
                    });
                    self.ev.push_back(Ev::Skill(Act::Clear(id, (x, y), None, 0)));
                } else if !self.knows(k) {
                    let s = self.ask_whom(k);
                    self.say(&format!("{what}\n{s}"));
                } else {
                    match self.helper(k) {
                        Ok(i) => self.ev.push_back(Ev::Ask(
                            format!("{what}\nAsk {} to {how}?", self.party[i].name()),
                            vec![Ev::Skill(Act::Clear(id, (x, y), Some(i), 0))],
                        )),
                        Err(e) => self.no_helper(what, k, e),
                    }
                }
            }
        }
        true
    }
    fn no_helper(&mut self, what: &str, skill: usize, tired: Option<usize>) {
        self.say(&match tired {
            Some(i) => {
                format!("{what}\n{} could help, but it needs a rest first. Any hearth will do.", self.party[i].name())
            }
            None => format!("{what}\n{}", self.whom_to_bring(skill)),
        });
    }
    /// Who teaches a skill, for someone who hasn't learned it.
    fn ask_whom(&self, skill: usize) -> String {
        let (l, w) = (
            LESSONS.iter().find(|l| l.skill == skill).expect("every skill is taught"),
            KEEPERS[WARDENS[taught_by(skill)].keeper].name,
        );
        if self.flags[l.after] {
            format!("{w} or somebody else in {} can show you a way.", MAPS[l.map].name)
        } else {
            format!("{w} in {} would know a way, if that beacon were burning.", MAPS[l.map].name)
        }
    }
    /// Where a helper is to be had, for someone with none in the party.
    fn whom_to_bring(&self, skill: usize) -> String {
        if let Some(k) = self.lodge.iter().find(|k| suits(k.sp as usize, skill)) {
            return format!("{} could help, but it's at the hearth lodge. Ask at any hearth to swap.", k.name());
        }
        let l = LESSONS.iter().find(|l| l.skill == skill).expect("every skill is taught");
        format!(
            "None of your kin can help here. {}{}",
            SKILLS[skill].who,
            if l.spare.is_some() {
                format!(" Somebody in {} has one to spare.", MAPS[l.map].name)
            } else {
                String::new()
            }
        )
    }
    /// At the water's edge.
    fn shore(&mut self, x: i32, y: i32) -> bool {
        let wade = || vec![Ev::Skill(Act::Wade(x, y))];
        let gap = self.gap(x, y);
        let calm = gap || self.flags[self.m().lit_by];
        if let Ok(i) = self.helper(SWIM).and_then(|i| if self.knows(SWIM) && calm { Ok(i) } else { Err(None) }) {
            self.ev.push_back(Ev::Ask(
                format!(
                    "{} Swim {} on {}?",
                    if gap { GAP } else { "The water is cold and clear." },
                    if gap { "across" } else { "out" },
                    self.party[i].name()
                ),
                wade(),
            ));
        } else if gap && self.y < y {
            self.say(
                "The sea has taken the middle of the causeway. But there's an old winch here, right beside the posts.",
            );
        } else if gap && !self.knows(SWIM) {
            let s = self.ask_whom(SWIM);
            self.say(&format!("{GAP}\n{s}"));
        } else if self.cut_off() {
            self.ev.push_back(Ev::Ask(
                "There's no way off here on foot. But a driftwood log bumps against the shore, as if it had been \
                sent. Climb on?"
                    .into(),
                wade(),
            ));
        } else if !self.knows(SWIM) {
            return false;
        } else if !calm {
            self.say(HUSH_WATER);
        } else {
            let e = self.helper(SWIM).err().flatten();
            self.no_helper(if gap { GAP } else { "The water is cold and clear." }, SWIM, e);
        }
        true
    }
    pub(crate) fn skill_act(&mut self, a: Act, skip: bool) {
        match a {
            Act::Learn(k) => {
                self.flags[F_SKILL + k] = true;
                self.synth.sfx(Sfx::Level);
                let now = match self.helper(k) {
                    Ok(i) | Err(Some(i)) => format!("{} can do it already!", self.party[i].name()),
                    Err(None) => format!("None of your kin can do it yet. {}", SKILLS[k].who),
                };
                self.open(
                    &format!("You learned to ask kin to {}! {}\n{now}", SKILLS[k].name.to_lowercase(), SKILLS[k].how),
                    None,
                );
                self.autosave();
            }
            Act::Demo(sp, k, at, t) => {
                if t == 0 {
                    self.synth.sfx(Sfx::Flicker);
                }
                if t == SMASH {
                    self.synth.sfx(match k {
                        PRUNE | FLY => Sfx::Puff,
                        SHINE => Sfx::Chime,
                        SWIM => Sfx::Splash,
                        _ => Sfx::Thud,
                    });
                }
                if t < DEMO && !(skip && t > SMASH) {
                    self.ev.push_front(Ev::Skill(Act::Demo(sp, k, at, t + 1)));
                }
            }
            Act::Clear(id, at, who, t) => {
                if t == 0 {
                    self.synth.sfx(Sfx::Flicker);
                }
                if t == SMASH {
                    self.cleared[id] = true;
                    let Some(Ent::Nook(_, Thing::Snag(k))) = self.m().ent(at.0, at.1) else {
                        return;
                    };
                    self.synth.sfx(match *k {
                        PRUNE => Sfx::Puff,
                        SHINE => Sfx::Chime,
                        _ => Sfx::Thud,
                    });
                }
                if t < CLEARED {
                    self.ev.push_front(Ev::Skill(Act::Clear(id, at, who, t + 1)));
                } else {
                    self.autosave();
                }
            }
            Act::Wade(x, y) => {
                self.synth.sfx(Sfx::Splash);
                self.glide(x, y);
            }
            Act::Fly(to, who, t) => {
                if t == 0 {
                    self.synth.sfx(Sfx::Puff);
                }
                if t < FLIGHT && !(skip && t > 20) {
                    return self.ev.push_front(Ev::Skill(Act::Fly(to, who, t + 1)));
                }
                // The last frame stays up while the screen fades.
                self.ev.push_front(Ev::Skill(Act::Fly(to, who, t)));
                let (x, y) = landing(to).expect("checked by tests");
                self.fade_to(Go::Warp(to, x, y, DOWN));
            }
        }
    }
    /// Called on every arrival: a flight is over, and a kin that shines says so.
    pub(crate) fn arrived(&mut self, new: bool) {
        if matches!(self.ev.front(), Some(Ev::Skill(Act::Fly(..)))) {
            self.ev.pop_front();
            if self.map == WICK {
                self.nana();
            }
        }
        if let (true, true, Some(i)) = (new, self.m().dark, self.shining()) {
            self.toast = (150, format!("{} lights the way.", self.party[i].name()));
        }
    }
    /// The first flight home with news of the Kiln Light.
    fn nana(&mut self) {
        if self.cleared[N_NANA] || !self.flags[F_BEACON + 1] {
            return;
        }
        self.cleared[N_NANA] = true;
        self.say(
            "Nana Tallow: I saw you coming over the roofs! I was out on the step before you'd landed, knees and all.",
        );
        self.say(if self.flags[F_BEACON + 2] {
            "Nana Tallow: Flying home just to say hello. Sable's idea, was it? Always lovely manners. Never could \
            sit still for spelling."
        } else {
            "Nana Tallow: Two lights, and you flew home to tell me! Sable's idea, was it? Always lovely manners. \
            Never could sit still for spelling.\n\
            The Salt Light's next, then. Poor Marlo. Three years, and nobody to share a pot of honey with."
        });
        self.say("Nana Tallow: Here, take this with you. And land on the grass next time, love, not the washing.");
        self.ev.push_back(Ev::Give(HONEY, 3));
    }
    fn shining(&self) -> Option<usize> {
        if self.knows(SHINE) {
            self.helper(SHINE).ok()
        } else {
            None
        }
    }
    /// How far you can see in the dark.
    pub(crate) fn lamp(&self) -> f32 {
        if self.shining().is_some() {
            128.0
        } else {
            74.0
        }
    }

    /// A step on the water: now and then somebody swims up to say hello.
    pub(crate) fn bob(&mut self) {
        let kin = WATERS.iter().find(|w| w.0 == self.map).map_or(&[][..], |w| w.1);
        if self.grace >= 0
            || crate::story::quiet(self)
            || kin.is_empty()
            || !self.party.iter().any(|k| k.alive())
            || !self.rng.pct(7)
        {
            return;
        }
        let mut r = self.rng.below(kin.iter().map(|k| k.1).sum());
        let sp = kin
            .iter()
            .find(|k| {
                if r < k.1 {
                    true
                } else {
                    r -= k.1;
                    false
                }
            })
            .expect("within the total")
            .0;
        let (lo, hi) = self.m().lvls;
        let l = lo + self.rng.below((hi - lo + 1) as u32) as u8;
        self.synth.sfx(Sfx::Alert);
        let k = Kin::wild(sp as _, l, &mut self.rng);
        self.fade_to(Go::Fight(Foe::Wild, vec![k]));
    }

    // ------------------------------------------------------------ flying
    /// What the map screen offers for the place under its cursor.
    pub(crate) fn fly_hint(&self, to: usize) -> Option<&'static str> {
        if !VILLAGES.iter().any(|v| v.0 == to) || !self.been[to] || !self.knows(FLY) || to == self.map {
            return None;
        }
        Some("A: fly here")
    }
    /// A on the map screen.
    pub fn fly_to(&mut self, to: usize) {
        if !self.knows(FLY) {
            return if self.flags[F_BEACON + 1] {
                self.open("It's a long way on foot. Someone in Kilnrow could show you how to fly.", None)
            } else {
                self.synth.sfx(Sfx::Bump)
            };
        }
        let no = if to == self.map {
            "You're already here."
        } else if !self.been[to] {
            "You can't fly somewhere you've never been. You'd never find the door."
        } else if landing(to).is_none() {
            "There's nowhere good to land out there. Pick a village."
        } else if !open_sky(self.map) {
            "You'd only bump your head. You'll have to walk out from here first."
        } else if self.afloat() {
            "Nobody can take off from the water. Swim ashore first."
        } else {
            ""
        };
        if !no.is_empty() {
            self.synth.sfx(Sfx::Bump);
            return self.open(no, None);
        }
        match self.helper(FLY) {
            Ok(i) => self.open(
                &format!("Fly to {} on {}?", MAPS[to].name, self.party[i].name()),
                Some(vec![Ev::Skill(Act::Fly(to, i, 0))]),
            ),
            Err(Some(i)) => {
                self.open(&format!("{} could carry you, but it needs a rest first.", self.party[i].name()), None)
            }
            Err(None) => self.open(&format!("None of your kin can carry you. {}", SKILLS[FLY].who), None),
        }
    }
}
