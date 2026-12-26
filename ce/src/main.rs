//! Lanternkin on the TI-84 Plus CE. The rules come from the core; this walks the player about and draws it all.
#![no_std]
#![no_main]
extern crate alloc;
use lanternkin_core::int::i32;
use alloc::{boxed::Box, collections::VecDeque, format, rc::Rc, string::String, vec, vec::Vec};
use ferrisce::{gfx::{Gfx, Sprite}, keypad as key, os, time::{self, FrameClock}};
use lanternkin_core::{battle::*, book::Reader, data::*, font::wrap, save::Save, walk::{camera, solid, wild_tile, Walker, DOWN, LEFT}, Pad};

mod archive;
mod fight;
mod menu;
mod paint;
mod pics;
use paint::*;
use pics::Pic;

/// A place, read from its LKLAND file, which examples/ce_assets.rs writes. The big parts stay in the archive.
pub struct Area {
    w: i32, h: i32,
    /// The number of its first strip of picture.
    strip: usize,
    /// Which backdrop its battles have.
    back: usize,
    lvls: (u8, u8),
    wild: Vec<(u16, u32)>,
    talk: Vec<((i32, i32), &'static str)>,
    /// From where, to which area, and to where, facing which way.
    warps: Vec<((i32, i32), usize, (i32, i32), u8)>,
    keepers: Vec<((i32, i32), usize)>,
    /// Doors and roads to places that aren't on the calculator yet.
    shut: Vec<(i32, i32)>,
    /// Things lying about: where, which one, and what it is and how many.
    gifts: Vec<((i32, i32), u8, usize, i32)>,
    /// Hearths to rest by.
    fires: Vec<(i32, i32)>,
    palette: Vec<u16>,
    grid: &'static [u8],
    /// See `Picture::cover`.
    tops: &'static [u8],
}
fn spot(r: &mut Reader) -> (i32, i32) { (r.u8() as i32, r.u8() as i32) }
fn list<T>(r: &mut Reader, mut one: impl FnMut(&mut Reader) -> T) -> Vec<T> { (0..r.u8()).map(|_| one(r)).collect() }
impl Area {
    #[inline(never)]
    fn open(place: usize) -> Option<Rc<Self>> {
        let r = &mut Reader::new(archive::file(&format!("LKLAND{place}"))?);
        let (w, h) = spot(r);
        let (strip, back, lvls) = (r.u8() as usize, r.u8() as usize, (r.u8(), r.u8()));
        let wild = list(r, |r| (r.u16(), r.u8() as u32));
        let talk = list(r, |r| (spot(r), r.text()));
        let warps = list(r, |r| (spot(r), r.u8() as usize, spot(r), r.u8()));
        let keepers = list(r, |r| (spot(r), r.u8() as usize));
        let shut = list(r, spot);
        let gifts = list(r, |r| (spot(r), r.u8(), r.u8() as usize, r.u8() as i32));
        let fires = list(r, spot);
        let palette = list(r, |r| r.u16());
        let tiles = (w * h) as usize;
        if r.rest().len() < tiles * 3 { return None; }
        let (grid, tops) = r.rest().split_at(tiles);
        Some(Rc::new(Area { w, h, strip, back, lvls, wild, talk, warps, keepers, shut, gifts, fires, palette, grid, tops }))
    }
    fn blocked(&self, x: i32, y: i32) -> bool { x < 0 || y < 0 || x >= self.w || y >= self.h || solid(self.grid[(y * self.w + x) as usize] as char) }
}
include!("../gen/world.rs");

/// Rows in each strip; must match examples/ce_assets.rs.
const STRIP: usize = 96;
/// Bytes in a picture of the player: its size, then the dots.
const WHO: usize = 2 + 24 * 24;


/// The map's picture, read where it lies in the archive.
struct Picture { strips: Vec<&'static [u8]>, wide: usize, tops: &'static [u8] }
impl Picture {
    fn open(a: &Area) -> Option<Self> {
        let (wide, tall) = (a.w as usize * 16, a.h as usize * 16);
        let strips = (0..tall.div_ceil(STRIP)).map(|i| archive::file(&format!("LKMAP{}", a.strip + i)).filter(|s| s.len() == STRIP.min(tall - i * STRIP) * wide)).collect::<Option<_>>()?;
        Some(Picture { strips, wide, tops: a.tops })
    }
    /// Puts back the treetops and the like that hide someone 24 dots wide and high, whose tile is at (x, y) on the map.
    fn cover(&self, g: &mut Gfx, x: i32, y: i32, cx: i32, cy: i32) {
        let to = hidden(g);
        let (across, down) = (self.wide as i32 / 16, self.strips.iter().map(|s| s.len()).sum::<usize>() as i32 / self.wide as i32);
        let row = (y + 15) / 16;
        for (ty, half) in [(row - 1, 32), (row, 0)] {
            for tx in (x - 4).div_euclid(16)..=(x + 19).div_euclid(16) {
                if tx < 0 || ty < 0 || tx >= across || ty * 16 >= down { continue; }
                let t = (ty * across + tx) as usize * 2;
                let at = u16::from_le_bytes([self.tops[t], self.tops[t + 1]]) as usize;
                let Some(mask) = self.tops.get(at + half..at + half + 32).filter(|_| at > 0) else { continue };
                for (i, m) in mask.chunks_exact(2).enumerate() {
                    let py = ty * 16 + i as i32;
                    let sy = py - cy;
                    if py < y - 9 || py >= y + 15 || !(0..240).contains(&sy) { continue; }
                    let mut bits = u16::from_be_bytes([m[0], m[1]]);
                    let from = &self.strips[py as usize / STRIP][py as usize % STRIP * self.wide + tx as usize * 16..][..16];
                    let mut sx = tx * 16 - cx;
                    for c in from {
                        if bits == 0 { break; }
                        // SAFETY: the dot was just found to be on the screen.
                        if bits & 0x8000 != 0 && (0..320).contains(&sx) { unsafe { *to.add((sy * 320 + sx) as usize) = *c; } }
                        bits <<= 1;
                        sx += 1;
                    }
                }
            }
        }
    }
    /// Fill the hidden screen with the view from (cx, cy), as `camera` gives it.
    fn draw(&self, g: &mut Gfx, cx: i32, cy: i32) {
        let tall = self.strips.iter().map(|s| s.len()).sum::<usize>() / self.wide;
        // A small room sits in the middle of a dark screen.
        if cx < 0 || cy < 0 { g.fill_screen(INK); }
        let (left, top) = ((-cx).max(0) as usize, (-cy).max(0) as usize);
        let (x, y0) = (cx.max(0) as usize, cy.max(0) as usize);
        let wide = 320.min(self.wide);
        let to = hidden(g);
        for i in 0..240.min(tall) {
            let y = y0 + i;
            let row = &self.strips[y / STRIP][y % STRIP * self.wide + x..][..wide];
            // SAFETY: the picture fits on the screen both ways from (left, top), and the row was just checked.
            unsafe { core::ptr::copy_nonoverlapping(row.as_ptr(), to.add((top + i) * 320 + left), wide); }
        }
    }
}

pub fn buttons(k: &key::State) -> u16 {
    [(key::UP, Pad::UP), (key::DOWN, Pad::DOWN), (key::LEFT, Pad::LEFT), (key::RIGHT, Pad::RIGHT), (key::SECOND, Pad::A), (key::ENTER, Pad::A), (key::ALPHA, Pad::B), (key::MODE, Pad::START)]
        .iter().fold(0, |b, (k1, p)| if k.is_down(*k1) { b | p } else { b })
}

/// Draw a 24x24 picture so that its feet stand on the tile at (x, y), turned round if `flip`.
fn stand(g: &mut Gfx, data: &[u8], x: i32, y: i32, flip: bool) {
    let mut back = vec![];
    let data = if flip {
        back.extend_from_slice(data);
        for (a, b) in back[2..].chunks_exact_mut(24).zip(data[2..].chunks_exact(24)) { for i in 0..24 { a[i] = b[23 - i]; } }
        &back[..]
    } else { data };
    if let Some(s) = Sprite::new(data) { g.sprite(s, (x - 4) as isize, (y - 9) as isize, true); }
}

/// Something to pick up: a little lamp, in the colours that every place has.
fn parcel(g: &mut Gfx, x: i32, y: i32) {
    fill(g, x + 6, y + 2, 4, 2, INK);
    fill(g, x + 4, y + 4, 8, 10, INK);
    fill(g, x + 5, y + 5, 6, 8, AMBER);
    fill(g, x + 7, y + 7, 2, 4, CREAM);
}

fn dialog(g: &mut Gfx, lines: &[String]) {
    fill(g, 6, 180, 308, 54, INK);
    g.set_color(AMBER);
    frame(g, 8, 182, 304, 50);
    for (i, l) in lines.iter().enumerate() { text(g, 16, 189 + i as i32 * 13, l, CREAM); }
}

struct Game {
    /// The player: nine pictures, by direction and foot.
    looks: &'static [u8],
    area: usize,
    land: Rc<Area>,
    pic: Picture,
    me: Walker,
    /// Steps until wild kin take notice again.
    grace: i32,
    party: Vec<Kin>,
    /// Friends beyond the six that fit in the party.
    lodge: Vec<Kin>,
    bag: [i32; N_ITEMS],
    coins: i32,
    beaten: [bool; N_KEEPERS],
    found: u64,
    /// The number of the last save, and the slot it is in.
    stamp: u32,
    slot: usize,
    rng: Rng,
    /// What is still to be said, a window at a time, and who wants a battle after that.
    talk: VecDeque<Vec<String>>,
    dare: Option<usize>,
    /// The kin that follows, facing right and facing left.
    pet: Option<[Pic; 2]>,
    pet_is: Option<(u16, bool)>,
    last: u32,
}
impl Game {
    fn new() -> Option<Self> {
        let mut bag = [0; N_ITEMS];
        (bag[DEW], bag[LANTERN]) = (5, 10);
        let land = Area::open(0)?;
        Some(Game {
            looks: archive::file("LKHERO").filter(|b| b.len() == 9 * WHO)?,
            area: 0, pic: Picture::open(&land)?, land, me: Walker::new(START, DOWN), grace: 5, party: vec![Kin::new(0, 5)], lodge: vec![], bag, coins: 100,
            beaten: [false; N_KEEPERS], found: 0, stamp: 0, slot: 0, rng: Rng(time::ticks() as u64 | 1 << 40), talk: VecDeque::new(), dare: None, pet: None, pet_is: None, last: 0,
        })
    }
    fn a(&self) -> Rc<Area> { self.land.clone() }
    fn say(&mut self, s: &str) { for p in wrap(s, 284).chunks(3) { self.talk.push_back(p.to_vec()); } }
    fn go(&mut self, area: usize, at: (i32, i32), dir: u8) -> bool {
        let Some(a) = Area::open(area) else { return false };
        let Some(p) = Picture::open(&a) else { return false };
        (self.area, self.land, self.pic, self.me, self.grace) = (area, a, p, Walker::new(at, dir), 5);
        true
    }
    fn colours(&mut self) -> Vec<u16> {
        let looks = self.party.iter().find(|k| k.alive()).or(self.party.first()).map(|k| (k.sp, k.gild));
        if looks != self.pet_is {
            (self.pet, self.pet_is) = (None, looks);
            if let Some((sp, gild)) = looks { self.pet = Pic::load("LKPET", sp, 0, false, gild).zip(Pic::load("LKPET", sp, 0, true, gild)).map(|(a, b)| [a, b]); }
        }
        let mut p = vec![0u16; 256];
        let mut put = |at: u8, c: &[u16]| p[at as usize..][..c.len()].copy_from_slice(c);
        put(0, &BASE);
        put(HERO, HERO_COLOURS);
        if let Some(p) = &self.pet { put(PETS, &p[0].pal); }
        put(LAND, &self.land.palette);
        p
    }
    fn draw(&mut self, g: &mut Gfx) {
        let a = self.a();
        let ((x, y), (tx, ty)) = (self.me.pos(), self.me.tail_pos());
        let (cx, cy) = (camera(x, a.w * 16, 320), camera(y, a.h * 16, 240));
        g.wait();
        self.pic.draw(g, cx, cy);
        for &((x, y), i, ..) in &a.gifts { if self.found >> i & 1 == 0 { parcel(g, x * 16 - cx, y * 16 - cy); } }
        let left = self.me.tail_dir == LEFT;
        let mut kin = |g: &mut Gfx| if let (Some(p), true) = (&mut self.pet, (tx, ty) != (x, y)) { p[left as usize].draw(g, tx - cx - 4, ty - cy - 9, 24); self.pic.cover(g, tx, ty, cx, cy); };
        if ty <= y { kin(g); }
        stand(g, &self.looks[((self.me.dir as usize).min(2) * 3 + self.me.stride()) * WHO..][..WHO], x - cx, y - cy, self.me.dir == LEFT);
        self.pic.cover(g, x, y, cx, cy);
        if ty > y { kin(g); }
        if let Some(t) = self.talk.front() { dialog(g, t); }
        speed(g, &mut self.last);
        g.swap();
    }
    fn save(&self) -> Save {
        let (x, y) = self.me.at;
        Save { at: (IDS[self.area], x as u8, y as u8, self.me.dir), coins: self.coins, bag: self.bag, party: self.party.clone(), lodge: self.lodge.clone(), beaten: self.beaten, found: self.found, stamp: self.stamp }
    }
    /// A new game.
    fn restart(&mut self) { if let Some(n) = Game::new() { *self = n; } }
    /// Goes on from a save. Someone in a place that isn't there, or in a wall, wakes up at the hearth.
    fn load(&mut self, s: Save) {
        let (id, x, y, d) = s.at;
        let at = (x as i32, y as i32);
        let there = IDS.iter().position(|i| *i == id).is_some_and(|i| self.go(i, at, d));
        if !there || self.land.blocked(at.0, at.1) { self.go(0, START, DOWN); }
        (self.coins, self.bag, self.party, self.lodge, self.beaten) = (s.coins, s.bag, s.party, s.lodge, s.beaten);
        (self.found, self.stamp) = (s.found, s.stamp);
    }
    fn blocked(&self, x: i32, y: i32) -> bool { self.land.blocked(x, y) || self.land.gifts.iter().any(|t| t.0 == (x, y) && self.found >> t.1 & 1 == 0) }
    /// Pressing A towards something.
    fn look(&mut self, f: (i32, i32)) {
        let a = self.a();
        if let Some(t) = a.talk.iter().find(|t| t.0 == f) { return self.say(t.1); }
        if let Some(&(.., k)) = a.keepers.iter().find(|t| t.0 == f) {
            let Some(who) = KEEPERS.get(k) else { return };
            let fight = !self.beaten[k] && self.party.iter().any(|k| k.alive());
            self.say(&format!("{}: {}", who.name, if fight { who.intro } else { who.after }));
            self.dare = fight.then_some(k);
        } else if let Some(&(_, i, item, n)) = a.gifts.iter().find(|t| t.0 == f && self.found >> t.1 & 1 == 0) {
            self.found |= 1 << i;
            self.bag[item] += n;
            self.say(&format!("You found {n} {}{}!\n{}", ITEMS[item].name, if n > 1 { "s" } else { "" }, ITEMS[item].desc));
        } else if a.fires.contains(&f) {
            for k in &mut self.party { k.heal_full(); }
            self.say("You sit by the hearth for a while. Everyone is warm and well.");
        }
    }
    /// Fades to a battle and back. False if the player switched off meanwhile.
    fn fight(&mut self, g: &mut Gfx, foe: Foe, theirs: Vec<Kin>) -> bool {
        let pal = self.colours();
        fade(g, &pal, true);
        // Two unpacked pictures need the room more than the little one.
        (self.pet, self.pet_is) = (None, None);
        let mut st = fight::stage(foe, core::mem::take(&mut self.party), theirs);
        let on = fight::run(g, &mut st, self.a().back, &mut self.bag, &mut self.rng);
        self.settle(&mut st.b);
        if !on { return false; }
        drop(st);
        self.enter(g);
        true
    }
    /// What the battle leads to.
    #[inline(never)]
    fn settle(&mut self, b: &mut Battle) {
        let (over, foe) = (b.over, b.foe);
        self.party = core::mem::take(&mut b.mine);
        self.grace = 5;
        match (over, foe) {
            (Some(Outcome::Caught), _) => if let Some(k) = b.theirs.pop() {
                let n = k.name();
                if self.party.len() < 6 { self.party.push(k); }
                else { self.lodge.push(k); self.say(&format!("Your party is full, so {n} went ahead to the hearth lodge.")); }
            },
            (Some(Outcome::Lost), _) => {
                let fee = self.coins / 10;
                self.coins -= fee;
                for k in &mut self.party { k.heal_full(); }
                self.go(0, START, DOWN);
                self.say(&format!("Your lantern guttered out...\nKind hands carried you back to the hearth. You're {fee} coins lighter, but everyone is warm and well."));
            }
            (Some(Outcome::Won), Foe::Keeper(k)) => if let Some(who) = KEEPERS.get(k) {
                self.beaten[k] = true;
                self.coins += who.pay;
                self.say(&format!("{}: {}\nYou got {} coins.", who.name, who.beaten, who.pay));
            },
            _ => {}
        }
        for i in 0..self.party.len() {
            let k = &mut self.party[i];
            let Some((l, to)) = k.species().evo else { continue };
            if k.alive() && k.lvl >= l && b.grew.get(i) == Some(&true) {
                let old = k.name();
                k.blaze(to);
                self.say(&format!("{old} blazed up into {}!", SPECIES[to as usize].name));
            }
        }
    }
    /// Draws the place in the dark and lets the light in.
    fn enter(&mut self, g: &mut Gfx) {
        let pal = self.colours();
        show(g, &pal, 0);
        self.draw(g);
        g.wait();
        fade(g, &pal, false);
    }
}

fn begin() -> Gfx {
    let mut g = Gfx::begin();
    g.transparent_color(0);
    g.draw_to_buffer();
    g
}

/// The newest save, or a new game. None if files are missing.
#[inline(never)]
fn start() -> Option<Box<Game>> {
    if !archive::file("LKBOOK").is_some_and(lanternkin_core::book::open) { return None; }
    let mut s = Box::new(Game::new()?);
    let mut slots = menu::slots();
    let newest = (0..slots.len()).filter_map(|i| if let menu::Slot::Good(s) = &slots[i] { Some((s.stamp, i)) } else { None }).max();
    if let Some((_, i)) = newest {
        if let menu::Slot::Good(b) = slots.swap_remove(i) { s.load(*b); s.slot = i; }
    } else if let Some(i) = slots.iter().position(|s| matches!(s, menu::Slot::Empty)) { s.slot = i; }
    else { s.say("None of your saves can be read. They are still there, and saving over one will replace it."); s.slot = menu::NONE; }
    Some(s)
}
fn tell(lines: &[&str]) {
    os::clear_home();
    for l in lines { os::print(l); os::new_line(); }
    os::wait_key();
}
/// Saves in the middle of a game, while the screen is the calculator's. False if the archive was tidied up meanwhile:
/// everything in it has moved, so the game can't go on.
#[inline(never)]
fn keep(s: &mut Game, slot: usize) -> bool {
    let book = || archive::file("LKBOOK").map(|b| b.as_ptr());
    let was = book();
    s.slot = slot;
    s.stamp += 1;
    let ok = archive::write(menu::NAMES[slot], &s.save().pack());
    if book() != was {
        tell(&[if ok { "Saved. Storage was tidied," } else { "Not saved: memory is full." }, "so please start again."]);
        return false;
    }
    s.say(if ok { "Saved!" } else { "That could not be saved: the calculator's memory is full." });
    true
}
impl Game {
    /// Walks on by `dots`, or minds whoever is talking. False if the player switched off in a battle.
    #[inline(never)]
    fn step(&mut self, g: &mut Gfx, pad: &Pad, dots: i32) -> bool {
        if !self.talk.is_empty() {
            if pad.hit(Pad::A | Pad::B) { self.talk.pop_front(); }
            return true;
        }
        if let Some(k) = self.dare.take() {
            let team = KEEPERS[k].team.iter().map(|t| Kin::new(t.0, t.1)).collect();
            return self.fight(g, Foe::Keeper(k), team);
        }
        let a = self.a();
        if self.me.advance(dots) {
            self.rng.0 ^= (time::ticks() as u64) << 8 | 1 << 45;
            self.grace -= 1;
            let at = self.me.at;
            if let Some(&(_, to, there, d)) = a.warps.iter().find(|w| w.0 == at) {
                let pal = self.colours();
                fade(g, &pal, true);
                self.go(to, there, d);
                self.enter(g);
                return true;
            }
            let grass = wild_tile(a.grid[(at.1 * a.w + at.0) as usize] as char);
            if self.grace < 0 && grass && !a.wild.is_empty() && self.party.iter().any(|k| k.alive()) && self.rng.pct(if TEST { 100 } else { 10 }) {
                let k = Kin::met(&a.wild, a.lvls, &mut self.rng);
                return self.fight(g, Foe::Wild, vec![k]);
            }
        }
        let mut me = self.me.clone();
        me.begin(pad, |x, y| self.blocked(x, y));
        self.me = me;
        let f = self.me.facing();
        if self.me.moving() {}
        else if pad.hit(Pad::A) { self.look(f); }
        else if pad.hit(Pad::UP | Pad::DOWN | Pad::LEFT | Pad::RIGHT) && a.shut.contains(&f) { self.say("There is more this way in the full game, but the calculator hasn't got it yet."); }
        true
    }
}

ferrisce::entry!(run);
fn run() -> u8 {
    // Big values go on the heap: the stack has room for 4 KB.
    if TEST { ferrisce::stack::paint(); }
    let Some(mut s) = start() else { tell(&["LK files are missing."]); return 1; };
    let mut g = begin();
    let mut save = true;
    s.enter(&mut g);
    let mut pad = Pad::default();
    let mut clock = FrameClock::new(30);
    let (mut last, mut spare) = (time::ticks(), 0);
    loop {
        let keys = key::scan();
        if keys.is_down(key::CLEAR) { break; }
        pad.feed(buttons(&keys));
        if pad.hit(Pad::START) && s.talk.is_empty() && !s.me.moving() {
            let pal = s.colours();
            fade(&mut g, &pal, true);
            match menu::open(&mut g, &mut s) {
                menu::Done::Back => {}
                menu::Done::Quit => { save = false; break; }
                menu::Done::Save(slot) => {
                    // The archive may have something to ask.
                    drop(g);
                    if !keep(&mut s, slot) { key::reset(); return 0; }
                    g = begin();
                }
            }
            s.enter(&mut g);
            // Whatever closed the menu is still held down.
            pad.feed(buttons(&key::scan()));
            last = time::ticks();
            continue;
        }
        // Walking takes as long however quickly pictures come: 90 dots a second, or 144 in a hurry.
        let now = time::ticks();
        spare += now.wrapping_sub(last).min(time::HZ / 12) * if pad.held(Pad::B) { 144 } else { 90 };
        last = now;
        let dots = (spare / time::HZ) as i32;
        spare %= time::HZ;
        if !s.step(&mut g, &pad, dots) { break; }
        s.draw(&mut g);
        if let Some(c) = &mut clock { c.wait(); }
    }
    // Saving moves things about in the archive, which nothing may look at after this.
    s.stamp += 1;
    let (b, slot) = (s.save().pack(), s.slot);
    drop((s, g));
    key::reset();
    if save && slot != menu::NONE && !archive::write(menu::NAMES[slot], &b) { tell(&["Could not save: memory full"]); return 1; }
    0
}
