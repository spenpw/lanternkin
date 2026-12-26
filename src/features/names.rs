//! Lantern names: a kin's own name, painted on its lantern when you befriend it or later from its page.
//! The name is kept beside the species, so evolving, moving to the lodge and saving never touch it.
use crate::battle::Kin;
use crate::engine::audio::Sfx;
use crate::engine::gfx::*;
use crate::game::{Game, Pad};
use crate::kin;
use crate::world::maps::{DOWN, LEFT, RIGHT, UP};
use std::collections::HashSet;
use std::sync::Mutex;

/// Letters in a name, and how wide it may be drawn: no wider than the longest species name, so it fits wherever those
/// do.
pub const MAX: usize = 12;
pub const MAX_W: i32 = 84;
const SHEETS: [[&str; 3]; 3] = [
    ["ABCDEFGHIJ", "KLMNOPQRST", "UVWXYZ'-.!"],
    ["abcdefghij", "klmnopqrst", "uvwxyz'-.!"],
    ["1234567890", "&?,:;+*/()", "'-.!%=~\"<>"],
];

const COLS: usize = 10;

fn allowed(c: char) -> bool {
    c == ' ' || SHEETS.iter().flatten().any(|r| r.contains(c))
}

fn fits(s: &str) -> bool {
    s.chars().count() <= MAX && text_w(s) <= MAX_W
}

/// A name as it may be kept and saved, or nothing. Every name goes through here, typed or loaded.
pub fn clean(s: &str) -> Option<&'static str> {
    let mut out = String::new();
    for c in s.trim().chars().filter(|c| allowed(*c)) {
        out.push(c);
        if !fits(&out) {
            out.pop();
            break;
        }
    }
    let s = out.trim();
    if s.is_empty() {
        None
    } else {
        Some(keep(s))
    }
}

/// Each different name is stored once for as long as the game runs, so a kin can be copied and named freely.
fn keep(s: &str) -> &'static str {
    static POOL: Mutex<Option<HashSet<&'static str>>> = Mutex::new(None);
    let mut p = POOL.lock().unwrap_or_else(|e| e.into_inner());
    let p = p.get_or_insert_with(HashSet::new);
    if let Some(k) = p.get(s) {
        return k;
    }
    let k: &'static str = Box::leak(s.to_string().into_boxed_str());
    p.insert(k);
    k
}

/// One line for each named kin: 0 for the party or 1 for the lodge, its place there, and the name.
pub fn to_save(party: &[Kin], lodge: &[Kin]) -> String {
    let mut s = String::new();
    for (side, list) in [party, lodge].into_iter().enumerate() {
        for (i, n) in list.iter().enumerate().filter_map(|(i, k)| Some((i, k.nick?))) {
            s += &format!("called {side} {i} {n}\n");
        }
    }
    s
}

/// Applies those lines once every kin has been read. A line that makes no sense is skipped.
pub fn load(s: &str, party: &mut [Kin], lodge: &mut [Kin]) {
    for l in s.lines().filter_map(|l| l.strip_prefix("called ")) {
        let mut f = l.splitn(3, ' ');
        let (Some(side), Some(Ok(i)), Some(n)) = (f.next(), f.next().map(str::parse::<usize>), f.next()) else {
            continue;
        };
        let k = match side {
            "0" => party.get_mut(i),
            "1" => lodge.get_mut(i),
            _ => None,
        };
        if let Some(k) = k {
            k.nick = clean(n);
        }
    }
}

/// Which kin: whether it rests in the lodge, and its place there or in the party.
pub type Who = (bool, usize);
impl Game {
    /// What the cursor on the name screen is on, if that is open. For tests.
    pub fn naming_at(&self) -> Option<String> {
        self.name_screen().map(Naming::at)
    }
    pub(crate) fn whose(&self, w: Who) -> Option<&Kin> {
        if w.0 {
            self.lodge.get(w.1)
        } else {
            self.party.get(w.1)
        }
    }
    pub(crate) fn whose_mut(&mut self, w: Who) -> Option<&mut Kin> {
        if w.0 {
            self.lodge.get_mut(w.1)
        } else {
            self.party.get_mut(w.1)
        }
    }

    /// One frame of the name screen. True once it is finished.
    pub(crate) fn naming(&mut self, n: &mut Naming, pad: &Pad) -> bool {
        match n.tick(pad) {
            Did::Nothing => return false,
            Did::Sound(s) => {
                self.synth.sfx(s);
                return false;
            }
            Did::Done => {}
        }
        let new = clean(&n.text);
        let Some(k) = self.whose_mut(n.who) else { return true };
        if k.nick != new {
            k.nick = new;
            let s = match new {
                Some(n) => format!("{n} it is!"),
                None => format!("Just {}, then.", k.species().name),
            };
            self.toast = (110, s);
            self.synth.sfx(Sfx::Catch);
            self.autosave();
        }
        true
    }
}

