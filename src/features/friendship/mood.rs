//! What is on a kin's mind, in words and in a bubble.
use crate::battle::Outcome;
use crate::data::{Status, Ty};
use crate::engine::gfx::{Canvas, Rgb, CREAM, INK, RES};
use crate::game::Game;
use crate::kin::Kin;
use crate::world::maps::Biome;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    /// Hurt or unwell.
    Low,
    /// The battle before this was won.
    Proud,
    /// At home in this sort of place.
    Home,
    /// It would rather be elsewhere.
    Uneasy,
    /// Fond of the player, and showing it.
    Fond,
    /// As its temper has it.
    Itself,
}

pub fn of(g: &Game, kin: &Kin) -> Mood {
    if !kin.alive() || kin.hp * 3 < kin.max_hp() || kin.status != Status::Fine {
        return Mood::Low;
    }
    if matches!(g.friends.last, Some(Outcome::Won | Outcome::Caught)) {
        return Mood::Proud;
    }
    let types = kin.species().types();
    let biome = g.this_map().biome;
    // Places are only news now and then, or nothing else would ever be said.
    let turn = g.village.day() + g.friends.talks;
    if turn % 3 != 0 {
        if likes(biome).iter().any(|ty| types.contains(ty)) {
            return Mood::Home;
        }
        if dislikes(biome).iter().any(|ty| types.contains(ty)) {
            return Mood::Uneasy;
        }
    }
    if super::hearts(kin) >= super::GIVES && turn % 2 == 0 {
        Mood::Fond
    } else {
        Mood::Itself
    }
}

fn likes(biome: Biome) -> &'static [Ty] {
    match biome {
        Biome::Meadow | Biome::Forest | Biome::Jungle | Biome::Orchard => &[Ty::Moss, Ty::Plain],
        Biome::Shore | Biome::Strand | Biome::River | Biome::Marsh | Biome::Deep => &[Ty::Tide],
        Biome::Cave | Biome::Buried => &[Ty::Stone, Ty::Gloom],
        Biome::Ash | Biome::Foundry => &[Ty::Ember],
        Biome::Fell | Biome::Desert => &[Ty::Gale, Ty::Stone],
        Biome::Flats => &[Ty::Spark, Ty::Gale],
        Biome::Night => &[Ty::Gloom, Ty::Glow],
        Biome::Star | Biome::Tower => &[Ty::Glow],
        Biome::Indoor | Biome::Snow => &[],
    }
}

fn dislikes(biome: Biome) -> &'static [Ty] {
    match biome {
        Biome::Shore | Biome::Strand | Biome::River | Biome::Marsh | Biome::Deep => &[Ty::Ember],
        Biome::Ash | Biome::Foundry => &[Ty::Tide, Ty::Moss],
        Biome::Snow => &[Ty::Moss, Ty::Ember],
        Biome::Cave | Biome::Buried => &[Ty::Gale],
        Biome::Flats => &[Ty::Tide],
        _ => &[],
    }
}

/// Said as a kin gains its first heart, its second and so on, after its name.
pub const GROWN: [&str; super::HEARTS as usize] = [
    "walks a little closer to you than it used to.",
    "looks round for you before it looks at anything else.",
    "has decided that you're its favourite.",
    "would follow your light anywhere.",
    "leans against your leg, and stays there. There's no warmer flame on Tarnholm.",
];

const HOME: [&str; 3] = [
    "breathes in deep. It could stay here all day.",
    "is showing you its favourite kind of place, very proudly.",
    "knows its way around here. It keeps getting ahead of you.",
];
const UNEASY: [&str; 2] = [
    "doesn't think much of this place, and stays close to your lantern.",
    "would like to know when you're leaving.",
];
const PROUD: [&str; 3] = [
    "is still doing a little victory dance.",
    "acts out the whole battle for you. It has added some bits.",
    "holds its head very high. Did you see? Did you SEE?",
];
const FOND: [&str; 4] = [
    "nudges your hand until you scratch its head.",
    "hums along with your lantern.",
    "has been carrying a pebble for you. It seems to be the best pebble.",
    "falls asleep on your boots for a moment. It pretends it didn't.",
];
/// In the order of `TEMPERS`.
const TEMPER: [[&str; 2]; 7] = [
    ["looks up at you, perfectly content.", "watches a moth go by, and wishes it well."],
    ["is ready for anything. It hopes that there will be some.", "stares down a bush, just in case."],
    ["has already gone round you twice.", "tries to race its own shadow. It's a close thing."],
    ["plants its feet and looks out over the road.", "leans into the wind as if it had a job to do."],
    ["won't go that way. Now it will. It was its own idea.", "sits down until you say please."],
    ["wants to know what's next. And after that?", "can't keep still, and sees no reason to."],
    ["jumps at a leaf, and then hides behind you.", "peeks out from behind your coat."],
];

