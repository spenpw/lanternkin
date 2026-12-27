//! The kin of Solmark's cold coast: their body plans, and the hats, ice and rigging that go with them.
//!
//! These work just like `plans` and `extras`; they have a file of their own so that each land can be read by itself.
use super::plans::{at, hulk, prowl};
use super::*;

/// The plans of this coast, by name. None for any other.
pub(super) fn plan(k: &mut Kit, name: &str) -> Option<At> {
    Some(match name {
        "smidge" => smidge(k),
        "gull" => gull(k),
        "floe" => floe(k),
        "berg" => berg(k),
        "splint" => splint(k),
        "barque" => barque(k),
        "limpet" => limpet(k),
        "hornet" => hornet(k),
        "narwhal" => narwhal(k),
        "tenant" => tenant(k),
        "capelin" => capelin(k),
        _ => return None,
    })
}

pub(super) fn features(k: &mut Kit, at: &Spots, name: &str) -> bool {
    match name {
        "chip" => chip(k, at),
        "gallant" => gallant(k, at),
        "bicorne" => bicorne(k, at),
        "epaulette" => epaulette(k),
        "mast" => mast(k),
        "sulk" => sulk(k),
        "nightcap" => nightcap(k, at),
        _ => return false,
    }
    true
}

/// A webbed foot on a short leg.
fn webbed_foot(k: &mut Kit, z: u8, x: f32, top: f32) {
    k.limb(z, 3, &[(x, top, 2.2), (x, 72., 1.6)]);
    k.curve(z, 3, &[(x - 2.5, 73.), (x + 1., 70.8), (x + 8., 73.6), (x + 7., 75.2), (x - 3., 75.2)]);
}

/// A gull chick: a ball of down with a beak.
fn smidge(k: &mut Kit) -> At {
    k.skull = false;
    for (x, z) in [(35f32, FAR), (47., NEAR)] {
        webbed_foot(k, z, x, 66.);
    }
    k.now = Stuff::Feather;
    for (u, v) in [(6f32, 50f32), (7., 57.)] {
        k.blade(TAIL, 4, (24., 56.), (u, v), 3.6);
    }
    k.now = Stuff::Fur;
    let down = [
        (42., 19.),
        (56., 23.),
        (64., 36.),
        (64., 52.),
        (56., 65.),
        (42., 70.),
        (27., 67.),
        (17., 56.),
        (18., 40.),
        (28., 25.),
    ];
    k.curve(TORSO, 0, &down);
    for (x, y, w) in [(27f32, 33f32, 2.6f32), (34., 25., 2.2), (24., 42., 2.), (44., 22.5, 1.8)] {
        k.p(MARK, M(x, y, w, w * 0.7, -20., 1));
    }
    k.now = Stuff::Feather;
    k.blade(ON, 4, (28., 54.), (9., 63.), 3.4);
    k.curve(
        ON,
        1,
        &[(35., 46.), (38., 54.), (33., 61.), (22., 63.), (12., 64.), (19., 57.), (21., 49.), (27., 45.)],
    );
    k.now = k.body;
    at([47., 39., 14.5], [30., 30., 9.], [20., 58.], [42., 58., 13., 8.])
}

/// A grown gull, bolt upright. An admiral carries more chest.
fn gull(k: &mut Kit) -> At {
    let chest = if k.has("epaulette") { 5. } else { 0. };
    for (x, z) in [(37f32, FAR), (47., NEAR)] {
        webbed_foot(k, z, x, 60.);
    }
    for (u, v) in [(9f32, 61f32), (10., 67.)] {
        k.blade(TAIL, 0, (28., 56.), (u, v), 4.2);
    }
    let trunk = [
        (52., 31.),
        (60. + chest, 38.),
        (63. + chest, 49.),
        (57. + chest * 0.6, 60.),
        (44., 66.),
        (29., 64.),
        (21., 57.),
        (28., 46.),
        (40., 35.),
    ];
    k.curve(TORSO, 0, &trunk);
    k.limb(TORSO, 0, &[(48., 42., 10.), (49.5, 32., 8.4), (50., 24., 8.)]);
    // The long dark flight feathers cross behind the tail, each with a white tip.
    for (u, v) in [(1f32, 65f32), (4., 71.), (11., 73.)] {
        k.blade(ON, 4, (31., 52.), (u, v), 3.8);
        k.p(ON, M(u + 2.5, v - 1.2, 1.6, 1.4, 0., 5));
    }
    let sleeve = [
        (47., 39.),
        (50., 47.),
        (45., 57.),
        (34., 62.),
        (21., 65.),
        (14., 66.),
        (21., 58.),
        (27., 47.),
        (37., 39.),
    ];
    k.curve(ON, 1, &sleeve);
    for (x, y) in [(28f32, 58f32), (36., 54.5)] {
        k.limb(ON, 4, &[(x - 6., y + 2., 0.4), (x, y + 1.5, 0.5), (x + 6., y - 2.5, 0.4)]);
    }
    at([50., 22., 11.5], [30., 40., 10.], [17., 60.], [50., 52., 11., 10.])
}

