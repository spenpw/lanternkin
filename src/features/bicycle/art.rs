//! How the Lamplighter's Bicycle looks: wheels, frame and rider from four sides, the lamp, and glintstones in the road.
//! Everything is painted once on a 32-unit square, standing on unit 30, and kept.
use crate::engine::gfx::*;
use crate::features::bicycle::*;
use crate::features::wardrobe::art::{self as wardrobe, Side};
use crate::features::wardrobe::pieces::{Outfit, HAT};
use crate::game::Game;
use crate::kin;
use crate::world::maps::*;
use crate::world::tiles::{self, put, P};
use std::cell::{OnceCell, RefCell};
use std::rc::Rc;

const N: i32 = 32;
const TYRE: u32 = 0x3a3050;
const RIM: u32 = 0xd8d0dc;
const PAINT: u32 = 0xc8483c;
const BRASS: u32 = 0xe8b048;
const WICKER: u32 = 0xc89458;

/// Lines and rings in units, on a sprite in real pixels.
struct Pen(Sprite);
impl Pen {
    fn new() -> Self {
        let n = N * RES;
        Pen(Sprite { w: n, h: n, px: vec![0; (n * n) as usize] })
    }

    fn each(&mut self, bb: [f32; 4], f: impl Fn(f32, f32) -> Option<u32>) {
        let r = RES as f32;
        for y in (bb[1] * r) as i32 - 2..=(bb[3] * r) as i32 + 2 {
            for x in (bb[0] * r) as i32 - 2..=(bb[2] * r) as i32 + 2 {
                if let Some(c) = f((x as f32 + 0.5) / r, (y as f32 + 0.5) / r) {
                    put(&mut self.0, x, y, c);
                }
            }
        }
    }

    fn line(&mut self, a: (f32, f32), b: (f32, f32), w: f32, c: u32) {
        let bb = [a.0.min(b.0) - w, a.1.min(b.1) - w, a.0.max(b.0) + w, a.1.max(b.1) + w];
        self.each(bb, |x, y| {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let k = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
            ((x - a.0 - dx * k).hypot(y - a.1 - dy * k) <= w).then_some(c)
        });
    }

    /// A tube with an ink edge and a lit top.
    fn tube(&mut self, a: (f32, f32), b: (f32, f32), c: u32) {
        self.line(a, b, 1.15, mix(c, INK, 0.72));
        self.line(a, b, 0.7, c);
        self.line((a.0 - 0.2, a.1 - 0.35), (b.0 - 0.2, b.1 - 0.35), 0.26, ramp(c, 3));
    }

    fn wheel(&mut self, cx: f32, cy: f32, r: f32, turn: f32) {
        self.each([cx - r, cy - r, cx + r, cy + r], |x, y| {
            let d = (x - cx).hypot(y - cy);
            if d > r {
                return None;
            }
            if d > r - 1.15 {
                return Some(if (x - cx) + (y - cy) < -r * 0.8 { 0x5a4f72 } else { TYRE });
            }
            if d > r - 1.7 {
                return Some(RIM);
            }
            if d < 0.9 {
                return Some(BRASS);
            }
            let a = ((y - cy).atan2(x - cx) + turn).rem_euclid(std::f32::consts::FRAC_PI_3);
            (a.min(std::f32::consts::FRAC_PI_3 - a) * d < 0.27).then_some(0xb4a8bc)
        });
    }

    /// A wheel seen from the front or behind.
    fn slim(&mut self, cx: f32, top: f32, foot: f32, turn: usize) {
        let (cy, ry) = ((top + foot) / 2.0, (foot - top) / 2.0);
        self.each([cx - 2.0, top, cx + 2.0, foot], |x, y| {
            let d = ((x - cx) / 1.9).powi(2) + ((y - cy) / ry).powi(2);
            if d > 1.0 {
                None
            } else if (x - cx).abs() < 0.5 {
                Some(if ((y * 2.0) as i32 + turn as i32) % 4 < 2 { 0x5a4f72 } else { 0x4a4064 })
            } else {
                Some(TYRE)
            }
        });
    }

