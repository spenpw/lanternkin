//! How field skills look: hedges, cracked rocks and deep dark, riding a kin over water, and the flight between
//! villages.
use crate::data::look;
use crate::engine::gfx::*;
use crate::features::skills::*;
use crate::features::skills::{Act, Thing};
use crate::game::{Event, Game};
use crate::kin;
use crate::world::houses::region;
use crate::world::maps::*;
use crate::world::tiles::{self, hash, P};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

fn painted(skill: usize, biome: Biome) -> Rc<Sprite> {
    thread_local!(static C: RefCell<HashMap<(usize, u8), Rc<Sprite>>> = RefCell::new(HashMap::new()));
    C.with(|c| {
        c.borrow_mut()
            .entry((skill, biome as u8))
            .or_insert_with(|| Rc::new(if skill == PRUNE { brambles(biome) } else { cracked(biome) }))
            .clone()
    })
}

/// A thicket of arching canes with thorns and a few stubborn flowers.
pub(super) fn brambles(biome: Biome) -> Sprite {
    use S::*;
    let leaf = region(biome).tall;
    let pal = [
        mix(leaf[0], INK, 0.25),
        leaf[1],
        0x7a4a44,
        if biome == Biome::Snow { 0xf4faff } else { 0xf08fb0 },
        0xffe9a0,
        leaf[2],
    ];
    let mut v = vec![];
    for (x, y, r) in
        [(5.5, 16., 5.), (18.5, 16., 5.), (12., 17., 6.), (7.5, 10., 4.8), (16.5, 9.5, 4.8), (12., 6.5, 4.6)]
    {
        v.push(E(x, y, r, r * 0.86, 0., 0));
    }
    for (x, y, r) in [(4.5, 14.5, 2.6), (12., 15., 3.2), (19., 14., 2.7), (8., 8.6, 2.6), (15.8, 7.6, 2.6)] {
        v.push(M(x, y, r, r * 0.7, -20., 1));
    }

    // Canes, looping over the leaves.
    for c in [
        [(1.5, 20.5), (3.5, 11.), (9., 7.5), (13.5, 13.)],
        [(22.5, 20.5), (20.5, 10.), (14.5, 5.), (9., 11.)],
        [(6., 21.), (9., 14.5), (15.5, 13.), (18., 20.5)],
    ] {
        for w in c.windows(2) {
            v.push(L(w[0].0, w[0].1, 0.75, w[1].0, w[1].1, 0.65, 2));
        }
    }
    for (x, y) in [(6.2, 12.4), (17., 11.), (12.4, 18.2), (19.6, 17.6)] {
        v.push(E(x, y, 1.7, 1.6, 0., 3));
        v.push(M(x, y, 0.6, 0.6, 0., 4));
    }
    let mut p = Painter::new(24 * RES, 24.0, &pal);
    p.draw(&v);
    let mut s = p.finish();
    for (x, y) in [(5, 14), (12, 8), (29, 12), (39, 19), (34, 31), (12, 36), (22, 27)] {
        for k in 0..3 {
            tiles::put(&mut s, x + k, y - k, 0xf4e6d0);
        }
    }
    s
}

