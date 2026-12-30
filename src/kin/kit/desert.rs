//! The kin of Solmark's great desert: their body plans, and the horns, toast, sundials and strings that go with them.
//!
//! They work just like the ones of the cold coast in `coast`.
use super::plans::at;
use super::*;

/// The plans of the desert, by name. None for any other.
pub(super) fn plan(k: &mut Kit, name: &str) -> Option<At> {
    Some(match name {
        "meek" => meek(k),
        "surveyor" => surveyor(k),
        "fennec" => fennec(k),
        "gramophone" => gramophone(k),
        "camelcalf" => camel_calf(k),
        "castle" => castle(k),
        "cactling" => cactling(k),
        "saguaro" => saguaro(k),
        "scorpion" => scorpion(k),
        "toaster" => toaster(k),
        "puppet" => puppet(k),
        "sundial" => sundial(k),
        "mirage" => mirage(k),
        "chinchilla" => chinchilla(k),
        _ => return None,
    })
}

pub(super) fn features(k: &mut Kit, at: &Spots, name: &str) -> bool {
    match name {
        "shades" => shades(k, at),
        "pith" => pith_helmet(k, at),
        "echoears" => echo_ears(k, at),
        "hornears" => horn_ears(k, at),
        "pillow" => pillow(k),
        "topbloom" => top_bloom(k, at),
        "visor" => visor(k, at),
        "strings" => strings(k),
        "palmhat" => palm_hat(k, at),
        "dishears" => dish_ears(k, at),
        "icicles" => icicles(k),
        _ => return false,
    }
    true
}

// ---------------------------------------------------------------- the ones who keep a lookout

/// Bolt upright, and holding on to its own tail.
fn meek(k: &mut Kit) -> At {
    k.now = Stuff::Fur;
    k.limb(FAR, 0, &[(34., 65., 5.), (31., 70., 3.6)]);
    k.paw(FAR, 1, 32., 72., 5., false);
    k.limb(TORSO, 0, &[(41., 44., 7.4), (40., 55., 9.4), (40., 63., 9.8)]);
    k.mark(MARK, 2, &[(42., 42.), (48., 50.), (49., 62.), (43., 70.), (36., 64.), (37., 50.)]);
    k.limb(NEAR, 0, &[(45., 65., 5.4), (47., 70., 3.8)]);
    k.paw(NEAR, 1, 48., 72.2, 5.4, false);
    // The tail comes round from behind, and up into both hands.
    k.limb(
        ON,
        1,
        &[(31., 67., 4.), (21., 64., 4.2), (22., 55., 4.), (34., 56., 4.), (47., 54., 4.), (56., 46., 3.8)],
    );
    k.limb(ON, 4, &[(56., 46., 3.8), (59., 39., 2.2)]);
    for (x, y, lean) in [(28f32, 55.4f32, 0f32), (38., 55.8, 8.), (49., 52., 34.)] {
        k.p(ON, M(x, y, 1.4, 5., lean, 4));
    }
    k.limb(FRONT, 0, &[(34., 46., 3.6), (35., 53., 3.), (41., 53.4, 2.8)]);
    k.limb(FRONT, 0, &[(48., 46., 3.8), (52., 51., 3.), (48., 54., 2.8)]);
    k.now = k.body;
    at([42., 31., 14.], [32., 48., 7.], [28., 66.], [42., 58., 8., 10.])
}

/// Dark round the eyes, against the glare.
fn shades(k: &mut Kit, at: &Spots) {
    let r = at.at.hr;
    k.now = Stuff::Smooth;
    for (x, lean, w) in [(at.axis - 0.47, -18f32, 0.36f32), (at.axis + 0.43, 18., 0.31)] {
        let q = at.on_head(x, 0.0);
        k.p(FACE, M(q.0, q.1, r * w, r * 0.42, lean, 1));
    }
    let n = at.on_head(at.axis, 0.34);
    k.p(FACE, M(n.0, n.1 + r * 0.08, r * 0.34, r * 0.26, 0., 2));
    k.p(EYES, M(n.0, n.1 - r * 0.1, r * 0.13, r * 0.09, 0., 4));
}

