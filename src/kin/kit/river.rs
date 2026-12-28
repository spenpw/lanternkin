//! The kin of Solmark's river country: their body plans, and the ropes, boats, brass and spectacles that go with them.
//!
//! They work just like the ones of the cold coast in `coast`.
use super::plans::{at, hulk};
use super::*;

/// The plans of this country, by name. None for any other.
pub(super) fn plan(k: &mut Kit, name: &str) -> Option<At> {
    Some(match name {
        "nymph" => nymph(k),
        "dragoon" => dragoon(k),
        "snailor" => snailor(k),
        "narrowboat" => narrowboat(k),
        "gnaw" => gnaw(k),
        "envoy" => envoy(k),
        "incognito" => incognito(k),
        "pike" => pike(k),
        "willow" => willow(k),
        "rusher" => rusher(k),
        "halcyon" => halcyon(k),
        "eelder" => eelder(k),
        _ => return None,
    })
}

pub(super) fn features(k: &mut Kit, at: &Spots, name: &str) -> bool {
    match name {
        "helmet" => helmet(k, at),
        "sailorhat" => sailor_hat(k, at),
        "incisors" => incisors(k, at),
        "sticks" => hat_of_sticks(k, at),
        "sash" => sash(k),
        "barrier" => barrier(k),
        "coronet" => coronet(k, at),
        "spectacles" => spectacles(k, at),
        "beard" => beard(k, at),
        _ => return false,
    }
    true
}

/// A damselfly before it can fly: all eyes, with three leaves for a tail and wings still folded up small.
fn nymph(k: &mut Kit) -> At {
    k.now = Stuff::Leaf;
    for (u, v) in [(4f32, 38f32), (-1., 53.), (3., 68.)] {
        k.blade(TAIL, 1, (19., 56.), (u, v), 4.6);
    }
    k.now = Stuff::Smooth;
    for (x, u) in [(30f32, 22f32), (40., 38.), (50., 57.)] {
        k.limb(FAR, 0, &[(x, 60., 3.), (u, 66., 2.2), (u + 2., 73.5, 1.6)]);
    }
    k.limb(TORSO, 0, &[(15., 56., 4.4), (23., 57.5, 7.), (33., 57., 9.4), (45., 53., 11.)]);
    for x in [19f32, 25., 31.5] {
        k.p(MARK, L(x, 47., 0.5, x - 2., 68., 0.5, 4));
    }
    k.mark(MARK, 2, &[(18., 62.), (30., 65.), (46., 62.), (44., 70.), (28., 70.)]);
    for (x, u) in [(27f32, 24f32), (37., 35.), (46., 50.)] {
        k.limb(NEAR, 0, &[(x, 61., 3.2), (u - 1., 68., 2.4), (u + 2., 74., 1.8)]);
    }
    k.now = Stuff::Leaf;
    k.blade(RIDGE, 5, (40., 47.), (23., 31.), 4.6);
    k.blade(ON, 5, (42., 50.), (21., 41.), 4.8);
    k.now = k.body;
    at([51., 43., 14.], [34., 46., 9.], [14., 56.], [36., 62., 12., 6.])
}

/// Grown up and commissioned: four long wings, a tail like a lance, and it never walks if it can parade.
fn dragoon(k: &mut Kit) -> At {
    k.now = Stuff::Leaf;
    for (from, to, w) in [((44f32, 41f32), (24f32, 1f32), 5.6f32), ((41., 43.), (3., 13.), 6.)] {
        k.blade(BEHIND, 5, from, to, w);
        k.limb(
            BEHIND,
            3,
            &[(from.0, from.1, 0.5), ((from.0 + to.0) / 2., (from.1 + to.1) / 2., 0.6), (to.0, to.1, 0.4)],
        );
    }
    k.now = Stuff::Smooth;
    // Legs folded as if there were a saddle.
    for (x, z) in [(37f32, FAR), (43., NEAR)] {
        k.limb(z, 1, &[(x, 53., 3.4), (x + 11., 57., 2.8), (x + 9., 66., 2.3), (x + 10., 72., 2.)]);
        k.limb(z, 4, &[(x + 9.6, 69., 2.8), (x + 10., 73., 2.8), (x + 14., 74., 1.8)]);
    }
    k.limb(TORSO, 0, &[(39., 49., 6.6), (30., 56., 5.2), (20., 62., 4.4), (9., 65., 3.6), (0., 64., 2.2)]);
    for (x, y) in [(31f32, 55.4f32), (24.5, 59.4), (17.5, 62.8), (10., 65.)] {
        k.p(MARK, L(x - 1.6, y - 6., 1.1, x + 1.8, y + 6., 1.1, 1));
    }
    k.p(TAIL, F(-1., 65., 11., 3));
    k.now = Stuff::Fur;
    k.p(NEAR, E(45., 46., 9.6, 9.8, -16., 0));
    k.now = Stuff::Smooth;
    // The coat: a pale front, two rows of buttons.
    k.mark(NEAR, 2, &[(48., 38.), (54., 42.), (54., 52.), (48., 56.), (44., 50.), (44., 42.)]);
    for i in 0..3 {
        for x in [46.4f32, 51.6] {
            k.p(NEAR, M(x, 43. + i as f32 * 4.2, 1.1, 1.1, 0., 3));
        }
    }
    k.limb(NEAR, 1, &[(41., 43., 3.), (47., 51., 2.6), (55., 50., 2.2)]);
    k.now = Stuff::Leaf;
    for (from, to, w) in [((41f32, 42f32), (0f32, 27f32), 6.2f32), ((40., 45.), (1., 43.), 5.4)] {
        k.blade(RIDGE, 5, from, to, w);
        k.limb(
            RIDGE,
            3,
            &[(from.0, from.1, 0.5), ((from.0 + to.0) / 2., (from.1 + to.1) / 2., 0.6), (to.0, to.1, 0.4)],
        );
    }
    k.now = k.body;
    at([56., 28., 12.5], [36., 38., 8.], [2., 64.], [46., 48., 8., 8.])
}

