//! Tiny chiptune synth and the original score, written in a small note language:
//! `c d# e` notes, `r` rest, `>`/`<` octave up/down, `oN` octave, a number after a
//! note gives its length in sixteenths (default set by `lN`), `|` is ignored.
use crate::engine::score::{Band, Wave};

pub const RATE: u32 = 32000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tune {
    Silence,
    Title,
    Town,
    Road,
    Cave,
    Shore,
    Marsh,
    Battle,
    Warden,
    Hush,
    Win,
    Dawn,
    // These are written out in `score.rs`.
    Mossmere,
    Kilnrow,
    Saltspire,
    Whisper,
    Fell,
    Tallow,
    Grotto,
    Vault,
    Harbour,
    Rime,
    Cider,
    Flats,
    Ash,
    Foundry,
    Night,
    Star,
    Sound,
    Quay,
    Strand,
    Sedge,
    Canopy,
    Dunes,
}

impl Tune {
    pub const ALL: [Tune; 33] = {
        use Tune::*;
        [
            Title, Town, Road, Cave, Shore, Marsh, Battle, Warden, Hush, Win, Dawn, Mossmere, Kilnrow, Saltspire,
            Whisper, Fell, Tallow, Grotto, Vault, Harbour, Rime, Cider, Flats, Ash, Foundry, Night, Star, Sound, Quay,
            Strand, Sedge, Canopy, Dunes,
        ]
    };
    /// Samples in one time through.
    pub fn samples(self) -> usize {
        score(self).map_or(0, |(s, _)| (parse(s.lead).len() as f32 * step_len(s.bpm)).round() as usize)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sfx {
    Blip,
    Ok,
    Back,
    Bump,
    Hit,
    Strong,
    Heal,
    Level,
    Door,
    Alert,
    Catch,
    Flicker,
    Faint,
    Beacon,
    Coin,
    Roll,
    Thud,
    Clunk,
    Turn,
    Chime,
    Bell,
    Solve,
    Splash,
    Reel,
    Puff,
    Ting,
    Mount,
    Spoke,
}

pub(crate) struct Song {
    pub bpm: u32,
    pub looped: bool,
    pub lead: &'static str,
    pub harm: &'static str,
    pub bass: &'static str,
    pub drum: &'static str,
}

fn step_len(bpm: u32) -> f32 {
    RATE as f32 * 60.0 / bpm as f32 / 4.0
}

/// A song, and its band if it isn't the original one.
fn score(t: Tune) -> Option<(Song, Option<&'static Band>)> {
    song(t).map(|s| (s, None)).or_else(|| crate::engine::score::song(t).map(|(s, b)| (s, Some(b))))
}

fn song(tune: Tune) -> Option<Song> {
    Some(match tune {
        Tune::Title => Song {
            bpm: 84,
            looped: true,
            lead: "o5 l2 d4 a4 f#2 e2 d4 | b4 <a4> e8 | g4 f#2 e2 d4 <b4> | c#4 e4 <a8> | d4 a4 b2 a2 f#4 | \
                g4 e4 c#8 | <b4> d4 g4 f#4 | e4 c#4 d8",
            harm: "o4 l2 f# a f# a f# a f# a | g b g b g b g b | e g e g e g e g | e a e a e a e a | \
                f# a f# a f# a f# a | g b g b e a e a | g b g b g b g b | e a e a f# a f# a",
            bass: "o2 d16 | g16 | e16 | a16 | d16 | g8 a8 | g16 | a8 d8",
            drum: "",
        },
        Tune::Town => Song {
            bpm: 104,
            looped: true,
            lead: "o5 l2 c e g4 e d c4 | d f a4 g f d4 | e g > c4 < b a g4 | a g f e d8 | c e g4 a g e4 | \
                f a > c4 < a g f4 | e d c <b> c e d <b> | c8 r8",
            harm: "o4 l4 e g e g | f a f a | e g e g | f a f <b> | e g e g | f a f a | g e f d | e g e4 r4",
            bass: "o2 l8 c g | d a | c e | f g | c a | f d | g g | c g4 c4",
            drum: "k4 h4 s4 h4",
        },
        Tune::Road => Song {
            bpm: 126,
            looped: true,
            lead: "o5 l2 g4 d g a b a g | e4 c e g4 f# e | d4 <b> d g4 f# g | a8 f#4 d4 | g4 d g a b > d4 < | \
                > c4 < b a g4 e4 | a4 g f# e d e f# | g8 r4 d4",
            harm: "o4 l2 b g d g b g d g | > c < g e g > c < g e g | b g d g b g d g | a f# d f# a f# d f# | \
                b g d g b g d g | > c < g e g > c < g e g | a f# d f# a f# d f# | b g d g b4 r4",
            bass: "o2 l4 g > d < g > d < | c g c g | g > d < g > d < | d a d a | g > d < g > d < | c g c g | \
                d a d a | g > d < g4 d4",
            drum: "k2 h2 s2 h2 k2 k2 s2 h2",
        },
        Tune::Cave => Song {
            bpm: 76,
            looped: true,
            lead: "o4 l4 r8 e4 g4 | f#12 r4 | r8 b4 a4 | g8 e8 | r8 e4 > c4 < | b12 a4 | g4 f#4 d#8 | e12 r4",
            harm: "o5 l2 e r r <b> r r g r | d# r r <b> r r f# r | e r r <a> r r c r | e r r <b> r r g r | \
                e r r c r r <a> r | d# r r <b> r r f# r | <a> r r f# r r d# r | e r r <b> r r r r",
            bass: "o2 l16 e | <b> | a | e | a | <b> | b | e",
            drum: "h8 r8",
        },
        Tune::Shore => Song {
            bpm: 116,
            looped: true,
            lead: "o5 l2 a6 f4 a2 > c4 < | b-6 g6 r4 | a4 g f e4 c4 | d12 r4 | a6 f4 a2 > d4 < | > c6 < b-6 g4 | \
                f4 a4 g4 e4 | f12 r4",
            harm: "o4 l2 a > c < a f a > c < a f | b- g d g b- g d g | a f c f g e c e | a f d f a f d f | \
                a > c < a f a > c < a f | b- g d g b- g e g | a f c f b- g e g | a f c f a4 r4",
            bass: "o2 l6 f > c < f4 | g > d < g4 | f8 c8 | d a d4 | f > c < f4 | g > d < c4 | f8 c8 | f > c < f4",
            drum: "k6 k2 s4 h4",
        },
        Tune::Marsh => Song {
            bpm: 70,
            looped: true,
            lead: "o4 l4 a8 > c4 < b4 | e12 r4 | f8 a4 g#4 | e12 r4 | > d8 c4 < b4 | a4 > c4 < e8 | f4 e4 d4 g#4 | \
                a12 r4",
            harm: "o3 l8 a > e < | g# > e < | a > d < | g# b | a > f < | a > e < | a b | a > e <",
            bass: "o2 l16 a | e | d | e | d | a | d8 e8 | a",
            drum: "",
        },
        Tune::Battle => Song {
            bpm: 158,
            looped: true,
            lead: "o5 l2 e e r e g e d <b> | e e r e a g e d | c c r c e c <b a> | <b4> d#4 f#4 b4 | \
                e e r e g e d <b> | e g b a g e d e | > c4 < b2 a4 g2 f#4 | e4 <b> d e4 r4",
            harm: "o4 l2 g b g b g b g b | a > c < a > c < a > c < a > c < | e a e a e a e a | f# b f# b f# b f# b | \
                g b g b g b g b | a > c < a > c < a > c < a > c < | e a e a f# b f# b | g b g b g4 r4",
            bass: "o2 l2 e e > e < e e e > e < e | a a > a < a a a > a < a | a a > a < a a a > a < a | \
                b b > b < b b b > b < b | e e > e < e e e > e < e | a a > a < a a a > a < a | a a a a b b b b | \
                e e > e < e e4 <b4>",
            drum: "k2 h2 s2 h2 k2 k2 s2 h2",
        },
        Tune::Warden => Song {
            bpm: 166,
            looped: true,
            lead: "o5 l2 d4 f a4 g f e | f4 d <a>4 r d e f | g4 b- > d4 c < b- a | a8 e4 c#4 | d4 f a4 > d4 c | \
                < b-4 g d4 g a b- | a4 f d c#4 e a | d8 r4 <a4>",
            harm: "o4 l2 f a f a f a f a | f a f a f a f a | g b- g b- g b- g b- | e a e a e a c# a | \
                f a f a f a f a | g b- g b- g b- g b- | f a f a e a c# a | f a f a f4 r4",
            bass: "o2 l2 d d a d d d a d | d d a d d d a d | g g > d < g g g > d < g | a a > e < a a a > e < a | \
                d d a d d d a d | g g > d < g g g > d < g | d d a d a a > e < a | d d a d d4 <a4>",
            drum: "k2 h2 s2 k2 h2 k2 s2 s2",
        },
        Tune::Hush => Song {
            bpm: 140,
            looped: true,
            lead: "o4 l4 c6 e-2 g4 f#4 | g8 e-8 | a-6 g2 f4 d4 | <b8> > d8 < | c6 e-2 g4 > c4 < | b-8 a-8 | \
                g4 f4 e-4 d4 | c12 r4",
            harm: "o5 l2 c <g> e- <g> c <g> e- <g> | c <g> e- <g> c <g> e- <g> | c <a-> f <a-> c <a-> f <a-> | \
                <b> <g> d <g> <b> <g> f <g> | c <g> e- <g> c <g> e- <g> | c <a-> e- <a-> c <a-> e- <a-> | \
                <b> <g> d <g> <b> <g> d <g> | c <g> e- <g> c4 r4",
            bass: "o2 l2 c c c g c c c g | c c c g c c c g | f f f > c < f f f > c < | g g g > d < g g g > d < | \
                c c c g c c c g | a- a- a- > e- < a- a- a- > e- < | g g g > d < g g g g | c c c g c4 <g4>",
            drum: "k2 k2 h2 k2 s2 h2 k2 h2",
        },
        Tune::Win => Song {
            bpm: 132,
            looped: false,
            lead: "o5 l2 c c c e g4 e2 g2 | > c12 r4 <",
            harm: "o4 l2 e e e g > c4 < g2 > c2 < | > e12 r4 <",
            bass: "o3 l4 c g c g | c12 r4",
            drum: "",
        },
        Tune::Dawn => Song {
            bpm: 96,
            looped: true,
            lead: "o5 l4 d f# a8 | b4 a f#8 | g b > d8 < | a12 r4 | > d < b a f# | g f# e8 | d e f# c#4 | d12 r4",
            harm: "o4 l2 f# a > d < a f# a > d < a | g b > d < b g b > d < b | g b > d < b g b > d < b | \
                a > c# e c# < a > c# e c# < | f# a > d < a f# a > d < a | g b > d < b g b > d < b | \
                f# a > d < a e a > c# < a | f# a > d < a f#4 r4",
            bass: "o2 l8 d a | g > d < | g > d < | a e | d a | g e | d a | d a4 d4",
            drum: "k4 h4 s4 h4",
        },
        _ => return None,
    })
}

/// Parse to one (freq, retrigger) entry per sixteenth.
pub(crate) fn parse(s: &str) -> Vec<(f32, bool)> {
    parse_bars(s).0
}

/// Also reports where each `|` fell, so tests can check the bars.
pub(crate) fn parse_bars(s: &str) -> (Vec<(f32, bool)>, Vec<usize>) {
    let mut bars = vec![];
    let b: Vec<char> = s.chars().collect();
    let (mut oct, mut len, mut i) = (4i32, 4usize, 0usize);
    let mut out = vec![];
    let num = |i: &mut usize| {
        let st = *i;
        while *i < b.len() && b[*i].is_ascii_digit() {
            *i += 1;
        }
        b[st..*i].iter().collect::<String>().parse::<usize>().ok()
    };
    while i < b.len() {
        let c = b[i];
        i += 1;
        match c {
            'o' => oct = num(&mut i).unwrap() as i32,
            'l' => len = num(&mut i).unwrap(),
            '>' => oct += 1,
            '<' => oct -= 1,
            'a'..='g' | 'r' => {
                let mut semi = match c {
                    'c' => 0,
                    'd' => 2,
                    'e' => 4,
                    'f' => 5,
                    'g' => 7,
                    'a' => 9,
                    _ => 11,
                };
                if i < b.len() && b[i] == '#' {
                    semi += 1;
                    i += 1;
                } else if i < b.len() && b[i] == '-' {
                    semi -= 1;
                    i += 1;
                }
                let n = num(&mut i).unwrap_or(len);
                let f = if c == 'r' {
                    0.0
                } else {
                    440.0 * 2f32.powf((oct * 12 + semi - 57) as f32 / 12.0)
                };
                for k in 0..n {
                    out.push((f, k == 0));
                }
            }
            'k' | 's' | 'h' | 't' => {
                let n = num(&mut i).unwrap_or(len);
                let v = match c {
                    'k' => 1.0,
                    's' => 2.0,
                    'h' => 3.0,
                    _ => 4.0,
                };
                for k in 0..n {
                    out.push((v, k == 0));
                }
            }
            '|' => bars.push(out.len()),
            _ => {}
        }
    }
    bars.push(out.len());
    (out, bars)
}

/// One drum, `e` seconds after it was struck; `n` is noise.
fn drum(d: f32, e: f32, n: f32) -> f32 {
    if d == 1.0 {
        (e * 420.0 * (-e * 14.0).exp()).sin() * 0.34 * (-e * 16.0).exp()
    } else if d == 2.0 {
        n * 0.17 * (-e * 24.0).exp()
    } else if d == 3.0 {
        n * 0.07 * (-e * 70.0).exp()
    } else if d == 4.0 {
        ((e * 11750.0).sin() + (e * 18240.0).sin()) * 0.035 * (-e * 26.0).exp()
    } else {
        0.0
    }
}

struct Voice {
    f0: f32,
    f1: f32,
    t: f32,
    dur: f32,
    noise: f32,
    ph: f32,
}

pub struct Synth {
    tune: Tune,
    resume: Tune,
    tracks: [Vec<(f32, bool)>; 4],
    looped: bool,
    step_len: f32,
    clock: f32,
    step: usize,
    ph: [f32; 3],
    env: [f32; 4],
    seed: u32,
    band: Option<&'static Band>,
    /// Each part's level and pitch, eased so that notes neither start nor stop with a click.
    amp: [f32; 3],
    hz: [f32; 3],
    echo: Vec<f32>,
    echo_at: usize,
    /// 1 while an area is still under the Hush, 0 once it is lit; `fresh` skips the fade when a tune starts.
    dim: f32,
    pub(crate) dim_to: f32,
    fresh: bool,
    low: f32,
    sfx: Vec<Voice>,
    pub music_vol: f32,
    pub sfx_vol: f32,
}

impl Default for Synth {
    fn default() -> Self {
        Self::new()
    }
}

impl Synth {
    pub fn new() -> Self {
        Synth {
            tune: Tune::Silence,
            resume: Tune::Silence,
            tracks: Default::default(),
            looped: true,
            step_len: 1.0,
            clock: 0.0,
            step: 0,
            ph: [0.0; 3],
            env: [9.0; 4],
            seed: 0x1234567,
            band: None,
            amp: [0.0; 3],
            hz: [0.0; 3],
            echo: vec![],
            echo_at: 0,
            dim: 0.0,
            dim_to: 0.0,
            fresh: true,
            low: 0.0,
            sfx: vec![],
            music_vol: 0.7,
            sfx_vol: 0.8,
        }
    }

    pub fn play(&mut self, tune: Tune) {
        if tune == self.tune {
            return;
        }
        self.resume = if tune == Tune::Win { self.tune } else { Tune::Silence };
        self.tune = tune;
        self.tracks = Default::default();
        self.band = None;
        self.echo.clear();
        if let Some((s, band)) = score(tune) {
            self.tracks = [parse(s.lead), parse(s.harm), parse(s.bass), parse(s.drum)];
            self.looped = s.looped;
            self.step_len = step_len(s.bpm);
            self.band = band;
            if let Some(b) = band {
                self.echo.resize((self.step_len * b.echo.0 as f32) as usize, 0.0);
            }
        }
        self.clock = 0.0;
        self.step = 0;
        self.env = [9.0; 4];
        self.amp = [0.0; 3];
        (self.echo_at, self.low, self.fresh) = (0, 0.0, true);
        self.trigger();
    }

    /// Under the Hush the newer tunes lose their drums and sound far off. The original tunes always play as written.
    pub fn veil(&mut self, on: bool) {
        self.dim_to = if on { 1.0 } else { 0.0 };
        if std::mem::take(&mut self.fresh) {
            self.dim = self.dim_to;
        }
    }

    fn trigger(&mut self) {
        for (i, t) in self.tracks.iter().enumerate() {
            if !t.is_empty() && t[self.step % t.len()].1 {
                self.env[i] = 0.0;
            }
        }
    }

    /// A single soft note, such as a frog's or a glintstone's.
    pub fn note(&mut self, hz: f32) {
        if self.sfx.len() > 24 {
            self.sfx.clear();
        }
        for (f, dur) in [(hz, 0.34), (hz * 2.0, 0.12)] {
            self.sfx.push(Voice { f0: f * 0.94, f1: f, t: 0.0, dur, noise: 0.0, ph: 0.0 });
        }
    }

    pub fn sfx(&mut self, s: Sfx) {
        // (delay, start Hz, end Hz, duration, noise mix)
        let v: &[(f32, f32, f32, f32, f32)] = match s {
            Sfx::Blip => &[(0., 880., 880., 0.03, 0.)],
            Sfx::Ok => &[(0., 660., 660., 0.05, 0.), (0.05, 990., 990., 0.07, 0.)],
            Sfx::Back => &[(0., 520., 390., 0.08, 0.)],
            Sfx::Bump => &[(0., 130., 80., 0.08, 0.2)],
            Sfx::Hit => &[(0., 300., 80., 0.16, 0.7)],
            Sfx::Strong => &[(0., 520., 60., 0.30, 0.6), (0.05, 260., 90., 0.25, 0.8)],
            Sfx::Heal => &[
                (0., 523., 523., 0.1, 0.),
                (0.1, 659., 659., 0.1, 0.),
                (0.2, 784., 784., 0.1, 0.),
                (0.3, 1047., 1047., 0.25, 0.),
            ],
            Sfx::Level => &[
                (0., 587., 587., 0.08, 0.),
                (0.08, 740., 740., 0.08, 0.),
                (0.16, 880., 880., 0.08, 0.),
                (0.24, 1175., 1175., 0.3, 0.),
            ],
            Sfx::Door => &[(0., 200., 320., 0.1, 0.3), (0.1, 320., 240., 0.1, 0.2)],
            Sfx::Alert => &[(0., 740., 1480., 0.12, 0.), (0.14, 1480., 1480., 0.12, 0.)],
            Sfx::Catch => &[
                (0., 784., 784., 0.12, 0.),
                (0.12, 988., 988., 0.12, 0.),
                (0.24, 1175., 1175., 0.12, 0.),
                (0.36, 1568., 1568., 0.4, 0.),
            ],
            Sfx::Flicker => &[(0., 440., 620., 0.12, 0.05)],
            Sfx::Faint => &[(0., 440., 70., 0.5, 0.15)],
            Sfx::Beacon => &[
                (0., 90., 700., 0.9, 0.35),
                (0.7, 880., 880., 0.3, 0.),
                (0.9, 1109., 1109., 0.3, 0.),
                (1.1, 1319., 1319., 0.7, 0.),
            ],
            Sfx::Splash => &[(0., 700., 180., 0.14, 0.75), (0.08, 420., 900., 0.08, 0.3)],
            Sfx::Reel => &[(0., 1200., 1000., 0.02, 0.35)],
            Sfx::Puff => &[(0., 210., 150., 0.16, 0.85)],
            Sfx::Roll => &[(0., 70., 52., 0.26, 0.75), (0.06, 95., 60., 0.16, 0.6)],
            Sfx::Thud => &[(0., 150., 40., 0.28, 0.55), (0.04, 90., 45., 0.3, 0.8)],
            Sfx::Clunk => &[(0., 210., 120., 0.07, 0.35), (0.07, 110., 70., 0.12, 0.45)],
            Sfx::Turn => &[(0., 700., 940., 0.04, 0.15), (0.05, 940., 1250., 0.05, 0.1)],
            Sfx::Chime => &[(0., 1568., 1568., 0.18, 0.), (0.06, 2093., 2093., 0.3, 0.)],
            Sfx::Bell => &[(0., 494., 490., 0.9, 0.), (0., 1245., 1238., 0.5, 0.), (0.35, 494., 490., 0.8, 0.)],
            Sfx::Solve => &[
                (0., 523., 523., 0.12, 0.),
                (0.1, 784., 784., 0.12, 0.),
                (0.2, 1047., 1047., 0.14, 0.),
                (0.32, 1319., 1319., 0.45, 0.),
                (0.1, 80., 55., 0.6, 0.6),
            ],
            // A thumb bell: the hammer strikes twice.
            Sfx::Ting => &[
                (0., 2349., 2345., 0.22, 0.),
                (0., 3729., 3720., 0.12, 0.),
                (0.13, 2349., 2345., 0.5, 0.),
                (0.13, 3729., 3720., 0.2, 0.),
            ],
            Sfx::Mount => &[
                (0., 240., 420., 0.07, 0.3),
                (0.08, 1760., 1760., 0.03, 0.2),
                (0.12, 1760., 1760., 0.03, 0.2),
                (0.15, 2093., 2093., 0.04, 0.2),
            ],
            Sfx::Spoke => &[(0., 1500., 900., 0.012, 0.6)],
            Sfx::Coin => &[(0., 1319., 1319., 0.05, 0.), (0.05, 1760., 1760., 0.15, 0.)],
        };
        if self.sfx.len() > 24 {
            self.sfx.clear();
        }
        for &(d, f0, f1, dur, noise) in v {
            self.sfx.push(Voice { f0, f1, t: -d, dur, noise, ph: 0.0 });
        }
    }

    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed & 0xffff) as f32 / 32768.0 - 1.0
    }