/// A chip, not its own.
fn chip(k: &mut Kit, at: &Spots) {
    let (a, b) = (at.on_head(1.62, -0.42), at.on_head(1.06, 1.0));
    k.poly(
        FRONT,
        5,
        &[(a.0 - 1.7, a.1 - 0.5), (a.0 + 1.7, a.1 + 0.7), (b.0 + 1.7, b.1 + 0.7), (b.0 - 1.7, b.1 - 0.5)],
    );
    k.p(FRONT, L(a.0 - 1., a.1 + 1.6, 0.6, b.0 - 0.6, b.1 - 1.6, 0.6, 3));
}

/// A wide hat worn at an angle, with a feather.
fn gallant(k: &mut Kit, at: &Spots) {
    let r = at.at.hr;
    let up =
        |points: &[(f32, f32)]| at.all_on_head(&points.iter().map(|p| (p.0 - 0.06, p.1 - 0.24)).collect::<Vec<_>>());
    k.now = Stuff::Feather;
    k.blade(CROWN, 3, at.on_head(-0.3, -1.3), at.on_head(-2.3, -1.7), r * 0.3);
    k.blade(CROWN, 5, at.on_head(-0.3, -1.35), at.on_head(-2.0, -2.2), r * 0.24);
    k.now = Stuff::Smooth;
    k.curve(
        FRONT,
        1,
        &up(&[(-0.72, -0.75), (-0.62, -1.5), (-0.1, -1.68), (0.42, -1.44), (0.62, -0.7), (0., -0.5)]),
    );
    let band: Vec<_> = up(&[(-0.68, -0.88), (0., -0.76), (0.62, -0.9)]).iter().map(|p| (p.0, p.1, r * 0.1)).collect();
    k.limb(FRONT, 3, &band);
    let brim = [
        (-1.5, -0.86),
        (-0.8, -0.8),
        (0., -0.66),
        (0.8, -0.76),
        (1.42, -1.1),
        (1.0, -0.54),
        (0., -0.4),
        (-1.0, -0.52),
    ];
    k.curve(FRONT, 1, &up(&brim));
}

/// An admiral's hat, worn sideways on, with a gold edge and a lamp for a cockade.
fn bicorne(k: &mut Kit, at: &Spots) {
    let r = at.at.hr;
    let hat = [
        (-1.62, -0.5),
        (-1.1, -1.05),
        (-0.55, -1.62),
        (0.05, -1.86),
        (0.62, -1.58),
        (1.12, -1.02),
        (1.6, -0.5),
        (0.8, -0.62),
        (0., -0.66),
        (-0.8, -0.62),
    ];
    k.curve(FRONT, 1, &at.all_on_head(&hat));
    let edge = [
        (-1.42, -0.62),
        (-0.98, -1.05),
        (-0.5, -1.5),
        (0.05, -1.7),
        (0.56, -1.46),
        (1.0, -1.02),
        (1.42, -0.62),
    ];
    let gold: Vec<_> = at.all_on_head(&edge).iter().map(|p| (p.0, p.1, r * 0.055)).collect();
    k.limb(FRONT, 3, &gold);
    let q = at.on_head(0.05, -1.12);
    k.p(FRONT, E(q.0, q.1, r * 0.27, r * 0.27, 0., 5));
    k.p(FRONT, E(q.0, q.1, r * 0.15, r * 0.15, 0., 3));
}

/// Gold on the shoulder, a sash and a medal for something it has forgotten.
fn epaulette(k: &mut Kit) {
    k.mark(MARK, 1, &[(50., 36.), (57., 36.), (69., 52.), (66., 60.), (60., 50.)]);
    for i in 0..5 {
        let x = 32.5 + i as f32 * 3.6;
        k.limb(NEAR, 3, &[(x, 43., 1.3), (x - 0.8, 48.5 - (i as f32 - 2.).abs() * 0.5, 1.)]);
    }
    k.p(NEAR, E(40., 41.6, 9.4, 3.4, -4., 3));
    k.p(NEAR, E(58.6, 50., 3., 3., 0., 3));
    k.p(NEAR, M(58.6, 50., 1.2, 1.2, 0., 5));
}

