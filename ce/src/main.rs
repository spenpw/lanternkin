//! Lanternkin on the TI-84 Plus CE. The rules and the story come from the core; this walks the player about and draws it all.
#![no_std]
#![no_main]
extern crate alloc;
use lanternkin_core::int::i32;
use alloc::{boxed::Box, collections::VecDeque, format, string::String, vec, vec::Vec};
use ferrisce::{keypad as key, os, time::{self, FrameClock}};
use lanternkin_core::{battle::*, font::{text_w, wrap}, save::Save, tale::{Cmd, World, F_END, TALE}, walk::{camera, LEFT}, Pad};

mod archive;
mod ending;
mod fight;
mod menu;
mod paint;
mod pics;
mod screen;
mod view;
use paint::*;
use pics::Pic;
use screen::{begin, Gfx};
use view::View;
include!("../gen/world.rs");

/// Bytes in a picture of the player: its size, then the dots.
const WHO: usize = 2 + 24 * 24;
/// A place's file, by its number in the full game.
fn place(n: usize) -> Option<&'static [u8]> { if n == TALE { archive::file("LKTALE") } else { archive::file(&format!("LKLAND{n}")) } }

pub fn buttons(k: &key::State) -> u16 {
    [(key::UP, Pad::UP), (key::DOWN, Pad::DOWN), (key::LEFT, Pad::LEFT), (key::RIGHT, Pad::RIGHT), (key::SECOND, Pad::A), (key::ENTER, Pad::A), (key::ALPHA, Pad::B), (key::MODE, Pad::START)]
        .iter().fold(0, |b, (k1, p)| if k.is_down(*k1) { b | p } else { b })
}

/// Draw a 24x24 picture, turned round if `flip`.
fn stand(g: &mut Gfx, data: &[u8], x: i32, y: i32, flip: bool) {
    let mut back = vec![];
    let data = if flip {
        back.extend_from_slice(data);
        for (a, b) in back[2..].chunks_exact_mut(24).zip(data[2..].chunks_exact(24)) { for i in 0..24 { a[i] = b[23 - i]; } }
        &back[..]
    } else { data };
    g.sprite(&data[2..], 24, x, y);
}

/// What everything on the last frame depended on. While it stays the same there is nothing to draw.
type Look = ((i32, i32), (i32, i32), u8, usize, usize, bool);

