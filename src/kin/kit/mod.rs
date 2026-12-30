//! The creature kit: body plans plus features, combined by a hand-written recipe per kin.
//! A recipe reads like "quad cat bush belly gem": one plan (`plans`), then any features (all the other files here).
//! Palette slots: 0 main, 1 second, 2 pale, 3 light, 4 dark, 5 cream.
mod backs;
mod coast;
mod crowns;
mod desert;
mod ears;
mod extras;
mod faces;
mod jungle;
mod markings;
mod plans;
mod river;
mod tails;

use crate::engine::gfx::{mix, Rgb, Stuff, S, S::*};
use crate::{data::roster::Row, data::Ty};

use plans::plan;

/// Where features attach: head, back, tail and belly.
#[derive(Clone, Copy)]
struct At {
    hx: f32,
    hy: f32,
    hr: f32,
    bx: f32,
    by: f32,
    bw: f32,
    tx: f32,
    ty: f32,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
}

/// Drawing order.
const BEHIND: u8 = 0;
const TAIL: u8 = 1;
const FAR: u8 = 2;
const RIDGE: u8 = 3;
const TORSO: u8 = 4;
const MARK: u8 = 5;
const ON: u8 = 6;
const NEAR: u8 = 7;
const CROWN: u8 = 8;
const HEAD: u8 = 9;
const FACE: u8 = 10;
const EYES: u8 = 11;
const FRONT: u8 = 12;

/// Profile with one eye, a three-quarter turn, or square on.
#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Side,
    Turned,
    Front,
}

struct Kit {
    plan: String,
    /// Whether the body still needs a head. Some plans bring their own.
    skull: bool,
    v: Vec<(u8, Stuff, S)>,
    body: Stuff,
    now: Stuff,
}

impl Kit {
    fn has(&self, n: &str) -> bool {
        self.plan.split(' ').any(|f| f == n)
    }

    /// All shapes from the back to the front, at their size.
    fn arrange(mut self, size: f32) -> Vec<S> {
        self.v.sort_by_key(|s| s.0);
        // Everything is scaled about the middle of the feet.
        let (px, py) = (|v: f32| 40. + (v - 40.) * size, |v: f32| 75. + (v - 75.) * size);
        let mut out = vec![];
        // Said once for all shapes that follow: what they are made of, and whether they lie in the shade of the body.
        let (mut on, mut deep) = (None, false);
        for (z, stuff, shape) in self.v {
            if (z == FAR) != deep {
                deep = !deep;
                out.push(Z(if deep { 0.42 } else { 0. }));
            }
            if on != Some(stuff) {
                out.push(K(stuff));
                on = Some(stuff);
            }
            out.push(match shape {
                E(x, y, a, b, t, c) => E(px(x), py(y), a * size, b * size, t, c),
                M(x, y, a, b, t, c) => M(px(x), py(y), a * size, b * size, t, c),
                L(x, y, a, u, v, b, c) => L(px(x), py(y), a * size, px(u), py(v), b * size, c),
                Q(p, n, c) => Q(p.map(|q| (px(q.0), py(q.1))), n, c),
                F(x, y, h, c) => F(px(x), py(y), h * size, c),
                C(p, n, c) => C(p.map(|q| (px(q.0), py(q.1))), n, c),
                N(p, n, c) => N(p.map(|q| (px(q.0), py(q.1))), n, c),
                T(p, n, c) => T(p.map(|q| (px(q.0), py(q.1), q.2 * size)), n, c),
                Y(x, y, a, b, t, l) => Y(px(x), py(y), a * size, b * size, t, l),
                G(x, y, w) => G(px(x), py(y), w * size),
                I(x, y, r) => I(px(x), py(y), r * size),
                J(x, y, r, a, b) => J(px(x), py(y), r * size, a, b),
                U(x, y, w) => U(px(x), py(y), w * size),
                D(x, y, a, b, c, l) => D(px(x), py(y), a * size, b * size, c, l),
                other => other,
            });
        }
        out
    }