/// A mammoth calf that grew up inside a block of ice, and looks out of it.
fn floe(k: &mut Kit) -> At {
    k.skull = false;
    k.now = Stuff::Wool;
    for (x, z) in [(23f32, FAR), (56., FAR), (31., NEAR), (48., NEAR)] {
        k.limb(z, 1, &[(x, 66., 5.), (x, 72., 4.6)]);
        for d in [-2f32, 1.] {
            k.p(z, M(x + d, 74., 1., 1., 0., 5));
        }
    }
    k.now = Stuff::Metal;
    k.slab(TORSO, 0, 3., &[(13., 67.), (9., 42.), (18., 22.), (42., 15.), (65., 23.), (70., 45.), (66., 67.)]);
    k.poly(MARK, 2, &[(13., 42.), (20., 25.), (27., 23.), (21., 44.), (18., 62.)]);
    k.poly(MARK, 4, &[(62., 26.), (68., 45.), (64., 64.), (59., 46.)]);
    k.now = Stuff::Smooth;
    let snow = [
        (15., 28.),
        (22., 17.),
        (42., 10.),
        (62., 17.),
        (69., 29.),
        (64., 27.),
        (60., 32.),
        (55., 25.),
        (45., 23.),
        (36., 27.),
        (30., 24.),
        (24., 31.),
        (19., 27.),
    ];
    k.curve(CROWN, 5, &snow);
    // The face, woolly and warm, in the hole it breathed for itself.
    k.p(NEAR, E(42., 47., 19.5, 18., 0., 4));
    k.now = Stuff::Wool;
    for s in [-1f32, 1.] {
        k.p(HEAD, E(42. + s * 17., 48., 5., 7., s * -16., 1));
    }
    k.curve(
        HEAD,
        1,
        &[(42., 31.), (54., 36.), (58., 48.), (53., 59.), (42., 63.), (31., 59.), (26., 48.), (30., 36.)],
    );
    for (x, y) in [(36f32, 27f32), (42., 25.5), (48., 27.5)] {
        k.blade(FACE, 1, (42., 38.), (x, y), 3.4);
    }
    k.limb(FACE, 1, &[(42., 53., 4.4), (42.5, 60., 3.8), (45., 66., 3.2), (51., 67.5, 2.7), (54., 63., 2.3)]);
    for y in [57.5f32, 61.] {
        k.p(FACE, M(42.6, y, 3., 0.4, 0., 4));
    }
    at([42., 47., 14.], [40., 18., 14.], [12., 60.], [42., 58., 15., 9.])
}

/// Grown: the ice has become a berg, and the coat hangs to the ground.
fn berg(k: &mut Kit) -> At {
    let mut a = hulk(k);
    k.now = Stuff::Metal;
    k.slab(RIDGE, 1, 1.6, &[(5., 36.), (9., 20.), (18., 13.), (25., 26.), (27., 42.)]);
    k.slab(RIDGE, 1, 1.6, &[(15., 38.), (20., 10.), (30., 0.), (40., 9.), (47., 36.)]);
    k.slab(ON, 1, 1.6, &[(8., 41.), (13., 28.), (24., 22.), (38., 25.), (48., 37.), (36., 43.), (20., 45.)]);
    k.poly(RIDGE, 2, &[(21., 12.), (29.5, 2.), (31., 14.), (25., 24.)]);
    k.now = Stuff::Smooth;
    k.curve(
        RIDGE,
        5,
        &[
            (18.5, 15.),
            (23., 4.),
            (30., -1.5),
            (38., 5.),
            (42., 15.),
            (37., 12.),
            (33., 17.),
            (29., 11.),
            (24., 17.),
        ],
    );
    k.curve(RIDGE, 5, &[(6., 27.), (9., 18.), (18., 11.), (20., 20.), (15., 18.), (12., 25.)]);
    // The skirt of the coat, in locks, the far row in shade.
    k.now = Stuff::Fur;
    for (i, x) in [12f32, 20., 28., 36., 44., 52.].into_iter().enumerate() {
        k.blade(NEAR, if i % 2 == 0 { 0 } else { 4 }, (x + 2., 50.), (x - 1., 69. - (i % 3) as f32 * 1.5), 5.4);
    }
    k.limb(NEAR, 0, &[(16., 49., 6.), (32., 50., 8.), (50., 49., 7.)]);
    k.now = k.body;
    a.hx = 59.;
    a.hy = 36.;
    a.hr = 14.;
    let r = a.hr;
    let face = move |x: f32, y: f32| (a.hx + x * r, a.hy + y * r);
    // Small ears, for the cold; a domed crown; and the trunk between two sweeping tusks.
    k.now = Stuff::Fur;
    let (e, f) = (face(-0.95, 0.1), face(1.02, 0.));
    k.p(CROWN, E(e.0, e.1, r * 0.36, r * 0.52, 18., 0));
    k.p(CROWN, E(f.0, f.1, r * 0.22, r * 0.4, -14., 4));
    // A mop of hair falls over the brow, in the middle of the face.
    for (x, y) in [(-0.62f32, -0.52f32), (0.98, -0.5), (-0.24, -0.4), (0.62, -0.4), (0.2, -0.34)] {
        k.blade(FACE, 0, face(0.16, -1.32), face(x, y), r * 0.24);
    }
    k.now = k.body;
    // Both tusks start beside the trunk; the far one is a little shorter.
    for (s, long) in [(1f32, 0.8f32), (-1., 1.)] {
        let j = |x: f32, y: f32, w: f32| {
            let q = face(0.22 + s * (0.34 + x * long), 0.5 + y * long);
            (q.0, q.1, r * w)
        };
        k.limb(
            FRONT,
            5,
            &[j(0., 0., 0.15), j(0.16, 0.62, 0.17), j(0.52, 1.02, 0.14), j(0.94, 0.9, 0.1), j(1.06, 0.5, 0.04)],
        );
    }
    a
}

