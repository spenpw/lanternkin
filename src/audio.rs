//! Tiny chiptune synth and the original score, written in a small note language:
//! `c d# e` notes, `r` rest, `>`/`<` octave up/down, `oN` octave, a number after a
//! note gives its length in sixteenths (default set by `lN`), `|` is ignored.
pub const RATE: u32 = 32000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tune { Silence, Title, Town, Road, Cave, Shore, Marsh, Battle, Warden, Hush, Win, Dawn }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sfx { Blip, Ok, Back, Bump, Hit, Strong, Heal, Level, Door, Alert, Catch, Flicker, Faint, Beacon, Coin, Roll, Thud, Clunk, Turn, Chime, Bell, Solve, Splash, Reel, Puff }

struct Song { bpm: u32, looped: bool, lead: &'static str, harm: &'static str, bass: &'static str, drum: &'static str }

#[rustfmt::skip]
fn song(t: Tune) -> Option<Song> {
    Some(match t {
        Tune::Silence => return None,
        Tune::Title => Song { bpm: 84, looped: true,
            lead: "o5 l2 d4 a4 f#2 e2 d4 | b4 <a4> e8 | g4 f#2 e2 d4 <b4> | c#4 e4 <a8> | d4 a4 b2 a2 f#4 | g4 e4 c#8 | <b4> d4 g4 f#4 | e4 c#4 d8",
            harm: "o4 l2 f# a f# a f# a f# a | g b g b g b g b | e g e g e g e g | e a e a e a e a | f# a f# a f# a f# a | g b g b e a e a | g b g b g b g b | e a e a f# a f# a",
            bass: "o2 d16 | g16 | e16 | a16 | d16 | g8 a8 | g16 | a8 d8", drum: "" },
        Tune::Town => Song { bpm: 104, looped: true,
            lead: "o5 l2 c e g4 e d c4 | d f a4 g f d4 | e g > c4 < b a g4 | a g f e d8 | c e g4 a g e4 | f a > c4 < a g f4 | e d c <b> c e d <b> | c8 r8",
            harm: "o4 l4 e g e g | f a f a | e g e g | f a f <b> | e g e g | f a f a | g e f d | e g e4 r4",
            bass: "o2 l8 c g | d a | c e | f g | c a | f d | g g | c g4 c4", drum: "k4 h4 s4 h4" },
        Tune::Road => Song { bpm: 126, looped: true,
            lead: "o5 l2 g4 d g a b a g | e4 c e g4 f# e | d4 <b> d g4 f# g | a8 f#4 d4 | g4 d g a b > d4 < | > c4 < b a g4 e4 | a4 g f# e d e f# | g8 r4 d4",
            harm: "o4 l2 b g d g b g d g | > c < g e g > c < g e g | b g d g b g d g | a f# d f# a f# d f# | b g d g b g d g | > c < g e g > c < g e g | a f# d f# a f# d f# | b g d g b4 r4",
            bass: "o2 l4 g > d < g > d < | c g c g | g > d < g > d < | d a d a | g > d < g > d < | c g c g | d a d a | g > d < g4 d4", drum: "k2 h2 s2 h2 k2 k2 s2 h2" },
        Tune::Cave => Song { bpm: 76, looped: true,
            lead: "o4 l4 r8 e4 g4 | f#12 r4 | r8 b4 a4 | g8 e8 | r8 e4 > c4 < | b12 a4 | g4 f#4 d#8 | e12 r4",
            harm: "o5 l2 e r r <b> r r g r | d# r r <b> r r f# r | e r r <a> r r c r | e r r <b> r r g r | e r r c r r <a> r | d# r r <b> r r f# r | <a> r r f# r r d# r | e r r <b> r r r r",
            bass: "o2 l16 e | <b> | a | e | a | <b> | b | e", drum: "h8 r8" },
        Tune::Shore => Song { bpm: 116, looped: true,
            lead: "o5 l2 a6 f4 a2 > c4 < | b-6 g6 r4 | a4 g f e4 c4 | d12 r4 | a6 f4 a2 > d4 < | > c6 < b-6 g4 | f4 a4 g4 e4 | f12 r4",
            harm: "o4 l2 a > c < a f a > c < a f | b- g d g b- g d g | a f c f g e c e | a f d f a f d f | a > c < a f a > c < a f | b- g d g b- g e g | a f c f b- g e g | a f c f a4 r4",
            bass: "o2 l6 f > c < f4 | g > d < g4 | f8 c8 | d a d4 | f > c < f4 | g > d < c4 | f8 c8 | f > c < f4", drum: "k6 k2 s4 h4" },
        Tune::Marsh => Song { bpm: 70, looped: true,
            lead: "o4 l4 a8 > c4 < b4 | e12 r4 | f8 a4 g#4 | e12 r4 | > d8 c4 < b4 | a4 > c4 < e8 | f4 e4 d4 g#4 | a12 r4",
            harm: "o3 l8 a > e < | g# > e < | a > d < | g# b | a > f < | a > e < | a b | a > e <",
            bass: "o2 l16 a | e | d | e | d | a | d8 e8 | a", drum: "" },
        Tune::Battle => Song { bpm: 158, looped: true,
            lead: "o5 l2 e e r e g e d <b> | e e r e a g e d | c c r c e c <b a> | <b4> d#4 f#4 b4 | e e r e g e d <b> | e g b a g e d e | > c4 < b2 a4 g2 f#4 | e4 <b> d e4 r4",
            harm: "o4 l2 g b g b g b g b | a > c < a > c < a > c < a > c < | e a e a e a e a | f# b f# b f# b f# b | g b g b g b g b | a > c < a > c < a > c < a > c < | e a e a f# b f# b | g b g b g4 r4",
            bass: "o2 l2 e e > e < e e e > e < e | a a > a < a a a > a < a | a a > a < a a a > a < a | b b > b < b b b > b < b | e e > e < e e e > e < e | a a > a < a a a > a < a | a a a a b b b b | e e > e < e e4 <b4>", drum: "k2 h2 s2 h2 k2 k2 s2 h2" },
        Tune::Warden => Song { bpm: 166, looped: true,
            lead: "o5 l2 d4 f a4 g f e | f4 d <a>4 r d e f | g4 b- > d4 c < b- a | a8 e4 c#4 | d4 f a4 > d4 c | < b-4 g d4 g a b- | a4 f d c#4 e a | d8 r4 <a4>",
            harm: "o4 l2 f a f a f a f a | f a f a f a f a | g b- g b- g b- g b- | e a e a e a c# a | f a f a f a f a | g b- g b- g b- g b- | f a f a e a c# a | f a f a f4 r4",
            bass: "o2 l2 d d a d d d a d | d d a d d d a d | g g > d < g g g > d < g | a a > e < a a a > e < a | d d a d d d a d | g g > d < g g g > d < g | d d a d a a > e < a | d d a d d4 <a4>", drum: "k2 h2 s2 k2 h2 k2 s2 s2" },
        Tune::Hush => Song { bpm: 140, looped: true,
            lead: "o4 l4 c6 e-2 g4 f#4 | g8 e-8 | a-6 g2 f4 d4 | <b8> > d8 < | c6 e-2 g4 > c4 < | b-8 a-8 | g4 f4 e-4 d4 | c12 r4",
            harm: "o5 l2 c <g> e- <g> c <g> e- <g> | c <g> e- <g> c <g> e- <g> | c <a-> f <a-> c <a-> f <a-> | <b> <g> d <g> <b> <g> f <g> | c <g> e- <g> c <g> e- <g> | c <a-> e- <a-> c <a-> e- <a-> | <b> <g> d <g> <b> <g> d <g> | c <g> e- <g> c4 r4",
            bass: "o2 l2 c c c g c c c g | c c c g c c c g | f f f > c < f f f > c < | g g g > d < g g g > d < | c c c g c c c g | a- a- a- > e- < a- a- a- > e- < | g g g > d < g g g g | c c c g c4 <g4>", drum: "k2 k2 h2 k2 s2 h2 k2 h2" },
        Tune::Win => Song { bpm: 132, looped: false,
            lead: "o5 l2 c c c e g4 e2 g2 | > c12 r4 <", harm: "o4 l2 e e e g > c4 < g2 > c2 < | > e12 r4 <", bass: "o3 l4 c g c g | c12 r4", drum: "" },
        Tune::Dawn => Song { bpm: 96, looped: true,
            lead: "o5 l4 d f# a8 | b4 a f#8 | g b > d8 < | a12 r4 | > d < b a f# | g f# e8 | d e f# c#4 | d12 r4",
            harm: "o4 l2 f# a > d < a f# a > d < a | g b > d < b g b > d < b | g b > d < b g b > d < b | a > c# e c# < a > c# e c# < | f# a > d < a f# a > d < a | g b > d < b g b > d < b | f# a > d < a e a > c# < a | f# a > d < a f#4 r4",
            bass: "o2 l8 d a | g > d < | g > d < | a e | d a | g e | d a | d a4 d4", drum: "k4 h4 s4 h4" },
    })
}