    /// Which way the face looks. Everything on the head is placed to suit.
    fn view(&self) -> View {
        let plan = self.plan.split(' ').next().unwrap_or("");
        if matches!(
            plan,
            "drake"
                | "serp"
                | "fish"
                | "gemfish"
                | "whale"
                | "capelin"
                | "incognito"
                | "pike"
                | "halcyon"
                | "macaw"
                | "caiman"
                | "piano"
                | "sundial"
        ) || ["snoot", "beak", "hook", "bill", "long", "spear"].iter().any(|f| self.has(f))
        {
            View::Side
        } else if matches!(
            plan,
            "moth"
                | "owl"
                | "golem"
                | "jelly"
                | "crab"
                | "bulb"
                | "menhir"
                | "kite"
                | "fog"
                | "octo"
                | "wicker"
                | "post"
                | "limpet"
                | "tenant"
                | "floe"
                | "willow"
                | "mantis"
                | "cactling"
                | "saguaro"
        ) {
            View::Front
        } else {
            View::Turned
        }
    }

    /// Centre line of the face, in head radii from the middle of the skull.
    fn axis(&self) -> f32 {
        if self.view() == View::Turned {
            0.22
        } else {
            0.0
        }
    }

    fn p(&mut self, z: u8, s: S) {
        self.v.push((z, self.now, s));
    }

    fn poly(&mut self, z: u8, c: u8, pts: &[(f32, f32)]) {
        let mut a = [(0.0, 0.0); 6];
        a[..pts.len()].copy_from_slice(pts);
        self.p(z, Q(a, pts.len() as u8, c));
    }

    /// A flowing contour.
    fn curve(&mut self, z: u8, c: u8, pts: &[(f32, f32)]) {
        let mut a = [(0.0, 0.0); 14];
        a[..pts.len()].copy_from_slice(pts);
        self.p(z, C(a, pts.len() as u8, c));
    }

    /// A solid block with softened corners (up to seven).
    fn slab(&mut self, z: u8, c: u8, soft: f32, pts: &[(f32, f32)]) {
        let n = pts.len();
        let mut o = vec![];
        for i in 0..n {
            let (a, b, d) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
            let to = |q: (f32, f32)| {
                let l = (q.0 - b.0).hypot(q.1 - b.1).max(0.1);
                let t = (soft / l).min(0.4);
                (b.0 + (q.0 - b.0) * t, b.1 + (q.1 - b.1) * t)
            };
            o.push(to(a));
            o.push(to(d));
        }
        self.curve(z, c, &o);
    }

    /// A water-worn pebble.
    fn pebble(&mut self, z: u8, c: u8, x: f32, y: f32, w: f32, h: f32) {
        let q = |a: f32, b: f32| (x + a * w, y + b * h);
        self.curve(
            z,
            c,
            &[
                q(-1., 0.15),
                q(-0.8, -0.6),
                q(-0.1, -1.),
                q(0.7, -0.78),
                q(1., 0.05),
                q(0.75, 0.75),
                q(0., 0.95),
                q(-0.8, 0.8),
            ],
        );
    }

    /// A flowing marking on what is already there.
    fn mark(&mut self, z: u8, c: u8, pts: &[(f32, f32)]) {
        let mut a = [(0.0, 0.0); 14];
        a[..pts.len()].copy_from_slice(pts);
        self.p(z, N(a, pts.len() as u8, c));
    }

    /// A bending, tapering limb through (x, y, radius) joints.
    fn limb(&mut self, z: u8, c: u8, j: &[(f32, f32, f32)]) {
        let mut a = [(0.0, 0.0, 0.0); 8];
        for (i, part) in j.chunks(7).enumerate() {
            // Long chains carry on from the last joint of the previous stretch.
            let part: Vec<_> = if i > 0 {
                std::iter::once(j[i * 7 - 1]).chain(part.iter().copied()).collect()
            } else {
                part.to_vec()
            };
            a[..part.len()].copy_from_slice(&part);
            self.p(z, T(a, part.len() as u8, c));
        }
    }

    /// A foot planted flat, with toes and optionally claws.
    fn paw(&mut self, z: u8, c: u8, x: f32, y: f32, w: f32, claws: bool) {
        let q = |a: f32, b: f32| (x + a * w, y + b * w);
        self.curve(
            z,
            c,
            &[
                q(-0.85, 0.5),
                q(-0.85, -0.2),
                q(-0.35, -0.75),
                q(0.4, -0.68),
                q(1.0, -0.2),
                q(1.12, 0.3),
                q(0.9, 0.52),
                q(0.0, 0.55),
            ],
        );
        for d in [0.28f32, 0.72] {
            self.p(z, L(x + d * w, y + w * 0.05, 0.32, x + (d + 0.06) * w, y + w * 0.42, 0.32, 4));
        }
        if claws {
            for d in [0.1f32, 0.55, 0.98] {
                self.poly(z, 5, &[q(d - 0.12, 0.2), q(d + 0.13, 0.18), q(d + 0.12, 0.58)]);
            }
        }
    }