/// The lines along a piece of wood.
fn grain(k: &mut Kit, z: u8, lines: &[(f32, f32, f32, f32)]) {
    for &(x, y, u, v) in lines {
        k.limb(z, 4, &[(x, y, 0.3), ((x + u) / 2., (y + v) / 2. - 0.8, 0.5), (u, v, 0.3)]);
    }
}

/// A terrier pup knocked together from whatever came in on the tide.
fn splint(k: &mut Kit) -> At {
    k.skull = false;
    for x in [23f32, 49.] {
        k.slab(FAR, 0, 1.4, &[(x - 3.6, 56.), (x + 3.6, 56.), (x + 3.4, 73.4), (x - 3.4, 73.4)]);
    }
    k.limb(TAIL, 0, &[(18., 50., 3.), (10., 42., 2.4), (9., 31., 1.8)]);
    k.limb(TAIL, 0, &[(10., 40., 1.6), (4., 35., 1.1)]);
    k.p(TAIL, E(9., 29., 3., 3., 0., 3));
    k.slab(TORSO, 0, 3., &[(11., 46.), (17., 40.), (50., 41.), (55., 50.), (51., 63.), (16., 63.), (11., 57.)]);
    grain(k, MARK, &[(15., 46., 34., 46.), (22., 51., 44., 51.), (14., 57., 30., 58.), (36., 58., 48., 57.)]);
    k.p(MARK, M(27., 54.5, 2.2, 1.6, 0., 4));
    for x in [16f32, 42.] {
        k.slab(NEAR, 0, 1.4, &[(x - 4., 56.), (x + 4., 56.), (x + 3.8, 74.6), (x - 3.6, 74.6)]);
        grain(k, NEAR, &[(x - 1., 60., x - 1., 71.)]);
        k.p(NEAR, L(x - 3.6, 71., 0.4, x + 3.6, 71., 0.4, 4));
    }
    // A rope for a collar.
    k.limb(NEAR, 5, &[(38., 40., 2.2), (38.5, 48., 2.4), (43., 54.5, 2.4), (51., 56., 2.2)]);
    for (x, y) in [(38f32, 44f32), (39.6, 50.), (43.4, 54.6), (48.6, 56.)] {
        k.p(NEAR, L(x - 0.8, y - 1.6, 0.35, x + 0.8, y + 1.6, 0.35, 4));
    }
    let r = 14.;
    let face = |x: f32, y: f32| (52. + x * r, 32. + y * r);
    // Ears: one stands, one has snapped and hangs.
    k.slab(
        CROWN,
        4,
        0.8,
        &[face(-0.86, -0.5), face(-0.98, -1.55), face(-0.62, -1.4), face(-0.4, -1.6), face(-0.2, -0.7)],
    );
    k.slab(CROWN, 4, 0.8, &[face(0.42, -0.7), face(0.62, -1.4), face(1.0, -1.2), face(0.98, -0.6)]);
    k.slab(FRONT, 0, 0.8, &[face(0.6, -1.42), face(1.02, -1.3), face(1.36, -0.72), face(1.05, -0.62)]);
    let skull = [
        face(-1.02, -0.62),
        face(-0.5, -0.95),
        face(0.75, -0.92),
        face(1.06, -0.4),
        face(1.0, 0.7),
        face(0.1, 0.92),
        face(-0.9, 0.72),
    ];
    k.slab(HEAD, 0, 3., &skull);
    let lines = [((-0.8, -0.5), (-0.1, -0.62)), ((-0.9, 0.36), (-0.66, 0.42)), ((0.5, -0.66), (0.85, -0.56))];
    for (a, b) in lines {
        let (p, q) = (face(a.0, a.1), face(b.0, b.1));
        grain(k, HEAD, &[(p.0, p.1, q.0, q.1)]);
    }
    // The moustache every terrier has, of weed.
    k.now = Stuff::Leaf;
    for (x, y) in [(-0.42f32, 0.86f32), (-0.18, 1.12), (0.22, 1.24), (0.62, 1.12), (0.86, 0.86)] {
        k.blade(FACE, 1, face(0.22, 0.3), face(x, y), 2.6);
    }
    for (x, u) in [(-0.3f32, -0.66f32), (0.66, 0.92)] {
        k.blade(FACE, 1, face(x, -0.44), face(u, -0.62), 1.7);
    }
    k.now = Stuff::Smooth;
    k.curve(
        EYES,
        4,
        &[
            face(0.04, 0.2),
            face(0.22, 0.14),
            face(0.4, 0.2),
            face(0.34, 0.36),
            face(0.22, 0.42),
            face(0.1, 0.36),
        ],
    );
    k.now = k.body;
    at([52., 32., r], [30., 40., 12.], [12., 48.], [33., 53., 19., 11.])
}

