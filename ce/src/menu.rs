//! The menu that MODE opens: the party, the bag, and three places to save.
use lanternkin_core::int::i32;
use crate::{archive, buttons, fight, paint::*, Game};
use alloc::{boxed::Box, format, string::String, vec::Vec};
use ferrisce::{gfx::Gfx, keypad as key, time::FrameClock};
use lanternkin_core::{data::*, font::wrap, save::Save, Pad};

/// The first is what the only save used to be called.
pub const NAMES: [&str; 3] = ["LKSAVE", "LKSAVE2", "LKSAVE3"];
/// No slot is in use, so nothing is saved on leaving.
pub const NONE: usize = 9;
pub enum Slot { Empty, Bad, Good(Box<Save>) }
#[inline(never)]
fn slot(name: &str) -> Slot { match archive::read(name) { None => Slot::Empty, Some(b) => Save::open(&b).map_or(Slot::Bad, |s| Slot::Good(Box::new(s))) } }
pub fn slots() -> Vec<Slot> { NAMES.iter().map(|n| slot(n)).collect() }

pub enum Done { Back, Quit, Save(usize) }

const MAIN: [(&str, &str); 6] = [
    ("Kin", "See your party, and choose who goes first."), ("Bag", "Use what you carry."),
    ("Save", "Keep this game in one of three places."), ("Load", "Go back to a saved game, or begin a new one."),
    ("Quit without saving", "Leave, and forget what happened since the last save."), ("Close", "Back to the game."),
];

/// Draws with `show`, then waits for a key: what was pressed, once let go of since last time.
fn turn(g: &mut Gfx, pad: &mut Pad, show: impl FnOnce(&mut Gfx)) {
    g.wait();
    show(g);
    g.swap();
    let mut c = FrameClock::new(60);
    loop {
        pad.feed(buttons(&key::scan()));
        if pad.hit(0xffff) { return; }
        if let Some(c) = &mut c { c.wait(); }
    }
}
fn step(pad: &Pad, cur: &mut usize, n: usize) {
    if pad.hit(Pad::DOWN) { *cur = (*cur + 1) % n; }
    if pad.hit(Pad::UP) { *cur = (*cur + n - 1) % n; }
}
#[inline(never)]
fn list(g: &mut Gfx, title: &str, rows: &[(String, String)], cur: usize, note: &str) {
    g.fill_screen(TROUGH);
    text(g, 12, 8, title, AMBER);
    let h = (150 / rows.len() as i32).min(34);
    panel(g, 8, 22, 304, h * rows.len() as i32 + 12);
    for (i, (a, b)) in rows.iter().enumerate() {
        let y = 28 + i as i32 * h;
        if i == cur { fill(g, 13, y, 294, h, PICK); }
        text(g, 20, y + h / 2 - 5, a, CREAM);
        text_right(g, 300, y + h / 2 - 5, b, AMBER);
    }
    panel(g, 8, 192, 304, 42);
    for (i, l) in wrap(note, 286).iter().take(2).enumerate() { text(g, 16, 199 + i as i32 * 14, l, DIM); }
}

pub fn open(g: &mut Gfx, s: &mut Game) -> Done {
    fight::show_colours(g);
    let (mut pad, mut cur) = (Pad::default(), 0);
    pad.feed(buttons(&key::scan()));
    loop {
        turn(g, &mut pad, |g| {
            let rows: Vec<_> = MAIN.iter().map(|m| (m.0.into(), String::new())).collect();
            list(g, &format!("{} coins", s.coins), &rows, cur, MAIN[cur].1);
        });
        step(&pad, &mut cur, MAIN.len());
        if pad.hit(Pad::B | Pad::START) { return Done::Back; }
        if !pad.hit(Pad::A) { continue; }
        match cur {
            0 => kin(g, s, &mut pad),
            1 => bag(g, s, &mut pad),
            2 => if let Some((i, _)) = pick(g, s, &mut pad, true) { return Done::Save(i); },
            3 => if let Some((i, was)) = pick(g, s, &mut pad, false) {
                match was { Slot::Good(b) => s.load(*b), _ => s.restart() }
                s.slot = i;
                return Done::Back;
            },
            4 => return Done::Quit,
            _ => return Done::Back,
        }
    }
}