/// Grown: it has been round the whole desert twice, and has drawn it, with both arms.
fn surveyor(k: &mut Kit) -> At {
    k.now = Stuff::Fur;
    k.limb(TAIL, 0, &[(33., 64., 4.4), (21., 69., 3.8), (11., 72., 3.2), (5., 70., 2.4)]);
    k.limb(TAIL, 4, &[(6., 70.2, 2.4), (2., 68., 1.8)]);
    k.limb(FAR, 0, &[(34., 62., 6.4), (31., 69., 4.4)]);
    k.paw(FAR, 1, 32., 72., 6., false);
    k.limb(TORSO, 0, &[(40., 38., 8.6), (39., 50., 10.4), (39., 61., 10.8)]);
    k.limb(NEAR, 0, &[(45., 63., 6.6), (47., 69., 4.6)]);
    k.paw(NEAR, 1, 49., 72.2, 6.4, false);
    // The map, held out wide: a road, a well, and a cross.
    k.now = Stuff::Smooth;
    k.curve(
        FRONT,
        5,
        &[
            (18., 45.),
            (30., 43.),
            (42., 46.),
            (54., 43.),
            (66., 45.),
            (67., 62.),
            (54., 60.),
            (42., 63.),
            (30., 60.),
            (17., 62.),
        ],
    );
    for x in [30f32, 42., 54.] {
        k.p(FRONT, L(x, 45., 0.3, x, 60., 0.3, 2));
    }
    k.limb(FRONT, 1, &[(22., 57., 0.7), (29., 52., 0.7), (37., 55., 0.7), (45., 50., 0.7), (52., 53., 0.7)]);
    for (a, b) in [((56f32, 49f32), (61f32, 55f32)), ((61., 49.), (56., 55.))] {
        k.p(FRONT, L(a.0, a.1, 0.9, b.0, b.1, 0.9, 3));
    }
    k.p(FRONT, M(24.6, 49., 2., 1.7, 0., 3));
    k.now = Stuff::Fur;
    k.limb(FAR, 0, &[(32., 41., 4.4), (22., 44., 3.6), (17., 50., 3.2)]);
    k.limb(NEAR, 0, &[(48., 41., 4.6), (60., 43., 3.8), (67., 50., 3.4)]);
    k.p(FRONT, E(17.4, 52., 3.2, 3.6, 0., 0));
    k.p(FRONT, E(67., 52., 3.4, 3.8, 0., 0));
    k.now = k.body;
    at([42., 24., 13.5], [30., 42., 9.], [28., 64.], [41., 54., 9., 12.])
}

/// A cork hat with a brass star on it, for going where nobody has been, or not since Tuesday.
fn pith_helmet(k: &mut Kit, at: &Spots) {
    let up = |points: &[(f32, f32)]| at.all_on_head(points);
    k.now = Stuff::Smooth;
    k.curve(CROWN, 5, &up(&[(-0.86, -0.5), (-0.8, -1.2), (-0.1, -1.66), (0.7, -1.34), (0.98, -0.6)]));
    k.curve(
        FRONT,
        5,
        &up(&[
            (-1.5, -0.2),
            (-0.9, -0.7),
            (0.1, -0.84),
            (1.1, -0.74),
            (1.6, -0.3),
            (0.9, -0.42),
            (0.1, -0.5),
            (-0.8, -0.38),
        ]),
    );
    let band: Vec<_> = up(&[(-0.84, -0.78), (0.06, -0.96), (0.94, -0.84)])
        .iter()
        .map(|p| (p.0, p.1, at.at.hr * 0.1))
        .collect();
    k.limb(FRONT, 1, &band);
    k.now = Stuff::Metal;
    let q = at.on_head(0.14, -1.16);
    k.p(FRONT, E(q.0, q.1, at.at.hr * 0.2, at.at.hr * 0.2, 0., 3));
}

// ---------------------------------------------------------------- the good listeners

/// Sitting very still, all ears, with its brush round its feet.
fn fennec(k: &mut Kit) -> At {
    k.now = Stuff::Fur;
    k.limb(TORSO, 0, &[(42., 48., 8.4), (39., 57., 11.), (37., 64., 11.4)]);
    k.mark(MARK, 2, &[(44., 46.), (51., 54.), (49., 64.), (43., 68.), (39., 58.)]);
    for (x, z) in [(43f32, FAR), (49., NEAR)] {
        k.limb(z, 0, &[(x, 56., 4.), (x + 0.6, 65., 3.), (x + 0.6, 70., 2.8)]);
        k.paw(z, 1, x + 2., 72., 4.4, false);
    }
    // The brush.
    k.limb(FRONT, 0, &[(24., 66., 5.), (30., 70.6, 5.2), (41., 71., 4.6)]);
    k.limb(FRONT, 5, &[(41., 71., 4.4), (48., 71., 2.6), (52., 69.6, 1.)]);
    k.now = k.body;
    at([44., 36., 13.5], [30., 50., 8.], [24., 64.], [44., 58., 8., 9.])
}

/// Taller than the rest of it, with the sound going round and round inside.
fn echo_ears(k: &mut Kit, at: &Spots) {
    let r = at.at.hr;
    for (side, z) in [(1f32, BEHIND), (-1., CROWN)] {
        let q = |x: f32, y: f32| at.paired(side, x, y);
        k.now = Stuff::Fur;
        k.curve(
            z,
            0,
            &[
                q(0.16, -0.62),
                q(0.5, -1.5),
                q(1.3, -2.3),
                q(1.86, -2.1),
                q(1.8, -1.2),
                q(1.34, -0.4),
                q(0.86, -0.16),
            ],
        );
        k.now = Stuff::Smooth;
        k.mark(z, 2, &[q(0.5, -0.7), q(0.8, -1.5), q(1.36, -2.04), q(1.62, -1.8), q(1.5, -1.1), q(1.1, -0.5)]);
        let m = q(1.12, -1.22);
        for (w, c) in [(0.36f32, 3u8), (0.24, 2), (0.13, 3)] {
            k.p(z, M(m.0, m.1, r * w, r * w * 1.5, side * 24., c));
        }
    }
}

