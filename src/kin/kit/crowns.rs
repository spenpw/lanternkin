//! On and around the head: manes, hats, flowers and lights.
use super::*;

pub(super) fn crowns(k: &mut Kit, at: &Spots, name: &str) -> bool {
    let At { hr: r, .. } = at.at;
    match name {
        "crest" => {
            for (i, d) in [(-1.35f32, -0.85f32), (-1.1, -1.35), (-0.6, -1.75), (0.0, -1.7)].into_iter().enumerate() {
                k.blade(
                    CROWN,
                    if i % 2 == 0 { 1 } else { 3 },
                    at.on_head(-0.1 + i as f32 * 0.08, -0.5),
                    at.on_head(d.0, d.1),
                    r * 0.2,
                );
            }
        }
        "mane" => {
            k.now = Stuff::Fur;
            for i in 0..13 {
                let an = (95. + i as f32 * 24.).to_radians();
                let l = 1.75 - (an.cos() * 0.25);
                k.blade(
                    CROWN,
                    if i % 3 == 1 { 4 } else { 1 },
                    at.on_head(an.cos() * 0.5, an.sin() * 0.5),
                    at.on_head(an.cos() * l, an.sin() * l * 0.95 + 0.12),
                    r * 0.34,
                );
            }
            for i in 0..11 {
                let an = (80. + i as f32 * 30.).to_radians();
                k.blade(
                    CROWN,
                    1,
                    at.on_head(an.cos() * 0.4, an.sin() * 0.4),
                    at.on_head(an.cos() * 1.38, an.sin() * 1.3),
                    r * 0.32,
                );
            }
        }
        "bloom" => {
            k.now = Stuff::Leaf;
            for i in 0..9 {
                let an = i as f32 * 0.698;
                k.blade(
                    CROWN,
                    if i % 2 == 0 { 1 } else { 4 },
                    at.on_head(an.cos() * 0.5, an.sin() * 0.5),
                    at.on_head(an.cos() * 1.8, an.sin() * 1.65),
                    r * 0.42,
                );
            }
            for i in 0..9 {
                let an = i as f32 * 0.698 + 0.35;
                k.blade(
                    CROWN,
                    1,
                    at.on_head(an.cos() * 0.4, an.sin() * 0.4),
                    at.on_head(an.cos() * 1.42, an.sin() * 1.32),
                    r * 0.36,
                );
            }
        }
        "rays" => {
            for i in 0..11 {
                let an = i as f32 * 0.5712 + 0.2;
                let l = if i % 2 == 0 { 1.75 } else { 1.4 };
                k.blade(
                    CROWN,
                    3,
                    at.on_head(an.cos() * 0.6, an.sin() * 0.6),
                    at.on_head(an.cos() * l, an.sin() * l),
                    r * 0.2,
                );
            }
        }
        "hood" => {
            k.curve(
                CROWN,
                1,
                &at.all_on_head(&[
                    (-0.4, -1.0),
                    (-1.3, -0.75),
                    (-1.85, 0.2),
                    (-1.5, 1.2),
                    (-0.5, 1.8),
                    (0.5, 1.6),
                    (1.2, 0.9),
                    (0.9, -0.5),
                ]),
            );
            let q = at.on_head(-1.35, 0.35);
            k.p(CROWN, M(q.0, q.1, r * 0.24, r * 0.34, 12., 3));
            k.p(CROWN, M(q.0, q.1, r * 0.11, r * 0.17, 12., 4));
        }
        "cap" => {
            k.curve(
                FRONT,
                1,
                &at.all_on_head(&[
                    (-1.45, -0.62),
                    (-1.3, -1.2),
                    (-0.6, -1.72),
                    (0.3, -1.78),
                    (1.1, -1.3),
                    (1.4, -0.7),
                    (0.7, -0.52),
                    (0., -0.46),
                    (-0.8, -0.5),
                ]),
            );
            for (dx, dy, w) in [(-0.75f32, -1.1f32, 0.2f32), (0.05, -1.4, 0.26), (0.75, -1.02, 0.19)] {
                let q = at.on_head(dx, dy);
                k.p(FRONT, M(q.0, q.1, r * w, r * w * 0.72, 0., 3));
            }
        }
        "crown" => {
            for (dx, t) in [(-0.6f32, 1.35f32), (0.0, 1.8), (0.6, 1.35)] {
                k.poly(
                    CROWN,
                    3,
                    &[
                        at.on_head(dx - 0.24, -0.55),
                        at.on_head(dx * 1.25 - 0.1, -t),
                        at.on_head(dx * 1.25 + 0.12, -t),
                        at.on_head(dx + 0.24, -0.55),
                    ],
                );
            }
        }
        "sprig" => {
            let (p, q) = (at.on_head(0.0, -0.75), at.on_head(-0.05, -1.3));
            k.limb(CROWN, 1, &[(p.0, p.1, 1.5), (q.0, q.1, 1.1)]);
            k.now = Stuff::Leaf;
            k.blade(CROWN, 1, q, at.on_head(-0.95, -1.85), r * 0.24);
            k.blade(CROWN, 1, q, at.on_head(0.75, -2.0), r * 0.26);
        }
        "flower" => {
            let q = at.on_head(-0.5, -0.85);
            k.now = Stuff::Leaf;
            for i in 0..6 {
                let an = i as f32 * 1.047;
                k.blade(FRONT, 1, q, (q.0 + an.cos() * r * 0.62, q.1 + an.sin() * r * 0.58), r * 0.2);
            }
            k.p(FRONT, E(q.0, q.1, r * 0.18, r * 0.18, 0., 3));
        }
        "witch" => {
            k.curve(
                FRONT,
                1,
                &at.all_on_head(&[
                    (-0.8, -0.72),
                    (-0.62, -1.4),
                    (-0.75, -2.0),
                    (-1.35, -2.2),
                    (-0.6, -2.5),
                    (0.1, -2.1),
                    (0.5, -1.4),
                    (0.8, -0.75),
                    (0., -0.62),
                ]),
            );
            let q = at.on_head(0.0, -0.72);
            k.p(FRONT, E(q.0, q.1, r * 1.35, r * 0.22, -3., 1));
            k.mark(
                FRONT,
                3,
                &at.all_on_head(&[
                    (-0.75, -1.12),
                    (0.0, -1.0),
                    (0.66, -1.14),
                    (0.72, -0.94),
                    (0., -0.8),
                    (-0.8, -0.92),
                ]),
            );
        }
        "helm" => {
            k.mark(
                FACE,
                1,
                &at.all_on_head(&[
                    (-1.1, 0.0),
                    (-0.9, -0.9),
                    (0.0, -1.2),
                    (0.8, -1.0),
                    (1.1, -0.3),
                    (0.6, -0.42),
                    (0.2, -0.2),
                    (-0.3, -0.42),
                ]),
            );
            k.blade(CROWN, 3, at.on_head(0.1, -0.8), at.on_head(-0.95, -1.75), r * 0.24);
            k.blade(CROWN, 3, at.on_head(0.2, -0.85), at.on_head(-0.4, -1.95), r * 0.22);
        }
        "wick" => {
            let (p, q) = (at.on_head(0.0, -0.8), at.on_head(0.0, -1.1));
            k.p(CROWN, L(p.0, p.1, 1.2, q.0, q.1, 1.2, 4));
            k.p(FRONT, F(q.0, q.1 + 1., r * 1.05, 3));
        }
        "blaze" => {
            for (dx, s) in [(-0.5f32, 1.05f32), (0.05, 1.4), (0.55, 0.95)] {
                let q = at.on_head(dx, -0.62);
                k.p(CROWN, F(q.0, q.1, r * s, 3));
            }
        }
        "lure" => {
            let (p, q, w) = (at.on_head(-0.1, -0.85), at.on_head(0.35, -1.7), at.on_head(1.0, -1.5));
            k.p(CROWN, L(p.0, p.1, 1.3, q.0, q.1, 1.1, 4));
            k.p(CROWN, L(q.0, q.1, 1.1, w.0, w.1, 1., 4));
            k.p(FRONT, E(w.0, w.1 + 1.5, r * 0.28, r * 0.28, 0., 3));
        }
        "halo" => {
            let y = if k.has("cat") || k.has("hare") {
                -1.95
            } else if k.has("bear") {
                -1.72
            } else {
                -1.5
            };
            for (z, f) in [(BEHIND, -1f32), (FRONT, 1.)] {
                let j: Vec<_> = (0..7)
                    .map(|i| {
                        let an = i as f32 * 0.5236;
                        let q = at.on_head(0.05 - an.cos() * 0.86, y + f * an.sin() * 0.24);
                        (q.0, q.1, 1.25)
                    })
                    .collect();
                k.limb(z, 3, &j);
            }
        }
        "spark" => k.poly(
            CROWN,
            3,
            &[
                at.on_head(-0.25, -0.7),
                at.on_head(-0.55, -1.45),
                at.on_head(-0.1, -1.35),
                at.on_head(-0.2, -2.1),
                at.on_head(0.5, -1.2),
                at.on_head(0.25, -0.7),
            ],
        ),
        "leafy" => {
            k.now = Stuff::Leaf;
            for (dx, dy) in [(-1.6f32, -0.45f32), (-1.25, -1.15), (-0.6, -1.65), (0.2, -1.8), (0.95, -1.4)] {
                k.blade(
                    CROWN,
                    if dx.abs() > 1. { 4 } else { 1 },
                    at.on_head(dx * 0.35, -0.45 + dy * 0.12),
                    at.on_head(dx, dy),
                    r * 0.3,
                );
            }
        }
        "gillf" => {
            for s in [-1f32, 1.] {
                for d in [-0.55f32, -0.1, 0.35] {
                    let (p, q) = (at.on_head(s * 0.8, d * 0.6), at.on_head(s * 1.55, d - 0.25));
                    k.p(CROWN, L(p.0, p.1, r * 0.13, q.0, q.1, r * 0.1, 1));
                }
            }
        }
        "gem" => {
            let q = if at.view == View::Side {
                at.on_head(0.5, -0.62)
            } else {
                at.on_head(at.axis, -0.68)
            };
            k.p(FACE, E(q.0, q.1, r * 0.17, r * 0.2, 0., 3));
        }
        _ => return false,
    }
    true
}
