//! The kin of Solmark's jungle: their body plans, and the caps, bells, hats and briefcases that go with them.
//!
//! They work just like the ones of the cold coast in `coast`.
use super::plans::{at, prowl};
use super::*;

/// The plans of the jungle, by name. None for any other.
pub(super) fn plan(k: &mut Kit, name: &str) -> Option<At> {
    Some(match name {
        "bracelet" => bracelet(k),
        "condoler" => condoler(k),
        "gibbon" => gibbon(k),
        "howler" => howler(k),
        "worker" => worker(k),
        "adviser" => adviser(k),
        "sloth" => sloth(k),
        "macaw" => macaw(k),
        "mantis" => mantis(k),
        "caiman" => caiman(k),
        "gardener" => gardener(k),
        "piano" => piano(k),
        _ => return None,
    })
}

pub(super) fn features(k: &mut Kit, at: &Spots, name: &str) -> bool {
    match name {
        "sorry" => sorry(k, at),
        "jester" => jester(k, at),
        "howl" => howl(k, at),
        "clipboard" => clipboard(k),
        "business" => business(k),
        "woolcap" => wool_cap(k, at),
        "axe" => axe(k),
        "skullmask" => skull_mask(k, at),
        "orchid" => orchid(k, at),
        "atomiser" => atomiser(k),
        "strawhat" => straw_hat(k, at),
        "border" => flower_border(k),
        _ => return false,
    }
    true
}

/// Five petals and a middle. Given: where, how large, which colours, and how far it is turned.
fn blossom(k: &mut Kit, z: u8, (x, y): (f32, f32), r: f32, (petal, middle): (u8, u8), turn: f32) {
    for i in 0..5 {
        let a = turn + i as f32 * std::f32::consts::TAU / 5.;
        k.p(z, E(x + a.cos() * r * 0.62, y + a.sin() * r * 0.62, r * 0.52, r * 0.42, a.to_degrees(), petal));
    }
    k.p(z, E(x, y, r * 0.34, r * 0.34, 0., middle));
}

/// Two lobes and a point.
fn heart(k: &mut Kit, z: u8, c: u8, (x, y): (f32, f32), r: f32) {
    let q = |a: f32, b: f32| (x + a * r, y + b * r);
    k.curve(
        z,
        c,
        &[
            q(0., -0.45),
            q(0.5, -0.95),
            q(1.05, -0.5),
            q(0.8, 0.25),
            q(0., 1.1),
            q(-0.8, 0.25),
            q(-1.05, -0.5),
            q(-0.5, -0.95),
        ],
    );
}

// ---------------------------------------------------------------- snakes that mean well

/// A small snake that has gone once round, with its tail in the clasp and a charm hanging off it.
fn bracelet(k: &mut Kit) -> At {
    k.now = Stuff::Scale;
    k.limb(FAR, 0, &[(15., 61., 5.4), (20., 53., 5.2), (31., 49., 5.), (44., 49., 5.), (56., 53., 5.2)]);
    k.limb(
        NEAR,
        0,
        &[
            (56., 53., 6.),
            (62., 60., 6.6),
            (55., 67., 6.8),
            (40., 70., 7.),
            (24., 68., 6.6),
            (14., 61., 5.6),
            (13., 52., 4.2),
        ],
    );
    k.limb(NEAR, 0, &[(13., 52., 4.2), (17., 44., 3.), (24., 41., 1.6)]);
    // Bands, as on any good bangle.
    for (x, y, lean) in [(18f32, 65f32, 34f32), (28., 69.4, 12.), (39., 70.6, 0.), (50., 69., -14.), (59.6, 63.4, -44.)]
    {
        k.p(NEAR, M(x, y, 2., 8., lean, 1));
    }
    k.now = Stuff::Metal;
    k.p(ON, E(38., 60.6, 2.2, 2.2, 0., 5));
    k.now = Stuff::Smooth;
    k.now = k.body;
    k.limb(NEAR, 0, &[(60., 58., 6.4), (58., 49., 6.6), (53., 41., 6.8)]);
    k.now = Stuff::Smooth;
    heart(k, FRONT, 3, (24., 74.2 - 7.), 5.4);
    k.p(FRONT, M(22., 64.6, 1.4, 1.2, 0., 5));
    k.now = k.body;
    at([51., 33., 14.], [30., 48., 8.], [22., 42.], [40., 66., 10., 5.])
}