/// A cavalry helmet: a brass bowl, a comb, and a tail of horsehair down the back.
fn helmet(k: &mut Kit, at: &Spots) {
    let r = at.at.hr;
    let up = |points: &[(f32, f32)]| at.all_on_head(points);
    k.now = Stuff::Fur;
    k.curve(
        BEHIND,
        1,
        &up(&[
            (-0.2, -1.5),
            (-1.1, -1.7),
            (-1.9, -1.2),
            (-2.1, -0.2),
            (-1.7, 0.7),
            (-1.5, -0.1),
            (-1.1, -0.7),
            (-0.4, -1.),
        ]),
    );
    k.now = Stuff::Metal;
    k.curve(
        CROWN,
        3,
        &up(&[
            (-1.05, -0.1),
            (-1.02, -0.75),
            (-0.55, -1.26),
            (0.2, -1.36),
            (0.85, -1.),
            (1.08, -0.42),
            (0.3, -0.46),
            (-0.5, -0.36),
        ]),
    );
    k.curve(
        CROWN,
        1,
        &up(&[(-0.75, -1.16), (-0.3, -1.72), (0.5, -1.78), (1.08, -1.42), (0.5, -1.36), (-0.1, -1.28)]),
    );
    let brim: Vec<_> = up(&[(-1.02, -0.18), (-0.3, -0.42), (0.5, -0.5), (1.22, -0.34)])
        .iter()
        .map(|p| (p.0, p.1, r * 0.1))
        .collect();
    k.limb(FRONT, 4, &brim);
    let q = at.on_head(0.42, -0.86);
    k.p(FRONT, E(q.0, q.1, r * 0.2, r * 0.22, 0., 5));
}

/// The long foot that a snail goes about on, and a neck at the front of it.
fn foot(k: &mut Kit, neck: (f32, f32)) {
    k.curve(
        TORSO,
        0,
        &[
            (1., 73.5),
            (12., 66.),
            (26., 62.),
            (46., 60.),
            (60., 60.),
            (68., 68.),
            (70., 74.),
            (56., 75.6),
            (24., 75.6),
        ],
    );
    k.limb(TORSO, 0, &[(56., 66., 8.6), (59., 58., 8.), (neck.0, neck.1, 8.)]);
    k.mark(TORSO, 2, &[(8., 73.), (30., 70.6), (56., 71.), (68., 72.), (62., 76.), (20., 76.)]);
}

/// A snail that has run away to sea, as far as the first lock. Its shell is forty feet of good rope.
fn snailor(k: &mut Kit) -> At {
    foot(k, (59., 50.));
    // The rope, coiled from the outside in.
    k.now = Stuff::Wool;
    k.limb(NEAR, 1, &[(10., 66., 3.2), (7., 70., 2.8), (1., 71., 2.2)]);
    for (r, x, y) in [(20f32, 29f32, 47f32), (14.6, 29.6, 47.6), (9.2, 30.2, 48.2), (4., 30.6, 48.6)] {
        k.p(ON, E(x, y, r, r * 0.98, 0., 1));
        for i in 0..(r * 0.95) as i32 {
            let a = i as f32 * std::f32::consts::TAU / (r * 0.95).floor();
            let (inner, outer, b) = (r - 4.2, r - 0.9, a + 0.16);
            k.p(
                ON,
                L(
                    x + a.cos() * inner,
                    y + a.sin() * inner,
                    0.35,
                    x + b.cos() * outer,
                    y + b.sin() * outer * 0.98,
                    0.35,
                    4,
                ),
            );
        }
    }
    // A blue and white neckerchief.
    k.now = Stuff::Smooth;
    k.curve(NEAR, 3, &[(50., 55.), (58., 58.), (68., 55.), (66., 60.), (59., 63.), (51., 60.)]);
    k.blade(NEAR, 3, (58., 60.), (53., 70.), 3.2);
    k.blade(NEAR, 3, (59., 60.), (63., 69.5), 3.);
    k.now = k.body;
    at([59., 42., 13.], [30., 28., 12.], [4., 70.], [52., 68., 10., 5.])
}