/// Parse to one (freq, retrigger) entry per sixteenth.
fn parse(s: &str) -> Vec<(f32, bool)> { parse_bars(s).0 }

/// Also reports where each `|` fell, so tests can check the bars.
fn parse_bars(s: &str) -> (Vec<(f32, bool)>, Vec<usize>) {
    let mut bars = vec![];
    let b: Vec<char> = s.chars().collect();
    let (mut oct, mut len, mut i) = (4i32, 4usize, 0usize);
    let mut out = vec![];
    let num = |i: &mut usize| {
        let st = *i;
        while *i < b.len() && b[*i].is_ascii_digit() { *i += 1; }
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
                let mut semi = match c { 'c' => 0, 'd' => 2, 'e' => 4, 'f' => 5, 'g' => 7, 'a' => 9, _ => 11 };
                if i < b.len() && b[i] == '#' { semi += 1; i += 1; }
                else if i < b.len() && b[i] == '-' { semi -= 1; i += 1; }
                let n = num(&mut i).unwrap_or(len);
                let f = if c == 'r' { 0.0 } else { 440.0 * 2f32.powf((oct * 12 + semi - 57) as f32 / 12.0) };
                for k in 0..n { out.push((f, k == 0)); }
            }
            'k' | 's' | 'h' => {
                let n = num(&mut i).unwrap_or(len);
                let v = match c { 'k' => 1.0, 's' => 2.0, _ => 3.0 };
                for k in 0..n { out.push((v, k == 0)); }
            }
            '|' => bars.push(out.len()),
            _ => {}
        }
    }
    bars.push(out.len());
    (out, bars)
}