/// The grown hound: long timbers, and splinters where a coat would stand on end.
fn barque(k: &mut Kit) -> At {
    let mut a = prowl(k);
    for (x, y, u, v) in [(12f32, 40f32, 3f32, 33f32), (11., 45., 0., 44.), (14., 50., 4., 54.)] {
        k.blade(TAIL, 0, (x + 6., y), (u, v), 3.2);
    }
    grain(k, MARK, &[(14., 43., 32., 41.), (18., 48., 40., 47.), (26., 53., 44., 51.), (44., 37., 54., 31.)]);
    k.p(MARK, M(33., 47.5, 2.6, 1.8, 0., 4));
    grain(k, NEAR, &[(17., 46., 20., 57.), (42., 42., 42., 56.), (46., 42., 45., 54.)]);
    for (x, y, u, v) in [(48f32, 36f32, 38f32, 27f32), (50., 40., 41., 36.), (47., 46., 39., 45.)] {
        k.blade(ON, 1, (x + 3., y), (u, v), 3.4);
    }
    a.hy = 29.;
    let r = a.hr;
    let face = move |x: f32, y: f32| (a.hx + x * r, a.hy + y * r);
    for (d, z, c) in [(0.36f32, RIDGE, 4), (0., CROWN, 0)] {
        k.slab(
            z,
            c,
            0.8,
            &[
                face(-0.62 + d, -0.5),
                face(-0.82 + d, -1.75),
                face(-0.42 + d, -1.45),
                face(-0.2 + d, -1.7),
                face(0.12 + d, -0.75),
            ],
        );
    }
    a
}

/// A mast on its back, with a sail that has seen weather and a light at the top.
fn mast(k: &mut Kit) {
    k.limb(BEHIND, 4, &[(27., 46., 1.9), (26., 24., 1.6), (25., 3., 1.3)]);
    k.now = Stuff::Smooth;
    let sail = [
        (25., 6.),
        (36., 9.),
        (43., 19.),
        (45., 32.),
        (38., 30.),
        (33., 34.),
        (26., 31.),
        (18., 35.),
        (13., 31.),
        (6., 33.),
        (9., 20.),
        (15., 10.),
    ];
    k.curve(BEHIND, 5, &sail);
    k.limb(BEHIND, 1, &[(8., 22., 0.8), (25., 19., 1.), (43., 21., 0.8)]);
    k.limb(BEHIND, 1, &[(7., 27., 0.8), (25., 24.5, 1.), (44., 26.5, 0.8)]);
    k.limb(BEHIND, 4, &[(12., 8.6, 1.1), (25., 6.4, 1.3), (38., 7.4, 1.1)]);
    k.p(BEHIND, E(25., 1.5, 3.2, 3.4, 0., 3));
}