/// Grown: six metres of sympathy, piled up so that there's somewhere to lean.
fn condoler(k: &mut Kit) -> At {
    k.now = Stuff::Scale;
    // The coils, widest at the bottom.
    k.limb(FAR, 0, &[(10., 62., 7.), (24., 55., 8.), (44., 54., 8.), (62., 60., 7.)]);
    k.limb(TORSO, 0, &[(64., 62., 7.), (58., 68., 8.), (38., 69., 8.6), (17., 68., 8.), (9., 61., 7.)]);
    k.limb(ON, 0, &[(58., 52., 6.4), (52., 57., 7.6), (36., 58., 8.), (21., 56., 7.), (17., 50., 6.)]);
    k.limb(BEHIND, 0, &[(17., 50., 6.), (28., 44., 7.), (44., 44., 7.), (57., 51., 6.4)]);
    // Diamonds along its side.
    for (x, y) in [(17f32, 66f32), (31., 69.4), (46., 69.), (59., 65.)] {
        k.mark(TORSO, 1, &[(x - 5.6, y), (x, y - 5.), (x + 5.6, y), (x, y + 5.)]);
        k.p(TORSO, M(x, y, 2., 1.8, 0., 2));
    }
    for (x, y) in [(26f32, 57.4f32), (39., 58.6), (52., 56.)] {
        k.mark(ON, 1, &[(x - 5., y), (x, y - 4.4), (x + 5., y), (x, y + 4.4)]);
        k.p(ON, M(x, y, 1.8, 1.6, 0., 2));
    }
    // The neck, leaning over to whoever it is.
    k.limb(NEAR, 0, &[(33., 54., 8.), (30., 42., 8.4), (36., 31., 8.4), (46., 25., 8.4)]);
    k.mark(NEAR, 2, &[(36., 56.), (35., 43.), (41., 34.), (49., 32.), (44., 38.), (40., 45.), (40., 56.)]);
    k.now = k.body;
    at([51., 23., 14.], [30., 40., 9.], [10., 60.], [38., 50., 8., 10.])
}

/// Eyebrows up in the middle, a black band, and a clean handkerchief held out on the end of its tail.
fn sorry(k: &mut Kit, at: &Spots) {
    let r = at.at.hr;
    k.now = Stuff::Smooth;
    k.mark(NEAR, 4, &[(20., 46.), (30., 48.), (42., 45.), (42., 50.), (31., 53.), (20., 51.)]);
    for (x, y, lean) in [(at.axis - 0.5, -0.66f32, 0.16f32), (at.axis + 0.46, -0.64, -0.16)] {
        let (a, b) = (at.on_head(x - 0.24, y + lean), at.on_head(x + 0.24, y - lean));
        k.limb(FRONT, 4, &[(a.0, a.1, r * 0.07), (b.0, b.1, r * 0.09)]);
    }
    k.now = Stuff::Scale;
    k.limb(FRONT, 0, &[(62., 60., 4.6), (70., 53., 3.4), (69., 45., 2.4), (65., 41., 1.6)]);
    k.now = Stuff::Smooth;
    k.curve(
        FRONT,
        5,
        &[(62., 38.), (68., 36.), (75., 39.), (77., 46.), (74., 52.), (70., 47.), (66., 53.), (63., 46.)],
    );
    k.limb(FRONT, 2, &[(66., 41., 0.4), (69., 46., 0.4), (74., 48., 0.4)]);
}

// ---------------------------------------------------------------- the loud ones

/// All arms, and hanging from something just out of the picture by one of them.
fn gibbon(k: &mut Kit) -> At {
    // The creeper it swings on.
    k.now = Stuff::Leaf;
    k.limb(BEHIND, 1, &[(17., 0., 1.8), (18., 12., 1.8), (16., 24., 1.6), (18., 33., 1.)]);
    k.blade(BEHIND, 1, (17., 22.), (8., 28.), 2.6);
    k.blade(BEHIND, 1, (17., 31.), (25., 36.), 2.6);
    k.now = Stuff::Fur;
    k.limb(FAR, 0, &[(36., 64., 5.4), (31., 69., 4.)]);
    k.paw(FAR, 1, 31., 72., 5.2, false);
    k.limb(NEAR, 0, &[(45., 64., 5.6), (49., 69., 4.2)]);
    k.paw(NEAR, 1, 51., 72.2, 5.6, false);
    k.limb(TORSO, 0, &[(42., 48., 8.4), (40., 56., 10.4), (40., 62., 9.8)]);
    k.mark(MARK, 2, &[(42., 48.), (49., 54.), (49., 63.), (42., 69.), (36., 64.), (36., 54.)]);
    // One arm up, the other telling a story.
    k.limb(FAR, 0, &[(33., 50., 4.4), (20., 44., 3.6), (13., 30., 3.2), (17., 15., 3.)]);
    k.p(FAR, E(17.6, 12.6, 4., 4.4, 0., 1));
    k.limb(NEAR, 0, &[(49., 50., 4.6), (60., 57., 3.8), (70., 47., 3.4), (72., 38., 3.)]);
    k.limb(NEAR, 1, &[(72., 37., 2.4), (69., 32., 1.5)]);
    k.limb(NEAR, 1, &[(72., 37., 2.4), (74., 31., 1.5)]);
    k.limb(NEAR, 1, &[(72., 38., 2.4), (78., 35., 1.4)]);
    k.now = k.body;
    at([43., 34., 14.5], [30., 48., 7.], [30., 64.], [42., 58., 9., 10.])
}

