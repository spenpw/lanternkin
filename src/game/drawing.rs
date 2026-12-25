//! Draws the world: ground, people, light and weather.

use crate::battle::arena::weather;
use crate::data::look;
use crate::data::{keeper, Look, Weather};
use crate::engine::gfx::{lerp, text_w, Canvas, Sprite, AMBER, CREAM, INK, PH, PW, RES, W};
use crate::features::{bicycle, candlewood, lessons, puzzle, rekindle, skills, village};
use crate::game::{Ev, Game, Mode};
use crate::world::maps::Thing;
use crate::world::maps::{delta, wild_tile, Biome, Ent, DOWN, F_BEACON, F_END, LEFT, WICK};
use crate::world::tiles;
use crate::world::tiles::P;
use crate::{kin, story};

impl Game {
    pub(super) fn draw(&mut self) {
        if !self.drawing {
            return;
        }
        let t = self.ticks;
        match std::mem::replace(&mut self.mode, Mode::World) {
            Mode::Title(c) => {
                self.draw_title(c);
                self.mode = Mode::Title(c);
            }
            Mode::Ending(e) => {
                self.draw_ending(e);
                self.mode = Mode::Ending(e);
            }
            Mode::Show(s, e) => {
                (s.draw)(self, e);
                self.mode = Mode::Show(s, e);
            }
            Mode::Play(a) => {
                let i = self.person(look::HERO);
                a.draw(&mut self.cv, &self.village, &self.people[i].1[2][0], t);
                self.mode = Mode::Play(a);
            }
            Mode::Wood(a) => {
                let i = self.person(look::HERO);
                candlewood::art::draw(&mut self.cv, &a, &self.wood, &self.people[i].1, t);
                self.mode = Mode::Wood(a);
            }
            Mode::Battle(a) => {
                a.draw(&mut self.cv, &self.bag, t);
                self.mode = Mode::Battle(a);
            }
            Mode::World => {
                self.draw_world();
                self.draw_menus();
                self.draw_dialog();
            }
        }
        if let Some((f, _)) = self.fade {
            self.cv.fade(0x120d24, 1.0 - (f - 16).abs() as f32 / 16.0);
        }
    }

    /// Hands the screen to something that also wants to read the game.
    pub(crate) fn lend(&mut self, f: impl FnOnce(&Game, &mut Canvas)) {
        let blank = Canvas { px: vec![], org: (0, 0) };
        let mut cv = std::mem::replace(&mut self.cv, blank);
        f(self, &mut cv);
        self.cv = cv;
    }

    /// Which conditional things are there, for the parts of the ground that change with them.
    fn changes(&self) -> u64 {
        self.m().ents.iter().fold(1, |h: u64, e| {
            if let Ent::If(w, ..) = &e.2 {
                h << 1 ^ h >> 60 ^ w.holds(&self.flags) as u64
            } else {
                h
            }
        })
    }

    /// The standing figure of someone, ready to blit at a tile's (-4, -9): front, back and side by three steps.
    pub fn figure(&mut self, l: Look) -> [[Sprite; 3]; 3] {
        let i = self.person(l);
        self.people[i].1.clone()
    }

    pub(crate) fn person(&mut self, l: Look) -> usize {
        if let Some(i) = self.people.iter().position(|p| p.0 == l) {
            return i;
        }
        self.people.push((l, tiles::person(l, l == look::HERO)));
        self.people.len() - 1
    }