/// A limpet, and the temper that goes with being knocked.
fn limpet(k: &mut Kit) -> At {
    k.skull = false;
    k.curve(
        TORSO,
        1,
        &[(14., 58.), (24., 46.), (56., 46.), (67., 58.), (70., 70.), (60., 75.), (21., 75.), (11., 70.)],
    );
    for x in [20f32, 30., 41., 52., 62.] {
        k.p(MARK, M(x, 75., 4.4, 2.2, 0., 2));
    }
    k.now = Stuff::Rock;
    let shell = [
        (36., 9.),
        (43., 10.),
        (53., 24.),
        (65., 41.),
        (77., 58.),
        (66., 57.),
        (54., 51.),
        (41., 49.),
        (28., 51.),
        (16., 57.),
        (4., 59.),
        (15., 40.),
        (26., 23.),
    ];
    k.curve(CROWN, 0, &shell);
    k.now = Stuff::Smooth;
    for (x, y) in [(13f32, 53f32), (24., 49.5), (35., 47.5), (47., 47.5), (58., 49.5), (69., 53.)] {
        k.limb(CROWN, 4, &[(39.5, 14., 0.4), ((39.5 + x) / 2., (14. + y) / 2. - 1., 0.6), (x, y, 0.7)]);
    }
    k.mark(CROWN, 2, &[(33., 16.), (40., 10.), (46., 16.), (50., 23.), (40., 20.), (29., 23.)]);
    k.mark(
        CROWN,
        2,
        &[(16., 42.), (28., 36.), (40., 34.), (53., 36.), (64., 42.), (54., 41.), (40., 39.), (27., 41.)],
    );
    // A mouth that turns down at both ends.
    k.now = Stuff::Smooth;
    k.limb(EYES, 4, &[(37.4, 67., 0.5), (39.4, 65.4, 0.65), (42.6, 65.4, 0.65), (44.6, 67., 0.5)]);
    k.now = k.body;
    at([41., 61., 12.5], [40., 14., 10.], [14., 66.], [41., 68., 14., 5.])
}

/// Cheeks puffed out, and two small friends who agree with every word.
fn sulk(k: &mut Kit) {
    for (x, y, w) in [(20f32, 38f32, 6.6f32), (57., 30., 5.6)] {
        k.now = Stuff::Rock;
        k.slab(
            FRONT,
            1,
            1.4,
            &[(x - w, y + w * 0.7), (x - w * 0.3, y - w * 0.8), (x + w * 0.3, y - w * 0.8), (x + w, y + w * 0.7)],
        );
        k.now = Stuff::Smooth;
        k.p(FRONT, M(x, y - w * 0.62, w * 0.34, w * 0.3, 0., 3));
        for d in [-0.42f32, 0., 0.42] {
            k.p(FRONT, L(x + d * w * 0.4, y - w * 0.2, 0.35, x + d * w, y + w * 0.6, 0.35, 4));
        }
    }
    k.p(FRONT, E(39.6, 10., 4.6, 3.2, 0., 3));
    for (x, w) in [(24f32, 5f32), (58., 5.)] {
        k.p(FACE, M(x, 66., w, w * 0.7, 0., 7));
    }
}

/// A hornet with a harbour's foghorn where the sting should be.
fn hornet(k: &mut Kit) -> At {
    k.now = Stuff::Leaf;
    k.blade(BEHIND, 5, (45., 40.), (22., 2.), 7.);
    k.blade(BEHIND, 5, (47., 38.), (43., -1.), 6.4);
    k.now = Stuff::Smooth;
    for (x, u, v) in [(38f32, 31f32, 69f32), (46., 43., 73.), (53., 56., 70.)] {
        k.limb(FAR, 4, &[(x, 50., 1.7), (x + 4., 59., 1.3), (u, v, 0.8)]);
    }
    // The horn: narrow at the waist, wide at the mouth, with fog coming out of it.
    k.now = Stuff::Wool;
    for (x, y, w) in [(4f32, 63f32, 4.6f32), (10., 70., 5.6), (19., 72., 4.2)] {
        k.p(BEHIND, E(x, y, w, w * 0.8, 0., 5));
    }
    k.now = Stuff::Metal;
    k.limb(TORSO, 1, &[(40., 46., 3.6), (33., 47., 4.8), (26., 50., 5.6), (20., 54.5, 7.)]);
    k.p(ON, E(16.6, 58., 6., 14.5, -40., 1));
    k.p(ON, M(15., 59.6, 4., 11.8, -40., 4));
    k.p(ON, M(14.4, 60.2, 2., 6.6, -40., 3));
    for (x, y, h) in [(34f32, 47f32, 5.4f32), (27.6, 49.6, 6.4)] {
        k.p(MARK, L(x - h * 0.42, y - h, 1.3, x + h * 0.45, y + h, 1.3, 0));
    }
    k.now = Stuff::Fur;
    k.p(NEAR, E(47., 44., 10., 9.4, 0., 0));
    k.p(NEAR, M(42.5, 44., 2.2, 9.4, 14., 1));
    for i in 0..5 {
        let t = i as f32 / 4.;
        k.p(NEAR, E(50. + (t * 3.1).sin() * 3.6, 37. + t * 15., 4.4, 4., 0., 5));
    }
    k.now = k.body;
    at([60., 36., 13.], [44., 36., 8.], [18., 56.], [47., 45., 8., 8.])
}

