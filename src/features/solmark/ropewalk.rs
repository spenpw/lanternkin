//! The Ropewalk at the edge of the Blooms, where Rafe Hitch is Warden of the jungle.
//!
//! He makes the rope for every bridge, and he has mended them so well that there's nothing left of the rope that the
//! Douters gave. He never noticed. He fears that with a lamp in each house again nobody will ever cross to the next, so
//! he won't be told until the player has read the contract and looked at all three knots (`NOTHING_LEFT`). When he is beaten
//! (`HITCH`) a light comes up the road, handed on from the river, and the town hangs up one lamp for everybody
//! (`JUNGLE_LIT`).
use super::{jungle::NOTHING_LEFT, jungle_art, jungle_people::*, puzzles::*, river::keeper};
use crate::battle::Battle;
use crate::data::{look, Prize, BOLTHEART, BRIGHT, HONEY, LANTERN};
use crate::engine::audio::{Sfx, Tune};
use crate::engine::rng::Rng;
use crate::features::evening::Part;
use crate::features::puzzle::{Emblem, Piece::*, Room};
use crate::features::skills::Thing::Find;
use crate::features::Feature;
use crate::flags::{jungle::*, nooks::jungle as nooks};
use crate::game::{Event, Game};
use crate::story::{Duel, Gate, Trick};
use crate::world::maps::{self, Entity::*, *};

pub static FEATURE: Feature = Feature {
    maps: &[HALL_MAP],
    rooms: &[
        Room { map: ROPEWALK, area: [2, 45, 12, 51], flag: ROPES },
        Room { map: ROPEWALK, area: [2, 33, 12, 44], flag: ROPES + 1 },
        Room { map: ROPEWALK, area: [2, 20, 12, 32], flag: ROPES + 2 },
        Room { map: ROPEWALK, area: [2, 8, 12, 19], flag: ROPES + 3 },
    ],
    duels: &[
        keeper(TWINE, APPRENTICE_TWINE, (50, 88)),
        Duel {
            sight: 0,
            tune: Some(Tune::Warden),
            then: Some(from_hand_to_hand),
            ..keeper(HITCH, WARDEN_HITCH, (45, 85))
        },
    ],
    gates: &[Gate {
        keeper: HITCH,
        when: NOTHING_LEFT,
        text: "Mind the rope. Rafe Hitch. Warden, yes, in between.\n\
            I know why you're here, there's a lantern on you. The light's sold. I shook hands on it. A lamp for a bridge, and you've seen the bridges. \
            They hold, and so do I.\n\
            If you want to know what we shook on, it's in the Rope Office, in a frame. Then go and have a proper look at the great knots, all three, and \
            see how a thing's held together. Tell me what you find. I never get out to look. I'm always mending.",
    }],
    tricks: &[THE_LONG_ROPE],
    beckons: |g, x, y| {
        g.map == ROPEWALK && g.this_map().raw(x, y) == 'H' && NOTHING_LEFT.holds(&g.flags) && !g.flags[HITCH]
    },
    // Closing the game half-way through the scene must not leave the town in the dark.
    loaded: |g| g.flags[JUNGLE_LIT] |= g.flags[HITCH],
    ..Feature::PLAIN
};