    /// One sample from a band out of `score.rs`.
    fn play_band(&mut self, b: &Band, dt: f32) -> f32 {
        let mut part = [0.0; 3];
        for (i, out) in part.iter_mut().enumerate() {
            let f = self.tracks[i][self.step % self.tracks[i].len()].0;
            self.env[i] += dt;
            let (e, v) = (self.env[i], &b.parts[i]);
            let level = if f == 0.0 {
                0.0
            } else {
                self.hz[i] = f;
                (e * v.attack).min(1.0) * (v.hold + (1.0 - v.hold) * (-e * v.fade).exp())
            };
            self.amp[i] += (level - self.amp[i]) * 0.02;
            if self.amp[i] < 1e-4 {
                continue;
            }
            let vib = if i == 0 && e > 0.25 { 1.0 + 0.004 * (e * 34.0).sin() } else { 1.0 };
            self.ph[i] = (self.ph[i] + self.hz[i] * vib * dt).fract();
            let p = self.ph[i];
            let tri = |p: f32| 4.0 * (p - 0.5).abs() - 1.0;
            // A pulse is centred on zero, so that its level can move without a thump.
            let w = match v.wave {
                Wave::Pulse(d) => (if p < d { 1.0 } else { -d / (1.0 - d) }) * if d < 0.5 { 1.0 } else { 2.0 * d },
                Wave::Tri => tri(p),
                Wave::Bell => tri(p) + 0.35 * tri((p * 4.0).fract()) * (-e * 11.0).exp(),
            };
            *out = w * v.vol * self.amp[i];
        }
        let mut m = part[0] + part[1];
        if !self.echo.is_empty() {
            let back = self.echo[self.echo_at];
            m += back;
            self.echo[self.echo_at] = m * b.echo.1;
            self.echo_at = (self.echo_at + 1) % self.echo.len();
        }
        m += part[2];
        self.dim += (self.dim_to - self.dim).clamp(-dt, dt);
        if !self.tracks[3].is_empty() {
            let d = self.tracks[3][self.step % self.tracks[3].len()].0;
            self.env[3] += dt;
            let n = self.noise();
            m += drum(d, self.env[3], n) * b.drums * (1.0 - self.dim);
        }
        self.low += (m - self.low) * 0.16;
        (m + (self.low - m) * self.dim) * (1.0 - 0.2 * self.dim)
    }