/// A block of the local stone, split down the middle.
pub(super) fn cracked(biome: Biome) -> Sprite {
    use S::*;
    let base = match biome {
        Biome::Cave | Biome::Deep => 0x9a8db0,
        Biome::Ash => 0x9a6a62,
        Biome::Foundry => 0xb08a70,
        Biome::Fell => 0xb0b6c4,
        Biome::Shore => 0xc4b49c,
        Biome::Strand => 0xa4acb8,
        Biome::Desert => 0xcf8460,
        _ => 0xb8a49a,
    };
    let mut p = Painter::new(24 * RES, 24.0, &[base, mix(base, INK, 0.35), ramp(base, 3)]);
    p.draw(&[
        P(&[(2., 21.), (1.5, 11.), (6., 4.5), (14., 3.), (21., 7.5), (22.5, 21.)], 0),
        M(7.5, 9., 3.4, 1.8, -35., 2),
        M(17.5, 17., 3., 2., 15., 1),
    ]);
    let mut s = p.finish();
    let mut line = |pts: &[(i32, i32)], wide: i32| {
        for w in pts.windows(2) {
            let n = (w[1].0 - w[0].0).abs().max((w[1].1 - w[0].1).abs()).max(1);
            for i in 0..=n {
                let (x, y) = (w[0].0 + (w[1].0 - w[0].0) * i / n, w[0].1 + (w[1].1 - w[0].1) * i / n);
                for k in 0..wide {
                    tiles::put(&mut s, x + k, y, 0x2a1f38);
                }
                tiles::put(&mut s, x + wide, y, ramp(base, 4));
            }
        }
    };
    line(&[(26, 8), (21, 15), (27, 22), (20, 30), (25, 41)], 3);
    line(&[(27, 22), (35, 25), (39, 32)], 2);
    line(&[(21, 15), (13, 19), (10, 27)], 2);
    s
}

/// Something in the way, with the origin at its tile.
pub fn snag(c: &mut Canvas, a: Thing, biome: Biome, t: i32) {
    let Thing::Snag(k) = a else { return };
    if k != SHINE {
        c.ellipse(8, 14, 10, 3, INK, 0.3);
        return c.blit(&painted(k, biome), -4, -7, false);
    }

    // Old dark, breathing, with somebody small looking out of it now and then.
    for i in 0..9 {
        let a = t as f32 * 0.021 + i as f32 * 2.3;
        let (x, y) = (8 + (a.cos() * 5.0) as i32, 5 + ((a * 1.3).sin() * 5.0) as i32 - i % 3);
        c.ellipse(x, y, 8 - i % 3, 7 - i % 2, [0x2a1f4a, 0x1a1236, 0x0c0820][i as usize % 3], 0.62);
    }
    for i in 0..3 {
        let a = t as f32 * 0.03 + i as f32 * 2.1;
        c.ellipse(8 + (a.cos() * 9.0) as i32, 5 + (a.sin() * 8.0) as i32, 3, 2, 0x6a58a8, 0.35);
    }
    if t / 6 % 24 > 3 {
        for x in [10, 19] {
            c.rounded(x, 8, 5, 7, 2, 0xffe9a0);
            c.fine(x + 2, 10, 2, 4, 0x2a1f38);
        }
    }
}

pub fn hint(c: &mut Canvas, s: &str) {
    let w = text_w(s) + 34;
    c.panel(W - w - 5, 4, w, 20);
    wing(c, (W - w + 6) * RES, 9 * RES);
    c.text(W - w + 18, 9, s, AMBER);
}

pub(super) fn wing(c: &mut Canvas, x: i32, y: i32) {
    for (i, w) in [(0, 18), (1, 17), (2, 13), (3, 9)] {
        c.fine(x + i * 2, y + 4 + i * 4, w, 3, if i == 0 { 0xffffff } else { 0xcfe8ee });
    }
}

/// Where a rider sits on a kin's picture: how far down its back is, in logical pixels.
fn seat(sprite: &Sprite) -> i32 {
    let mut tops: Vec<i32> = (sprite.w * 30 / 100..sprite.w * 54 / 100)
        .map(|x| (0..sprite.h).find(|y| sprite.px[(y * sprite.w + x) as usize] != 0).unwrap_or(sprite.h / 2))
        .collect();
    tops.sort();
    (tops[tops.len() / 2]).clamp(sprite.h / 8, sprite.h * 6 / 10) / RES
}

impl Game {
    /// Whether the hero is drawn on the water: half-way through a step, whichever tile is nearer.
    pub(crate) fn riding(&self) -> bool {
        if self.stride > 0 && self.stride < 24 {
            self.wet(self.map, self.from.0, self.from.1)
        } else {
            self.afloat()
        }
    }

