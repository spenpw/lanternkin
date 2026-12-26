//! The fishing pole. Nobody can fish without one of their own: Old Withy at Mossmere gives theirs away once the
//! Moss Light burns. Saltspire and Low Harbour have better ones, for those who have learned their waters.
use super::*;
use crate::data::{look, Look};
use crate::engine::audio::Sfx;
use crate::engine::gfx::{mix, Canvas, Rgb, CREAM, INK};
use crate::game::{Event, Game};
use crate::world::maps::{Entity, F_BEACON, F_END, LOW, MOSS, SALT, UP};
use crate::world::patches::Patch;

/// The end of the jetty at Mossmere.
const JETTY: (i32, i32) = (5, 7);
/// Withy wears a straw-coloured cap and an old green coat.
const LOOK_WITHY: Look = look::wear(look::CAP, [0xd8b868, 0x5f7a4a, 0xc98f68, 0x4a4a3a]);

pub struct Pole {
    pub name: &'static str,
    /// How much of the strain reaches the line.
    pub(super) strain: f32,
    /// How many fish in a hundred are giants, longer than any other pole could land.
    pub(super) giants: u32,
    /// Grip, and wood or metal from the grip to the tip.
    colours: [Rgb; 3],
}

pub const POLES: [Pole; 3] = [
    Pole {
        name: "Withy's Old Pole",
        strain: 1.0,
        giants: 0,
        colours: [0x6d4a35, 0xa8703f, 0xe0b078],
    },
    Pole {
        name: "The Copper Pole",
        strain: 0.88,
        giants: 10,
        colours: [0x3a5a50, 0xb0603a, 0xf0a878],
    },
    Pole {
        name: "The Fathom Pole",
        strain: 0.78,
        giants: 20,
        colours: [0x8a6a30, 0x2f3f78, 0x9ad0f0],
    },
];

/// Who has a better pole to give: where, which one, what they say, and what they say to someone who isn't ready.
const GIVERS: [(usize, u8, &str, &str); 2] = [
    (
        SALT,
        1,
        "Three kinds off my own pier! Then you'd better have this. My mother made it out of a ship's kettle, and it \
        has never once bent for anybody but a fish.",
        "Measure three kinds of fish off this pier, and I'll show you what a proper pole looks like.",
    ),
    (
        LOW,
        2,
        "Three kinds from the deep water. You're ready for the Fathom Pole. It was made for one fish in particular. \
        You know the one.",
        "Show me three kinds of fish from the deep water, and there's a pole in my boat you should try.",
    ),
];
/// Kinds measured in one water before its fisher parts with a pole.
const KINDS: usize = 3;

/// Hands over a better pole if the player has earned one here, or says how to. True if they got one.
pub(super) fn better(g: &mut Game) -> bool {
    let Some(&(place, pole, gift, hint)) = GIVERS.iter().find(|giver| giver.0 == g.map) else {
        return false;
    };
    if g.village.pole >= pole {
        return false;
    }
    let water = PLACES.iter().position(|map| *map == place).unwrap_or(0);
    let kinds = g.village.fish[water * 5..][..5].iter().filter(|longest| **longest > 0).count();
    if kinds < KINDS {
        if g.village.paid(FISH) == 0 {
            g.say(hint);
        }
        return false;
    }
    g.village.pole = pole;
    g.say(gift);
    g.events.push_back(Event::Do(receive));
    true
}

/// Left out for whoever still has their first pole.
pub(super) fn to_save(village: &Village) -> String {
    match village.pole {
        0 => String::new(),
        pole => format!("vpole {pole}\n"),
    }
}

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
    let pole = &POLES[g.village.pole as usize];
    let use_it = if g.village.pole == 0 {
        "Now you can fish wherever somebody keeps the fishing book: Wickhollow, Saltspire and beyond."
    } else {
        "The line holds longer, and now and then a giant will bite: longer than anything in the book, and paid double."
    };
    g.open(&format!("{} is yours!\n{use_it}", pole.name), None);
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
    draw_pole(&mut g.canvas, &POLES[g.village.pole as usize], t);
}

fn draw_pole(c: &mut Canvas, pole: &Pole, t: i32) {
    let [grip, wood, tip_wood] = pole.colours;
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
            [grip, mix(grip, CREAM, 0.18)][i / 4 % 2]
        } else {
            mix(wood, tip_wood, k)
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
