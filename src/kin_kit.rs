//! The creature kit: body plans plus features, combined by a hand-written recipe per kin.
//! A recipe reads like "quad cat bush belly gem": one plan, then any features.
//! Palette slots: 0 main, 1 second, 2 pale, 3 light, 4 dark, 5 cream.
use crate::gfx::{mix, Rgb, Stuff, S, S::*};
use crate::{data::Ty, roster::Row};

/// Where features attach.
struct At { hx: f32, hy: f32, hr: f32, bx: f32, by: f32, bw: f32, tx: f32, ty: f32, cx: f32, cy: f32, rx: f32, ry: f32 }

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

struct Kit { v: Vec<(u8, Stuff, S)>, body: Stuff, now: Stuff }
impl Kit {
    fn p(&mut self, z: u8, s: S) { self.v.push((z, self.now, s)); }
    fn poly(&mut self, z: u8, c: u8, pts: &[(f32, f32)]) {
        let mut a = [(0.0, 0.0); 6];
        a[..pts.len()].copy_from_slice(pts);
        self.p(z, Q(a, pts.len() as u8, c));
    }
    /// A bending, tapering limb through (x, y, radius) joints.
    fn limb(&mut self, z: u8, c: u8, j: &[(f32, f32, f32)]) {
        for w in j.windows(2) { self.p(z, L(w[0].0, w[0].1, w[0].2, w[1].0, w[1].1, w[1].2, c)); }
    }
    /// A paw, with toes and optionally claws.
    fn paw(&mut self, z: u8, c: u8, x: f32, y: f32, w: f32, claws: bool) {
        if claws { for d in [-0.1f32, 0.45, 0.95] { self.poly(z, 5, &[(x + d * w - 1.1, y + w * 0.1), (x + d * w + 1.5, y + w * 0.62), (x + d * w + 1.3, y - w * 0.1)]); } }
        self.p(z, E(x, y, w, w * 0.6, 0., c));
        for d in [0.05f32, 0.5] { self.p(z, M(x + d * w, y + w * 0.22, 0.42, w * 0.34, -8., 4)); }
    }
    /// A leaf or feather shaped blade from root to tip.
    fn blade(&mut self, z: u8, c: u8, a: (f32, f32), b: (f32, f32), w: f32) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l = dx.hypot(dy).max(0.1);
        let (nx, ny) = (-dy / l * w, dx / l * w);
        let q = |t: f32, k: f32| (a.0 + dx * t + nx * k, a.1 + dy * t + ny * k);
        self.poly(z, c, &[q(0., 0.35), q(0.35, 1.), q(0.75, 0.8), b, q(0.72, -0.75), q(0.3, -0.9)]);
    }
    /// A feathered wing: rows of flight feathers under a covert.
    fn wing(&mut self, z: u8, root: (f32, f32), dir: f32, size: f32, lift: f32) {
        let old = self.now;
        self.now = Stuff::Feather;
        let at = |r: f32, deg: f32| (root.0 + dir * r * size * deg.to_radians().cos(), root.1 - r * size * deg.to_radians().sin());
        for (i, (r, d)) in [(22., -38.), (27., -18.), (31., 2.), (33., 21.), (33., 39.), (30., 55.)].into_iter().enumerate() { let a = at(7., d + lift * 0.7); self.blade(z, if i % 2 == 0 { 1 } else { 4 }, a, at(r, d + lift), 4.4 * size); }
        for (r, d) in [(15., -30.), (19., -8.), (21., 14.), (21., 36.), (19., 54.)] { self.blade(z, 1, at(2., d + lift), at(r, d + lift), 4.2 * size); }
        let (e, w) = (at(9., 44. + lift), at(19., 60. + lift));
        self.limb(z, 1, &[(root.0, root.1, 4.6 * size), (e.0, e.1, 3.8 * size), (w.0, w.1, 2.2 * size)]);
        self.now = old;
    }
    /// A leathery wing: membrane stretched between long fingers.
    fn webbed(&mut self, z: u8, root: (f32, f32), dir: f32, size: f32, lift: f32) {
        let old = self.now;
        self.now = Stuff::Smooth;
        let at = |r: f32, deg: f32| (root.0 + dir * r * size * (deg + lift).to_radians().cos(), root.1 - r * size * (deg + lift).to_radians().sin());
        let wrist = at(17., 62.);
        let tips = [at(33., 58.), at(35., 32.), at(31., 6.), at(22., -26.)];
        for i in 0..3 { let (a, b) = (tips[i], tips[i + 1]); let m = ((a.0 + b.0) / 2. * 0.8 + root.0 * 0.2, (a.1 + b.1) / 2. * 0.8 + root.1 * 0.2); self.poly(z, 1, &[wrist, a, m, b, root]); }
        for t in &tips { self.limb(z, 4, &[(wrist.0, wrist.1, 1.5 * size), (t.0, t.1, 0.7)]); }
        self.limb(z, 0, &[(root.0, root.1, 3.4 * size), (wrist.0, wrist.1, 2.2 * size)]);
        self.poly(z, 5, &[(wrist.0 - 1.4, wrist.1), (wrist.0 + dir * 1.5, wrist.1 - 5. * size), (wrist.0 + 1.4, wrist.1)]);
        self.now = old;
    }
}

/// The main surface of a kin, from its plan and type.
pub fn body_stuff(r: &Row) -> Stuff {
    let has = |n: &str| r.art.split(' ').any(|f| f == n);
    let plan = r.art.split(' ').next().unwrap_or("");
    match plan {
        _ if has("core") || has("cog") => Stuff::Metal,
        "golem" if r.ty == Ty::Moss => Stuff::Leaf,
        "golem" => Stuff::Rock,
        "bird" | "flyer" if !has("mouse") && !has("cat") && !has("bat") => Stuff::Feather,
        "drake" | "serp" | "fish" => Stuff::Scale,
        "bulb" => Stuff::Leaf,
        "quad" | "stag" | "prowl" | "hulk" | "imp" | "brute" | "moth" | "flyer" => if r.ty == Ty::Stone { Stuff::Rock } else { Stuff::Fur },
        "blob" if r.ty == Ty::Stone => Stuff::Rock,
        "blob" if r.ty == Ty::Gloom && !has("sleepy") && !has("one") => Stuff::Fur,
        _ => Stuff::Smooth,
    }
}

pub fn palette(c: [Rgb; 3]) -> Vec<Rgb> {
    vec![c[0], c[1], mix(c[0], 0xfff4e0, 0.68), c[2], mix(c[0], 0x2f2258, 0.42), 0xf6efe0]
}