fn sailor_hat(k: &mut Kit, at: &Spots) {
    let up = |points: &[(f32, f32)]| at.all_on_head(points);
    k.now = Stuff::Smooth;
    k.curve(
        FRONT,
        5,
        &up(&[
            (-0.78, -0.92),
            (-1.12, -1.5),
            (-0.5, -1.86),
            (0.5, -1.92),
            (1.24, -1.62),
            (0.98, -0.96),
            (0.1, -0.84),
        ]),
    );
    let band: Vec<_> = up(&[(-0.84, -0.84), (0.1, -0.72), (1.0, -0.88)])
        .iter()
        .map(|p| (p.0, p.1, at.at.hr * 0.14))
        .collect();
    k.limb(FRONT, 3, &band);
    // Two ribbons, streaming behind.
    let (a, b, c) = (at.on_head(-0.86, -0.82), at.on_head(-1.7, -0.62), at.on_head(-1.55, -0.2));
    k.limb(CROWN, 3, &[(a.0, a.1, 1.4), (b.0, b.1, 1.2), (b.0 - 3., b.1 + 3., 0.8)]);
    k.limb(CROWN, 3, &[(a.0, a.1, 1.4), (c.0, c.1, 1.2), (c.0 - 3., c.1 + 3.6, 0.8)]);
}

/// Grown: it got a boat of its own, and lives aboard. The stove is lit.
fn narrowboat(k: &mut Kit) -> At {
    foot(k, (62., 50.));
    k.now = Stuff::Smooth;
    // The hull, low at the back and swept up at the front.
    k.curve(
        ON,
        1,
        &[
            (-2., 46.),
            (12., 50.),
            (34., 51.),
            (50., 46.),
            (54., 42.),
            (53., 54.),
            (46., 63.),
            (30., 66.),
            (10., 64.),
            (0., 57.),
        ],
    );
    k.limb(ON, 3, &[(1., 50.5, 0.9), (14., 54., 0.9), (34., 55., 0.9), (50., 50., 0.9)]);
    // The cabin, its windows and its roof.
    k.slab(RIDGE, 5, 1.6, &[(5., 51.), (6., 30.), (44., 28.), (45., 51.)]);
    for x in [14f32, 25., 36.] {
        k.p(RIDGE, E(x, 39.6, 3.6, 4.4, 0., 4));
        k.p(RIDGE, M(x, 39.6, 2.3, 3.1, 0., 3));
    }
    k.slab(RIDGE, 1, 1.4, &[(1., 31.), (3., 25.), (46., 23.), (49., 28.5)]);
    k.now = Stuff::Metal;
    k.limb(RIDGE, 4, &[(12., 25., 2.2), (12., 12., 2.2)]);
    k.limb(RIDGE, 4, &[(9., 12., 1.3), (15., 12., 1.3)]);
    k.now = Stuff::Wool;
    for (x, y, w) in [(12f32, 6f32, 3.6f32), (7., 1.5, 3.), (1.6, -2., 2.2)] {
        k.p(BEHIND, E(x, y, w, w * 0.84, 0., 5));
    }
    // A pot of something red on the roof.
    k.now = Stuff::Leaf;
    for (u, v) in [(27f32, 13f32), (32., 10.), (37., 13.)] {
        k.blade(RIDGE, 0, (32., 21.), (u, v), 2.6);
    }
    k.now = Stuff::Smooth;
    for (x, y) in [(27f32, 13f32), (32.4, 9.5), (37.4, 13.4)] {
        k.p(RIDGE, E(x, y, 2.6, 2.6, 0., 7));
    }
    k.slab(RIDGE, 3, 0.8, &[(28., 18.), (36.5, 17.5), (35.4, 24.), (29.4, 24.4)]);
    k.now = k.body;
    at([63., 41., 12.], [26., 24., 12.], [4., 70.], [56., 68., 9., 5.])
}

/// A flat tail with a pattern of scales. Given: its middle, its half length and width, and how far it leans.
fn paddle(k: &mut Kit, z: u8, (x, y): (f32, f32), (long, wide): (f32, f32), lean: f32) {
    k.now = Stuff::Smooth;
    k.p(z, E(x, y, long, wide, lean, 1));
    let (c, s) = (lean.to_radians().cos(), lean.to_radians().sin());
    let q = |a: f32, b: f32| (x + a * c - b * s, y + a * s + b * c);
    for i in -2..=2 {
        let a = i as f32 * long * 0.3;
        let half = wide * (1. - (a / long).powi(2)).sqrt() * 0.82;
        for lean in [-1f32, 1.] {
            let (p, r) = (q(a - lean * wide * 0.3, -half), q(a + lean * wide * 0.3, half));
            k.p(z, L(p.0, p.1, 0.35, r.0, r.1, 0.35, 4));
        }
    }
    k.now = k.body;
}

