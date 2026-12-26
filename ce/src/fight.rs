//! Draws battles. What happens in them is up to the core, as on every other target.
use lanternkin_core::int::i32;
use crate::{buttons, paint::*, pics::Pic};
use alloc::{boxed::Box, format, string::String, vec::Vec};
use crate::screen::Gfx;
use ferrisce::{keypad as key, time};
use lanternkin_core::{battle::*, data::*, edition::LITE, font::{text_w, wrap}, stage::{Stage, Ui}, Pad};

extern "C" { fn zx0_Decompress(to: *mut u8, from: *const u8); }

const UP: [u8; 2] = [MINE, FOE];
const FEET: [(i32, i32); 2] = [(82, 176), (252, 134)];
/// Ten ways out from the middle, 64 long.
const ROUND: [(i32, i32); 10] = [(64, 0), (52, 38), (20, 61), (-20, 61), (-52, 38), (-64, 0), (-52, -38), (-20, -61), (20, -61), (52, -38)];

struct Show { pic: [Option<Pic>; 2], looks: [Option<(u16, bool)>; 2], tint: [(u16, u8); 2], sky: Option<Weather>, back: &'static [u8], land: Vec<u16>, t: i32, last: u32,
    boxes: [(Option<Told>, Stamp); 2],
    /// What the window at the bottom says on the hidden screen, and on the one being shown.
    foot: [Option<Foot>; 2],
}
/// All that a kin's window tells: who, HP, level, Focus, mood and glow.
type Told = (usize, i32, u8, i32, Status, i32);
/// What is open, the cursor, and how many letters of which turn are out.
type Foot = (Ui, usize, usize, usize);

/// Makes ready for a battle. Apart from `run`, so that what is only needed here doesn't stay on the stack.
#[inline(never)]
pub fn stage(sky: Weather, foe: Foe, mine: Vec<Kin>, theirs: Vec<Kin>) -> Box<Stage> { Box::new(Stage::new(Battle::under(&LITE, sky, foe, mine, theirs), false, |s| wrap(s, 296))) }

/// Fights to the end. False if the player switched the game off half-way.
#[inline(never)]
pub fn run(g: &mut Gfx, st: &mut Stage, back: usize, bag: &mut [i32; N_ITEMS], rng: &mut Rng) -> bool {
    let file = crate::archive::file(&format!("LKBACK{back}")).unwrap_or(&[0]);
    let (land, dots) = file[1..].split_at(file[0] as usize * 2);
    let land = land.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    let mut show = Box::new(Show { pic: [None, None], looks: [None; 2], tint: [(0, 0); 2], sky: None, back: dots, land, t: 0, last: 0, boxes: Default::default(), foot: [None; 2] });
    let mut pad = Pad::default();
    let (mut last, mut spare, mut dark) = (time::ticks(), 0, true);
    g.wait();
    show_colours(g);
    loop {
        let keys = key::scan();
        if keys.is_down(key::CLEAR) { return false; }
        // The rules run at sixty steps a second, however long a picture takes.
        let now = time::ticks();
        spare += (now.wrapping_sub(last)).min(time::HZ / 10) * 60;
        last = now;
        while spare >= time::HZ && !st.done {
            spare -= time::HZ;
            show.t += 1;
            pad.feed(buttons(&keys));
            st.tick(&pad, bag, rng, &mut |_| {});
        }
        if st.done { return true; }
        show.frame(g, st, bag, dark);
        dark = false;
    }
}
pub fn show_colours(g: &mut Gfx) {
    g.set_palette(&BASE, 0);
    g.set_palette(&windows(), NAVY);
}

