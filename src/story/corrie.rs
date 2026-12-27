//! Corrie Lantry, the rival: seven friendly bouts from Fernway to the Tallow Light (docs/STORY.md section 4).
//! Flags 190 to 196, and 248 for the letter to old saves. Markers on old maps: `a d`. How to build it: see the top of
//! mod.rs.
//!
//! Corrie waits on a map as an ordinary `Actor`. Running up and running off is done by `Stage`, which this file moves
//! and draws by itself, so that Corrie can still be seen while saying goodbye after the flag of the bout is set.
use super::{edge_kin, first_kin, grown, third_kin, Duel, Feature, Patch};
use crate::data::{look, Keeper, Look, Weather, BRIGHT, DEW, EMBERSEED, HONEY, SPECIES};
use crate::engine::audio::Sfx;
use crate::engine::gfx::{Canvas, AMBER, CREAM, INK};
pub use crate::flags::corrie::*;
use crate::flags::{
    bushel::{SKERRY, SKERRY_AGAIN, SPRAKE as SPRAKE_FIRST},
    farwick::LIT as FARWICK_LIT,
    watch::WON as WATCH_WON,
};

use crate::game::{Event, Game};
use crate::kin;
use crate::world::maps::*;
use crate::world::tiles;
use std::collections::VecDeque;

/// The first bout. The others follow.
const BOUT: usize = FERNWAY;

/// What this chunk remembers between frames. Only what `save` writes out survives closing the game.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct State {
    /// The two have been introduced.
    met: bool,
    /// Which bouts Corrie has already made a speech about, one bit each.
    told: u8,
    /// The bout being talked about, and where Corrie stands for it.
    next: usize,
    spot: (i32, i32),
    stage: Option<Stage>,
    /// Counts small talk, so it isn't always the same.
    chat: usize,
}

/// Corrie on the move, or standing where no `Actor` does.
#[derive(Clone, PartialEq, Debug)]
struct Stage {
    map: usize,
    x: i32,
    y: i32,
    dir: u8,
    look: Look,
    /// Steps still to run, and how far the present one has come, out of 16.
    route: VecDeque<u8>,
    prog: i32,
    /// Vanishes at the end of the route.
    off: bool,
}

const PACE: i32 = 2;

// ---------------------------------------------------------------- the bouts
/// What Corrie calls on. The first kin has the edge over the player's, and the partner covers its weak side.
/// Where the three versions weren't equally hard, the levels differ a little: `cargo test balance_report --
/// --nocapture`.
fn team(bout: usize, first: u16) -> Vec<(u16, u8)> {
    const NIBBIN: u16 = 116;
    const PANTRYMOUSE: u16 = 117;
    const COGLET: u16 = 86;
    const GEARWRIGHT: u16 = 87;
    const CLOCKOLOSSUS: u16 = 88;
    const BOOKWYRM: u16 = 188;
    const TOMELORD: u16 = 189;
    const CANDELABRUIN: u16 = 200;
    let mine = |l: u8| (grown(edge_kin(first), l), l);
    // Claypot, Paperane, Buzzbulb.
    let partner = |l: u8| {
        (
            grown(
                match first {
                    0 => 167,
                    4 => 156,
                    _ => 176,
                },
                l,
            ),
            l,
        )
    };
    // Galemantle has the least of an edge, over Cairnox, so its company is a little stronger.
    let cobbin = first == 0;
    match bout {
        FERNWAY => vec![(NIBBIN, 4)],
        LAKE => vec![(NIBBIN, 10), mine(12)],
        OVENS if cobbin => vec![(PANTRYMOUSE, 17), (COGLET, 17), mine(17)],
        OVENS => vec![(NIBBIN, 15), (COGLET, 15), mine(17)],
        PIER if cobbin => vec![(PANTRYMOUSE, 21), (TOMELORD, 21), partner(18), mine(23)],
        PIER => vec![(PANTRYMOUSE, 21), (BOOKWYRM, 20), partner(18), mine(23)],
        BASKET => vec![(PANTRYMOUSE, 30), (TOMELORD, 29), mine(if first == 2 { 31 } else { 32 })],
        LANDING => vec![(PANTRYMOUSE, 40), (TOMELORD, 40), (GEARWRIGHT, 34), partner(40), mine(42)],
        _ => vec![(PANTRYMOUSE, 45), (TOMELORD, 45), partner(45), (CANDELABRUIN, 45), (CLOCKOLOSSUS, 45), mine(46)],
    }
}

const fn corrie(look: Look, skill: u32, beaten: &'static str) -> Keeper {
    Keeper {
        name: "Corrie Lantry",
        look,
        intro: "",
        beaten,
        after: "",
        pay: 0,
        skill,
        team: &[],
        beacon: None,
    }
}

const fn bout(
    flag: usize,
    who: Keeper,
    target: (u32, u32),
    team: fn(&Game) -> Vec<(u16, u8)>,
    lost: &'static str,
    then: fn(&mut Game),
) -> Duel {
    Duel {
        team: Some(team),
        friendly: Some(lost),
        late: true,
        sky: if flag == BASKET { Some(Weather::Rain) } else { None },
        sight: 0,
        then: Some(then),
        ..Duel::new(flag, who, target)
    }
}

