//! Tails.
use super::*;

pub(super) fn tails(k: &mut Kit, at: &Spots, name: &str) -> bool {
    let At { tx, ty, .. } = at.at;
    match name {
        "thin" => k.limb(
            TAIL,
            0,
            &[
                (tx + 5., ty, 2.8),
                (tx - 4., ty - 2., 2.4),
                (tx - 8., ty - 10., 2.1),
                (tx - 4., ty - 18., 1.9),
                (tx - 7., ty - 23., 1.1),
            ],
        ),
        "bush" => {
            k.now = Stuff::Fur;
            k.limb(
                TAIL,
                0,
                &[
                    (tx + 5., ty, 3.),
                    (tx - 2., ty - 3., 5.4),
                    (tx - 6., ty - 11., 7.4),
                    (tx - 6., ty - 19., 6.),
                    (tx - 2., ty - 27., 1.4),
                ],
            );
            k.p(TAIL, M(tx - 4., ty - 24., 9., 6.5, -10., 2));
        }
        "brush" => {
            k.now = Stuff::Fur;
            k.limb(
                TAIL,
                1,
                &[
                    (tx + 5., ty, 3.),
                    (tx - 3., ty - 3., 6.),
                    (tx - 8., ty - 11., 8.),
                    (tx - 7., ty - 21., 6.),
                    (tx - 1., ty - 30., 1.2),
                ],
            );
            k.p(TAIL, M(tx - 4., ty - 26., 9., 6.5, -10., 3));
        }
        "fan" => {
            for (i, (dx, dy)) in [(-14., -19.), (-19., -11.), (-20., -2.), (-16., 7.)].into_iter().enumerate() {
                k.now = Stuff::Feather;
                k.blade(TAIL, if i % 2 == 0 { 1 } else { 0 }, (tx + 4., ty - 1.), (tx + dx, ty + dy), 4.6);
                let e = (tx + dx * 0.78, ty + dy * 0.78);
                k.p(TAIL, M(e.0, e.1, 2.2, 2.2, 0., 3));
            }
        }
        "fluke" => {
            for (dx, dy, w) in [(-17., -19., 5.), (-13., -7., 3.6), (-13., 8., 3.6), (-16., 19., 5.)] {
                k.blade(TAIL, 1, (tx + 3., ty), (tx + dx, ty + dy), w);
            }
        }
        "burn" => {
            k.limb(TAIL, 0, &[(tx + 5., ty, 3.4), (tx - 3., ty - 3., 2.8), (tx - 6., ty - 9., 2.2)]);
            k.p(TAIL, F(tx - 6., ty - 6., 21., 3));
        }
        "leaf" => {
            k.now = Stuff::Leaf;
            k.limb(TAIL, 1, &[(tx + 5., ty, 2.), (tx - 2., ty - 6., 1.6), (tx - 4., ty - 11., 1.2)]);
            k.blade(TAIL, 1, (tx - 4., ty - 9.), (tx - 12., ty - 27.), 5.4);
            k.blade(TAIL, 4, (tx - 3., ty - 8.), (tx - 17., ty - 13.), 4.);
        }
        "club" => {
            k.limb(TAIL, 0, &[(tx + 6., ty, 5.), (tx - 2., ty - 1., 4.), (tx - 6., ty - 7., 3.4)]);
            k.p(TAIL, E(tx - 7., ty - 12., 7., 6.5, 0., 1));
            for (a, b) in [(-15., -17.), (-7., -22.), (1., -17.)] {
                k.poly(TAIL, 5, &[(tx - 9., ty - 13.), (tx + a, ty + b), (tx - 4., ty - 13.)]);
            }
        }
        "orb" => {
            k.p(TAIL, L(tx + 4., ty, 1.9, tx - 4., ty - 9., 1.5, 0));
            k.p(TAIL, L(tx - 4., ty - 9., 1.5, tx - 2., ty - 18., 1.3, 0));
            k.p(TAIL, E(tx - 2., ty - 21., 4.4, 4.4, 0., 3));
        }
        "curl" => k.limb(
            TAIL,
            1,
            &[
                (tx + 5., ty, 3.2),
                (tx - 5., ty + 1., 3.),
                (tx - 10., ty - 6., 2.7),
                (tx - 6., ty - 13., 2.4),
                (tx, ty - 10., 2.),
                (tx - 3., ty - 6., 1.4),
            ],
        ),
        "bolt" => k.poly(
            TAIL,
            3,
            &[
                (tx + 5., ty + 2.),
                (tx - 4., ty - 7.),
                (tx, ty - 9.),
                (tx - 9., ty - 24.),
                (tx + 5., ty - 11.),
                (tx + 1., ty - 8.),
            ],
        ),
        "sting" => {
            k.limb(
                TAIL,
                0,
                &[
                    (tx + 5., ty, 4.4),
                    (tx - 4., ty - 4., 3.8),
                    (tx - 8., ty - 14., 3.4),
                    (tx - 3., ty - 24., 3.),
                    (tx + 5., ty - 27., 2.4),
                ],
            );
            k.poly(
                TAIL,
                3,
                &[
                    (tx + 4., ty - 30.),
                    (tx + 12., ty - 29.),
                    (tx + 16., ty - 21.),
                    (tx + 8., ty - 24.),
                    (tx + 4., ty - 24.),
                ],
            );
        }
        "plume" => {
            for (i, (dx, dy)) in [(-10., -34.), (-19., -24.), (-24., -11.), (-22., 2.)].into_iter().enumerate() {
                k.now = Stuff::Feather;
                k.blade(BEHIND, if i % 2 == 0 { 1 } else { 0 }, (tx + 5., ty), (tx + dx, ty + dy), 5.4);
                let e = (tx + dx * 0.8, ty + dy * 0.8);
                k.p(BEHIND, M(e.0, e.1, 3.4, 3.4, 0., 3));
                k.p(BEHIND, M(e.0, e.1, 1.7, 1.7, 0., 4));
            }
        }
        _ => return false,
    }
    true
}