    fn sample(&mut self) -> f32 {
        let dt = 1.0 / RATE as f32;
        let mut m = 0.0;
        if let Some(b) = self.band {
            m = self.play_band(b, dt);
        }
        for i in 0..3 {
            if self.band.is_some() || self.tracks[i].is_empty() {
                continue;
            }
            let f = self.tracks[i][self.step % self.tracks[i].len()].0;
            self.env[i] += dt;
            if f == 0.0 {
                continue;
            }
            let e = self.env[i];
            let vib = if i == 0 && e > 0.25 { 1.0 + 0.004 * (e * 34.0).sin() } else { 1.0 };
            self.ph[i] = (self.ph[i] + f * vib * dt).fract();
            let p = self.ph[i];
            let att = (e * 120.0).min(1.0);
            m += match i {
                0 => (if p < 0.25 { 1.0 } else { -0.33 }) * 0.17 * att * (0.45 + 0.55 * (-e * 3.0).exp()),
                1 => (if p < 0.5 { 1.0 } else { -1.0 }) * 0.07 * att * (0.25 + 0.75 * (-e * 7.0).exp()),
                _ => (4.0 * (p - 0.5).abs() - 1.0) * 0.30 * att * (0.6 + 0.4 * (-e * 2.0).exp()),
            };
        }
        if self.band.is_none() && !self.tracks[3].is_empty() {
            let d = self.tracks[3][self.step % self.tracks[3].len()].0;
            self.env[3] += dt;
            let (e, n) = (self.env[3], self.noise());
            m += drum(d, e, n);
        }
        self.clock += 1.0;
        if self.clock >= self.step_len {
            self.clock -= self.step_len;
            self.step += 1;
            let n = self.tracks[0].len();
            if n > 0 && self.step >= n {
                self.step = 0;
                if !self.looped {
                    let r = self.resume;
                    self.tune = Tune::Silence;
                    self.tracks = Default::default();
                    self.play(r);
                }
            }
            self.trigger();
        }
        let mut s = 0.0;
        for k in 0..self.sfx.len() {
            let n = self.noise();
            let v = &mut self.sfx[k];
            v.t += dt;
            if v.t < 0.0 || v.t > v.dur {
                continue;
            }
            let q = v.t / v.dur;
            v.ph = (v.ph + (v.f0 + (v.f1 - v.f0) * q) * dt).fract();
            let sq = if v.ph < 0.5 { 1.0 } else { -1.0 };
            s += (sq * (1.0 - v.noise) + n * v.noise) * 0.2 * (1.0 - q) * (v.t * 400.0).min(1.0);
        }
        self.sfx.retain(|v| v.t <= v.dur);
        (m * self.music_vol + s * self.sfx_vol).clamp(-1.0, 1.0)
    }