/// What Corrie says before a bout, the first time and after that. The last line of either is the question.
fn speech(g: &Game, bout: usize) -> (Vec<String>, &'static str, &'static str) {
    let mine = SPECIES[grown(edge_kin(first_kin(g)), 12) as usize].name;
    let big = SPECIES[grown(edge_kin(first_kin(g)), 23) as usize].name;
    let met = g.story.corrie.met;
    let mut s: Vec<String> = vec![];
    let mut say = |t: &str| s.push(t.to_string());
    if !met && (LAKE..PIER).contains(&bout) {
        say("Someone hurries over with a satchel full of books.\n\
            You don't know me. I'm Corrie Lantry. I was going to be the lamplighter. I trained for three years, and \
            then I overslept.\n\
            It's fine. I'm fine. It was only eleven minutes.");
    }
    let (first, again) = match bout {
        LAKE => {
            say(&format!(
                "Corrie: Look! {mine}! It sat on Volume Four and wouldn't get up, so I think we're a pair now."
            ));
            say(
                "Corrie: And you've lit the Moss Light. I saw it from the road. It's very good. It's very... green.\n\
                I wrote a speech for when I lit it. Eleven pages. I read it to the frogs instead. They were polite.",
            );
            (
                "Corrie: You look worn out, so tea first. I want to beat you at your best. Have a bout?",
                "Corrie: The flask's still warm. Tea, then a bout?",
            )
        }
        OVENS => {
            say("Corrie: Don't touch that door without an oven glove. Volume Six, page one.\n\
                I have now touched that door twice.");
            say(&format!(
                "Corrie: Guess what, though! {mine} blazed up! It's a {big} now! I cried. I put it in the log as \
                'light rain'.\n\
                The whole town says you're a natural. They keep telling me. I'm just trying to buy a bun."
            ));
            (
                "Corrie: Tea first, then a bout. I've been up since four, practising. Ready?",
                "Corrie: I've read Volume Six again. Tea, then a bout?",
            )
        }
        PIER => {
            if !met {
                say("Corrie: You came! You got my letter! I wrote nine. That was the short one.\n\
                    I'm Corrie. I trained for three years to do what you did. You did it while I was looking for my \
                    shoe.");
            }
            say(if g.flags[F_END] {
                "Corrie: I had a list, you know. Light the Moss Light. Light the Kiln Light. Light the Salt Light.\n\
                You've done my whole list. Then you did the Tallow Light, and I hadn't even dared to write that down."
            } else {
                "Corrie: So that's three. Moss, Kiln, Salt. I watched this one from behind the soup stall.\n\
                I had a list, you know. You've done my whole list."
            });
            (
                "Corrie: One proper bout. I've done nothing but practise. Tea first, though. Tea's still tea. Ready?",
                "Corrie: I'm still here. Obviously. Tea, then once more?",
            )
        }
        BASKET => {
            say("Corrie: Don't look at the hat.");
            say(if g.flags[SKERRY_AGAIN] {
                "Corrie: I know. Skerry left. She said the jars go cold. I said that sounds like a labelling \
                problem.\n\
                So I'm labelling them."
            } else {
                "Corrie: They have rosters here. They have labels. Nobody just gets handed a lantern because a kin \
                liked their face.\n\
                And nobody can be late for being the lamplighter. They haven't got one. They just save what they can."
            });
            say("Corrie: I'm in charge of forty jars. Forty! I've counted them twice. It's either forty or \
                thirty-nine.");
            (
                "Corrie: There's a bout on the roster for quarter past. It has your name on it. In pencil. Tea first?",
                "Corrie: The roster says you're late. Nobody's told it about my watch. Tea, then a bout?",
            )
        }
        LANDING => {
            say("Corrie: No hat. You can look now.\n\
                Skerry opened the oldest jar for me. The label was beautiful. There was nothing inside but fog.");
            say("Corrie: I was so careful with them. I didn't know you could be careful with a thing until it was \
                gone.\n\
                Farwick's just through there. Someone has to go in first. I'd like it to be me. I always like it to \
                be me.");
            (
                "Corrie: So let's settle it properly. Tea first. It's a new flask. Ready?",
                "Corrie: Well? Tea, and then we settle who goes in first?",
            )
        }
        STAIRS => {
            say("Corrie: I've lit sixty lamps since Farwick! Little ones. Jetties, mostly. The ones nobody was \
                minding.\n\
                Nobody asked me to. It's the best job I've ever had, and I gave it to myself.");
            say("Corrie: I used to think there was only one lamplighter. One! For all those lamps!\n\
                So I don't need to win this. It's on my list anyway. Force of habit.");
            (
                "Corrie: One last bout before you climb? Tea first. Ready?",
                "Corrie: Whenever you like. I'm early. I'm so early. Tea, then a bout?",
            )
        }
        _ => {
            say(&format!(
                "???: You're the lamplighter? But I'm the lamplighter! I've read all nine volumes! I've got the \
                satchel!\n\
                I only overslept a little. Eleven minutes. Then I had to find my other shoe.\n\
                I'm Corrie Lantry, and that's a {}. I've got four whole pages on those. Hello, you. ...No. Focus.",
                SPECIES[first_kin(g) as usize].name
            ));
            say("Corrie: Right. Bout. It's on my list for today. I've written \"win\" next to it.");
            ("", "Corrie: I've sharpened my pencil. Tea, then another go?")
        }
    };
    (s, first, again)
}

/// Corrie starts talking about a bout, from this spot.
fn begin(g: &mut Game, bout: usize, spot: (i32, i32)) {
    let bit = 1u8 << (bout - BOUT);
    let (lines, first, again) = speech(g, bout);
    let s = &mut g.story.corrie;
    (s.next, s.spot) = (bout, spot);
    let new = s.told & bit == 0;
    (s.met, s.told) = (true, s.told | bit);
    if new {
        for l in lines {
            g.say(&l);
        }
    }
    let q = if new { first } else { again };
    // Only the very first bout starts by itself. After that nobody has to.
    g.events.push_back(if q.is_empty() {
        Event::Do(fight)
    } else {
        Event::Ask(q.into(), vec![Event::Do(fight)])
    });
}

fn fight(g: &mut Game) {
    for k in &mut g.party {
        k.heal_full();
    }
    g.synth.sfx(Sfx::Heal);
    g.toast = (90, "Everyone is mended.".into());
    g.duel(g.story.corrie.next);
}

/// The open meeting on this map, and where Corrie waits. Fernway is not among them: see `chase`.
fn waiting(g: &Game) -> Option<(usize, (i32, i32))> {
    let bout = match g.map {
        MOSS => LAKE,
        KILN => OVENS,
        SALT => PIER,
        FLATS => BASKET,
        STAR => LANDING,
        TALLOW => STAIRS,
        _ => return None,
    };
    if g.flags[bout] {
        return None;
    }
    ['a', 'd']
        .into_iter()
        .filter_map(|c| g.this_map().find(c))
        .find(
            |p| matches!(g.here(g.map, p.0, p.1), Some(Entity::Actor(_, _, f)) if std::ptr::fn_addr_eq(*f, meet as Deed)),
        )
        .map(|p| (bout, p))
}

/// Someone speaks to Corrie.
fn meet(g: &mut Game, at: (i32, i32)) {
    if let Some((bout, _)) = waiting(g) {
        return begin(g, bout, at);
    }
    let (yours, other) =
        (SPECIES[edge_kin(first_kin(g)) as usize].name, SPECIES[third_kin(first_kin(g)) as usize].name);
    let all: Vec<String> = match g.map {
        LODGE => vec![
            format!(
                "Corrie: Nana says I don't choose. She says you just sit here and see who likes you. There's no \
                chapter on that!\n\
                ...{yours} has sat on Volume Four. It won't get up. I think that might be a yes?"
            ),
            format!(
                "Corrie: {other} wants to stay by the hearth with Nana. It's got its own blanket. I respect that.\n\
                Go on, I'll catch up. I've got a very detailed map. Is this it? No, that's a recipe."
            ),
        ],
        STAR => vec![
            "Corrie: You first. I'll keep the path lit behind you. Somebody should have done that last time.".into(),
            "Corrie: If it gets dark in there, look back. I'll be the light that's waving.".into(),
        ],
        _ if g.flags[WATCH_WON] => vec![
            "Corrie: You did it! I saw the sun come up from the doorstep. Nana made me promise to say I didn't cry.\n\
            Here's your coat. I found a bun in it. There isn't a bun in it now."
                .into(),
            "Corrie: I'm off to do the jetties at dusk. Come along, if you like. I'll bring the flask. You bring you."
                .into(),
        ],
        _ => vec![
            "Corrie: Up you go. I've got your coat. You keep a lot of string in here.".into(),
            "Corrie: I'm not late. I checked my watch. Then I checked a better watch.".into(),
        ],
    };
    let n = g.story.corrie.chat;
    g.story.corrie.chat = n + 1;
    g.say(&all[n % all.len()]);
}

