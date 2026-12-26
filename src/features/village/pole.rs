//! The fishing pole. Nobody can fish without one of their own: Old Withy at Mossmere gives theirs away once the
//! Moss Light burns.
use super::*;
use crate::data::{look, Look};
use crate::engine::audio::Sfx;
use crate::engine::gfx::{mix, Canvas, CREAM, INK};
use crate::game::{Event, Game};
use crate::world::maps::{Entity, F_BEACON, F_END, MOSS, UP};
use crate::world::patches::Patch;

/// The end of the jetty at Mossmere.
const JETTY: (i32, i32) = (5, 7);
/// Withy wears a straw-coloured cap and an old green coat.
const LOOK_WITHY: Look = look::wear(look::CAP, [0xd8b868, 0x5f7a4a, 0xc98f68, 0x4a4a3a]);

pub(super) const PATCHES: &[Patch] = &[Patch::Add(MOSS, &[JETTY], '(', '=', Entity::Actor(LOOK_WITHY, UP, withy))];

/// What someone who runs a fishing spot says to a player without a pole.
const NO_POLE: &str = "You'll need a pole of your own to fish here, though.";
const ASK_WITHY: &str = "Try Old Withy, on the jetty at Mossmere. Withy never could throw a good pole away.";
const WITHY_WAITS: &str = "Old Withy, on the jetty at Mossmere, has one to spare. But not until the Moss Light burns.";

/// Withy has the pole ready, and it hasn't been fetched yet.
pub(super) fn waiting(g: &Game, x: i32, y: i32) -> bool {
    g.map == MOSS && (x, y) == JETTY && g.flags[F_BEACON] && !g.flags[F_POLE]
}

/// Whoever fished before poles were needed has always had one.
pub(super) fn mend(g: &mut Game) {
    if g.flags[F_TOLD + FISH] || g.village.fish.iter().any(|longest| *longest > 0) {
        g.flags[F_POLE] = true;
    }
}

/// Where to get a pole, from someone who can't let the player fish without one.
pub(super) fn send_to_withy(g: &mut Game) {
    g.say(NO_POLE);
    g.say(if g.flags[F_BEACON] { ASK_WITHY } else { WITHY_WAITS });
}

fn withy(g: &mut Game, _: (i32, i32)) {
    if g.flags[F_POLE] {
        return g.say(if g.flags[F_END] {
            "Withy: They say there's an Old Fathom off Low Harbour. If you ever meet, give it my regards."
        } else {
            "Withy: They fish off the pond at Wickhollow and the pier at Saltspire. Ease off when the line turns red, \
            and put them all back."
        });
    }
    if !g.flags[F_BEACON] {
        return g.say(
            "Withy: Forty years on this jetty, and never a night so dark. I can't see my own float.\n\
            Get the Moss Light burning, and there's an old pole here with your name on it.",
        );
    }
    g.flags[F_POLE] = true;
    g.say(
        "Withy: There! I can see my float again. And do you know what I saw next to it? My own two hands, shaking.\n\
        This pole wants steadier ones. I cut it from the willow by the lake when I was your age. Go on, take it.",
    );
    g.events.push_back(Event::Do(receive));
}

fn receive(g: &mut Game) {
    g.village.showing_pole = true;
    g.synth.sfx(Sfx::Level);
    g.open(
        "Withy's Old Pole is yours!\n\
        Now you can fish wherever somebody keeps the fishing book: Wickhollow, Saltspire and beyond.",
        None,
    );
    g.autosave();
}

/// The pole, held up for as long as the words about it last.
pub(super) fn show(g: &mut Game, t: i32) {
    if !g.village.showing_pole {
        return;
    }
    if g.dialog.is_none() {
        g.village.showing_pole = false;
        return;
    }
    draw_pole(&mut g.canvas, t);
}

fn draw_pole(c: &mut Canvas, t: i32) {
    let (left, top, w, h) = (100, 24, 120, 84);
    c.panel(left, top, w, h);
    c.ellipse(left + w / 2, top + h / 2, 46, 32, 0xffe0a0, 0.16);
    // Bent like a willow twig: thick and dark at the grip, thin and pale at the tip.
    let at = |k: f32| (left as f32 + 18.0 + 76.0 * k, top as f32 + 68.0 - 54.0 * k.powf(0.75));
    for i in 0..=150 {
        let k = i as f32 / 150.0;
        let ((x, y), thick) = (at(k), if k < 0.24 { 8 } else { 6 - (k * 4.0) as i32 });
        let (x, y) = ((x * 2.0) as i32 - thick / 2, (y * 2.0) as i32 - thick / 2);
        c.fine(x - 1, y - 1, thick + 2, thick + 2, INK);
    }
    for i in 0..=150 {
        let k = i as f32 / 150.0;
        let ((x, y), thick) = (at(k), if k < 0.24 { 8 } else { 6 - (k * 4.0) as i32 });
        let (x, y) = ((x * 2.0) as i32 - thick / 2, (y * 2.0) as i32 - thick / 2);
        let wood = if k < 0.24 {
            [0x6d4a35, 0x8a6048][i / 4 % 2]
        } else {
            mix(0xa8703f, 0xe0b078, k)
        };
        c.fine(x, y, thick, thick, wood);
        c.fine(x, y, thick / 2, 1, mix(wood, CREAM, 0.4));
    }
    // The line hangs from the tip and sways a little, with a red and white float.
    let (tip, sway) = (at(1.0), (t as f32 / 26.0).sin() * 2.0);
    for i in 0..=60 {
        let k = i as f32 / 60.0;
        c.fine(((tip.0 + sway * k * k) * 2.0) as i32, ((tip.1 + 36.0 * k) * 2.0) as i32, 1, 2, CREAM);
    }
    let (x, y) = ((tip.0 + sway) as i32, tip.1 as i32 + 38);
    c.ellipse(x, y, 4, 5, INK, 1.0);
    c.ellipse(x, y, 3, 4, 0xf4f0f8, 1.0);
    c.rect(x - 2, y - 3, 5, 3, 0xe05a50);
    // Glints along the wood, one after another.
    for (i, k) in [0.35, 0.6, 0.9].into_iter().enumerate() {
        if (t / 10 + i as i32 * 3) % 9 < 2 {
            let (x, y) = at(k);
            c.rect(x as i32 - 2, y as i32, 5, 1, 0xfff6d0);
            c.rect(x as i32, y as i32 - 2, 1, 5, 0xfff6d0);
        }
    }
}