/// A beaver kit, sitting up, with something it has been told to put down.
fn gnaw(k: &mut Kit) -> At {
    paddle(k, TAIL, (16., 66.), (14., 7.), 14.);
    k.limb(FAR, 0, &[(33., 64., 7.), (31., 70., 5.)]);
    k.paw(FAR, 1, 33., 72., 6., false);
    k.limb(TORSO, 0, &[(41., 48., 10.), (38., 57., 13.6), (38., 63., 12.6)]);
    k.mark(MARK, 2, &[(40., 48.), (50., 52.), (51., 64.), (44., 72.), (36., 70.), (34., 58.)]);
    k.limb(NEAR, 0, &[(46., 65., 7.6), (47., 70., 5.4)]);
    k.paw(NEAR, 1, 49., 72.2, 6.6, false);
    // The stick, bitten at one end, held in both paws.
    k.now = Stuff::Rock;
    k.limb(FRONT, 1, &[(34., 60., 2.3), (52., 55., 2.3), (66., 50.5, 2.3)]);
    k.limb(FRONT, 1, &[(57., 54., 1.6), (61., 60., 1.2)]);
    k.now = Stuff::Leaf;
    k.blade(FRONT, 3, (61., 59.), (68., 65.), 3.);
    k.now = Stuff::Smooth;
    k.p(FRONT, E(67., 50.2, 1.4, 2.4, -14., 5));
    k.now = k.body;
    k.limb(FAR, 0, &[(33., 52., 4.4), (34., 58., 4.), (39., 60., 3.6)]);
    k.limb(FRONT, 0, &[(48., 51., 4.6), (54., 56., 4.), (52., 57.5, 3.6)]);
    at([43., 33., 15.5], [28., 48., 8.], [24., 64.], [42., 60., 9., 10.])
}

fn incisors(k: &mut Kit, at: &Spots) {
    let f = |x: f32, y: f32| at.on_head(at.axis * 1.1 + x, y);
    k.now = Stuff::Smooth;
    for d in [-0.11f32, 0.11] {
        let (a, b) = (f(d, 0.5), f(d, 0.74));
        k.p(EYES, L(a.0, a.1, at.at.hr * 0.12, b.0, b.1, at.at.hr * 0.1, 4));
        k.p(EYES, L(a.0, a.1, at.at.hr * 0.075, b.0, b.1, at.at.hr * 0.06, 5));
    }
}

/// Grown: a beaver of standing, who speaks for several rivers.
fn envoy(k: &mut Kit) -> At {
    paddle(k, TAIL, (12., 62.), (17., 8.6), 22.);
    k.limb(FAR, 0, &[(30., 64., 9.), (28., 70., 6.4)]);
    k.paw(FAR, 1, 29., 72., 7.4, true);
    k.limb(FAR, 0, &[(27., 42., 6.), (18., 47., 4.8), (15., 55., 4.4)]);
    k.limb(TORSO, 0, &[(41., 36., 12.5), (39., 48., 18.), (39., 59., 18.4)]);
    k.mark(MARK, 2, &[(42., 38.), (53., 44.), (57., 58.), (52., 70.), (42., 74.), (34., 68.), (33., 50.)]);
    k.limb(NEAR, 0, &[(49., 66., 9.), (50., 70., 6.8)]);
    k.paw(NEAR, 1, 52., 72., 7.8, true);
    // A treaty, rolled, with a seal on it.
    k.now = Stuff::Smooth;
    k.limb(FRONT, 5, &[(62., 44., 3.), (72., 30., 3.)]);
    k.p(FRONT, E(72.6, 29., 3.2, 2.2, 36., 2));
    k.p(FRONT, E(66.4, 38., 2.6, 2.6, 0., 3));
    k.now = k.body;
    k.limb(NEAR, 0, &[(53., 42., 6.6), (62., 49., 5.2), (66., 43., 4.6)]);
    at([45., 25., 13.], [28., 34., 10.], [24., 62.], [44., 56., 12., 14.])
}

/// Every good dam starts with a hat.
fn hat_of_sticks(k: &mut Kit, at: &Spots) {
    let r = at.at.hr;
    k.now = Stuff::Rock;
    let stick = |k: &mut Kit, z: u8, c: u8, a: (f32, f32), b: (f32, f32)| {
        let (p, q) = (at.on_head(a.0, a.1), at.on_head(b.0, b.1));
        k.limb(z, c, &[(p.0, p.1, r * 0.13), (q.0, q.1, r * 0.13)]);
        k.p(z, E(q.0, q.1, r * 0.1, r * 0.12, 0., 5));
    };
    for (i, x) in [-0.52f32, -0.14, 0.24, 0.62].into_iter().enumerate() {
        stick(k, CROWN, if i % 2 == 0 { 1 } else { 4 }, (x, -0.9), (x + 0.03, -1.72 - (i % 2) as f32 * 0.2));
    }
    stick(k, FRONT, 1, (-0.72, -1.16), (0.86, -1.34));
    stick(k, FRONT, 4, (0.94, -0.78), (-1.02, -0.66));
    stick(k, FRONT, 1, (-1.12, -0.86), (1.12, -0.94));
    k.now = Stuff::Leaf;
    let (p, q) = (at.on_head(0.72, -1.2), at.on_head(1.5, -1.9));
    k.blade(FRONT, 3, p, q, r * 0.2);
}

