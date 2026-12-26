//! The menu that MODE opens: the party, the bag, flying, and three places to save. Shops and the lodge are here too.
use lanternkin_core::int::i32;
use crate::{archive, buttons, fight, paint::*, Game};
use alloc::{boxed::Box, format, string::String, vec::Vec};
use crate::screen::Gfx;
use ferrisce::{keypad as key, time::FrameClock};
use lanternkin_core::{battle::Kin, data::*, font::wrap, save::Save, tale::{World, FLY, F_SKILL}, Pad};

/// The first is what the only save used to be called.
pub const NAMES: [&str; 3] = ["LKSAVE", "LKSAVE2", "LKSAVE3"];
/// No slot is in use, so nothing is saved on leaving.
pub const NONE: usize = 9;
pub enum Slot { Empty, Bad, Good(Box<Save>) }
#[inline(never)]
fn slot(name: &str) -> Slot { match archive::read(name) { None => Slot::Empty, Some(b) => Save::open(&b).map_or(Slot::Bad, |s| Slot::Good(Box::new(s))) } }
pub fn slots() -> Vec<Slot> { NAMES.iter().map(|n| slot(n)).collect() }

pub enum Done { Back, Quit, Save(usize) }

const MAIN: [(&str, &str); 7] = [
    ("Kin", "See your party, train them, and choose their moves."), ("Bag", "Use what you carry."),
    ("Fly", "Visit a village you know."),
    ("Save", "Keep this game in one of three places."), ("Load", "Go back to a saved game, or begin a new one."),
    ("Quit without saving", "Leave, and forget what happened since the last save."), ("Close", "Back to the game."),
];

/// Draws with `show`, which gets the cursor, and moves the cursor about `n` rows until something is chosen, or not.
#[inline(never)]
fn choose(g: &mut Gfx, pad: &mut Pad, cur: &mut usize, n: usize, show: &mut dyn FnMut(&mut Gfx, usize)) -> bool {
    let mut c = FrameClock::new(60);
    loop {
        g.wait();
        show(g, *cur);
        g.swap();
        loop {
            pad.feed(buttons(&key::scan()));
            if pad.hit(0xffff) { break; }
            if let Some(c) = &mut c { c.wait(); }
        }
        if pad.hit(Pad::B | Pad::START) { return false; }
        if pad.hit(Pad::A) { return true; }
        if pad.hit(Pad::DOWN) { *cur = if *cur + 1 < n { *cur + 1 } else { 0 }; }
        if pad.hit(Pad::UP) { *cur = if *cur > 0 { *cur - 1 } else { n - 1 }; }
    }
}
/// What was held down when a screen came up doesn't count.
fn fresh(g: &mut Gfx) -> Pad {
    fight::show_colours(g);
    let mut pad = Pad::default();
    pad.feed(buttons(&key::scan()));
    pad
}
/// What a list says: on the left and on the right of each row.
#[derive(Default)]
struct Rows(Vec<(String, String)>);
impl Rows {
    #[inline(never)]
    fn add(&mut self, a: &str, b: &str) { self.0.push((a.into(), b.into())); }
    #[inline(never)]
    fn kin(&mut self, k: &Kin, b: &str) { self.0.push((format!("{} Lv{}", k.name(), k.lvl), b.into())); }
}

/// A window full of rows, moved along so that the cursor is always in it.
#[inline(never)]
fn list(g: &mut Gfx, title: &str, Rows(rows): &Rows, cur: usize, note: &str) {
    g.fill_screen(TROUGH);
    text(g, 12, 8, title, AMBER);
    let n = rows.len().clamp(1, 9);
    let first = cur.saturating_sub(n / 2).min(rows.len().saturating_sub(n));
    let h = (150 / n as i32).min(28);
    panel(g, 8, 22, 304, h * n as i32 + 12);
    for (i, (a, b)) in rows.iter().enumerate().skip(first).take(n) {
        let y = 28 + (i - first) as i32 * h;
        if i == cur { fill(g, 13, y, 294, h, PICK); }
        text(g, 20, y + h / 2 - 5, a, CREAM);
        text_right(g, 300, y + h / 2 - 5, b, AMBER);
    }
    if first > 0 { text(g, 290, 8, "more", DIM); }
    panel(g, 8, 192, 304, 42);
    for (i, l) in wrap(note, 286).iter().take(2).enumerate() { text(g, 16, 199 + i as i32 * 14, l, DIM); }
}