    fn basket(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        self.each([x0, y0, x1, y1], |x, y| {
            let inset = (y - y0) / (y1 - y0) * 0.9;
            if x < x0 + inset || x > x1 - inset || y < y0 || y > y1 {
                return None;
            }
            let edge = (x - x0 - inset).min(x1 - inset - x).min(y1 - y);
            if edge < 0.5 || y - y0 < 0.4 {
                return Some(mix(WICKER, INK, 0.66));
            }
            if y - y0 < 1.4 {
                return Some(ramp(WICKER, 3));
            }
            let (i, j) = ((x * 0.9) as i32, (y * 1.1) as i32);
            Some(if (i + j) % 2 == 0 { WICKER } else { ramp(WICKER, 1) })
        });
    }

    /// Lay a painted figure over what is here.
    fn over(&mut self, sprite: &Sprite) {
        for (o, p) in self.0.px.iter_mut().zip(&sprite.px) {
            if *p != 0 {
                *o = *p;
            }
        }
    }
}

fn paint(outfit: &Outfit, shapes: &[S]) -> Sprite {
    let pal = tiles::hero_palette(outfit);
    let mut p = Painter::new(N * RES, N as f32, &pal);
    p.draw(shapes);
    p.finish()
}

const FOOT: f32 = 24.6;

fn machine(p: &mut Pen, turn: f32) {
    p.wheel(7.6, FOOT, 5.4, turn);
    p.wheel(24.4, FOOT, 5.4, turn + 0.3);
    p.tube((7.6, FOOT), (12.4, 17.4), PAINT);
    p.tube((7.6, FOOT), (14.6, FOOT), PAINT);
    p.tube((12.2, 17.2), (14.6, FOOT), PAINT);
    p.tube((12.6, 18.6), (21.4, 17.8), PAINT);
    p.tube((14.6, FOOT), (21.7, 18.8), PAINT);
    p.tube((24.4, FOOT), (21.2, 15.2), PAINT);
    p.line((21.2, 15.4), (19.8, 14.2), 0.9, INK);
    p.line((21.2, 15.4), (19.8, 14.2), 0.5, RIM);
    // Saddle, and a carrier behind it for whoever is coming along.
    p.line((10.6, 16.6), (14.0, 16.6), 1.3, INK);
    p.line((10.8, 16.4), (13.6, 16.4), 0.7, 0x8a5a40);
    p.basket(2.2, 14.6, 10.4, 19.6);
}

fn side(outfit: &Outfit, phase: usize) -> Sprite {
    use S::*;
    let a = phase as f32 * std::f32::consts::FRAC_PI_2;
    let mut p = Pen::new();
    let foot = |s: f32| (14.6 + a.cos() * 2.5 * s, FOOT + a.sin() * 2.5 * s);
    let leg = |s: f32, col: u8| {
        let f = foot(s);
        let knee = ((12.6 + f.0) / 2.0 + 3.0, (16.4 + f.1) / 2.0 - 0.8);
        [
            L(12.6, 16.4, 1.7, knee.0, knee.1, 1.6, col),
            L(knee.0, knee.1, 1.55, f.0, f.1 - 1.3, 1.25, col),
            E(f.0 + 0.6, f.1 - 0.2, 2.1, 1.2, 0., 4),
        ]
    };
    p.over(&paint(outfit, &leg(-1.0, wardrobe::FAR_LEG)));
    machine(&mut p, a);
    let (n, f) = (foot(-1.0), foot(1.0));
    p.line(n, f, 0.5, 0x8a8098);
    let bob = if phase.is_multiple_of(2) { 0.0 } else { 0.4 };
    let y = 5.6 + bob;
    let mut v = leg(1.0, 3).to_vec();
    v.extend(wardrobe::hair_behind(outfit, Side::Right, 15.6, y));
    v.extend([
        L(14.8, 11. + bob, 2.9, 12.6, 14.8, 3.2, 1),
        M(16., 10.2 + bob, 2.4, 0.9, 0., 5),
        L(15., 11.4 + bob, 1.25, 18., 14.2, 1.2, 6),
        L(18., 14.2, 1.1, 20.2, 14.1, 1.05, 6),
        E(20.6, 14.1, 1.1, 1.1, 0., 2),
        // The head, as on foot.
        E(15.6, y - 0.3, 5.3, 5.1, 0., 8),
        D(18.6, y + 1.6, 3.4, 3.2, 2, 1),
        D(18.8, y + 1.2, 3.2, 2.9, 2, 2),
        M(17.6, y - 1.5, 3.6, 1.1, 0., 8),
        D(17.8, y + 2.8, 0.8, 0.55, 7, 2),
        D(19.35, y + 1.25, 0.6, 1.1, 9, 2),
        D(19.35, y + 0.75, 0.3, 0.3, 10, 2),
    ]);
    v.extend(wardrobe::scarf(outfit, Side::Right, 15.6, 10.6 + bob));
    v.extend(wardrobe::hair_before(outfit, Side::Right, 15.6, y));
    v.extend(hat(outfit, Side::Right, 15.6, y));
    p.over(&paint(outfit, &v));
    p.0
}