/// Somebody gave it a sash. It has never found out what for.
fn sash(k: &mut Kit) {
    k.mark(ON, 3, &[(28., 32.), (34., 30.), (57., 56.), (58., 64.), (52., 62.)]);
    k.now = Stuff::Metal;
    k.p(NEAR, E(53.4, 60., 3.8, 3.8, 0., 3));
    k.p(NEAR, M(53.4, 60., 1.8, 1.8, 0., 5));
}

/// A heron with its collar turned up, who was never here.
fn incognito(k: &mut Kit) -> At {
    for (x, z) in [(35f32, FAR), (43., NEAR)] {
        k.now = Stuff::Smooth;
        k.limb(z, 3, &[(x, 58., 1.7), (x + 1., 66., 1.4), (x, 73., 1.3)]);
        k.limb(z, 3, &[(x - 4., 74.4, 0.8), (x, 73., 1.2), (x + 7., 74.4, 0.8)]);
    }
    // The cloak, to the knees, with one long fold.
    k.now = Stuff::Feather;
    k.curve(
        TORSO,
        0,
        &[
            (39., 27.),
            (52., 30.),
            (57., 42.),
            (56., 58.),
            (50., 66.),
            (41., 63.),
            (33., 68.),
            (25., 63.),
            (16., 68.),
            (20., 52.),
            (27., 38.),
        ],
    );
    k.curve(
        ON,
        1,
        &[
            (38., 34.),
            (47., 38.),
            (48., 52.),
            (43., 61.),
            (35., 57.),
            (28., 63.),
            (17., 67.5),
            (22., 52.),
            (29., 40.),
        ],
    );
    for (x, y, u, v) in [(38f32, 42f32, 33f32, 58f32), (32., 44., 25., 62.), (43.5, 42., 42.6, 57.)] {
        k.limb(ON, 4, &[(x, y, 0.4), ((x + u) / 2. - 0.8, (y + v) / 2., 0.6), (u, v, 0.4)]);
    }
    k.p(NEAR, E(47.6, 38.6, 2.5, 2.5, 0., 3));
    // The head, sunk into the collar.
    k.now = k.body;
    let a = at([48., 21., 10.5], [30., 38., 9.], [18., 62.], [48., 50., 8., 12.]);
    k.now = Stuff::Feather;
    k.curve(BEHIND, 1, &[(35., 36.), (29., 22.), (36., 14.), (48., 24.), (50., 34.)]);
    k.curve(
        FRONT,
        1,
        &[(33., 34.), (34., 24.), (42., 28.), (52., 30.), (61., 26.), (60., 34.), (52., 39.), (42., 39.)],
    );
    k.now = Stuff::Smooth;
    // A long bill, which rather gives it away.
    k.curve(FACE, 3, &[(54., 19.), (64., 21.), (80., 28.4), (66., 26.6), (54., 25.6)]);
    k.limb(FACE, 4, &[(56., 22.6, 0.4), (66., 24., 0.4), (76., 27., 0.3)]);
    // The hat, pulled down.
    k.curve(CROWN, 1, &[(38., 15.), (40., 4.), (46., 6.4), (52., 3.4), (57., 14.), (48., 17.)]);
    k.limb(CROWN, 4, &[(38.6, 13.6, 1.7), (47., 15.4, 1.7), (56.6, 12.6, 1.7)]);
    k.curve(FRONT, 1, &[(29., 14.4), (40., 15.), (50., 15.4), (66., 12.), (58., 18.4), (46., 20.), (36., 18.8)]);
    k.now = Stuff::Feather;
    k.blade(CROWN, 5, (41., 13.), (30., 2.), 2.6);
    a
}

/// A pike that has read the bylaws. Long, level, and not in a hurry.
fn pike(k: &mut Kit) -> At {
    k.skull = false;
    for (u, v) in [(-2f32, 36f32), (-3., 68.)] {
        k.blade(TAIL, 1, (13., 52.), (u, v), 5.6);
    }
    k.blade(RIDGE, 1, (26., 45.), (12., 33.), 4.6);
    k.blade(FAR, 1, (24., 60.), (14., 73.), 4.4);
    k.blade(FAR, 1, (45., 62.), (38., 75.), 4.4);
    k.limb(TORSO, 0, &[(11., 52., 4.), (24., 53., 8.8), (40., 53., 11.4), (54., 52., 11.)]);
    // The long flat snout, with an underbite.
    k.curve(HEAD, 0, &[(52., 41.), (62., 45.), (74., 50.), (80., 53.), (76., 56.4), (62., 57.), (52., 56.)]);
    k.curve(FAR, 2, &[(50., 56.), (64., 57.), (78., 55.), (81.5, 56.4), (76., 61.), (62., 63.5), (50., 63.)]);
    k.now = Stuff::Smooth;
    for x in [66f32, 70.4, 74.8] {
        k.poly(HEAD, 5, &[(x - 1.4, 56.6), (x + 1.4, 56.4), (x, 60.)]);
    }
    k.mark(MARK, 2, &[(16., 58.), (34., 59.), (56., 59.), (52., 68.), (30., 68.)]);
    for (x, y) in [(20f32, 48f32), (28., 51.), (30., 45.), (37., 49.), (22., 55.), (44., 54.), (35., 56.)] {
        k.p(MARK, M(x, y, 2., 1.2, 12., 2));
    }
    k.p(MARK, L(49.5, 44., 0.5, 47.5, 60., 0.5, 4));
    k.now = k.body;
    k.blade(NEAR, 1, (45., 57.), (30., 68.), 4.8);
    at([57., 49., 11.], [34., 42., 9.], [12., 52.], [38., 56., 16., 8.])
}

