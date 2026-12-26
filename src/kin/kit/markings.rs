//! What is painted on the coat, worn over it or drifting about it.
use super::*;

pub(super) fn markings(k: &mut Kit, at: &Spots, name: &str) -> bool {
    let At { hr: r, cx, cy, rx, ry, .. } = at.at;
    let (ex, ey) = at.emblem;
    let (en, em) = at.emblem_layers;
    let body = k.plan.split(' ').next().unwrap_or("").to_string();
    let faced = at.faced;
    match name {
        "belly" => {
            let c: &[(f32, f32)] = match body.as_str() {
                "imp" => &[(38., 46.), (46., 44.), (51., 52.), (52., 61.), (47., 71.), (39., 71.), (36., 58.)],
                "brute" => &[(34., 36.), (46., 32.), (55., 42.), (55., 58.), (48., 69.), (36., 69.), (31., 52.)],
                "drake" => &[
                    (50., 28.),
                    (58., 30.),
                    (54., 40.),
                    (53., 50.),
                    (49., 61.),
                    (41., 60.),
                    (39., 55.),
                    (43., 50.),
                    (46., 38.),
                ],
                "bird" => &[(46., 38.), (60., 36.), (60., 52.), (50., 66.), (36., 69.), (32., 63.), (41., 56.)],
                "flyer" => &[(41., 40.), (53., 38.), (55., 50.), (49., 63.), (38., 68.), (35., 56.)],
                "stag" => {
                    &[(50., 34.), (60., 34.), (55., 48.), (44., 58.), (26., 58.), (18., 56.), (34., 52.), (46., 46.)]
                }
                "prowl" => {
                    &[(52., 36.), (62., 40.), (54., 52.), (42., 58.), (24., 60.), (20., 55.), (36., 52.), (48., 46.)]
                }
                "quad" | "hulk" => {
                    &[(49., 42.), (62., 48.), (54., 60.), (40., 68.), (22., 66.), (20., 60.), (36., 58.), (47., 52.)]
                }
                _ => &[],
            };
            if c.is_empty() {
                k.p(MARK, M(cx + rx * 0.12, cy + ry * 0.42, rx * 0.78, ry * 0.66, 0., 2))
            } else {
                k.mark(MARK, 2, c)
            }
            if body == "drake" {
                for (y, a, b) in [(36f32, 47., 57.), (42., 45., 56.), (48., 42., 55.), (54., 40., 53.)] {
                    k.p(MARK, M((a + b) / 2. - 1., y, (b - a) / 2. - 1.5, 0.45, 6., 4));
                }
            }
        }
        "stripe" => {
            if !faced {
                for (d, l) in [(-0.8f32, 0.8f32), (-0.42, 1.05), (-0.04, 0.95), (0.34, 0.8)] {
                    let (x, y) = (cx + d * rx, cy - ry * 1.25);
                    let l = ry * l * 1.3;
                    k.mark(
                        MARK,
                        1,
                        &[(x - 1., y), (x + 2.6, y), (x + 2.2, y + l * 0.5), (x - 1.2, y + l), (x - 0.4, y + l * 0.5)],
                    );
                }
            }
            for (d, t) in [(at.axis - 0.36, 0.36f32), (at.axis, 0.46), (at.axis + 0.34, 0.34)] {
                k.mark(FACE, 1, &at.all_on_head(&[(d - 0.08, -1.05), (d + 0.1, -1.05), (d + 0.03, -1.0 + t)]));
            }
        }
        "band" => k.mark(
            MARK,
            1,
            &[
                (cx - rx * 0.2, cy - ry * 1.4),
                (cx + rx * 0.2, cy - ry * 1.4),
                (cx + rx * 0.3, cy),
                (cx + rx * 0.16, cy + ry * 1.4),
                (cx - rx * 0.24, cy + ry * 1.4),
                (cx - rx * 0.1, cy),
            ],
        ),
        "spot" => {
            for (dx, dy, w) in
                [(-0.55f32, -0.35f32, 0.15f32), (-0.1, -0.6, 0.11), (0.28, -0.3, 0.14), (-0.25, 0.1, 0.1)]
            {
                k.p(MARK, M(cx + dx * rx, cy + dy * ry, rx * w, rx * w * 0.85, 0., 1));
            }
        }
        "glow" => {
            if faced {
                for (d, t, w) in
                    [(-0.86f32, -0.22f32, 0.1f32), (-0.6, -0.62, 0.13), (0.62, -0.66, 0.11), (0.88, -0.26, 0.09)]
                {
                    let q = at.on_head(d, t);
                    k.p(MARK, M(q.0, q.1, r * w, r * w, 0., 3));
                }
            } else {
                for (dx, dy, w) in
                    [(-0.55f32, -0.1f32, 0.1f32), (-0.15, -0.35, 0.12), (0.25, -0.05, 0.1), (-0.3, 0.4, 0.08)]
                {
                    k.p(MARK, M(cx + dx * rx, cy + dy * ry, rx * w, rx * w, 0., 3));
                }
            }
        }
        "rune" => {
            k.p(em, M(ex - if faced { 0. } else { rx * 0.15 }, ey, ry * 0.5, ry * 0.5, 0., 3));
            k.p(em, M(ex - if faced { 0. } else { rx * 0.15 }, ey, ry * 0.36, ry * 0.36, 0., 0));
            k.p(em, M(ex - if faced { 0. } else { rx * 0.15 }, ey, ry * 0.16, ry * 0.16, 0., 3));
        }
        "patch" => {
            k.p(MARK, M(cx - rx * 0.4, cy - ry * 0.3, rx * 0.38, ry * 0.5, -20., 1));
            let q = at.on_head(-0.55, -0.4);
            k.p(FACE, M(q.0, q.1, r * 0.5, r * 0.5, 0., 1));
        }
        "star" => {
            k.poly(en, 3, &[(ex - 5., ey - 1.), (ex, ey - 7.), (ex + 5., ey - 1.), (ex, ey + 6.)]);
        }
        "core" => {
            k.p(en, E(ex, ey, 5.6, 5.6, 0., 4));
            k.p(en, E(ex, ey, 3.6, 3.6, 0., 3));
        }
        "dip" => k.p(MARK, M(cx, cy + ry * 1.05, rx * 1.2, ry * 0.6, 0., 1)),
        "collar" => {
            let q = if at.view == View::Front {
                at.on_head(0., 1.05)
            } else {
                at.on_head(0.05, 1.02)
            };
            k.p(FRONT, E(q.0, q.1, r * 0.24, r * 0.24, 0., 3));
        }
        "scarf" => {
            let j = |a: f32, b: f32, w: f32| {
                let q = at.on_head(a, b);
                (q.0, q.1, r * w)
            };
            k.limb(FRONT, 1, &[j(-0.72, 0.9, 0.16), j(-1.2, 1.35, 0.2), j(-1.75, 1.3, 0.22)]);
            k.limb(FRONT, 1, &[j(-0.78, 0.66, 0.2), j(-0.1, 1.02, 0.25), j(0.66, 0.8, 0.2)]);
        }
        "cloak" => {
            k.now = Stuff::Smooth;
            k.curve(
                RIDGE,
                1,
                &[
                    (cx + rx * 0.5, cy - ry * 1.3),
                    (cx - rx * 0.6, cy - ry * 1.2),
                    (cx - rx * 1.5, cy - ry * 0.1),
                    (cx - rx * 2.2, cy + ry * 1.2),
                    (cx - rx * 1.5, cy + ry * 0.95),
                    (cx - rx * 1.1, cy + ry * 1.5),
                    (cx - rx * 0.6, cy + ry * 1.05),
                    (cx, cy + ry * 1.4),
                    (cx + rx * 0.5, cy + ry),
                ],
            );
        }
        "mote" => {
            for (dx, dy) in [(12., 14.), (70., 14.), (8., 44.), (74., 58.)] {
                k.p(BEHIND, E(dx, dy, 2., 2., 0., 3));
            }
        }
        "drip" => {
            for (dx, dy) in [(12., 20.), (72., 16.), (74., 60.)] {
                k.p(BEHIND, E(dx, dy, 2., 3., 0., 3));
            }
        }
        "zap" => {
            for (dx, dy) in [(8., 22.), (70., 58.)] {
                k.poly(
                    BEHIND,
                    3,
                    &[
                        (dx, dy),
                        (dx + 5., dy - 7.),
                        (dx + 4., dy - 1.),
                        (dx + 8., dy - 2.),
                        (dx + 2., dy + 7.),
                        (dx + 4., dy + 1.),
                    ],
                );
            }
        }
        "flake" => {
            for (dx, dy) in [(12., 18.), (72., 22.), (72., 62.)] {
                k.poly(BEHIND, 5, &[(dx, dy - 3.6), (dx + 3., dy), (dx, dy + 3.6), (dx - 3., dy)]);
            }
        }
        "lantern" => {
            let (p, q) = ((cx + rx + 4.0, cy - 2.0), (cx + rx + 13.0, cy - 6.0));
            k.p(FRONT, L(p.0, p.1, 1.5, q.0, q.1, 1.3, 4));
            k.p(FRONT, E(q.0, q.1 + 6., 4.6, 5.4, 0., 3));
            k.p(FRONT, E(q.0, q.1 + 1., 2.6, 1.4, 0., 4));
        }
        _ => return false,
    }
    true
}