/// Seen from the front (`near`) or from behind.
fn ends(outfit: &Outfit, near: bool, phase: usize) -> Sprite {
    use S::*;
    let mut p = Pen::new();
    let bob = if phase.is_multiple_of(2) { 0.0 } else { 0.4 };
    let lift = [2.2, 0.0, -2.2, 0.0][phase];
    let y = 5.8 + bob;
    let (l, r) = (23.6 - lift, 23.6 + lift);
    let legs = [
        L(13.4, 16.6, 1.8, 12.0, l - 1.2, 1.5, 3),
        E(11.9, l, 1.9, 1.3, 0., 4),
        L(18.6, 16.6, 1.8, 20.0, r - 1.2, 1.5, 3),
        E(20.1, r, 1.9, 1.3, 0., 4),
    ];
    if near {
        // The basket behind the saddle is wide enough to be seen past the rider.
        p.basket(8.4, 15.6, 26.6, 20.4);
        let mut body = wardrobe::hair_behind(outfit, Side::Front, 16., y);
        body.extend([L(16., 11.6 + bob, 3.3, 16., 15.4, 3.8, 1), M(16., 10.4 + bob, 3., 1., 0., 5)]);
        p.over(&paint(outfit, &body));
        p.over(&paint(outfit, &legs));
        p.slim(16., 18.4, 30.0, phase);
        p.tube((16., 24.), (16., 16.6), PAINT);
        p.line((9.6, 15.2), (22.4, 15.2), 1.0, INK);
        p.line((9.6, 15.1), (22.4, 15.1), 0.55, RIM);
        let mut top = vec![
            L(12.4, 11.4 + bob, 1.3, 10., 14.2, 1.2, 6),
            E(9.8, 15.2, 1.2, 1.1, 0., 2),
            L(19.6, 11.4 + bob, 1.3, 22., 14.2, 1.2, 6),
            E(22.2, 15.2, 1.2, 1.1, 0., 2),
            E(16., y - 0.3, 5.6, 5.1, 0., 8),
            D(16., y + 1.6, 4.5, 3.3, 2, 1),
            D(16., y + 1.2, 4.4, 2.9, 2, 2),
            M(16., y - 1.5, 4.4, 1.1, 0., 8),
            D(13., y + 2.8, 0.8, 0.55, 7, 2),
            D(19., y + 2.8, 0.8, 0.55, 7, 2),
            D(14.25, y + 1.25, 0.6, 1.1, 9, 2),
            D(14.25, y + 0.75, 0.3, 0.3, 10, 2),
            D(17.75, y + 1.25, 0.6, 1.1, 9, 2),
            D(17.75, y + 0.75, 0.3, 0.3, 10, 2),
            D(16., y + 3.2, 0.8, 0.3, 7, 1),
        ];
        top.extend(wardrobe::scarf(outfit, Side::Front, 16., 10.8 + bob));
        top.extend(wardrobe::hair_before(outfit, Side::Front, 16., y));
        top.extend(hat(outfit, Side::Front, 16., y));
        p.over(&paint(outfit, &top));
    } else {
        p.line((9.6, 14.2), (22.4, 14.2), 1.0, INK);
        p.line((9.6, 14.1), (22.4, 14.1), 0.55, RIM);
        p.over(&paint(
            outfit,
            &[
                L(12.4, 11.4 + bob, 1.3, 10., 13.6, 1.2, 6),
                E(9.8, 14.2, 1.2, 1.1, 0., 2),
                L(19.6, 11.4 + bob, 1.3, 22., 13.6, 1.2, 6),
                E(22.2, 14.2, 1.2, 1.1, 0., 2),
                L(16., 11.6 + bob, 3.3, 16., 15.4, 3.9, 1),
                M(16., 16. + bob, 4., 0.6, 0., 6),
            ],
        ));
        p.over(&paint(outfit, &legs));
        p.slim(16., 18.4, 30.0, phase);
        p.basket(11.0, 16.4, 21.0, 22.0);
        p.line((14.9, 23.6), (17.1, 23.6), 0.9, INK);
        p.line((15.1, 23.5), (16.9, 23.5), 0.5, 0xff6a4a);
        let mut top = vec![E(16., y, 5.4, 5., 0., 8)];
        top.extend(wardrobe::scarf(outfit, Side::Back, 16., 10.8 + bob));
        top.extend(wardrobe::hair_before(outfit, Side::Back, 16., y));
        top.extend(hat(outfit, Side::Back, 16., y));
        p.over(&paint(outfit, &top));
    }
    p.0
}

