//! Treasure maps. Winning battles and landing fish turns up torn pieces of old maps. Three pieces make a map, the map
//! has a cross on it, and under the cross there is a chest. One map at a time: the next piece only turns up after.
use super::Feature;
use crate::battle::Outcome;
use crate::data::{BRIGHT, CLOVER, EMBERSEED, FERNHEART, HONEY, LOCKET, PRISM, RIBBON};
use crate::engine::audio::Sfx;
use crate::engine::gfx::*;
use crate::engine::rng::Rng;
use crate::features::Page;
use crate::game::{Event, Game};
use crate::world::maps::{solid, Biome, FARWICK, FROGWALK, F_START, MAPS};
use crate::world::tiles::{hash, T};

pub static FEATURE: Feature = Feature {
    pages: &[Page {
        title: "Treasure map",
        open: |g| g.treasure.trail.pieces > 0 || g.treasure.dug > 0,
        draw: draw_page,
        keys: |_, _| {},
    }],
    save: |g| {
        let t = &g.treasure;
        if (t.dug, t.trail) == (0, Trail::default()) {
            return String::new();
        }
        let cross = t.cross.map_or(String::new(), |(m, x, y)| format!(" {m} {x} {y}"));
        format!("treasure {} {} {}{cross}\n", t.dug, t.trail.luck, t.trail.pieces)
    },
    load: |g, key, numbers| {
        if let ("treasure", [dug, luck, pieces, cross @ ..]) = (key, numbers) {
            g.treasure = Treasure {
                dug: (*dug).clamp(0, 9999),
                trail: Trail { luck: (*luck).clamp(0, 99), pieces: (*pieces).clamp(0, PIECES) },
                cross: if let [m, x, y, ..] = *cross { Some((m.max(0) as usize, x, y)) } else { None },
                news: false,
            };
        }
    },
    forget: |g| g.treasure = Treasure::default(),
    // The land may have changed since the cross was drawn. Then it goes somewhere else.
    loaded: |g| {
        if g.treasure.cross.is_some_and(|(m, x, y)| !g.buries(m).contains(&(x, y))) {
            g.treasure.cross = None;
        }
        g.mark_cross();
    },
    ended: |g, battle| {
        if battle.over == Some(Outcome::Won) {
            g.treasure_luck();
        }
        false
    },
    frame: |g, _| {
        if g.treasure.news && g.idle() {
            g.treasure_news();
        }
    },
    // In front of the player, or right under their feet.
    poke: |g, x, y| g.dig(x, y) || g.dig(g.x, g.y),
    floor: draw_cross,
    ..Feature::PLAIN
};

/// How many pieces a map is torn into.
const PIECES: i32 = 3;
/// Wins and catches from one piece to the next: at least so many, and up to so many more.
const LUCK: i32 = 7;
const MORE_LUCK: u32 = 6;

/// A place: map, x and y.
type Spot = (usize, i32, i32);

#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Trail {
    /// Wins and catches since the last piece.
    luck: i32,
    pieces: i32,
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Treasure {
    /// Chests dug up so far.
    dug: i32,
    trail: Trail,
    /// Where the finished map says to dig.
    cross: Option<Spot>,
    /// A piece has just turned up, and nobody has said so yet. Not saved: the piece itself is.
    news: bool,
}

impl Treasure {
    /// How many chests have been dug up.
    pub fn dug(&self) -> i32 {
        self.dug
    }

    pub fn cross(&self) -> Option<Spot> {
        self.cross
    }
}

/// Open country that anyone can walk back to: no trials or lairs, which have rules of their own, and no Candlewood,
/// which charges at the gate. Those are the maps from the Frogwalk on, except for Farwick.
fn wide_open(m: usize) -> bool {
    let map = &MAPS[m];
    (m < FROGWALK || m == FARWICK) && !map.dark && !matches!(map.biome, Biome::Indoor | Biome::Cave | Biome::Tower)
}

impl Game {
    /// A number that belongs to this save and this piece or chest, and never changes.
    fn treasure_number(&self, salt: i32) -> u32 {
        hash(self.village.seed() + salt, self.treasure.dug * PIECES + self.treasure.trail.pieces)
    }

    /// Something went well: a battle was won or a fish landed. Every so often there is a piece of a map in it.
    pub(crate) fn treasure_luck(&mut self) {
        if !self.flags[F_START] {
            return;
        }
        if self.treasure.trail.pieces == PIECES {
            // Somebody who had been nowhere yet may have been somewhere since.
            return self.mark_cross();
        }
        self.treasure.trail.luck += 1;
        if self.treasure.trail.luck < LUCK + (self.treasure_number(1) % MORE_LUCK) as i32 {
            return;
        }
        self.treasure.trail.luck = 0;
        self.treasure.trail.pieces += 1;
        self.treasure.news = true;
        self.mark_cross();
    }