impl Show {
    #[inline(never)]
    fn frame(&mut self, g: &mut Gfx, st: &Stage, bag: &[i32; N_ITEMS], first: bool) {
        // New faces take a moment to unpack, so do it before anything is drawn.
        for s in 0..2 {
            let looks = st.sh[s].looks;
            if self.looks[s] != Some(looks) {
                self.pic[s] = None;
                self.pic[s] = Pic::load("LKKIN", looks.0, UP[s] - 1, s == 1, looks.1);
                (self.looks[s], self.tint[s]) = (Some(looks), (0, 255));
            }
        }
        g.wait();
        // It is squeezed so well that unpacking it onto the screen takes no longer than copying it would.
        // SAFETY: the exporter squeezed the 180 rows above the window, and the screen has 240.
        if !self.back.is_empty() { unsafe { zx0_Decompress(g.hidden(), self.back.as_ptr()); } }
        self.colours(g, st, first);
        for s in [1, 0] { self.kin(g, st, s); }
        self.strike(g, st);
        self.lamp(g, st);
        self.weather(g, st.sky);
        if matches!(st.ui, Ui::Swap(_) | Ui::Target(_)) {
            let title = match st.ui { Ui::Swap(true) => String::from("Who shines next?"), Ui::Target(it) => format!("Use {} on whom?", ITEMS[it].name), _ => String::from("Swap with whom?") };
            party(g, &st.b.mine, st.cur, &title);
            self.foot[0] = None;
        } else {
            for s in 0..2 { self.status(g, st, s); }
            let now = (st.ui, st.cur, st.typed, st.msg.iter().map(|l| l.as_ptr() as usize + l.len()).sum());
            if self.foot[0] != Some(now) {
                if self.foot[0].is_none() { panel(g, 0, 180, 320, 60); } else { fill(g, 3, 183, 314, 54, NAVY); }
                match st.ui { Ui::Cmd => commands(g, st), Ui::Fight => moves(g, st), Ui::Bag => help(g, st), _ => message(g, st) }
                self.foot[0] = Some(now);
            }
            match st.ui { Ui::Fight => outlook(g, st), Ui::Bag => items(g, st, bag), _ => {} }
        }
        speed(g, &mut self.last);
        g.swap();
        self.foot.swap(0, 1);
    }

    /// Flashes, glows and weather are done by changing colours, not dots.
    #[inline(never)]
    fn colours(&mut self, g: &mut Gfx, st: &Stage, first: bool) {
        for s in 0..2 {
            let (o, Some(p)) = (&st.sh[s], &self.pic[s]) else { continue };
            let mut tint = (0x7fff, 0);
            if o.flash > 0 && o.flash / 3 % 2 == 0 { tint.1 = 24; }
            if o.aura.0 > 0 { tint = (rgb(o.aura.1), (19 * o.aura.0.min(24) / 24) as u8); }
            if let (Some((t, n, ok)), 1) = (st.lamp, s) {
                tint = (rgb(0xffe9a0), if t < 30 { 0 } else if ok && t > 40 + n as i32 * 32 { 29 } else { 11 + (t / 4 % 8 - 4).unsigned_abs() as u8 * 2 });
            }
            if o.sink > 0 { tint = (BASE[INK as usize], (o.sink + 2).min(26) as u8); }
            if tint != self.tint[s] {
                self.tint[s] = tint;
                let mut c = [0u16; 32];
                for (a, b) in c.iter_mut().zip(&p.pal) { *a = blend(*b, tint.0, tint.1); }
                g.set_palette(&c, UP[s]);
            }
        }
        if first || self.sky != Some(st.sky) {
            self.sky = Some(st.sky);
            let (to, k) = match st.sky { Weather::Clear => (0, 0), Weather::Sun => (0xfff0b0, 9), Weather::Rain => (0x4a5a80, 12), Weather::Gale => (0xdff4f0, 6), Weather::Fog => (0xc4c9de, 18) };
            let mut c = [0u16; 76];
            for (a, b) in c.iter_mut().zip(&self.land) { *a = blend(*b, rgb(to), k); }
            g.set_palette(&c, LAND);
        }
    }