/// The hat, which sits a little lower here than on foot.
fn hat(outfit: &Outfit, side: Side, x: f32, y: f32) -> Vec<S> {
    use S::*;
    if outfit.0[HAT] != 0 {
        return wardrobe::hat(outfit, side, x, y);
    }
    vec![E(16., y - 2.3, 7.6, 1.7, 0., 0), E(x, y - 4.0, 4.3, 2.0, 0., 0), M(x, y - 2.9, 4.4, 0.7, 0., 5)]
}

type Rides = [[Sprite; 4]; 3];

/// The rider from behind, from the front and from the side, by how far the pedals have turned. Kept until they change
/// their clothes.
fn riders(outfit: &Outfit) -> Rc<Rides> {
    thread_local!(static LAST: RefCell<Option<(Outfit, Rc<Rides>)>> = const { RefCell::new(None) });
    LAST.with_borrow_mut(|last| match last {
        Some((worn, rides)) if worn == outfit => rides.clone(),
        _ => {
            let rides = Rc::new([
                std::array::from_fn(|i| ends(outfit, false, i)),
                std::array::from_fn(|i| ends(outfit, true, i)),
                std::array::from_fn(|i| side(outfit, i)),
            ]);
            *last = Some((*outfit, rides.clone()));
            rides
        }
    })
}

/// The bicycle by itself, leaning on its stand.
fn lean() -> Rc<Sprite> {
    thread_local!(static LEAN: OnceCell<Rc<Sprite>> = const { OnceCell::new() });
    LEAN.with(|lean| {
        lean.get_or_init(|| {
            let mut p = Pen::new();
            p.line((13.4, FOOT), (11.6, 29.6), 0.7, INK);
            machine(&mut p, 0.2);
            Rc::new(p.0)
        })
        .clone()
    })
}

/// First and last row of a picture with anything on it, in units.
fn extent(sprite: &Sprite) -> (i32, i32) {
    let full = |y: &i32| sprite.px[(y * sprite.w) as usize..((y + 1) * sprite.w) as usize].iter().any(|p| *p != 0);
    (
        ((0..sprite.h).find(full).unwrap_or(0)) / RES,
        ((0..sprite.h).rev().find(full).unwrap_or(sprite.h - 1) + 1) / RES,
    )
}