/// Grown, and with an audience at last. The suit is cut from two others.
fn howler(k: &mut Kit) -> At {
    k.now = Stuff::Fur;
    k.limb(
        TAIL,
        0,
        &[(26., 62., 5.), (12., 64., 4.4), (5., 54., 4.), (8., 43., 3.6), (16., 42., 3.), (16., 48., 2.4)],
    );
    k.limb(FAR, 0, &[(30., 62., 8.), (26., 69., 5.6)]);
    k.paw(FAR, 1, 27., 72., 7., false);
    k.limb(FAR, 0, &[(28., 40., 6.), (17., 34., 5.), (12., 22., 4.4)]);
    k.p(FAR, E(11., 17., 5., 5.4, 0., 1));
    k.limb(TORSO, 0, &[(41., 40., 12.), (39., 50., 15.), (39., 60., 14.4)]);
    k.limb(NEAR, 0, &[(51., 66., 6.4), (52., 70., 5.6)]);
    k.paw(NEAR, 1, 53., 72.2, 7.6, false);
    k.now = Stuff::Smooth;
    // Diamonds in two colours, down the front.
    k.curve(ON, 5, &[(33., 37.), (50., 37.), (56., 50.), (55., 62.), (43., 69.), (30., 64.), (27., 50.)]);
    for (i, (x, y)) in [(36f32, 45f32), (47., 45.), (30.6, 54.), (41.6, 54.), (52.6, 54.), (36., 63.), (47., 63.)]
        .into_iter()
        .enumerate()
    {
        k.mark(ON, if i % 2 == 0 { 3 } else { 1 }, &[(x - 5.4, y), (x, y - 8.6), (x + 5.4, y), (x, y + 8.6)]);
    }
    for y in [45f32, 54., 63.] {
        k.p(ON, E(42., y, 1.8, 1.8, 0., 4));
    }
    // A ruff, and an arm flung out over the stalls.
    k.now = Stuff::Wool;
    for i in 0..7 {
        let x = 28. + i as f32 * 4.6;
        k.p(ON, E(x, 38. + ((i - 3) as f32).abs() * -0.7, 3.8, 3.4, 0., 5));
    }
    k.now = Stuff::Fur;
    k.limb(NEAR, 0, &[(54., 43., 6.4), (64., 48., 5.2), (72., 39., 4.4)]);
    k.p(NEAR, E(74., 34.6, 4.8, 5.2, 0., 1));
    k.now = k.body;
    at([42., 25., 14.5], [26., 40., 10.], [8., 44.], [41., 54., 13., 15.])
}

/// Three horns of cloth, and a bell on each of them.
fn jester(k: &mut Kit, at: &Spots) {
    let up = |points: &[(f32, f32)]| at.all_on_head(points);
    k.now = Stuff::Smooth;
    k.curve(
        CROWN,
        1,
        &up(&[
            (0.05, -0.62),
            (0.98, -0.42),
            (1.5, -1.1),
            (2.1, -0.9),
            (1.86, -0.3),
            (2.3, -1.3),
            (1.4, -1.86),
            (0.4, -1.4),
        ]),
    );
    k.curve(
        CROWN,
        3,
        &up(&[
            (-0.05, -0.62),
            (-1., -0.4),
            (-1.5, -1.0),
            (-2.0, -0.8),
            (-1.8, -0.2),
            (-2.3, -1.2),
            (-1.5, -1.8),
            (-0.4, -1.4),
        ]),
    );
    k.curve(
        FRONT,
        1,
        &up(&[(-0.8, -0.76), (-0.5, -1.7), (0.1, -2.2), (0.6, -2.0), (0.3, -1.6), (0.86, -0.8), (0.1, -0.94)]),
    );
    let band: Vec<_> = up(&[(-1.0, -0.46), (0.05, -0.7), (1.02, -0.5)])
        .iter()
        .map(|p| (p.0, p.1, at.at.hr * 0.15))
        .collect();
    k.limb(FRONT, 5, &band);
    k.now = Stuff::Metal;
    for (x, y) in [(1.84f32, -0.24f32), (-1.8, -0.14), (0.66, -1.96)] {
        let q = at.on_head(x, y);
        k.p(FRONT, E(q.0, q.1, at.at.hr * 0.2, at.at.hr * 0.2, 0., 3));
        k.p(FRONT, M(q.0, q.1 + at.at.hr * 0.06, at.at.hr * 0.12, 0.6, 0., 4));
    }
}

/// A pale muzzle, thrown wide open.
fn howl(k: &mut Kit, at: &Spots) {
    let r = at.at.hr;
    let f = |x: f32, y: f32| at.on_head(at.axis + x, y);
    let m = f(0., 0.44);
    k.p(FACE, E(m.0, m.1, r * 0.6, r * 0.46, 0., 2));
    let n = f(0., 0.12);
    k.p(EYES, M(n.0, n.1, r * 0.13, r * 0.08, 0., 4));
    let g = f(0., 0.34);
    k.p(EYES, G(g.0, g.1, r * 0.36));
}

// ---------------------------------------------------------------- the busy ones

/// An ant on its hind legs, in three parts, every one of them eager.
fn worker(k: &mut Kit) -> At {
    k.now = Stuff::Smooth;
    k.p(TAIL, E(24., 62., 13., 10.4, 24., 0));
    for (x, y, lean) in [(18f32, 60f32, 24f32), (25., 62.6, 24.), (32., 65., 24.)] {
        k.p(TAIL, M(x, y, 1.6, 9., lean, 1));
    }
    for (x, z) in [(37f32, FAR), (45., NEAR)] {
        k.limb(z, 1, &[(x, 60., 2.8), (x + 3., 67., 2.4), (x + 1., 73., 2.)]);
        k.p(z, E(x + 3.4, 73.6, 4., 2., 0., 1));
    }
    k.limb(FAR, 1, &[(37., 53., 2.4), (29., 50., 2.), (24., 43., 1.8)]);
    k.p(TORSO, E(41., 54., 7.6, 9., 0., 0));
    k.p(MARK, M(43., 56., 4.6, 6., 0., 2));
    k.limb(FRONT, 1, &[(46., 52., 2.4), (53., 58., 2.2), (58., 55., 2.)]);
    k.now = k.body;
    at([43., 35., 14.], [30., 50., 7.], [16., 62.], [42., 55., 6., 7.])
}

