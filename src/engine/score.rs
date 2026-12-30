//! The wider score: a tune for every place beyond the first road, and the little band that plays each one.
//! Same note language as `audio.rs`; `t` in a drum line is a tap on an anvil.
//! A bar is as long as its metre: 12 sixteenths for 3/4 and 6/8, 14 for 7/8, 18 for 9/8, 20 for 5/4, 24 for 6/4.
use crate::engine::audio::{Song, Tune};

#[derive(Clone, Copy)]
pub(crate) enum Wave {
    /// A pulse that is high for this share of each cycle.
    Pulse(f32),
    /// Soft and round, like a flute.
    Tri,
    /// A round tone with a bright strike that fades at once.
    Bell,
}

/// How one part sounds: loudness, speed of attack, the level a held note settles to, and how fast it gets there.
pub(crate) struct Inst {
    pub wave: Wave,
    pub vol: f32,
    pub attack: f32,
    pub hold: f32,
    pub fade: f32,
}

pub(crate) struct Band {
    pub parts: [Inst; 3],
    pub drums: f32,
    /// Echo on the lead and harmony: delay in sixteenths, and how much comes back.
    pub echo: (usize, f32),
}

const fn inst(wave: Wave, vol: f32, attack: f32, hold: f32, fade: f32) -> Inst {
    Inst { wave, vol, attack, hold, fade }
}

// The first three are the voices of the original tunes.
const LEAD: Inst = inst(Wave::Pulse(0.25), 0.17, 120.0, 0.45, 3.0);
const HARM: Inst = inst(Wave::Pulse(0.5), 0.07, 120.0, 0.25, 7.0);
const BASS: Inst = inst(Wave::Tri, 0.30, 120.0, 0.6, 2.0);
const FLUTE: Inst = inst(Wave::Tri, 0.22, 28.0, 0.65, 2.0);
const BELL: Inst = inst(Wave::Bell, 0.26, 200.0, 0.12, 2.6);
const PIPE: Inst = inst(Wave::Pulse(0.16), 0.17, 60.0, 0.6, 3.0);
const HORN: Inst = inst(Wave::Pulse(0.4), 0.12, 30.0, 0.6, 2.0);
const STAB: Inst = inst(Wave::Pulse(0.3), 0.17, 160.0, 0.2, 6.0);
const SOFT: Inst = inst(Wave::Tri, 0.12, 60.0, 0.3, 4.0);

static PLAIN: Band = Band { parts: [LEAD, HARM, BASS], drums: 1.0, echo: (0, 0.0) };
static POND: Band = Band { parts: [FLUTE, HARM, BASS], drums: 0.7, echo: (0, 0.0) };
static WOOD: Band = Band { parts: [FLUTE, HARM, BASS], drums: 0.7, echo: (6, 0.28) };
static HIGHLAND: Band = Band { parts: [PIPE, HARM, BASS], drums: 0.8, echo: (3, 0.2) };
static SNOW: Band = Band { parts: [BELL, SOFT, BASS], drums: 0.8, echo: (4, 0.25) };
static CRYSTAL: Band = Band { parts: [BELL, HARM, BASS], drums: 0.8, echo: (3, 0.35) };
static EMBER: Band = Band { parts: [HORN, HARM, BASS], drums: 1.0, echo: (0, 0.0) };
static WORKS: Band = Band { parts: [STAB, HARM, BASS], drums: 0.9, echo: (0, 0.0) };
static LEAVES: Band = Band { parts: [BELL, SOFT, BASS], drums: 0.8, echo: (6, 0.25) };
static DEEP: Band = Band { parts: [FLUTE, SOFT, BASS], drums: 0.6, echo: (6, 0.42) };
static MOON: Band = Band { parts: [FLUTE, SOFT, BASS], drums: 0.6, echo: (4, 0.25) };
static LAMP: Band = Band { parts: [LEAD, HARM, BASS], drums: 0.0, echo: (4, 0.22) };
static SKY: Band = Band { parts: [BELL, HARM, BASS], drums: 0.0, echo: (6, 0.4) };