/// Lays out one body plan. Returns None for an unknown name.
#[rustfmt::skip]
fn plan(k: &mut Kit, name: &str) -> Option<At> {
    let at = |h: [f32; 3], b: [f32; 3], t: [f32; 2], c: [f32; 4]| At { hx: h[0], hy: h[1], hr: h[2], bx: b[0], by: b[1], bw: b[2], tx: t[0], ty: t[1], cx: c[0], cy: c[1], rx: c[2], ry: c[3] };
    let mut skull = true;
    let a = match name {
        "quad" => {
            k.limb(FAR, 4, &[(20., 55., 6.5), (14., 62., 4.), (18., 69., 3.)]); k.paw(FAR, 4, 19.5, 71.5, 4.2, false);
            k.limb(FAR, 4, &[(48., 55., 5.), (50., 63., 3.6), (50., 70., 3.)]); k.paw(FAR, 4, 52., 71.5, 4.2, false);
            k.limb(TORSO, 0, &[(22., 50., 10.5), (33., 52., 11.), (44., 50., 11.5), (51., 42., 9.)]);
            k.p(NEAR, E(24., 55., 8.5, 9.5, 14., 0)); k.limb(NEAR, 0, &[(22., 60., 5.5), (19.5, 65., 3.9), (25., 70.5, 3.3)]); k.paw(NEAR, 0, 27., 72., 4.8, false);
            k.limb(NEAR, 0, &[(43., 54., 6.4), (41., 63., 4.2), (42., 70., 3.5)]); k.paw(NEAR, 0, 44., 72., 4.8, false);
            at([55., 35., 14.], [30., 41., 12.], [13., 49.], [33., 53., 19., 12.]) }
        "stag" => {
            k.limb(FAR, 4, &[(19., 48., 6.5), (14., 56., 3.4), (18., 64., 2.2), (17., 71., 2.2)]); k.paw(FAR, 4, 18., 72.5, 3., false);
            k.limb(FAR, 4, &[(45., 48., 5.), (48., 57., 3.), (47., 65., 2.2), (48., 71., 2.2)]); k.paw(FAR, 4, 49., 72.5, 3., false);
            k.limb(TORSO, 0, &[(20., 44., 9.5), (31., 45., 9.5), (43., 43., 10.5)]);
            k.p(NEAR, E(22., 48., 7.5, 9., 16., 0)); k.limb(NEAR, 0, &[(21., 53., 5.), (17.5, 59., 3.2), (23., 66., 2.5), (22.5, 71., 2.5)]); k.paw(NEAR, 0, 24., 73., 3.4, false);
            k.limb(NEAR, 0, &[(42., 48., 5.6), (41., 58., 3.4), (43., 66., 2.5), (42.5, 71., 2.5)]); k.paw(NEAR, 0, 44., 73., 3.4, false);
            k.limb(NEAR, 0, &[(44., 42., 8.), (50., 32., 6.2), (55., 23., 5.8)]);
            at([58., 19., 9.8], [28., 36., 11.], [11., 41.], [30., 46., 18., 10.]) }
        "prowl" => {
            // Low-slung hunter: long back, high shoulders, head carried forward.
            k.limb(FAR, 4, &[(17., 50., 7.), (9., 58., 4.4), (12., 65., 3.2), (10., 70., 3.)]); k.paw(FAR, 4, 11.5, 72., 4.6, true);
            k.limb(FAR, 4, &[(48., 48., 6.), (54., 57., 4.2), (55., 65., 3.2), (57., 70., 3.)]); k.paw(FAR, 4, 59., 72., 4.8, true);
            k.limb(TORSO, 0, &[(19., 46., 9.5), (30., 47., 8.6), (41., 44., 10.5), (48., 38., 9.), (54., 32., 8.)]);
            k.p(NEAR, E(20., 50., 8.5, 10., 24., 0)); k.limb(NEAR, 0, &[(18., 56., 6.), (15., 61., 4.), (22., 67., 3.2), (21., 71., 3.)]); k.paw(NEAR, 0, 23., 72.5, 5., true);
            k.p(NEAR, E(43., 46., 7.5, 9.5, -14., 0)); k.limb(NEAR, 0, &[(43., 52., 5.6), (40., 60., 4.), (43., 67., 3.2), (43., 71., 3.)]); k.paw(NEAR, 0, 45., 72.5, 5., true);
            at([58., 28., 11.5], [30., 38., 12.], [10., 44.], [29., 47., 18., 9.]) }
        "hulk" => {
            k.limb(FAR, 4, &[(18., 52., 8.), (13., 61., 6.), (15., 69., 5.4)]); k.paw(FAR, 4, 16., 71., 6.4, true);
            k.limb(FAR, 4, &[(53., 52., 8.), (56., 61., 6.), (56., 69., 5.4)]); k.paw(FAR, 4, 58., 71., 6.4, true);
            k.limb(TORSO, 0, &[(20., 49., 13.), (33., 44., 16.), (46., 43., 15.), (55., 42., 11.)]); k.p(TORSO, E(34., 53., 20., 11., 0., 0));
            k.limb(NEAR, 0, &[(24., 54., 10.), (21., 63., 7.), (24., 69., 6.2)]); k.paw(NEAR, 0, 26., 71.5, 7.2, true);
            k.limb(NEAR, 0, &[(47., 52., 9.), (45., 62., 7.), (46., 69., 6.2)]); k.paw(NEAR, 0, 48., 71.5, 7.2, true);
            at([60., 40., 13.], [32., 30., 16.], [8., 45.], [34., 48., 25., 16.]) }
        "imp" => {
            k.limb(FAR, 4, &[(34., 63., 6.), (31., 69., 4.)]); k.paw(FAR, 4, 32., 72., 6., false);
            k.limb(TORSO, 0, &[(41., 47., 8.5), (39., 56., 11.5), (39., 62., 11.)]);
            k.limb(NEAR, 0, &[(45., 63., 6.8), (47., 69., 4.6)]); k.paw(NEAR, 0, 49., 72., 6.4, false);
            k.limb(FAR, 4, &[(33., 48., 4.), (25., 54., 3.6), (24., 60., 3.4)]);
            k.limb(NEAR, 0, &[(48., 49., 4.4), (55., 55., 3.7), (60., 52., 3.6)]); k.paw(NEAR, 0, 61., 51., 3.8, false);
            at([43., 29., 15.], [30., 47., 7.], [28., 63.], [42., 58., 10., 11.]) }
        "brute" => {
            k.limb(FAR, 4, &[(31., 60., 8.), (28., 68., 6.5)]); k.paw(FAR, 4, 29., 71.5, 7.6, true);
            k.limb(FAR, 4, &[(24., 34., 8.), (12., 45., 6.5), (12., 56., 6.8)]); k.paw(FAR, 4, 12., 60., 6., true);
            k.limb(TORSO, 0, &[(38., 34., 16.), (38., 46., 17.), (39., 56., 15.)]);
            k.limb(NEAR, 0, &[(47., 60., 8.5), (49., 68., 6.8)]); k.paw(NEAR, 0, 51., 71.5, 8., true);
            k.limb(NEAR, 0, &[(53., 35., 8.8), (64., 46., 6.8), (65., 57., 7.2)]); k.paw(NEAR, 0, 66., 61., 6.4, true);
            at([45., 19., 12.], [26., 24., 11.], [20., 58.], [42., 50., 12., 14.]) }
        "bird" => {
            for (x, z) in [(33., FAR), (43., NEAR)] { k.limb(z, 3, &[(x, 62., 2.2), (x - 1., 68., 1.5), (x, 72., 1.5)]); k.limb(z, 3, &[(x - 3.5, 73.5, 1.), (x, 72., 1.4), (x + 5., 73.5, 1.)]); k.limb(z, 3, &[(x, 72., 1.4), (x + 2., 74.2, 1.)]); }
            k.limb(TORSO, 0, &[(26., 55., 9.), (36., 52., 14.), (43., 47., 12.5), (48., 37., 9.5)]);
            for (i, d) in [0f32, 5., 10.].into_iter().enumerate() { k.blade(ON, if i == 1 { 4 } else { 1 }, (31. - d * 0.2, 48. + d * 0.55), (10. + d * 1.2, 57. + d * 0.8), 4.6); }
            k.limb(ON, 1, &[(35., 46., 6.5), (29., 52., 5.5), (23., 56., 3.)]);
            at([49., 29., 13.], [28., 41., 9.], [18., 57.], [43., 55., 11., 10.]) }
        "flyer" => {
            k.wing(BEHIND, (34., 43.), -1., 0.98, 12.); k.wing(BEHIND, (49., 43.), 1., 0.98, 12.);
            k.limb(TORSO, 0, &[(44., 39., 8.), (41., 48., 11.5), (38., 58., 9.)]);
            for (x, z) in [(36., FAR), (44., NEAR)] { k.limb(z, 0, &[(x, 61., 4.4), (x + 2., 67., 2.6)]); for d in [-3f32, 0., 3.] { k.limb(z, 3, &[(x + 2., 68., 1.4), (x + 3. + d, 73., 0.9)]); } }
            at([46., 27., 11.5], [36., 40., 7.], [34., 63.], [43., 53., 8.5, 11.]) }
        "fish" => {
            skull = false;
            k.blade(FAR, 1, (36., 58.), (24., 74.), 5.); k.blade(FAR, 4, (44., 60.), (38., 74.), 4.);
            for (x, u, v) in [(48., 40., 14.), (41., 30., 13.), (34., 21., 17.)] { k.blade(RIDGE, 1, (x, 32.), (u, v), 4.6); }
            k.limb(TORSO, 0, &[(20., 45., 4.), (32., 44., 12.), (44., 44., 17.), (54., 44., 15.)]);
            k.p(MARK, M(43., 57., 24., 8., 0., 2)); k.p(MARK, L(44., 36., 0.5, 42., 52., 0.5, 4));
            for (u, v) in [(26., 62.), (22., 55.)] { k.blade(NEAR, 1, (39., 50.), (u, v), 3.6); }
            at([54., 40., 14.], [38., 27., 11.], [19., 45.], [38., 46., 18., 12.]) }
        "serp" => {
            k.limb(FAR, 0, &[(14., 60., 4.), (24., 55., 6.5), (42., 55., 7.5), (56., 60., 7.5)]);
            k.limb(TORSO, 0, &[(57., 61., 7.5), (50., 68., 8.), (32., 69., 8.5), (18., 65., 8.), (22., 56., 7.5), (36., 52., 7.8), (47., 44., 7.5), (45., 34., 7.), (50., 27., 7.)]);
            for (x, y, t) in [(50., 44., -40.), (49.5, 37., 0.), (47., 50., -50.)] { k.p(MARK, M(x, y, 4.2, 2.6, t, 2)); }
            for x in [26f32, 34., 42., 50.] { k.p(MARK, M(x, 73.5, 3.6, 2.4, 0., 2)); }
            at([54., 21., 12.], [24., 48., 9.], [11., 60.], [34., 66., 22., 7.]) }
        "bug" => {
            for (x, d) in [(24., -9.), (35., -1.), (45., 5.)] { k.limb(FAR, 4, &[(x + 2., 55., 2.2), (x + d + 3., 58., 1.8), (x + d * 1.5 + 4., 72., 1.1)]); }
            k.p(TORSO, E(22., 51., 14.5, 12., -14., 0)); k.p(TORSO, E(40., 51., 10.5, 10., 0., 0));
            for d in [-6f32, 0., 6.] { k.p(MARK, M(20. + d, 51., 0.8, 13., 14., 4)); }
            k.poly(ON, 1, &[(38., 41.), (24., 38.), (8., 48.), (10., 57.), (26., 53.), (37., 49.)]); k.p(ON, L(37., 45., 0.5, 11., 52., 0.4, 4));
            for (x, d) in [(28., -7.), (38., 1.), (47., 7.)] { k.limb(NEAR, 0, &[(x, 57., 2.6), (x + d, 61., 2.2), (x + d * 1.4, 73., 1.2)]); }
            at([55., 42., 12.], [24., 39., 10.], [9., 50.], [22., 53., 13., 10.]) }
        "moth" => {
            for s in [-1f32, 1.] {
                let q = |x: f32, y: f32| (42. + s * x, y);
                k.poly(BEHIND, 4, &[q(4., 50.), q(27., 50.), q(33., 64.), q(24., 73.), q(12., 66.)]);
                k.poly(BEHIND, 1, &[q(3., 38.), q(20., 14.), q(37., 8.), q(39., 24.), q(31., 46.), q(5., 52.)]);
                let e = q(27., 26.); k.p(BEHIND, M(e.0, e.1, 6.5, 7., 0., 3)); k.p(BEHIND, M(e.0, e.1, 3.8, 4.2, 0., 4)); k.p(BEHIND, M(e.0 - 1., e.1 - 1., 1.4, 1.6, 0., 5));
                let e = q(23., 61.); k.p(BEHIND, M(e.0, e.1, 3.6, 4., 0., 3));
                for (x, y) in [(36., 12.), (38., 23.), (31., 44.)] { let (a, b) = (q(6., 42.), q(x, y)); k.p(BEHIND, L(a.0, a.1, 0.5, b.0, b.1, 0.35, 4)); }
            }
            k.limb(TORSO, 0, &[(42., 44., 8.5), (42., 55., 7.), (42., 68., 3.6)]); for y in [55f32, 60., 65.] { k.p(MARK, M(42., y, 8., 0.8, 0., 4)); }
            for i in 0..7 { let d = i as f32 * 3.4 - 10.; k.blade(ON, 2, (43., 40.), (43. + d, 51. - d.abs() * 0.25), 2.4); }
            at([43., 31., 11.5], [40., 44., 5.], [42., 68.], [42., 54., 7.5, 14.]) }
        "blob" => {
            skull = false;
            for (x, z) in [(29f32, FAR), (52., NEAR)] { k.p(z, E(x, 71.5, 7.5, 4., 0., if z == FAR { 4 } else { 0 })); for d in [0f32, 3.] { k.p(z, M(x + d, 72.5, 0.45, 2., 0., 4)); } }
            k.limb(TORSO, 0, &[(41., 42., 15.5), (40., 51., 19.5), (39., 55., 19.5)]);
            k.p(FAR, E(18., 55., 5.5, 4., 40., 4)); k.p(NEAR, E(61., 56., 5.5, 4., -36., 0));
            at([43., 47., 16.5], [38., 28., 13.], [20., 60.], [41., 58., 15., 11.]) }
        "wisp" => {
            skull = false;
            k.limb(FAR, 4, &[(28., 46., 12.), (20., 60., 7.), (9., 65., 3.5), (4., 60., 1.2)]);
            k.limb(TORSO, 0, &[(41., 35., 17.5), (38., 47., 14.), (34., 58., 9.), (40., 67., 5.), (49., 72., 2.4), (54., 69., 1.)]);
            k.limb(FAR, 4, &[(25., 40., 5.), (14., 41., 3.6), (9., 34., 2.2)]);
            k.limb(NEAR, 0, &[(56., 42., 5.4), (66., 47., 4.), (71., 41., 2.6)]);
            at([43., 33., 16.], [36., 18., 11.], [24., 58.], [41., 48., 11., 8.]) }
        "shell" => {
            k.limb(FAR, 4, &[(17., 60., 6.), (12., 67., 5.)]); k.paw(FAR, 4, 12., 71., 5.4, true);
            k.limb(FAR, 4, &[(48., 60., 6.), (52., 67., 4.6)]); k.paw(FAR, 4, 54., 71., 5.2, true);
            k.limb(TORSO, 0, &[(12., 61., 6.), (32., 62., 9.), (50., 58., 8.), (56., 52., 7.)]);
            k.p(ON, E(31., 60., 25.5, 6., -2., 2)); k.limb(ON, 1, &[(17., 49., 9.), (30., 43., 15.), (44., 49., 9.5)]);
            for (x, y, w) in [(30., 38., 6.5), (18., 48., 5.), (30., 50., 5.4), (43., 48., 5.2)] { let c = [(x - w, y), (x - w * 0.5, y - w * 0.85), (x + w * 0.5, y - w * 0.85), (x + w, y), (x + w * 0.5, y + w * 0.8), (x - w * 0.5, y + w * 0.8)]; k.poly(ON, 1, &c); }
            k.limb(NEAR, 0, &[(25., 64., 6.4), (22., 69., 5.4)]); k.paw(NEAR, 0, 23., 72., 6., true);
            at([61., 45., 11.5], [30., 28., 14.], [9., 60.], [31., 46., 21., 14.]) }
        "crab" => {
            skull = false;
            for (x, d) in [(24., -11.), (30., -6.), (51., 6.), (57., 11.)] { k.limb(FAR, 4, &[(x, 57., 3.), (x + d, 59., 2.4), (x + d * 1.35, 73., 1.2)]); }
            for (s, z) in [(-1f32, FAR), (1., NEAR)] {
                let q = |x: f32| 41. + s * x;
                k.limb(z, 0, &[(q(18.), 50., 4.4), (q(29.), 46., 3.8), (q(30.), 38., 4.2)]);
                k.limb(z, 1, &[(q(30.), 36., 5.5), (q(33.), 27., 6.5), (q(31.), 18., 3.), (q(27.), 13., 1.)]); k.limb(z, 1, &[(q(28.), 32., 3.6), (q(24.), 25., 3.), (q(24.), 18., 1.)]);
            }
            k.limb(TORSO, 0, &[(28., 53., 11.), (41., 51., 14.), (54., 53., 11.)]);
            for x in [22f32, 41., 60.] { k.poly(RIDGE, 1, &[(x - 3.5, 46.), (x, 36. + (x - 41.).abs() * 0.3), (x + 3.5, 46.)]); }
            at([43., 48., 14.5], [40., 38., 13.], [20., 58.], [41., 58., 17., 7.]) }
        "bulb" => {
            skull = false;
            for (a, b) in [((28., 62.), (5., 55.)), ((28., 64.), (9., 70.)), ((53., 62.), (76., 55.)), ((53., 64.), (72., 71.))] { k.blade(FAR, 1, a, b, 5.6); }
            for x in [32f32, 48.] { k.limb(FAR, 4, &[(x, 66., 4.), (x + (x - 40.) * 0.3, 71., 3.)]); k.paw(FAR, 4, x + (x - 40.) * 0.3 + 1., 72.5, 4.4, false); }
            k.limb(TORSO, 0, &[(40., 58., 16.), (40., 48., 15.), (40., 36., 7.), (41., 27., 2.)]);
            for x in [30f32, 50.] { k.p(MARK, L(40., 28., 0.4, x, 46., 0.4, 4)); }
            at([42., 50., 14.5], [40., 30., 6.], [22., 64.], [42., 60., 13., 9.]) }
        "golem" => {
            skull = false;
            for (x, c, z) in [(29., 4, FAR), (50., 0, NEAR)] { k.poly(z, c, &[(x - 8., 58.), (x + 7., 58.), (x + 8., 70.), (x + 10., 74.), (x - 9., 74.), (x - 8., 68.)]); }
            k.poly(TORSO, 0, &[(24., 62.), (15., 38.), (25., 25.), (56., 24.), (66., 38.), (57., 63.)]); k.poly(TORSO, 4, &[(26., 63.), (28., 56.), (54., 56.), (56., 63.)]);
            for (x, s, z) in [(12f32, -1f32, FAR), (69., 1., NEAR)] {
                k.poly(z, 1, &[(x - 8., 36.), (x - 5., 26.), (x + 5., 26.), (x + 8., 36.), (x + 4., 42.), (x - 4., 42.)]);
                k.poly(z, 0, &[(x - 4.5, 42.), (x + 4.5, 42.), (x + 6. + s, 54.), (x - 6. + s, 54.)]); k.poly(z, 1, &[(x - 8. + s, 54.), (x + 7. + s, 53.), (x + 8. + s, 62.), (x + 3. + s, 67.), (x - 5. + s, 67.), (x - 9. + s, 61.)]);
            }
            k.poly(CROWN, 1, &[(28., 27.), (27., 14.), (34., 7.), (49., 7.), (55., 14.), (54., 27.)]); k.poly(CROWN, 4, &[(30., 27.), (30., 18.), (53., 17.), (53., 27.)]);
            at([41., 22., 11.5], [40., 8., 12.], [18., 60.], [41., 45., 15., 10.]) }
        "drake" => {
            k.limb(TAIL, 0, &[(33., 60., 9.), (20., 68., 6.), (9., 66., 4.), (3., 57., 1.4)]);
            k.limb(FAR, 4, &[(34., 56., 7.5), (31., 65., 5.)]); k.paw(FAR, 4, 32., 71., 6.4, true);
            k.limb(FAR, 4, &[(36., 44., 3.6), (30., 52., 2.8), (34., 57., 2.4)]);
            k.limb(TORSO, 0, &[(37., 58., 12.), (38., 48., 12.5), (43., 38., 9.5), (47., 29., 7.), (52., 23., 7.)]);
            k.limb(NEAR, 0, &[(44., 58., 8.5), (48., 65., 5.6), (45., 70., 4.6)]); k.paw(NEAR, 0, 48., 72., 7., true);
            k.limb(NEAR, 0, &[(46., 44., 4.4), (52., 51., 3.2), (58., 48., 2.8)]); k.paw(NEAR, 0, 60., 47.5, 3., true);
            at([55., 20., 11.], [28., 40., 9.], [4., 60.], [44., 53., 8., 14.]) }
        "jelly" => {
            skull = false;
            for (i, x) in [22f32, 30., 38., 46., 54., 60.].into_iter().enumerate() { let s = if i % 2 == 0 { 1. } else { -1. }; let z = if i % 2 == 0 { BEHIND } else { FAR }; k.limb(z, if i % 2 == 0 { 4 } else { 1 }, &[(x, 42., 3.4), (x - 4. * s, 52., 3.), (x + 2. * s, 61., 2.3), (x - 3. * s, 70. - (i % 3) as f32 * 3., 1.)]); }
            k.limb(TORSO, 0, &[(28., 36., 11.), (40., 29., 16.), (53., 36., 11.)]); k.p(TORSO, E(40.5, 40., 24., 7., 0., 0));
            for i in 0..6 { let x = 21. + i as f32 * 7.8; k.p(ON, E(x, 45., 4.4, 3.6, 0., 1)); }
            at([42., 32., 15.5], [40., 14., 11.], [24., 52.], [40., 38., 18., 7.]) }
        "frog" => {
            k.limb(FAR, 4, &[(20., 58., 7.), (10., 65., 5.), (18., 71., 3.)]); k.paw(FAR, 4, 14., 72.5, 7., false);
            k.limb(TORSO, 0, &[(24., 60., 10.), (36., 55., 13.5), (46., 48., 13.)]);
            k.limb(NEAR, 0, &[(30., 60., 9.), (19., 65., 6.), (30., 70., 3.8)]); k.paw(NEAR, 0, 32., 72.6, 8., false);
            k.limb(NEAR, 0, &[(49., 57., 5.4), (53., 64., 3.6), (51., 70., 3.2)]); k.paw(NEAR, 0, 54., 72.6, 6., false);
            for x in [38f32, 55.] { k.p(CROWN, E(x, 29., 6.4, 6.4, 0., 0)); }
            at([47., 38., 16.], [26., 45., 9.], [15., 58.], [43., 60., 11., 9.]) }
        "grub" => {
            for (i, (x, y)) in [(10., 66.), (19., 63.), (29., 63.), (39., 60.), (47., 53.)].into_iter().enumerate() {
                let w = 7. + i as f32 * 0.9;
                k.limb(FAR, 4, &[(x + 1., y + 5., 2.6), (x + 1.5, 73., 1.8)]); k.p(TORSO, E(x, y, w, w * 1.08, 0., if i % 2 == 0 { 0 } else { 1 })); k.p(TORSO, M(x + 0.5, y + w * 0.75, w, w * 0.45, 0., 2));
                k.p(ON, E(x - 1., y - w * 0.55, 1.5, 1.4, 0., 3));
            }
            at([54., 38., 13.], [26., 53., 13.], [4., 66.], [34., 62., 22., 8.]) }
        _ => return None,
    };
    if matches!(name, "drake" | "serp") {
        // A real muzzle: brow, snout, jaw line and nostril.
        let h = |dx: f32, dy: f32| (a.hx + dx * a.hr, a.hy + dy * a.hr);
        let (p, q, w) = (h(0.35, 0.22), h(0.95, 0.28), h(1.38, 0.32));
        k.limb(HEAD, 0, &[(a.hx, a.hy, a.hr * 0.8), (p.0, p.1, a.hr * 0.68), (q.0, q.1, a.hr * 0.5), (w.0, w.1, a.hr * 0.36)]);
        let j = h(0.95, 0.62); k.p(HEAD, M(j.0, j.1, a.hr * 0.75, a.hr * 0.2, 4., 2));
        let (u, v) = (h(0.42, 0.55), h(1.55, 0.46)); k.p(FACE, L(u.0, u.1, 0.42, v.0, v.1, 0.42, 4));
        let n = h(1.5, 0.12); k.p(FACE, M(n.0, n.1, 0.9, 0.6, -20., 4));
        skull = false;
        k.p(HEAD, E(a.hx - a.hr * 0.05, a.hy - a.hr * 0.05, a.hr * 0.9, a.hr * 0.8, 0., 0));
    }
    if skull {
        k.p(HEAD, E(a.hx, a.hy - a.hr * 0.06, a.hr, a.hr * 0.88, 0., 0));
        k.p(HEAD, E(a.hx + a.hr * 0.14, a.hy + a.hr * 0.34, a.hr * 0.84, a.hr * 0.54, 0., 0));
    }
    Some(a)
}

