//! The Shadow Show: a kin stands behind a paper screen and the player holds the lantern. Nearer makes the shadow grow,
//! further away makes it shrink, and moving it aside makes the shadow slide. For each line of the story there is an
//! outline on the screen, and the shadow should fill it when the drum sounds. Strength counts for nothing here.
//!
//! Where and when the stage goes up is in features/stage.rs.
use super::*;
use crate::world::tiles::hash;

/// Lines in a story, how long the first one lasts in frames, and how much shorter each one is than the last.
const SCENES: i32 = 8;
const FIRST: i32 = 230;
const HURRY: i32 = 12;
/// How long the crowd takes to say what it thinks.
const HUSH: i32 = 45;
/// The most points for one line, and for a kin that suits the story. Together they make a hundred.
const PERFECT: i32 = 11;
const SUITS: i32 = 12;
/// Shows that are paid for in one market day, and the most coins for each.
const PURSES: i32 = 2;
/// A show good enough for the storyteller's present.
pub const ENCORE: i32 = 85;

/// The shadow's middle and size: how far either goes from the middle of the screen, and how fast.
const REACH: f32 = 70.0;
const SMALL: f32 = 0.55;
const LARGE: f32 = 1.35;
const SLIDE: f32 = 1.5;
const GROW: f32 = 0.0085;
/// How far off a shadow may be before the line is worth nothing.
const OFF: f32 = 34.0;
const MISFIT: f32 = 0.34;

/// Where the shadow falls, in the game's own pixels, and how large a sprite it is cut from.
const FLOOR: i32 = 150;
const CUT: i32 = 96;

struct Tale {
    name: &'static str,
    /// The kin that look right in it.
    suits: [Ty; 3],
}

const TALES: [Tale; 6] = [
    Tale { name: "The Fox Who Ate the Fog", suits: [Ty::Gloom, Ty::Moss, Ty::Plain] },
    Tale { name: "How the Hill Got Its Hat", suits: [Ty::Stone, Ty::Gale, Ty::Moss] },
    Tale { name: "The Kettle and the Storm", suits: [Ty::Ember, Ty::Tide, Ty::Spark] },
    Tale { name: "A Lamp for the Whale", suits: [Ty::Tide, Ty::Glow, Ty::Gloom] },
    Tale { name: "Nobody's Thunder", suits: [Ty::Spark, Ty::Plain, Ty::Gale] },
    Tale { name: "The Moth Queen's Supper", suits: [Ty::Glow, Ty::Ember, Ty::Stone] },
];

/// What the storyteller says for a small shadow, a middling one and a large one.
const LINES: [[&str; 4]; 3] = [
    [
        "It curled up, as small as a seed.",
        "Far, far away, somebody sneezed.",
        "\"Shh,\" it said, and hid behind a thimble.",
        "A tiny voice answered.",
    ],
    [
        "Then it set off down the road.",
        "It stopped, and listened.",
        "\"Who goes there?\"",
        "And there it met a friend.",
    ],
    [
        "And it grew, and it GREW!",
        "Up it rose, as tall as a tower!",
        "\"I am not afraid of YOU!\"",
        "It filled the whole sky.",
    ],
];

/// What is remembered about it.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Shows {
    pub best: i32,
    day: i32,
    paid: i32,
    /// The storyteller's present has been handed over.
    pub thanked: bool,
}

impl Village {
    pub(super) fn shows_to_save(&self) -> String {
        match self.shows {
            r if r == Shows::default() => String::new(),
            r => format!("vshadows {} {} {} {}\n", r.best, r.day, r.paid, r.thanked as i32),
        }
    }

    pub(super) fn shows_load(&mut self, numbers: &[i32]) {
        if let [best, day, paid, thanked] = *numbers {
            let (best, paid) = (best.clamp(0, 100), paid.clamp(0, PURSES));
            self.shows = Shows { best, day: day.max(0), paid, thanked: thanked == 1 };
        }
    }

    fn shows_paid(&self) -> i32 {
        if self.shows.day == self.day() {
            self.shows.paid
        } else {
            0
        }
    }

    /// Tonight's story.
    pub fn tale(&self) -> &'static str {
        TALES[self.tale_number()].name
    }

    fn tale_number(&self) -> usize {
        self.day() as usize % TALES.len()
    }
}

/// A shadow, or the outline of one: how far right of the middle, how large, and which way it looks.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Shape {
    x: f32,
    size: f32,
    left: bool,
}

impl Shape {
    const MIDDLE: Shape = Shape { x: 0.0, size: 0.9, left: false };