/// A leaf to write on, and a thorn to write with.
fn clipboard(k: &mut Kit) {
    k.now = Stuff::Leaf;
    k.blade(FRONT, 3, (57., 63.), (68., 39.), 8.);
    k.now = Stuff::Smooth;
    k.limb(FRONT, 4, &[(58.4, 60.6, 0.4), (62., 52., 0.5), (67., 41., 0.4)]);
    for (a, b) in [
        ((57.4f32, 51f32), (61.4f32, 52.6f32)),
        ((59., 47.), (63.4, 48.8)),
        ((63.6, 54.), (67.4, 53.4)),
        ((65., 49.6), (69., 48.4)),
    ] {
        k.p(FRONT, L(a.0, a.1, 0.4, b.0, b.1, 0.4, 4));
    }
    k.limb(FAR, 5, &[(22.4, 45., 1.3), (24., 35., 0.5)]);
}

/// Grown: a queen's adviser, though nobody has ever met the queen.
fn adviser(k: &mut Kit) -> At {
    k.now = Stuff::Smooth;
    k.p(TAIL, E(21., 57., 17., 13., 30., 0));
    for (x, y) in [(13f32, 52f32), (21., 56.6), (29., 61.)] {
        k.p(TAIL, M(x, y, 2., 12., 30., 1));
    }
    for (x, z) in [(38f32, FAR), (48., NEAR)] {
        k.limb(z, 1, &[(x, 56., 3.6), (x + 4., 65., 3.), (x + 1., 72., 2.6)]);
        k.p(z, E(x + 4., 73., 5.4, 2.6, 0., 4));
    }
    // A dark jacket over a pale front.
    k.p(TORSO, E(43., 48., 10., 13., -4., 0));
    k.mark(MARK, 5, &[(42., 36.), (51., 38.), (52., 48.), (47., 58.), (42., 48.)]);
    k.curve(ON, 4, &[(34., 38.), (41., 36.), (43., 48.), (47., 61.), (38., 63.), (31., 54.)]);
    k.curve(ON, 4, &[(50., 36.), (54., 40.), (55., 52.), (51., 61.), (48., 60.), (51., 48.)]);
    k.limb(FAR, 1, &[(36., 43., 3.), (27., 42., 2.6), (22., 34., 2.4)]);
    k.limb(NEAR, 1, &[(52., 43., 3.2), (62., 50., 2.8), (66., 57., 2.6)]);
    k.now = k.body;
    at([46., 24., 13.5], [30., 40., 9.], [10., 52.], [45., 48., 8., 11.])
}

/// A tie, a pointing finger, and a case with nothing in it but a second tie.
fn business(k: &mut Kit) {
    k.now = Stuff::Smooth;
    k.poly(ON, 3, &[(45., 37.), (49.4, 37.), (48.6, 40.6), (46., 40.6)]);
    k.poly(ON, 3, &[(46.2, 40.6), (48.6, 40.6), (50.4, 52.), (47.6, 55.6), (45.4, 52.)]);
    k.now = Stuff::Rock;
    k.slab(FRONT, 2, 2.2, &[(56., 58.), (77., 58.), (78., 73.), (55., 73.)]);
    k.now = Stuff::Metal;
    k.p(FRONT, L(56., 64., 0.7, 77.6, 64., 0.7, 3));
    k.p(FRONT, E(66.6, 64., 2., 2.2, 0., 3));
    k.now = Stuff::Smooth;
    k.limb(FRONT, 4, &[(62., 58., 1.2), (62.6, 54.4, 1.2), (70.4, 54.4, 1.2), (71., 58., 1.2)]);
    // Up goes the finger.
    k.limb(FAR, 1, &[(22., 34., 2.6), (21., 27., 1.4)]);
}

// ---------------------------------------------------------------- one that is not busy at all