    /// The map is whole, so it shows a place. It is chosen once and then kept.
    fn mark_cross(&mut self) {
        if self.treasure.trail.pieces < PIECES || self.treasure.cross.is_some() {
            return;
        }
        let mut places: Vec<(usize, Vec<(i32, i32)>)> = (0..MAPS.len())
            .filter(|m| self.been[*m] && wide_open(*m))
            .map(|m| (m, self.buries(m)))
            .filter(|(_, spots)| !spots.is_empty())
            .collect();
        if places.is_empty() {
            return;
        }
        let mut rng = Rng(self.treasure_number(2) as u64 * 2 + 1);
        for _ in 0..4 {
            rng.next();
        }
        let (map, spots) = places.swap_remove(rng.below(places.len() as u32) as usize);
        let (x, y) = spots[rng.below(spots.len() as u32) as usize];
        self.treasure.cross = Some((map, x, y));
    }

    /// Soft ground on this map that can be walked to from any way in that the player knows of.
    fn buries(&self, map: usize) -> Vec<(i32, i32)> {
        if map >= MAPS.len() || !wide_open(map) {
            return vec![];
        }
        let mut spots = self.common_ground(map);
        spots.retain(|(x, y)| ".,s".contains(self.tile(map, *x, *y)) && self.here(map, *x, *y).is_none());
        spots
    }

    fn treasure_news(&mut self) {
        self.treasure.news = false;
        self.synth.sfx(Sfx::Level);
        let pieces = self.treasure.trail.pieces;
        self.say(match (pieces, self.treasure.dug) {
            (1, 0) => {
                "Something is stuck to your boot. It's a torn piece of an old map!\nTwo more like it, and you could \
                follow it. It's in the back of your journal."
            }
            (1, _) => "A torn piece of an old map! This one is from a different map.",
            (2, _) => "Another torn piece, and it fits the first. Only a corner is missing now.",
            _ => "The last piece! The map is whole, and there's a cross on it.",
        });
        if let Some((map, ..)) = self.treasure.cross {
            self.say(&format!(
                "That looks like {}. Find it in the back of your journal, then stand by the cross and press A.",
                MAPS[map].name
            ));
        }
        self.autosave();
    }

    /// A was pressed at this spot. True if the chest was under it.
    fn dig(&mut self, x: i32, y: i32) -> bool {
        if self.treasure.cross != Some((self.map, x, y)) {
            return false;
        }
        let number = self.treasure_number(3);
        self.treasure.dug += 1;
        (self.treasure.trail, self.treasure.cross) = Default::default();
        self.synth.sfx(Sfx::Catch);
        self.say("You dig... and dig... and there's a thump. It's an old chest!");
        self.events.push_back(Event::Pay(250 + 50 * self.treasure.dug.min(15)));
        let pick = |things: &[usize]| things[number as usize % things.len()];
        self.events.push_back(match self.treasure.dug % 4 {
            1 => Event::Charm(pick(&[CLOVER as usize, RIBBON as usize, LOCKET as usize, PRISM as usize]) as u8),
            2 => Event::Give(pick(&[EMBERSEED, BRIGHT, HONEY]), 3),
            3 => Event::Give(FERNHEART + number as usize % HEARTSTONES, 1),
            _ => Event::Give(pick(&[BRIGHT, HONEY, EMBERSEED]), 5),
        });
        self.autosave();
        true
    }
}

/// Heartstones follow one another in the bag, from the Fern Heart on.
const HEARTSTONES: usize = 8;

/// A cross scratched into the ground, which gives the spot away to anyone who comes close.
fn draw_cross(g: &Game, c: &mut Canvas, _: i32) {
    let Some((map, x, y)) = g.treasure.cross else { return };
    if map != g.map || (g.x - x).abs() + (g.y - y).abs() > 4 {
        return;
    }
    let (x, y) = (x * T + 8, y * T + 9);
    c.ellipse(x, y, 7, 5, 0x5a3f2c, 0.45);
    c.ellipse(x, y - 1, 5, 3, 0x8a6444, 0.6);
    for i in -3..=3 {
        c.rect(x + i, y + i * 2 / 3 - 1, 2, 2, 0x3a2620);
        c.rect(x + i, y - i * 2 / 3 - 1, 2, 2, 0x3a2620);
    }
}

// ---------------------------------------------------------------- the page
const PAPER: Rgb = 0xe8d0a0;
const LINE: Rgb = 0x6a4a34;
/// The sheet on the page, and how much land it shows, in tiles of this many units.
const SHEET: (i32, i32, i32, i32) = (34, 28, 252, 156);
const TILE: i32 = 12;
const ACROSS: i32 = 21;
const DOWN: i32 = 13;