/// The lamp on its hook: position in real pixels, and how brightly it burns.
fn lamp(c: &mut Canvas, x: i32, y: i32, g: f32) {
    c.rounded(x - 5, y - 1, 11, 13, 3, INK);
    c.fine(x - 3, y - 4, 7, 3, INK);
    c.fine(x - 2, y - 3, 5, 1, BRASS);
    c.fine(x - 3, y + 1, 7, 9, mix(0xffb040, 0xffe27a, g));
    c.fine(x - 2, y + 2, 5, 7, mix(0xffe89a, 0xffffff, g));
}

/// Waiting for somebody, on its stand. Origin at the tile.
pub fn parked(c: &mut Canvas) {
    c.ellipse(8, 14, 13, 2, INK, 0.28);
    c.blit(&lean(), -8, -15, false);
    c.ellipse(17, 3, 5, 5, 0xffe08a, 0.22);
    lamp(c, 34, 2, 0.0);
}

impl Game {
    /// The hero in the saddle with the lead kin on the carrier. Origin at the tile.
    pub(crate) fn draw_rider(&mut self, t: i32) {
        let riders = riders(self.wardrobe.outfit());
        let w = &self.wheels;
        let (g, phase) = (w.glow, (w.turns / 24 % 4) as usize);
        let (row, flip) = ([0usize, 1, 2, 2][self.dir as usize & 3], self.dir == LEFT);
        let hop = if w.hop > 0 {
            [0, 1, 2, 3, 4, 4, 5, 4, 4, 3, 2, 1, 0][w.hop.min(12) as usize]
        } else {
            0
        };
        let quick = self.stride > 0 && w.run > 4;
        let kin = self.party.first().map(|k| kin::art::finish(k.kind as usize, 17, k.gild));
        let c = &mut self.canvas;
        c.ellipse(8, 14, if row == 2 { 13 } else { 6 }, 2, INK, 0.3);
        // Light on the road, further and brighter the faster she goes.
        let (dx, dy) = delta(self.dir);
        let flick = (t as f32 * 0.31).sin() * 0.02;
        for i in 0..4 {
            let d = 11 + i * (5 + (g * 6.0) as i32);
            let r = 5 + i * 2 + (g * 4.0) as i32;
            let k = (0.10 + 0.20 * g + flick) * (1.0 - i as f32 * 0.2);
            c.ellipse(8 + dx * d, 11 + dy * d * 3 / 4, r, r * 2 / 3, 0xffe9a0, k);
        }
        if quick {
            // Dust, left behind on the road.
            for i in 0..3 {
                let q = (t * 2 + i * 7) % 21;
                c.ellipse(
                    8 - dx * (12 + q),
                    13 - dy * (8 + q) - q / 7,
                    2 + q / 8,
                    1 + q / 10,
                    0xf4ead4,
                    0.42 - q as f32 * 0.018,
                );
            }
        }
        let jig = if quick { t / 5 % 2 } else { t / 24 % 2 };
        // Perched in the basket: the middle of its rim. From the side they face backwards, to watch where you've been.
        let (kx, rim) = [(8, 2), (16, 1), (19, 0), (-3, 0)][self.dir as usize];
        let kin = |c: &mut Canvas| {
            if let Some(k) = &kin {
                let (top, foot) = extent(k);
                let sunk = if row == 0 { (foot - top) / 6 } else { 3 };
                c.blit_fx(
                    k,
                    kx - k.w / RES / 2,
                    rim - hop - foot + sunk - jig,
                    flip ^ (row == 2),
                    INK,
                    0.0,
                    if row == 0 { foot - sunk + jig } else { foot },
                );
            }
        };
        // From behind, whoever is in the basket is nearest. Otherwise the rider and the basket are.
        if self.dir != UP {
            kin(c);
        }
        c.blit(&riders[row][phase], -8, -15 - hop, flip);
        if self.dir == UP {
            kin(c);
        } else {
            let x = [0, 8, -2, 18][self.dir as usize];
            let y = if row == 1 { 3 } else { 2 };
            for (r, k) in [(5.0 + 9.0 * g, 0.16 + 0.14 * g), (3.0 + 5.0 * g, 0.18 + 0.22 * g)] {
                c.ellipse(x, y + 2 - hop, r as i32, r as i32, 0xffe08a, k + flick);
            }
            lamp(c, x * RES, (y - hop) * RES, g);
        }
    }
}

