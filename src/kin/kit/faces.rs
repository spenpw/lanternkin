//! Muzzles, beaks, teeth and masks.
use super::*;

pub(super) fn faces(k: &mut Kit, at: &Spots, name: &str) -> bool {
    let At { hx: x, hy: y, hr: r, .. } = at.at;
    let body = k.plan.split(' ').next().unwrap_or("").to_string();
    match name {
        "muz" => {
            // Two soft pads either side of the centre line, a nose above them, a mouth between.
            let f = |a: f32, b: f32| at.on_head(at.axis * 1.1 + a, b);
            if at.view == View::Side {
                return true;
            }
            k.mark(
                FACE,
                2,
                &[
                    f(-0.44, 0.42),
                    f(-0.28, 0.17),
                    f(0., 0.07),
                    f(0.28, 0.17),
                    f(0.42, 0.42),
                    f(0.24, 0.72),
                    f(-0.24, 0.72),
                ],
            );
            k.curve(FACE, 4, &[f(-0.16, 0.13), f(0., 0.09), f(0.16, 0.13), f(0.09, 0.25), f(0., 0.31), f(-0.09, 0.25)]);
            let (n, m) = (f(0., 0.26), f(0., 0.4));
            k.p(EYES, L(n.0, n.1, 0.32, m.0, m.1, 0.32, 4));
            if !k.has("grin") && !k.has("fang") {
                for d in [-0.15f32, 0.15] {
                    let q = f(d, 0.38);
                    k.p(EYES, U(q.0, q.1, r * 0.155));
                }
            }
        }
        "snoot" => {
            k.mark(
                FACE,
                2,
                &at.all_on_head(&[
                    (0.3, 0.5),
                    (0.8, 0.34),
                    (1.3, 0.28),
                    (1.7, 0.3),
                    (1.4, 0.62),
                    (0.8, 0.8),
                    (0.2, 0.95),
                ]),
            );
            k.curve(FACE, 4, &at.all_on_head(&[(1.36, 0.0), (1.56, -0.06), (1.72, 0.06), (1.64, 0.24), (1.46, 0.2)]));
            let j = |a: f32, b: f32| {
                let q = at.on_head(a, b);
                (q.0, q.1, 0.36)
            };
            k.limb(EYES, 4, &[j(1.55, 0.26), j(1.4, 0.42), j(1.05, 0.46), j(0.8, 0.34)]);
        }
        "pig" => {
            if at.view == View::Side {
                let q = at.on_head(1.12, 0.2);
                k.p(FACE, E(q.0, q.1, r * 0.22, r * 0.26, 0., 2));
                k.p(FACE, M(q.0 + r * 0.07, q.1, r * 0.05, r * 0.09, 0., 4));
            } else {
                k.p(FACE, E(x + at.axis * r, y + 0.36 * r, r * 0.44, r * 0.31, 0., 2));
                for d in [-0.15f32, 0.15] {
                    let q = at.on_head(at.axis + d, 0.35);
                    k.p(FACE, M(q.0, q.1, r * 0.065, r * 0.11, 0., 4));
                }
                let q = at.on_head(at.axis, 0.68);
                if !k.has("tusk") {
                    k.p(EYES, U(q.0, q.1, r * 0.16));
                }
            }
        }
        "beak" => {
            k.curve(FACE, 3, &at.all_on_head(&[(0.68, 0.2), (1.2, 0.26), (1.08, 0.46), (0.72, 0.5)]));
            k.curve(
                FACE,
                3,
                &at.all_on_head(&[(0.66, -0.06), (0.98, -0.12), (1.38, 0.04), (1.74, 0.34), (1.2, 0.28), (0.7, 0.28)]),
            );
            let q = at.on_head(1.0, 0.03);
            k.p(FACE, M(q.0, q.1, r * 0.07, r * 0.045, 0., 4));
        }
        "hook" => {
            k.curve(FACE, 3, &at.all_on_head(&[(0.66, 0.22), (1.15, 0.28), (1.02, 0.5), (0.68, 0.54)]));
            k.curve(
                FACE,
                3,
                &at.all_on_head(&[(0.62, -0.16), (1.05, -0.2), (1.46, 0.06), (1.52, 0.66), (1.22, 0.32), (0.66, 0.32)]),
            );
            let q = at.on_head(0.98, 0.0);
            k.p(FACE, M(q.0, q.1, r * 0.08, r * 0.05, 0., 4));
        }
        "bill" => {
            k.curve(
                FACE,
                3,
                &at.all_on_head(&[(0.6, 0.02), (1.05, 0.08), (1.6, 0.16), (1.72, 0.36), (1.3, 0.46), (0.62, 0.48)]),
            );
            let (p, q) = (at.on_head(0.75, 0.32), at.on_head(1.6, 0.32));
            k.p(FACE, L(p.0, p.1, 0.3, q.0, q.1, 0.3, 4));
        }
        "long" => {
            let j = |a: f32, b: f32, w: f32| {
                let q = at.on_head(a, b);
                (q.0, q.1, r * w)
            };
            k.limb(FACE, 0, &[j(0.5, 0.25, 0.46), j(1.1, 0.42, 0.3), j(1.7, 0.85, 0.15)]);
            let q = at.on_head(1.74, 0.86);
            k.p(FACE, E(q.0, q.1, r * 0.14, r * 0.12, 0., 4));
        }
        "trunk" => {
            let j = |a: f32, b: f32, w: f32| {
                let q = at.on_head(a, b);
                (q.0, q.1, r * w)
            };
            k.limb(
                FACE,
                0,
                &[
                    j(at.axis, 0.16, 0.32),
                    j(at.axis + 0.04, 0.7, 0.26),
                    j(at.axis + 0.16, 1.25, 0.21),
                    j(at.axis + 0.52, 1.48, 0.18),
                    j(at.axis + 0.82, 1.2, 0.15),
                ],
            );
            for t in [0.55f32, 0.8, 1.05] {
                let q = at.on_head(at.axis + 0.04 + (t - 0.55) * 0.12, t);
                k.p(FACE, M(q.0, q.1, r * 0.17, 0.35, 0., 4));
            }
        }
        "tusk" => {
            for s in [-1f32, 1.] {
                if at.view == View::Side {
                    if s < 0. {
                        k.curve(
                            FACE,
                            5,
                            &at.all_on_head(&[(0.82, 0.62), (0.92, 0.36), (1.18, -0.02), (1.14, 0.38), (1.04, 0.64)]),
                        );
                    }
                } else {
                    let o = if k.has("pig") { (0.16, 0.14) } else { (0., 0.) };
                    let c = [(0.32f32, 0.62f32), (0.34, 0.38), (0.54, 0.06), (0.56, 0.38), (0.48, 0.64)]
                        .map(|(a, b)| at.on_head(at.axis + s * (a + o.0), b + o.1));
                    k.curve(FACE, 5, &c);
                }
            }
        }
        "ivory" => {
            for s in [-1f32, 1.] {
                let d = at.axis + s * 0.2;
                k.poly(
                    FACE,
                    5,
                    &[
                        at.on_head(d - 0.12, 0.42),
                        at.on_head(d - 0.08, 1.0),
                        at.on_head(d + s * 0.05, 1.4),
                        at.on_head(d + 0.09, 0.95),
                        at.on_head(d + 0.12, 0.42),
                    ],
                );
            }
        }
        "fang" => {
            let teeth: &[(f32, f32)] = match (at.view, body.as_str()) {
                (View::Side, "drake" | "serp") => &[(1.16, 0.38), (1.48, 0.3)],
                (View::Side, "fish") => &[(0.72, 0.56), (0.92, 0.5)],
                (View::Side, _) => &[(1.1, 0.45), (1.36, 0.42)],
                _ => &[(-0.17, 0.4), (0.17, 0.4)],
            };
            if at.view != View::Side {
                let (p, q) = (at.on_head(at.axis - 0.34, 0.4), at.on_head(at.axis + 0.34, 0.4));
                k.p(FACE, L(p.0, p.1, 0.4, q.0, q.1, 0.4, 4));
            }
            for (d, t) in teeth {
                k.poly(
                    FACE,
                    5,
                    &[
                        at.on_head(at.axis + d - 0.09, *t),
                        at.on_head(at.axis + d, t + 0.3),
                        at.on_head(at.axis + d + 0.09, *t),
                    ],
                );
            }
        }
        "whisk" => {
            for s in [-1f32, 1.] {
                for d in [0.24f32, 0.42] {
                    let (p, q) = (at.on_head(at.axis + s * 0.5, d), at.on_head(at.axis + s * 1.12, d * 1.5 - 0.16));
                    k.p(FACE, L(p.0, p.1, 0.4, q.0, q.1, 0.3, 5));
                }
            }
        }
        "maw" => {
            if at.view == View::Side {
                // Teeth along the jaw line, corner lifted into a grin.
                let line = |x: f32| if x < 1. { 0.42 - (1. - x) * 0.25 } else { 0.42 - (x - 1.) * 0.27 };
                k.curve(
                    FACE,
                    4,
                    &at.all_on_head(&[(0.45, 0.2), (1.0, 0.3), (1.76, 0.1), (1.7, 0.36), (1.0, 0.62), (0.6, 0.5)]),
                );
                for i in 0..5 {
                    let x = 0.72 + i as f32 * 0.24;
                    let y = line(x) - 0.12;
                    k.poly(
                        FACE,
                        5,
                        &[at.on_head(x - 0.11, y), at.on_head(x + 0.01, y + 0.24), at.on_head(x + 0.12, y - 0.02)],
                    );
                }
            } else {
                let f = |a: f32, b: f32| at.on_head(at.axis + a, b);
                k.curve(
                    FACE,
                    4,
                    &[f(-0.7, 0.12), f(0., 0.32), f(0.7, 0.12), f(0.56, 0.56), f(0., 0.84), f(-0.56, 0.56)],
                );
                for d in [-0.45f32, -0.15, 0.15, 0.45] {
                    let t = 0.3 - d.abs() * 0.2;
                    k.poly(FACE, 5, &[f(d - 0.13, t), f(d, t + 0.25), f(d + 0.13, t)]);
                }
                for d in [-0.17f32, 0.17] {
                    k.poly(FACE, 5, &[f(d - 0.1, 0.78), f(d, 0.57), f(d + 0.1, 0.78)]);
                }
            }
        }
        "mask" => {
            if at.view == View::Side {
                k.mark(
                    FACE,
                    4,
                    &at.all_on_head(&[
                        (-0.7, -0.2),
                        (-0.2, -0.45),
                        (0.3, -0.5),
                        (0.72, -0.2),
                        (0.7, 0.12),
                        (0.3, 0.16),
                        (-0.2, 0.02),
                    ]),
                )
            } else {
                let f = |a: f32, b: f32| at.on_head(at.axis + a, b);
                k.mark(
                    FACE,
                    4,
                    &[
                        f(-0.95, 0.12),
                        f(-0.78, -0.3),
                        f(-0.36, -0.42),
                        f(0., -0.2),
                        f(0.36, -0.42),
                        f(0.72, -0.3),
                        f(0.8, 0.1),
                        f(0.44, 0.3),
                        f(0., 0.06),
                        f(-0.46, 0.32),
                    ],
                )
            }
        }
        "pale" => {
            if at.view == View::Side {
                k.mark(
                    HEAD,
                    2,
                    &at.all_on_head(&[
                        (0.1, -0.3),
                        (0.55, -0.55),
                        (1.2, -0.4),
                        (1.3, 0.6),
                        (0.4, 1.0),
                        (-0.3, 0.8),
                        (-0.2, 0.2),
                    ]),
                )
            } else {
                let f = |a: f32, b: f32| at.on_head(at.axis + a, b);
                k.mark(
                    HEAD,
                    2,
                    &[
                        f(0., -0.3),
                        f(0.4, -0.52),
                        f(0.76, -0.2),
                        f(0.7, 0.5),
                        f(0., 0.95),
                        f(-0.76, 0.55),
                        f(-0.82, -0.1),
                        f(-0.42, -0.52),
                    ],
                )
            }
        }
        "blush" => {
            let cheeks: &[(f32, f32)] = match (at.view, body.as_str()) {
                (View::Side, "drake" | "serp") => &[(0.3, 0.22)],
                (View::Side, _) => &[(0.16, 0.34)],
                (View::Turned, _) => &[(-0.52, 0.36), (0.86, 0.34)],
                _ => &[(-0.72, 0.34), (0.72, 0.34)],
            };
            for (d, t) in cheeks {
                let q = at.on_head(*d, *t);
                k.p(FACE, M(q.0, q.1, r * 0.15, r * 0.09, 0., 7));
            }
        }
        "grin" => {
            if at.view != View::Side {
                let q =
                    at.on_head(at.axis * if k.has("muz") { 1.1 } else { 1. }, if k.has("muz") { 0.42 } else { 0.32 });
                k.p(EYES, G(q.0, q.1, r * 0.19));
            }
        }
        _ => return false,
    }
    true
}