    /// The hero on a kin's back, or on a log if there is nobody to carry them. Origin at the tile.
    pub(crate) fn draw_afloat(&mut self, t: i32) {
        let bob = ((t as f32 * 0.07).sin() * 1.4).round() as i32;
        let (flip, dir) = (self.dir == LEFT, [0usize, 1, 2, 2][self.dir as usize & 3]);
        let hero = self.person(look::HERO);
        let c = &mut self.canvas;
        let ferry = (0..self.party.len())
            .filter(|&i| suits(self.party[i].kind as usize, SWIM))
            .max_by_key(|&i| self.party[i].alive());
        let line = 13;
        // Rings spreading from the waterline, under everything.
        for k in 0..3 {
            let g = (t / 3 + k * 9) % 27;
            ring(c, 16, line * RES, 26 + g, 7 + g / 4, 0xd6f2f2, 150 - g * 5);
        }
        c.ellipse(8, line, 14, 4, 0x24507f, 0.55);
        let rider = |c: &mut Canvas, me: &Sprite, x: i32, y: i32| {
            c.blit_fx(me, x, y, flip, INK, 0.0, 19);
            let lx = if flip { x + 1 } else { x + 20 };
            c.ellipse(lx, y + 15, 6, 6, 0xffe08a, 0.25);
            c.rounded(lx * RES - 4, (y + 12) * RES, 10, 12, 3, INK);
            c.fine(lx * RES - 2, (y + 12) * RES + 2, 6, 8, 0xffc14d);
            c.fine(lx * RES - 1, (y + 12) * RES + 3, 4, 6, 0xfff6c0);
        };
        let me = &self.people[hero].1[dir][0];
        if let Some(i) = ferry {
            let k = &self.party[i];
            const N: i32 = 38;
            let s = kin::art::finish(k.kind as usize, N, k.gild);
            let top = line + 4 - N * 78 / 100 + bob;
            rider(c, me, if flip { 0 } else { -8 }, top + seat(&s) - 14);
            c.blit_fx(&s, 8 - N / 2, top, flip, INK, 0.0, N * 78 / 100 + 1 - bob);
        } else {
            rider(c, me, -4, line - 19 + bob);
            let y = (line - 3 + bob) * RES;
            c.rounded(-14, y - 1, 60, 15, 7, INK);
            c.rounded(-12, y + 1, 56, 11, 5, 0x9a6a48);
            c.fine(-6, y + 2, 42, 2, 0xc89468);
            c.fine(-2, y + 7, 22, 1, 0x6d4a35);
            c.rounded(35, y + 1, 9, 11, 4, 0xd8b080);
            c.rounded(38, y + 4, 4, 5, 2, 0x9a6a48);
            c.fine(4, y - 5, 2, 6, 0x6d4a35);
            c.rounded(3, y - 9, 7, 5, 2, 0x6fb35a);
        }
        // The near lip of the water, in front of whoever is swimming.
        for x in -22..=22i32 {
            let y = (line + 1) * RES + 4 - x * x / 90 + ((x + t / 2).rem_euclid(9) == 0) as i32;
            c.blend_dot(16 + x, y, 0xffffff, 200);
            c.blend_dot(16 + x, y + 1, 0x8acce4, 220);
            c.blend_dot(16 + x, y + 2, 0x4a90c8, 200);
        }
    }

    /// Whatever a skill is doing just now, over the finished picture of the place.
    pub(crate) fn draw_skill(&mut self, t0: i32) {
        let corner = std::mem::take(&mut self.canvas.org);
        self.skill_scene((-corner.0, -corner.1), t0);
        self.canvas.org = corner;
    }

    fn skill_scene(&mut self, camera: (i32, i32), t0: i32) {
        match self.events.front() {
            Some(&Event::Skill(Act::Clear(id, at, who, t))) => self.draw_clearing(id, at, who, t, camera),
            Some(&Event::Skill(Act::Demo(kind, skill, at, t))) if t > 0 => self.draw_demo(kind, skill, at, t, camera),
            Some(&Event::Skill(Act::Fly(to, who, t))) => {
                let hero = self.person(look::HERO);
                let k = &self.party[who.min(self.party.len() - 1)];
                let s = kin::art::finish(k.kind as usize, 96, k.gild);
                draw_flight(&mut self.canvas, &s, &self.people[hero].1[2][0], t, t0);
                self.canvas.panel(0, 206, W, 34);
                self.canvas.text_center(160, 218, &format!("{} carries you to {}.", k.name(), MAPS[to].name), CREAM);
            }
            _ => {}
        }
    }