    /// How well it fills an outline, up to `PERFECT`. Looking the wrong way costs half.
    fn fills(&self, outline: &Shape) -> i32 {
        let off = (self.x - outline.x).abs() / OFF + (self.size - outline.size).abs() / MISFIT;
        // A little to spare, so that perfect can be done by hand.
        let close = (1.12 - off).clamp(0.0, 1.0);
        let turned = if self.left == outline.left { 1.0 } else { 0.5 };
        (close * turned * PERFECT as f32).round() as i32
    }
}

pub(super) enum Stage {
    /// Who will perform.
    Pick,
    /// The outline to fill, what the storyteller says to it, and the frames left.
    Line(Shape, &'static str, i32),
    /// The drum has sounded: the points for it, and the frames left.
    Drum(Shape, i32, i32),
    Card(bool, String),
}

pub(super) struct Shadows {
    pub(super) stage: Stage,
    kin: Vec<Kin>,
    who: usize,
    cut: Sprite,
    /// Looks the same from both sides, so nobody has to turn it round.
    even: bool,
    shape: Shape,
    line: i32,
    points: i32,
    t: i32,
    gentle: bool,
}

impl Shadows {
    pub(super) fn new(kin: Vec<Kin>, gentle: bool) -> Shadows {
        let cut = cut_out(&kin[0]);
        let even = is_even(&cut);
        Shadows {
            stage: Stage::Pick,
            kin,
            who: 0,
            cut,
            even,
            shape: Shape::MIDDLE,
            line: 0,
            points: 0,
            t: 0,
            gentle,
        }
    }

    fn suits(&self, village: &Village) -> bool {
        self.kin[self.who]
            .species()
            .types()
            .iter()
            .any(|ty| TALES[village.tale_number()].suits.contains(ty))
    }

    pub(super) fn tick(&mut self, pad: &Pad, village: &mut Village, rng: &mut Rng, synth: &mut Synth) -> Vec<Gain> {
        self.t += 1;
        match &mut self.stage {
            Stage::Pick => {
                let by = pad.hit(Pad::RIGHT | Pad::DOWN) as usize
                    + pad.hit(Pad::LEFT | Pad::UP) as usize * (self.kin.len() - 1);
                if by > 0 && self.kin.len() > 1 {
                    self.who = (self.who + by) % self.kin.len();
                    self.cut = cut_out(&self.kin[self.who]);
                    self.even = is_even(&self.cut);
                    synth.sfx(Sfx::Blip);
                }
                if pad.hit(Pad::A) {
                    synth.sfx(Sfx::Ok);
                    (self.line, self.points, self.shape) = (0, 0, Shape::MIDDLE);
                    self.next_line(rng);
                }
            }
            Stage::Line(outline, _, left) => {
                *left -= 1;
                let (outline, over) = (*outline, *left <= 0);
                self.hold_lantern(pad, synth);
                if over {
                    let points = self.shape.fills(&outline);
                    self.points += points;
                    self.stage = Stage::Drum(outline, points, HUSH);
                    synth.sfx(match points {
                        9.. => Sfx::Catch,
                        5.. => Sfx::Coin,
                        _ => Sfx::Bump,
                    });
                }
            }
            Stage::Drum(_, _, left) => {
                *left -= 1;
                if *left <= 0 {
                    if self.line == SCENES {
                        return self.bow(village, synth);
                    }
                    self.next_line(rng);
                }
            }
            Stage::Card(..) => {
                if pad.hit(Pad::A) {
                    synth.sfx(Sfx::Ok);
                    self.stage = Stage::Pick;
                }
            }
        }
        vec![]
    }

    fn hold_lantern(&mut self, pad: &Pad, synth: &mut Synth) {
        let by = |more, less| (pad.held(more) as i32 - pad.held(less) as i32) as f32;
        self.shape.x = (self.shape.x + by(Pad::RIGHT, Pad::LEFT) * SLIDE).clamp(-REACH, REACH);
        self.shape.size = (self.shape.size + by(Pad::UP, Pad::DOWN) * GROW).clamp(SMALL, LARGE);
        if pad.hit(Pad::A) && !self.even {
            self.shape.left ^= true;
            synth.sfx(Sfx::Flicker);
        }
    }