fn draw_page(g: &Game, c: &mut Canvas, t: i32) {
    let (left, top, w, h) = SHEET;
    let trail = g.treasure.trail;
    let words = if let Some((map, x, y)) = g.treasure.cross {
        c.rect(left - 3, top - 3, w + 6, h + 6, INK);
        c.rect(left - 2, top - 2, w + 4, h + 4, PAPER);
        draw_land(g, c, (map, x, y), t);
        format!("{}. Stand by the cross and press A.", MAPS[map].name)
    } else {
        for piece in 0..PIECES {
            draw_piece(c, piece, piece < trail.pieces);
        }
        match trail.pieces {
            0 => "Another map is out there. Win battles, or go fishing.".into(),
            n => format!("{n} of {PIECES} pieces. They turn up in battles won and fish landed."),
        }
    };
    c.text_center(W / 2, 194, &words, CREAM);
    c.text_center(W / 2, 208, &format!("Chests dug up: {}", g.treasure.dug), AMBER);
}

/// One strip of the torn sheet, or the gap where it belongs.
fn draw_piece(c: &mut Canvas, piece: i32, found: bool) {
    let (left, top, w, h) = SHEET;
    let wide = w / PIECES;
    for y in 0..h {
        // Neighbours share the same ragged edge.
        let tear = |edge: i32| {
            if edge == 0 || edge == PIECES {
                0
            } else {
                (hash(edge, y / 5) % 9) as i32 - 4
            }
        };
        let (from, to) = (left + piece * wide + tear(piece) + 1, left + (piece + 1) * wide + tear(piece + 1) - 1);
        let edge = y == 0 || y == h - 1;
        if found {
            c.rect(from, top + y, to - from, 1, if edge { LINE } else { PAPER });
        }
        if found || y % 6 < 3 {
            let colour = if found { LINE } else { 0x6a5f90 };
            c.rect(from, top + y, 1, 1, colour);
            c.rect(to - 1, top + y, 1, 1, colour);
        }
    }
    if !found {
        return c.text_center(left + piece * wide + wide / 2, top + h / 2 - 4, "?", 0x6a5f90);
    }
    // A coastline and a dotted trail run on from one piece to the next.
    for x in piece * wide + 6..(piece + 1) * wide - 6 {
        let wave = |k: f32, high: f32| ((x as f32 * k).sin() * high + (x as f32 * k * 2.7).sin() * high * 0.4) as i32;
        c.rect(left + x, top + 46 + wave(0.05, 16.0), 1, 2, LINE);
        if x % 10 < 5 {
            c.rect(left + x, top + 108 + wave(0.035, 18.0), 1, 2, 0xb05040);
        }
    }
}

/// The land around the cross, drawn the way a map maker would: colours for ground, and the cross never quite central.
fn draw_land(g: &Game, c: &mut Canvas, (map, x, y): Spot, t: i32) {
    let (left, top, ..) = SHEET;
    let (w, h) = (MAPS[map].w(), MAPS[map].h());
    let aside = |salt: i32, room: i32| (hash(x + salt, y) % (room as u32 / 2)) as i32 - room / 4;
    let window = |at: i32, shown: i32, all: i32, salt: i32| {
        if all <= shown {
            (all - shown) / 2
        } else {
            (at - shown / 2 + aside(salt, shown)).clamp(0, all - shown)
        }
    };
    let (x0, y0) = (window(x, ACROSS, w, 1), window(y, DOWN, h, 2));
    for j in 0..DOWN {
        for i in 0..ACROSS {
            let (mx, my) = (x0 + i, y0 + j);
            if (0..w).contains(&mx) && (0..h).contains(&my) {
                draw_tile(g, c, (map, mx, my), (left + i * TILE, top + j * TILE));
            }
        }
    }
    let (cx, cy) = (left + (x - x0) * TILE + TILE / 2, top + (y - y0) * TILE + TILE / 2);
    let red = if t / 24 % 2 == 0 { 0xd83a30 } else { 0xf05a40 };
    for (grow, colour) in [(1, PAPER), (0, red)] {
        for i in -5..=5 {
            c.rect(cx + i - 1 - grow, cy + i - 1 - grow, 3 + grow * 2, 3 + grow * 2, colour);
        }
        for i in -5..=5 {
            c.rect(cx + i - 1 - grow, cy - i - 1 - grow, 3 + grow * 2, 3 + grow * 2, colour);
        }
    }
}