/// A striped arm across the road, raised, with a lamp on the end. It comes down for nobody in particular.
fn barrier(k: &mut Kit) {
    // A post on its back, and the arm that goes up and down on it.
    k.now = Stuff::Metal;
    k.slab(RIDGE, 4, 1., &[(34., 46.), (34.6, 30.), (41.4, 30.), (42., 46.)]);
    let (a, b) = ((27f32, 38f32), (75f32, 14f32));
    let along = |t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
    k.now = Stuff::Smooth;
    k.p(ON, L(a.0, a.1, 3.1, b.0, b.1, 3.1, 5));
    for i in 0..4 {
        let (p, q) = (along(0.1 + i as f32 * 0.25), along(0.21 + i as f32 * 0.25));
        // Slanting stripes, as wide as the arm.
        k.mark(
            ON,
            3,
            &[(p.0 - 2.6, p.1 - 3.4), (q.0 - 2.6, q.1 - 3.4), (q.0 + 2.6, q.1 + 3.4), (p.0 + 2.6, p.1 + 3.4)],
        );
    }
    k.now = Stuff::Metal;
    k.p(ON, E(38., 32.4, 2.6, 2.6, 0., 4));
    // The weight at the back, and the lamp at the front.
    k.p(ON, E(26., 38.6, 5., 5., 0., 4));
    k.now = Stuff::Smooth;
    k.p(FRONT, E(75., 13.6, 4.4, 4.4, 0., 4));
    k.p(FRONT, M(75., 13.6, 3., 3., 0., 3));
    k.p(FRONT, M(74., 12.6, 1.1, 1.1, 0., 5));
}

/// A light that lives inside a weeping willow, and parts the leaves to look out.
fn willow(k: &mut Kit) -> At {
    k.skull = false;
    for (x, z) in [(32f32, FAR), (49., NEAR)] {
        k.now = Stuff::Rock;
        k.limb(z, 4, &[(x + if x < 40. { 4. } else { -4. }, 60., 4.6), (x, 69., 4.), (x + 3., 73., 2.8)]);
    }
    k.limb(TORSO, 4, &[(41., 42., 11.), (41., 54., 9.), (41., 62., 9.)]);
    k.now = Stuff::Leaf;
    // Fronds behind, long and in the shade.
    for (x, u, v) in [(24f32, 3f32, 62f32), (30., 14., 70.), (50., 67., 70.), (57., 78., 60.)] {
        k.limb(
            BEHIND,
            1,
            &[
                (x, 20., 5.),
                ((x + u) / 2. + if u < 40. { -5. } else { 5. }, 32., 5.),
                (u, v - 14., 4.),
                (u, v, 1.4),
            ],
        );
    }
    // The light itself, and its face.
    k.now = Stuff::Smooth;
    k.p(HEAD, E(41., 41., 15.4, 15.8, 0., 3));
    k.p(HEAD, M(41., 43., 11.5, 11.5, 0., 5));
    // The crown, and the fronds that part to either side.
    k.now = Stuff::Leaf;
    k.curve(
        CROWN,
        0,
        &[
            (41., 3.),
            (56., 6.),
            (67., 17.),
            (68., 30.),
            (60., 26.),
            (54., 31.),
            (48., 25.),
            (41., 29.),
            (34., 25.),
            (28., 31.),
            (22., 26.),
            (14., 30.),
            (15., 17.),
            (26., 6.),
        ],
    );
    for (x, y, u, v, w) in [
        (18f32, 24f32, 9f32, 56f32, 4.4f32),
        (24., 26., 20., 66., 4.6),
        (64., 24., 73., 55., 4.4),
        (58., 26., 62., 66., 4.6),
    ] {
        k.limb(
            NEAR,
            0,
            &[(x, y, w), ((x + u) / 2. + if u < 40. { -2. } else { 2. }, (y + v) / 2., w * 0.9), (u, v, 0.9)],
        );
        for i in 1..4 {
            let t = i as f32 / 4. + 0.08;
            let (a, b) = (x + (u - x) * t, y + (v - y) * t);
            k.blade(NEAR, 1, (a, b), (a - 5., b + 5.), 1.9);
            k.blade(NEAR, 1, (a, b), (a + 5., b + 5.), 1.9);
        }
    }
    for (x, y, u, v) in [(30f32, 10f32, 22f32, 20f32), (41., 7., 41., 19.), (52., 10., 60., 20.)] {
        k.limb(CROWN, 1, &[(x, y, 0.5), ((x + u) / 2., (y + v) / 2. - 1., 0.8), (u, v, 0.5)]);
    }
    at([41., 41., 14.5], [40., 8., 12.], [16., 62.], [41., 60., 9., 6.])
}