pub(crate) fn song(tune: Tune) -> Option<(Song, &'static Band)> {
    Some(match tune {
        // --- the villages: the Town tune, told the local way
        // A pond waltz in F.
        Tune::Mossmere => (
            Song {
                bpm: 100,
                looped: true,
                lead: "o4 f4 a4 > c4 | < a6 g2 f4 | g4 b-4 > d4 | c6 < b-2 g4 | a4 > c4 f4 | e4 d4 c4 | \
                    d2 c2 < b-2 a2 g4 | g8 c4 | f4 a4 > c4 | d6 c2 < a4 | b-4 > d4 f4 | d4 c2 < b-2 g4 | \
                    a2 g2 f4 a4 | g2 f2 e4 g4 | f8 c4 | f8 r4",
                harm: "o3 l2 r4 a > c < a > c < | r4 a > c < a > c < | r4 b- > d < b- > d < | r4 b- > e < b- > e < | \
                    r4 a > c < a > c < | r4 a > e < a > e < | r4 b- > d < b- > d < | r4 g > e < g > e < | \
                    r4 a > c < a > c < | r4 a > d < a > d < | r4 b- > d < b- > d < | r4 b- > d < b- > d < | \
                    r4 a > c < a > c < | r4 b- > e < b- > e < | r4 a > c < a > c < | r4 a > c < a4",
                bass: "o2 f8 c4 | f8 a4 | g8 d4 | c8 e4 | a8 f4 | a8 e4 | g8 b-4 | c8 e4 | f8 c4 | d8 a4 | b-8 f4 | \
                    g8 d4 | c8 f4 | c8 c4 | f8 c4 | f8 c4",
                drum: "k4 h4 h4",
            },
            &POND,
        ),
        // A workshop shuffle in G with a flat seventh. Each beat is three steps.
        Tune::Kilnrow => (
            Song {
                bpm: 82,
                looped: true,
                lead: "o4 g2 b1 > d3 < b2 a1 g3 | a2 > c1 e3 d2 c1 < a3 | b2 > d1 g3 f2 e1 d3 | e2 d1 c2 < b1 a6 | \
                    g2 b1 > d3 e2 d1 < b3 | > c2 e1 g3 e2 d1 c3 | < b2 a1 g2 f1 a3 f3 | g9 r3 | > e3 c2 e1 g3 e3 | \
                    d3 < b2 > d1 g3 d3 | c3 < a2 > c1 f3 c3 | d6 < b3 g3 | > e2 d1 c3 < g2 a1 > c3 | \
                    c2 < b1 a3 f2 a1 > c3 | d2 c1 < b3 a2 g1 f3 | g6 r3 d3",
                harm: "o3 b2 g1 > d2 < g1 b2 g1 > d2 < g1 | a2 e1 > c2 < e1 a2 e1 > c2 < e1 | \
                    b2 g1 > d2 < g1 b2 g1 > d2 < g1 | > c2 < g1 > e2 < g1 a2 f#1 > d2 < f#1 | \
                    b2 g1 > d2 < g1 b2 g1 > d2 < g1 | > c2 < g1 > e2 < g1 > c2 < g1 > e2 < g1 | \
                    b2 g1 > d2 < g1 a2 f1 > c2 < f1 | b2 g1 > d2 < g1 b2 g1 > d2 < g1 | \
                    > c2 < g1 > e2 < g1 > c2 < g1 > e2 < g1 | b2 g1 > d2 < g1 b2 g1 > d2 < g1 | \
                    a2 f1 > c2 < f1 a2 f1 > c2 < f1 | b2 g1 > d2 < g1 b2 g1 > d2 < g1 | \
                    > c2 < g1 > e2 < g1 > c2 < g1 > e2 < g1 | a2 f1 > c2 < f1 a2 f1 > c2 < f1 | \
                    b2 g1 > d2 < g1 a2 f1 > c2 < f1 | b2 g1 > d2 < g1 b3 r3",
                bass: "o2 l3 g b > d < b | a > c < a e | g b > d < b | c e d f# | g b > d < b | c e g e | g b f a | \
                    g d g d | c e g e | g b > d < b | f a > c < a | g d g b | c e g e | f a > c < a | g b f a | \
                    g d g d",
                drum: "k3 s2 h1 k3 s3 | k3 s2 h1 k3 t2 t1",
            },
            &PLAIN,
        ),
        // A harbour breeze in B flat, leaning three-three-two.
        Tune::Saltspire => (
            Song {
                bpm: 112,
                looped: true,
                lead: "o4 b-3 > d3 f4 d2 c2 < b-2 | > c3 e-3 g4 f2 e-2 c2 | d3 f3 b-4 a2 g2 f2 | g3 f3 e-2 d2 c6 | \
                    < b-3 > d3 f4 g2 f2 d2 | e-3 g3 b-4 g2 f2 e-2 | d2 c2 < b-2 a2 > c3 e-3 c2 | < b-12 r4 | \
                    > d6 < b-2 > d4 g4 | g3 f3 e-4 < b-2 > c2 e-2 | c3 d3 e-2 f4 e-2 c2 | d3 c3 < b-6 r4",
                harm: "o4 d3 f3 d2 d3 f3 d2 | e-3 g3 e-2 e-3 g3 e-2 | d3 f3 d2 d3 f3 d2 | e-3 g3 e-2 c3 f3 c2 | \
                    d3 f3 d2 d3 f3 d2 | e-3 g3 e-2 e-3 g3 e-2 | d3 f3 d2 c3 f3 e-2 | d3 f3 d2 d3 f3 d2 | \
                    d3 g3 d2 d3 g3 d2 | e-3 g3 e-2 e-3 g3 e-2 | e-3 g3 e-2 c3 f3 e-2 | d3 f3 d2 d4 r4",
                bass: "o2 b-6 f2 b-4 f4 | c6 g2 c4 g4 | d6 b-2 d4 b-4 | e-8 f8 | b-6 f2 b-4 f4 | e-6 b-2 e-4 b-4 | \
                    f6 c2 f8 | b-6 f2 b-8 | g6 d2 g4 > d4 < | e-6 b-2 e-4 g4 | c8 f8 | b-6 f2 b-4 f4",
                drum: "k3 h3 k2 s4 h4",
            },
            &PLAIN,
        ),

        // --- Tarnholm
        // Hushed and curious, E dorian in 6/8.
        Tune::Whisper => (
            Song {
                bpm: 92,
                looped: true,
                lead: "o5 e6 < b4 > c#2 | c#4 < a2 e6 | g2 a2 b2 > e4 d2 | < b8 r4 | > g6 d4 e2 | c#4 e2 < a6 | \
                    a2 b2 > c#2 d4 < b2 | > e8 r4 | b6 g4 a2 | f#6 d6 | g2 f#2 e2 < b6 | > c#2 d2 e2 < a6 | \
                    b4 > d2 g4 f#2 | f#4 d2 < b6 | a4 b2 > c#4 d2 | e8 r4",
                harm: "o3 l2 g b > e < b > e < b | a > c# e c# e c# < | g b > e < b > e < b | f# b > d < b > d < b | \
                    g b > d < b > d < b | a > c# e c# e c# < | f# a > d < a > d < a | g b > e < b > e < b | \
                    g b > d < b > d < b | f# a > d < a > d < a | g b > e < b > e < b | a > c# e c# e c# < | \
                    g b > d < b > d < b | f# b > d < b > d < b | a > c# e c# e c# < | g b > e < b > e < b",
                bass: "o2 l12 e | a | e | b | g | a | d6 a6 | e8 b4 | g | d | e6 g6 | a | g | b | a6 a4 g2 | e8 b4",
                drum: "r6 h4 h2",
            },
            &WOOD,
        ),
        // Wide and windy, pipes over a drone, E mixolydian in 4/4 with snapped rhythms.
        Tune::Fell => (
            Song {
                bpm: 100,
                looped: true,
                lead: "o4 b1 > e7 f#1 g#3 b4 | a1 g#3 f#4 e8 | f#1 a7 b1 a3 f#4 | e1 c#3 < a4 b8 | \
                    b1 > e7 g#1 b3 > d4 | c#3 < b1 a4 e8 | f#3 g#1 a4 f#3 e1 d4 | e12 r4 | a6 b2 > c#4 < a4 | \
                    b6 a2 g#4 e4 | f#3 e1 d4 a3 f#1 d4 | e3 < b1 b4 > e4 r4 <",
                harm: "o3 l2 b > e < b > g# < b > e < b > g# < | b > e < b > g# < b > e < b > g# < | \
                    a > d < a > f# < a > d < a > f# < | a > c# < a > e < b > e < b > g# < | \
                    b > e < b > g# < b > e < b > g# < | a > c# < a > e < a > c# < a > e < | \
                    b > d < b > f# < b > d < b > f# < | b > e < b > g# < b > e < b > g# < | \
                    a > c# < a > e < a > c# < a > e < | b > e < b > g# < b > e < b > g# < | \
                    a > d < a > f# < a > d < a > f# < | b > e < b > g# < b4 r4",
                bass: "o2 e12 b4 | e12 b4 | d12 a4 | a8 e8 | e12 b4 | a12 e4 | b12 f#4 | e12 b4 | a12 e4 | e12 b4 | \
                    d12 a4 | e12 b4",
                drum: "k6 k2 s6 h2",
            },
            &HIGHLAND,
        ),
        // The last climb: a slow falling ground in D minor, 3/4, remembering the title tune.
        Tune::Tallow => (
            Song {
                bpm: 80,
                looped: true,
                lead: "o4 d4 a8 | a6 g2 e4 | f4 a8 | g4 b4 > d4 | d8 c2 < b-2 | a8 f4 | g4 b-4 a2 g2 | a8 r4 | \
                    > d4 a8 | a6 e2 c#4 | d4 f4 a4 | b8 g4 | b-8 f4 | a4 f4 d4 | g4 d4 < b-4 | a4 e4 c#4",
                harm: "o3 l2 f a > d < a > d < a | e a > c# < a > c# < a | f a > d < a > d < a | \
                    g b > d < b > d < b | f b- > d < b- > d < b- | f a > d < a > d < a | g b- > d < b- > d < b- | \
                    e a > c# < a > c# < a | f a > d < a > d < a | e a > c# < a > c# < a | f a > d < a > d < a | \
                    g b > d < b > d < b | f b- > d < b- > d < b- | f a > d < a > d < a | g b- > d < b- > d < b- | \
                    e a > c# < a > c# < a",
                bass: "o3 l12 d | c# | c | < b | b- | a | g | a > | d | c# | c | < b | b- | a | g | a >",
                drum: "",
            },
            &LAMP,
        ),
        // Light through crystal, D lydian, 4/4 split three-three-two.
        Tune::Grotto => (
            Song {
                bpm: 104,
                looped: true,
                lead: "o5 f#3 a3 > d6 < r4 | b3 g#3 e6 r4 | a3 b3 f#6 a4 | g#8 e4 r4 | d3 f#3 b6 r4 | a3 e3 c#6 r4 | \
                    d3 f#3 a2 g#3 f#3 d2 | e12 r4 | > c#3 < a3 e2 a4 > c#4 < | b3 f#3 d2 f#4 b4 | \
                    a3 g#3 f#2 d4 < a4 | b3 > e3 g#2 e4 r4",
                harm: "o4 l2 d a f# a d a f# a | e b g# b e b g# b | d a f# a d a f# a | e b g# b e b g# b | \
                    d b f# b d b f# b | c# a e a c# a e a | d a f# a d a f# a | e b g# b e b g# b | \
                    c# a e a c# a e a | d b f# b d b f# b | d a f# a d a f# a | e b g# b e b r4",
                bass: "o2 l16 d | d | d | e | b | a | d | e8 b8 | a8 e8 | b8 f#8 | d | e8 g#8",
                drum: "h3 h3 h2 r8",
            },
            &CRYSTAL,
        ),
        // Something old under still water, G minor in a slow 6/4.
        Tune::Vault => (
            Song {
                bpm: 84,
                looped: true,
                lead: "o4 r4 g8 b-4 a4 g4 | e-16 r8 | r4 > c8 < b-4 a4 g4 | f#16 r8 | r4 > d8 c4 < b-4 > d4 | \
                    e-12 d4 c8 | c4 < b-4 a4 f#8 a4 | g16 r8",
                harm: "o3 l4 g b- > d g d < b- | g b- > e- g e- < b- | g > c e- g e- c < | f# a > d f# d < a | \
                    g b- > d g d < b- | g b- > e- < g > c e- < | g > c e- < f# a > d < | g b- > d g d < b-",
                bass: "o2 l24 g | e- | c | d | g | e-12 c12 | c12 d12 | g16 d8",
                drum: "k4 k20",
            },
            &DEEP,
        ),

        // --- the outer isles
        // A jig on the jetties, D mixolydian in 6/8.
        Tune::Harbour => (
            Song {
                bpm: 144,
                looped: true,
                lead: "o5 d2 r2 d2 f#4 a2 | g4 e2 c6 | d2 e2 f#2 a4 f#2 | e6 r2 < a2 b2 | > d2 r2 d2 f#4 a2 | \
                    b4 a2 g6 | g2 f#2 e2 g2 e2 c2 | d8 r4 | b4 g2 b4 > d2 < | a6 f#6 | g4 e2 g4 > c2 < | b6 g4 a2 | \
                    b2 a2 g2 d4 g2 | f#2 e2 d2 < a4 > d2 | c4 e2 g4 e2 | d6 r6",
                harm: "o4 l2 r f# a r f# a | r e g r e g | r f# a r f# a | r e a r e a | r f# a r f# a | \
                    r g b r g b | r e g r e g | r f# a r f# a | r g b r g b | r f# a r f# a | r e g r e g | \
                    r g b r g b | r g b r g b | r f# a r f# a | r e g r e g | r f# a f#4 r2",
                bass: "o2 l6 d a | c g | d a | a e | d a | g > d < | c g | d a | g > d < | d a | c g | g b | \
                    g > d < | d a | c g | d4 a2 d6",
                drum: "k4 h2 s4 h2",
            },
            &PLAIN,
        ),
        // Snow coming down by itself, A flat in 9/8, with sleigh bells.
        Tune::Rime => (
            Song {
                bpm: 96,
                looped: true,
                lead: "o5 e-6 c4 d-2 e-6 | c6 < a-6 > c6 | d-4 e-2 f6 a-6 | g6 e-6 r6 | a-6 e-4 c2 e-6 | \
                    f6 c6 < a-6 | b-4 > c2 d-6 f6 | e-12 r6 | f6 a-4 f2 d-6 | e-6 a-4 e-2 c6 | d-4 c2 < b-6 g6 | \
                    a-12 r6 >",
                harm: "o3 l2 a- > c e- < a- > c e- < a- > c e- < | a- > c f < a- > c f < a- > c f < | \
                    a- > d- f < a- > d- f < a- > d- f < | b- > e- g < b- > e- g < b- > e- g < | \
                    a- > c e- < a- > c e- < a- > c e- < | a- > c f < a- > c f < a- > c f < | \
                    b- > d- f < b- > d- f < b- > d- f < | b- > e- g < b- > e- g < b- > e- g < | \
                    a- > d- f < a- > d- f < a- > d- f < | a- > c e- < a- > c e- < a- > c e- < | \
                    b- > d- f < b- > d- f < b- > e- g < | a- > c e- < a- > c e- < a-6",
                bass: "o2 a-12 e-6 | f12 > c6 < | d-12 a-6 | e-12 b-6 | a-12 e-6 | f12 > c6 < | b-12 f6 | e-12 b-6 | \
                    d-12 a-6 | a-12 e-6 | b-12 e-6 | a-12 e-6",
                drum: "h6 h6 h4 h2",
            },
            &SNOW,
        ),
        // An orchard barn dance, A major in a brisk 3/4.
        Tune::Cider => (
            Song {
                bpm: 138,
                looped: true,
                lead: "o5 e6 c#2 e4 | f#6 d2 f#4 | a6 g#2 f#2 e2 | < b8 > c#2 d2 | e6 c#2 a4 | a4 f#4 c#4 | \
                    d4 f#2 e2 d4 | e8 r4 | f#2 g#2 a4 f#4 | e2 f#2 e4 c#4 | d2 e2 f#4 d4 | c#2 d2 c#4 < a4 | \
                    > d4 f#4 a4 | g#4 b4 g#4 | f#4 e4 < b4 | a8 r4 >",
                harm: "o4 l2 r4 c# e c# e | r4 d f# d f# | r4 c# e c# e | r4 e g# e g# | r4 c# e c# e | \
                    r4 c# f# c# f# | r4 d f# d f# | r4 e g# e g# | r4 d f# d f# | r4 c# e c# e | r4 d f# d f# | \
                    r4 c# f# c# f# | r4 d f# d f# | r4 e g# e g# | r4 e g# e g# | r4 c# e c#4",
                bass: "o2 a8 e4 | d8 a4 | a8 e4 | e8 b4 | a8 e4 | f#8 > c#4 < | b8 f#4 | e4 f#4 g#4 | d8 a4 | \
                    a8 e4 | b8 f#4 | f#8 > c#4 < | d8 a4 | e8 b4 | e8 g#4 | a8 e4",
                drum: "k4 h4 h4 | k4 s4 h2 h2",
            },
            &PLAIN,
        ),
        // Weather on the move, B minor in 7/8, counted two-two-three.
        Tune::Flats => (
            Song {
                bpm: 152,
                looped: true,
                lead: "o4 b4 > d4 f#6 | e2 d2 c#4 < b6 | > d4 < b4 > g6 | f#2 e2 c#4 e6 | < b4 > d4 f#4 a2 | \
                    g4 e4 < b6 | > c#4 < a4 > c#2 d2 e2 | < b8 r6 | > g4 a4 b6 | a4 e4 c#6 | f#4 c#4 a6 | \
                    f#2 e2 d4 < b6 | > e4 g4 b6 | > d4 < b4 g6 | a2 g2 e4 c#4 e2 | < b8 r6",
                harm: "o3 l2 b > d < b > d < b > d f# < | b > d < b > d < b > d f# < | b > d < b > d < b > d g < | \
                    a > c# < a > c# < a > c# e < | b > d < b > d < b > d f# < | b > e < b > e < b > e g < | \
                    a > c# < a > c# < a > c# f# < | b > d < b > d < b > d f# < | b > d < b > d < b > d g < | \
                    a > c# < a > c# < a > c# e < | a > c# < a > c# < a > c# f# < | b > d < b > d < b > d f# < | \
                    b > e < b > e < b > e g < | b > d < b > d < b > d g < | a > c# < a > c# < a > c# e < | \
                    b > d < b > d < b r4",
                bass: "o2 b4 f#4 b2 a2 f#2 | b4 f#4 b2 a2 f#2 | g4 > d4 < g2 a2 b2 | a4 e4 a2 g2 e2 | \
                    b4 f#4 b2 a2 f#2 | e4 b4 e2 g2 b2 | f#4 > c#4 < f#2 e2 c#2 | b4 f#4 b2 a2 f#2 | \
                    g4 > d4 < g2 a2 b2 | a4 e4 a2 g2 e2 | f#4 > c#4 < f#2 e2 c#2 | b4 f#4 b2 a2 f#2 | \
                    e4 b4 e2 g2 b2 | g4 > d4 < g2 a2 b2 | a4 e4 a2 g2 e2 | b4 f#4 b6",
                drum: "k2 h2 s2 h2 k2 k2 s2",
            },
            &PLAIN,
        ),
        // Smouldering and heavy-footed, C sharp phrygian, 4/4 split three-three-three-three-four.
        Tune::Ash => (
            Song {
                bpm: 82,
                looped: true,
                lead: "o4 g#12 a2 g#2 | f#6 e2 d8 | e6 f#2 g#8 | c#12 r4 | a6 g#2 e8 | f#6 a2 b8 | a6 f#2 d4 f#4 | \
                    e3 f#3 e1 d1 c#8 | > c#8 < b4 a4 | b6 a2 f#8 | a6 b2 f#8 | g#6 e2 c#8",
                harm: "o3 g#3 > c#3 e3 c#3 e4 < | a3 > d3 f#3 d3 < a4 | g#3 > c#3 e3 c#3 < g#4 | \
                    g#3 > c#3 e3 c#3 < g#4 | a3 > c#3 e3 c#3 < a4 | b3 > d3 f#3 d3 < b4 | a3 > d3 f#3 d3 < a4 | \
                    g#3 > c#3 e3 c#3 < g#4 | a3 > c#3 e3 c#3 < a4 | b3 > d3 f#3 d3 < b4 | a3 > d3 f#3 d3 < a4 | \
                    g#3 > c#3 e3 c#3 < g#4",
                bass: "o2 c#3 c#3 g#3 c#3 d4 | d3 d3 a3 d3 d4 | c#3 c#3 g#3 c#3 c#4 | c#3 c#3 g#3 c#3 d4 | \
                    a3 a3 e3 a3 e4 | b3 b3 f#3 b3 f#4 | d3 d3 a3 d3 d4 | c#3 c#3 g#3 c#3 c#4 | a3 a3 e3 a3 e4 | \
                    b3 b3 f#3 b3 f#4 | d3 d3 a3 d3 d4 | c#3 c#3 g#3 c#3 c#4",
                drum: "k3 r3 k3 r3 s4",
            },
            &EMBER,
        ),
        // Machines still running for nobody, F minor in 4/4, with anvils.
        Tune::Foundry => (
            Song {
                bpm: 126,
                looped: true,
                lead: "o4 f2 r2 f2 a-2 r2 > c2 < b-2 a-2 | f2 r2 f2 a-2 r2 > e-2 c4 < | b-2 r2 b-2 > d-2 r2 f2 d-4 | \
                    c2 r2 c2 < b-2 g4 r4 | f2 r2 f2 a-2 r2 > c2 < b-2 a-2 | f2 r2 a-2 > c2 r2 f2 e-4 | \
                    d-2 r2 f2 a-2 f4 d-4 | c2 e2 g2 e2 c4 r4 | f8 d-4 e-4 | e-8 g4 < b-4 | > d-6 c2 < b-8 | \
                    > c4 e4 g4 r4 <",
                harm: "o3 l2 a- > c < a- > c < a- > c < a- > c < | a- > c < a- > c < a- > c < a- > c < | \
                    b- > d- < b- > d- < b- > d- < b- > d- < | g > e < g > e < g > e < g > e < | \
                    a- > c < a- > c < a- > c < a- > c < | a- > c < a- > c < a- > c < a- > c < | \
                    a- > d- < a- > d- < a- > d- < a- > d- < | g > e < g > e < g > e < g > e < | \
                    a- > d- < a- > d- < a- > d- < a- > d- < | b- > e- < b- > e- < b- > e- < b- > e- < | \
                    b- > d- < b- > d- < b- > d- < b- > d- < | g > e < g > e < g4 r4",
                bass: "o2 l2 f f r f f r c e- | f f r f f r c e- | b- b- r b- b- r f a- | c c r c c r g e | \
                    f f r f f r c e- | f f r f f r c e- | d- d- r d- d- r a- f | c c r c c r g e | \
                    d- d- r d- d- r a- f | e- e- r e- e- r b- g | b- b- r b- b- r f a- | c c r c c4 g e",
                drum: "k2 h2 s2 h2 k2 t2 s2 t2",
            },
            &WORKS,
        ),
        // Moonlight, moths and one chord borrowed from somewhere sadder, E flat in 5/4.
        Tune::Night => (
            Song {
                bpm: 88,
                looped: true,
                lead: "o4 b-8 > c4 e-4 d4 | c8 < g12 | a-4 > c4 e-4 c4 < a-4 | b-12 f8 | g8 b-4 > e-4 f4 | \
                    g8 e-4 c8 | e-8 c-4 < a-8 | g12 r8 | > c8 d4 e-8 | d8 < b-4 g8 | a-4 > c-4 e-4 c-8 | \
                    < f4 a-4 b-4 r8",
                harm: "o3 l2 g b- > e- < b- > e- < b- g b- > e- < b- | g > c e- c e- c < g > c e- c < | \
                    a- > c e- c e- c < a- > c e- c < | f b- > d < b- > d < b- f b- > d < b- | \
                    g b- > e- < b- > e- < b- g b- > e- < b- | g > c e- c e- c < g > c e- c < | \
                    a- > c- e- c- e- c- < a- > c- e- c- < | g b- > e- < b- > e- < b- g b- > e- < b- | \
                    a- > c e- c e- c < a- > c e- c < | g b- > d < b- > d < b- g b- > d < b- | \
                    a- > c- e- c- e- c- < a- > c- e- c- < | a- > d f d f d < a- > d r4 <",
                bass: "o2 e-12 b-8 | c12 g8 | a-12 e-8 | b-12 f8 | e-12 b-8 | c12 g8 | a-12 e-8 | e-12 b-8 | \
                    a-12 e-8 | g12 d8 | a-12 e-8 | b-20",
                drum: "r8 h1 h1 r10 | r20",
            },
            &MOON,
        ),
        // A long way up, E lydian in a slow 4/4, with falling stars.
        Tune::Star => (
            Song {
                bpm: 84,
                looped: true,
                lead: "o5 l1 b8 g#4 f#4 | a#8 f#4 > c# < a# f# c# | < b8 > e4 g#4 | f#12 r4 | g#8 > c#4 < b4 | \
                    a#8 f#4 r4 | d#4 g#4 b8 | a#4 f#4 c#4 r4 | > e8 < b4 g#4 | f#8 b f# d# < b > f#4 | e8 g#4 e4 | \
                    c#4 f#4 a#4 r4",
                harm: "o4 l2 < b > e g# e < b > e g# e | < a# > c# f# c# < a# > c# f# c# | \
                    < b > e g# e < b > e g# e | < b > d# f# d# < b > d# f# d# | c# e g# e c# e g# e | \
                    < a# > c# f# c# < a# > c# f# c# | < b > d# g# d# < b > d# g# d# | \
                    < a# > c# f# c# < a# > c# f# c# | < b > e g# e < b > e g# e | < b > d# f# d# < b > d# f# d# | \
                    c# e g# e c# e g# e | < a# > c# f# c# < a# > c# r4",
                bass: "o2 l16 e | f# | e | b | c# | f# | g# | f# | e | b | c# | f#",
                drum: "",
            },
            &SKY,
        ),
        // A long swell in G, 6/8, with somebody humming on top of it.
        Tune::Sound => (
            Song {
                bpm: 92,
                looped: true,
                lead: "o4 g6 b4 > d2 | e6 d6 | < b4 > c2 d6 < | a12 | g6 b4 > d2 | g6 e4 d2 | d4 < b2 a6 | g8 r4 | \
                    > e6 g4 e2 | d6 < b6 | > c4 d2 e6 | d12 < | > e4 f#2 g6 | g4 d2 < b6 | a4 b2 a6 | g12",
                harm: "o3 l2 r b > d g d < b | r g > c e c < g | r b > d g d < b | r a > d f# d < a | r b > d g d < b | \
                    r b > e g e < b | r a > d f# d < a | r b > d g d < b | r g > c e c < g | r b > d g d < b | \
                    r g > c e c < g | r a > d f# d < a | r b > e g e < b | r b > d g d < b | r a > d f# d < a | \
                    r b > d g d < b",
                bass: "o2 l6 g d | c g | g d | d a | g d | e b | d a | g d | c g | g d | c g | d a | e b | g d | d a | g d",
                drum: "k6 h4 h2",
            },
            &MOON,
        ),
        // A harbour on a Saturday, in D.
        Tune::Quay => (
            Song {
                bpm: 112,
                looped: true,
                lead: "o5 f#4 a2 f#2 d4 a4 | g4 b2 g2 d4 b4 | a4 e2 c#2 e4 a4 | f#8 d8 | d4 f#2 a2 a4 f#4 | \
                    b4 f#2 d2 f#4 b4 | g4 d2 g2 b4 g4 | a8 e8 | b4 g2 d2 g4 b4 | a4 f#2 d2 f#8 | g4 e2 g2 b4 g4 | \
                    a4 e2 c#2 e8 | d4 g2 b2 b4 g4 | c#4 e2 a2 a4 e4 | f#4 a2 f#2 d4 f#4 | d12 r4",
                harm: "o3 l2 r a > d f# d < a > d < a | r b > d g d < b > d < b | r a > c# e c# < a > c# < a | \
                    r a > d f# d < a > d < a | r a > d f# d < a > d < a | r b > d f# d < b > d < b | \
                    r b > d g d < b > d < b | r a > c# e c# < a > c# < a | r b > d g d < b > d < b | \
                    r a > d f# d < a > d < a | r b > e g e < b > e < b | r a > c# e c# < a > c# < a | \
                    r b > d g d < b > d < b | r a > c# e c# < a > c# < a | r a > d f# d < a > d < a | \
                    r a > d f# d < a > d < a",
                bass: "o2 l4 d a d a | g d g d | a e a e | d a d a | d a d a | b f# b f# | g d g d | a e a e | g d g d | \
                    d a d a | e b e b | a e a e | g d g d | a e a e | d a d a | d a d a",
                drum: "k4 h2 h2 k4 h4",
            },
            &HIGHLAND,
        ),
        // The cold coast: a slow waltz for one flute and a long shore, in a mode that never quite says it is sad.
        Tune::Strand => (
            Song {
                bpm: 96,
                looped: true,
                lead: "o4 e4 b6 a2 | g4 f#4 e4 | a6 b2 > c#4 < | b12 | > d4 < b6 g2 | a4 f#4 d4 | g6 f#2 e4 | \
                    e8 r4 | > e6 d2 < b4 | > d4 c#4 < a4 | b6 g2 b4 | > d8 < b4 | > e4 < b6 a2 | g4 a4 f#4 | \
                    e6 f#2 g4 | e8 r4",
                harm: "o3 l2 r4 g b g b | r4 b > e < b > e < | r4 a > c# < a > c# < | r4 g b g b | r4 b > d < b > d < | \
                    r4 f# a f# a | r4 g b g b | r4 g b g b | r4 g b g b | r4 a > c# < a > c# < | \
                    r4 b > d < b > d < | r4 b > d < b > d < | r4 g b g b | r4 f# a f# a | r4 g b g b | r4 g b g b",
                bass: "o2 e8 b4 | e8 g4 | a8 e4 | e8 b4 | g8 d4 | d8 a4 | e8 b4 | e8 b4 | e8 g4 | a8 e4 | g8 d4 | \
                    g8 b4 | e8 b4 | d8 a4 | e8 b4 | e8 b4",
                drum: "k4 h4 h4",
            },
            &MOON,
        ),
        // The river country: somebody poling a boat along, in no hurry, with a tune that goes round and comes back.
        Tune::Sedge => (
            Song {
                bpm: 100,
                looped: true,
                lead: "o4 e4 g2 a2 g4 e4 | c6 d2 e8 | f4 a2 > c2 < a4 f4 | d6 e2 d8 | e4 g2 a2 > c4 < g4 | \
                    b6 a2 g8 | a4 g2 f2 d4 g4 | c12 r4 | > c4 < a2 b2 > c4 < a4 | g6 e2 b8 | \
                    a4 > c2 < a2 f4 a4 | g6 e2 g8 | a4 f2 a2 > d4 c4 < | b6 g2 d8 | f4 a2 > c2 < b4 d4 | \
                    c12 r4",
                harm: "o3 r2 g2 > c2 e2 < g2 > c2 e2 c2 < | r2 a2 > c2 e2 < a2 > c2 e2 c2 < | r2 a2 > c2 f2 < a2 > c2 f2 c2 < | \
                    r2 b2 > d2 g2 < b2 > d2 g2 d2 < | r2 g2 > c2 e2 < g2 > c2 e2 c2 < | r2 g2 b2 > e2 < g2 b2 > e2 < b2 | \
                    r2 a2 > c2 f2 < b2 > d2 g2 d2 < | r2 g2 > c2 e2 < g2 > c2 e2 c2 < | r2 a2 > c2 e2 < a2 > c2 e2 c2 < | \
                    r2 g2 b2 > e2 < g2 b2 > e2 < b2 | r2 a2 > c2 f2 < a2 > c2 f2 c2 < | r2 g2 > c2 e2 < g2 > c2 e2 c2 < | \
                    r2 a2 > d2 f2 < a2 > d2 f2 d2 < | r2 b2 > d2 g2 < b2 > d2 g2 d2 < | r2 a2 > c2 f2 < b2 > d2 g2 d2 < | \
                    r2 g2 > c2 e2 < g2 > c2 e2 c2 <",
                bass: "o2 c6 g2 c4 g4 | a6 e2 a4 e4 | f6 c2 f4 c4 | g6 d2 g4 d4 | c6 g2 c4 g4 | \
                    e6 b2 e4 b4 | f8 g8 | c6 g2 c4 g4 | a6 e2 a4 e4 | e6 b2 e4 b4 | \
                    f6 c2 f4 c4 | c6 g2 c4 g4 | d6 a2 d4 a4 | g6 d2 g4 d4 | f8 g8 | \
                    c6 g2 c4 g4",
                drum: "k4 h4 k4 h4",
            },
            &WOOD,
        ),
        // The jungle: wooden bars, a bass that leans over the edge, and everybody a little early on the last beat.
        Tune::Canopy => (
            Song {
                bpm: 112,
                looped: true,
                lead: "o4 a4 g2 a2 > c4 < f4 | a4 b-2 > c6 < a4 | b-4 > c2 d4 c2 < b-4 | > c6 < g6 e4 | \
                    f4 e2 f2 a4 > d4 < | > d4 c2 < b-6 f4 | g4 a2 g2 e4 g4 | f12 r4 | > d4 d2 f4 d2 < b-4 | \
                    > c4 < a2 > c4 < a2 f4 | g4 a2 b-2 > d4 < b-4 | > c4 < b-2 g6 e4 | f2 g2 a2 > c4 < a2 > c4 < | \
                    > d4 c2 < a6 f4 | g4 a2 > c2 < g4 e4 | f12 r4",
                harm: "o3 l2 r a > c < a > c f c < a | r a > c < a > c f c < a | r b- > d < b- > d f d < b- | \
                    r g > c < g > c e c < g | r a > d < a > d f d < a | r b- > d < b- > d f d < b- | r g > c < g > c e c < g | \
                    r a > c < a > c f c < a | r b- > d < b- > d f d < b- | r a > c < a > c f c < a | r b- > d < b- > d g d < b- | \
                    r g > c < g > c e c < g | r a > c < a > c f c < a | r a > d < a > d f d < a | r g > c < g > c e c < g | \
                    r a > c < a > c f c < a",
                bass: "o2 f6 c6 f4 | f6 c6 f4 | b-6 f6 b-4 | c6 g6 c4 | d6 a6 d4 | b-6 f6 b-4 | c6 g6 c4 | f6 c6 f4 | \
                    b-6 f6 b-4 | f6 c6 a4 | g6 d6 g4 | c6 g6 c4 | f6 c6 f4 | d6 a6 d4 | c6 g6 c4 | f6 c6 f4",
                drum: "k4 h2 k4 h2 h4",
            },
            &LEAVES,
        ),
        // Slow, with a swing like a camel's, and the second note of the scale a little too low, as it ought to be out there.
        Tune::Dunes => (
            Song {
                bpm: 96,
                looped: true,
                lead: "o4 d6 e-2 f#4 a4 | a8 b-4 a4 | g6 f#2 e-4 g4 | d12 r4 | \
                    a6 b-2 > c4 < b-4 | a4 g4 b-4 g4 | a6 g2 f#4 a4 | d12 r4 | \
                    > d6 c2 < b-4 a4 | b-4 > c4 < b-4 g4 | g6 a2 b-4 g4 | a12 r4 | \
                    > d6 e-2 d4 c4 < | b-4 a4 g4 d4 | g6 f#2 e-4 c4 | d12 r4",
                harm: "o3 l2 a > d < f# a > d < a f# a | a > d < f# a > d < a f# a | \
                    g > c e- c < g > c e- < g | a > d < f# a > d < a f# a | \
                    a > d < f# a > d < a f# a | g b- > d < b- g b- > d < b- | \
                    a > d < f# a > d < a f# a | a > d < f# a > d < a f# a | \
                    g b- > d < b- g b- > d < b- | g b- > e- < b- g b- > e- < b- | \
                    g b- > d < b- g b- > d < b- | a > d < f# a > d < a f# a | \
                    a > d < f# a > d < a f# a | g b- > d < b- g b- > d < b- | \
                    g > c e- c < g > c e- < g | a > d < f# a > d < a f# a",
                bass: "o2 d6 d2 a4 d4 | d6 d2 g4 d4 | c6 c2 g4 c4 | d6 d2 a4 d4 | \
                    d6 d2 a4 d4 | g6 g2 > d4 < g4 | d6 d2 a4 d4 | d6 d2 a4 d4 | \
                    g6 g2 > d4 < g4 | e-6 e-2 b-4 e-4 | g6 g2 > d4 < g4 | d6 d2 a4 d4 | \
                    d6 d2 a4 d4 | g6 g2 > d4 < g4 | c6 c2 g4 c4 | d6 d2 a4 d4",
                drum: "k6 h2 k4 h2 h2",
            },
            &LEAVES,
        ),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::audio::{parse, parse_bars, Synth, RATE};
    use crate::world::maps::*;

    const MAJOR: &[i32] = &[0, 2, 4, 5, 7, 9, 11];
    const MINOR: &[i32] = &[0, 2, 3, 5, 7, 8, 10];
    /// Tune, sixteenths in a bar, sixteenths in a beat (a list, as some beats are uneven), home note, scale, and the
    /// notes borrowed from outside it on purpose.
    type Row = (Tune, usize, &'static [usize], i32, &'static [i32], &'static [i32]);
    const NEW: [Row; 22] = [
        (Tune::Mossmere, 12, &[4, 4, 4], 5, MAJOR, &[]),
        (Tune::Kilnrow, 12, &[3, 3, 3, 3], 7, &[0, 2, 4, 5, 7, 9, 10], &[11]),
        (Tune::Saltspire, 16, &[6, 2, 4, 4], 10, MAJOR, &[]),
        (Tune::Whisper, 12, &[6, 6], 4, &[0, 2, 3, 5, 7, 9, 10], &[]),
        (Tune::Fell, 16, &[4, 4, 4, 4], 4, &[0, 2, 4, 5, 7, 9, 10], &[]),
        (Tune::Tallow, 12, &[4, 4, 4], 2, MINOR, &[9, 11]),
        (Tune::Grotto, 16, &[6, 2, 4, 4], 2, &[0, 2, 4, 6, 7, 9, 11], &[]),
        (Tune::Vault, 24, &[4, 4, 4, 4, 4, 4], 7, MINOR, &[2, 11]),
        (Tune::Harbour, 12, &[6, 6], 2, &[0, 2, 4, 5, 7, 9, 10], &[]),
        (Tune::Rime, 18, &[6, 6, 6], 8, MAJOR, &[]),
        (Tune::Cider, 12, &[4, 4, 4], 9, MAJOR, &[]),
        (Tune::Flats, 14, &[4, 4, 6], 11, MINOR, &[]),
        (Tune::Ash, 16, &[3, 3, 3, 3, 4], 1, &[0, 1, 3, 5, 7, 8, 10], &[]),
        (Tune::Foundry, 16, &[4, 4, 4, 4], 5, MINOR, &[11]),
        (Tune::Night, 20, &[12, 8], 3, MAJOR, &[8]),
        (Tune::Star, 16, &[4, 4, 4, 4], 4, &[0, 2, 4, 6, 7, 9, 11], &[]),
        (Tune::Sound, 12, &[6, 6], 7, MAJOR, &[]),
        (Tune::Quay, 16, &[4, 4, 4, 4], 2, MAJOR, &[]),
        (Tune::Strand, 12, &[4, 4, 4], 4, &[0, 2, 3, 5, 7, 9, 10], &[]),
        (Tune::Sedge, 16, &[4, 4, 4, 4], 0, MAJOR, &[]),
        (Tune::Canopy, 16, &[6, 6, 4], 5, MAJOR, &[]),
        (Tune::Dunes, 16, &[4, 4, 4, 4], 2, &[0, 1, 4, 5, 7, 8, 10], &[]),
    ];
    fn midi(f: f32) -> i32 {
        (69.0 + 12.0 * (f / 440.0).log2()).round() as i32
    }

    #[test]
    fn every_part_is_well_formed() {
        let mut bad = vec![];
        for (t, bar, beats, home, scale, borrowed) in NEW {
            let s = song(t).unwrap().0;
            assert_eq!(beats.iter().sum::<usize>(), bar);
            let parts = [("lead", s.lead, 60, 88), ("harm", s.harm, 52, 76), ("bass", s.bass, 34, 52)];
            let total = parse(s.lead).len();
            for (n, p, lo, hi) in parts {
                let (notes, bars) = parse_bars(p);
                let mut at = 0;
                for (i, end) in bars.into_iter().enumerate() {
                    if end - at != bar {
                        bad.push(format!("{t:?} {n} bar {}: {} of {bar}", i + 1, end - at));
                    }
                    at = end;
                }
                if notes.len() != total {
                    bad.push(format!("{t:?} {n} is {} long, lead {total}", notes.len()));
                }
                if p.matches('<').count() != p.matches('>').count() {
                    bad.push(format!("{t:?} {n} octaves drift"));
                }
                let mut out = 0;
                for (k, &(f, hit)) in notes.iter().enumerate().filter(|(_, n)| n.1 && n.0 > 0.0) {
                    let (m, _) = (midi(f), hit);
                    let deg = (m - home).rem_euclid(12);
                    if m < lo || m > hi {
                        bad.push(format!("{t:?} {n} bar {}: note {m} out of range", k / bar + 1));
                    }
                    if !scale.contains(&deg) {
                        out += 1;
                        if !borrowed.contains(&deg) {
                            bad.push(format!("{t:?} {n} bar {}: degree {deg} out of key", k / bar + 1));
                        }
                    }
                }
                if out * 4 > notes.iter().filter(|n| n.1).count() {
                    bad.push(format!("{t:?} {n} strays from its key: {out}"));
                }
            }
            let d = parse(s.drum).len();
            if d > 0 && (!d.is_multiple_of(bar) || !total.is_multiple_of(d)) {
                bad.push(format!("{t:?} drums do not fit: {d}"));
            }
            let secs = t.samples() as f32 / RATE as f32;
            if !(18.0..45.0).contains(&secs) {
                bad.push(format!("{t:?} lasts {secs} s"));
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// Nothing grinds where the beat falls: no semitone (or its octaves) between two parts, and no lead at odds with
    /// the bass.
    #[test]
    fn strong_beats_are_clear() {
        // Colour that is meant: (tune, bar).
        const MEANT: &[(Tune, usize)] = &[(Tune::Grotto, 7)]; // the raised fourth that makes it lydian
        let mut bad = vec![];
        for (t, bar, beats, ..) in NEW {
            let s = song(t).unwrap().0;
            let p = [parse(s.lead), parse(s.harm), parse(s.bass)];
            for b in 0..p[0].len() / bar {
                let mut at = b * bar;
                for len in beats {
                    let n: Vec<_> = p.iter().map(|v| (v[at].0 > 0.0).then(|| midi(v[at].0))).collect();
                    for (x, y, what) in [(0, 1, "lead/harm"), (0, 2, "lead/bass"), (1, 2, "harm/bass")] {
                        let (Some(u), Some(l)) = (n[x], n[y]) else { continue };
                        let d = (u - l).rem_euclid(12);
                        if (d == 1 || d == 11 || (d == 6 && y == 2 && x == 0)) && !MEANT.contains(&(t, b + 1)) {
                            bad.push(format!(
                                "{t:?} bar {} step {}: {what} {u} over {l}, {d} apart",
                                b + 1,
                                at - b * bar
                            ));
                        }
                    }
                    at += len;
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    fn render(tune: Tune, veil: bool) -> Vec<f32> {
        let mut y = Synth::new();
        y.play(tune);
        y.veil(veil);
        let mut v = vec![0i16; tune.samples() * 2 + RATE as usize / 4];
        y.fill(&mut v);
        v.into_iter().map(|s| s as f32 / 32768.0).collect()
    }

    fn rms(v: &[f32]) -> f32 {
        (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt()
    }

    /// Rough loudness: the bass counts for less, as it does to the ear and to a phone's speaker.
    fn loudness(v: &[f32]) -> f32 {
        let (mut x, mut y) = (0.0, 0.0);
        rms(&v
            .iter()
            .map(|&s| {
                y = 0.92 * (y + s - x);
                x = s;
                y
            })
            .collect::<Vec<_>>())
    }

    #[test]
    fn levels_sit_with_the_original_tunes() {
        let mut bad = vec![];
        let old: Vec<f32> = Tune::ALL[..11].iter().map(|&t| loudness(&render(t, false)[..t.samples()])).collect();
        let (lo, hi) = (old.iter().cloned().fold(9.0, f32::min), old.iter().cloned().fold(0.0, f32::max));
        for t in Tune::ALL {
            for veil in [false, true] {
                let v = render(t, veil);
                let n = t.samples();
                let peak = v.iter().fold(0f32, |a, b| a.max(b.abs()));
                let l = loudness(&v[..n]);
                // The jump at the loop point against the biggest jump inside the tune, and the gap around the loop.
                let jump = |r: std::ops::Range<usize>| r.map(|i| (v[i] - v[i - 1]).abs()).fold(0.0, f32::max);
                let (seam, inside) = (jump(n - 4..n + 4), jump(1..n - 8));
                let quiet = v[..n + RATE as usize / 4]
                    .chunks(RATE as usize / 20)
                    .fold(
                        (0, 0),
                        |(run, most), c| if rms(c) < 0.004 { (run + 1, most.max(run + 1)) } else { (0, most) },
                    )
                    .1;
                println!(
                    "{t:?}{} {:.1}s peak {peak:.2} rms {:.3} loud {l:.3} seam {seam:.3}/{inside:.3} quiet {:.2}s",
                    if veil { "~" } else { "" },
                    n as f32 / RATE as f32,
                    rms(&v[..n]),
                    quiet as f32 / 20.0
                );
                if t == Tune::Win || !NEW.iter().any(|r| r.0 == t) {
                    continue;
                }
                if peak > 0.7 {
                    bad.push(format!("{t:?} peaks at {peak}"));
                }
                if !veil && !(lo * 0.9..hi * 1.1).contains(&l) {
                    bad.push(format!("{t:?} loudness {l}, originals {lo} to {hi}"));
                }
                if veil && l < lo * 0.35 {
                    bad.push(format!("{t:?} fades out under the Hush: {l}"));
                }
                if seam > inside {
                    bad.push(format!("{t:?} clicks as it loops"));
                }
                if quiet > 14 {
                    bad.push(format!("{t:?} falls silent"));
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
    fn every_place_has_its_own_tune() {
        let outer = [
            WHISPER, GROTTO, FELL, VAULT, TALLOW, LOW, RIME, CIDER, FLATS, ASH, FOUNDRY, NIGHT, STAR, MOSS, KILN, SALT,
        ];
        for (i, &m) in outer.iter().enumerate() {
            assert!(NEW.iter().any(|r| r.0 == MAPS[m].tune), "{} borrows a tune", MAPS[m].name);
            for &n in &outer[..i] {
                assert!(MAPS[m].tune != MAPS[n].tune, "{} and {} share a tune", MAPS[m].name, MAPS[n].name);
            }
        }
        for m in [WICK, LODGE, HMOSS, HKILN, HSALT, HLOW] {
            assert_eq!(MAPS[m].tune, Tune::Town, "{}", MAPS[m].name);
        }
        // Different in substance too: no two melodies open alike, even moved to another key.
        let shape = |t: Tune| {
            let v: Vec<_> = parse(song(t).unwrap().0.lead)
                .into_iter()
                .enumerate()
                .filter(|(_, n)| n.1 && n.0 > 0.0)
                .map(|(k, n)| (k as i32, midi(n.0)))
                .collect();
            v.windows(2).take(7).map(|w| (w[1].0 - w[0].0, w[1].1 - w[0].1)).collect::<Vec<_>>()
        };
        for (i, a) in NEW.iter().enumerate() {
            for b in &NEW[..i] {
                assert_ne!(shape(a.0), shape(b.0), "{:?} {:?}", a.0, b.0);
            }
        }
    }

    #[test]
    fn relighting_brings_the_band_back() {
        let mut y = Synth::new();
        y.play(Tune::Mossmere);
        y.veil(true);
        let n = Tune::Mossmere.samples();
        let mut a = vec![0i16; n];
        y.fill(&mut a);
        y.veil(false);
        y.fill(&mut vec![0i16; n]);
        let mut b = vec![0i16; n];
        y.fill(&mut b);
        let l = |v: &[i16]| loudness(&v.iter().map(|&s| s as f32 / 32768.0).collect::<Vec<_>>());
        assert!(l(&a) < l(&b) * 0.8, "{} {}", l(&a), l(&b));
    }

    /// In the real game: Mossmere is held back until its beacon is lit, and swells the moment it is.
    #[test]
    fn the_game_lifts_the_hush() {
        use crate::{
            battle::Kin,
            game::{Game, Pad},
        };
        let mut h = Game::new(9, None);
        h.party = vec![Kin::new(2, 9)];
        h.flags[F_START] = true;
        let s = crate::common::moved(&h.to_save(), MOSS, 13, 6, 1);
        let mut g = Game::new(7, Some(&s));
        for _ in 0..6 {
            g.tick(0);
        }
        g.tick(Pad::A);
        for _ in 0..60 {
            g.tick(0);
        }
        assert!(g.in_world() && g.map == MOSS);
        assert_eq!(g.synth.dim_to, 1.0);
        g.flags[F_BEACON] = true;
        g.tick(0);
        assert_eq!(g.synth.dim_to, 0.0);
    }
}