    /// Another line of the story, always some way from where the shadow is now, and never further than it can get.
    fn next_line(&mut self, rng: &mut Rng) {
        self.line += 1;
        let time = (FIRST - self.line * HURRY) * if self.gentle { 4 } else { 3 } / 3;
        let mut outline;
        loop {
            let part = |rng: &mut Rng| rng.below(101) as f32 / 100.0;
            outline = Shape {
                x: (part(rng) * 2.0 - 1.0) * REACH * 0.9,
                size: SMALL + 0.05 + part(rng) * (LARGE - SMALL - 0.1),
                left: if self.even { self.shape.left } else { rng.pct(50) },
            };
            let far = (outline.x - self.shape.x).abs();
            if far + (outline.size - self.shape.size).abs() * 60.0 > 30.0 && far < 100.0 {
                break;
            }
        }
        let kind = if outline.size < 0.78 {
            0
        } else if outline.size < 1.08 {
            1
        } else {
            2
        };
        let words = LINES[kind][rng.below(4) as usize];
        self.stage = Stage::Line(outline, words, time);
    }

    /// The story is over: the points are added up, and the first shows of the day are paid for.
    fn bow(&mut self, village: &mut Village, synth: &mut Synth) -> Vec<Gain> {
        if self.suits(village) {
            self.points += SUITS;
        }
        let record = self.points > village.shows.best;
        let paid = village.shows_paid() < PURSES;
        village.shows = Shows {
            best: village.shows.best.max(self.points),
            day: village.day(),
            paid: village.shows_paid() + paid as i32,
            ..village.shows
        };
        synth.sfx(if self.points >= ENCORE { Sfx::Level } else { Sfx::Coin });
        self.stage = Stage::Card(record, purse(paid, self.points, None));
        let mut gains = vec![Gain::Save];
        if paid {
            gains.insert(0, Gain::Coins(self.points));
        }
        gains
    }

    /// Goes where the outline is.
    pub(super) fn coach(&self) -> u16 {
        let Stage::Line(outline, ..) = &self.stage else {
            return if matches!(self.stage, Stage::Pick) && self.t % 60 < 4 { Pad::A } else { 0 };
        };
        let toward = |by: f32, close: f32, more: u16, less: u16| match by {
            by if by > close => more,
            by if by < -close => less,
            _ => 0,
        };
        let turn = if self.shape.left != outline.left && self.t % 20 < 3 { Pad::A } else { 0 };
        toward(outline.x - self.shape.x, 1.5, Pad::RIGHT, Pad::LEFT)
            | toward(outline.size - self.shape.size, 0.01, Pad::UP, Pad::DOWN)
            | turn
    }

    // ------------------------------------------------------------------------ the picture
    pub(super) fn draw(&self, c: &mut Canvas, village: &Village, t: i32) {
        draw_stage(c, t);
        let tale = &TALES[village.tale_number()];
        match &self.stage {
            Stage::Pick => {
                self.cast(c, &Shape { size: 0.9 + (t as f32 * 0.03).sin() * 0.03, ..Shape::MIDDLE }, t);
                self.draw_programme(c, village, tale);
            }
            Stage::Line(outline, words, left) => {
                self.cast(c, &self.shape, t);
                self.trace(c, outline, if self.shape.fills(outline) >= 9 { 0x5fae5a } else { 0xc85a3a }, t);
                draw_words(c, words);
                let whole = (FIRST - self.line * HURRY) * if self.gentle { 4 } else { 3 } / 3;
                c.bar(110, 166, 100, *left as f32 / whole as f32, AMBER);
                self.draw_tally(c);
            }
            Stage::Drum(outline, points, left) => {
                self.cast(c, &self.shape, t);
                self.trace(c, outline, AMBER, 0);
                let words = match points {
                    10.. => "The whole crowd gasps!",
                    8.. => "\"Ooooh!\"",
                    5.. => "A warm murmur goes round.",
                    2.. => "Somebody coughs.",
                    _ => "\"What's it meant to be?\"",
                };
                draw_words(c, words);
                c.text_center(160, 112 - (HUSH - left) / 3, &format!("+{points}"), AMBER);
                self.draw_tally(c);
            }
            Stage::Card(record, purse) => {
                c.panel(40, 54, 240, 98);
                c.text_center(160, 65, &format!("{} out of 100", self.points), AMBER);
                c.text_center(
                    160,
                    82,
                    match self.points {
                        ENCORE.. => "\"Encore! Encore!\"",
                        65.. => "They clap until their hands are warm.",
                        40.. => "Polite clapping, and one whistle.",
                        _ => "The moths enjoyed it.",
                    },
                    CREAM,
                );
                let name = self.kin[self.who].name();
                let suited = self.suits(village).then(|| format!("{name} was made for this story: +{SUITS}"));
                let line = if *record { Some("Your best show yet!".into()) } else { None };
                c.text_center(160, 98, &suited.or(line).unwrap_or_default(), CREAM);
                c.text_center(160, 114, purse, CREAM);
                c.text_center(160, 134, "A: another   B: back", DIM);
            }
        }
    }

