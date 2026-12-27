//! How kin feel. Every kin warms to the player as they travel, win and talk together, and the one that walks behind has
//! a mood of its own: turn round and press A to hear about it. It asks nothing of a battle: friends find small presents,
//! and that is all.
mod mood;

use super::Feature;
use crate::battle::{Battle, Outcome};
use crate::data::{DEW, HONEY, MATS};
use crate::engine::audio::Sfx;
use crate::engine::gfx::{Canvas, Rgb, INK, RES};
use crate::game::{Event, Game};
use crate::kin::Kin;
use crate::world::maps::F_START;
pub use mood::Mood;

pub static FEATURE: Feature = Feature {
    save,
    load,
    loaded,
    forget: |g| g.friends = Friends::default(),
    time: |g, steps| g.walk_together(steps),
    tick: |g| {
        let friends = &mut g.friends;
        friends.showing = friends.showing.and_then(|(mood, left)| Some((mood, left.checked_sub(1)?)));
        let busy = g.stride > 0 || g.dialog.is_some() || !g.menu.is_empty() || !g.events.is_empty();
        g.friends.still = if busy { 0 } else { g.friends.still.saturating_add(1) };
    },
    touch: |g, x, y| {
        if !g.follows((x, y)) {
            return false;
        }
        g.talk_to_friend();
        true
    },
    news: |g| {
        if g.friends.talks == 0 && g.friends.walked >= SHY && g.toast.0 == 0 && !g.party.is_empty() {
            g.toast = (200, format!("{} wants a word. Turn round, then A.", g.party[0].name()));
        }
    },
    ended: |g, battle| {
        g.after_battle(battle);
        false
    },
    paint,
    ..Feature::PLAIN
};

/// Warmth of a kin that has just joined, and the most there is.
pub use crate::kin::NEW_BOND as NEW;
pub const MOST: u8 = 250;
/// Hearts on a kin's page, each worth this much warmth.
pub const HEARTS: u8 = 5;
const HEART: u8 = MOST / HEARTS;
/// From this many hearts on, a kin brings the player things.
const GIVES: u8 = 3;

/// Steps for the kin in front to grow one warmer, and for the rest of the party.
const STEPS: i32 = 60;
const STEPS_BEHIND: i32 = 180;
/// Steps walked before a kin that was never talked to asks for a word.
const SHY: i32 = 150;
/// Standing still for this long shows a mood, for this long, and then again after a while.
const STILL: u32 = 420;
const SHOWN: u32 = 100;
const AGAIN: u32 = 900;

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Friends {
    /// Steps walked with the party. It only counts what comes next.
    walked: i32,
    /// Talks that warmed a kin, and the market day of the last one, counted from 1.
    talks: i32,
    day: i32,
    /// Warmth as it was read, for the party and the lodge, until there are kin to give it to.
    read: [Vec<i32>; 2],
    /// How the last battle went, until the next talk. Not saved.
    last: Option<Outcome>,
    /// The mood of a talk and the frames it still shows for, and frames spent standing still. Not saved.
    showing: Option<(Mood, u32)>,
    still: u32,
}

pub fn hearts(kin: &Kin) -> u8 {
    kin.bond / HEART
}

pub fn warm(kin: &mut Kin, by: u8) {
    kin.bond = kin.bond.saturating_add(by).min(MOST);
}

impl Game {
    /// The lead kin is to be seen on this tile, behind the player.
    fn follows(&self, spot: (i32, i32)) -> bool {
        let tail = (self.tail.0, self.tail.1);
        !self.party.is_empty()
            && self.flags[F_START]
            && spot == tail
            && tail != (self.x, self.y)
            && !super::hooks::alone(self)
            && self.tile(self.map, tail.0, tail.1) != '~'
    }

    fn walk_together(&mut self, steps: i32) {
        if self.party.is_empty() {
            return;
        }
        let before = self.friends.walked;
        let now = (before + steps).min(99_999_999);
        self.friends.walked = now;
        for (i, kin) in self.party.iter_mut().enumerate().filter(|(_, kin)| kin.alive()) {
            let each = if i == 0 { STEPS } else { STEPS_BEHIND };
            warm(kin, (now / each - before / each) as u8);
        }
    }

    fn after_battle(&mut self, battle: &Battle) {
        self.friends.last = battle.over;
        if matches!(battle.over, Some(Outcome::Won | Outcome::Caught)) {
            for (i, kin) in self.party.iter_mut().enumerate().filter(|(_, kin)| kin.alive()) {
                warm(kin, if battle.grew.get(i) == Some(&true) { 3 } else { 1 });
            }
        }
    }

    pub(crate) fn mood(&self) -> Mood {
        mood::of(self, &self.party[0])
    }

    fn talk_to_friend(&mut self) {
        let mood = self.mood();
        let words = mood::words(self, mood);
        self.friends.showing = Some((mood, SHOWN));
        self.synth.sfx(if mood == Mood::Low { Sfx::Puff } else { Sfx::Ting });
        self.say(&words);
        self.friends.last = None;
        // Once a day a talk does more than pass the time.
        let today = self.village.day() + 1;
        if self.friends.day == today {
            return;
        }
        self.friends.day = today;
        self.friends.talks = (self.friends.talks + 1).min(99_999);
        let before = hearts(&self.party[0]);
        warm(&mut self.party[0], 5);
        let (name, now) = (self.party[0].name(), hearts(&self.party[0]));
        if now > before {
            self.say(&format!("{name} {}", mood::GROWN[now as usize - 1]));
        }
        if now >= GIVES && mood != Mood::Low {
            self.bring_present(name);
        }
        self.autosave();
    }