pub struct Game {
    /// The player: nine pictures, by direction and foot.
    looks: &'static [u8],
    pub w: World,
    view: View,
    /// The number of the last save, and the slot it is in.
    stamp: u32,
    pub slot: usize,
    /// What is being said, a window at a time. After the last one, `ask` is what is chosen, if it was a question.
    talk: VecDeque<Vec<String>>,
    ask: Option<bool>,
    /// The kin that follows, or that carries the player over water, facing right and facing left.
    pet: Option<[Pic; 2]>,
    pet_is: Option<(u16, bool)>,
    /// The colours on the screen, and whether it is all black at the moment.
    pal: Vec<u16>,
    dark: bool,
    /// The name of the place is up until the player moves.
    name: bool,
    seen: Option<Look>,
    last: u32,
}
impl Game {
    fn new() -> Option<Self> {
        let w = World::new(place, time::ticks() as u64 | 1 << 40)?;
        Some(Game {
            looks: archive::file("LKHERO").filter(|b| b.len() == 9 * WHO)?, view: View::new(&w.land)?, w, stamp: 0, slot: 0, talk: VecDeque::new(), ask: None,
            pet: None, pet_is: None, pal: vec![0; 256], dark: true, name: true, seen: None, last: 0,
        })
    }
    /// Three lines to a window. What doesn't fit in one starts each paragraph in a new one.
    fn say(&mut self, s: &str) {
        let all = wrap(s, 284);
        if all.len() <= 3 { return self.talk.push_back(all); }
        for s in s.split('\n') { let mut l = wrap(s, 284); while l.len() > 3 { let rest = l.split_off(3); self.talk.push_back(l); l = rest; } self.talk.push_back(l); }
    }
    /// The colours of this place, and whoever is about.
    #[inline(never)]
    fn colours(&mut self) {
        let who = if self.w.afloat() { self.w.swimmer() } else { self.w.party.iter().find(|k| k.alive()).or(self.w.party.first()) };
        let looks = who.map(|k| (k.sp, k.gild));
        if looks != self.pet_is {
            (self.pet, self.pet_is) = (None, looks);
            if let Some((sp, gild)) = looks { self.pet = Pic::load("LKPET", sp, 0, false, gild).zip(Pic::load("LKPET", sp, 0, true, gild)).map(|(a, b)| [a, b]); }
        }
        self.pal.clear();
        self.pal.resize(256, 0);
        let mut put = |at: u8, c: &[u16]| self.pal[at as usize..][..c.len()].copy_from_slice(c);
        put(HERO, HERO_COLOURS);
        if let Some(p) = &self.pet { put(PETS, &p[0].pal); }
        put(LAND, &self.w.land.palette);
        put(0, &BASE);
        // Places whose light is out are cold and muted, and caves are dark, though less so with someone bright along.
        let land = &self.w.land;
        let cold = if self.w.has(land.lit) { 0 } else { land.gloom };
        let dim = if !land.dark || self.w.has(land.lit) && self.w.has(F_END) { 0 } else if self.w.shining() { 5 } else { 13 };
        for c in &mut self.pal[HERO as usize..] { *c = blend(blend(*c, rgb(0x5a6490), cold), rgb(0x0c0820), dim); }
    }
    #[inline(never)]
    fn draw(&mut self, g: &mut Gfx) {
        let me = &self.w.me;
        let ((x, y), (tx, ty), dir, stride) = (me.pos(), me.tail_pos(), me.dir, me.stride());
        let now = ((x, y), (tx, ty), dir, stride, self.talk.len(), self.ask == Some(true));
        if self.name && self.seen.is_some_and(|s| s.0 != now.0 || s.4 != now.4) { self.name = false; }
        if self.seen == Some(now) && !TEST { return; }
        self.seen = Some(now);
        let left = me.tail_dir == LEFT;
        let afloat = self.w.afloat();
        let behind = (tx, ty) != (x, y) && !self.w.wet(tx / 16, ty / 16) && !afloat;
        let land = &self.w.land;
        let cam = (camera(x, land.w * 16, 320), camera(y, land.h * 16, 240));
        g.wait();
        self.view.place(&self.w.land);
        self.view.ground(g, &self.w.flags, cam);
        let (pet, view) = (&mut self.pet, &mut self.view);
        let look = &self.looks[((dir as usize).min(2) * 3 + if afloat { 0 } else { stride }) * WHO..][..WHO];
        // Whoever is further back comes first. Afloat, the player rides low, on the back of the other.
        for me in if ty > y && !afloat { [true, false] } else { [false, true] } {
            if me { view.walker(g, (x, y), if afloat { 8 } else { 0 }, &mut |g, x, y| stand(g, look, x, y, dir == LEFT)); }
            else if let (Some(p), true) = (&mut *pet, behind || afloat) {
                let (at, up, left) = if afloat { ((x, y), -3, dir == LEFT) } else { ((tx, ty), 0, left) };
                view.walker(g, at, up, &mut |g, x, y| p[left as usize].draw(g, x, y, 24));
            }
        }
        if let Some(t) = self.talk.front() {
            fill(g, 6, 180, 308, 54, INK);
            g.set_color(AMBER);
            g.rect(8, 182, 304, 50);
            for (i, l) in t.iter().enumerate() { text(g, 16, 189 + i as i32 * 13, l, CREAM); }
            let mut top = 180;
            if let (Some(yes), 1) = (self.ask, self.talk.len()) {
                top = 156;
                fill(g, 214, top, 100, 24, INK);
                g.set_color(AMBER);
                g.rect(216, top + 2, 96, 22);
                for (x, s, on) in [(238, "Yes", yes), (280, "No", !yes)] { if on { text(g, x - 9, top + 8, ">", AMBER); } text(g, x, top + 8, s, CREAM); }
            }
            self.view.over((6, top, 314, 234));
        } else if self.name {
            let (n, w) = (self.w.land.name, text_w(self.w.land.name) + 20);
            fill(g, 6, 6, w, 20, INK);
            text(g, 16, 11, n, CREAM);
            self.view.over((6, 6, 6 + w, 26));
        }
        speed(g, &mut self.last);
        g.swap();
    }
    fn save(&self) -> Save { Save { stamp: self.stamp, ..self.w.save() } }
    /// A new game.
    fn restart(&mut self) { if let Some(n) = Game::new() { *self = n; } }
    fn load(&mut self, s: Save) { self.stamp = s.stamp; self.w.load(s); (self.talk, self.ask) = (VecDeque::new(), None); }
    /// Lets the light out of the screen, before something else is on it.
    fn leave(&mut self, g: &mut Gfx) {
        if !self.dark { fade(g, &self.pal, true); }
        // Whatever comes next needs the room.
        self.view.rest();
        (self.pet, self.pet_is, self.dark, self.seen, self.name) = (None, None, true, None, false);
    }
    /// Draws the place in the dark and lets the light in.
    fn enter(&mut self, g: &mut Gfx) {
        self.colours();
        show(g, &self.pal, 0);
        self.seen = None;
        self.draw(g);
        g.wait();
        fade(g, &self.pal, false);
        self.dark = false;
    }
    /// A beacon wakes: everything goes bright, and comes back with its colours.
    #[inline(never)]
    fn dawn(&mut self, g: &mut Gfx) {
        let mut c = FrameClock::new(20);
        for (new, step) in (0..=16).map(|k| (false, k)).chain((0..=16).rev().map(|k| (true, k))) {
            if new && step == 16 { self.view.rest(); self.colours(); self.seen = None; self.draw(g); g.wait(); }
            let p: Vec<u16> = self.pal.iter().map(|c| blend(*c, rgb(0xfff0c0), step * 2)).collect();
            g.set_palette(&p, 0);
            if let Some(c) = &mut c { c.wait(); }
        }
    }
    /// Fades to a battle and back. False if the player switched off meanwhile.
    #[inline(never)]
    fn fight(&mut self, g: &mut Gfx, foe: Foe, theirs: Vec<Kin>) -> bool {
        self.leave(g);
        let mut st = fight::stage(self.w.sky(), foe, core::mem::take(&mut self.w.party), theirs);
        let on = fight::run(g, &mut st, self.w.land.back as usize, &mut self.w.bag, &mut self.w.rng);
        self.w.settle(&mut st.b);
        on
    }
    /// Minds whoever is talking, does whatever the story has next, or else walks on by `dots`. False if the player switched off.
    #[inline(never)]
    fn step(&mut self, g: &mut Gfx, pad: &Pad, dots: i32) -> bool {
        if !self.talk.is_empty() {
            let last = self.talk.len() == 1;
            if let (Some(yes), true) = (&mut self.ask, last) { if pad.hit(Pad::LEFT | Pad::RIGHT | Pad::UP | Pad::DOWN) { *yes = !*yes; } }
            if !pad.hit(Pad::A | Pad::B) { return true; }
            self.talk.pop_front();
            if last { if let Some(yes) = self.ask.take() { self.w.answer(yes && pad.hit(Pad::A)); } }
        }
        // Anything that needs the player's eye comes after the light is back on.
        while self.talk.is_empty() {
            match self.w.next() {
                None => {
                    if self.dark { self.enter(g); return true; }
                    let was = self.w.afloat();
                    if self.w.walk(pad, dots) { self.w.rng.0 ^= (time::ticks() as u64) << 8 | 1 << 45; }
                    if self.w.afloat() != was { self.colours(); g.wait(); g.set_palette(&self.pal, 0); }
                    return true;
                }
                Some(Cmd::Say(s)) => self.say(&s),
                Some(Cmd::Ask(s)) => { self.say(&s); self.ask = Some(true); }
                Some(Cmd::Fight(foe, theirs)) => if !self.fight(g, foe, theirs) { return false; },
                Some(Cmd::Moved) => { self.leave(g); self.name = true; }
                Some(Cmd::Changed) => if !self.dark { self.view.rest(); self.seen = None; self.colours(); g.set_palette(&self.pal, 0); },
                Some(Cmd::Light) => { if self.dark { self.enter(g); } self.dawn(g); }
                Some(Cmd::Shop(l)) => { self.leave(g); menu::shop(g, &mut self.w, &l); }
                Some(Cmd::Lodge) => { self.leave(g); menu::lodge(g, &mut self.w); }
                Some(Cmd::Ending) => { self.leave(g); ending::show(g, self.looks, self.w.party.first().map(|k| k.sp)); }
            }
        }
        if self.dark { self.enter(g); }
        true
    }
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
// What `ferrisce::entry` makes, except that the display is put right before anything is said about a crash.
#[no_mangle]
#[inline(never)]
pub extern "C" fn ferrisce_exit(status: u8) -> u8 { core::hint::black_box(status) }
#[no_mangle]
pub extern "C" fn main() -> core::ffi::c_int { ferrisce_exit(run()) as _ }
#[no_mangle]
#[inline(never)]
pub extern "C" fn ferrisce_trap_report(pc: usize) -> ! { screen::end(); ferrisce::rt::fatal(None, pc) }
fn run() -> u8 {
    // Big values go on the heap: the stack has room for 4 KB.
    if TEST { ferrisce::stack::paint(); }
    let Some(mut s) = start() else { tell(&["LK files are missing."]); return 1; };
    let mut g = begin();
    let mut save = true;
    let mut pad = Pad::default();
    let mut clock = FrameClock::new(30);
    let (mut last, mut spare) = (time::ticks(), 0);
    loop {
        let keys = key::scan();
        if keys.is_down(key::CLEAR) { break; }
        pad.feed(buttons(&keys));
        if pad.hit(Pad::START) && s.talk.is_empty() && s.w.idle() && !s.w.me.moving() {
            s.leave(&mut g);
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
        if !s.dark { s.draw(&mut g); }
        if let Some(c) = &mut clock { c.wait(); }
    }
    // Saving moves things about in the archive, which nothing may look at after this.
    s.w.finish();
    s.stamp += 1;
    let (b, slot) = (s.save().pack(), s.slot);
    drop((s, g));
    key::reset();
    if save && slot != menu::NONE && !archive::write(menu::NAMES[slot], &b) { tell(&["Could not save: memory full"]); return 1; }
    0
}