    fn draw_tally(&self, c: &mut Canvas) {
        c.text(10, 6, &format!("Line {} of {SCENES}", self.line), CREAM);
        c.text_right(310, 6, &format!("{} points", self.points), AMBER);
    }

    fn draw_programme(&self, c: &mut Canvas, village: &Village, tale: &Tale) {
        let kin = &self.kin[self.who];
        c.text_center(160, 6, &format!("Tonight: {}", tale.name), AMBER);
        c.panel(6, 172, 308, 64);
        c.text(16, 179, &format!("< {} >", kin.name()), CREAM);
        let suits = self.suits(village);
        c.text_right(304, 179, if suits { "Right for the part!" } else { "" }, AMBER);
        c.text(16, 194, "Move the lantern: Left, Right, Up is nearer, Down is further.", DIM);
        c.text(16, 207, "A: turn round. Fill the outline before the drum!", DIM);
        c.text(16, 220, "A: begin   B: back", CREAM);
        c.text_right(304, 220, &format!("Best {}   Paid {}/{PURSES}", village.shows.best, village.shows_paid()), AMBER);
    }

    /// Calls back for every real pixel that a shape covers, with whether it is on the rim.
    fn each_dot(&self, shape: &Shape, mut dot: impl FnMut(i32, i32, bool)) {
        let (w, h) = (self.cut.w, self.cut.h);
        let (wide, high) = ((w as f32 * shape.size) as i32, (h as f32 * shape.size) as i32);
        let solid = |x: i32, y: i32| {
            let x = if shape.left { x } else { wide - 1 - x };
            let (sx, sy) = ((x as f32 / shape.size) as i32, (y as f32 / shape.size) as i32);
            x >= 0 && y >= 0 && sx < w && sy < h && self.cut.px[(sy * w + sx) as usize] != 0
        };
        let left = (W / 2 + shape.x as i32) * RES - wide / 2;
        let top = FLOOR * RES - high;
        for y in 0..high {
            for x in 0..wide {
                if solid(x, y) {
                    let rim = !(solid(x - 2, y) && solid(x + 2, y) && solid(x, y - 2) && solid(x, y + 2));
                    dot(left + x, top + y, rim);
                }
            }
        }
    }

    /// The shadow. It trembles a little with the flame, and its rim is soft.
    fn cast(&self, c: &mut Canvas, shape: &Shape, t: i32) {
        let tremble = ((t as f32 * 0.21).sin() + (t as f32 * 0.13).sin()) * 0.004;
        self.each_dot(&Shape { size: shape.size + tremble, ..*shape }, |x, y, rim| {
            c.blend_dot(x, y, 0x2a1c30, if rim { 130 } else { 215 });
        });
    }