    /// Something small, found along the way. What it is follows from the day.
    fn bring_present(&mut self, name: &str) {
        let day = self.friends.day as usize;
        self.say(&format!("{name} has found something for you!"));
        match day % 3 {
            0 => self.events.push_back(Event::Give(HONEY, 1)),
            1 => self.events.push_back(Event::Give(DEW, 1)),
            _ => {
                let mat = day / 3 % MATS.len();
                self.mats[mat] = (self.mats[mat] + 2).min(999);
                self.say(&format!("Two {}s, only slightly chewed.", MATS[mat].to_lowercase()));
            }
        }
    }
}

/// `friends`, and then the warmth of the party and of the lodge. Left out while nothing has happened yet.
fn save(g: &Game) -> String {
    let mut text = String::new();
    let f = &g.friends;
    if (f.walked, f.talks, f.day) != (0, 0, 0) {
        text += &format!("friends {} {} {}\n", f.walked, f.talks, f.day);
    }
    for (key, list) in [("warmth", &g.party), ("warmthlodge", &g.lodge)] {
        if list.iter().any(|kin| kin.bond != NEW) {
            text += key;
            list.iter().for_each(|kin| text += &format!(" {}", kin.bond));
            text.push('\n');
        }
    }
    text
}

fn load(g: &mut Game, key: &str, numbers: &[i32]) {
    let f = &mut g.friends;
    match key {
        "friends" if numbers.len() == 3 => {
            (f.walked, f.talks) = (numbers[0].clamp(0, 99_999_999), numbers[1].clamp(0, 99_999));
            f.day = numbers[2].clamp(0, 999_999);
        }
        "warmth" => f.read[0] = numbers.to_vec(),
        "warmthlodge" => f.read[1] = numbers.to_vec(),
        _ => {}
    }
}

fn loaded(g: &mut Game) {
    let read = std::mem::take(&mut g.friends.read);
    for (list, read) in [&mut g.party, &mut g.lodge].into_iter().zip(read) {
        for (kin, warmth) in list.iter_mut().zip(read) {
            kin.bond = warmth.clamp(0, MOST as i32) as u8;
        }
    }
}

/// The bubble over the kin that follows: while it talks, and now and then when nobody moves.
fn paint(g: &Game, c: &mut Canvas, t: i32) {
    let still = g.friends.still;
    let musing = still >= STILL && (still - STILL) % AGAIN < SHOWN;
    let (x, y, _) = g.tail;
    if !g.follows((x, y)) {
        return;
    }
    let spoken = g.friends.showing.map(|(mood, _)| mood);
    if let Some(mood) = spoken.or_else(|| musing.then(|| g.mood())) {
        // Right above it, or to the side where that would cover the player's face.
        let (aside, up) = if y == g.y + 1 { (17, 12) } else { (0, 0) };
        c.org = (c.org.0 + (x * 16 + aside) * RES, c.org.1 + (y * 16 + up) * RES);
        mood::bubble(c, mood, t);
    }
}

const FULL: Rgb = 0xf0607a;
const EMPTY: Rgb = 0x4a3f70;

/// A heart fourteen real pixels wide, from its corner in real pixels.
pub fn heart(c: &mut Canvas, x: i32, y: i32, full: bool) {
    const ROWS: [(i32, i32); 7] = [(1, 5), (0, 7), (0, 7), (0, 7), (1, 6), (2, 5), (3, 4)];
    let colour = if full { FULL } else { EMPTY };
    for (row, (from, to)) in ROWS.into_iter().enumerate() {
        let y = y + row as i32 * 2;
        c.fine(x + from * 2 - 2, y, (to - from) * 2 + 4, 2, INK);
    }
    for (row, (from, to)) in ROWS.into_iter().enumerate() {
        let y = y + row as i32 * 2;
        c.fine(x + from * 2, y, (to - from) * 2, 2, colour);
        if row == 0 {
            c.fine(x + 6, y, 2, 2, INK);
        }
    }
    if full {
        c.fine(x + 3, y + 3, 3, 3, 0xffd0d8);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warmth_grows_is_saved_and_never_overflows() {
        let mut g = Game::new(1, None);
        g.party = vec![Kin::new(10, 12), Kin::new(7, 14)];
        g.lodge = vec![Kin::new(18, 9)];
        g.flags[F_START] = true;
        assert!(!g.to_save().contains("warmth") && !g.to_save().contains("friends"), "an old save stays as it was");
        g.walk_together(STEPS_BEHIND);
        assert_eq!((g.party[0].bond, g.party[1].bond, g.lodge[0].bond), (NEW + 3, NEW + 1, NEW));
        g.lodge[0].bond = 99;
        let text = g.to_save();
        let h = Game::new(2, Some(&text));
        assert_eq!((h.to_save(), &h.party, &h.lodge), (text, &g.party, &g.lodge));
        for _ in 0..999 {
            g.walk_together(STEPS_BEHIND);
        }
        assert_eq!((g.party[0].bond, hearts(&g.party[0])), (MOST, HEARTS));
        let bad =
            format!("{}warmth -5 99999 7 7 7 7\nwarmthlodge\nfriends 1\n", Game::new(2, Some(&h.to_save())).to_save());
        let h = Game::new(3, Some(&bad));
        assert_eq!((h.party[0].bond, h.party[1].bond), (0, MOST));
    }
}