/// A sloth in a check shirt, leaning on its axe, fast asleep on its feet.
fn sloth(k: &mut Kit) -> At {
    k.now = Stuff::Fur;
    k.limb(FAR, 0, &[(32., 64., 8.), (30., 70., 6.)]);
    k.paw(FAR, 1, 30., 72., 7., true);
    k.limb(NEAR, 0, &[(45., 64., 8.4), (47., 70., 6.2)]);
    k.paw(NEAR, 1, 48., 72.2, 7.4, true);
    k.limb(TORSO, 0, &[(39., 42., 11.6), (38., 53., 15.), (39., 62., 14.)]);
    // The shirt.
    k.now = Stuff::Smooth;
    let shirt = [(28f32, 35f32), (50., 35.), (55., 48.), (54., 61.), (40., 64.), (24., 61.), (23., 48.)];
    k.curve(ON, 3, &shirt);
    for x in [29f32, 37., 45., 53.] {
        k.p(ON, M(x, 48., 1.1, 17., 2., 4));
    }
    for y in [41f32, 48., 55., 61.] {
        k.p(ON, M(39., y, 17., 1.1, -1., 4));
    }
    // Moss grows on one that keeps still for long enough.
    k.now = Stuff::Leaf;
    for (x, y, u, v) in [(27f32, 38f32, 18f32, 35f32), (25., 42., 15., 43.), (30., 35., 23., 28.)] {
        k.blade(RIDGE, 1, (x, y), (u, v), 3.2);
    }
    k.now = Stuff::Fur;
    k.limb(FRONT, 0, &[(46., 53., 4.8), (54., 51., 4.4), (59., 49., 4.)]);
    k.limb(FRONT, 0, &[(58., 47., 4.6), (62., 45., 4.2)]);
    k.now = Stuff::Smooth;
    // Sleeves, rolled up.
    k.limb(FRONT, 3, &[(29., 43., 5.6), (36., 52., 5.6), (46., 53.4, 5.2)]);
    k.limb(FRONT, 3, &[(50., 42., 5.4), (57., 46., 5.2)]);
    k.now = Stuff::Smooth;
    for (x, y) in [(60f32, 42.6f32), (62.6, 45.), (60.4, 48.6)] {
        k.limb(FRONT, 5, &[(x, y, 1.3), (x + 5.4, y + 1., 0.7)]);
    }
    k.now = k.body;
    at([44., 29., 14.5], [26., 44., 9.], [24., 62.], [40., 52., 12., 12.])
}

/// Long, sharp, and stood on its head.
fn axe(k: &mut Kit) {
    k.now = Stuff::Rock;
    k.limb(NEAR, 4, &[(62., 34., 2.), (63., 52., 2.1), (62., 72., 2.1)]);
    k.now = Stuff::Metal;
    k.curve(NEAR, 5, &[(59., 63.), (65., 63.), (76., 56.), (78.6, 66.), (76., 75.), (65., 69.), (59., 69.)]);
    k.mark(NEAR, 2, &[(65., 64.), (72., 60.), (72., 71.), (65., 68.)]);
}

/// Knitted, with a bobble, and pulled down over the ears.
fn wool_cap(k: &mut Kit, at: &Spots) {
    let up = |points: &[(f32, f32)]| at.all_on_head(points);
    k.now = Stuff::Wool;
    k.curve(
        FRONT,
        1,
        &up(&[(-1.0, -0.5), (-0.86, -1.2), (-0.1, -1.6), (0.7, -1.4), (1.02, -0.62), (0.1, -0.76)]),
    );
    let band: Vec<_> = up(&[(-1.06, -0.4), (0., -0.64), (1.08, -0.5)])
        .iter()
        .map(|p| (p.0, p.1, at.at.hr * 0.19))
        .collect();
    k.limb(FRONT, 5, &band);
    let q = at.on_head(-0.2, -1.74);
    k.p(FRONT, E(q.0, q.1, at.at.hr * 0.32, at.at.hr * 0.3, 0., 5));
    // The patches round the eyes that every sloth has.
    k.now = Stuff::Smooth;
    for (x, lean) in [(at.axis - 0.5, -24f32), (at.axis + 0.46, 24.)] {
        let q = at.on_head(x, 0.06);
        k.p(HEAD, M(q.0, q.1, at.at.hr * 0.42, at.at.hr * 0.26, lean, 4));
    }
}

// ---------------------------------------------------------------- the rest

/// A macaw that dresses for funerals and enjoys them.
fn macaw(k: &mut Kit) -> At {
    k.now = Stuff::Smooth;
    // A perch, being a bone. It is made of wood.
    k.limb(BEHIND, 5, &[(20., 71., 2.6), (62., 70., 2.6)]);
    for (x, y) in [(18.6f32, 69f32), (18.6, 73.4), (63.6, 68.), (63.6, 72.4)] {
        k.p(BEHIND, E(x, y, 3.2, 3., 0., 5));
    }
    for x in [37f32, 47.] {
        for d in [-2.4f32, 0.6, 3.6] {
            k.limb(NEAR, 4, &[(x, 65., 2.), (x + d, 71., 1.5)]);
        }
    }
    k.now = Stuff::Feather;
    for (u, v, c) in [(20f32, 79f32, 3u8), (14., 77., 1), (26., 80., 1)] {
        k.blade(TAIL, c, (31., 56.), (u, v), 3.6);
    }
    k.curve(
        TORSO,
        0,
        &[(43., 27.), (55., 34.), (59., 47.), (54., 61.), (43., 67.), (32., 62.), (27., 48.), (32., 34.)],
    );
    // Ribs, in pale feathers.
    for (y, w) in [(44f32, 8f32), (50., 8.4), (56., 7.)] {
        k.limb(MARK, 5, &[(49. - w * 0.4, y - 1.6, 0.9), (50., y, 1.1), (49. + w, y - 3., 0.8)]);
    }
    k.limb(MARK, 5, &[(49., 40., 0.9), (49.6, 60., 0.9)]);
    // The wing: long feathers in three colours, folded like a cape.
    for (u, v, c) in [(17f32, 70f32, 3u8), (21., 64., 1), (22., 57., 3)] {
        k.blade(ON, c, (39., 40.), (u, v), 5.6);
    }
    k.curve(ON, 0, &[(40., 32.), (47., 40.), (45., 52.), (36., 58.), (28., 54.), (28., 42.), (33., 34.)]);
    for (x, y, u, v) in [(38f32, 38f32, 32f32, 53f32), (42., 40., 38., 55.)] {
        k.limb(ON, 4, &[(x, y, 0.4), (u, v, 0.4)]);
    }
    k.now = k.body;
    at([48., 23., 14.], [32., 38., 9.], [20., 74.], [48., 50., 9., 12.])
}