/// A narwhal calf whose tusk has six holes and a very clear top note.
fn narwhal(k: &mut Kit) -> At {
    k.skull = false;
    for (u, v, w) in [(-1f32, 14f32, 5.4f32), (22., 10., 5.)] {
        k.blade(TAIL, 1, (10., 26.), (u, v), w);
    }
    k.blade(FAR, 1, (55., 60.), (68., 74.), 4.8);
    k.limb(
        TORSO,
        0,
        &[(10., 24., 2.6), (11., 36., 5.), (18., 49., 10.), (32., 55., 15.), (47., 53., 17.), (55., 49., 16.)],
    );
    k.mark(
        MARK,
        2,
        &[(14., 56.), (28., 62.), (46., 62.), (70., 57.), (60., 67.), (48., 76.), (34., 76.), (16., 68.)],
    );
    for (x, y, w) in [
        (20f32, 46f32, 2.2f32),
        (28., 44., 1.7),
        (26., 51., 1.5),
        (36., 41.5, 2.2),
        (15., 40., 1.4),
        (44., 37.5, 1.6),
    ] {
        k.p(MARK, M(x, y, w, w * 0.7, -20., 1));
    }
    k.blade(NEAR, 1, (36., 60.), (21., 74.), 6.);
    k.now = Stuff::Metal;
    k.limb(CROWN, 3, &[(61., 38., 3.4), (69., 21., 2.7), (77., 3., 1.7)]);
    k.now = Stuff::Smooth;
    k.p(CROWN, L(59.5, 34.4, 0.9, 66., 37.4, 0.9, 4));
    for i in 0..4 {
        let t = 0.24 + i as f32 * 0.19;
        k.p(CROWN, M(62. + 14.6 * t, 36. - 32. * t, 1.1, 1.3, 24., 4));
    }
    k.now = k.body;
    at([54., 49., 15.5], [36., 38., 11.], [10., 30.], [42., 60., 16., 8.])
}

/// A crab that rents a ship's lantern, with the key to prove it.
fn tenant(k: &mut Kit) -> At {
    k.skull = false;
    for (x, d) in [(28f32, -14f32), (32., -7.), (49., 7.), (53., 14.)] {
        k.limb(FAR, 0, &[(x, 62., 3.), (x + d, 62., 2.4), (x + d * 1.4, 74., 1.2)]);
    }
    k.now = Stuff::Metal;
    k.limb(BEHIND, 4, &[(29., 13., 1.4), (31., 3., 1.4), (40., -1., 1.5), (49., 3., 1.4), (51., 13., 1.4)]);
    k.slab(TORSO, 1, 1.6, &[(18., 60.), (21., 50.), (59., 50.), (62., 60.), (56., 66.), (24., 66.)]);
    k.now = Stuff::Smooth;
    k.slab(TORSO, 3, 3., &[(22., 51.), (20., 36.), (25., 21.), (55., 21.), (60., 36.), (58., 51.)]);
    k.p(MARK, M(40., 38., 13., 11., 0., 5));
    k.p(MARK, F(40., 48., 19., 3));
    k.now = Stuff::Metal;
    for (x, u) in [(24.5f32, 21.5f32), (55.5, 58.5)] {
        k.limb(ON, 1, &[(x, 20., 1.6), (u - (40. - u).signum(), 36., 1.6), (u, 51., 1.6)]);
    }
    k.slab(ON, 1, 1.4, &[(18., 22.), (27., 12.), (53., 12.), (62., 22.)]);
    k.slab(ON, 1, 1.4, &[(31., 13.), (34., 7.), (46., 7.), (49., 13.)]);
    k.limb(ON, 4, &[(20., 22., 0.8), (60., 22., 0.8)]);
    // The tenant itself, leaning out below.
    k.now = Stuff::Smooth;
    k.curve(
        HEAD,
        0,
        &[
            (40., 45.),
            (52., 47.),
            (59., 56.),
            (56., 66.),
            (46., 71.),
            (34., 71.),
            (24., 66.),
            (21., 56.),
            (28., 47.),
        ],
    );
    k.mark(HEAD, 2, &[(26., 65.), (40., 67.), (54., 65.), (50., 74.), (30., 74.)]);
    for (s, z) in [(-1f32, NEAR), (1., NEAR)] {
        let q = |x: f32| 40. + s * x;
        k.limb(z, 0, &[(q(17.), 62., 3.6), (q(26.), 60., 3.2), (q(29.), 53., 3.2)]);
        k.limb(z, 0, &[(q(29.), 51., 4.6), (q(33.), 44., 4.8), (q(31.), 37., 1.6)]);
        k.limb(z, 0, &[(q(27.), 48., 3.), (q(24.), 42., 2.4), (q(25.), 37., 1.)]);
    }
    k.now = Stuff::Metal;
    k.p(FRONT, E(68., 34., 4.2, 4., 0., 3));
    k.p(FRONT, M(68., 34., 1.9, 1.8, 0., 4));
    k.limb(FRONT, 3, &[(68., 30.5, 1.2), (68., 17., 1.2)]);
    k.limb(FRONT, 3, &[(68., 18., 1.1), (72.5, 18., 1.1)]);
    k.limb(FRONT, 3, &[(68., 22.4, 1.1), (71.5, 22.4, 1.1)]);
    k.now = k.body;
    at([40., 58., 13.], [40., 10., 10.], [18., 60.], [40., 66., 12., 5.])
}