    fn draw_world(&mut self) {
        let m = self.m();
        let key = (self.map, self.changes());
        if self.ground_map != key {
            self.ground = tiles::ground(m, &self.flags);
            self.ground_map = key;
            (self.props.grass, self.props.reeds) = (tiles::tuft(false, m.biome), tiles::tuft(true, m.biome));
        }
        let t = self.ticks as i32;
        let lerp = |a: (i32, i32), b: (i32, i32), k: i32| {
            (a.0 * P + (b.0 - a.0) * P * k / 48, a.1 * P + (b.1 - a.1) * P * k / 48)
        };
        let k = if self.prog > 0 { self.prog } else { 48 };
        let (px, py) = lerp(self.from, (self.x, self.y), k);
        let cam = |p: i32, span: i32, view: i32| {
            if span <= view {
                (span - view) / 2
            } else {
                (p - view / 2 + P / 2).clamp(0, span - view)
            }
        };
        let ahead = self.wheels.lead;
        let (cx, cy) = (cam(px + ahead.0 as i32, m.w() * P, PW), cam(py + ahead.1 as i32, m.h() * P, PH));
        self.cv.clear(if matches!(m.biome, Biome::Indoor | Biome::Tower | Biome::Cave) {
            0x1a1430
        } else {
            0x3f7a55
        });
        self.cv.org = (-cx, -cy);
        self.cv.blit(&self.ground[(t / 32 % 2) as usize], 0, 0, false);
        self.puzzle.draw_floor(&mut self.cv);
        self.draw_stones();
        self.draw_gathering((cx, cy), t);
        self.lend(|g, c| story::floor(g, c, t));

        enum D {
            Tree(usize),
            Lamp,
            Sign,
            Item,
            Beacon(bool),
            Crystal,
            Person(Look, u8, i32, bool),
            Kin(u16, u8, i32, bool),
            Fog,
            Boss,
            Great(u16),
            Mark(bool),
            Stall(usize, Look),
            Bunting(i32),
            Puzzle(puzzle::art::Thing),
            Thing(&'static Thing, (i32, i32)),
            Lesson(usize),
            Nook(skills::Thing, i32),
            Afloat,
            Relit,
            Rider,
            Bicycle,
        }
        let mut list: Vec<(i32, i32, i32, D)> = vec![]; // depth, x, y in real pixels
        for ty in (cy / P - 2)..=(cy + PH) / P + 2 {
            for tx in (cx / P - 2)..=(cx + PW) / P + 2 {
                let (x, y) = (tx * P, ty * P);
                match self.tile(self.map, tx, ty) {
                    'T' => list.push((
                        y,
                        x,
                        y,
                        D::Tree(crate::world::houses::region(m.biome).trees[(tiles::hash(tx, ty) % 4 == 0) as usize]),
                    )),
                    'L' => list.push((y, x, y, D::Lamp)),
                    '^' => list.push((y, x, y, D::Crystal)),
                    _ => {}
                }
                let Some(e) = self.here(self.map, tx, ty) else { continue };
                if let Ent::Thing(t) = e {
                    list.push((if t.solid { y } else { i32::MIN }, x, y, D::Thing(t, (tx, ty))));
                    continue;
                }
                if !self.present(e) {
                    continue;
                }
                if self.beckons(tx, ty) {
                    list.push((y + 1, x, y, D::Mark(false)));
                }
                let d = match *e {
                    Ent::Actor(l, d, _) => D::Person(l, d, 0, false),
                    Ent::Mist(..) => D::Fog,
                    Ent::Npc(l, d, _) | Ent::Pastime(_, l, d, _) | Ent::Later(_, l, d, _) => D::Person(l, d, 0, false),
                    Ent::Stall(i, l, _) if m.raw(tx - 1, ty) != m.raw(tx, ty) => D::Stall(i, l),
                    Ent::Host(l) | Ent::Shop(l) => D::Person(l, DOWN, 0, false),
                    Ent::Keeper(k, d) => {
                        if self.relit(k) {
                            list.push((y + 1, x, y, D::Relit));
                        }
                        D::Person(keeper(k).map_or(look::HERO, |k| k.look), d, 0, false)
                    }
                    Ent::Item(..) | Ent::Nook(_, skills::Thing::Find(_)) => D::Item,
                    Ent::Nook(_, t) => D::Nook(t, tiles::hash(tx, ty) as i32 & 63),
                    Ent::Sign(_) if self.tile(self.map, tx, ty) != 'r' => D::Sign,
                    Ent::Beacon(n) => D::Beacon(self.flags[F_BEACON + n]),
                    Ent::Starter(s) => D::Kin(s, DOWN, (t / 18 + tx) % 2, false),
                    Ent::Guardian(s, ..) => D::Great(s),
                    Ent::Trial => D::Person(look::INDIGO, DOWN, 0, false),
                    Ent::Asker(q, l, d) => {
                        let (a, b) = self.progress(q);
                        if self.quests[q].0 == 0 || (self.quests[q].0 == 1 && a >= b) {
                            list.push((y + 1, x, y, D::Mark(self.quests[q].0 == 1)));
                        }
                        D::Person(l, d, 0, false)
                    }
                    Ent::Fog(_) => D::Fog,
                    Ent::Boss if m.raw(tx - 1, ty) != '3' && m.raw(tx, ty + 1) == '3' => D::Boss,
                    _ => continue,
                };
                // Townsfolk turn to face you while you talk to them.
                let d = match d {
                    D::Person(l, _, a, b)
                        if self.dlg.is_some() && {
                            let (dx, dy) = delta(self.dir);
                            (self.x + dx, self.y + dy) == (tx, ty)
                        } =>
                    {
                        D::Person(l, self.dir ^ 1, a, b)
                    }
                    D::Person(l, d, a, b) if !matches!(e, Ent::Keeper(..)) => {
                        D::Person(l, self.heed(tx, ty).unwrap_or(d), a, b)
                    }
                    d => d,
                };
                list.push((y, x, y, d));
            }
        }
        for &(at, bx, by, n, f) in village::BUNTING {
            if at == self.map && self.flags[f] {
                list.push((by * P, bx * P, by * P, D::Bunting(n)));
            }
        }
        for (x, y, s) in lessons::standing(self.map, &self.lessons) {
            let facing = {
                let (dx, dy) = delta(self.dir);
                (self.x + dx, self.y + dy) == (x, y)
            };
            list.push((
                y * P,
                x * P,
                y * P,
                match s {
                    lessons::Spot::Scroll(i) => D::Lesson(i),
                    lessons::Spot::Tutor(i) => {
                        let t = &lessons::TUTORS[i];
                        D::Person(t.look, if facing && self.dlg.is_some() { self.dir ^ 1 } else { t.dir }, 0, false)
                    }
                },
            ));
        }
        for (x, y, s) in bicycle::standing(self.map, &self.flags) {
            let facing = {
                let (dx, dy) = delta(self.dir);
                (self.x + dx, self.y + dy) == (x, y)
            };
            let bicycle::Spot::Who(i) = s else {
                list.push((y * P, x * P, y * P, D::Bicycle));
                continue;
            };
            if self.wants_word(i) {
                list.push((y * P + 1, x * P, y * P, D::Mark(false)));
            }
            let f = &bicycle::FOLK[i];
            list.push((
                y * P,
                x * P,
                y * P,
                D::Person(
                    f.look,
                    if facing && self.dlg.is_some() {
                        self.dir ^ 1
                    } else {
                        self.heed(x, y).unwrap_or(f.dir)
                    },
                    0,
                    false,
                ),
            ));
        }
        list.extend(self.puzzle.standing(k).into_iter().map(|(depth, x, y, a)| (depth, x, y, D::Puzzle(a))));
        let stride = if self.prog > 0 && self.prog < 34 { 1 + self.step % 2 } else { 0 };
        if let Some(l) = self.party.first() {
            if ((self.tail.0, self.tail.1) != (self.x, self.y) || self.prog > 0)
                && !self.afloat()
                && !self.cycling()
                && self.tile(self.map, self.tail.0, self.tail.1) != '~'
            {
                let (fx, fy) = lerp(self.tail_from, (self.tail.0, self.tail.1), k);
                if (fx, fy) != (px, py) {
                    list.push((
                        fy - 1,
                        fx,
                        fy,
                        D::Kin(l.sp, self.tail.2, if self.prog > 0 { self.prog / 12 % 2 } else { t / 24 % 2 }, l.gild),
                    ));
                }
            }
        }
        list.push((
            py,
            px,
            py,
            if self.riding() {
                D::Afloat
            } else if self.cycling() {
                D::Rider
            } else {
                D::Person(look::HERO, self.dir, stride, true)
            },
        ));
        list.sort_by_key(|e| e.0);
        let lit = self.flags[m.lit_by];
        for (depth, x, y, d) in list {
            // Everything below is laid out relative to the tile's corner.
            self.cv.org = (x - cx, y - cy);
            let wave = x / RES;
            let (x, y) = (0, 0);
            match d {
                D::Tree(v) => {
                    self.cv.ellipse(x + 8, y + 14, 11, 4, INK, 0.25);
                    if depth > py {
                        self.cv.blit_thin(&self.props.tree[v], x - 12, y - 30, (px - cx + 16, py - cy + 6))
                    } else {
                        self.cv.blit(&self.props.tree[v], x - 12, y - 30, false)
                    }
                }
                D::Lamp => {
                    let on = lit || self.map == WICK;
                    self.cv.blit(&self.props.lamp[on as usize], x - 6, y - 13, false);
                    if on {
                        self.cv.ellipse(x + 8, y - 5, 11, 11, 0xffe08a, 0.22);
                    }
                }
                D::Crystal => self.cv.blit(&self.props.crystal, x - 3, y - 6, false),
                D::Sign => self.cv.blit(&self.props.sign, x - 2, y - 5, false),
                D::Item => {
                    self.cv.ellipse(x + 8, y + 13, 6, 2, INK, 0.25);
                    self.cv.blit(&self.props.item, x, y - ((t / 20) % 2), false);
                }
                D::Beacon(on) => {
                    let s = if on { 1 + (t / 10 % 2) as usize } else { 0 };
                    self.cv.blit(&self.props.beacon[s], x - 12, y - 25, false);
                    if on {
                        self.cv.ellipse(x + 8, y - 10, 30, 28, 0xffc860, 0.18);
                    }
                }
                D::Person(l, d, st, hero) => {
                    let i = self.person(l);
                    self.cv.ellipse(x + 8, y + 13, 6, 2, INK, 0.28);
                    let row = [0, 1, 2, 2][d as usize];
                    self.cv.blit(&self.people[i].1[row][st as usize], x - 4, y - 9, d == LEFT);
                    if hero {
                        let (lx, ly) = [(14, 6), (-1, 6), (0, 7), (12, 7)][d as usize];
                        self.cv.ellipse(x + lx + 1, y + ly + 2, 6, 6, 0xffe08a, 0.25);
                        let (gx, gy) = ((x + lx) * RES - 1, (y + ly) * RES);
                        self.cv.rounded(gx - 1, gy - 1, 10, 12, 3, INK);
                        self.cv.fine(gx + 1, gy - 4, 6, 3, INK);
                        self.cv.fine(gx + 1, gy + 1, 6, 8, 0xffc14d);
                        self.cv.fine(gx + 2, gy + 2, 4, 6, 0xfff6c0);
                        let under = self.tile(self.map, self.x, self.y);
                        if wild_tile(under) && self.prog == 0 {
                            let s = if under == 'n' { &self.props.reeds } else { &self.props.grass };
                            if under != 'u' {
                                let low = Sprite { w: P, h: 12, px: s.px[(P * 20) as usize..].to_vec() };
                                self.cv.blit(&low, x, y + 10, false);
                            }
                        }
                    }
                }
                D::Stall(i, l) => {
                    let p = self.person(l);
                    village::stall(&mut self.cv, &self.people[p].1[1][0], i, t);
                }
                D::Bunting(n) => village::bunting(&mut self.cv, n, t),
                D::Lesson(i) => lessons::draw_scroll(&mut self.cv, i, t),
                D::Puzzle(a) => self.puzzle.draw(&mut self.cv, a, k, t),
                D::Thing(a, at) => self.lend(|g, c| (a.draw)(g, c, at, t)),
                D::Nook(a, n) => crate::features::skills::art::snag(&mut self.cv, a, m.biome, t + n),
                D::Afloat => self.draw_afloat(t),
                D::Relit => rekindle::draw_mark(&mut self.cv, t),
                D::Rider => self.draw_rider(t),
                D::Bicycle => crate::features::bicycle::art::parked(&mut self.cv),
                D::Great(sp) => {
                    let bob = (t / 28) % 2;
                    self.cv.ellipse(x + 8, y + 13, 26, 9, 0xffe9a0, 0.16 + 0.05 * (t as f32 * 0.06).sin());
                    self.cv.ellipse(x + 8, y + 13, 16, 4, INK, 0.35);
                    self.cv.blit(&kin::art::sprite(sp as usize, 46), x - 15, y - 31 - bob, false);
                }
                D::Mark(ready) => {
                    let y = y - 25 - (t / 16) % 2;
                    let (gx, gy, c) = ((x + 2) * RES, y * RES, if ready { 0xffd86a } else { CREAM });
                    self.cv.rounded(gx - 2, gy - 2, 28, 28, 9, INK);
                    for i in 0..6 {
                        self.cv.fine(gx + 6 + i, gy + 25 + i, 12 - i * 2, 2, INK);
                    }
                    self.cv.rounded(gx, gy, 24, 24, 8, c);
                    for i in 0..4 {
                        self.cv.fine(gx + 8 + i, gy + 23 + i, 8 - i * 2, 2, c);
                    }
                    self.cv.text_flat(x + 8, y + 2, if ready { "?" } else { "!" }, 0x7a2f3a);
                }
                D::Kin(sp, d, bob, gild) => {
                    self.cv.ellipse(x + 8, y + 13, 7, 2, INK, 0.28);
                    self.cv.blit(&kin::art::finish(sp as usize, 24, gild), x - 4, y - 8 - bob, d == LEFT);
                }
                D::Fog => {
                    for i in 0..5 {
                        let a = t as f32 * 0.03 + i as f32 * 1.7 + wave as f32 * 0.1;
                        let (ox, oy) = ((a.cos() * 5.0) as i32, (a.sin() * 4.0) as i32 - i * 5);
                        self.cv.ellipse(
                            x + 8 + ox,
                            y + 10 + oy,
                            12,
                            8,
                            [0x8f97ba, 0xb4bad4, 0xd4d8ea, 0xa2a9c8, 0xc4c9de][i as usize],
                            0.8,
                        );
                    }
                }
                D::Boss => {
                    let bob = (t / 30) % 2;
                    self.cv.ellipse(x + 16, y + 47, 30, 6, INK, 0.5);
                    self.cv.blit(&kin::art::sprite(24, 60), x - 14, y - 10 + bob, false);
                }
            }
        }
        self.cv.org = (-cx, -cy);
        self.lend(|g, c| story::paint(g, c, t));
        self.cv.org = (0, 0);
        // Unlit regions stay cold and muted; a freshly lit beacon washes them with colour.
        let wash = match self.ev.front() {
            Some(Ev::Light(_, tt)) => Some(*tt),
            _ => None,
        };
        if !lit {
            self.cv.fade(0x5a6490, if m.biome == Biome::Marsh || m.biome == Biome::Tower { 0.42 } else { 0.30 });
        }
        self.puzzle.draw_light(&mut self.cv, (cx, cy), t);
        if m.dark {
            self.lamplight(
                px - cx + 16,
                py - cy + 12,
                if self.flags[F_END] && m.biome == Biome::Tower {
                    400.0
                } else {
                    self.lamp() + self.headlamp()
                },
            );
        }
        let sky = if m.biome == Biome::Marsh && lit {
            Weather::Clear
        } else {
            story::sky(self.map)
        };
        weather(&mut self.cv, sky, m.biome == Biome::Snow, t, PH);
        if let Some(tt) = wash {
            let k = 1.0 - ((tt - 60).abs() as f32 / 60.0).min(1.0);
            self.cv.fade(0xfff0c0, k);
        }
        if let Some(Ev::Emote(x, y, _)) = self.ev.front() {
            let (x, y) = ((x * P - cx) / RES, (y * P - cy) / RES - 24);
            self.cv.panel(x + 1, y, 14, 15);
            self.cv.text(x + 7, y + 3, "!", AMBER);
        }
        if let Some(Ev::Evolve(i, tt, to, stone)) = self.ev.front() {
            let (i, tt, to, stone) = (*i, *tt, *to, *stone);
            self.draw_evolve(i, tt, to, stone);
        }
        self.draw_skill(cx, cy);
        if self.banner > 0 && self.dlg.is_none() && self.menu.is_empty() {
            let y = -26 + (self.banner.min(130 - self.banner) * 3).min(32);
            let w = text_w(m.name) + 28;
            self.cv.panel(6, y, w, 22);
            self.cv.text(20, y + 6, m.name, CREAM);
        }
        if self.dlg.is_none() && self.menu.is_empty() {
            self.host.draw_failing(&mut self.cv);
            self.draw_wheels();
        }
        if self.toast.0 > 0 {
            let w = text_w(&self.toast.1) + 24;
            self.cv.panel(W - w - 6, 6, w, 22);
            let s = self.toast.1.clone();
            self.cv.text(W - w + 6, 12, &s, CREAM);
        }
    }

    fn lamplight(&mut self, lx: i32, ly: i32, r: f32) {
        const B: [f32; 16] = [0., 8., 2., 10., 12., 4., 14., 6., 3., 11., 1., 9., 15., 7., 13., 5.];
        let fl = (self.ticks as f32 * 0.09).sin() * 2.0;
        // Squared distances at which each dither cell steps down a shade, so the inner loop
        // needs only integer compares. This covers the whole screen every frame on handhelds.
        let r = r * RES as f32;
        let edge: [[i32; 4]; 16] = std::array::from_fn(|b| {
            std::array::from_fn(|q| {
                let d = ((q as f32 + 1.0 - B[b] / 16.0) / 5.5 + 0.5) * r - fl;
                (d * d) as i32
            })
        });
        let far = edge.iter().map(|e| e[3]).max().unwrap_or(0);
        for y in 0..PH {
            let dy2 = (y - ly) * (y - ly);
            let row = &mut self.cv.px[(y * PW) as usize..((y + 1) * PW) as usize];
            let cells = &edge[((y & 3) * 4) as usize..((y & 3) * 4 + 4) as usize];
            for (x, p) in row.iter_mut().enumerate() {
                let d2 = (x as i32 - lx) * (x as i32 - lx) + dy2;
                let (c, k) = if d2 >= far {
                    (0x140f2c, 220)
                } else {
                    let e = &cells[x & 3];
                    let q =
                        (d2 >= e[0]) as usize + (d2 >= e[1]) as usize + (d2 >= e[2]) as usize + (d2 >= e[3]) as usize;
                    [(0xffd070, 18), (0x140f2c, 60), (0x140f2c, 118), (0x140f2c, 172), (0x140f2c, 220)][q]
                };
                *p = 0xff000000 | lerp(*p & 0xffffff, c, k);
            }
        }
    }
}