// ---------------------------------------------------------------- running up and running off
/// The quickest way for Corrie from one tile to another, around everything solid.
fn way(g: &Game, from: (i32, i32), to: impl Fn(i32, i32) -> bool, avoid: &[(i32, i32)]) -> Option<VecDeque<u8>> {
    let mut seen = vec![(from, usize::MAX, 0u8)];
    let mut i = 0;
    while i < seen.len() {
        let p = seen[i].0;
        if to(p.0, p.1) {
            let (mut v, mut j) = (VecDeque::new(), i);
            while seen[j].1 != usize::MAX {
                v.push_front(seen[j].2);
                j = seen[j].1;
            }
            return Some(v);
        }
        for d in 0..4 {
            let n = (p.0 + delta(d).0, p.1 + delta(d).1);
            if !g.blocked(g.map, n.0, n.1) && !avoid.contains(&n) && !seen.iter().any(|s| s.0 == n) {
                seen.push((n, i, d));
            }
        }
        i += 1;
    }
    None
}

/// Bout 1: Corrie comes running up the road behind the player, very late.
fn chase(g: &mut Game) -> bool {
    let me = (g.x, g.y);
    let back = (g.tail.0, g.tail.1);
    let side = [(1, 0), (-1, 0), (0, 1), (0, -1)].map(|d| (me.0 + d.0, me.1 + d.1));
    let Some(door) = g.this_map().find('1') else { return false };
    let Some(mut route) =
        side.iter().filter(|p| **p != back).find_map(|&p| way(g, door, |x, y| (x, y) == p, &[me, back]))
    else {
        return false;
    };
    // From below the edge of the map.
    route.push_front(UP);
    let len = route.len() as i32;
    let mut s = Stage {
        map: g.map,
        x: door.0,
        y: door.1 + 1,
        dir: UP,
        look: look::CORRIE,
        route,
        prog: 0,
        off: false,
    };
    let end = s.route.iter().fold((s.x, s.y), |p, d| (p.0 + delta(*d).0, p.1 + delta(*d).1));
    // Corrie holds still until the shouting is over.
    s.prog = -1;
    (g.story.corrie.stage, g.story.corrie.spot) = (Some(s), end);
    g.synth.sfx(Sfx::Alert);
    g.say("???: Wait! Wait! Stop! ...Hang on, it's my shoe again. WAIT!");
    g.events.push_back(Event::Do(|g| {
        if let Some(s) = &mut g.story.corrie.stage {
            s.prog = 0;
        }
    }));
    g.events.push_back(Event::Wait(len * 16 / PACE + 14));
    g.events.push_back(Event::Do(|g| {
        let at = g.story.corrie.spot;
        face(g, at);
        begin(g, FERNWAY, at);
    }));
    true
}

/// The player turns to Corrie, and Corrie to the player.
fn face(g: &mut Game, at: (i32, i32)) {
    let (dx, dy) = (at.0 - g.x, at.1 - g.y);
    g.dir = if dx.abs() > dy.abs() {
        if dx > 0 {
            RIGHT
        } else {
            LEFT
        }
    } else if dy > 0 {
        DOWN
    } else {
        UP
    };
    let d = g.dir ^ 1;
    if let Some(s) = &mut g.story.corrie.stage {
        s.dir = d;
    }
}

/// Corrie stays in view on the spot where the bout began, although the bout is done.
fn linger(g: &mut Game, look: Look) {
    let s = &g.story.corrie;
    if s.stage.is_none() {
        let (x, y) = s.spot;
        g.story.corrie.stage =
            Some(Stage { map: g.map, x, y, dir: DOWN, look, route: VecDeque::new(), prog: 0, off: false });
    }
    face(g, g.story.corrie.spot);
}

/// And then runs off, to whatever is next on the list.
fn leave(g: &mut Game) {
    g.events.push_back(Event::Do(|g| {
        let Some(s) = g.story.corrie.stage.clone() else { return };
        let (out, on) = match g.map {
            MOSS => ('3', RIGHT),
            FLATS => ('2', RIGHT),
            FERN => ('1', DOWN),
            _ => ('1', LEFT),
        };
        let to = |x: i32, y: i32| g.this_map().raw(x, y) == out;
        let me = (g.x, g.y);
        let mut route = way(g, (s.x, s.y), to, &[me]).or_else(|| way(g, (s.x, s.y), to, &[])).unwrap_or_default();
        route.push_back(on); // and over the edge
        g.story.corrie.stage = Some(Stage { route, off: true, ..s });
    }));
    g.events.push_back(Event::Wait(40));
}

fn tick(g: &mut Game) {
    // A meeting that has been passed by counts as done.
    for i in 0..3 {
        if g.flags[F_BEACON + i] {
            g.flags[BOUT + i] = true;
        }
    }
    let Some(s) = &mut g.story.corrie.stage else { return };
    if s.map != g.map {
        g.story.corrie.stage = None;
        return;
    }
    if s.prog >= 0 {
        if let Some(&d) = s.route.front() {
            s.dir = d;
            s.prog += PACE;
            if s.prog >= 16 {
                (s.x, s.y, s.prog) = (s.x + delta(d).0, s.y + delta(d).1, 0);
                s.route.pop_front();
            }
        } else if s.off {
            g.story.corrie.stage = None;
            return;
        }
    }
    let l = s.look;
    if g.drawing && !g.people.iter().any(|p| p.0 == l) {
        g.people.push((l, tiles::person(l)));
    }
}

/// Whoever is further down the screen stands in front, so Corrie is drawn either below everyone or above.
fn draw(g: &Game, c: &mut Canvas, front: bool) {
    let Some(s) = g.story.corrie.stage.as_ref().filter(|s| s.map == g.map) else {
        return;
    };
    let (dx, dy) = if s.route.is_empty() { (0, 0) } else { delta(s.dir) };
    let (x, y) = (s.x * 16 + dx * s.prog.max(0), s.y * 16 + dy * s.prog.max(0));
    let me = if g.stride > 0 {
        g.from.1 * 16 + (g.y - g.from.1) * 16 * g.stride / 48
    } else {
        g.y * 16
    };
    if (y > me) != front {
        return;
    }
    let Some(p) = g.people.iter().find(|p| p.0 == s.look) else { return };
    let stride = if s.route.is_empty() || s.prog < 0 || s.prog >= 11 {
        0
    } else {
        1 + s.route.len() % 2
    };
    c.ellipse(x + 8, y + 13, 6, 2, INK, 0.28);
    c.blit(&p.1[[0, 1, 2, 2][s.dir as usize]][stride], x - 4, y - 9, s.dir == LEFT);
}