    /// A leaf or feather shaped blade from root to tip.
    fn blade(&mut self, z: u8, c: u8, a: (f32, f32), b: (f32, f32), w: f32) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l = dx.hypot(dy).max(0.1);
        let (nx, ny) = (-dy / l * w, dx / l * w);
        let q = |t: f32, k: f32| (a.0 + dx * t + nx * k, a.1 + dy * t + ny * k);
        // Both edges sweep the same way, so the tip curls like a real feather or leaf.
        self.curve(z, c, &[q(0., 0.3), q(0.3, 0.95), q(0.68, 1.0), b, q(0.8, -0.35), q(0.45, -0.85), q(0.12, -0.55)]);
    }

    /// A feathered wing: rows of flight feathers under a covert.
    fn wing(&mut self, z: u8, root: (f32, f32), dir: f32, size: f32, lift: f32) {
        let old = self.now;
        self.now = Stuff::Feather;
        let at = |r: f32, deg: f32| {
            (root.0 + dir * r * size * deg.to_radians().cos(), root.1 - r * size * deg.to_radians().sin())
        };
        // Long flight feathers, a middle row, then a scalloped sleeve in the body colour.
        for (r, d) in [(20., -44.), (26., -26.), (31., -8.), (34., 11.), (35., 29.), (33., 46.), (28., 62.)] {
            self.blade(z, 1, at(8., d * 0.8 + lift), at(r, d + lift), 4.3 * size);
        }
        self.curve(
            z,
            1,
            &[
                root,
                at(12., 88. + lift),
                at(21., 68. + lift),
                at(18.5, 53. + lift),
                at(22., 40. + lift),
                at(18., 28. + lift),
                at(21., 15. + lift),
                at(17., 3. + lift),
                at(19., -11. + lift),
                at(14.5, -22. + lift),
                at(14., -40. + lift),
                at(5., -50. + lift),
            ],
        );
        self.now = old;
    }

    /// A leathery wing: membrane stretched between long fingers.
    fn webbed(&mut self, z: u8, root: (f32, f32), dir: f32, size: f32, lift: f32) {
        let old = self.now;
        self.now = Stuff::Smooth;
        let at = |r: f32, deg: f32| {
            (
                root.0 + dir * r * size * (deg + lift).to_radians().cos(),
                root.1 - r * size * (deg + lift).to_radians().sin(),
            )
        };
        let wrist = at(18., 66.);
        let tips = [at(36., 60.), at(36., 32.), at(31., 5.), at(21., -28.)];
        let sag = |i: usize| {
            let (a, b) = (tips[i], tips[i + 1]);
            ((a.0 + b.0) / 2. * 0.72 + root.0 * 0.28, (a.1 + b.1) / 2. * 0.72 + root.1 * 0.28)
        };
        self.curve(z, 1, &[root, at(9., 78.), wrist, tips[0], sag(0), tips[1], sag(1), tips[2], sag(2), tips[3]]);
        for t in &tips {
            let m = ((wrist.0 + t.0) / 2. + dir * 0.8, (wrist.1 + t.1) / 2. - 1.2 * size);
            self.limb(z, 4, &[(wrist.0, wrist.1, 1.2 * size), (m.0, m.1, 0.8), (t.0, t.1, 0.4)]);
        }
        let e = at(9., 80.);
        self.limb(z, 0, &[(root.0, root.1, 3.6 * size), (e.0, e.1, 2.6 * size), (wrist.0, wrist.1, 2. * size)]);
        self.curve(
            z,
            5,
            &[
                (wrist.0 - 1.5, wrist.1),
                (wrist.0 - dir * 1.2, wrist.1 - 3. * size),
                (wrist.0 + dir * 1.8, wrist.1 - 6.5 * size),
                (wrist.0 + 1.5, wrist.1),
            ],
        );
        self.now = old;
    }
}