/// Grown: a cabinet, a record on its chest, a handle at the side, and it knows only one tune.
fn gramophone(k: &mut Kit) -> At {
    k.now = Stuff::Fur;
    k.limb(TAIL, 0, &[(26., 60., 6.), (14., 60., 6.4), (7., 50., 6.), (10., 41., 4.4)]);
    k.limb(TAIL, 5, &[(9., 43., 4.6), (12., 36., 2.6), (16., 33., 0.8)]);
    k.limb(FAR, 0, &[(33., 62., 6.4), (30., 69., 4.6)]);
    k.paw(FAR, 1, 31., 72., 6., false);
    k.limb(TORSO, 0, &[(41., 44., 9.), (40., 54., 12.), (39., 62., 11.6)]);
    k.limb(NEAR, 0, &[(46., 64., 6.6), (48., 69., 4.8)]);
    k.paw(NEAR, 1, 50., 72.2, 6.4, false);
    // The record.
    k.now = Stuff::Smooth;
    k.p(FRONT, E(43., 56., 9.6, 9.6, 0., 4));
    k.p(FRONT, M(43., 56., 7., 7., 0., 1));
    k.p(FRONT, M(43., 56., 6., 6., 0., 4));
    k.p(FRONT, M(43., 56., 3.4, 3.4, 0., 3));
    k.p(FRONT, M(43., 56., 0.9, 0.9, 0., 5));
    k.now = Stuff::Fur;
    k.limb(FAR, 0, &[(33., 48., 4.6), (25., 53., 3.8), (24., 59., 3.4)]);
    k.limb(NEAR, 0, &[(49., 48., 4.8), (58., 52., 4.), (62., 46., 3.6)]);
    // The handle that it winds itself up by.
    k.now = Stuff::Metal;
    k.limb(NEAR, 3, &[(53., 59., 1.3), (64., 59., 1.3), (64., 45., 1.3), (69., 45., 1.3)]);
    k.now = Stuff::Smooth;
    k.p(FRONT, E(70., 45., 2.6, 2.4, 0., 1));
    k.now = k.body;
    at([42., 33., 13.5], [30., 48., 9.], [24., 60.], [42., 56., 10., 12.])
}

/// Two brass horns, opening wide.
fn horn_ears(k: &mut Kit, at: &Spots) {
    let r = at.at.hr;
    for (side, z) in [(1f32, BEHIND), (-1., CROWN)] {
        let q = |x: f32, y: f32| at.paired(side, x, y);
        k.now = Stuff::Metal;
        k.curve(
            z,
            3,
            &[
                q(0.34, -0.7),
                q(0.56, -1.2),
                q(0.5, -1.96),
                q(0.8, -2.5),
                q(2.1, -1.76),
                q(1.9, -1.3),
                q(1.16, -0.9),
                q(0.8, -0.4),
            ],
        );
        let (a, b) = (q(0.62, -2.36), q(2.06, -1.5));
        let (mx, my) = ((a.0 + b.0) / 2., (a.1 + b.1) / 2.);
        let long = (a.0 - b.0).hypot(a.1 - b.1) / 2.;
        let lean = (b.1 - a.1).atan2(b.0 - a.0).to_degrees();
        k.p(z, E(mx, my, long * 1.08, r * 0.42, lean, 3));
        k.p(z, M(mx, my, long * 0.84, r * 0.27, lean, 1));
        k.p(z, M(mx, my, long * 0.4, r * 0.14, lean, 4));
    }
}

// ---------------------------------------------------------------- camels

/// Lying down, with its hump for a pillow rack. It has not been asked to get up yet.
fn camel_calf(k: &mut Kit) -> At {
    k.now = Stuff::Fur;
    k.limb(TAIL, 0, &[(10., 60., 2.6), (4., 64., 2.), (4., 70., 1.6)]);
    k.p(TAIL, E(4., 71.6, 3., 2.8, 0., 1));
    k.curve(RIDGE, 0, &[(12., 56.), (17., 44.), (25., 35.), (33., 35.), (40., 45.), (44., 56.)]);
    k.limb(TORSO, 0, &[(17., 62., 9.6), (31., 61., 11.6), (45., 62., 9.6)]);
    k.limb(NEAR, 0, &[(19., 66., 7.), (28., 70., 4.4), (36., 71., 3.8)]);
    k.paw(NEAR, 1, 39., 72., 4.8, false);
    k.limb(NEAR, 0, &[(46., 65., 6.), (54., 70., 4.), (60., 71., 3.6)]);
    k.paw(NEAR, 1, 63., 72., 4.8, false);
    k.limb(NEAR, 0, &[(46., 60., 7.4), (55., 58., 6.), (58., 48., 5.4), (57., 38., 5.4)]);
    k.now = k.body;
    at([58., 32., 11.], [28., 38., 11.], [10., 62.], [34., 64., 16., 8.])
}

/// On top of the hump: striped, plump, and tied on under the chin of it.
fn pillow(k: &mut Kit) {
    k.now = Stuff::Smooth;
    k.limb(ON, 1, &[(21., 38., 0.9), (18., 48., 0.9), (17., 56., 0.9)]);
    k.limb(ON, 1, &[(38., 38., 0.9), (41., 48., 0.9), (42., 56., 0.9)]);
    k.curve(
        ON,
        3,
        &[
            (14., 25.),
            (22., 27.),
            (30., 24.6),
            (38., 27.),
            (46., 25.),
            (43., 32.),
            (46., 39.),
            (38., 37.6),
            (30., 39.6),
            (22., 37.6),
            (14., 39.),
            (17., 32.),
        ],
    );
    for x in [22f32, 30., 38.] {
        k.p(ON, M(x, 32., 1.8, 8., 0., 5));
    }
    for (x, y) in [(13.4f32, 24.4f32), (46.6, 24.4), (13.4, 39.6), (46.6, 39.6)] {
        k.p(ON, E(x, y, 2.2, 2.2, 0., 1));
    }
}