fn draw_tile(g: &Game, c: &mut Canvas, (map, mx, my): Spot, (x, y): (i32, i32)) {
    let letter = g.tile(map, mx, my);
    // Painted thinly on the old paper.
    let tint = |colour: Rgb, k: f32| mix(PAPER, colour, k);
    let ground = match letter {
        ':' | '=' => tint(0xb88850, 0.7),
        's' | 'n' => tint(0xf0dc9c, 0.6),
        '~' | '*' => tint(0x5a98b8, 0.7),
        '#' | 'V' | '%' => tint(0x8a7a70, 0.7),
        'R' | 'W' | 'w' | 'D' => tint(0xb05848, 0.75),
        '"' | 'u' => tint(0x6a9a50, 0.65),
        ' ' => PAPER,
        letter if solid(letter) => tint(0x5a8848, 0.7),
        _ => tint(0xa0b870, 0.5),
    };
    c.rect(x, y, TILE, TILE, ground);
    let ink = |c: &mut Canvas, dx: i32, dy: i32, w: i32, h: i32| c.rect(x + dx, y + dy, w, h, LINE);
    match letter {
        'T' => {
            c.ellipse(x + 6, y + 5, 4, 4, tint(0x3f6a38, 0.85), 1.0);
            ink(c, 5, 8, 2, 3);
        }
        '~' if hash(mx, my).is_multiple_of(3) => {
            c.rect(x + 2, y + 5, 3, 1, 0xd8ecf0);
            c.rect(x + 5, y + 6, 3, 1, 0xd8ecf0);
        }
        '"' => {
            ink(c, 3, 5, 1, 3);
            ink(c, 6, 4, 1, 4);
            ink(c, 9, 5, 1, 3);
        }
        '*' => {
            ink(c, 3, 6, 6, 3);
            ink(c, 5, 4, 3, 2);
        }
        'D' => ink(c, 3, 3, 6, 9),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kin::Kin;
    use crate::world::maps::{FERN, F_BEACON, WICK};

    /// Somebody who has been to these places and has just completed a map.
    fn whole_map(seed: u64, been: &[usize]) -> Game {
        let mut g = Game::new(seed, None);
        g.party = vec![Kin::new(10, 12)];
        g.flags[F_START] = true;
        been.iter().for_each(|m| g.been[*m] = true);
        for _ in 0..(LUCK + MORE_LUCK as i32) * PIECES {
            g.treasure_luck();
        }
        assert!(g.treasure.cross.is_some(), "nowhere to dig");
        g
    }

    #[test]
    fn three_pieces_make_a_map_and_the_cross_stays_put() {
        let g = whole_map(5, &[WICK, FERN]);
        assert_eq!(g.treasure.trail.pieces, PIECES);
        let h = Game::new(9, Some(&g.to_save()));
        assert_eq!((h.treasure.cross, h.treasure.trail), (g.treasure.cross, g.treasure.trail));
        // Nonsense in a save draws the cross somewhere else instead.
        let save = g
            .to_save()
            .lines()
            .filter(|l| !l.starts_with("treasure"))
            .map(|l| format!("{l}\n"))
            .collect::<String>();
        for silly in ["treasure 2 0 3 999 1 1\n", "treasure 2 0 3 0 -5 400\n", "treasure 2 0 3\n"] {
            let h = Game::new(9, Some(&format!("{save}{silly}")));
            let (m, x, y) = h.treasure.cross.expect("a cross");
            assert!(h.buries(m).contains(&(x, y)), "{silly}");
        }
    }

    #[test]
    fn digging_pays_once_and_only_at_the_cross() {
        let mut g = whole_map(6, &[WICK, FERN]);
        let (m, x, y) = g.treasure.cross.expect("a cross");
        g.map = m;
        assert!(!g.dig(x + 1, y));
        assert!(g.dig(x, y) && !g.dig(x, y));
        assert_eq!((g.treasure.dug, g.treasure.trail, g.treasure.cross), (1, Trail::default(), None));
        // Saved before the words are read, and nothing is lost.
        let h = Game::new(9, Some(&g.to_save()));
        assert_eq!((h.coins, h.treasure.dug), (g.coins + 300, 1));
        assert_eq!(h.charms.iter().sum::<i32>(), 1);
    }

    #[test]
    fn open_country_has_places_to_dig() {
        let mut g = Game::new(1, None);
        g.been.fill(true);
        g.flags[F_START] = true;
        (F_BEACON..F_BEACON + 3).for_each(|flag| g.flags[flag] = true);
        let places: Vec<_> =
            (0..MAPS.len()).filter(|m| wide_open(*m)).map(|m| (MAPS[m].name, g.buries(m).len())).collect();
        println!("{places:?}");
        assert!(places.iter().filter(|p| p.1 >= 8).count() >= 12, "{places:?}");
    }
}