    fn draw_clearing(&mut self, id: usize, at: (i32, i32), who: Option<usize>, t: i32, cam: (i32, i32)) {
        let Some(&Entity::Nook(_, Thing::Snag(skill))) = self.this_map().ent(at.0, at.1) else {
            return;
        };
        let biome = self.this_map().biome;
        let c = &mut self.canvas;
        let (dx, dy) = ((at.0 - self.x) * P, (at.1 - self.y) * P);
        if let Some(k) = who.and_then(|i| self.party.get(i)) {
            // Out in one hop, a push, and back again.
            let go = if t < SMASH {
                t as f32 / SMASH as f32
            } else {
                1.0 - (t - SMASH) as f32 / 26.0
            }
            .clamp(0.0, 1.0);
            c.org = (
                self.x * P - cam.0 + (dx as f32 * go * 0.62) as i32,
                self.y * P - cam.1 + (dy as f32 * go * 0.62) as i32 - ((go * std::f32::consts::PI).sin() * 26.0) as i32,
            );
            if t < SMASH + 24 {
                c.ellipse(8, 14, 8, 2, INK, 0.25);
                c.blit(&kin::art::finish(k.kind as usize, 30, k.gild), -7, -14, dx < 0);
            }
        }
        // Whatever shares its number goes with it.
        let all = |y: i32, r: &str| {
            r.chars()
                .enumerate()
                .filter(|q| q.1 == self.this_map().raw(at.0, at.1))
                .map(|q| (q.0 as i32, y))
                .collect::<Vec<_>>()
        };
        for (x, y) in self.this_map().rows.iter().enumerate().flat_map(|(y, r)| all(y as i32, r)).collect::<Vec<_>>() {
            self.canvas.org = (x * P - cam.0, y * P - cam.1);
            burst(&mut self.canvas, skill, biome, id as i32 + x * 7 + y * 5 - at.0 * 7 - at.1 * 5, t);
        }
        self.canvas.org = (0, 0);
    }

    /// A Warden's kin hops out beside them and shows how it is done.
    fn draw_demo(&mut self, kind: u16, skill: usize, [from, to]: [(i32, i32); 2], t: i32, cam: (i32, i32)) {
        let biome = self.this_map().biome;
        let c = &mut self.canvas;
        let (dx, dy) = ((to.0 - from.0) * P, (to.1 - from.1) * P);
        let ease = |a: i32, b: i32| {
            let u = ((t - a) as f32 / (b - a) as f32).clamp(0.0, 1.0);
            u * u * (3.0 - 2.0 * u)
        };
        let snag_there = skill <= CRUMBLE;
        c.org = (to.0 * P - cam.0, to.1 * P - cam.1);
        if snag_there && t < SMASH {
            snag(c, Thing::Snag(skill), biome, t);
        }
        // Snags are pushed from the Warden's side; anything else happens out on the spot itself.
        let reach = if snag_there { 0.45 } else { 1.0 };
        let go = if t < SMASH { ease(0, SMASH) } else { 1.0 - ease(62, 82) };
        let hop = ((go * std::f32::consts::PI).sin() * 24.0) as i32;
        let up = if skill == FLY {
            ((ease(SMASH, 42) - ease(46, 66)) * 72.0) as i32 + if t > SMASH && t < 66 { (t / 5 % 2) * 4 } else { 0 }
        } else {
            0
        };
        let (kx, ky) = (
            from.0 * P - cam.0 + (dx as f32 * go * reach) as i32,
            from.1 * P - cam.1 + (dy as f32 * go * reach) as i32,
        );
        let wading = skill == SWIM && (SMASH..62).contains(&t);
        c.org = (kx, ky);
        if wading {
            for k in 0..3 {
                let g = (t + k * 9) % 27;
                ring(c, 16, 27, 20 + g, 6 + g / 4, 0xd6f2f2, 190 - g * 6);
            }
            c.ellipse(8, 13, 13, 4, 0x4a90c8, 0.75);
        } else {
            c.ellipse(8, 14, 8 - up / 14, 2, INK, 0.25);
        }
        c.org = (kx, ky - hop - up);
        let s = kin::art::finish(kind as usize, 30, false);
        let bob = if wading { 3 + (t / 9 % 2) } else { 0 };
        c.blit_fx(&s, -7, -14 + bob, dx < 0, INK, 0.0, if wading { 27 - bob } else { 30 });
        c.org = (to.0 * P - cam.0, to.1 * P - cam.1);
        if snag_there {
            burst(c, skill, biome, 11, t);
        } else if skill == SWIM && (SMASH..SMASH + 20).contains(&t) {
            let u = t - SMASH;
            for i in 0..9 {
                let a = i as f32 * 0.7 - 2.8;
                c.rounded(16 + (a * u as f32 * 0.9) as i32, 24 - u * 3 + u * u / 6, 5, 5, 2, 0xd6f2f2);
            }
        }
        c.org = (0, 0);
    }
}