/// A white face with dark hollows, a great hooked beak, and one feather stood straight up.
fn skull_mask(k: &mut Kit, at: &Spots) {
    let r = at.at.hr;
    let f = |points: &[(f32, f32)]| at.all_on_head(points);
    k.now = Stuff::Feather;
    for (x, y, u, v, c) in
        [(-0.3f32, -0.8f32, -1.1f32, -1.9f32, 1u8), (0., -0.9, -0.3, -2.2, 3), (-0.6, -0.6, -1.7, -1.3, 1)]
    {
        k.blade(BEHIND, c, at.on_head(x, y), at.on_head(u, v), r * 0.24);
    }
    k.now = Stuff::Smooth;
    k.mark(
        HEAD,
        5,
        &f(&[(-0.32, -0.6), (0.4, -0.94), (1.1, -0.5), (1.1, 0.5), (0.4, 0.94), (-0.1, 0.6), (-0.4, 0.1)]),
    );
    let q = at.on_head(0.26, -0.14);
    k.p(HEAD, M(q.0, q.1, r * 0.4, r * 0.44, 0., 4));
    // Stitches where the cheek would be.
    for i in 0..3 {
        let x = -0.02 + i as f32 * 0.2;
        let (a, b) = (at.on_head(x, 0.48), at.on_head(x + 0.02, 0.72));
        k.p(FACE, L(a.0, a.1, 0.5, b.0, b.1, 0.5, 4));
    }
    k.curve(FACE, 4, &f(&[(0.7, -0.5), (1.4, -0.42), (1.9, 0.1), (1.92, 0.95), (1.6, 0.5), (0.8, 0.34)]));
    k.curve(FAR, 4, &f(&[(0.6, 0.3), (1.3, 0.44), (1.44, 0.8), (0.8, 0.86)]));
    k.limb(
        FACE,
        2,
        &f(&[(0.9, -0.3), (1.4, -0.22), (1.7, 0.2)]).iter().map(|p| (p.0, p.1, r * 0.05)).collect::<Vec<_>>(),
    );
}

/// A mantis as thin as a stem, with its arms folded, waiting to be mistaken for something else.
fn mantis(k: &mut Kit) -> At {
    k.skull = false;
    k.now = Stuff::Leaf;
    k.blade(TAIL, 1, (38., 58.), (14., 70.), 6.);
    k.blade(TAIL, 0, (40., 57.), (20., 74.), 5.);
    k.now = Stuff::Smooth;
    for (x, u, z) in [(36f32, 27f32, FAR), (45., 56., NEAR), (38., 34., NEAR), (43., 48., FAR)] {
        k.limb(z, 1, &[(x, 57., 2.), ((x + u) / 2. + (u - x) * 0.3, 62., 1.7), (u, 74., 1.3)]);
    }
    k.limb(TORSO, 0, &[(41., 38., 4.4), (41., 48., 4.8), (40., 58., 6.)]);
    // Two folded arms, each with a row of petals where the spikes would be.
    for s in [-1f32, 1.] {
        let x = |d: f32| 41. + s * d;
        k.limb(FRONT, 0, &[(x(3.), 44., 2.8), (x(13.), 51., 3.2), (x(12.), 40., 2.8)]);
        k.limb(FRONT, 1, &[(x(12.), 40., 2.6), (x(6.), 47., 1.6)]);
        for y in [43f32, 46.6, 50.] {
            k.p(FRONT, E(x(15.4), y, 2.2, 1.6, s * 20., 3));
        }
    }
    // A heart-shaped face, broad at the eyes.
    k.now = Stuff::Smooth;
    k.curve(
        HEAD,
        0,
        &[
            (26., 20.),
            (34., 17.),
            (41., 19.),
            (48., 17.),
            (56., 20.),
            (54., 29.),
            (46., 36.),
            (41., 39.),
            (36., 36.),
            (28., 29.),
        ],
    );
    k.now = k.body;
    at([41., 26., 12.], [40., 40., 8.], [18., 70.], [41., 50., 6., 9.])
}

