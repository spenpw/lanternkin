//! Wings, and what grows or stands on a back.
use super::*;

pub(super) fn backs(k: &mut Kit, at: &Spots, name: &str) -> bool {
    let At { bx, by, bw, cx, cy, .. } = at.at;
    let body = k.plan.split(' ').next().unwrap_or("").to_string();
    match name {
        "wing" => k.wing(RIDGE, (bx + 6., by + 5.), -1., 0.92, 26.),
        "bat" => k.webbed(RIDGE, (bx + 6., by + 6.), -1., 0.95, 22.),
        "gauze" => {
            for (dx, dy, w) in [(-24., -20., 5.), (-12., -28., 5.6), (4., -29., 5.)] {
                k.now = Stuff::Leaf;
                k.blade(RIDGE, 5, (bx + 3., by + 5.), (bx + dx, by + dy), w);
            }
        }
        "spike" => {
            for i in 0..5 {
                let q = bx - bw + i as f32 * bw * 0.5;
                let d = (i as f32 - 2.).abs() * 1.6;
                let t = 12. - d;
                k.curve(
                    RIDGE,
                    1,
                    &[
                        (q - 3., by + 7. + d),
                        (q - 3.6, by - 1. + d),
                        (q - 6.5, by + 1. - t + d),
                        (q + 1.5, by - t * 0.55 + d),
                        (q + 5., by + 6. + d),
                    ],
                );
            }
        }
        "shroom" => {
            for (dx, dh, w) in [(-0.7f32, 9f32, 7f32), (0.05, 14., 9.), (0.75, 8., 6.)] {
                let q = bx + dx * bw;
                k.p(RIDGE, L(q, by + 5., 2.2, q, by - dh, 1.8, 5));
                k.p(RIDGE, E(q, by - dh - 1., w, w * 0.62, 0., 1));
                k.p(RIDGE, M(q - 2., by - dh - 2., 2., 1.3, 0., 3));
            }
        }
        "gems" => {
            for (dx, t, w) in [(-0.75f32, 9f32, 3.4f32), (-0.1, 16., 4.4), (0.6, 11., 3.6)] {
                let q = bx + dx * bw;
                k.poly(
                    RIDGE,
                    3,
                    &[
                        (q - w, by + 6.),
                        (q - w - dx * -2., by - t + 5.),
                        (q + dx * 3., by - t),
                        (q + w, by - t + 6.),
                        (q + w, by + 6.),
                    ],
                );
            }
        }
        "bed" => {
            for (i, dx) in [-0.85f32, -0.1, 0.6].into_iter().enumerate() {
                let (q, w) = (bx + dx * bw, by - 2. - (i % 2) as f32 * 4.);
                k.now = Stuff::Leaf;
                for j in 0..6 {
                    let an = j as f32 * 1.047;
                    k.blade(ON, 1, (q, w), (q + an.cos() * 6.4, w + an.sin() * 5.8), 2.1);
                }
                k.p(ON, E(q, w, 2., 2., 0., 3));
            }
        }
        "sail" => {
            k.curve(
                RIDGE,
                1,
                &[
                    (bx - bw, by + 6.),
                    (bx - bw * 1.15, by - 6.),
                    (bx - bw * 0.7, by - 8.),
                    (bx - bw * 0.6, by - 16.),
                    (bx - bw * 0.05, by - 13.),
                    (bx + bw * 0.25, by - 19.),
                    (bx + bw * 0.55, by - 9.),
                    (bx + bw, by - 8.),
                    (bx + bw, by + 6.),
                ],
            );
            for (d, t) in [(-0.6f32, 12f32), (0.1, 15.), (0.7, 7.)] {
                k.p(RIDGE, L(bx + d * bw * 0.8, by + 4., 0.5, bx + d * bw, by - t, 0.3, 4));
            }
        }
        "wax" => {
            for (dx, t) in [(-0.7f32, 7f32), (0.0, 12.), (0.65, 6.)] {
                let q = bx + dx * bw;
                k.p(RIDGE, L(q, by + 5., 2.8, q, by - t, 2.6, 5));
                k.p(RIDGE, F(q, by - t - 1., 10., 3));
            }
        }
        "rock" => {
            k.now = Stuff::Rock;
            for (dx, dy, w, c) in [(-0.8f32, 2f32, 7.5f32, 4), (0.6, 1., 8., 1), (-0.1, -4., 9., 4)] {
                let (x, y) = (bx + dx * bw, by + dy);
                k.poly(
                    ON,
                    c,
                    &[
                        (x - w, y + w * 0.5),
                        (x - w * 0.8, y - w * 0.4),
                        (x - w * 0.1, y - w * 0.85),
                        (x + w * 0.75, y - w * 0.45),
                        (x + w, y + w * 0.4),
                        (x + w * 0.3, y + w * 0.8),
                    ],
                );
            }
        }
        "cloud" => {
            k.now = Stuff::Wool;
            for (dx, dy, w) in
                [(-0.95f32, 3f32, 7f32), (0.75, 2., 7.), (-0.45, -2., 8.), (0.25, -4., 8.5), (-0.1, 4., 9.)]
            {
                k.p(ON, E(bx + dx * bw, by + dy, w, w * 0.85, 0., 5));
            }
        }
        "moss" => {
            k.now = Stuff::Leaf;
            for i in 0..7 {
                let d = i as f32 / 3. - 1.;
                k.blade(ON, 1, (bx + d * bw * 0.8, by), (bx + d * bw * 1.15, by + 9. - d.abs() * 2.), 3.2);
            }
            k.p(ON, E(bx, by + 0.5, bw * 1.05, 4.6, 0., 1));
            for dx in [-0.6f32, 0.1, 0.7] {
                k.p(ON, M(bx + dx * bw, by, 1.8, 1.5, 0., 3));
            }
        }
        "cog" => {
            for i in 0..8 {
                let an = i as f32 * 0.785;
                k.p(RIDGE, L(bx, by - 2., 3., bx + an.cos() * 13., by - 2. + an.sin() * 13., 2.4, 1));
            }
            k.p(RIDGE, E(bx, by - 2., 10., 10., 0., 1));
            k.p(RIDGE, E(bx, by - 2., 3.6, 3.6, 0., 3));
        }
        "reed" => {
            for (dx, t) in [(-0.8f32, 15f32), (0.0, 21.), (0.7, 14.)] {
                let q = bx + dx * bw;
                let c = if k.has("chick") || k.has("heron") { 1 } else { 1 };
                k.now = Stuff::Leaf;
                k.blade(RIDGE, c, (q + 2., by + 6.), (q - 7. + dx * 5., by - t * 0.8), 2.4);
                k.now = Stuff::Smooth;
                k.limb(RIDGE, 4, &[(q, by + 5., 1.), (q + dx * 5., by - t, 0.8)]);
                k.p(RIDGE, E(q + dx * 5., by - t, 2.4, 5., dx * 14., 3));
            }
        }
        "lamp" => {
            k.p(RIDGE, L(bx, by + 5., 1.7, bx, by - 9., 1.5, 4));
            k.p(RIDGE, E(bx, by - 15., 7., 7.5, 0., 3));
            k.p(RIDGE, E(bx, by - 22.5, 4., 2., 0., 4));
            k.p(RIDGE, E(bx, by - 8., 4.4, 2., 0., 4));
        }
        "coal" => {
            let (gx, gy, gw) = if body == "imp" { (cx + 1., cy - 7., 6.) } else { (bx, by + 5., bw) };
            for (dx, w) in [(-0.6f32, 4.4f32), (0.1, 5.4), (0.7, 3.8)] {
                k.p(if body == "imp" { FACE } else { ON }, M(gx + dx * gw, gy, w, w * 0.7, 0., 4));
                k.p(if body == "imp" { FACE } else { ON }, M(gx + dx * gw, gy, w * 0.6, w * 0.42, 0., 3));
            }
        }
        "fire" => {
            for (dx, t) in [(-0.8f32, 14f32), (-0.1, 20.), (0.6, 14.)] {
                k.p(RIDGE, F(bx + dx * bw, by + 6., t, 3));
            }
        }
        "house" => {
            let by = if body == "crab" { by - 9. } else { by };
            {
                k.poly(ON, 5, &[(bx - 9., by + 4.), (bx - 9., by - 8.), (bx + 9., by - 8.), (bx + 9., by + 4.)]);
                k.poly(ON, 1, &[(bx - 13., by - 7.), (bx, by - 20.), (bx + 13., by - 7.)]);
                k.p(ON, E(bx, by - 2., 3.4, 3.6, 0., 3));
            }
        }
        "book" => {
            k.poly(ON, 1, &[(bx - 12., by + 2.), (bx - 10., by - 5.), (bx + 11., by - 5.), (bx + 9., by + 2.)]);
            k.poly(ON, 5, &[(bx - 9., by - 6.), (bx - 8., by - 10.), (bx + 10., by - 10.), (bx + 9., by - 6.)]);
            k.poly(ON, 3, &[(bx - 10., by - 11.), (bx - 8., by - 16.), (bx + 8., by - 16.), (bx + 7., by - 11.)]);
        }
        _ => return false,
    }
    true
}