/// Adds one feature. Returns false for an unknown name.
#[rustfmt::skip]
fn feature(k: &mut Kit, a: &At, name: &str) -> bool {
    let (x, y, r) = (a.hx, a.hy, a.hr);
    let h = |dx: f32, dy: f32| (x + dx * r, y + dy * r); // relative to the head
    let (bx, by, bw) = (a.bx, a.by, a.bw);
    let (tx, ty) = (a.tx, a.ty);
    let (cx, cy, rx, ry) = (a.cx, a.cy, a.rx, a.ry);
    match name {
        // ---- ears and horns
        "cat" => for s in [-1f32, 1.] { k.poly(CROWN, 0, &[h(s * 0.95, -0.2), h(s * 1.02, -1.05), h(s * 0.92, -1.72), h(s * 0.5, -1.25), h(s * 0.08, -0.75)]); k.poly(CROWN, 1, &[h(s * 0.8, -0.5), h(s * 0.85, -1.05), h(s * 0.82, -1.45), h(s * 0.52, -1.1), h(s * 0.32, -0.7)]); },
        "bear" => for s in [-1f32, 1.] { let q = h(s * 0.72, -0.78); k.p(CROWN, E(q.0, q.1, r * 0.34, r * 0.34, 0., 0)); k.p(CROWN, M(q.0, q.1, r * 0.18, r * 0.18, 0., 1)); },
        "mouse" => for s in [-1f32, 1.] { let q = h(s * 0.82, -0.85); k.p(CROWN, E(q.0, q.1, r * 0.55, r * 0.6, 0., 0)); k.p(CROWN, M(q.0, q.1, r * 0.34, r * 0.4, 0., 1)); },
        "hare" => for s in [-1f32, 1.] { let (p, q) = (h(s * 0.35, -0.7), h(s * 0.62, -2.1)); k.p(CROWN, L(p.0, p.1, r * 0.26, q.0, q.1, r * 0.2, 0)); k.p(CROWN, M((p.0 + q.0) / 2., (p.1 + q.1) / 2., r * 0.11, r * 0.6, s * 11., 1)); },
        "flop" => for s in [-1f32, 1.] { let (p, q, w) = (h(s * 0.72, -0.62), h(s * 1.18, -0.2), h(s * 1.12, 0.5)); k.limb(if s < 0. { CROWN } else { FACE }, 1, &[(p.0, p.1, r * 0.2), (q.0, q.1, r * 0.27), (w.0, w.1, r * 0.2)]); },
        "tuft" => for s in [-1f32, 1.] { for (d, t) in [(1.35f32, -1.2f32), (1.0, -1.55), (0.62, -1.3)] { let b = h(s * d, t); k.blade(CROWN, 1, h(s * 0.6, -0.5), b, r * 0.2); } },
        "horn" => { k.poly(FRONT, 3, &[h(0.0, -0.7), h(0.42, -2.0), h(0.44, -0.72)]); for t in [-1.0f32, -1.35] { let (p, q) = (h(0.1, t), h(0.42, t - 0.12)); k.p(FRONT, L(p.0, p.1, 0.4, q.0, q.1, 0.4, 4)); } }
        "nub" => for s in [-1f32, 1.] { k.poly(CROWN, 5, &[h(s * 0.62, -0.6), h(s * 0.62, -1.3), h(s * 0.2, -0.75)]); },
        "bull" => for s in [-1f32, 1.] { let (p, q, w) = (h(s * 0.7, -0.5), h(s * 1.35, -0.75), h(s * 1.45, -1.45)); k.p(CROWN, L(p.0, p.1, r * 0.22, q.0, q.1, r * 0.17, 5)); k.p(CROWN, L(q.0, q.1, r * 0.17, w.0, w.1, r * 0.06, 5)); },
        "ram" => for s in [-1f32, 1.] { let q = h(s * 0.95, -0.25); k.p(FACE, E(q.0, q.1, r * 0.48, r * 0.52, 0., 5)); k.p(FACE, M(q.0, q.1, r * 0.3, r * 0.33, 0., 4)); k.p(FACE, M(q.0, q.1, r * 0.17, r * 0.19, 0., 5)); },
        "antler" => for s in [-1f32, 1.] {
            let j = |a: f32, b: f32, w: f32| { let q = h(s * a, b); (q.0, q.1, r * w) };
            k.limb(CROWN, 1, &[j(0.35, -0.7, 0.17), j(0.75, -1.25, 0.14), j(0.85, -1.75, 0.12), j(0.6, -2.1, 0.05)]);
            k.limb(CROWN, 1, &[j(0.75, -1.25, 0.12), j(1.25, -1.35, 0.1), j(1.5, -1.75, 0.04)]);
            k.limb(CROWN, 1, &[j(0.85, -1.7, 0.1), j(1.2, -1.95, 0.08), j(1.25, -2.2, 0.04)]); k.limb(CROWN, 1, &[j(0.62, -1.1, 0.1), j(0.35, -1.45, 0.04)]);
        },
        "feel" => for (s, d) in [(-0.35f32, -0.75f32), (0.45, 1.05)] { let (p, q) = (h(s, -0.8), h(d, -1.7)); k.p(CROWN, L(p.0, p.1, 1.2, q.0, q.1, 1., 4)); k.p(CROWN, E(q.0, q.1, r * 0.22, r * 0.22, 0., 3)); },
        "stalk" => for s in [-0.45f32, 0.6] { let (p, q) = (h(s, -0.5), h(s * 1.15, -1.25)); k.p(CROWN, L(p.0, p.1, r * 0.16, q.0, q.1, r * 0.16, 0)); k.p(FRONT, E(q.0, q.1, r * 0.34, r * 0.34, 0., 5)); k.p(FRONT, I(q.0 + 1., q.1, r * 0.2)); },
        // ---- on and around the head
        "crest" => for (i, d) in [(-1.35f32, -0.85f32), (-1.1, -1.35), (-0.6, -1.75), (0.0, -1.7)].into_iter().enumerate() { k.blade(CROWN, if i % 2 == 0 { 1 } else { 3 }, h(-0.1 + i as f32 * 0.08, -0.5), h(d.0, d.1), r * 0.2); },
        "mane" => {
            k.now = Stuff::Fur;
            for i in 0..13 { let an = (95. + i as f32 * 24.) .to_radians(); let l = 1.75 - (an.cos() * 0.25); k.blade(CROWN, if i % 3 == 1 { 4 } else { 1 }, h(an.cos() * 0.5, an.sin() * 0.5), h(an.cos() * l, an.sin() * l * 0.95 + 0.12), r * 0.34); }
            for i in 0..11 { let an = (80. + i as f32 * 30.).to_radians(); k.blade(CROWN, 1, h(an.cos() * 0.4, an.sin() * 0.4), h(an.cos() * 1.38, an.sin() * 1.3), r * 0.32); }
        }
        "bloom" => { k.now = Stuff::Leaf; for i in 0..9 { let an = i as f32 * 0.698; k.blade(CROWN, if i % 2 == 0 { 1 } else { 4 }, h(an.cos() * 0.5, an.sin() * 0.5), h(an.cos() * 1.8, an.sin() * 1.65), r * 0.42); } for i in 0..9 { let an = i as f32 * 0.698 + 0.35; k.blade(CROWN, 1, h(an.cos() * 0.4, an.sin() * 0.4), h(an.cos() * 1.42, an.sin() * 1.32), r * 0.36); } }
        "rays" => for i in 0..9 { let an = i as f32 * 0.698 + 0.2; let (c, s) = (an.cos(), an.sin()); k.poly(CROWN, 3, &[h(c * 0.9 - s * 0.2, s * 0.9 + c * 0.2), h(c * 1.6, s * 1.55), h(c * 0.9 + s * 0.2, s * 0.9 - c * 0.2)]); },
        "hood" => { k.poly(CROWN, 1, &[h(-0.7, -0.9), h(-1.75, 0.1), h(-1.35, 1.25), h(-0.2, 1.75), h(1.15, 1.2), h(0.8, -0.7)]); for s in [-1f32, 1.] { let q = h(s * 1.05 - 0.25, 0.6); k.p(CROWN, M(q.0, q.1, r * 0.24, r * 0.32, 0., 3)); k.p(CROWN, M(q.0, q.1, r * 0.11, r * 0.17, 0., 4)); } }
        "cap" => { let q = h(0.0, -1.0); k.p(FRONT, E(q.0, q.1, r * 1.3, r * 0.62, 0., 1)); for (dx, dy) in [(-0.65f32, -1.0f32), (0.0, -1.28), (0.6, -0.96)] { let q = h(dx, dy); k.p(FRONT, M(q.0, q.1, r * 0.2, r * 0.14, 0., 3)); } }
        "crown" => for (dx, t) in [(-0.6f32, 1.35f32), (0.0, 1.8), (0.6, 1.35)] { k.poly(CROWN, 3, &[h(dx - 0.24, -0.55), h(dx * 1.25 - 0.1, -t), h(dx * 1.25 + 0.12, -t), h(dx + 0.24, -0.55)]); },
        "sprig" => { let (p, q) = (h(0.0, -0.75), h(-0.05, -1.3)); k.limb(CROWN, 1, &[(p.0, p.1, 1.5), (q.0, q.1, 1.1)]); k.now = Stuff::Leaf; k.blade(CROWN, 1, q, h(-0.95, -1.85), r * 0.24); k.blade(CROWN, 1, q, h(0.75, -2.0), r * 0.26); }
        "flower" => { let q = h(-0.5, -0.85); k.now = Stuff::Leaf; for i in 0..6 { let an = i as f32 * 1.047; k.blade(FRONT, 1, q, (q.0 + an.cos() * r * 0.62, q.1 + an.sin() * r * 0.58), r * 0.2); } k.p(FRONT, E(q.0, q.1, r * 0.18, r * 0.18, 0., 3)); }
        "witch" => { let q = h(0.0, -0.72); k.poly(FRONT, 1, &[h(-0.75, -0.75), h(-0.45, -1.9), h(-0.85, -2.25), h(0.15, -2.0), h(0.75, -0.75)]); k.p(FRONT, E(q.0, q.1, r * 1.3, r * 0.24, 0., 1)); let q = h(0.0, -0.98); k.p(FRONT, M(q.0, q.1, r * 0.75, r * 0.12, 0., 3)); }
        "helm" => { let q = h(0.0, -0.35); k.p(FACE, M(q.0, q.1 - r * 0.3, r * 1.05, r * 0.55, 0., 1)); k.poly(CROWN, 3, &[h(-0.2, -0.8), h(-0.9, -1.5), h(-0.1, -1.7), h(0.45, -0.8)]); }
        "wick" => { let (p, q) = (h(0.0, -0.8), h(0.0, -1.1)); k.p(CROWN, L(p.0, p.1, 1.2, q.0, q.1, 1.2, 4)); k.p(FRONT, F(q.0, q.1 + 1., r * 1.05, 3)); }
        "blaze" => for (dx, s) in [(-0.5f32, 1.05f32), (0.05, 1.4), (0.55, 0.95)] { let q = h(dx, -0.62); k.p(CROWN, F(q.0, q.1, r * s, 3)); },
        "lure" => { let (p, q, w) = (h(-0.1, -0.85), h(0.35, -1.7), h(1.0, -1.5)); k.p(CROWN, L(p.0, p.1, 1.3, q.0, q.1, 1.1, 4)); k.p(CROWN, L(q.0, q.1, 1.1, w.0, w.1, 1., 4)); k.p(FRONT, E(w.0, w.1 + 1.5, r * 0.28, r * 0.28, 0., 3)); }
        "halo" => { let q = h(0.1, -1.55); for i in 0..14 { let an = i as f32 * 0.449; k.p(FRONT, E(q.0 + an.cos() * r * 0.8, q.1 + an.sin() * r * 0.2, 1.25, 1.1, 0., 3)); } }
        "spark" => k.poly(CROWN, 3, &[h(-0.25, -0.7), h(-0.55, -1.45), h(-0.1, -1.35), h(-0.2, -2.1), h(0.5, -1.2), h(0.25, -0.7)]),
        "leafy" => { k.now = Stuff::Leaf; for (dx, dy) in [(-1.6f32, -0.45f32), (-1.25, -1.15), (-0.6, -1.65), (0.2, -1.8), (0.95, -1.4)] { k.blade(CROWN, if dx.abs() > 1. { 4 } else { 1 }, h(dx * 0.35, -0.45 + dy * 0.12), h(dx, dy), r * 0.3); } }
        "gillf" => for s in [-1f32, 1.] { for d in [-0.55f32, -0.1, 0.35] { let (p, q) = (h(s * 0.8, d * 0.6), h(s * 1.55, d - 0.25)); k.p(CROWN, L(p.0, p.1, r * 0.13, q.0, q.1, r * 0.1, 1)); } },
        "gem" => { let q = h(0.2, -0.5); k.p(FACE, E(q.0, q.1, r * 0.19, r * 0.22, 0., 3)); }
        // ---- faces
        "muz" => { let q = h(0.42, 0.38); k.p(FACE, M(q.0, q.1, r * 0.56, r * 0.4, 0., 2)); let q = h(0.55, 0.18); k.p(FACE, M(q.0, q.1, r * 0.14, r * 0.1, 0., 4)); let q = h(0.5, 0.36); k.p(EYES, U(q.0, q.1, r * 0.17)); }
        "snoot" => { let (p, q) = (h(0.55, 0.3), h(1.02, 0.36)); k.limb(FACE, 0, &[(p.0, p.1, r * 0.46), (q.0, q.1, r * 0.34)]); let m = h(0.95, 0.48); k.p(FACE, M(m.0, m.1, r * 0.5, r * 0.26, 0., 2)); let n = h(1.28, 0.2); k.p(FACE, E(n.0, n.1, r * 0.13, r * 0.11, 0., 4)); let l = h(0.95, 0.56); k.p(EYES, U(l.0, l.1, r * 0.2)); }
        "pig" => { let q = h(0.62, 0.34); k.p(FACE, E(q.0, q.1, r * 0.46, r * 0.36, 0., 2)); for d in [-0.16f32, 0.18] { k.p(FACE, M(q.0 + d * r, q.1, r * 0.08, r * 0.13, 0., 4)); } }
        "beak" => { k.poly(FACE, 3, &[h(0.72, 0.18), h(1.35, 0.3), h(0.75, 0.52)]); k.poly(FACE, 3, &[h(0.66, -0.14), h(1.15, -0.06), h(1.68, 0.24), h(1.1, 0.24), h(0.68, 0.26)]); let q = h(0.95, 0.02); k.p(FACE, M(q.0, q.1, 0.8, 0.6, 0., 4)); }
        "hook" => k.poly(FACE, 3, &[h(0.65, -0.2), h(1.35, 0.0), h(1.4, 0.6), h(1.02, 0.36), h(0.68, 0.42)]),
        "bill" => { let q = h(1.0, 0.3); k.p(FACE, E(q.0, q.1, r * 0.55, r * 0.2, 6., 3)); }
        "long" => { let (p, q) = (h(0.6, 0.25), h(1.6, 0.75)); k.p(FACE, L(p.0, p.1, r * 0.38, q.0, q.1, r * 0.16, 0)); k.p(FACE, E(q.0, q.1, 1.8, 1.6, 0., 4)); }
        "trunk" => { let (p, q, w) = (h(0.6, 0.2), h(1.05, 1.0), h(1.6, 0.85)); k.p(FACE, L(p.0, p.1, r * 0.3, q.0, q.1, r * 0.22, 0)); k.p(FACE, L(q.0, q.1, r * 0.22, w.0, w.1, r * 0.17, 0)); }
        "tusk" => for d in [0.2f32, 0.85] { k.poly(FACE, 5, &[h(d, 0.42), h(d + 0.2, -0.1), h(d + 0.24, 0.5)]); },
        "ivory" => for d in [0.22f32, 0.72] { k.poly(FACE, 5, &[h(d - 0.13, 0.42), h(d - 0.08, 1.0), h(d + 0.02, 1.45), h(d + 0.1, 0.95), h(d + 0.13, 0.42)]); },
        "fang" => for d in [0.15f32, 0.62] { k.poly(FACE, 5, &[h(d - 0.1, 0.4), h(d, 0.78), h(d + 0.12, 0.4)]); },
        "whisk" => for d in [0.2f32, 0.42] { let (p, q) = (h(0.7, d), h(1.45, d * 1.6 - 0.2)); k.p(FACE, L(p.0, p.1, 0.45, q.0, q.1, 0.35, 5)); let (p, q) = (h(-0.35, d), h(-1.05, d * 1.6 - 0.2)); k.p(FACE, L(p.0, p.1, 0.45, q.0, q.1, 0.35, 5)); },
        "maw" => { k.poly(FACE, 4, &[h(-0.35, 0.28), h(0.25, 0.4), h(0.95, 0.2), h(0.82, 0.68), h(0.3, 0.86), h(-0.15, 0.68)]); for d in [-0.12f32, 0.18, 0.48, 0.74] { k.poly(FACE, 5, &[h(d - 0.12, 0.33), h(d, 0.58), h(d + 0.13, 0.33)]); } for d in [0.1f32, 0.42] { k.poly(FACE, 5, &[h(d - 0.09, 0.82), h(d, 0.62), h(d + 0.1, 0.82)]); } }
        "mask" => { for d in [-0.2f32, 0.6] { let q = h(d, -0.05); k.p(FACE, M(q.0, q.1, r * 0.36, r * 0.32, 0., 4)); } }
        "pale" => { let q = h(0.25, 0.15); k.p(FACE, M(q.0, q.1, r * 0.8, r * 0.68, 0., 2)); }
        "blush" => for d in [-0.38f32, 0.78] { let q = h(d, 0.3); k.p(FACE, M(q.0, q.1, r * 0.16, r * 0.1, 0., 1)); },
        "grin" => { let q = h(0.25, 0.32); k.p(EYES, U(q.0, q.1, r * 0.24)); }
        // ---- tails
        "thin" => k.limb(TAIL, 0, &[(tx + 5., ty, 2.8), (tx - 4., ty - 2., 2.4), (tx - 8., ty - 10., 2.1), (tx - 4., ty - 18., 1.9), (tx - 7., ty - 23., 1.1)]),
        "bush" => { k.now = Stuff::Fur; k.limb(TAIL, 0, &[(tx + 5., ty, 3.), (tx - 2., ty - 3., 5.4), (tx - 6., ty - 11., 7.4), (tx - 6., ty - 19., 6.), (tx - 2., ty - 27., 1.4)]); k.p(TAIL, M(tx - 4., ty - 24., 9., 6.5, -10., 2)); }
        "brush" => { k.now = Stuff::Fur; k.limb(TAIL, 1, &[(tx + 5., ty, 3.), (tx - 3., ty - 3., 6.), (tx - 8., ty - 11., 8.), (tx - 7., ty - 21., 6.), (tx - 1., ty - 30., 1.2)]); k.p(TAIL, M(tx - 4., ty - 26., 9., 6.5, -10., 3)); }
        "fan" => for (i, (dx, dy)) in [(-14., -19.), (-19., -11.), (-20., -2.), (-16., 7.)].into_iter().enumerate() { k.now = Stuff::Feather; k.blade(TAIL, if i % 2 == 0 { 1 } else { 0 }, (tx + 4., ty - 1.), (tx + dx, ty + dy), 4.6); let e = (tx + dx * 0.78, ty + dy * 0.78); k.p(TAIL, M(e.0, e.1, 2.2, 2.2, 0., 3)); },
        "fluke" => for (dx, dy, w) in [(-17., -19., 5.), (-13., -7., 3.6), (-13., 8., 3.6), (-16., 19., 5.)] { k.blade(TAIL, 1, (tx + 3., ty), (tx + dx, ty + dy), w); },
        "burn" => { k.limb(TAIL, 0, &[(tx + 5., ty, 3.4), (tx - 3., ty - 3., 2.8), (tx - 6., ty - 9., 2.2)]); k.p(TAIL, F(tx - 6., ty - 6., 21., 3)); }
        "leaf" => { k.now = Stuff::Leaf; k.limb(TAIL, 1, &[(tx + 5., ty, 2.), (tx - 2., ty - 6., 1.6), (tx - 4., ty - 11., 1.2)]); k.blade(TAIL, 1, (tx - 4., ty - 9.), (tx - 12., ty - 27.), 5.4); k.blade(TAIL, 4, (tx - 3., ty - 8.), (tx - 17., ty - 13.), 4.); }
        "club" => { k.limb(TAIL, 0, &[(tx + 6., ty, 5.), (tx - 2., ty - 1., 4.), (tx - 6., ty - 7., 3.4)]); k.p(TAIL, E(tx - 7., ty - 12., 7., 6.5, 0., 1)); for (a, b) in [(-15., -17.), (-7., -22.), (1., -17.)] { k.poly(TAIL, 5, &[(tx - 9., ty - 13.), (tx + a, ty + b), (tx - 4., ty - 13.)]); } }
        "orb" => { k.p(TAIL, L(tx + 4., ty, 1.9, tx - 4., ty - 9., 1.5, 0)); k.p(TAIL, L(tx - 4., ty - 9., 1.5, tx - 2., ty - 18., 1.3, 0)); k.p(TAIL, E(tx - 2., ty - 21., 4.4, 4.4, 0., 3)); }
        "curl" => k.limb(TAIL, 1, &[(tx + 5., ty, 3.2), (tx - 5., ty + 1., 3.), (tx - 10., ty - 6., 2.7), (tx - 6., ty - 13., 2.4), (tx, ty - 10., 2.), (tx - 3., ty - 6., 1.4)]),
        "bolt" => k.poly(TAIL, 3, &[(tx + 5., ty + 2.), (tx - 4., ty - 7.), (tx, ty - 9.), (tx - 9., ty - 24.), (tx + 5., ty - 11.), (tx + 1., ty - 8.)]),
        "sting" => { k.limb(TAIL, 0, &[(tx + 5., ty, 4.4), (tx - 4., ty - 4., 3.8), (tx - 8., ty - 14., 3.4), (tx - 3., ty - 24., 3.), (tx + 5., ty - 27., 2.4)]); k.poly(TAIL, 3, &[(tx + 4., ty - 30.), (tx + 12., ty - 29.), (tx + 16., ty - 21.), (tx + 8., ty - 24.), (tx + 4., ty - 24.)]); }
        "plume" => for (i, (dx, dy)) in [(-10., -34.), (-19., -24.), (-24., -11.), (-22., 2.)].into_iter().enumerate() { k.now = Stuff::Feather; k.blade(BEHIND, if i % 2 == 0 { 1 } else { 0 }, (tx + 5., ty), (tx + dx, ty + dy), 5.4); let e = (tx + dx * 0.8, ty + dy * 0.8); k.p(BEHIND, M(e.0, e.1, 3.4, 3.4, 0., 3)); k.p(BEHIND, M(e.0, e.1, 1.7, 1.7, 0., 4)); },
        // ---- backs
        "wing" => k.wing(RIDGE, (bx + 6., by + 5.), -1., 0.92, 26.),
        "bat" => k.webbed(RIDGE, (bx + 6., by + 6.), -1., 0.95, 22.),
        "gauze" => for (dx, dy, w) in [(-24., -20., 5.), (-12., -28., 5.6), (4., -29., 5.)] { k.now = Stuff::Leaf; k.blade(RIDGE, 5, (bx + 3., by + 5.), (bx + dx, by + dy), w); },
        "spike" => for i in 0..5 { let q = bx - bw + i as f32 * bw * 0.5; let d = (i as f32 - 2.).abs() * 1.7; k.poly(RIDGE, 1, &[(q - 4., by + 7. + d), (q - 5., by - 3. + d), (q - 6., by - 10. + d), (q + 1., by - 3. + d), (q + 5., by + 6. + d)]); },
        "shroom" => for (dx, dh, w) in [(-0.7f32, 9f32, 7f32), (0.05, 14., 9.), (0.75, 8., 6.)] { let q = bx + dx * bw; k.p(RIDGE, L(q, by + 5., 2.2, q, by - dh, 1.8, 5)); k.p(RIDGE, E(q, by - dh - 1., w, w * 0.62, 0., 1)); k.p(RIDGE, M(q - 2., by - dh - 2., 2., 1.3, 0., 3)); },
        "gems" => for (dx, t, w) in [(-0.75f32, 9f32, 3.4f32), (-0.1, 16., 4.4), (0.6, 11., 3.6)] { let q = bx + dx * bw; k.poly(RIDGE, 3, &[(q - w, by + 6.), (q - w - dx * -2., by - t + 5.), (q + dx * 3., by - t), (q + w, by - t + 6.), (q + w, by + 6.)]); },
        "bed" => for (i, dx) in [-0.85f32, -0.1, 0.6].into_iter().enumerate() { let (q, w) = (bx + dx * bw, by - 2. - (i % 2) as f32 * 4.); k.now = Stuff::Leaf; for j in 0..6 { let an = j as f32 * 1.047; k.blade(ON, 1, (q, w), (q + an.cos() * 6.4, w + an.sin() * 5.8), 2.1); } k.p(ON, E(q, w, 2., 2., 0., 3)); },
        "sail" => k.poly(RIDGE, 1, &[(bx - bw, by + 6.), (bx - bw * 0.8, by - 8.), (bx - 1., by - 18.), (bx + bw * 0.7, by - 7.), (bx + bw, by + 6.)]),
        "wax" => for (dx, t) in [(-0.7f32, 7f32), (0.0, 12.), (0.65, 6.)] { let q = bx + dx * bw; k.p(RIDGE, L(q, by + 5., 2.8, q, by - t, 2.6, 5)); k.p(RIDGE, F(q, by - t - 1., 10., 3)); },
        "rock" => { k.now = Stuff::Rock; for (dx, dy, w, c) in [(-0.8f32, 2f32, 7.5f32, 4), (0.6, 1., 8., 1), (-0.1, -4., 9., 4)] { let (x, y) = (bx + dx * bw, by + dy); k.poly(ON, c, &[(x - w, y + w * 0.5), (x - w * 0.8, y - w * 0.4), (x - w * 0.1, y - w * 0.85), (x + w * 0.75, y - w * 0.45), (x + w, y + w * 0.4), (x + w * 0.3, y + w * 0.8)]); } }
        "cloud" => { k.now = Stuff::Wool; for (dx, dy, w) in [(-0.95f32, 3f32, 7f32), (0.75, 2., 7.), (-0.45, -2., 8.), (0.25, -4., 8.5), (-0.1, 4., 9.)] { k.p(ON, E(bx + dx * bw, by + dy, w, w * 0.85, 0., 5)); } }
        "moss" => { k.now = Stuff::Leaf; for i in 0..7 { let d = i as f32 / 3. - 1.; k.blade(ON, 1, (bx + d * bw * 0.8, by), (bx + d * bw * 1.15, by + 9. - d.abs() * 2.), 3.2); } k.p(ON, E(bx, by + 0.5, bw * 1.05, 4.6, 0., 1)); for dx in [-0.6f32, 0.1, 0.7] { k.p(ON, M(bx + dx * bw, by, 1.8, 1.5, 0., 3)); } }
        "cog" => { for i in 0..8 { let an = i as f32 * 0.785; k.p(RIDGE, L(bx, by - 2., 3., bx + an.cos() * 13., by - 2. + an.sin() * 13., 2.4, 1)); } k.p(RIDGE, E(bx, by - 2., 10., 10., 0., 1)); k.p(RIDGE, E(bx, by - 2., 3.6, 3.6, 0., 3)); }
        "reed" => for (dx, t) in [(-0.7f32, 14f32), (0.0, 20.), (0.6, 13.)] { let q = bx + dx * bw; k.poly(RIDGE, 1, &[(q - 3., by + 5.), (q + dx * 7., by - t), (q + 3., by + 5.)]); k.p(RIDGE, E(q + dx * 7., by - t, 2., 4.4, 0., 3)); },
        "lamp" => { k.p(RIDGE, L(bx, by + 5., 1.7, bx, by - 9., 1.5, 4)); k.p(RIDGE, E(bx, by - 15., 7., 7.5, 0., 3)); k.p(RIDGE, E(bx, by - 22.5, 4., 2., 0., 4)); k.p(RIDGE, E(bx, by - 8., 4.4, 2., 0., 4)); }
        "coal" => for (dx, w) in [(-0.6f32, 4.4f32), (0.1, 5.4), (0.7, 3.8)] { k.p(ON, M(bx + dx * bw, by + 5., w, w * 0.7, 0., 4)); k.p(ON, M(bx + dx * bw, by + 5., w * 0.6, w * 0.42, 0., 3)); },
        "fire" => for (dx, t) in [(-0.8f32, 14f32), (-0.1, 20.), (0.6, 14.)] { k.p(RIDGE, F(bx + dx * bw, by + 6., t, 3)); },
        "house" => { k.poly(ON, 5, &[(bx - 9., by + 4.), (bx - 9., by - 8.), (bx + 9., by - 8.), (bx + 9., by + 4.)]); k.poly(ON, 1, &[(bx - 13., by - 7.), (bx, by - 20.), (bx + 13., by - 7.)]); k.p(ON, E(bx, by - 2., 3.4, 3.6, 0., 3)); }
        "book" => { k.poly(ON, 1, &[(bx - 12., by + 2.), (bx - 10., by - 5.), (bx + 11., by - 5.), (bx + 9., by + 2.)]); k.poly(ON, 5, &[(bx - 9., by - 6.), (bx - 8., by - 10.), (bx + 10., by - 10.), (bx + 9., by - 6.)]); k.poly(ON, 3, &[(bx - 10., by - 11.), (bx - 8., by - 16.), (bx + 8., by - 16.), (bx + 7., by - 11.)]); }
        // ---- markings
        "belly" => k.p(MARK, M(cx + rx * 0.12, cy + ry * 0.42, rx * 0.78, ry * 0.66, 0., 2)),
        "stripe" => for d in [-0.72f32, -0.36, 0.0, 0.34] { k.p(MARK, M(cx + d * rx, cy - ry * 0.45, rx * 0.075, ry * 0.62, 14., 1)); let q = h(d * 0.6, -0.62); k.p(FACE, M(q.0, q.1, r * 0.07, r * 0.24, 0., 1)); },
        "band" => k.p(MARK, M(cx, cy, rx * 0.22, ry * 1.3, 0., 1)),
        "spot" => for (dx, dy, w) in [(-0.55f32, -0.35f32, 0.15f32), (-0.1, -0.6, 0.11), (0.28, -0.3, 0.14), (-0.25, 0.1, 0.1)] { k.p(MARK, M(cx + dx * rx, cy + dy * ry, rx * w, rx * w * 0.85, 0., 1)); },
        "glow" => for (dx, dy, w) in [(-0.55f32, -0.1f32, 0.1f32), (-0.15, -0.35, 0.12), (0.25, -0.05, 0.1), (-0.3, 0.4, 0.08)] { k.p(MARK, M(cx + dx * rx, cy + dy * ry, rx * w, rx * w, 0., 3)); },
        "rune" => { k.p(MARK, M(cx - rx * 0.15, cy, ry * 0.5, ry * 0.5, 0., 3)); k.p(MARK, M(cx - rx * 0.15, cy, ry * 0.36, ry * 0.36, 0., 0)); k.p(MARK, M(cx - rx * 0.15, cy, ry * 0.16, ry * 0.16, 0., 3)); }
        "patch" => { k.p(MARK, M(cx - rx * 0.4, cy - ry * 0.3, rx * 0.38, ry * 0.5, -20., 1)); let q = h(-0.55, -0.4); k.p(FACE, M(q.0, q.1, r * 0.5, r * 0.5, 0., 1)); }
        "star" => { k.poly(ON, 3, &[(cx - 5., cy - 1.), (cx, cy - 7.), (cx + 5., cy - 1.), (cx, cy + 6.)]); }
        "core" => { k.p(ON, E(cx, cy, 5.6, 5.6, 0., 4)); k.p(ON, E(cx, cy, 3.6, 3.6, 0., 3)); }
        "dip" => k.p(MARK, M(cx, cy + ry * 1.05, rx * 1.2, ry * 0.6, 0., 1)),
        // ---- worn or drifting
        "collar" => { let q = h(-0.35, 1.0); k.p(FRONT, E(q.0, q.1, r * 0.25, r * 0.25, 0., 3)); }
        "scarf" => { let (p, q) = (h(-0.75, 0.75), h(0.4, 1.0)); k.p(FRONT, L(p.0, p.1, r * 0.22, q.0, q.1, r * 0.22, 1)); let w = h(-0.9, 1.6); k.p(FRONT, L(p.0, p.1, r * 0.2, w.0, w.1, r * 0.16, 1)); }
        "cloak" => { k.now = Stuff::Smooth; k.poly(RIDGE, 1, &[(cx + rx * 0.3, cy - ry * 1.2), (cx - rx * 0.9, cy - ry * 0.9), (cx - rx * 2.0, cy + ry * 0.9), (cx - rx * 1.5, cy + ry * 1.35), (cx - rx * 0.4, cy + ry * 1.1), (cx + rx * 0.5, cy + ry * 1.0)]); }
        "mote" => for (dx, dy) in [(12., 14.), (70., 14.), (8., 44.), (74., 58.)] { k.p(BEHIND, E(dx, dy, 2., 2., 0., 3)); },
        "drip" => for (dx, dy) in [(12., 20.), (72., 16.), (74., 60.)] { k.p(BEHIND, E(dx, dy, 2., 3., 0., 3)); },
        "zap" => for (dx, dy) in [(8., 22.), (70., 58.)] { k.poly(BEHIND, 3, &[(dx, dy), (dx + 5., dy - 7.), (dx + 4., dy - 1.), (dx + 8., dy - 2.), (dx + 2., dy + 7.), (dx + 4., dy + 1.)]); },
        "flake" => for (dx, dy) in [(12., 18.), (72., 22.), (72., 62.)] { k.poly(BEHIND, 5, &[(dx, dy - 3.6), (dx + 3., dy), (dx, dy + 3.6), (dx - 3., dy)]); },
        "lantern" => { let (p, q) = ((cx + rx + 4.0, cy - 2.0), (cx + rx + 13.0, cy - 6.0)); k.p(FRONT, L(p.0, p.1, 1.5, q.0, q.1, 1.3, 4)); k.p(FRONT, E(q.0, q.1 + 6., 4.6, 5.4, 0., 3)); k.p(FRONT, E(q.0, q.1 + 1., 2.6, 1.4, 0., 4)); }
        // ---- eyes other than the usual pair
        "sleepy" | "ember" | "stern" | "one" | "noeye" => {}
        _ => return false,
    }
    true
}