/// Read from the bottom up: the doorstep, four rooms, and the loft where the long ropes are laid.
const HALL_MAP: Map = Map {
    name: "The Ropewalk",
    biome: Biome::Cave,
    tune: Tune::Vault,
    roof: 0,
    lit_by: F_ALWAYS,
    dark: false,
    wild: &[],
    lvls: (0, 0),
    rows: &[
        "%%%%%%%%%%%%%%%",
        "%%%%ooooooo%%%%",
        "%%%oo!o!o!oo%%%",
        "%%%ooooooooo%%%",
        "%%xoooHooooV%%%",
        "%%%ooooooooo%%%",
        "%%%oooooooo%%%%",
        "%%%o%%%%%%%%%%%",
        // Boulders, for the weight that keeps a rope straight.
        "%%%G%%%%%%%%%%%",
        "%%qqqqPqq%Oqq%%",
        "%%q%qqqqqqBqq%%",
        "%%%qqq%qq%q%q%%",
        "%%qqq%%%%qBqq%%",
        "%%qqqqqqqqqqP%%",
        "%%qqqqqqqqq%q%%",
        "%%qq%qBq%q%qq%%",
        "%%qqqqqqqqqqq%%",
        "%%ooooooooooo%%",
        "%%oNoooooooEo%%",
        "%%ooooooooooo%%",
        // Mirrors.
        "%%%%%%G%%%%%%%%",
        "%%qqqqqqcqbqq%%",
        "%%q%%qqqqqqqq%%",
        "%%qqqqqqqqqqq%%",
        "%%qq*qcqYqqq%%%",
        "%%qqqqqqqq*qq%%",
        "%%qqqqbqqqqq<%%",
        "%%qqqqqqqqq%q%%",
        "%%q%dqqqcqqqq%%",
        "%%qqqqqqqqqqq%%",
        "%%ooooooooooo%%",
        "%%oNoooooooUo%%",
        "%%ooooooooooo%%",
        // Levers, and the wheel.
        "%%%%%%%G%%%%%%%",
        "%%qWq%qqq%qhq%%",
        "%%qqq%qqq5qqq%%",
        "%%2%%%2%%%%%5%%",
        "%%qqq%q7q2qiq%%",
        "%%qqq5qqq%qqq%%",
        "%%1%%%%%3%%%%%%",
        "%%q7qqqqq%qjq%%",
        "%%qqq%qqqqqqq%%",
        "%%ooooooooooo%%",
        "%%oNoooooooXo%%",
        "%%ooooooooooo%%",
        // How a rope is made.
        "%%%%%%%G%%%%%%%",
        "%%qqqqqqqqqqq%%",
        "%%qtqmqvqwqeq%%",
        "%%qqqqqqqqqqq%%",
        "%%ooooooooooo%%",
        "%%oNoooooooao%%",
        "%%ooooooooooo%%",
        // The doorstep.
        "%%%%%%%o%%%%%%%",
        "%%%%ooooooo%%%%",
        "%%%ooQoooooo%%%",
        "%%%ooooooooM%%%",
        "%%%yooooooo%%%%",
        "%%%%%%%0%%%%%%%",
        "%%%%%%%%%%%%%%%",
    ],
    entities: &[
        ('0', 'o', Warp(BLOOMS, 'H', DOWN)),
        ('H', 'o', Keeper(HITCH, DOWN)),
        ('Q', 'o', Keeper(TWINE, RIGHT)),
        ('M', 'o', Npc(look::ELDER, LEFT, HEMP_WOMAN)),
        ('!', 'o', Thing(&TWISTING_WHEEL)),
        ('V', 'o', Thing(&GREY_BASKET)),
        ('x', 'o', Nook(nooks::ROPE_LOFT, Find(&[Prize::Item(BOLTHEART, 1), Prize::Item(BRIGHT, 8)]))),
        ('y', 'o', Nook(nooks::DOORSTEP, Find(&[Prize::Item(LANTERN, 6), Prize::Item(HONEY, 4)]))),
        ('G', 'q', Piece(Gate(0, false))),
        ('N', 'o', Piece(Bell)),
        ('B', 'q', Piece(Boulder)),
        ('P', 'q', Piece(Plate)),
        ('O', 'q', Piece(Pit)),
        ('W', 'q', Piece(Wheel)),
        ('1', 'q', SHUT[0]),
        ('2', 'q', SHUT[1]),
        ('3', 'q', SHUT[2]),
        ('5', 'q', OPEN[1]),
        ('7', 'q', Piece(Lever(2))),
        ('i', 'q', Piece(Lever(3))),
        ('j', 'q', Piece(Lever(4))),
        ('h', 'q', Piece(Lever(5))),
        ('<', 'q', Piece(Lamp(LEFT))),
        ('*', 'q', Piece(Crystal)),
        ('Y', 'q', Piece(Prism)),
        ('b', 'q', MIRRORS[1]),
        ('c', 'q', MIRRORS[2]),
        ('d', 'q', MIRRORS[3]),
        ('m', 'q', Piece(Bowl(0, Emblem::Leaf, "A bowl with a leaf on it. Underneath, in chalk: CUTTING."))),
        ('w', 'q', Piece(Bowl(1, Emblem::Wave, "A bowl with a wave on it. Underneath, in chalk: SOAKING."))),
        ('e', 'q', Piece(Bowl(2, Emblem::Sun, "A bowl with a sun on it. Underneath, in chalk: DRYING."))),
        ('v', 'q', Piece(Bowl(3, Emblem::Kettle, "A bowl with a kettle on it. Underneath, in chalk: TARRING."))),
        ('t', 'q', Piece(Bowl(4, Emblem::Candle, "A bowl with a candle on it. Underneath, in chalk: TYING OFF."))),
        ('a', 'o', Piece(Tablet(
            "How a rope is made, for apprentices.\n\
            Cut it green. Wet it well. Dry it slowly. Tar it hot. Then tie it off last thing, by whatever light is left.",
        ))),
        ('X', 'o', Piece(Tablet(
            "Every strand pulls against another one. If they all pulled the same way it would only be string.",
        ))),
        ('U', 'o', Piece(Tablet(
            "Before the bridges, every house in the trees could see fifty-three others. This room was built by somebody who missed that a little.",
        ))),
        ('E', 'o', Piece(Tablet(
            "Weights. A rope is stretched for a month before anybody walks on it. Then R. H. walks on it.",
        ))),
    ],
};