/// The main surface of a kin, from its plan and type.
pub fn body_stuff(row: &Row) -> Stuff {
    let has = |n: &str| row.art.split(' ').any(|f| f == n);
    let plan = row.art.split(' ').next().unwrap_or("");
    match plan {
        _ if has("core") || has("cog") => Stuff::Metal,
        "golem" if row.ty == Ty::Moss => Stuff::Leaf,
        "golem" => Stuff::Rock,
        "bird" | "flyer" if !has("mouse") && !has("cat") && !has("bat") => Stuff::Feather,
        "drake" | "serp" | "fish" | "capelin" | "pike" | "bracelet" | "condoler" | "caiman" | "piano" => Stuff::Scale,
        "sundial" => Stuff::Scale,
        "gull" | "incognito" | "halcyon" | "macaw" => Stuff::Feather,
        "meek" | "surveyor" | "fennec" | "gramophone" | "camelcalf" | "castle" | "chinchilla" => Stuff::Fur,
        "smidge" | "berg" | "hornet" | "gnaw" | "envoy" | "rusher" | "gibbon" | "howler" | "sloth" | "gardener" => {
            Stuff::Fur
        }
        "bulb" => Stuff::Leaf,
        "quad" | "stag" | "prowl" | "hulk" | "imp" | "brute" | "moth" | "flyer" => {
            if row.ty == Ty::Stone {
                Stuff::Rock
            } else {
                Stuff::Fur
            }
        }
        "blob" if row.ty == Ty::Stone => Stuff::Rock,
        "blob" if row.ty == Ty::Gloom && !has("sleepy") && !has("one") => Stuff::Fur,
        _ => Stuff::Smooth,
    }
}

/// Blush: the body colour warmed towards rose, whatever it started as.
pub fn rosy(c: Rgb) -> Rgb {
    mix(c, 0xf2607a, 0.55)
}

pub fn palette(c: [Rgb; 3]) -> Vec<Rgb> {
    vec![
        c[0],
        c[1],
        mix(c[0], 0xfff4e0, 0.68),
        c[2],
        mix(c[0], 0x2f2258, 0.42),
        0xf6efe0,
        0xf6efe0,
        rosy(c[0]),
    ]
}

/// Where the words after the plan put things, worked out once the body is there.
struct Spots {
    at: At,
    view: View,
    axis: f32,
    /// The face is on the body itself.
    faced: bool,
    /// Where an emblem on the chest goes, and the layers it and its shadow are drawn in.
    emblem: (f32, f32),
    emblem_layers: (u8, u8),
}

impl Spots {
    fn new(k: &Kit, at: At) -> Spots {
        let plan = k.plan.split(' ').next().unwrap_or("");
        // On these emblems keep clear of the face.
        let faced = matches!(
            plan,
            "blob"
                | "bulb"
                | "crab"
                | "jelly"
                | "octo"
                | "wisp"
                | "limpet"
                | "tenant"
                | "willow"
                | "mantis"
                | "cactling"
                | "saguaro"
        );
        let small = k.plan.starts_with("imp");
        let emblem = if faced {
            (at.hx + k.axis() * at.hr, at.hy + at.hr * 0.95)
        } else if small {
            (at.cx + 1., at.cy - 6.)
        } else {
            (at.cx, at.cy)
        };
        // Drawn over a raised leg where the body is that small.
        let emblem_layers = if faced || small { (FACE, FACE) } else { (ON, MARK) };
        Spots { at, view: k.view(), axis: k.axis(), faced, emblem, emblem_layers }
    }

    /// Relative to the head, with its radius for a unit.
    fn on_head(&self, dx: f32, dy: f32) -> (f32, f32) {
        (self.at.hx + dx * self.at.hr, self.at.hy + dy * self.at.hr)
    }

    /// One of a pair on the head: mirrored when we see the face, both swept back in profile (side = 1 is the far one).
    fn paired(&self, side: f32, dx: f32, dy: f32) -> (f32, f32) {
        match self.view {
            View::Side => self.on_head(if side > 0. { 0.38 } else { 0.08 } - dx * 0.72, dy),
            View::Turned => self.on_head(side * dx * if side > 0. { 0.9 } else { 1. }, dy),
            View::Front => self.on_head(side * dx, dy),
        }
    }

    /// Horns and antlers splay apart even in profile, so the pair stays readable.
    fn horn(&self, side: f32, dx: f32, dy: f32) -> (f32, f32) {
        if self.view == View::Side {
            self.on_head(if side > 0. { 0.34 + dx * 0.5 } else { 0.02 - dx * 0.85 }, dy)
        } else {
            self.paired(side, dx, dy)
        }
    }