/// Build a kin from its recipe, scaled about its feet. None if the recipe uses an unknown word.
pub fn build(recipe: &str, size: f32, body: Stuff) -> Option<Vec<S>> {
    let mut k = Kit { v: vec![], body, now: body };
    let mut w = recipe.split(' ');
    let a = plan(&mut k, w.next()?)?;
    for f in w {
        k.now = if matches!(f, "bear" | "mouse" | "cat" | "hare" | "flop" | "muz" | "snoot" | "pig" | "thin" | "belly" | "stripe" | "spot" | "patch" | "pale" | "dip") { k.body } else { Stuff::Smooth };
        if !feature(&mut k, &a, f) { return None; }
    }
    k.now = Stuff::Smooth;
    let has = |n: &str| recipe.split(' ').any(|f| f == n);
    let (x, y, r) = (a.hx, a.hy, a.hr);
    let golem = recipe.starts_with("golem");
    if has("sleepy") { for d in [-0.2, 0.6] { k.p(EYES, U(x + d * r, y - 0.05 * r, r * 0.22)); } }
    else if has("ember") || golem { for (d, t) in [(-0.2, 16.), (0.6, -12.)] { k.p(EYES, M(x + d * r, y - 0.06 * r, r * 0.3, r * 0.24, t, 4)); k.p(EYES, D(x + d * r, y - 0.06 * r, r * 0.21, r * 0.14, 3, 4)); } }
    else if has("one") { k.p(EYES, E(x + r * 0.2, y - r * 0.05, r * 0.46, r * 0.46, 0., 5)); k.p(EYES, I(x + r * 0.22, y - r * 0.05, r * 0.32)); }
    else if recipe.starts_with("frog") {
        for (x, w) in [(39., 0.31), (56., 0.28)] { k.p(EYES, J(x, 28.5, r * w, if has("stern") { (47. - x) * 0.09 } else { 0. }, if has("stern") { 0.3 } else { 0.08 })); }
        k.p(EYES, U(50., 41., 9.)); k.p(FACE, M(50., 47., 13., 6.5, 0., 2)); for x in [49., 53.] { k.p(EYES, M(x, 36.5, 0.8, 0.6, 0., 4)); }
    }
    else if !has("stalk") {
        let (slant, shut) = if has("stern") { (1.0, 0.32) } else if has("fang") || has("tusk") || has("hook") { (0.6, 0.18) } else { (0.0, 0.0) };
        let g = if size < 0.8 { 0.27 } else { 0.225 };
        k.p(EYES, J(x - 0.2 * r, y - 0.03 * r, r * g, slant, shut));
        k.p(EYES, J(x + 0.6 * r, y - 0.07 * r, r * g * 0.88, -slant, shut));
        if has("stern") { for (d, t) in [(-0.2, 20.), (0.6, -18.)] { k.p(EYES, M(x + d * r, y - 0.40 * r, r * 0.3, r * 0.08, t, 4)); } }
    }
    k.v.sort_by_key(|s| s.0);
    let (px, py) = (|v: f32| 40. + (v - 40.) * size, |v: f32| 75. + (v - 75.) * size);
    let mut out = vec![];
    let mut on = None;
    for (_, m, s) in k.v {
        if on != Some(m) { out.push(K(m)); on = Some(m); }
        out.push(match s {
            E(x, y, a, b, t, c) => E(px(x), py(y), a * size, b * size, t, c),
            M(x, y, a, b, t, c) => M(px(x), py(y), a * size, b * size, t, c),
            L(x, y, a, u, v, b, c) => L(px(x), py(y), a * size, px(u), py(v), b * size, c),
            Q(p, n, c) => Q(p.map(|q| (px(q.0), py(q.1))), n, c),
            F(x, y, h, c) => F(px(x), py(y), h * size, c),
            I(x, y, r) => I(px(x), py(y), r * size),
            J(x, y, r, a, b) => J(px(x), py(y), r * size, a, b),
            U(x, y, w) => U(px(x), py(y), w * size),
            D(x, y, a, b, c, l) => D(px(x), py(y), a * size, b * size, c, l),
            s => s,
        });
    }
    Some(out)
}