    #[inline(never)]
    fn kin(&mut self, g: &mut Gfx, st: &Stage, s: usize) {
        let (o, Some(p)) = (&st.sh[s], &mut self.pic[s]) else { return };
        if !o.vis { return; }
        let (n, dir, (cx, by)) = (p.height(), if s == 0 { 1 } else { -1 }, FEET[s]);
        let lunge = 64 * o.lunge * (14 - o.lunge) / 196;
        let shake = if o.flash > 0 { o.flash % 4 - 2 } else { 0 };
        let bob = (o.sink == 0 && (self.t / 24 + s as i32) % 2 == 0) as i32;
        let (x, y) = (cx - p.width() / 2 + dir * lunge + shake - o.enter * 6 * dir, by - n + bob);
        let rows = if o.sink > 0 { n - o.sink * 3 } else { n };
        p.draw(g, x, y + n - rows, rows);
    }
    #[inline(never)]
    fn status(&mut self, g: &mut Gfx, st: &Stage, s: usize) {
        let o = &st.sh[s];
        if !o.vis { return; }
        let k = st.kin(s);
        let (x, y, w, h) = if s == 0 { (172, 132, 144, 45) } else { (6, 8, 144, 38) };
        // Whatever is above nothing at all shows as at least one.
        let (hp, xp) = (if o.hp > 0.0 { (o.hp + 0.5).max(1.0) as i32 } else { 0 }, (o.xp * 126.0) as i32);
        let now = (o.at, hp, o.lvl, o.focus, o.mood, xp);
        let (told, stamp) = &mut self.boxes[s];
        if *told == Some(now) { return stamp.draw(g); }
        *told = Some(now);
        panel(g, x, y, w, h);
        text(g, x + 8, y + 5, k.name(), CREAM);
        text_right(g, x + w - 8, y + 5, &format!("Lv{}", o.lvl), AMBER);
        life(g, x + 9, y + 19, w - 18, hp, k.max_hp());
        for i in 0..6 { pips(g, x + 11 + i * 8, y + 30, if i < o.focus { AMBER } else { TROUGH }); }
        if o.mood != Status::Fine { text_right(g, x + w - 8, y + 26, o.mood.tag(), mood(o.mood)); }
        else if s == 0 { text_right(g, x + w - 8, y + 26, &format!("{hp}/{}", k.max_hp()), CREAM); }
        else { types(g, x + w - 8, y + 26, k.species(), true); }
        if s == 0 { bar(g, x + 9, y + 38, w - 18, xp, 126, SKY); }
        stamp.keep(g, x as usize, y as usize, w as usize, h as usize);
    }
    #[inline(never)]
    fn strike(&self, g: &mut Gfx, st: &Stage) {
        let (k, s, ty) = st.strike;
        if k <= 0 { return; }
        let (cx, cy) = if s == 0 { (82, 136) } else { (252, 96) };
        let r = 20 - k;
        for (dx, dy) in ROUND {
            let (x, y) = (cx + dx * r * 2 / 64, cy + dy * r * 9 / 320);
            g.set_color(INK);
            g.fill_circle(x as _, y as _, 3 + k as i32 / 6);
            g.set_color(hue(ty));
            g.fill_circle(x as _, y as _, 2 + k as i32 / 6);
        }
    }
    #[inline(never)]
    fn lamp(&self, g: &mut Gfx, st: &Stage) {
        let Some((t, ..)) = st.lamp else { return };
        let q = t.min(30);
        let (x, y) = (90 + 110 * q / 30, 120 - 160 * q * (30 - q) / 900);
        g.set_color(LIGHT);
        for r in [13, 15 + (t / 6 % 3) as u16] { g.line(x - r as i32, y, x - r as i32 - 4, y); g.line(x + r as i32, y, x + r as i32 + 4, y); g.line(x, y - r as i32, x, y - r as i32 - 4); }
        fill(g, x - 3, y - 11, 7, 2, INK);
        fill(g, x - 7, y - 9, 14, 18, INK);
        fill(g, x - 6, y - 8, 12, 16, LAMP);
        fill(g, x - 4, y - 6, 8, 12, AMBER);
        fill(g, x - 2, y - 4, 4, 8, CREAM);
    }
    #[inline(never)]
    fn weather(&self, g: &mut Gfx, sky: Weather) {
        let t = self.t;
        match sky {
            Weather::Rain => { g.set_color(SKY); for i in 0..26 { let (x, y) = ((i * 97 - t * 2).rem_euclid(320), (i * 61 + t * (6 + i % 3)).rem_euclid(172)); g.line(x, y, x - 2, y + 6); } }
            Weather::Gale => { g.set_color(CREAM); for i in 0..9 { let x = (i * 131 + t * (5 + i % 3)).rem_euclid(420) - 90; fill(g, x, (i * 53 + 17) % 170, 26 + i % 4 * 12, 1, CREAM); } }
            Weather::Sun => { for i in 0..12 { fill(g, (i * 57 + t / 6).rem_euclid(320), (i * 37 + t / 3).rem_euclid(172), 2, 2, LIGHT); } }
            _ => {}
        }
        if sky != Weather::Clear { let w = text_w(sky.name()) + 16; panel(g, 314 - w, 8, w, 20); text(g, 322 - w, 13, sky.name(), CREAM); }
    }
}