/// What is left of a snag as it goes. The origin is at its tile.
fn burst(c: &mut Canvas, skill: usize, biome: Biome, id: i32, t: i32) {
    if skill == SHINE && t > SMASH / 2 {
        let g = t - SMASH / 2;
        c.ellipse(8, 5, 6 + g, 6 + g, 0xffe9a0, (0.5 - g as f32 * 0.013).max(0.0));
        for i in 0..10 {
            let a = i as f32 * 0.628 + 0.2;
            let r = g as f32 * 1.6;
            c.rounded(
                16 + (a.cos() * r) as i32 - 2,
                12 + (a.sin() * r) as i32 - 2,
                5,
                5,
                2,
                if i % 2 == 0 { 0xffffff } else { 0xffe08a },
            );
        }
    } else if t >= SMASH {
        let u = t - SMASH;
        let col = if skill == PRUNE {
            region(biome).tall
        } else {
            [0x8a7f98, 0xb0a4b8, 0x6a5f78, 0xd0c4d4]
        };
        for i in 0..26i32 {
            let h = hash(id * 31 + i, 5) as i32 & 0xffff;
            let (vx, vy) = ((h % 90 - 45) as f32 / 14.0, -((h >> 6) % 60) as f32 / 13.0 - 1.0);
            let (x, y) = (16.0 + vx * u as f32, 8.0 + (h % 17) as f32 + vy * u as f32 + 0.16 * (u * u) as f32);
            let n = 3 + h % 6 - u / 9;
            if n > 0 && y < 44.0 {
                c.rounded(x as i32 - 1, y as i32 - 1, n + 2, n + 2, 2, INK);
                c.rounded(x as i32, y as i32, n, n, 2, col[i as usize % 4]);
            }
        }
        if u < 14 {
            c.ellipse(8, 8, 8 + u, 5 + u / 2, 0xf4ecd8, 0.4 - u as f32 * 0.028);
        }
    }
}

/// The snapped ends of the causeway: splintered planks over the water, and a post either side.
pub fn stumps(_: &Game, c: &mut Canvas, at: (i32, i32), _: i32) {
    let north = MAPS[MARSH].tile(at.0, at.1 + 1) == '=';
    let left = MAPS[MARSH].raw(at.0 + 1, at.1) == MAPS[MARSH].raw(at.0, at.1);
    for i in 0..4 {
        let (x, n) = (i * 8, 8 + (hash(at.0 * 4 + i, at.1) % 14) as i32);
        let y = if north { 30 } else { 2 - n };
        c.fine(x, y, 7, n, 0x9a6a48);
        c.fine(x, y, 2, n, 0xc89468);
        c.fine(x + 7, y, 1, n, 0x6d4a35);
        let tip = if north { y + n } else { y - 3 };
        c.fine(x + 1, tip, 3, 3, 0xb98258);
    }
    let (px, py) = (if left { -6 } else { 28 }, if north { 26 } else { -14 });
    c.rounded(px, py, 9, 26, 3, INK);
    c.rounded(px + 2, py + 2, 5, 22, 2, 0x8a5a40);
    c.fine(px + 2, py + 2, 2, 20, 0xc89468);
    c.ellipse((px + 4) / RES, (py + 25) / RES, 6, 2, 0xd6f2f2, 0.5);
}