/// Everything else about it is flower: five broad petals behind the head, and a lip like a bib.
fn orchid(k: &mut Kit, at: &Spots) {
    let (x, y) = (at.at.hx, at.at.hy);
    k.now = Stuff::Leaf;
    let petals: [((f32, f32), f32, u8); 5] = [
        ((0., -28.), 9., 3),
        ((-28., -13.), 10., 3),
        ((28., -13.), 10., 3),
        ((-24., 14.), 8., 1),
        ((24., 14.), 8., 1),
    ];
    for ((u, v), w, c) in petals {
        k.blade(BEHIND, c, (x + u * 0.1, y + v * 0.1), (x + u, y + v), w);
        for lean in [-0.12f32, 0., 0.12] {
            let (p, q) = (u - v * lean, v + u * lean);
            k.limb(
                BEHIND,
                if c == 3 { 1 } else { 3 },
                &[(x + p * 0.35, y + q * 0.35, 0.5), (x + p * 0.82, y + q * 0.82, 0.3)],
            );
        }
    }
    k.now = Stuff::Smooth;
    for s in [-1f32, 1.] {
        k.limb(CROWN, 1, &[(x + s * 4., y - 8., 0.9), (x + s * 9., y - 17., 0.8), (x + s * 15., y - 19., 1.2)]);
    }
    for (u, v) in [(-9f32, 6f32), (-7., 8.4), (9., 6.), (7., 8.4)] {
        k.p(FACE, M(x + u * 0.9, y + v * 0.7, 0.9, 0.9, 0., 3));
    }
}

/// A caiman who found out that people like it better downwind.
fn caiman(k: &mut Kit) -> At {
    k.now = Stuff::Scale;
    k.limb(TAIL, 0, &[(31., 60., 9.), (18., 66., 7.), (7., 68., 4.4), (0., 63., 1.6)]);
    for (x, y, s) in [(23f32, 56.6f32, 5f32), (15., 60., 4.4), (8., 62.8, 3.4)] {
        k.poly(TAIL, 1, &[(x - s, y + 2.4), (x - s * 0.2, y - s), (x + s * 0.8, y + 0.4)]);
    }
    k.limb(FAR, 0, &[(35., 62., 7.4), (33., 69., 5.6)]);
    k.paw(FAR, 0, 34., 72., 6.4, true);
    k.limb(TORSO, 0, &[(42., 38., 10.4), (40., 49., 13.4), (39., 60., 13.)]);
    k.mark(MARK, 2, &[(46., 36.), (54., 44.), (53., 58.), (46., 70.), (39., 66.), (41., 50.)]);
    for y in [46f32, 52., 58., 64.] {
        k.p(MARK, L(41., y, 0.4, 53., y - 1., 0.4, 4));
    }
    k.limb(NEAR, 0, &[(47., 62., 8.), (48., 69., 6.)]);
    k.paw(NEAR, 0, 50., 72.2, 7., true);
    for (x, y) in [(29f32, 42f32), (27., 50.), (28., 34.)] {
        k.poly(RIDGE, 1, &[(x, y - 4.), (x - 6., y + 0.4), (x + 1., y + 4.)]);
    }
    k.limb(FAR, 0, &[(35., 43., 5.), (28., 51., 4.4), (33., 56., 4.)]);
    k.limb(NEAR, 0, &[(50., 42., 5.4), (58., 49., 4.4), (64., 47., 4.)]);
    // The snout, long and rather pleased with itself.
    k.curve(
        HEAD,
        0,
        &[(50., 17.), (58., 20.), (67., 22.), (75., 21.), (78., 26.), (74., 31.), (60., 33.), (50., 34.)],
    );
    k.curve(FAR, 2, &[(50., 32.), (62., 32.6), (74., 31.), (72., 35.6), (60., 37.6), (50., 37.)]);
    k.now = Stuff::Smooth;
    for x in [58f32, 63., 68., 73.] {
        k.poly(HEAD, 5, &[(x - 1.3, 31.8), (x + 1.3, 31.5), (x, 35.)]);
    }
    k.p(FACE, M(74.4, 23.6, 1.3, 1., 0., 4));
    blossom(k, FRONT, (39., 15.), 7.4, (3, 5), 0.3);
    k.now = k.body;
    at([47., 25., 11.5], [30., 40., 9.], [4., 64.], [44., 52., 10., 13.])
}

/// A cut-glass bottle, a rubber bulb, and what comes out.
fn atomiser(k: &mut Kit) {
    k.now = Stuff::Smooth;
    k.limb(FRONT, 3, &[(62., 45., 0.9), (58., 53., 0.9), (62., 58., 0.9)]);
    k.curve(FRONT, 3, &[(61., 48.), (71., 47.), (75., 53.), (73., 60.), (62., 60.), (59., 54.)]);
    k.mark(FRONT, 5, &[(62., 50.), (66., 49.4), (65., 58.), (62.4, 57.)]);
    k.now = Stuff::Metal;
    k.slab(FRONT, 4, 0.8, &[(64., 47.6), (64.4, 43.), (70., 43.), (70., 47.4)]);
    k.now = Stuff::Wool;
    for (x, y, r) in [(74.6f32, 42f32, 2f32), (76.6, 37.6, 2.4), (72.6, 38.6, 1.6)] {
        k.p(BEHIND, E(x, y, r, r, 0., 5));
    }
}

/// A jaguar whose spots have been watered.
fn gardener(k: &mut Kit) -> At {
    // The tail is a watering can's spout, or curls like one.
    k.now = Stuff::Fur;
    k.limb(TAIL, 0, &[(12., 46., 4.4), (4., 38., 3.8), (5., 26., 3.4), (13., 20., 3.), (19., 24., 2.6)]);
    k.now = Stuff::Leaf;
    k.blade(TAIL, 1, (18., 23.), (27., 18.), 3.2);
    k.blade(TAIL, 1, (18., 24.), (26., 29.), 3.2);
    k.now = k.body;
    prowl(k)
}