struct Voice { f0: f32, f1: f32, t: f32, dur: f32, noise: f32, ph: f32 }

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
    sfx: Vec<Voice>,
    pub music_vol: f32,
    pub sfx_vol: f32,
}

impl Default for Synth {
    fn default() -> Self { Self::new() }
}

impl Synth {
    pub fn new() -> Self {
        Synth { tune: Tune::Silence, resume: Tune::Silence, tracks: Default::default(), looped: true, step_len: 1.0, clock: 0.0,
            step: 0, ph: [0.0; 3], env: [9.0; 4], seed: 0x1234567, sfx: vec![], music_vol: 0.7, sfx_vol: 0.8 }
    }
    pub fn play(&mut self, t: Tune) {
        if t == self.tune { return; }
        self.resume = if t == Tune::Win { self.tune } else { Tune::Silence };
        self.tune = t;
        self.tracks = Default::default();
        if let Some(s) = song(t) {
            self.tracks = [parse(s.lead), parse(s.harm), parse(s.bass), parse(s.drum)];
            self.looped = s.looped;
            self.step_len = RATE as f32 * 60.0 / s.bpm as f32 / 4.0;
        }
        self.clock = 0.0;
        self.step = 0;
        self.env = [9.0; 4];
        self.trigger();
    }
    fn trigger(&mut self) {
        for (i, t) in self.tracks.iter().enumerate() {
            if !t.is_empty() && t[self.step % t.len()].1 { self.env[i] = 0.0; }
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
            Sfx::Heal => &[(0., 523., 523., 0.1, 0.), (0.1, 659., 659., 0.1, 0.), (0.2, 784., 784., 0.1, 0.), (0.3, 1047., 1047., 0.25, 0.)],
            Sfx::Level => &[(0., 587., 587., 0.08, 0.), (0.08, 740., 740., 0.08, 0.), (0.16, 880., 880., 0.08, 0.), (0.24, 1175., 1175., 0.3, 0.)],
            Sfx::Door => &[(0., 200., 320., 0.1, 0.3), (0.1, 320., 240., 0.1, 0.2)],
            Sfx::Alert => &[(0., 740., 1480., 0.12, 0.), (0.14, 1480., 1480., 0.12, 0.)],
            Sfx::Catch => &[(0., 784., 784., 0.12, 0.), (0.12, 988., 988., 0.12, 0.), (0.24, 1175., 1175., 0.12, 0.), (0.36, 1568., 1568., 0.4, 0.)],
            Sfx::Flicker => &[(0., 440., 620., 0.12, 0.05)],
            Sfx::Faint => &[(0., 440., 70., 0.5, 0.15)],
            Sfx::Beacon => &[(0., 90., 700., 0.9, 0.35), (0.7, 880., 880., 0.3, 0.), (0.9, 1109., 1109., 0.3, 0.), (1.1, 1319., 1319., 0.7, 0.)],
            Sfx::Splash => &[(0., 700., 180., 0.14, 0.75), (0.08, 420., 900., 0.08, 0.3)],
            Sfx::Reel => &[(0., 1200., 1000., 0.02, 0.35)],
            Sfx::Puff => &[(0., 210., 150., 0.16, 0.85)],
            Sfx::Roll => &[(0., 70., 52., 0.26, 0.75), (0.06, 95., 60., 0.16, 0.6)],
            Sfx::Thud => &[(0., 150., 40., 0.28, 0.55), (0.04, 90., 45., 0.3, 0.8)],
            Sfx::Clunk => &[(0., 210., 120., 0.07, 0.35), (0.07, 110., 70., 0.12, 0.45)],
            Sfx::Turn => &[(0., 700., 940., 0.04, 0.15), (0.05, 940., 1250., 0.05, 0.1)],
            Sfx::Chime => &[(0., 1568., 1568., 0.18, 0.), (0.06, 2093., 2093., 0.3, 0.)],
            Sfx::Bell => &[(0., 494., 490., 0.9, 0.), (0., 1245., 1238., 0.5, 0.), (0.35, 494., 490., 0.8, 0.)],
            Sfx::Solve => &[(0., 523., 523., 0.12, 0.), (0.1, 784., 784., 0.12, 0.), (0.2, 1047., 1047., 0.14, 0.), (0.32, 1319., 1319., 0.45, 0.), (0.1, 80., 55., 0.6, 0.6)],
            Sfx::Coin => &[(0., 1319., 1319., 0.05, 0.), (0.05, 1760., 1760., 0.15, 0.)],
        };
        if self.sfx.len() > 24 { self.sfx.clear(); }
        for &(d, f0, f1, dur, noise) in v { self.sfx.push(Voice { f0, f1, t: -d, dur, noise, ph: 0.0 }); }
    }
    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed & 0xffff) as f32 / 32768.0 - 1.0
    }
    fn sample(&mut self) -> f32 {
        let dt = 1.0 / RATE as f32;
        let mut m = 0.0;
        for i in 0..3 {
            if self.tracks[i].is_empty() { continue; }
            let f = self.tracks[i][self.step % self.tracks[i].len()].0;
            self.env[i] += dt;
            if f == 0.0 { continue; }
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
        if !self.tracks[3].is_empty() {
            let d = self.tracks[3][self.step % self.tracks[3].len()].0;
            self.env[3] += dt;
            let (e, n) = (self.env[3], self.noise());
            m += if d == 1.0 { (e * 420.0 * (-e * 14.0).exp()).sin() * 0.34 * (-e * 16.0).exp() }
                else if d == 2.0 { n * 0.17 * (-e * 24.0).exp() }
                else if d == 3.0 { n * 0.07 * (-e * 70.0).exp() }
                else { 0.0 };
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
            if v.t < 0.0 || v.t > v.dur { continue; }
            let q = v.t / v.dur;
            v.ph = (v.ph + (v.f0 + (v.f1 - v.f0) * q) * dt).fract();
            let sq = if v.ph < 0.5 { 1.0 } else { -1.0 };
            s += (sq * (1.0 - v.noise) + n * v.noise) * 0.2 * (1.0 - q) * (v.t * 400.0).min(1.0);
        }
        self.sfx.retain(|v| v.t <= v.dur);
        (m * self.music_vol + s * self.sfx_vol).clamp(-1.0, 1.0)
    }
    pub fn fill(&mut self, out: &mut [i16]) {
        for o in out { *o = (self.sample() * 26000.0) as i16; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn channels_line_up() {
        use Tune::*;
        let mut bad = vec![];
        for t in [Title, Town, Road, Cave, Shore, Marsh, Battle, Warden, Hush, Win, Dawn] {
            let s = song(t).unwrap();
            for (n, ch) in [("lead", s.lead), ("harm", s.harm), ("bass", s.bass)] {
                let mut at = 0;
                for (i, end) in parse_bars(ch).1.into_iter().enumerate() {
                    if end - at != 16 { bad.push(format!("{t:?} {n} bar {i}: {}", end - at)); }
                    at = end;
                }
            }
            if parse(s.lead).len() != parse(s.harm).len() || parse(s.lead).len() != parse(s.bass).len() { bad.push(format!("{t:?} lengths differ")); }
            for (n, ch) in [("lead", s.lead), ("harm", s.harm), ("bass", s.bass)] {
                if ch.matches('<').count() != ch.matches('>').count() { bad.push(format!("{t:?} {n} drifts: {} < vs {} >", ch.matches('<').count(), ch.matches('>').count())); }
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