/// Grown: two humps, two towers, a gate, and a flag on each side for whoever is at home.
fn castle(k: &mut Kit) -> At {
    k.now = Stuff::Fur;
    k.limb(TAIL, 0, &[(9., 48., 2.4), (4., 55., 1.8), (4., 61., 1.4)]);
    k.p(TAIL, E(4., 62., 2.4, 3., 0., 1));
    for (x, z) in [(17f32, FAR), (47., FAR), (12., NEAR), (42., NEAR)] {
        k.limb(z, 0, &[(x, 52., 5.4), (x + 0.6, 61., 3.2), (x, 70., 2.8)]);
        k.paw(z, 1, x + 1.4, 72.4, 4.4, false);
    }
    k.limb(TORSO, 0, &[(14., 47., 9.), (28., 47., 10.4), (44., 46., 9.4)]);
    k.limb(NEAR, 0, &[(46., 47., 8.), (56., 46., 6.4), (62., 36., 5.4), (62., 27., 5.4)]);
    // The saddle cloth, with a row of gold squares.
    k.now = Stuff::Smooth;
    k.curve(ON, 1, &[(13., 37.), (28., 40.), (43., 37.), (44., 54.), (28., 57.), (12., 54.)]);
    for x in [16f32, 22., 28., 34., 40.] {
        k.p(ON, M(x, 51.6 + if x == 28. { 1. } else { 0. }, 1.6, 1.6, 45., 3));
    }
    // A tower on either hump, and the wall between them.
    k.now = Stuff::Rock;
    k.slab(NEAR, 5, 1., &[(18., 27.), (38., 27.), (38., 40.), (18., 40.)]);
    for x in [21f32, 26., 31., 36.] {
        k.slab(NEAR, 5, 0.6, &[(x - 1.6, 23.6), (x + 1.4, 23.6), (x + 1.4, 28.), (x - 1.6, 28.)]);
    }
    for (x, top) in [(9f32, 15f32), (35., 12.)] {
        k.slab(NEAR, 5, 1., &[(x, top), (x + 12., top), (x + 11., 41.), (x + 1., 41.)]);
        for step in 0..3 {
            let u = x - 1. + step as f32 * 5.;
            k.slab(NEAR, 5, 0.6, &[(u, top - 4.), (u + 3.6, top - 4.), (u + 3.6, top + 2.), (u, top + 2.)]);
        }
        k.p(NEAR, M(x + 6., top + 9., 1.7, 3.4, 0., 4));
        k.p(BEHIND, L(x + 6., top, 0.8, x + 6., top - 13., 0.7, 4));
        k.poly(BEHIND, 3, &[(x + 6., top - 13.), (x - 3., top - 10.), (x + 6., top - 6.6)]);
    }
    k.mark(NEAR, 4, &[(24., 41.), (24., 34.), (28., 31.), (32., 34.), (32., 41.)]);
    k.now = k.body;
    at([64., 20., 9.6], [28., 36., 12.], [9., 46.], [28., 48., 16., 9.])
}

// ---------------------------------------------------------------- cactuses

/// Two arms, no patience, and a face in the middle.
fn cactling(k: &mut Kit) -> At {
    k.skull = false;
    k.now = Stuff::Smooth;
    k.limb(FAR, 0, &[(28., 56., 5.), (17., 54., 5.), (15., 45., 4.6)]);
    k.limb(NEAR, 0, &[(53., 58., 5.), (64., 57., 5.), (66., 49., 4.6)]);
    for x in [33f32, 47.] {
        k.paw(NEAR, 1, x, 72., 6., false);
    }
    k.curve(
        TORSO,
        0,
        &[
            (40., 25.),
            (52., 30.),
            (58., 44.),
            (56., 60.),
            (48., 70.),
            (32., 70.),
            (24., 60.),
            (22., 44.),
            (28., 30.),
        ],
    );
    for (x, lean) in [(28f32, 5f32), (52., -5.)] {
        k.p(TORSO, M(x, 48., 1.3, 18., lean, 1));
    }
    k.p(TORSO, M(40., 64., 1.3, 6., 0., 1));
    prickles(k, &[(23., 38.), (57., 39.), (22., 50.), (58., 52.), (31., 64.), (49., 64.), (13., 46.), (68., 50.)]);
    k.now = k.body;
    at([40., 45., 14.], [28., 36., 8.], [24., 64.], [40., 58., 10., 8.])
}

/// Little crosses of thorn.
fn prickles(k: &mut Kit, spots: &[(f32, f32)]) {
    k.now = Stuff::Smooth;
    for &(x, y) in spots {
        k.p(FACE, L(x - 1.7, y - 1.2, 0.45, x + 1.7, y + 1.2, 0.45, 5));
        k.p(FACE, L(x - 1.7, y + 1.2, 0.45, x + 1.7, y - 1.2, 0.45, 5));
    }
}

/// A flower that opens when it's pleased, worn rather on one side.
fn top_bloom(k: &mut Kit, at: &Spots) {
    let r = at.at.hr;
    let (x, y) = at.on_head(0.3, -1.44);
    k.now = Stuff::Smooth;
    for i in 0..6 {
        let a = i as f32 * std::f32::consts::TAU / 6. + 0.4;
        k.p(CROWN, E(x + a.cos() * r * 0.4, y + a.sin() * r * 0.32, r * 0.32, r * 0.25, a.to_degrees(), 3));
    }
    k.p(CROWN, E(x, y, r * 0.2, r * 0.18, 0., 5));
}