pub fn open(g: &mut Gfx, s: &mut Game) -> Done {
    let (mut pad, mut cur) = (fresh(g), 0);
    // Whatever makes no sense yet isn't offered.
    let all: Vec<usize> = (0..MAIN.len()).filter(|i| match i { 0 => !s.w.party.is_empty(), 2 => s.w.has(F_SKILL + FLY), _ => true }).collect();
    while choose(g, &mut pad, &mut cur, all.len(), &mut |g, cur| {
        let mut rows = Rows::default();
        for m in &all { rows.add(MAIN[*m].0, ""); }
        list(g, &format!("{}: {} coins", s.w.land.name, s.w.coins), &rows, cur, MAIN[all[cur]].1);
    }) {
        match all[cur] {
            0 => kin(g, &mut s.w, &mut pad),
            1 => bag(g, &mut s.w, &mut pad),
            2 => if fly(g, &mut s.w, &mut pad) { break; },
            3 => if let Some((i, _)) = pick(g, s, &mut pad, true) { return Done::Save(i); },
            4 => if let Some((i, was)) = pick(g, s, &mut pad, false) {
                match was { Slot::Good(b) => s.load(*b), _ => s.restart() }
                s.slot = i;
                break;
            },
            5 => return Done::Quit,
            _ => break,
        }
    }
    Done::Back
}

/// True if there is something to say about it, or the player is somewhere else.
#[inline(never)]
fn fly(g: &mut Gfx, w: &mut World, pad: &mut Pad) -> bool {
    let (all, mut cur) = (w.been(), 0);
    if all.is_empty() || !choose(g, pad, &mut cur, all.len(), &mut |g, cur| {
        let mut rows = Rows::default();
        for i in &all { rows.add(w.villages[*i].2, ""); }
        list(g, "Fly where?", &rows, cur, "Someone with wings can carry you.");
    }) { return false; }
    w.fly(all[cur]);
    true
}

/// Everything a shop sells, bought one at a time.
#[inline(never)]
pub fn shop(g: &mut Gfx, w: &mut World, stock: &[usize]) {
    let (mut pad, mut cur) = (fresh(g), 0);
    // What the keeper has to say about the last thing asked for, until the cursor moves on.
    let mut note = (99, "");
    while choose(g, &mut pad, &mut cur, stock.len(), &mut |g, cur| {
        let mut rows = Rows::default();
        for i in stock { rows.add(&format!("{}  x{}", ITEMS[*i].name, w.bag[*i]), &format!("{}", ITEMS[*i].price)); }
        list(g, &format!("You have {} coins.", w.coins), &rows, cur, if note.0 == cur { note.1 } else { ITEMS[stock[cur]].desc });
    }) {
        let (i, price) = (stock[cur], ITEMS[stock[cur]].price);
        note = (cur, if w.coins < price { "You can't afford that just now." } else if w.bag[i] >= 99 { "You can't carry any more of those." } else { w.coins -= price; w.bag[i] += 1; "Thank you!" });
    }
}

/// The party and everyone at the lodge, who can trade places.
#[inline(never)]
pub fn lodge(g: &mut Gfx, w: &mut World) {
    let (mut pad, mut cur) = (fresh(g), 0);
    let mut note = (99, "");
    while choose(g, &mut pad, &mut cur, w.party.len() + w.lodge.len(), &mut |g, cur| {
        let mut rows = Rows::default();
        for k in &w.party { rows.kin(k, "with you"); }
        for k in &w.lodge { rows.kin(k, "at the lodge"); }
        list(g, "The kin lodge", &rows, cur, if note.0 == cur { note.1 } else if cur < w.party.len() { "Ask it to stay here?" } else { "Ask it along?" });
    }) {
        let n = w.party.len();
        note.0 = 99;
        if cur < n { if n < 2 { note = (cur, "Somebody has to come with you."); } else { let k = w.party.remove(cur); w.lodge.push(k); } }
        else if n < 6 { let k = w.lodge.remove(cur - n); w.party.push(k); }
        else { note = (cur, "Six is a full party. Ask someone to stay first."); }
    }
}