/// A slim little fish in stripes, up long past its bedtime.
fn capelin(k: &mut Kit) -> At {
    k.skull = false;
    for (u, v, w) in [(0f32, 34f32, 4.6f32), (-1., 64., 4.6)] {
        k.blade(TAIL, 1, (15., 48.), (u, v), w);
    }
    k.blade(RIDGE, 1, (31., 43.), (17., 33.), 3.4);
    k.blade(FAR, 1, (42., 58.), (34., 71.), 4.);
    k.limb(TORSO, 0, &[(12., 48., 3.4), (24., 49., 8.), (40., 49., 12.5), (54., 48., 13.5)]);
    for x in [17f32, 25., 33.] {
        k.mark(MARK, 1, &[(x, 34.), (x + 3.6, 34.), (x + 5., 49.), (x + 3.6, 64.), (x, 64.), (x + 1.4, 49.)]);
    }
    k.mark(MARK, 2, &[(22., 58.), (42., 57.), (62., 56.), (56., 68.), (36., 68.)]);
    k.p(MARK, L(42.5, 40., 0.5, 41., 56., 0.5, 4));
    k.blade(NEAR, 1, (39., 54.), (25., 64.), 4.2);
    at([53., 46., 13.], [38., 38., 10.], [14., 48.], [38., 52., 16., 9.])
}

/// A nightcap long enough to be trodden on, with a lit bobble.
fn nightcap(k: &mut Kit, at: &Spots) {
    let r = at.at.hr;
    // Up, over, and down again behind, clear of the back.
    let j = |x: f32, y: f32, w: f32| {
        let q = at.on_head(x, y - 0.14);
        (q.0, q.1, r * w)
    };
    k.limb(
        CROWN,
        1,
        &[
            j(-0.02, -0.74, 0.66),
            j(-0.2, -1.3, 0.62),
            j(-0.8, -1.95, 0.42),
            j(-1.6, -2.1, 0.28),
            j(-2.2, -1.7, 0.18),
            j(-2.4, -1.1, 0.1),
        ],
    );
    for (a, b, c, d) in
        [(0.3f32, -1.46f32, -0.74f32, -1.16f32), (-0.46, -2.0, -1.0, -1.56), (-1.36, -2.36, -1.5, -1.98)]
    {
        let (p, q) = (at.on_head(a, b), at.on_head(c, d));
        k.p(CROWN, L(p.0, p.1, 1.1, q.0, q.1, 1.1, 5));
    }
    k.now = Stuff::Wool;
    k.limb(CROWN, 5, &[j(-0.8, -0.4, 0.2), j(-0.05, -0.44, 0.28), j(0.76, -0.4, 0.2)]);
    k.p(FRONT, E(j(-2.42, -0.86, 0.).0, j(-2.42, -0.86, 0.).1, r * 0.3, r * 0.3, 0., 3));
}