/// Grown: a hundred years old, seven feet tall, and still on duty.
fn saguaro(k: &mut Kit) -> At {
    k.skull = false;
    k.now = Stuff::Smooth;
    k.limb(FAR, 0, &[(28., 50., 6.), (15., 50., 6.), (12., 38., 5.8), (12., 27., 5.2)]);
    for x in [32f32, 48.] {
        k.paw(NEAR, 1, x, 72., 7.4, false);
    }
    k.curve(
        TORSO,
        0,
        &[
            (40., 6.),
            (51., 10.),
            (55., 24.),
            (55., 46.),
            (56., 64.),
            (48., 71.),
            (32., 71.),
            (24., 64.),
            (25., 46.),
            (25., 24.),
            (29., 10.),
        ],
    );
    for (x, lean) in [(31f32, 1f32), (49., -1.)] {
        k.p(TORSO, M(x, 42., 1.2, 30., lean, 1));
    }
    prickles(k, &[(27., 38.), (54., 18.), (26., 60.), (12., 30.), (12., 41.), (38., 66.)]);
    // The arm that carries the shield: a split pip of its own fruit, with a sun on it.
    k.now = Stuff::Smooth;
    k.limb(NEAR, 0, &[(53., 40., 6.), (63., 42., 5.6), (65., 50., 5.)]);
    k.now = Stuff::Metal;
    k.curve(FRONT, 1, &[(52., 44.), (64., 41.), (76., 44.), (75., 58.), (64., 69.), (53., 58.)]);
    k.now = Stuff::Smooth;
    k.mark(FRONT, 3, &[(56., 47.), (64., 45.), (72., 47.), (71., 57.), (64., 64.), (57., 57.)]);
    k.p(FRONT, M(64., 53.6, 4., 4., 0., 5));
    k.now = k.body;
    at([40., 27., 13.], [28., 20., 8.], [24., 64.], [40., 54., 11., 13.])
}

/// A row of petals over the brow, standing up like the crest of a helmet.
fn visor(k: &mut Kit, at: &Spots) {
    let r = at.at.hr;
    k.now = Stuff::Smooth;
    for (i, x) in [-0.8f32, -0.4, 0., 0.4, 0.8].into_iter().enumerate() {
        let up = 2.24 - x.abs() * 0.5;
        k.blade(
            BEHIND,
            if i % 2 == 0 { 3 } else { 5 },
            at.on_head(x * 0.5, -1.2),
            at.on_head(x * 1.5, -up),
            r * 0.24,
        );
    }
    k.curve(
        FRONT,
        1,
        &at.all_on_head(&[
            (-1.12, -0.5),
            (-0.6, -0.86),
            (0., -0.98),
            (0.6, -0.86),
            (1.12, -0.5),
            (0.6, -0.46),
            (0., -0.62),
            (-0.6, -0.46),
        ]),
    );
}

// ---------------------------------------------------------------- the hot ones

/// A scorpion that has lit the end of itself.
fn scorpion(k: &mut Kit) -> At {
    k.now = Stuff::Smooth;
    // The tail, over its back, in beads.
    for (x, y, r) in [
        (15f32, 56f32, 6.4f32),
        (9., 47., 5.8),
        (9., 36., 5.2),
        (15., 26., 4.8),
        (24., 19., 4.4),
        (34., 16., 4.),
    ] {
        k.p(TAIL, E(x, y, r, r, 0., if r > 5.4 || r == 4.8 { 0 } else { 1 }));
    }
    k.curve(TAIL, 4, &[(32., 12.), (42., 12.), (48., 18.), (42., 19.), (35., 20.)]);
    k.p(TAIL, F(46., 17., 15., 3));
    for (x, foot, z) in [(24f32, 20f32, FAR), (36., 38., FAR), (18., 11., NEAR), (28., 25., NEAR), (38., 41., NEAR)] {
        k.limb(z, 1, &[(x, 63., 2.6), ((x + foot) / 2. + (foot - x) * 0.4, 66., 2.1), (foot, 73.6, 1.3)]);
    }
    k.limb(TORSO, 0, &[(18., 60., 8.), (30., 60., 10.), (42., 58., 10.)]);
    for x in [21f32, 28., 35.] {
        k.p(TORSO, M(x, 58., 1.1, 10., 8., 1));
    }
    // Pincers up, like somebody about to be photographed.
    k.limb(FAR, 0, &[(48., 60., 3.6), (61., 55., 3.2), (64., 46., 3.)]);
    k.limb(FRONT, 0, &[(44., 64., 4.), (56., 68.4, 3.6), (66., 65., 3.4)]);
    for (x, y, w, z) in [(65f32, 36f32, 1.3f32, FAR), (70., 57., 1.4, FRONT)] {
        let q = |a: f32, b: f32| (x + a * w, y + b * w);
        k.curve(z, 1, &[q(-4., 6.), q(-7., 0.), q(-4., -8.), q(-1., -1.), q(3.4, -8.), q(6., 0.), q(3., 6.)]);
    }
    k.now = k.body;
    at([46., 46., 12.5], [28., 50., 12.], [14., 58.], [34., 62., 14., 7.])
}