/// What the lead kin has to say for itself.
pub fn words(g: &Game, mood: Mood) -> String {
    let kin = &g.party[0];
    let turn = (g.friends.talks as usize).wrapping_add(g.ticks as usize / 200);
    let line = match mood {
        Mood::Low => match kin.status {
            _ if !kin.alive() => "is worn right out. A hearth would do it good.",
            Status::Scorch => "blows on its burns, and looks at you hopefully.",
            Status::Chill => "is shivering. It tucks itself under your coat.",
            Status::Snooze => "is walking in its sleep, more or less in your direction.",
            Status::Daze => "is trying to follow both of you.",
            Status::Fine => "is tired, but won't admit it. Something sweet might help.",
        },
        Mood::Proud => PROUD[turn % PROUD.len()],
        Mood::Home => HOME[turn % HOME.len()],
        Mood::Uneasy => UNEASY[turn % UNEASY.len()],
        Mood::Fond => FOND[turn % FOND.len()],
        Mood::Itself => TEMPER[kin.temper as usize % TEMPER.len()][turn % 2],
    };
    format!("{} {line}", kin.name())
}

/// A small bubble with a sign in it, over the tile whose corner the canvas starts at.
pub fn bubble(c: &mut Canvas, mood: Mood, t: i32) {
    let (x, y) = (2 * RES, (-22 - (t / 20) % 2) * RES);
    c.rounded(x - 2, y - 2, 28, 26, 9, INK);
    c.rounded(x, y, 24, 22, 7, CREAM);
    for i in 0..4 {
        c.fine(x + 8 + i, y + 21 + i, 8 - i * 2, 2, CREAM);
    }
    let mut draw = |rows: &[&str], colour: Rgb| {
        for (j, row) in rows.iter().enumerate() {
            for (i, dot) in row.bytes().enumerate().filter(|(_, dot)| *dot == b'#') {
                let _ = dot;
                c.fine(x + 5 + i as i32 * 2, y + 4 + j as i32 * 2, 2, 2, colour);
            }
        }
    };
    match mood {
        Mood::Fond => super::heart(c, x + 5, y + 4, true),
        // A drop, a star, a note, dots and a sun.
        Mood::Low => draw(&["...#...", "..###..", "..###..", ".#####.", ".#####.", ".#####.", "..###.."], 0x5a8fd8),
        Mood::Proud => draw(&["...#...", "...#...", "#######", ".#####.", "..###..", ".##.##.", ".#...#."], 0xe0a030),
        Mood::Itself => draw(&["..####.", "..#..#.", "..#..#.", "..#..#.", ".##.##.", "###.###", ".#...#."], 0x6a5aa8),
        Mood::Uneasy => draw(&[".......", ".......", ".......", "#..#..#", "#..#..#", ".......", "......."], 0x6a6080),
        Mood::Home => draw(&["#..#..#", "..###..", ".#####.", "#######", ".#####.", "..###..", "#..#..#"], 0x4f9a58),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::TEMPERS;
    use crate::engine::gfx::has_glyph;

    #[test]
    fn every_line_can_be_printed_and_every_temper_has_some() {
        assert_eq!(TEMPER.len(), TEMPERS.len());
        let all = TEMPER.iter().flatten().chain(&GROWN).chain(&HOME).chain(&UNEASY).chain(&PROUD).chain(&FOND);
        for line in all {
            assert!(line.chars().all(has_glyph) && line.ends_with(['.', '?']), "{line}");
        }
    }
}