fn standing(g: &Game, x: i32, y: i32) -> bool {
    g.story
        .corrie
        .stage
        .as_ref()
        .is_some_and(|s| s.map == g.map && !s.off && s.route.is_empty() && (s.x, s.y) == (x, y))
}

/// How far Corrie sees, the same way everybody does: straight ahead.
const SIGHT: i32 = 4;

/// How far to either side Corrie watches the water from the pier.
const LOOKOUT: i32 = 6;

/// Whether the player is swimming round the pier instead of walking along it. Nobody misses a splash that close.
fn swims_past(g: &Game, pier: (i32, i32)) -> bool {
    g.afloat() && g.y >= pier.1 && (g.x - pier.0).abs() <= LOOKOUT
}

/// Corrie notices the player.
fn step(g: &mut Game) -> bool {
    if g.map == FERN {
        let open = g.flags[F_START] && !g.flags[FERNWAY] && !g.flags[F_BEACON] && g.story.corrie.stage.is_none();
        return open && (19..=21).contains(&g.y) && chase(g);
    }
    let Some((bout, at)) = waiting(g) else { return false };
    let Some(Entity::Actor(_, dir, _)) = g.here(g.map, at.0, at.1) else {
        return false;
    };
    if g.story.rested.contains(&bout) {
        return false;
    }
    if bout == PIER && swims_past(g, at) {
        g.story.rested.push(bout);
        g.synth.sfx(Sfx::Alert);
        g.events.push_back(Event::Emote(at.0, at.1, 0));
        g.say("Corrie: Hoy! You, in the water! The pier's right here! I've been standing on it all morning!");
        begin(g, bout, at);
        return true;
    }
    if !g.in_sight(at, *dir, SIGHT) {
        return false;
    }

    // Asked once, then left in peace until the player has been elsewhere.
    g.story.rested.push(bout);
    g.synth.sfx(Sfx::Alert);
    g.events.push_back(Event::Emote(at.0, at.1, 0));
    let beside = g.challenge_from(at, *dir);
    begin(g, bout, beside);
    true
}

/// Someone who has never met Corrie, with all three beacons lit: the first three meetings are long past.
fn arrive(g: &mut Game) {
    if g.story.corrie.stage.as_ref().is_some_and(|s| s.map != g.map) {
        g.story.corrie.stage = None;
    }
    if !g.flags[F_START] || !g.flags[F_BEACON + 2] || g.flags[LETTER] || g.story.corrie.met || g.flags[PIER] {
        return;
    }
    g.say("A gull drops a letter at your feet. The envelope is full of crossings-out.");
    g.say(
        "\"Overslept. Then the fog. Then I was too embarrassed to write.\n\
        I was meant to be the lamplighter. I've got all the books. I hear you've done rather well without them.\n\
        Meet me on the pier at Saltspire. I'll be the one who's early, for once.\n\
        Corrie Lantry\"",
    );
    g.events.push_back(Event::Do(|g| {
        g.flags[LETTER] = true;
        g.autosave();
    }));
}

// ---------------------------------------------------------------- things
/// The two kin that weren't chosen: one stays by Nana's hearth, the other is waiting for Corrie.
static BY_THE_HEARTH: Thing = Thing {
    solid: false,
    draw: |g, c, at, t| {
        if let Some(sp) = by_hearth(g, at) {
            c.ellipse(8, 13, 7, 2, INK, 0.28);
            c.blit(&kin::art::finish(sp as usize, 24, false), -4, -8 - (t / 24 + at.0) % 2, at.0 > 5);
        }
    },
    act: |g, at| {
        if let Some(sp) = by_hearth(g, at) {
            let n = SPECIES[sp as usize].name;
            let s = if at.0 < 5 {
                format!("{n} opens one eye, sees that it's only you, and goes back to being warm.")
            } else if g.flags[FERNWAY] {
                format!("{n} is sitting on 'Volume Four: Wicks'. It looks very settled.")
            } else {
                format!("{n} is watching the door, as if someone were late.")
            };
            g.say(&s);
        }
    },
};

fn by_hearth(g: &Game, at: (i32, i32)) -> Option<u16> {
    if at.0 < 5 {
        Some(third_kin(first_kin(g)))
    } else {
        (!g.flags[F_BEACON]).then(|| edge_kin(first_kin(g)))
    }
}

static JAR: Thing = Thing {
    solid: true,
    draw: |_, c, at, t| {
        let glow = 0.30 + 0.08 * ((t as f32) * 0.05 + at.0 as f32 * 2.0).sin();
        for (x, y, warm) in [(1, 0, true), (8, 1, at.0 % 2 == 0), (4, 6, true)] {
            c.ellipse(x + 4, y + 9, 5, 2, INK, 0.28);
            if warm {
                c.ellipse(x + 4, y + 5, 8, 8, AMBER, glow);
            }
            let (fx, fy) = (x * 2, y * 2);
            c.rounded(fx, fy + 2, 16, 18, 5, INK);
            c.rounded(fx + 2, fy + 5, 12, 13, 4, if warm { 0xffd070 } else { 0x9aa0b8 });
            c.fine(fx + 4, fy + 7, 2, 6, if warm { 0xfff6c0 } else { 0xc8ccdc });
            c.rounded(fx, fy, 16, 6, 2, INK);
            c.fine(fx + 2, fy + 1, 12, 3, 0xa07848);
            c.fine(fx + 7, fy + 12, 6, 4, CREAM);
        }
    },
    act: |g, _| {
        g.say(
            "Jars of light, each with a neat label. FLATS, ROW 2, JAR 11. PLEASE DON'T SHAKE.\n\
            The one at the back isn't glowing at all.",
        )
    },
};