#[inline(never)]
fn kin(g: &mut Gfx, w: &mut World, pad: &mut Pad) {
    let mut cur = 0;
    while choose(g, pad, &mut cur, w.party.len(), &mut |g, cur| fight::party(g, &w.party, cur, "Your kin. Pick one to train it or change its moves.")) {
        if friend(g, &mut w.party[cur], pad) { let k = w.party.remove(cur); w.party.insert(0, k); cur = 0; }
    }
}
/// All about one of them. True if it should go to the front.
#[inline(never)]
fn friend(g: &mut Gfx, k: &mut Kin, pad: &mut Pad) -> bool {
    const STATS: [&str; 4] = ["Train HP", "Train Attack", "Train Guard", "Train Speed"];
    let (known, mut cur, mut full) = (k.known(), 0, 99);
    while choose(g, pad, &mut cur, 5 + known.len(), &mut |g, cur| {
        let mut rows = Rows::default();
        rows.add("Walk in front", "");
        for (s, n) in STATS.iter().enumerate() { rows.add(n, &format!("+{}   {}", k.train[s], if s == 0 { k.max_hp() } else { k.stat(s - 1) })); }
        for m in &known { rows.add(MOVES[*m as usize].name, if k.moves.contains(m) { "in use" } else { "" }); }
        let left = format!("{} points to spend. Each makes this one part in a hundred better.", k.points_left());
        let tell = match cur { 0 => k.talent().info().1, 1..=4 => &left, _ if full == cur => "Four at a time. Take one out first.", _ => MOVES[known[cur - 5] as usize].desc };
        list(g, &format!("{} Lv{}, next in {} XP", k.name(), k.lvl, k.xp_need() - k.xp), &rows, cur, tell);
    }) {
        full = 99;
        match cur {
            0 => return true,
            1..=4 => if k.points_left() > 0 && k.train[cur - 1] < 20 {
                let was = k.max_hp();
                k.train[cur - 1] += 1;
                if k.alive() { k.hp += k.max_hp() - was; }
            },
            _ => {
                let m = known[cur - 5];
                if let Some(at) = k.moves.iter().position(|o| *o == m) {
                    // Whoever has nothing free to do couldn't do anything at all.
                    if k.moves.iter().enumerate().any(|(i, m)| i != at && MOVES[*m as usize].cost == 0 && MOVES[*m as usize].pow > 0) { k.moves.remove(at); }
                } else if k.moves.len() < 4 { k.moves.push(m); } else { full = cur; }
            }
        }
    }
    false
}

#[inline(never)]
fn bag(g: &mut Gfx, s: &mut World, pad: &mut Pad) {
    let mut cur = 0;
    loop {
        // What fights need is always listed, and heartstones once there is one.
        let have: Vec<usize> = (0..N_ITEMS).filter(|i| *i < N_BATTLE || s.bag[*i] > 0).collect();
        cur = cur.min(have.len() - 1);
        if !choose(g, pad, &mut cur, have.len(), &mut |g, cur| {
            let mut rows = Rows::default();
            for i in &have { rows.add(ITEMS[*i].name, &format!("x{}", s.bag[*i])); }
            list(g, "Bag", &rows, cur, ITEMS[have[cur]].desc);
        }) { return; }
        let (it, mut who) = (have[cur], 0);
        let title = format!("Use {} on whom?", ITEMS[it].name);
        while s.bag[it] > 0 && s.party.iter().any(|k| k.can_use(it)) && choose(g, pad, &mut who, s.party.len(), &mut |g, who| fight::party(g, &s.party, who, &title)) {
            if !s.party[who].can_use(it) { continue; }
            s.bag[it] -= 1;
            let k = &mut s.party[who];
            match k.species().alt.iter().find(|a| a.0 == it) { Some(&(_, to)) => k.blaze(to), None => k.apply(it) }
        }
    }
}

/// Which slot, and what is in it. Anything that would be lost is asked about first.
#[inline(never)]
fn pick(g: &mut Gfx, s: &Game, pad: &mut Pad, save: bool) -> Option<(usize, Slot)> {
    // Which slot the player has been warned about.
    let (mut cur, mut sure) = (if s.slot < 3 { s.slot } else { 0 }, 99);
    let all = slots();
    loop {
        if !choose(g, pad, &mut cur, 3, &mut |g, cur| {
            let mut rows = Rows::default();
            for (i, t) in all.iter().enumerate() {
                match t {
                    Slot::Empty => rows.add("Empty", ""),
                    Slot::Bad => rows.add("Can't be read", ""),
                    Slot::Good(b) => {
                        let mine = format!("{}{} coins", if i == s.slot { "this game, " } else { "" }, b.coins);
                        match b.party.first() { Some(k) => rows.kin(k, &mine), None => rows.add("No kin yet", &mine) }
                    }
                }
            }
            let note = match (save, sure == cur, &all[cur]) {
                (true, true, _) => "This replaces another game. Press again if you are sure.",
                (false, true, _) => "What you did since your last save will be forgotten. Press again if you are sure.",
                (true, ..) => "Save here?",
                (_, _, Slot::Empty) => "Begin a new game here.",
                (_, _, Slot::Bad) => "This save is damaged.",
                _ => "Go on from here?",
            };
            list(g, if save { "Save" } else { "Load" }, &rows, cur, note);
        }) { if sure == 99 { return None; } sure = 99; continue; }
        if !save && matches!(all[cur], Slot::Bad) { continue; }
        if sure == cur || save && (cur == s.slot || matches!(all[cur], Slot::Empty)) { return all.into_iter().nth(cur).map(|t| (cur, t)); }
        sure = cur;
    }
}