/// The winch: a drum of chain between two posts, and a long handle.
pub fn winch(g: &Game, c: &mut Canvas, _: (i32, i32), t: i32) {
    c.ellipse(8, 14, 10, 3, INK, 0.3);
    for x in [-2, 26] {
        c.rounded(x, -8, 9, 38, 3, INK);
        c.rounded(x + 2, -6, 5, 34, 2, 0x8a5a40);
        c.fine(x + 2, -6, 2, 32, 0xc89468);
    }
    c.rounded(3, 4, 27, 15, 5, INK);
    c.rounded(5, 6, 23, 11, 4, 0x7a8094);
    for i in 0..4 {
        c.fine(7 + i * 6, 6, 3, 11, 0xb4bad0);
        c.fine(8 + i * 6, 8, 1, 7, 0x4a5066);
    }
    c.rounded(34, 2, 12, 6, 2, INK);
    c.fine(36, 4, 8, 2, 0xc89468);
    c.rounded(42, -10, 6, 16, 2, INK);
    c.fine(44, -8, 2, 12, 0xffc14d);
    // It glints until it has been used.
    if g.flags[F_GAP] && t % 90 < 24 {
        let k = 6 - (t % 90 - 12).abs() / 2;
        c.fine(16 - k, 10, k * 2, 1, 0xffffff);
        c.fine(16, 10 - k, 1, k * 2, 0xffffff);
    }
}

fn ring(c: &mut Canvas, cx: i32, cy: i32, rx: i32, ry: i32, col: Rgb, k: i32) {
    if k <= 0 {
        return;
    }
    let n = rx * 4;
    for i in 0..n {
        let a = i as f32 * std::f32::consts::TAU / n as f32;
        c.blend_dot(cx + (a.cos() * rx as f32) as i32, cy + (a.sin() * ry as f32) as i32, col, k as u32);
    }
}

