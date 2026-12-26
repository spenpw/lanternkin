//! Ears and horns, in pairs.
use super::*;

pub(super) fn ears(k: &mut Kit, at: &Spots, name: &str) -> bool {
    let At { hr: r, .. } = at.at;
    match name {
        "cat" => {
            for s in [1f32, -1.] {
                k.curve(
                    CROWN,
                    0,
                    &at.all_paired(s, &[(1.0, -0.15), (1.08, -0.95), (1.0, -1.72), (0.5, -1.28), (0.05, -0.75)]),
                );
                k.mark(
                    CROWN,
                    1,
                    &at.all_paired(s, &[(0.86, -0.4), (0.92, -0.95), (0.9, -1.42), (0.56, -1.1), (0.34, -0.7)]),
                );
            }
        }
        "bear" => {
            for s in [1f32, -1.] {
                let q = at.paired(s, 0.72, -0.78);
                k.p(CROWN, E(q.0, q.1, r * 0.34, r * 0.34, 0., 0));
                k.p(CROWN, M(q.0, q.1, r * 0.18, r * 0.18, 0., 1));
            }
        }
        "mouse" => {
            for s in [1f32, -1.] {
                let q = at.paired(s, 0.82, -0.85);
                k.p(CROWN, E(q.0, q.1, r * 0.55, r * 0.6, 0., 0));
                k.p(CROWN, M(q.0, q.1, r * 0.34, r * 0.4, 0., if k.has("thistle") { 2 } else { 1 }));
            }
        }
        "hare" => {
            for s in [1f32, -1.] {
                k.curve(
                    CROWN,
                    0,
                    &at.all_paired(
                        s,
                        &[
                            (0.02, -0.75),
                            (0.06, -1.5),
                            (0.4, -2.3),
                            (0.75, -2.55),
                            (0.95, -2.1),
                            (0.86, -1.4),
                            (0.62, -0.65),
                        ],
                    ),
                );
                k.mark(
                    CROWN,
                    1,
                    &at.all_paired(
                        s,
                        &[(0.24, -0.95), (0.3, -1.5), (0.55, -2.1), (0.74, -2.2), (0.76, -1.6), (0.52, -0.9)],
                    ),
                );
            }
        }
        "flop" => {
            for s in [1f32, -1.] {
                k.curve(
                    if s < 0. { FACE } else { CROWN },
                    1,
                    &at.all_paired(
                        s,
                        &[
                            (0.42, -0.86),
                            (0.95, -0.82),
                            (1.32, -0.2),
                            (1.34, 0.5),
                            (1.1, 0.82),
                            (0.86, 0.4),
                            (0.78, -0.2),
                        ],
                    ),
                );
            }
        }
        "tuft" => {
            for s in [1f32, -1.] {
                for (d, t) in [(1.35f32, -1.2f32), (1.0, -1.55), (0.62, -1.3)] {
                    let b = at.paired(s, d, t);
                    k.blade(CROWN, 1, at.paired(s, 0.6, -0.5), b, r * 0.2);
                }
            }
        }
        "horn" => {
            k.curve(FRONT, 3, &at.all_on_head(&[(0.02, -0.72), (0.2, -1.3), (0.62, -2.05), (0.6, -1.3), (0.5, -0.7)]));
            for t in [-1.0f32, -1.32] {
                let (p, q) = (at.on_head(0.12 - (t + 1.) * 0.3, t), at.on_head(0.52, t - 0.1));
                k.p(FRONT, L(p.0, p.1, 0.35, q.0, q.1, 0.35, 4));
            }
        }
        "nub" => {
            for s in [1f32, -1.] {
                let c = [(0.66f32, -0.55f32), (0.72, -1.0), (0.62, -1.4), (0.32, -1.05), (0.2, -0.75)]
                    .map(|(a, b)| at.horn(s, a, b));
                k.curve(CROWN, 5, &c);
            }
        }
        "bull" => {
            for s in [1f32, -1.] {
                let j = |a: f32, b: f32, w: f32| {
                    let q = at.horn(s, a, b);
                    (q.0, q.1, r * w)
                };
                k.limb(CROWN, 5, &[j(0.6, -0.5, 0.25), j(1.1, -0.68, 0.22), j(1.48, -1.02, 0.16), j(1.5, -1.62, 0.04)]);
            }
        }
        "ram" => {
            for s in [1f32, -1.] {
                if at.view == View::Side && s > 0. {
                    continue;
                }
                let o = at.paired(s, 0.98, -0.12);
                let j: Vec<_> = (0..8)
                    .map(|i| {
                        let t = i as f32 / 7.;
                        let an = (-100. - t * 430.).to_radians();
                        let d = r * (0.62 - 0.5 * t);
                        (
                            o.0 - if at.view == View::Side { -1. } else { s } * an.cos() * d,
                            o.1 + an.sin() * d,
                            r * (0.27 - 0.17 * t),
                        )
                    })
                    .collect();
                k.limb(if s < 0. { FACE } else { CROWN }, 5, &j);
            }
        }
        "antler" => {
            for s in [1f32, -1.] {
                let j = |a: f32, b: f32, w: f32| {
                    let q = at.horn(s, a, b);
                    (q.0, q.1, r * w)
                };
                k.limb(
                    CROWN,
                    1,
                    &[j(0.35, -0.7, 0.17), j(0.75, -1.25, 0.14), j(0.85, -1.75, 0.12), j(0.6, -2.1, 0.05)],
                );
                k.limb(CROWN, 1, &[j(0.75, -1.25, 0.12), j(1.25, -1.35, 0.1), j(1.5, -1.75, 0.04)]);
                k.limb(CROWN, 1, &[j(0.85, -1.7, 0.1), j(1.2, -1.95, 0.08), j(1.25, -2.2, 0.04)]);
                k.limb(CROWN, 1, &[j(0.62, -1.1, 0.1), j(0.35, -1.45, 0.04)]);
            }
        }
        "feel" => {
            for (s, d) in [(-0.35f32, -0.75f32), (0.45, 1.05)] {
                let (p, q) = (at.on_head(s, -0.8), at.on_head(d, -1.7));
                k.p(CROWN, L(p.0, p.1, 1.2, q.0, q.1, 1., 4));
                k.p(CROWN, E(q.0, q.1, r * 0.22, r * 0.22, 0., 3));
            }
        }
        "stalk" => {
            for (s, w) in [(-0.45f32, 1f32), (0.6, 0.86)] {
                let (p, m, q) = (at.on_head(s * 0.8, -0.4), at.on_head(s * 1.0, -0.85), at.on_head(s * 1.1, -1.35));
                k.limb(CROWN, 0, &[(p.0, p.1, r * 0.2), (m.0, m.1, r * 0.17), (q.0, q.1, r * 0.2)]);
                k.p(FRONT, E(q.0, q.1, r * 0.42 * w, r * 0.42, 0., 0));
                k.p(FRONT, Y(q.0 + r * 0.05, q.1, r * 0.24 * w, r * 0.32, 0., 0.));
            }
        }
        _ => return false,
    }
    true
}