/// Two slices, one lever, and the whole of the morning to do them in.
fn toaster(k: &mut Kit) -> At {
    k.now = Stuff::Smooth;
    k.limb(TAIL, 0, &[(12., 63., 3.6), (6., 66., 1.4)]);
    for (x, z) in [(20f32, FAR), (48., FAR), (15., NEAR), (43., NEAR)] {
        k.limb(z, 0, &[(x, 62., 6.), (x, 69., 5.6)]);
        k.paw(z, 0, x + 1., 72., 6.4, true);
    }
    k.limb(NEAR, 0, &[(50., 60., 6.), (57., 56., 5.6), (61., 50., 5.4)]);
    // The toast, half-way up.
    k.now = Stuff::Wool;
    for (x, y, z) in [(38f32, 20f32, BEHIND), (22., 15., RIDGE)] {
        k.curve(
            z,
            1,
            &[
                (x - 10., y + 5.),
                (x - 9., y - 3.),
                (x, y - 5.),
                (x + 9., y - 3.),
                (x + 10., y + 5.),
                (x + 8., y + 9.),
                (x + 8., y + 24.),
                (x - 8., y + 24.),
                (x - 8., y + 9.),
            ],
        );
        k.mark(
            z,
            5,
            &[
                (x - 7., y + 4.),
                (x - 6., y - 1.),
                (x, y - 2.),
                (x + 6., y - 1.),
                (x + 7., y + 4.),
                (x + 5., y + 8.),
                (x + 5., y + 24.),
                (x - 5., y + 24.),
                (x - 5., y + 8.),
            ],
        );
    }
    // The shell.
    k.now = Stuff::Metal;
    k.curve(
        TORSO,
        3,
        &[
            (9., 62.),
            (9., 42.),
            (15., 32.),
            (30., 30.),
            (45., 32.),
            (52., 42.),
            (53., 62.),
            (40., 66.),
            (22., 66.),
        ],
    );
    k.now = Stuff::Smooth;
    k.mark(TORSO, 4, &[(16., 34.), (30., 32.4), (44., 34.), (43., 37.), (30., 35.6), (17., 37.)]);
    k.mark(TORSO, 1, &[(9., 57.), (30., 60.), (53., 57.), (53., 62.), (40., 66.), (22., 66.), (9., 62.)]);
    for (x, w) in [(20f32, 5f32), (31., 5.4), (42., 4.6)] {
        k.mark(
            TORSO,
            5,
            &[
                (x - w, 47.),
                (x - w * 0.5, 42.),
                (x + w * 0.5, 42.),
                (x + w, 47.),
                (x + w * 0.5, 52.),
                (x - w * 0.5, 52.),
            ],
        );
        k.mark(
            TORSO,
            3,
            &[
                (x - w + 1.4, 47.),
                (x - w * 0.4, 43.4),
                (x + w * 0.4, 43.4),
                (x + w - 1.4, 47.),
                (x + w * 0.4, 50.6),
                (x - w * 0.4, 50.6),
            ],
        );
    }
    k.p(ON, L(10., 44., 1., 10., 56., 1., 4));
    k.p(ON, E(8.4, 46., 3.4, 2.2, 0., 1));
    k.now = k.body;
    at([64., 43., 11.], [30., 34., 14.], [10., 60.], [32., 58., 16., 6.])
}

// ---------------------------------------------------------------- night, water, and what isn't there

/// A vulture that somebody else is holding up. Nobody has looked to see who.
fn puppet(k: &mut Kit) -> At {
    k.now = Stuff::Feather;
    for (u, v) in [(16f32, 74f32), (22., 77.), (28., 78.)] {
        k.blade(TAIL, 1, (32., 60.), (u, v), 4.);
    }
    k.now = Stuff::Smooth;
    for (x, z) in [(38f32, FAR), (46., NEAR)] {
        k.limb(z, 3, &[(x, 62., 2.2), (x + 1., 71., 1.8)]);
        for d in [-3f32, 1., 5.] {
            k.limb(z, 3, &[(x + 1., 71., 1.6), (x + 1. + d, 74., 1.1)]);
        }
    }
    k.now = Stuff::Feather;
    k.curve(
        TORSO,
        0,
        &[(42., 38.), (52., 43.), (55., 54.), (49., 65.), (38., 67.), (29., 60.), (28., 48.), (33., 40.)],
    );
    // Wings in two pieces, with a wooden peg at each joint, held up by the elbows.
    for (s, z) in [(1f32, FAR), (-1., NEAR)] {
        let x = |d: f32| 41. + s * d;
        for (u, v) in [(33f32, 58f32), (30., 63.), (25., 66.), (20., 66.)] {
            k.blade(z, 1, (x(22.), 42.), (x(u), v), 4.4);
        }
        k.limb(z, 0, &[(x(9.), 46., 6.), (x(17.), 40., 5.4), (x(25.), 38., 4.6), (x(29.), 47., 4.)]);
        k.now = Stuff::Smooth;
        k.p(z, E(x(25.), 38., 2.6, 2.6, 0., 5));
        k.p(z, M(x(25.), 38., 0.9, 0.9, 0., 4));
        k.now = Stuff::Feather;
    }
    // A bald pink neck out of a ruff.
    k.now = Stuff::Smooth;
    k.limb(NEAR, 3, &[(43., 42., 5.), (45., 35., 4.6), (45., 28., 5.)]);
    k.now = Stuff::Wool;
    for (x, y) in [(33f32, 41f32), (38., 43.4), (44., 44.2), (50., 42.6), (53., 39.6)] {
        k.p(NEAR, E(x, y, 4., 3.6, 0., 5));
    }
    k.now = k.body;
    at([45., 25., 11.], [32., 44., 9.], [30., 60.], [43., 54., 9., 9.])
}

