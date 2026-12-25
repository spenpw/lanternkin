//! Who teaches each skill, what they say, and what stands on the roads until somebody has learnt it.
use super::*;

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
pub(super) const HUSH_WATER: &str = "The Hush lies low on this water. No kin will swim here until the light is back.";
pub(super) const GAP: &str = "The sea has taken the middle of the causeway. Only a few old posts still stand.";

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