static TWISTING_WHEEL: maps::Thing = maps::Thing {
    solid: true,
    draw: jungle_art::twisting_wheel,
    act: |g, _| {
        g.say("A big wooden wheel, with three hooks. Three thin strands go in, and one good rope comes out. It's still warm from turning.")
    },
};
static GREY_BASKET: maps::Thing = maps::Thing {
    solid: true,
    draw: jungle_art::grey_basket,
    act: |g, _| {
        g.say(if NOTHING_LEFT.holds(&g.flags) {
            "A basket of old bits of rope, packed down hard. Every one has a grey thread in it. So this is where it all went."
        } else {
            "A basket of old bits of rope, packed down hard. \"Bad strands\", says the label. It must be eleven years' worth."
        })
    },
};

// ---------------------------------------------------------------- the battle

/// How far the rope has come towards the player, below zero if it's going the other way.
const ROPE: usize = 0;
/// Pulled this far, somebody lets go.
const FAR: i32 = 3;
/// Whoever is pulled over loses one part in this many of their health.
const TUMBLE: i32 = 5;

/// Both sides hold one long rope. Whoever does the most harm in a turn, for the other's size, hauls it one pull nearer.
/// After three pulls the other side goes over, and it starts again from the middle.
const THE_LONG_ROPE: Trick = Trick {
    flag: HITCH,
    start: |b| {
        b.say("Hitch throws you the end of a long rope. Whoever hits harder each turn hauls it a pull nearer. Three pulls, and somebody goes over!")
    },
    after: haul,
    gauge: |b| {
        let rope = b.notes[ROPE];
        let pulls = if rope.abs() == 1 { "pull" } else { "pulls" };
        let words = match rope.signum() {
            1 => format!("Rope: {rope} {pulls} your way"),
            -1 => format!("Rope: {} {pulls} his way", -rope),
            _ => "Rope: in the middle".into(),
        };
        Some((words, (rope + FAR) as f32 / (2 * FAR) as f32))
    },
    ..Trick::PLAIN
};

fn haul(b: &mut Battle, _: &mut Rng) {
    // As a share of health, so that a big kin doesn't pull harder just by having more to lose.
    let share = |b: &Battle, side: usize| b.took[side] * 1000 / b.kin(side).max_hp();
    let (ours, theirs) = (share(b, 1), share(b, 0));
    if ours == theirs {
        return;
    }
    let winner = usize::from(theirs > ours);
    b.notes[ROPE] += if winner == 0 { 1 } else { -1 };
    if b.notes[ROPE].abs() < FAR {
        return;
    }
    b.notes[ROPE] = 0;
    let loser = 1 - winner;
    if b.kin(loser).alive() {
        let name = b.label(loser);
        b.say(format!("Three pulls! {name} goes head over heels."));
        // Nobody is knocked out by a fall.
        let bump = (b.kin(loser).max_hp() / TUMBLE).min(b.kin(loser).hp - 1);
        b.hurt(loser, bump);
    }
    if b.kin(winner).alive() {
        let focus = b.sides[winner].focus + 1;
        b.set_focus(winner, focus);
    }
}

// ---------------------------------------------------------------- the scene

/// Everything is decided before anybody speaks, so that the save has it whatever happens.
fn from_hand_to_hand(g: &mut Game) {
    g.flags[JUNGLE_LIT] = true;
    g.say(
        "Rafe Hitch: I'm still standing on it. That's the thing. I let go, and it's *still up*.\n\
        So the lights are ours to ask for. Fifty-three lamps... No. Listen. What if it isn't fifty-three? What if it's one? Then they'd have to \
        cross a bridge to sit by it.\n\
        But one what? There isn't a flame left in the trees to start it with. Come on. We'll go and ask. That's what a bridge is for.",
    );
    g.events.push_back(Event::Do(|g| g.skip_to(Part::Night)));
    g.events.push_back(Event::Go(OVERLEAF, 23, 15, UP));
    g.events.push_back(Event::Do(|g| {
        g.synth.sfx(Sfx::Beacon);
        g.say(
            "There's no need to ask. It's already on its way.\n\
            A small girl on a floating town heard the parrots, and she lit her jam jar at the River Light, and held it up over the side. The path-cutters \
            carried it through the roots, and up the red road. Then it goes from hand to hand, one bridge after another, and every bridge has somebody \
            on it.\n\
            Hitch ties the last knot himself. A jam jar, on a good piece of cord, just where all the bridges meet.\n\
            The jungle is alight!",
        );
        g.say(
            "Rafe Hitch: Nobody gets it at home, and nobody has to go without. I'd never have thought of that. I'd have made fifty-three hooks.\n\
            I kept my word, you know. Every bridge, every year. I kept it so well that it came undone. ...I'll have to think about that one.\n\
            You're for the desert next, I suppose. There was a dune sitting on the road. It'll have gone home by now, they don't care for a \
            light. But stay a bit first. Look, they're putting chairs out.",
        );
        g.autosave();
    }));
}