pub struct Naming {
    pub who: Who,
    text: String,
    row: usize,
    col: usize,
    sheet: usize,
    auto: bool,
    flame: bool,
    /// Set when the player asks to read this kin's flame; the menu answers and clears it.
    pub look: bool,
}

enum Did {
    Nothing,
    Sound(Sfx),
    Done,
}

const KEYS: [&str; 5] = ["", "Space", "Rub out", "Its flame", "Done"];
/// First column and width of each wide key, in letters.
const WIDE: [(usize, usize); 5] = [(0, 2), (2, 2), (4, 2), (6, 2), (8, 2)];

impl Naming {
    /// For a new friend the cursor waits on Done, so a single press moves on. For a kin with a history it waits on the
    /// letters.
    pub fn new(who: Who, kin: &Kin, fresh: bool, flame: bool) -> Self {
        let text = kin.nick.unwrap_or("").to_string();
        Naming {
            who,
            sheet: !text.is_empty() as usize,
            auto: true,
            flame,
            look: false,
            text,
            row: if fresh { 3 } else { 0 },
            col: if fresh { 8 } else { 0 },
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// What the cursor is on, for tests: a letter, or the name of a wide key.
    pub fn at(&self) -> String {
        if self.row == 3 {
            KEYS[self.key()].into()
        } else {
            self.letter().to_string()
        }
    }

    fn key(&self) -> usize {
        match WIDE.iter().position(|k| (k.0..k.0 + k.1).contains(&self.col)) {
            Some(3) if !self.flame => 4,
            k => k.unwrap_or(4),
        }
    }

    fn letter(&self) -> char {
        SHEETS[self.sheet][self.row].as_bytes()[self.col] as char
    }

    fn step(&mut self, d: u8) {
        match d {
            UP => self.row = (self.row + 3) % 4,
            DOWN => self.row = (self.row + 1) % 4,
            _ if self.row == 3 => {
                let on = |k: usize| (k + if d == RIGHT { 1 } else { 4 }) % 5;
                let k = on(self.key());
                self.col = WIDE[if k == 3 && !self.flame { on(k) } else { k }].0;
            }
            _ => self.col = (self.col + if d == RIGHT { 1 } else { COLS - 1 }) % COLS,
        }
    }

    fn tick(&mut self, pad: &Pad) -> Did {
        // One way at a time, so a joystick between two directions doesn't skip a letter.
        if let Some(d) = [(Pad::LEFT, LEFT), (Pad::RIGHT, RIGHT), (Pad::UP, UP), (Pad::DOWN, DOWN)]
            .iter()
            .find(|b| pad.hit(b.0))
        {
            self.step(d.1);
            return Did::Sound(Sfx::Blip);
        }
        if pad.hit(Pad::START) {
            return Did::Done;
        }
        if pad.hit(Pad::B) {
            return if self.text.is_empty() { Did::Done } else { self.rub() };
        }
        if !pad.hit(Pad::A) {
            return Did::Nothing;
        }
        match (self.row, self.key()) {
            (3, 0) => {
                self.sheet = (self.sheet + 1) % 3;
                self.auto = false;
                Did::Sound(Sfx::Ok)
            }
            (3, 1) => self.write(' '),
            (3, 2) => {
                if self.text.is_empty() {
                    Did::Sound(Sfx::Bump)
                } else {
                    self.rub()
                }
            }
            (3, 3) => {
                self.look = true;
                Did::Nothing
            }
            (3, _) => Did::Done,
            _ => self.write(self.letter()),
        }
    }

    fn write(&mut self, c: char) -> Did {
        let new = format!("{}{c}", self.text);
        if !fits(&new) || (c == ' ' && (self.text.is_empty() || self.text.ends_with(' '))) {
            return Did::Sound(Sfx::Bump);
        }
        self.text = new;
        // A capital to start each word, then small letters, unless the player has chosen for themselves.
        if self.auto {
            self.sheet = (c != ' ') as usize;
        }
        Did::Sound(Sfx::Ok)
    }

    fn rub(&mut self) -> Did {
        self.text.pop();
        if self.text.is_empty() {
            self.auto = true;
        }
        if self.auto {
            self.sheet = !(self.text.is_empty() || self.text.ends_with(' ')) as usize;
        }
        Did::Sound(Sfx::Back)
    }

    pub fn draw(&self, c: &mut Canvas, k: &Kin, t: u64) {
        c.clear(0x352c63);
        for i in 0..15 {
            c.rect(0, i * 16, W, 8, 0x3a3069);
        }
        c.text(12, 8, "Paint a name on its lantern", AMBER);
        c.text_right(
            308,
            8,
            &format!("{}/{MAX}", self.text.chars().count()),
            if fits(&format!("{}i", self.text)) { DIM } else { AMBER },
        );
        c.ellipse(48, 90, 24, 5, INK, 0.4);
        c.blit(&kin::art::finish(k.kind as usize, 64, k.gild), 16, 27 - (t / 28 % 2) as i32, false);
        c.text_center(48, 98, &format!("{}  Lv{}", k.species().name, k.level), CREAM);
        lantern(c, 204, 63, t);
        if self.text.is_empty() {
            c.text_flat(204, 58, k.species().name, 0xc08a50);
            c.text_flat(204, 72, "(no name yet)", 0xc89a62);
        } else {
            c.text_big(204, 53, &self.text, 2, 0xf08a4a);
        }
        if (t / 18).is_multiple_of(2) && !self.text.is_empty() && self.text.chars().count() < MAX {
            let w = text_w(&self.text) * RES;
            c.rounded(204 * RES + w + 4, 70 * RES, 14, 5, 2, 0x7a2f3a);
        }

        c.panel(8, 112, 304, 104);
        for r in 0..3 {
            for (i, ch) in SHEETS[self.sheet][r].chars().enumerate() {
                let (x, y) = (15 + i as i32 * 29, 119 + r as i32 * 21);
                let on = (self.row, self.col) == (r, i);
                if on {
                    c.select(x + 1, y, 27, 19);
                } else {
                    c.rounded(x * RES + 4, y * RES + 2, 50, 34, 6, 0x352c63);
                }
                c.text_center(x + 15, y + 5, &ch.to_string(), if on { AMBER } else { CREAM });
            }
        }
        for (i, (from, wide)) in WIDE.iter().enumerate() {
            if i == 3 && !self.flame {
                continue;
            }
            // Without a flame to read, Done takes that room as well.
            let (from, wide) = if i == 4 && !self.flame { (6, 4) } else { (*from, *wide) };
            let (x, w, y) = (15 + from as i32 * 29, wide as i32 * 29, 188);
            let on = self.row == 3 && self.key() == i;
            if on {
                c.select(x + 1, y, w - 2, 20);
            } else {
                c.rounded(x * RES + 4, y * RES + 2, w * RES - 8, 36, 6, 0x4a3f7c);
            }
            let s = if i == 0 { ["abc", "123", "ABC"][self.sheet] } else { KEYS[i] };
            c.text_center(x + w / 2, y + 6, s, if on { AMBER } else { CREAM });
        }
        c.text(
            12,
            224,
            if self.text.is_empty() {
                "A: choose   B or Start: leave it as it is"
            } else {
                "A: choose   B: rub out   Start: done"
            },
            DIM,
        );
    }
}

/// A wide paper lantern with room for a name, centred on (cx, cy).
pub fn lantern(c: &mut Canvas, cx: i32, cy: i32, t: u64) {
    let glow = 0.13 + 0.03 * (t as f32 * 0.07).sin();
    for r in [0, 8] {
        c.ellipse(cx, cy, 104 + r, 42 + r / 2, 0xffd070, glow);
    }
    let (x, y) = (cx * RES, cy * RES);
    c.fine(x - 2, y - 82, 4, 18, INK);
    for (w, top) in [(74, -68), (74, 56)] {
        c.rounded(x - w - 3, y + top - 3, w * 2 + 6, 18, 6, INK);
        c.rounded(x - w, y + top, w * 2, 12, 4, 0x8a4a34);
        c.fine(x - w + 6, y + top + 2, w * 2 - 12, 2, 0xc0764a);
    }
    for (g, col) in [(0, INK), (3, 0xe88a4a), (9, 0xffc860), (17, 0xffe9b0)] {
        c.rounded(x - 190 + g, y - 56 + g, 380 - g * 2, 112 - g * 2, 34 - g / 2, col);
    }
    for i in -2..=2i32 {
        let yy = y + i * 19;
        c.fine(x - 184, yy, 368, 1, 0xf0c078);
    }
    c.fine(x - 1, y + 71, 3, 16, 0xc8453c);
    c.ellipse(cx, cy + 45, 2, 3, 0xe8584f, 1.0);
}