    pub fn fill(&mut self, out: &mut [i16]) {
        for o in out {
            *o = (self.sample() * 26000.0) as i16;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const FIRST: [Tune; 11] = {
        use Tune::*;
        [Title, Town, Road, Cave, Shore, Marsh, Battle, Warden, Hush, Win, Dawn]
    };

    /// The player likes the original tunes as they are: the notes match a fingerprint, and the sound matches a frozen
    /// copy of the first synth sample for sample, with or without the Hush.
    #[test]
    fn the_original_tunes_never_change() {
        let mut h = 0xcbf29ce484222325u64;
        for t in FIRST {
            let s = song(t).unwrap();
            for b in format!("{} {} {}/{}/{}/{}", s.bpm, s.looped, s.lead, s.harm, s.bass, s.drum).bytes() {
                h = (h ^ b as u64).wrapping_mul(0x100000001b3);
            }
        }
        assert_eq!(h, 15591179353515740413, "an original tune was edited");
        for t in FIRST {
            let s = song(t).unwrap();
            let tr = [parse(s.lead), parse(s.harm), parse(s.bass), parse(s.drum)];
            let step_len = RATE as f32 * 60.0 / s.bpm as f32 / 4.0;
            let n = if s.looped { t.samples() * 2 + 5000 } else { t.samples() - 50 };
            let mut now = vec![0i16; n];
            let mut y = Synth::new();
            y.play(Tune::Star); // whatever played before must leave no trace but the phase
            y.play(t);
            y.veil(true);
            y.fill(&mut now);
            let (mut clock, mut step, mut ph, mut env, mut seed) =
                (0.0f32, 0usize, [0.0f32; 3], [0.0f32; 4], 0x1234567u32);
            for (at, v) in now.into_iter().enumerate() {
                let dt = 1.0 / RATE as f32;
                let mut m = 0.0;
                for i in 0..3 {
                    let f = tr[i][step % tr[i].len()].0;
                    env[i] += dt;
                    if f == 0.0 {
                        continue;
                    }
                    let e = env[i];
                    let vib = if i == 0 && e > 0.25 { 1.0 + 0.004 * (e * 34.0).sin() } else { 1.0 };
                    ph[i] = (ph[i] + f * vib * dt).fract();
                    let p = ph[i];
                    let att = (e * 120.0).min(1.0);
                    m += match i {
                        0 => (if p < 0.25 { 1.0 } else { -0.33 }) * 0.17 * att * (0.45 + 0.55 * (-e * 3.0).exp()),
                        1 => (if p < 0.5 { 1.0 } else { -1.0 }) * 0.07 * att * (0.25 + 0.75 * (-e * 7.0).exp()),
                        _ => (4.0 * (p - 0.5).abs() - 1.0) * 0.30 * att * (0.6 + 0.4 * (-e * 2.0).exp()),
                    };
                }
                if !tr[3].is_empty() {
                    let d = tr[3][step % tr[3].len()].0;
                    env[3] += dt;
                    seed ^= seed << 13;
                    seed ^= seed >> 17;
                    seed ^= seed << 5;
                    let (e, n) = (env[3], (seed & 0xffff) as f32 / 32768.0 - 1.0);
                    m += if d == 1.0 {
                        (e * 420.0 * (-e * 14.0).exp()).sin() * 0.34 * (-e * 16.0).exp()
                    } else if d == 2.0 {
                        n * 0.17 * (-e * 24.0).exp()
                    } else if d == 3.0 {
                        n * 0.07 * (-e * 70.0).exp()
                    } else {
                        0.0
                    };
                }
                clock += 1.0;
                if clock >= step_len {
                    clock -= step_len;
                    step = (step + 1) % tr[0].len();
                    for i in 0..4 {
                        if !tr[i].is_empty() && tr[i][step % tr[i].len()].1 {
                            env[i] = 0.0;
                        }
                    }
                }
                assert_eq!(v, ((m * 0.7).clamp(-1.0, 1.0) * 26000.0) as i16, "{t:?} differs at sample {at}");
            }
        }
    }

    #[test]
    fn channels_line_up() {
        let mut bad = vec![];
        for t in FIRST {
            let s = song(t).unwrap();
            for (n, ch) in [("lead", s.lead), ("harm", s.harm), ("bass", s.bass)] {
                let mut at = 0;
                for (i, end) in parse_bars(ch).1.into_iter().enumerate() {
                    if end - at != 16 {
                        bad.push(format!("{t:?} {n} bar {i}: {}", end - at));
                    }
                    at = end;
                }
            }
            if parse(s.lead).len() != parse(s.harm).len() || parse(s.lead).len() != parse(s.bass).len() {
                bad.push(format!("{t:?} lengths differ"));
            }
            for (n, ch) in [("lead", s.lead), ("harm", s.harm), ("bass", s.bass)] {
                if ch.matches('<').count() != ch.matches('>').count() {
                    bad.push(format!(
                        "{t:?} {n} drifts: {} < vs {} >",
                        ch.matches('<').count(),
                        ch.matches('>').count()
                    ));
                }
            }
            let mut y = Synth::new();
            y.play(t);
            let mut buf = vec![0; RATE as usize];
            y.fill(&mut buf);
            assert!(buf.iter().any(|&v| v.abs() > 500), "{t:?} is silent");
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