pub static FEATURE: Feature = Feature {
    patches: &[
        Patch::Add(
            LODGE,
            &[(8, 2)],
            'a',
            '_',
            Entity::If(When::after(&[FERNWAY]).until(&[F_BEACON]), '_', &Entity::Actor(look::CORRIE, LEFT, meet)),
        ),
        Patch::Add(
            LODGE,
            &[(4, 1), (7, 1)],
            'd',
            '_',
            Entity::If(When::after(&[F_START]), '_', &Entity::Thing(&BY_THE_HEARTH)),
        ),
        Patch::Add(
            MOSS,
            &[(10, 7)],
            'a',
            '.',
            Entity::If(
                When::after(&[F_BEACON]).until(&[LAKE, F_BEACON + 1]),
                '.',
                &Entity::Actor(look::CORRIE, RIGHT, meet),
            ),
        ),
        Patch::Add(
            KILN,
            &[(14, 1)],
            'a',
            '.',
            Entity::If(
                When::after(&[F_BEACON]).until(&[OVENS, F_BEACON + 1]),
                '.',
                &Entity::Actor(look::CORRIE, DOWN, meet),
            ),
        ),
        // Out on the pier once Skerry is beaten, or a little nearer the beach for someone who came because of the
        // letter.
        Patch::Add(
            SALT,
            &[(13, 14)],
            'a',
            '=',
            Entity::If(
                When::after(&[F_BEACON + 2, SKERRY]).until(&[PIER]),
                '=',
                &Entity::Actor(look::CORRIE, LEFT, meet),
            ),
        ),
        Patch::Add(
            SALT,
            &[(13, 13)],
            'd',
            '=',
            Entity::If(
                When::after(&[F_BEACON + 2, LETTER]).until(&[PIER, SKERRY]),
                '=',
                &Entity::Actor(look::CORRIE, LEFT, meet),
            ),
        ),
        Patch::Add(
            FLATS,
            &[(10, 10)],
            'a',
            '.',
            Entity::If(
                When::after(&[PIER, SKERRY]).until(&[BASKET]),
                '.',
                &Entity::Actor(look::CORRIE_BASKET, DOWN, meet),
            ),
        ),
        Patch::Add(
            FLATS,
            &[(11, 10), (12, 10)],
            'd',
            '.',
            Entity::If(When::after(&[PIER, SKERRY]).until(&[BASKET]), '.', &Entity::Thing(&JAR)),
        ),
        // Corrie moves over by a tile during the bout, and minds the path from there until Farwick is lit.
        Patch::Add(
            STAR,
            &[(30, 11)],
            'a',
            '.',
            Entity::If(
                When::after(&[F_END, SKERRY_AGAIN, SPRAKE_FIRST, BASKET]).until(&[LANDING]),
                '.',
                &Entity::Actor(look::CORRIE, DOWN, meet),
            ),
        ),
        Patch::Add(
            STAR,
            &[(29, 11)],
            'd',
            '.',
            Entity::If(When::after(&[LANDING]).until(&[FARWICK_LIT]), '.', &Entity::Actor(look::CORRIE, DOWN, meet)),
        ),
        // Every Warden: the same as for the Long Watch.
        Patch::Add(
            TALLOW,
            &[(5, 2)],
            'a',
            '_',
            Entity::If(
                When::after(&[F_END, LANDING, FARWICK_LIT, 2, 5, 8, 20, 24, 26]),
                '_',
                &Entity::Actor(look::CORRIE, RIGHT, meet),
            ),
        ),
    ],
    duels: &[
        bout(
            FERNWAY,
            corrie(look::CORRIE, 25, "Oh. ...Right. I'll have to use the other column. It says 'or learn something'."),
            (85, 100),
            |g| team(FERNWAY, first_kin(g)),
            "Oh no. Is everyone all right? Sit down, I've got a flask. My watch runs fast, so I don't think that one \
            counted.\n\
            There. All mended! Say when, and we'll do it properly.",
            |g| {
                linger(g, look::CORRIE);
                g.say(
                    "Corrie: Nana Tallow still has two kin by the hearth, hasn't she? Then I can catch up! I'm very \
                    good at catching up. I get a lot of practice.\n\
                    Here, for the road. I packed eleven of everything.",
                );
                g.events.push_back(Event::Give(DEW, 2));
                g.say("Corrie: I'll see you at the Moss Light! I'll be the one who's already there! ...Probably!");
                leave(g);
            },
        ),
        bout(
            LAKE,
            corrie(look::CORRIE, 75, "That's not what the diagram said would happen."),
            (60, 95),
            |g| team(LAKE, first_kin(g)),
            "Did I...? I did! I'm so sorry! I mean, hooray. I mean, are you hurt? It's the watch. You were eleven \
            minutes early.\n\
            Tea all round. There. Shall we call that one practice?",
            |g| {
                linger(g, look::CORRIE);
                let n = SPECIES[edge_kin(first_kin(g)) as usize].name;
                g.say(&format!(
                    "Corrie: Look at {n}, though. It had a lovely time. It doesn't even know it lost.\n\
                    Take some honey. I packed eleven of those too."
                ));
                g.events.push_back(Event::Give(HONEY, 1));
                g.say(
                    "Corrie: Right. Kilnrow. I'm going to run ahead and be there first. Don't run. Please don't run.",
                );
                leave(g);
            },
        ),
        bout(
            OVENS,
            corrie(look::CORRIE, 70, "But I did everything right. I checked. I checked every page."),
            (55, 90),
            |g| team(OVENS, first_kin(g)),
            "That's... I won? Don't look like that, you were wonderful. It's this heat. And my watch.\n\
            Drink up. All mended? Go again. I'd rather win one you're awake for.",
            |g| {
                linger(g, look::CORRIE);
                g.say(
                    "Corrie: It's only that... it should have been me. That's not your fault. I just haven't got \
                    anywhere else to put it.\n\
                    Sorry. Have a biscuit. No, that's a lantern. Have that instead.",
                );
                g.events.push_back(Event::Give(BRIGHT, 1));
                g.say("Corrie: Good luck in there. I mean it. I've written it down, so it must be true.");
                leave(g);
            },
        ),
        bout(
            PIER,
            corrie(look::CORRIE, 70, "No. No, that was my best one. That was it."),
            (55, 90),
            |g| team(PIER, first_kin(g)),
            "Oh. I thought that would feel different.\n\
            Are you all right? You weren't being kind, were you? Here, drink this. Do it again, and don't be kind.",
            |g| {
                linger(g, look::CORRIE);
                g.say("Corrie: Three years. Nine volumes. Then what was all the work for?");
                g.say(
                    "Corrie: A lady with a basket was here before. She asked if I'd eaten. She said there's always a \
                    place for someone careful.\n\
                    Take the honey. I'm not hungry. And don't follow me, I know the way! I've got the map!\n\
                    ...It's upside down. I know it's upside down!",
                );
                g.events.push_back(Event::Give(HONEY, 2));
                leave(g);
            },
        ),
        bout(
            BASKET,
            corrie(look::CORRIE_BASKET, 45, "Don't write that down. No, wait. I'm the one who writes things down."),
            (55, 90),
            |g| team(BASKET, first_kin(g)),
            "It's the hat. It puts everyone off. It puts me off, and I'm under it.\n\
            Here, tea. There's a form for tea, but I won't tell if you don't. All mended. Again?",
            |g| {
                linger(g, look::CORRIE_BASKET);
                g.say(if g.flags[SKERRY_AGAIN] {
                    "Corrie: She was right about the jars, wasn't she? I've been counting so I wouldn't have to \
                    look.\n\
                    I'm going to look. I'm going to take the lids off and look."
                } else {
                    "Corrie: One of the jars has gone cold. Skerry says it needs a better lid. I've changed the lid. \
                    I've changed it four times.\n\
                    ...I don't think it's the lid.\n\
                    I'm to take these to the Old Foundry by four. If you see Skerry there, could you ask her? I \
                    don't like to."
                });
                g.say(
                    "Corrie: Have this. It isn't Bushel stock, it's mine. I packed it myself, back when I was \
                    packing for something else.",
                );
                g.events.push_back(Event::Give(EMBERSEED, 1));
                leave(g);
            },
        ),
        bout(
            LANDING,
            corrie(look::CORRIE, 80, "You first, then. ...I don't mind! I just checked, and I really don't mind!"),
            (55, 90),
            |g| team(LANDING, first_kin(g)),
            "Ha! I go first! ...No. No, I don't like it. It's very dark in there, and you've got the better \
            lantern.\n\
            Tea. All mended. Go again, and try harder.",
            |g| {
                g.say(
                    "Corrie: I'll stay on the path and keep it lit behind you. Take these. Eleven was always too \
                    many for one person.",
                );
                g.events.push_back(Event::Give(EMBERSEED, 2));
            },
        ),
        bout(
            STAIRS,
            corrie(look::CORRIE, 90, "I think that's the first time I've ever enjoyed losing. Do it again! No, don't."),
            (55, 90),
            |g| team(STAIRS, first_kin(g)),
            "I won. I actually won! And all I want to do is go and tell you about it, and you're right here!\n\
            Tea. All mended. Come on, once more. I liked that.",
            |g| {
                g.say(
                    "Corrie: Give me your coat. It's warm up there, and you'll only leave it somewhere.\n\
                    And have these. No, all of them. I packed them for the top of the stairs, three years ago. They \
                    ought to get there.",
                );
                g.events.push_back(Event::Give(HONEY, 3));
                g.say("Corrie: Go on, lamplighter. I'll mind the door.");
            },
        ),
    ],
    arrive,
    step,
    // Easy to walk past otherwise, now that Corrie only sees what's straight ahead.
    beckons: |g, x, y| waiting(g).is_some_and(|(_, at)| at == (x, y)),
    tick,
    poke: |g, x, y| {
        standing(g, x, y) && {
            if !g.flags[FERNWAY] {
                begin(g, FERNWAY, (x, y));
            }
            true
        }
    },
    blocks: standing,
    floor: |g, c, _| draw(g, c, false),
    paint: |g, c, _| draw(g, c, true),
    save: |g| if g.story.corrie.met { "corrie 1\n".into() } else { String::new() },
    load: |g, k, n| {
        if k == "corrie" {
            g.story.corrie.met = n.first() == Some(&1);
        }
    },
    ..Feature::PLAIN
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::{Action, Battle, Foe, Kin, Outcome, Rng};
    use crate::game::Pad;
    use crate::story::DELUXE;

    fn press(g: &mut Game, b: u16) {
        g.tick(b);
        g.tick(0);
    }

    fn resume(s: &str) -> Game {
        let mut g = Game::new(9, Some(s));
        assert!(g.has_save(), "refused: {s}");
        g.drawing = false;
        press(&mut g, Pad::A);
        for _ in 0..40 {
            g.tick(0);
        }
        g
    }

    /// A game continued at this spot. `corrie` says whether the save knows the two have met.
    fn at(map: usize, x: i32, y: i32, dir: u8, first: u16, lvls: &[u8], flags: &[usize], met: bool) -> Game {
        let mut g = Game::new(9, None);
        g.party = lvls
            .iter()
            .enumerate()
            .map(|(i, l)| Kin::new(if i == 0 { grown(first, *l) } else { 6 }, *l))
            .collect();
        for f in flags.iter().chain(&[F_START]) {
            g.flags[*f] = true;
        }
        (g.map, g.x, g.y, g.dir, g.coins) = (map, x, y, dir, 1000);
        (g.story.first, g.story.corrie.met) = (Some(first), met);
        resume(&g.to_save())
    }

    fn walk(g: &mut Game, b: u16) {
        let from = (g.x, g.y);
        for _ in 0..40 {
            g.tick(b);
            if (g.x, g.y) != from {
                break;
            }
        }
        for _ in 0..16 {
            g.tick(0);
        }
    }

    /// Reads on until a battle begins (true) or nothing is waiting, answering yes or no.
    fn read(g: &mut Game, yes: bool) -> bool {
        for _ in 0..6000 {
            if g.in_battle() {
                return true;
            }
            if g.idle() {
                return false;
            }
            press(g, if yes { Pad::A } else { Pad::B });
        }
        panic!("still busy: {}", g.debug())
    }

    fn foes(g: &Game) -> Vec<(u16, u8)> {
        g.arena().unwrap().battle.theirs.iter().map(|k| (k.kind, k.level)).collect()
    }

    const DONE: &[usize] = &[2, 5, 8, 20, 24, 26, 81, 82, 83, 84, 190, 191, 192, 193, 194, 226, 227, 228];
    /// Bout, map, a spot nearby, the way to walk, and what has to have happened.
    fn meetings() -> Vec<(usize, usize, (i32, i32), u16, Vec<usize>)> {
        let upto = |n: usize| DONE[..n].to_vec();
        vec![
            (LAKE, MOSS, (13, 6), Pad::DOWN, vec![2, 81, 190]),
            (OVENS, KILN, (14, 5), Pad::UP, vec![2, 81, 190, 191]),
            (PIER, SALT, (12, 11), Pad::DOWN, vec![2, 5, 8, 81, 82, 83, 190, 191, 192, SKERRY]),
            (BASKET, FLATS, (7, 11), Pad::RIGHT, [upto(14), vec![SKERRY]].concat()),
            (LANDING, STAR, (27, 12), Pad::RIGHT, upto(18)),
            (STAIRS, TALLOW, (6, 4), Pad::UP, [upto(18), vec![195, FARWICK_LIT]].concat()),
        ]
    }

    #[test]
    fn corrie_catches_up_on_the_first_road_and_losing_costs_nothing() {
        for first in [0u16, 2, 4] {
            let mut g = at(FERN, 10, 23, UP, first, &[5], &[], false);
            walk(&mut g, Pad::UP);
            assert!(g.idle());
            walk(&mut g, Pad::UP);
            assert!(!g.idle(), "Corrie has seen us");
            assert!(read(&mut g, false), "the first bout isn't a question");
            assert_eq!(foes(&g), [(116, 4)]);
            g.party.clear();
            g.finish(Outcome::Lost);
            assert!(!read(&mut g, true));
            assert_eq!((g.map, g.coins, g.flags[FERNWAY]), (FERN, 1000, false));
            assert!(g.party.iter().all(|k| k.hp == k.max_hp()));
            // Corrie stays right there, in the way of nobody, and doesn't start again.
            let (x, y) = g.story.corrie.spot;
            assert!(g.blocked(FERN, x, y) && (x - g.x).abs() + (y - g.y).abs() == 1);
            press(&mut g, Pad::A);
            assert!(read(&mut g, true), "but would love another go");
            g.finish(Outcome::Won);
            let dew = g.bag[DEW];
            // The gift is in the save before a word has been read.
            let h = resume(g.save_out.as_ref().unwrap());
            assert!(h.flags[FERNWAY] && h.bag[DEW] == dew + 2 && h.story.corrie.stage.is_none() && h.story.corrie.met);
            read(&mut g, true);
            assert_eq!((g.bag[DEW], g.coins), (dew + 2, 1000));
            for _ in 0..300 {
                g.tick(0);
            }
            assert!(g.story.corrie.stage.is_none() && !g.blocked(FERN, x, y) && g.idle(), "and off again");
            // At Nana's, choosing. The third kin stays there for good.
            assert!(
                g.here(LODGE, 8, 2).is_some()
                    && by_hearth(&g, (7, 1)) == Some(edge_kin(first))
                    && by_hearth(&g, (4, 1)) == Some(third_kin(first))
            );
            g.flags[F_BEACON] = true;
            assert!(
                g.here(LODGE, 8, 2).is_none() && by_hearth(&g, (7, 1)).is_none() && by_hearth(&g, (4, 1)).is_some()
            );
        }
    }

    /// From every open tile where the shouting can start, whichever way the player came.
    #[test]
    fn the_run_up_works_from_anywhere() {
        let probe = at(FERN, 10, 24, UP, 0, &[5], &[], false);
        for y in 19..=21 {
            for x in 1..21 {
                if probe.blocked(FERN, x, y) || probe.blocked(FERN, x, y + 1) {
                    continue;
                }
                let mut g = at(FERN, x, y + 1, UP, 0, &[5], &[], false);
                g.story.corrie.met = true;
                for _ in 0..3 {
                    if g.idle() && g.story.corrie.stage.is_none() && g.y != y {
                        walk(&mut g, Pad::UP);
                    }
                }
                if g.in_battle() {
                    continue;
                } // a wild kin was quicker
                let was = (g.x, g.y);
                if !read(&mut g, true) {
                    assert!(g.story.corrie.stage.is_none(), "no bout from {x},{y}");
                    continue;
                }
                if g.story.corrie.stage.is_none() {
                    continue;
                }
                let s = g.story.corrie.stage.clone().unwrap();
                assert!(s.route.is_empty() && (s.x, s.y) == g.story.corrie.spot && (s.x, s.y) != was, "{x},{y}: {s:?}");
            }
        }
    }

    /// On the pier, where Corrie looks out to the west and the player comes from the north.
    #[test]
    fn corrie_calls_nobody_who_is_out_of_sight() {
        let flags = [2, 5, 8, 81, 82, 83, 190, 191, 192, SKERRY];
        let mut g = at(SALT, 13, 12, DOWN, 0, &[12], &flags, true);
        assert_eq!(waiting(&g), Some((PIER, (13, 14))));
        walk(&mut g, Pad::DOWN);
        assert_eq!((g.x, g.y), (13, 13), "right beside them");
        assert!(g.idle(), "called by someone looking the other way");
        press(&mut g, Pad::A);
        assert!(read(&mut g, true), "but they still like to be asked");
    }

    /// Every way round the pier by water, down to the ferry at its end.
    #[test]
    fn nobody_swims_past_corrie_unnoticed() {
        let mut flags = vec![2, 5, 8, 81, 82, 83, 190, 191, 192, SKERRY];
        flags.extend((0..5).map(|skill| crate::flags::skills::F_SKILL + skill));
        for (x, y, b) in [(14, 14, Pad::DOWN), (9, 14, Pad::DOWN), (6, 16, Pad::RIGHT), (20, 16, Pad::LEFT)] {
            let mut g = at(SALT, x, y, DOWN, 0, &[12], &flags, true);
            for _ in 0..3 {
                if g.idle() {
                    walk(&mut g, b);
                }
            }
            assert!(!g.idle() && g.afloat(), "slipped by from {x},{y}: {}", g.debug());
            assert!(!read(&mut g, false) && !g.flags[PIER], "no still means no");
            walk(&mut g, Pad::DOWN);
            assert!(g.idle(), "asked once only");
            let post = waiting(&g).expect("still there").1;
            meet(&mut g, post);
            assert!(read(&mut g, true));
            g.finish(Outcome::Won);
            read(&mut g, true);
            for _ in 0..500 {
                g.tick(0);
            }
            assert!(g.flags[PIER] && g.idle() && g.story.corrie.stage.is_none(), "{}", g.debug());
        }
    }

    #[test]
    fn a_kin_that_went_down_does_not_blaze_up_once_it_is_mended() {
        let (kind, level) =
            SPECIES.iter().enumerate().find_map(|(i, s)| s.evo.map(|evo| (i as u16, evo.0))).expect("some grow");
        for standing in [false, true] {
            let mut g = at(FERN, 10, 23, UP, 0, &[5], &[], true);
            g.party = vec![Kin::new(kind, level), Kin::new(6, 9)];
            begin(&mut g, FERNWAY, (10, 20));
            assert!(read(&mut g, true));
            let Some(mine) = g.arena_mine() else { panic!("no battle") };
            mine[0].hp = standing as i32;
            g.grew_in_battle(0);
            g.finish(Outcome::Lost);
            assert!(g.party[0].hp == g.party[0].max_hp(), "tea for everyone");
            read(&mut g, true);
            assert_eq!(g.party[0].kind != kind, standing);
        }
    }

    /// Six meetings, each with the three teams: they call out once, ask, take no for an answer, and leave or stay as
    /// they should.
    #[test]
    fn every_meeting_asks_first_and_can_be_repeated() {
        for (bout, map, (x, y), b, flags) in meetings() {
            for first in [0u16, 2, 4] {
                let mut g = at(map, x, y, DOWN, first, &[12, 11], &flags, true);
                g.difficulty = 1;
                for k in &mut g.party {
                    k.hp = 1;
                }
                assert!(!g.flags[bout]);
                for _ in 0..3 {
                    if g.idle() {
                        walk(&mut g, b);
                    }
                }
                assert!(!g.idle(), "bout {bout}: no call");
                assert!(!read(&mut g, false) && !g.flags[bout], "no means no");
                assert!(g.party.iter().all(|k| k.hp == 1));
                let at = g.story.corrie.spot;
                meet(&mut g, at);
                assert!(read(&mut g, true));
                assert_eq!(foes(&g), team(bout, first), "bout {bout}");
                assert!(g.arena().unwrap().battle.mine.iter().all(|k| k.hp == k.max_hp()), "tea comes first");
                g.finish(Outcome::Lost);
                assert!(!read(&mut g, true) && g.map == map && g.coins == 1000 && !g.flags[bout]);
                meet(&mut g, at);
                assert!(read(&mut g, true));
                g.finish(Outcome::Won);
                let bag = resume(g.save_out.as_ref().unwrap()).bag;
                read(&mut g, true);
                assert!(g.flags[bout] && g.bag == bag && g.coins == 1000);
                for _ in 0..500 {
                    g.tick(0);
                }
                assert!(g.idle() && g.story.corrie.stage.is_none(), "{}", g.debug());
                assert!(waiting(&g).is_none());
                // Whoever stays has something to say, before and after.
                if bout >= LANDING {
                    let p = ['a', 'd']
                        .into_iter()
                        .filter_map(|c| MAPS[map].find(c))
                        .find(|p| g.here(map, p.0, p.1).is_some())
                        .unwrap();
                    for won in [false, true] {
                        g.flags[WATCH_WON] = won;
                        for _ in 0..3 {
                            meet(&mut g, p);
                            assert!(!read(&mut g, true));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn meetings_close_and_a_letter_reaches_those_who_missed_them() {
        // Between beacons: the next meeting that hasn't been passed by, with an introduction.
        for (lit, closed) in [(1, 1), (2, 2), (3, 3)] {
            let g = at(WICK, 6, 9, DOWN, 2, &[30, 30], &(F_BEACON..F_BEACON + lit).collect::<Vec<_>>(), false);
            assert_eq!(
                (0..7).map(|i| g.flags[BOUT + i]).collect::<Vec<_>>(),
                (0..7).map(|i| i < closed).collect::<Vec<_>>()
            );
            assert_eq!(g.idle(), lit < 3, "a letter once all three are lit");
        }
        let mut g = at(MOSS, 13, 6, DOWN, 2, &[13, 12], &[2, 81], false);
        walk(&mut g, Pad::DOWN);
        assert!(
            speech(&at(MOSS, 13, 6, DOWN, 2, &[13], &[2, 81], false), LAKE).0[0].contains("You don't know me")
                && g.story.corrie.met
        );
        // After the ending: the letter, then the pier, before any of the Bushel.
        let mut g = at(LOW, 12, 14, UP, 4, &[40, 40], &DONE[..10], false);
        assert!(!g.idle() && g.here(SALT, 13, 13).is_none());
        // Closed half-way through, it comes again.
        let mut h = resume(&g.to_save());
        assert!(!h.idle() && !h.flags[LETTER]);
        read(&mut h, true);
        assert!(h.flags[LETTER] && h.here(SALT, 13, 13).is_some() && h.here(SALT, 13, 14).is_none());
        assert!(resume(&h.to_save()).idle(), "only once");
        h.flags[SKERRY] = true;
        assert!(h.here(SALT, 13, 13).is_none() && h.here(SALT, 13, 14).is_some(), "never two of them");
        read(&mut g, true);
        // Late arrivals meet stronger teams.
        (g.map, g.x, g.y) = (SALT, 12, 11);
        let mut g = resume(&g.to_save());
        walk(&mut g, Pad::DOWN);
        walk(&mut g, Pad::DOWN);
        assert!(read(&mut g, true));
        assert!(foes(&g).iter().all(|k| k.1 == 38), "{:?}", foes(&g));
        // A player who met Corrie on the way gets no letter.
        assert!(at(LOW, 12, 14, UP, 4, &[40, 40], DONE, true).idle());
    }

    /// Nobody is walled in by Corrie, and nothing Corrie says is unprintable, whatever has happened.
    #[test]
    fn corrie_blocks_no_road_and_can_be_read() {
        for (_, map, _, _, flags) in meetings() {
            let mut g = at(map, 1, 1, DOWN, 0, &[40, 40], &flags, true);
            let reach = |g: &Game| {
                let mut seen: Vec<(i32, i32)> = vec![];
                let (w, h) = (MAPS[map].w(), MAPS[map].h());
                let mut q: Vec<_> = (0..w * h)
                    .map(|i| (i % w, i / w))
                    .filter(|p| matches!(g.here(map, p.0, p.1), Some(Entity::Warp(..))))
                    .take(1)
                    .collect();
                while let Some(p) = q.pop() {
                    for d in 0..4 {
                        let n = (p.0 + delta(d).0, p.1 + delta(d).1);
                        if !g.blocked(map, n.0, n.1) && !seen.contains(&n) {
                            seen.push(n);
                            q.push(n);
                        }
                    }
                }
                seen
            };
            let with = reach(&g);
            // Ada, of the Bushel's story, stands on the quay until Corrie has moved on.
            let here: Vec<_> = ['a', 'd', '('].into_iter().filter(|c| MAPS[map].find(*c).is_some()).collect();
            for f in BOUT..BOUT + 7 {
                g.flags[f] = true;
            }
            g.flags[FARWICK_LIT] = true;
            let without = reach(&g);
            assert!(
                without.iter().all(|p| with.contains(p) || here.contains(&MAPS[map].raw(p.0, p.1))),
                "{}: cut off",
                MAPS[map].name
            );
        }
        for first in [0, 2, 4] {
            for met in [false, true] {
                for extra in [&[][..], &[F_END, SKERRY_AGAIN]] {
                    let mut g = at(LODGE, 7, 7, UP, first, &[20], extra, met);
                    g.story.corrie.met = met;
                    for bout in BOUT..BOUT + 7 {
                        let (s, a, b) = speech(&g, bout);
                        for t in s.iter().map(|s| s.as_str()).chain([a, b]) {
                            assert!(t.chars().all(crate::engine::gfx::has_glyph), "{t}");
                            for q in [a, b] {
                                assert!(
                                    crate::engine::gfx::wrap(q, 292).len() <= 3,
                                    "a question must fit one page: {q}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    /// Five minutes in, with one kin and no idea: someone who presses anything at all should usually win, and nobody
    /// quickly loses.
    #[test]
    fn the_first_bout_is_kind_to_beginners() {
        for first in [0u16, 2, 4] {
            let mut r = Rng(5);
            let (mut wins, mut same, mut turns) = (0, 0, 0);
            for n in 0..2000 {
                let mut b =
                    Battle::new(&DELUXE, Foe::Keeper(FERNWAY), vec![Kin::new(first, 5)], vec![Kin::new(116, 4)]);
                while b.over.is_none() {
                    turns += 1;
                    let i = if n % 2 == 0 { r.below(2) as usize } else { 0 };
                    b.turn(if b.affordable(0, i) { Action::Move(i) } else { Action::Brace }, &mut r);
                    b.steps.clear();
                }
                let won = (b.over == Some(Outcome::Won)) as i32;
                if n % 2 == 0 {
                    wins += won
                } else {
                    same += won
                }
            }
            eprintln!(
                "{}: any move {}%, only the first {}%, {} turns",
                SPECIES[first as usize].name,
                wins / 10,
                same / 10,
                turns as f32 / 2000.0
            );
            assert!(wins >= 750 && same >= 500, "{}: {wins} {same}", SPECIES[first as usize].name);
        }
    }
}