/// Glintstones: dull glass until a lamp goes by in a hurry.
pub(super) fn stones(g: &Game, c: &mut Canvas, _: i32) {
    let now = g.ticks;
    for (r, road) in ROADS.iter().enumerate().filter(|(_, r)| r.map == g.map) {
        let awake = g.wheels.roads >> r & 1 == 1;
        for i in 0..road.n {
            let (x, y) = road.stone(i);
            let (x, y) = if road.down {
                ((x + 1) * P, y * P + P / 2)
            } else {
                (x * P + P / 2, (y + 1) * P)
            };
            // Each fades on its own, starting from the last one woken.
            let lit = g
                .wheels
                .streak
                .filter(|s| s.road == r && (s.last - i) * s.way >= 0 && (s.last - i).abs() < s.n)
                .map_or(0.0, |s| {
                    let age = (now - s.at) as f32 + (s.last - i).abs() as f32 * 6.0;
                    (1.0 - age / 150.0).clamp(0.0, 1.0)
                });
            if lit > 0.0 {
                for (q, k) in [(13, 0.18), (8, 0.3), (5, 0.4)] {
                    c.ellipse(x / RES, y / RES, q, q * 2 / 3, 0xffe08a, k * lit);
                }
            }
            c.rounded(x - 6, y - 4, 12, 9, 4, 0x4a4064);
            c.rounded(x - 5, y - 3, 10, 6, 3, mix(if awake { 0xd8b060 } else { 0x8f86a8 }, 0xfff6c0, lit));
            c.fine(x - 3, y - 2, 4, 2, mix(if awake { 0xfff0b8 } else { 0xc8c0d8 }, 0xffffff, lit));
        }
    }
}

/// The buns' warmth, and a reminder of the buttons for the first few rides.
pub(super) fn errand(g: &Game, c: &mut Canvas) {
    let (w, riding, m) = (&g.wheels, g.cycling(), g.map);
    if let Some(t) = w.errand {
        c.panel(98, 212, 124, 24);
        // A bun, steaming for as long as it is hot.
        c.ellipse(112, 226, 7, 5, INK, 1.0);
        c.ellipse(112, 226, 6, 4, 0xe0a050, 1.0);
        c.ellipse(111, 225, 4, 2, 0xf6cc80, 1.0);
        for i in 0..2 {
            if t < HOT {
                let q = (t / 6 + i * 5) % 10;
                c.fine(218 + i * 10 + (q / 3 % 2) * 2, 436 - q, 2, 5, 0xfff6e0);
            }
        }
        let left = 1.0 - t as f32 / WARM as f32;
        c.text(
            126,
            216,
            if t < HOT {
                "Hot"
            } else if t < WARM {
                "Warm"
            } else {
                "Cold"
            },
            if t < HOT {
                AMBER
            } else if t < WARM {
                CREAM
            } else {
                0x8fb8ff
            },
        );
        c.text_right(212, 216, &clock(t), CREAM);
        c.bar(126, 228, 86, left.clamp(0.0, 1.0), if t < HOT { 0xf07a3c } else { 0x7fc8f0 });
    } else if g.flags[F_BIKE]
        && w.rides < 4
        && w.still > 50
        && !g.host.failing()
        && rides(m)
        && !g.afloat()
        && g.events.is_empty()
        && g.banner_gone()
    {
        let s = if riding { "B: get off   A: bell" } else { "B: ride" };
        c.panel(6, 212, text_w(s) + 22, 22);
        c.text(17, 218, s, CREAM);
    }
}