/// Two crossed sticks over its head, and a thread to every part that matters.
fn strings(k: &mut Kit) {
    k.now = Stuff::Smooth;
    for (x, y) in [(16f32, 37f32), (66., 37.)] {
        k.p(BEHIND, L(41. + (x - 41.) * 0.7, 5., 0.35, x, y, 0.35, 5));
    }
    k.p(BEHIND, L(44., 4., 0.35, 44., 16., 0.35, 5));
    k.now = Stuff::Wool;
    k.limb(CROWN, 4, &[(20., 5.4, 1.9), (62., 3.4, 1.9)]);
    k.limb(CROWN, 4, &[(36., 1.6, 1.7), (47., 8., 1.7)]);
}

/// A long low crocodile that tells the time, as long as it doesn't move and it isn't raining.
fn sundial(k: &mut Kit) -> At {
    k.skull = false;
    k.now = Stuff::Scale;
    k.limb(TAIL, 0, &[(20., 60., 8.), (11., 62., 6.), (4., 58., 4.), (1., 50., 1.6)]);
    for (x, y, s) in [(13f32, 55f32, 3.8f32), (6., 53., 3.2)] {
        k.poly(TAIL, 1, &[(x - s, y + 2.), (x - s * 0.3, y - s), (x + s * 0.8, y + 1.)]);
    }
    for (x, z) in [(26f32, FAR), (52., FAR), (19., NEAR), (45., NEAR)] {
        k.limb(z, 0, &[(x, 61., 6.), (x - 2., 67., 4.6), (x, 71., 4.)]);
        k.paw(z, 0, x + 1.6, 72.4, 5., true);
    }
    k.limb(TORSO, 0, &[(18., 59., 9.), (32., 59., 10.4), (46., 58., 9.6)]);
    k.mark(MARK, 2, &[(12., 64.), (32., 66.), (54., 62.), (48., 70.), (32., 71.), (16., 69.)]);
    // The dial: a round stone, and what casts the shadow.
    k.now = Stuff::Rock;
    k.p(ON, E(29., 46.6, 19., 8., 0., 1));
    k.p(ON, E(29., 43.4, 19., 8., 0., 5));
    k.now = Stuff::Smooth;
    for i in 0..12 {
        let a = i as f32 * std::f32::consts::TAU / 12.;
        k.p(ON, M(29. + a.cos() * 15.6, 43.4 + a.sin() * 6., 1.2, 0.9, 0., 4));
    }
    k.mark(ON, 4, &[(28., 42.6), (43., 45.2), (41., 47.), (27., 44.6)]);
    k.now = Stuff::Metal;
    k.poly(NEAR, 3, &[(19., 43.), (31., 26.), (33., 44.)]);
    // The head, flat and patient.
    k.now = Stuff::Scale;
    k.limb(NEAR, 0, &[(49., 58., 8.4), (56., 56., 7.6)]);
    k.curve(
        HEAD,
        0,
        &[
            (48., 47.),
            (54., 43.5),
            (61., 46.),
            (69., 51.),
            (77., 51.),
            (79., 56.),
            (76., 60.),
            (62., 62.),
            (50., 63.),
        ],
    );
    k.curve(FAR, 2, &[(50., 60.), (62., 61.), (76., 59.6), (74., 64.), (62., 66.), (51., 66.)]);
    k.now = Stuff::Smooth;
    for x in [60f32, 65., 70., 74.6] {
        k.poly(HEAD, 5, &[(x - 1.2, 60.4), (x + 1.2, 60.2), (x, 63.4)]);
    }
    k.p(FACE, M(76.4, 53.4, 1.2, 0.9, 0., 4));
    k.now = k.body;
    at([55., 51., 11.], [32., 44., 12.], [4., 54.], [34., 62., 16., 8.])
}