#[inline(never)]
fn pips(g: &mut Gfx, x: i32, y: i32, c: u8) { fill(g, x - 1, y - 3, 3, 7, INK); fill(g, x - 3, y - 1, 7, 3, INK); fill(g, x - 2, y - 2, 5, 5, INK); fill(g, x - 1, y - 2, 3, 5, c); fill(g, x - 2, y - 1, 5, 3, c); }
fn mood(s: Status) -> u8 { match s { Status::Scorch => hue(Ty::Ember), Status::Chill => SKY, Status::Daze => hue(Ty::Spark), _ => DIM } }
#[inline(never)]
fn types(g: &mut Gfx, x: i32, y: i32, s: &Species, right: bool) {
    let w = text_w(s.ty.name()) + s.ty2.map_or(0, |t| 8 + text_w(t.name()));
    let x = if right { x - w } else { x };
    text(g, x, y, s.ty.name(), hue(s.ty));
    if let Some(t) = s.ty2 { let x = x + text_w(s.ty.name()); text(g, x + 2, y, "/", DIM); text(g, x + 8, y, t.name(), hue(t)); }
}

#[inline(never)]
fn message(g: &mut Gfx, st: &Stage) {
    let mut left = st.typed;
    for (i, l) in st.msg.iter().take(3).enumerate() {
        let n = l.len().min(left);
        left -= n;
        text(g, 12, 190 + i as i32 * 15, l.get(..n).unwrap_or(l), CREAM);
    }
}
#[inline(never)]
fn commands(g: &mut Gfx, st: &Stage) {
    text(g, 12, 190, "What will", DIM);
    text(g, 12, 205, &format!("{} do?", st.b.kin(0).name()), CREAM);
    for (i, n) in ["Fight", "Brace", "Bag", "Kin", "Flee"].iter().enumerate() {
        let (x, y, on) = (136 + (i as i32 % 3) * 60, 192 + (i as i32 / 3) * 20, i == st.cur);
        if on { fill(g, x - 4, y - 4, 56, 17, PICK); text(g, x, y, ">", AMBER); }
        text(g, x + 9, y, n, if on { CREAM } else { DIM });
    }
}
#[inline(never)]
fn moves(g: &mut Gfx, st: &Stage) {
    let k = st.b.kin(0);
    for (i, &mi) in k.moves.iter().enumerate() {
        let m = &MOVES[mi as usize];
        let (x, y) = (8 + (i as i32 % 2) * 153, 185 + (i as i32 / 2) * 17);
        if i == st.cur { fill(g, x, y - 1, 150, 16, PICK); }
        fill(g, x + 3, y + 1, 8, 12, INK);
        fill(g, x + 4, y + 2, 6, 10, hue(m.ty));
        text(g, x + 14, y + 2, m.name, if st.b.affordable(0, i) { CREAM } else { GREY });
        for f in 0..st.b.cost(0, m) { pips(g, x + 143 - f * 8, y + 7, if f < st.b.side[0].focus { AMBER } else { RED }); }
    }
    let Some(m) = k.moves.get(st.cur).map(|m| &MOVES[*m as usize]) else { return };
    text(g, 12, 222, m.desc, DIM);
    if m.pow > 0 { text_right(g, 310, 222, &format!("Pow {}", m.pow), AMBER); }
}
/// How the chosen move will land: the match-up, a status reaction, and the weather.
#[inline(never)]
fn outlook(g: &mut Gfx, st: &Stage) {
    let Some(m) = st.b.kin(0).moves.get(st.cur).map(|m| &MOVES[*m as usize]).filter(|m| m.pow > 0) else { return };
    let foe = st.b.kin(1);
    let (e, sky) = (foe.species().takes(m.ty), st.b.sky.boost(m.ty));
    let mut tag: Vec<&str> = Vec::new();
    if e > 1.0 { tag.push("Strong match-up") } else if e < 1.0 { tag.push("Weak match-up") }
    if reaction(foe.status, m.ty).is_some() { tag.push("Reaction!") }
    if sky > 1.0 { tag.push("Weather helps") } else if sky < 1.0 { tag.push("Weather hurts") }
    if tag.is_empty() { return; }
    let mut s = String::from(tag[0]);
    for t in &tag[1..] { s.push_str(", "); s.push_str(t); }
    panel(g, 2, 161, text_w(&s) + 16, 19);
    text(g, 10, 166, &s, if e > 1.0 || (e == 1.0 && tag[0] != "Weather hurts") { AMBER } else { DIM });
}
#[inline(never)]
fn items(g: &mut Gfx, st: &Stage, bag: &[i32; N_ITEMS]) {
    panel(g, 150, 66, 166, 112);
    for (i, it) in ITEMS.iter().enumerate().take(N_BATTLE) {
        let y = 74 + i as i32 * 16;
        if i == st.cur { fill(g, 155, y - 2, 156, 15, PICK); }
        text(g, 162, y, it.name, if bag[i] > 0 { CREAM } else { GREY });
        text_right(g, 306, y, &format!("x{}", bag[i]), AMBER);
    }
}
#[inline(never)]
fn help(g: &mut Gfx, st: &Stage) { for (i, l) in wrap(ITEMS[st.cur].desc, 296).iter().enumerate() { text(g, 12, 190 + i as i32 * 15, l, CREAM); } }
#[inline(never)]
pub fn party(g: &mut Gfx, list: &[Kin], cur: usize, title: &str) {
    g.fill_screen(TROUGH);
    text(g, 12, 8, title, AMBER);
    for (i, k) in list.iter().enumerate() {
        let y = 24 + i as i32 * 35;
        panel(g, 8, y, 304, 34);
        if i == cur { fill(g, 12, y + 4, 296, 26, PICK); }
        text(g, 18, y + 6, k.name(), CREAM);
        types(g, 18, y + 19, k.species(), false);
        text(g, 136, y + 6, &format!("Lv{}", k.lvl), AMBER);
        if k.alive() { text(g, 136, y + 19, k.status.tag(), mood(k.status)); } else { text(g, 136, y + 19, "GUTTERED", RED); }
        life(g, 204, y + 10, 94, k.hp, k.max_hp());
        text_right(g, 299, y + 19, &format!("{}/{}", k.hp, k.max_hp()), CREAM);
    }
}