/// Pick someone, then where they should go.
#[inline(never)]
fn kin(g: &mut Gfx, s: &mut Game, pad: &mut Pad) {
    let (mut cur, mut held) = (0, None);
    loop {
        let title = held.map_or(String::from("Pick one to move it. The first goes first."), |h: usize| format!("Swap {} with whom?", s.party[h].name()));
        turn(g, pad, |g| fight::party(g, &s.party, cur, &title));
        step(pad, &mut cur, s.party.len());
        if pad.hit(Pad::B | Pad::START) { if held.take().is_none() { return; } }
        else if pad.hit(Pad::A) { match held.take() { Some(h) => s.party.swap(h, cur), None => held = Some(cur) } }
    }
}

#[inline(never)]
fn bag(g: &mut Gfx, s: &mut Game, pad: &mut Pad) {
    let mut cur = 0;
    loop {
        // What fights need is always listed, and heartstones once there is one.
        let have: Vec<usize> = (0..N_ITEMS).filter(|i| *i < N_BATTLE || s.bag[*i] > 0).collect();
        cur = cur.min(have.len() - 1);
        let it = have[cur];
        turn(g, pad, |g| { let rows: Vec<_> = have.iter().map(|i| (ITEMS[*i].name.into(), format!("x{}", s.bag[*i]))).collect(); list(g, "Bag", &rows, cur, ITEMS[it].desc); });
        step(pad, &mut cur, have.len());
        if pad.hit(Pad::B | Pad::START) { return; }
        if !pad.hit(Pad::A) || s.bag[it] == 0 || !s.party.iter().any(|k| k.can_use(it)) { continue; }
        let mut who = 0;
        while s.bag[it] > 0 {
            turn(g, pad, |g| fight::party(g, &s.party, who, &format!("Use {} on whom?", ITEMS[it].name)));
            step(pad, &mut who, s.party.len());
            if pad.hit(Pad::B | Pad::START) { break; }
            if !pad.hit(Pad::A) || !s.party[who].can_use(it) { continue; }
            s.bag[it] -= 1;
            let k = &mut s.party[who];
            match k.species().alt.iter().find(|a| a.0 == it) { Some(&(_, to)) => k.blaze(to), None => k.apply(it) }
        }
    }
}

/// Which slot, and what is in it. Anything that would be lost is asked about first.
#[inline(never)]
fn pick(g: &mut Gfx, s: &Game, pad: &mut Pad, save: bool) -> Option<(usize, Slot)> {
    let (mut cur, mut sure) = (if s.slot < 3 { s.slot } else { 0 }, false);
    let all = slots();
    loop {
        turn(g, pad, |g| {
            let rows: Vec<_> = all.iter().enumerate().map(|(i, t)| match t {
                Slot::Empty => (format!("{}. Empty", i + 1), String::new()),
                Slot::Bad => (format!("{}. Can't be read", i + 1), String::new()),
                Slot::Good(b) => (format!("{}. {} Lv{}, {} kin{}", i + 1, b.party[0].name(), b.party[0].lvl, b.party.len() + b.lodge.len(), if i == s.slot { " (this game)" } else { "" }), format!("{} coins", b.coins)),
            }).collect();
            let note = match (save, sure, &all[cur]) {
                (true, true, _) => "This replaces another game. Press again if you are sure.",
                (false, true, _) => "What you did since your last save will be forgotten. Press again if you are sure.",
                (true, ..) => "Save here?",
                (_, _, Slot::Empty) => "Begin a new game here.",
                (_, _, Slot::Bad) => "This save is damaged.",
                _ => "Go on from here?",
            };
            list(g, if save { "Save" } else { "Load" }, &rows, cur, note);
        });
        let was = cur;
        step(pad, &mut cur, 3);
        if cur != was { sure = false; }
        if pad.hit(Pad::B | Pad::START) { if !sure { return None; } sure = false; }
        if !pad.hit(Pad::A) || (!save && matches!(all[cur], Slot::Bad)) { continue; }
        let ask = if save { cur != s.slot && !matches!(all[cur], Slot::Empty) } else { true };
        if sure || !ask { return all.into_iter().nth(cur).map(|t| (cur, t)); }
        sure = true;
    }
}