/// A bull of the reed beds, with two bulrushes where the horns should be and its head already down.
fn rusher(k: &mut Kit) -> At {
    let mut a = hulk(k);
    // Mud to the knees.
    k.now = Stuff::Smooth;
    for (x, y) in [(23f32, 68f32), (46., 68.)] {
        k.p(NEAR, M(x, y, 9., 7., 0., 4));
    }
    // A mane of reeds over the shoulder.
    k.now = Stuff::Leaf;
    for (x, y, u, v) in [
        (34f32, 34f32, 14f32, 19f32),
        (38., 33., 24., 11.),
        (44., 33., 35., 8.),
        (30., 38., 9., 31.),
        (48., 35., 47., 13.),
    ] {
        k.blade(RIDGE, 1, (x, y), (u, v), 3.6);
    }
    for (x, y, u, v) in [(36f32, 36f32, 24f32, 52f32), (43., 37., 34., 57.), (49., 38., 45., 58.)] {
        k.blade(ON, 1, (x, y), (u, v), 4.2);
    }
    a.hx = 61.;
    a.hy = 43.;
    let r = a.hr;
    let face = move |x: f32, y: f32| (a.hx + x * r, a.hy + y * r);
    let ax = 0.22;
    // Ears that stick straight out, and a broad muzzle with a ring.
    k.now = k.body;
    k.blade(CROWN, 0, face(-0.7, -0.3), face(-1.7, 0.02), r * 0.3);
    k.blade(BEHIND, 4, face(0.9, -0.4), face(1.6, -0.2), r * 0.26);
    // Each horn is a green stalk, out and then up, with a brown velvet head and a tip of its own.
    for s in [-1f32, 1.] {
        let j = |x: f32, y: f32, w: f32| {
            let q = face(ax + s * x * if s > 0. { 0.86 } else { 1. }, y);
            (q.0, q.1, r * w)
        };
        let z = if s > 0. { BEHIND } else { CROWN };
        k.now = Stuff::Smooth;
        k.limb(z, 1, &[j(0.5, -0.7, 0.13), j(1.15, -0.95, 0.13), j(1.4, -1.5, 0.12), j(1.34, -2.5, 0.08)]);
        k.now = Stuff::Wool;
        k.limb(z, 4, &[j(1.41, -1.62, 0.25), j(1.38, -2.15, 0.25)]);
    }
    k.now = Stuff::Leaf;
    for (x, y) in [(-0.4f32, -0.42f32), (0.86, -0.42), (0.02, -0.3), (0.5, -0.3)] {
        k.blade(FACE, 1, face(ax, -1.14), face(x, y), r * 0.2);
    }
    a
}

/// A kingfisher, and so naturally a king.
fn halcyon(k: &mut Kit) -> At {
    k.now = Stuff::Smooth;
    for (x, z) in [(36f32, FAR), (45., NEAR)] {
        k.limb(z, 3, &[(x, 64., 2.4), (x, 72., 1.7)]);
        for d in [-3.6f32, 1.6, 6.] {
            k.limb(z, 3, &[(x, 72., 1.4), (x + d, 74.2, 1.1)]);
        }
    }
    k.now = Stuff::Feather;
    for (u, v) in [(14f32, 70f32), (18., 74.), (23., 75.)] {
        k.blade(TAIL, 1, (30., 58.), (u, v), 3.8);
    }
    k.curve(
        TORSO,
        0,
        &[(41., 32.), (55., 38.), (59., 50.), (53., 63.), (41., 68.), (29., 64.), (24., 54.), (28., 40.)],
    );
    k.curve(MARK, 3, &[(48., 38.), (57., 42.), (60., 52.), (53., 64.), (44., 66.), (42., 54.)]);
    // The wing is a cloak, edged with a row of pale spots.
    k.curve(
        ON,
        1,
        &[(38., 38.), (45., 43.), (45., 54.), (37., 62.), (25., 68.), (13., 72.), (19., 58.), (25., 46.)],
    );
    for (x, y) in [(41f32, 56f32), (35., 61.), (28., 65.), (21., 68.)] {
        k.p(ON, M(x, y, 1.6, 1.2, -30., 2));
    }
    for (x, y, u, v) in [(37f32, 46f32, 28f32, 60f32), (41., 49., 35., 58.)] {
        k.limb(ON, 4, &[(x, y, 0.4), ((x + u) / 2. - 1., (y + v) / 2., 0.6), (u, v, 0.4)]);
    }
    // Swept-back crest feathers under the crown.
    let a = at([47., 28., 14.5], [30., 40., 9.], [18., 66.], [48., 54., 9., 11.]);
    for (u, v) in [(22f32, 17f32), (20., 25.), (24., 32.)] {
        k.blade(BEHIND, 1, (40., 24.), (u, v), 4.);
    }
    k.now = Stuff::Smooth;
    // A pale patch behind the eye, a bright throat, and a bill longer than the rest of its face.
    k.mark(FACE, 5, &[(34., 27.), (40., 28.), (42., 34.), (37., 38.), (32., 34.)]);
    k.mark(FACE, 3, &[(56., 32.), (60., 37.), (52., 43.), (44., 42.), (48., 36.)]);
    k.curve(FACE, 4, &[(57., 22.5), (68., 26.), (84., 33.), (68., 32.), (57., 30.)]);
    k.curve(FACE, 3, &[(57., 30.4), (68., 32.2), (82., 33.6), (67., 35.6), (57., 34.6)]);
    a
}