    fn all_paired(&self, side: f32, points: &[(f32, f32)]) -> Vec<(f32, f32)> {
        points.iter().map(|p| self.paired(side, p.0, p.1)).collect()
    }

    fn all_on_head(&self, points: &[(f32, f32)]) -> Vec<(f32, f32)> {
        points.iter().map(|p| self.on_head(p.0, p.1)).collect()
    }
}

/// Adds one feature. False if there is none of that name.
fn feature(k: &mut Kit, at: &Spots, name: &str) -> bool {
    // Eyes other than the usual pair: `build` sees to those.
    matches!(name, "sleepy" | "ember" | "stern" | "one" | "noeye")
        || ears::ears(k, at, name)
        || crowns::crowns(k, at, name)
        || faces::faces(k, at, name)
        || tails::tails(k, at, name)
        || backs::backs(k, at, name)
        || markings::markings(k, at, name)
        || extras::extras(k, at, name)
        || coast::features(k, at, name)
        || river::features(k, at, name)
        || jungle::features(k, at, name)
        || desert::features(k, at, name)
}

/// Words whose shapes are made of what the body is made of. All others are smooth.
const SAME_AS_BODY: [&str; 15] = [
    "bear", "mouse", "cat", "hare", "flop", "muz", "snoot", "pig", "thin", "belly", "stripe", "spot", "patch", "pale",
    "dip",
];

/// Build a kin from its recipe, scaled about its feet. None if the recipe uses an unknown word.
pub fn build(recipe: &str, size: f32, body: Stuff) -> Option<Vec<S>> {
    let mut k = Kit { plan: recipe.to_string(), skull: true, v: vec![], body, now: body };
    let mut words = recipe.split(' ');
    let at = plan(&mut k, words.next()?, size)?;
    let spots = Spots::new(&k, at);
    for word in words {
        k.now = if SAME_AS_BODY.contains(&word) { k.body } else { Stuff::Smooth };
        if !feature(&mut k, &spots, word) {
            return None;
        }
    }
    k.now = Stuff::Smooth;
    eyes(&mut k, &spots, recipe, size);
    mouth(&mut k, &spots, recipe);
    Some(k.arrange(size))
}

/// A stone or a spirit: its eyes glow, and it has no mouth.
fn stony(recipe: &str) -> bool {
    ["golem", "menhir", "fog"].iter().any(|plan| recipe.starts_with(plan))
}