    /// An outline to fill, drawn in dashes that run round it.
    fn trace(&self, c: &mut Canvas, shape: &Shape, colour: Rgb, t: i32) {
        self.each_dot(shape, |x, y, rim| {
            if rim && (x + y + t / 2).rem_euclid(12) < 8 {
                c.dot(x, y, colour);
            }
        });
    }
}

/// The kin as it is cut out of the light. Its colors don't matter.
fn cut_out(kin: &Kin) -> Sprite {
    let art = kin::art::finish(kin.kind as usize, CUT, false);
    Sprite { w: art.w, h: art.h, px: art.px.clone() }
}

/// Whether hardly anything changes when it turns round.
fn is_even(cut: &Sprite) -> bool {
    let solid = |x: i32, y: i32| cut.px[(y * cut.w + x) as usize] != 0;
    let dots = (0..cut.h).flat_map(|y| (0..cut.w).map(move |x| (x, y)));
    let (all, odd) = dots.fold((0, 0), |(all, odd), (x, y)| {
        (all + solid(x, y) as i32, odd + (solid(x, y) != solid(cut.w - 1 - x, y)) as i32)
    });
    odd * 12 < all
}

/// A paper screen between two curtains, lit from behind, and the heads of those who came.
fn draw_stage(c: &mut Canvas, t: i32) {
    c.clear(0x1c1630);
    c.rect(34, 20, 252, 138, INK);
    c.rect(36, 22, 248, 134, 0xf0c878);
    let flicker = (t as f32 * 0.17).sin() * 3.0;
    for (reach, strength) in [(120, 0.16), (92, 0.2), (62, 0.24)] {
        c.ellipse(160, 92, reach, (reach * 62 / 120) + flicker as i32 / 2, 0xfff0c0, strength);
    }
    for x in [78, 119, 160, 201, 242] {
        c.rect(x, 22, 1, 134, 0xe0b468);
    }
    c.rect(36, FLOOR, 248, 6, 0xc08a50);
    for side in 0..2 {
        for fold in 0..5 {
            let x = if side == 0 { fold * 8 } else { W - 8 - fold * 8 };
            let colour = if fold % 2 == 0 { 0x8a2f3f } else { 0x6e2434 };
            c.rect(x, 14, 8, 146 - fold * 3, colour);
        }
    }
    for i in 0..20 {
        let colour = if i % 2 == 0 { 0xa83a48 } else { 0x8a2f3f };
        c.ellipse(i * 17 - 2, 17, 10, 7, colour, 1.0);
    }
    c.rect(0, 0, W, 17, 0x2a1c30);
    c.rect(0, 160, W, 80, 0x120e20);
    for i in 0..13 {
        let nod = if (t / 20 + hash(i, 3) as i32 % 5) % 5 == 0 { 1 } else { 0 };
        let (x, y) = (12 + i * 25 + hash(i, 1) as i32 % 9, 222 + hash(i, 2) as i32 % 8 - nod);
        c.ellipse(x, y, 9, 9, 0x2c2444, 1.0);
        c.ellipse(x, y + 18, 14, 12, 0x2c2444, 1.0);
    }
}

fn draw_words(c: &mut Canvas, words: &str) {
    c.text_center(160, 182, words, CREAM);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(kind: u16, seed: u64, play: impl Fn(&Shadows) -> u16) -> (Village, Vec<Gain>) {
        let (mut village, mut rng, mut synth) = (Village::new(3), Rng(seed), Synth::new());
        let mut show = Shadows::new(vec![Kin::new(kind, 5)], false);
        let mut pad = Pad::default();
        let mut gains = vec![];
        for _ in 0..4000 {
            pad.feed(play(&show));
            gains.extend(show.tick(&pad, &mut village, &mut rng, &mut synth));
            if matches!(show.stage, Stage::Card(..)) {
                return (village, gains);
            }
        }
        panic!("the story never ends");
    }

    #[test]
    fn a_steady_hand_gets_an_encore_and_an_idle_one_does_not() {
        for seed in 1..12 {
            let (village, gains) = show(14, seed, Shadows::coach);
            assert!(village.shows.best >= ENCORE, "seed {seed}: {}", village.shows.best);
            assert_eq!(gains, [Gain::Coins(village.shows.best), Gain::Save]);
            let idle = |show: &Shadows| if matches!(show.stage, Stage::Pick) { show.coach() } else { 0 };
            assert!(show(14, seed, idle).0.shows.best < 60);
        }
    }

    #[test]
    fn the_right_kin_is_worth_more_and_strength_nothing() {
        // The first day's story is about a fox and the fog.
        let (gloom, ember) = (show(14, 5, Shadows::coach).0, show(12, 5, Shadows::coach).0);
        assert_eq!(gloom.shows.best, ember.shows.best + SUITS);
        assert!(SCENES * PERFECT + SUITS == 100 && gloom.shows.best <= 100);
    }

    #[test]
    fn only_a_kin_with_two_sides_is_asked_to_turn() {
        let even = |kind| is_even(&cut_out(&Kin::new(kind, 5)));
        assert!(even(15) && !even(39) && !even(13));
        let count = (0..SPECIES.len() as u16).filter(|kind| even(*kind)).count();
        assert!((5..SPECIES.len() / 2).contains(&count), "{count} look the same from both sides");
    }

    #[test]
    fn it_is_remembered_and_nonsense_is_not() {
        let mut village = show(14, 2, Shadows::coach).0;
        village.shows.thanked = true;
        let line = village.shows_to_save();
        let numbers: Vec<i32> = line.split_whitespace().skip(1).map(|n| n.parse().unwrap()).collect();
        let mut other = Village::new(3);
        other.shows_load(&numbers);
        assert_eq!(other.shows, village.shows);
        other.shows_load(&[7]);
        assert_eq!(other.shows, village.shows);
        other.shows_load(&[9999, -4, 88, 0]);
        assert_eq!(other.shows, Shows { best: 100, day: 0, paid: PURSES, thanked: false });
    }

    #[test]
    fn all_the_words_can_be_written_and_fit() {
        for words in LINES.iter().flatten().copied().chain(TALES.iter().map(|tale| tale.name)) {
            assert!(words.chars().all(has_glyph) && text_w(words) < 300, "{words}");
        }
    }
}