/// Small, gold, and on straight.
fn coronet(k: &mut Kit, at: &Spots) {
    k.now = Stuff::Metal;
    let up = |x: f32, y: f32| at.on_head(x - 0.08, y);
    let points = [
        up(-0.66, -0.7),
        up(-0.8, -1.55),
        up(-0.36, -1.14),
        up(0., -1.72),
        up(0.36, -1.16),
        up(0.8, -1.6),
        up(0.66, -0.76),
        up(0., -0.62),
    ];
    k.curve(FRONT, 3, &points);
    k.now = Stuff::Smooth;
    for (x, y, c) in [(-0.8f32, -1.58f32, 5u8), (0., -1.76, 5), (0.8, -1.63, 5), (0., -0.92, 7)] {
        let q = up(x, y);
        k.p(FRONT, E(q.0, q.1, at.at.hr * 0.12, at.at.hr * 0.12, 0., c));
    }
}

/// An eel of great age, standing on most of itself.
fn eelder(k: &mut Kit) -> At {
    k.limb(FAR, 0, &[(12., 58., 3.4), (22., 55., 6.), (40., 55., 7.6), (55., 60., 7.6)]);
    k.now = Stuff::Smooth;
    k.curve(BEHIND, 1, &[(44., 60.), (36., 52.), (30., 40.), (33., 26.), (42., 18.), (46., 30.), (46., 46.)]);
    k.now = k.body;
    k.limb(
        TORSO,
        0,
        &[(56., 61., 7.8), (49., 68., 7.), (32., 69., 6.6), (17., 69., 5.), (6., 66., 3.), (1., 60., 1.4)],
    );
    k.limb(NEAR, 0, &[(52., 66., 7.4), (47., 57., 8.4), (43., 47., 8.6), (44., 37., 8.4), (49., 30., 8.4)]);
    k.now = Stuff::Smooth;
    k.mark(NEAR, 2, &[(50., 36.), (53., 44.), (52., 53.), (57., 62.), (52., 62.), (46., 53.), (47., 42.)]);
    for x in [20f32, 30., 40.] {
        k.p(MARK, M(x, 74., 4., 2.2, 0., 2));
    }
    k.p(BEHIND, F(1., 62., 9., 3));
    k.now = k.body;
    at([51., 26., 14.], [34., 44., 8.], [6., 64.], [48., 48., 6., 10.])
}

/// Two round lenses on the end of the nose, and eyebrows over them.
fn spectacles(k: &mut Kit, at: &Spots) {
    let r = at.at.hr;
    let eyes = [(at.axis - 0.45, -0.02f32, 1f32), (at.axis + 0.41, -0.03, 0.84)];
    k.now = Stuff::Metal;
    let (p, q) = (at.on_head(at.axis - 0.1, 0.02), at.on_head(at.axis + 0.08, 0.02));
    k.p(EYES, L(p.0, p.1, 0.8, q.0, q.1, 0.8, 3));
    let (p, q) = (at.on_head(at.axis - 0.8, -0.04), at.on_head(at.axis - 1.2, -0.16));
    k.p(EYES, L(p.0, p.1, 0.7, q.0, q.1, 0.7, 3));
    for (x, y, narrow) in eyes {
        let (cx, cy) = at.on_head(x, y);
        let (w, h) = (r * 0.4 * narrow, r * 0.42);
        // A ring, so that the eye drawn later shows through.
        k.p(EYES, E(cx, cy, w, h, 0., 3));
        k.p(EYES, M(cx, cy, w * 0.8, h * 0.8, 0., 5));
    }
    k.now = Stuff::Wool;
    for (x, y, lean) in [(at.axis - 0.52, -0.62f32, -0.1f32), (at.axis + 0.5, -0.6, 0.1)] {
        let (a, b) = (at.on_head(x - 0.28, y - lean), at.on_head(x + 0.28, y + lean));
        k.limb(
            FRONT,
            5,
            &[(a.0, a.1, r * 0.1), ((a.0 + b.0) / 2., (a.1 + b.1) / 2. - r * 0.08, r * 0.14), (b.0, b.1, r * 0.1)],
        );
    }
}

/// A long beard, and a moustache that drifts as if it were still under water.
fn beard(k: &mut Kit, at: &Spots) {
    let r = at.at.hr;
    let f = |x: f32, y: f32| at.on_head(at.axis + x, y);
    k.now = Stuff::Fur;
    k.curve(
        FACE,
        5,
        &[
            f(-0.55, 0.42),
            f(0., 0.5),
            f(0.55, 0.4),
            f(0.52, 1.0),
            f(0.3, 1.7),
            f(0.06, 2.3),
            f(-0.16, 1.66),
            f(-0.5, 1.1),
        ],
    );
    for s in [-1f32, 1.] {
        k.blade(EYES, 5, f(s * 0.02, 0.36), f(s * 1.0, 0.72), r * 0.17);
    }
}