/// High over the sea, with the isles going by underneath.
fn draw_flight(c: &mut Canvas, kin: &Sprite, hero: &Sprite, t: i32, clock: i32) {
    let sea = 300;
    for y in 0..sea {
        c.fine(0, y, PW, 1, mix(0x5a9fd8, 0xfbe6c4, ((y / 6 * 6) as f32 / sea as f32).powf(1.5)));
    }
    for r in [54, 42, 30] {
        c.ellipse(262, 44, r, r, 0xfff4c8, 0.16);
    }
    c.ellipse(262, 44, 17, 17, 0xfffbe8, 1.0);
    for y in sea..PH {
        let d = (y - sea) as f32 / (PH - sea) as f32;
        c.fine(0, y, PW, 1, mix(0x8cc8e4, 0x2f6aa8, d));
    }
    for i in 0..60i32 {
        let h = hash(i, 71) as i32 & 0xffff;
        let y = sea + 6 + h % 130;
        let near = 1 + (y - sea) / 26;
        let x = (h * 7 - t * near).rem_euclid(PW + 60) - 40;
        c.fine(x, y, 6 + near * 5, 2, 0xb8e4f0);
    }

    // Isles: sand, grass and a tree or two, sliding away behind.
    for i in 0..4i32 {
        let x = (i * 210 + 90 - t * 2).rem_euclid(840) - 100;
        let y = sea + 34 + i % 2 * 26;
        c.org = (x, y);
        c.ellipse(0, 2, 40, 8, 0xf0dca8, 1.0);
        c.ellipse(0, 0, 36, 7, 0x6fb35a, 1.0);
        c.ellipse(-6, -2, 24, 4, 0x8cc86c, 1.0);
        for (q, r) in [(-18, 7), (-6, 9), (14, 6)] {
            c.fine(q * RES - 2, -r * RES + 4, 4, r * RES, 0x7a5040);
            c.ellipse(q, -r, r, r - 1, 0x3f7a4a, 1.0);
            c.ellipse(q - 1, -r - 1, r - 3, r - 4, 0x5fa85e, 1.0);
        }
        if i % 2 == 0 {
            c.rounded(12, -16, 24, 16, 2, 0xf0dcb8);
            for k in 0..11 {
                c.fine(24 - k - 4, -28 + k, k * 2 + 8, 1, 0xc65a45);
            }
        }
        c.org = (0, 0);
    }
    let cloud = |c: &mut Canvas, x: i32, y: i32, n: i32, a: f32| {
        for (dx, dy, r) in [(-n, 2, n * 2 / 3), (0, -n / 4, n), (n, 1, n * 3 / 4), (n / 3, 4, n * 2 / 3)] {
            c.ellipse(x + dx, y + dy, r, r * 2 / 3, 0xffffff, a);
        }
    };
    for i in 0..5i32 {
        let x = (i * 97 + 30 - t).rem_euclid(480) - 70;
        cloud(c, x, 24 + (i * 37) % 88, 12 + i * 3 % 8, 0.55);
    }

    // Up from the left, a long glide, and away down to the right.
    let k = |a: f32, b: f32| {
        let u = ((t as f32 - a) / (b - a)).clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    };
    let x = -110 + (k(0., 70.) * 212.0) as i32 + (k(130., 190.) * 270.0) as i32;
    let y =
        118 - (k(0., 80.) * 72.0) as i32 + (k(140., 190.) * 26.0) as i32 + ((clock as f32 * 0.08).sin() * 4.0) as i32;
    for i in 0..5 {
        let g = (t * 5 + i * 60) % 260;
        c.fine((x + 8) * RES - g, (y + 20 + i * 14) * RES, 34, 2, 0xffffff);
    }
    c.blit_fx(hero, x + 28, y + seat(kin) - 13, false, INK, 0.0, 19);
    c.blit(kin, x, y, false);
    for i in 0..3i32 {
        let x = (i * 230 - t * 6).rem_euclid(690) - 130;
        cloud(c, x, 168 + i * 13, 30, 0.8);
    }
}

/// The Skills row on a kin's own page: every skill it suits, dim until you have learned to ask.
pub fn row(c: &mut Canvas, y: i32, kind: usize, flags: &[bool]) {
    c.text(134, y, "Skills", DIM);
    let own = skills_of(kind);
    if own.is_empty() {
        return c.text_right(302, y, "None", DIM);
    }
    let mut x = 302;
    for (i, &k) in own.iter().enumerate().rev() {
        let s = format!("{}{}", SKILLS[k].name, if i + 1 < own.len() { "," } else { "" });
        c.text_right(x, y, &s, if flags[F_SKILL + k] { AMBER } else { DIM });
        x -= text_w(&s) + 4;
    }
}

/// The two lines under it when it is picked.
pub fn about(kind: usize, flags: &[bool]) -> (&'static str, &'static str) {
    match skills_of(kind).iter().find(|&&k| flags[F_SKILL + k]) {
        Some(&k) if skills_of(kind).iter().filter(|&&k| flags[F_SKILL + k]).count() == 1 => {
            (SKILLS[k].how, "For outdoors. Never takes up a move.")
        }
        Some(_) => ("Things it can do for you between battles.", "Never takes up a move. Dim: not learned yet."),
        None if skills_of(kind).is_empty() => {
            ("This one's talents are all for battle.", "Other kin can fly, swim and clear the way.")
        }
        None => ("Things it could do for you between battles.", "A Warden will show you how, once a beacon burns."),
    }
}