/// Rosettes that are roses, along the back and down the shoulder.
fn flower_border(k: &mut Kit) {
    k.now = Stuff::Leaf;
    for (x, y, u, v) in [(16f32, 38f32, 10f32, 30f32), (24., 37., 21., 27.), (33., 36., 33., 26.), (42., 33., 43., 23.)]
    {
        k.blade(RIDGE, 1, (x, y), (u, v), 3.);
        k.blade(RIDGE, 1, (x + 3., y), (u + 7., v + 2.), 2.8);
    }
    k.now = Stuff::Smooth;
    for (i, (x, y, r)) in [
        (17f32, 45f32, 5.2f32),
        (28., 43., 5.4),
        (38., 42., 5.2),
        (23., 54., 4.2),
        (44., 49., 4.8),
        (33., 51., 4.),
    ]
    .into_iter()
    .enumerate()
    {
        blossom(k, NEAR, (x, y), r, (if i % 2 == 0 { 3 } else { 5 }, if i % 2 == 0 { 5 } else { 3 }), i as f32);
    }
}

/// Wide, frayed, and with something growing out of the band.
fn straw_hat(k: &mut Kit, at: &Spots) {
    let up = |points: &[(f32, f32)]| at.all_on_head(points);
    k.now = Stuff::Wool;
    k.curve(CROWN, 5, &up(&[(-0.84, -0.62), (-0.7, -1.4), (0., -1.62), (0.7, -1.44), (0.9, -0.7)]));
    k.curve(
        FRONT,
        5,
        &up(&[
            (-1.8, -0.3),
            (-0.9, -0.72),
            (0.1, -0.84),
            (1.1, -0.78),
            (1.96, -0.44),
            (1.1, -0.4),
            (0.1, -0.46),
            (-0.9, -0.34),
        ]),
    );
    k.now = Stuff::Smooth;
    let band: Vec<_> = up(&[(-0.8, -0.82), (0.05, -0.98), (0.88, -0.9)])
        .iter()
        .map(|p| (p.0, p.1, at.at.hr * 0.12))
        .collect();
    k.limb(FRONT, 1, &band);
    let q = at.on_head(-0.66, -1.);
    blossom(k, FRONT, q, at.at.hr * 0.34, (3, 5), 0.8);
}

/// A piranha that swallowed a grand piano, and has been much better company since.
fn piano(k: &mut Kit) -> At {
    k.skull = false;
    k.now = Stuff::Scale;
    for (u, v) in [(1f32, 32f32), (0., 60.)] {
        k.blade(TAIL, 1, (15., 46.), (u, v), 7.);
    }
    k.p(TORSO, E(41., 47., 27., 22., 0., 0));
    k.mark(MARK, 3, &[(20., 58.), (40., 56.), (66., 52.), (62., 66.), (44., 71.), (26., 67.)]);
    k.blade(FAR, 1, (36., 66.), (27., 78.), 5.);
    k.blade(NEAR, 1, (32., 52.), (17., 62.), 6.);
    k.now = Stuff::Smooth;
    // The lid, propped open, and the strings under it.
    k.curve(RIDGE, 4, &[(18., 32.), (20., 8.), (34., 2.), (45., 8.), (52., 12.), (60., 27.)]);
    k.curve(RIDGE, 1, &[(23., 31.), (24., 12.), (34., 7.), (43., 12.), (50., 16.), (56., 27.)]);
    for (a, b) in [((28f32, 13f32), 30f32), ((33., 10.), 28.), ((38., 12.), 27.), ((43., 15.), 26.), ((48., 18.), 26.)]
    {
        k.p(RIDGE, L(a.0, a.1, 0.35, a.0 + 1.6, b, 0.35, 3));
    }
    k.now = Stuff::Metal;
    k.limb(ON, 3, &[(57., 28., 0.9), (50., 12., 0.9)]);
    // The jaw, jutting, with an octave and a half in it.
    k.now = Stuff::Scale;
    k.curve(NEAR, 3, &[(46., 52.), (58., 55.), (72., 51.), (75., 57.), (68., 66.), (56., 69.), (47., 63.)]);
    k.now = Stuff::Smooth;
    k.curve(FACE, 4, &[(45., 47.), (58., 49.), (71., 44.), (74., 52.), (60., 58.), (46., 56.)]);
    for i in 0..7 {
        let x = 46.6 + i as f32 * 3.9;
        let y = 48. + if i < 3 { i as f32 * 0.6 } else { (3 - i) as f32 * 0.7 + 2. };
        k.slab(EYES, 5, 0.5, &[(x, y), (x + 3.4, y), (x + 3.3, y + 6.6), (x + 0.2, y + 6.8)]);
    }
    for i in [0, 1, 3, 4, 5] {
        let x = 49. + i as f32 * 3.9;
        let y = 48. + if i < 3 { i as f32 * 0.6 } else { (3 - i) as f32 * 0.7 + 2. };
        k.slab(FRONT, 4, 0.3, &[(x, y - 0.2), (x + 2.1, y - 0.2), (x + 2., y + 3.9), (x + 0.1, y + 3.9)]);
    }
    k.now = k.body;
    at([55., 39., 12.], [38., 30., 12.], [6., 46.], [42., 56., 18., 9.])
}