fn eyes(k: &mut Kit, spots: &Spots, recipe: &str, size: f32) {
    let has = |word: &str| recipe.split(' ').any(|f| f == word);
    let At { hx: x, hy: y, hr: r, .. } = spots.at;
    let (view, ax, golem) = (spots.view, spots.axis, stony(recipe));
    // Where the eyes sit: one in profile, a near and a narrower far one when turned, a matched pair square on.
    let eyes: Vec<(f32, f32, f32)> = match (view, recipe.split(' ').next().unwrap_or("")) {
        (View::Side, "drake" | "serp") => vec![(0.44, -0.26, 1.)],
        (View::Side, "whale") => vec![(0.2, -0.1, 1.1)],
        (View::Side, "fish" | "gemfish" | "capelin") => vec![(0.42, -0.1, 1.1)],
        (View::Side, "pike") => vec![(0.2, -0.42, 1.)],
        (View::Side, "incognito") => vec![(0.3, 0.04, 1.)],
        (View::Side, "caiman") => vec![(0.3, -0.3, 1.)],
        (View::Side, "piano") => vec![(0.3, -0.3, 1.3)],
        (View::Side, "sundial") => vec![(0.1, -0.26, 1.)],
        (View::Front, "mantis") => vec![(-0.66, -0.12, 1.), (0.66, -0.12, 1.)],
        (View::Side, _) if has("snoot") || has("long") => vec![(0.36, -0.22, 1.)],
        (View::Side, _) => vec![(0.26, -0.16, 1.12)],
        (View::Turned, _) => vec![(ax - 0.45, -0.04, 1.), (ax + 0.41, -0.05, 0.84)],
        _ => vec![(-0.42, -0.04, 0.96), (0.42, -0.04, 0.96)],
    };
    if recipe.starts_with("wicker") {
        for (w, h, c, l) in [(8.2, 5.4, 3, 1), (6.6, 4.2, 3, 3), (3.4, 2.4, 5, 4)] {
            k.p(EYES, D(41., 37.2, w, h, c, l));
        }
        k.p(EYES, D(41., 37.2, 1.3, 3.4, 4, 0));
    } else if recipe.starts_with("post") {
        for d in [-5.2f32, 5.2] {
            k.p(EYES, U(40. + d, 24., 2.7));
        }
    } else if has("sleepy") {
        for (d, t, k2) in &eyes {
            k.p(EYES, U(x + d * r, y + t * r, r * 0.22 * k2));
        }
    } else if has("ember") || golem {
        for (i, (d, t, _)) in eyes.iter().enumerate() {
            let tilt = if i == 0 { 16. } else { -16. };
            k.p(EYES, M(x + d * r, y + t * r, r * 0.3, r * 0.24, tilt, 4));
            k.p(EYES, D(x + d * r, y + t * r, r * 0.21, r * 0.14, 3, 4));
        }
    } else if has("one") {
        k.p(EYES, E(x + ax * r, y - r * 0.05, r * 0.46, r * 0.46, 0., 5));
        k.p(EYES, I(x + (ax + 0.02) * r, y - r * 0.05, r * 0.32));
    } else if recipe.starts_with("frog") {
        for (x, w) in [(39., 0.31), (56., 0.28)] {
            k.p(
                EYES,
                J(
                    x,
                    28.5,
                    r * w,
                    if has("stern") { (47. - x) * 0.09 } else { 0. },
                    if has("stern") { 0.3 } else { 0.08 },
                ),
            );
        }
        k.p(EYES, U(50., 41., 9.));
        k.p(FACE, M(50., 47., 13., 6.5, 0., 2));
        for x in [49., 53.] {
            k.p(EYES, M(x, 36.5, 0.8, 0.6, 0., 4));
        }
    } else if !has("stalk") {
        // Infants stare; the grown have a level, narrower look.
        let (mut slant, mut shut) = if has("stern") {
            (1.0, 0.30)
        } else if has("fang") || has("tusk") || has("hook") || has("maw") {
            (0.7, 0.16)
        } else {
            (0.0, 0.0)
        };
        let (w, t) = if size < 0.8 {
            (0.255, 0.385)
        } else if size < 0.9 {
            (0.24, 0.335)
        } else {
            slant = f32::max(slant, 0.2);
            shut = f32::max(shut, 0.14);
            (0.24, 0.30)
        };
        for (i, (d, dy, k2)) in eyes.iter().enumerate() {
            k.p(
                EYES,
                Y(
                    x + d * r,
                    y + dy * r,
                    r * w * k2,
                    r * t * if *k2 < 1. { 0.97 } else { *k2 },
                    if i == 0 { slant } else { -slant },
                    shut,
                ),
            );
        }
    }
}

/// Nobody goes without a mouth, unless it is a spirit or a stone.
fn mouth(k: &mut Kit, spots: &Spots, recipe: &str) {
    let has = |word: &str| recipe.split(' ').any(|f| f == word);
    let At { hx: x, hy: y, hr: r, .. } = spots.at;
    let ax = spots.axis;
    let quiet = has("ember")
        || stony(recipe)
        || has("one")
        || [
            "muz", "snoot", "pig", "beak", "hook", "bill", "long", "spear", "trunk", "grin", "fang", "ivory", "maw",
            "howl", "shades",
        ]
        .iter()
        .any(|f| has(f));
    match recipe.split(' ').next().unwrap_or("") {
        "drake" | "serp" | "frog" | "owl" | "whale" | "floe" | "limpet" | "incognito" | "pike" | "halcyon"
        | "macaw" | "caiman" | "piano" | "sundial" => {}
        "fish" | "gemfish" | "capelin" if !has("pig") => {
            k.p(EYES, U(x + 0.78 * r, y + 0.36 * r, r * 0.17));
        }
        _ if !quiet && has("mouse") => {
            k.p(EYES, M(x + ax * r, y + 0.2 * r, r * 0.12, r * 0.08, 0., 4));
            for d in [-0.12f32, 0.12] {
                k.p(EYES, U(x + (ax + d) * r, y + 0.34 * r, r * 0.13));
            }
        }
        _ if has("stalk") && !has("grin") => k.p(EYES, U(x + ax * r, y + 0.12 * r, r * 0.26)),
        _ if !quiet && !has("stalk") => {
            k.p(EYES, U(x + ax * r, y + if has("tusk") { 0.5 } else { 0.36 } * r, r * 0.17))
        }
        _ => {}
    }
}