/// It looks like water from a long way off, and like a gentleman from rather nearer.
fn mirage(k: &mut Kit) -> At {
    k.now = Stuff::Smooth;
    // The pool that it stands up out of.
    k.p(FAR, E(40., 70., 30., 5.4, 0., 0));
    k.p(TORSO, E(40., 68.6, 24., 4.4, 0., 0));
    k.p(TORSO, M(28., 68.6, 8., 0.9, 0., 5));
    k.p(TORSO, M(54., 70.6, 6., 0.8, 0., 5));
    k.curve(
        TORSO,
        0,
        &[
            (41., 36.),
            (50., 42.),
            (53., 53.),
            (57., 64.),
            (52., 69.),
            (28., 69.),
            (23., 64.),
            (28., 53.),
            (32., 42.),
        ],
    );
    // An evening cape, with the light coming through the hem.
    k.curve(
        RIDGE,
        1,
        &[(36., 38.), (24., 42.), (14., 56.), (9., 68.), (18., 65.), (24., 69.), (30., 66.), (36., 60.)],
    );
    k.curve(
        RIDGE,
        1,
        &[(46., 38.), (56., 42.), (66., 55.), (71., 67.), (63., 65.), (57., 69.), (51., 66.), (46., 60.)],
    );
    // One arm out to the side, with nothing at all up its sleeve.
    k.limb(NEAR, 0, &[(49., 48., 4.), (58., 48., 3.6), (65., 41., 3.4)]);
    k.p(NEAR, E(66.4, 38., 4., 4., 0., 5));
    k.limb(NEAR, 5, &[(67., 36., 1.6), (71., 32., 1.1)]);
    k.limb(NEAR, 5, &[(65., 36., 1.6), (65., 30., 1.1)]);
    k.limb(FRONT, 0, &[(33., 49., 4.), (31., 56., 3.6), (38., 58., 3.2)]);
    k.p(FRONT, E(41., 58., 3.8, 3.6, 0., 5));
    k.poly(FRONT, 3, &[(34., 43.6), (41., 47.), (34., 50.4)]);
    k.poly(FRONT, 3, &[(41., 47.), (48., 43.6), (48., 50.4)]);
    k.p(FRONT, E(41., 47., 1.9, 1.9, 0., 5));
    k.now = k.body;
    at([42., 31., 13.], [30., 42., 9.], [16., 64.], [41., 54., 9., 9.])
}

/// A tall hat, and out of it, not a rabbit but an island with a palm.
fn palm_hat(k: &mut Kit, at: &Spots) {
    let r = at.at.hr;
    let up = |points: &[(f32, f32)]| at.all_on_head(points);
    k.now = Stuff::Smooth;
    k.curve(CROWN, 4, &up(&[(-0.7, -0.62), (-0.82, -1.7), (0.1, -1.84), (0.98, -1.66), (0.84, -0.6)]));
    k.p(CROWN, M(at.on_head(0.06, -0.86).0, at.on_head(0.06, -0.86).1, r * 0.9, r * 0.16, 0., 3));
    let brim = at.on_head(0.06, -0.66);
    k.p(CROWN, E(brim.0, brim.1, r * 1.24, r * 0.22, 0., 4));
    let sand = at.on_head(0.08, -1.72);
    k.p(CROWN, E(sand.0, sand.1, r * 0.78, r * 0.2, 0., 5));
    // The palm.
    let (a, b, top) = (at.on_head(0.1, -1.74), at.on_head(0.24, -2.1), at.on_head(0.16, -2.44));
    k.limb(CROWN, 3, &[(a.0, a.1, r * 0.11), (b.0, b.1, r * 0.1), (top.0, top.1, r * 0.08)]);
    k.now = Stuff::Leaf;
    for (x, y) in [(-0.86f32, -2.2f32), (-0.5, -2.82), (0.76, -2.86), (1.2, -2.26)] {
        k.blade(FRONT, 1, top, at.on_head(x, y), r * 0.17);
    }
}

/// So round that the feet hardly come into it.
fn chinchilla(k: &mut Kit) -> At {
    k.now = Stuff::Wool;
    k.limb(TAIL, 0, &[(20., 62., 5.), (11., 58., 5.6), (7., 49., 5.6), (11., 41., 4.4)]);
    k.p(TAIL, E(12., 39., 5.4, 5.4, 0., 5));
    k.p(TORSO, E(39., 57., 19., 15.6, 0., 0));
    k.p(MARK, M(45., 61., 11., 11., 0., 2));
    k.now = Stuff::Smooth;
    k.paw(NEAR, 3, 34., 72.4, 5.6, false);
    k.paw(NEAR, 3, 50., 72.4, 5.6, false);
    for (x, y) in [(40f32, 60f32), (50., 59.6)] {
        k.p(FRONT, E(x, y, 3., 3.4, 0., 0));
    }
    k.now = k.body;
    at([44., 41., 14.5], [30., 46., 9.], [18., 62.], [44., 60., 11., 10.])
}

/// Round and thin, like two saucers on a shelf.
fn dish_ears(k: &mut Kit, at: &Spots) {
    let r = at.at.hr;
    for (side, z) in [(1f32, BEHIND), (-1., CROWN)] {
        let q = at.paired(side, 0.96, -0.98);
        k.now = Stuff::Fur;
        k.p(z, E(q.0, q.1, r * 0.62, r * 0.7, side * 20., 0));
        k.now = Stuff::Smooth;
        k.p(z, M(q.0 + side * r * 0.04, q.1 + r * 0.06, r * 0.42, r * 0.5, side * 20., 3));
    }
}

/// It breathes out, and it hangs there. Frost on the back, and a few points of ice along the cheeks.
fn icicles(k: &mut Kit) {
    k.now = Stuff::Rock;
    for (x, y, u, v) in [(26f32, 47f32, 17f32, 33f32), (32., 43., 26., 27.), (22., 52., 11., 46.)] {
        k.blade(RIDGE, 5, (x, y), (u, v), 3.4);
    }
    k.now = Stuff::Smooth;
    // One perfect snowflake, held in both hands.
    for i in 0..3 {
        let a = i as f32 * std::f32::consts::PI / 3. + 0.5;
        k.p(FRONT, M(45., 62.6, 6.6, 0.8, a.to_degrees(), 1));
        for s in [-4.4f32, 4.4] {
            k.p(FRONT, M(45. + a.cos() * s, 62.6 + a.sin() * s, 1.5, 1.5, 0., 1));
        }
    }
}
