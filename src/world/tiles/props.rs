//! Things that are drawn over the ground as sprites of their own: trees, lamps, signs, beacons.
use super::tuft;
use crate::engine::gfx::{Painter, Sprite, RES, S};
use crate::world::maps::Biome;
use crate::world::trees;

pub struct Props {
    pub tree: [Sprite; 13],
    /// Each of those as a bush, for where a tree would hide whoever walks past behind it.
    pub bush: [Sprite; 13],
    pub lamp: [Sprite; 2],
    pub sign: Sprite,
    pub item: Sprite,
    pub beacon: [Sprite; 3],
    pub crystal: Sprite,
    pub grass: Sprite,
    pub reeds: Sprite,
}

impl Props {
    pub fn new() -> Self {
        let paint = |n: i32, pal: &[u32], sh: &[S]| {
            let mut p = Painter::new(n * RES, n as f32, pal);
            p.draw(sh);
            p.finish()
        };
        use S::*;
        let lamp = |on: bool| {
            paint(
                28,
                &[0x4a3f66, if on { 0xffd86a } else { 0x6a6a8a }, 0x8a7a9a, if on { 0xfffbe0 } else { 0x8a8aa8 }],
                &[
                    E(14., 26., 3.4, 1.4, 0., 0),
                    L(14., 25., 0.9, 14., 13., 0.9, 0),
                    E(14., 13., 2.4, 1., 0., 2),
                    E(14., 8.4, 3.6, 4., 0., 1),
                    M(14., 9., 1.5, 2.2, 0., 3),
                    P(&[(9., 5.2), (14., 0.8), (19., 5.2)], 0),
                    E(14., 1., 0.9, 0.9, 0., 2),
                ],
            )
        };
        let beacon = |k: i32| {
            let mut v = vec![
                P(&[(7., 40.), (12., 26.), (28., 26.), (33., 40.)], 0),
                M(20., 30., 13., 0.5, 0., 1),
                M(20., 34.5, 13., 0.5, 0., 1),
                M(16., 32.2, 0.4, 2., 0., 1),
                M(24., 32.2, 0.4, 2., 0., 1),
                M(20., 37., 0.4, 2.2, 0., 1),
                M(12., 37., 0.4, 2.2, 0., 1),
                M(28., 37., 0.4, 2.2, 0., 1),
                E(20., 25., 11., 4., 0., 2),
                M(20., 24., 8.4, 2.3, 0., 1),
            ];
            if k > 0 {
                let o = (k - 1) as f32;
                v.extend([
                    F(15.5 - o * 0.5, 25., 13. + o * 2., 3),
                    F(25. + o * 0.5, 25., 14. - o * 2., 3),
                    F(20. + o, 25.4, 24. - o * 2., 3),
                ]);
            }
            paint(40, &[0xa89cab, 0x6a5f78, 0xc89c5a, 0xff9a3d], &v)
        };
        Props {
            tree: std::array::from_fn(trees::tree),
            bush: std::array::from_fn(trees::bush),
            lamp: [lamp(false), lamp(true)],
            sign: paint(
                20,
                &[0xd2a670, 0x7a5040],
                &[
                    L(10., 18., 1.3, 10., 11., 1.3, 1),
                    P(
                        &[
                            (2., 4.5),
                            (3.5, 3.),
                            (16.5, 3.),
                            (18., 4.5),
                            (18., 11.),
                            (16.5, 12.5),
                            (3.5, 12.5),
                            (2., 11.),
                        ],
                        0,
                    ),
                    M(10., 6., 5.4, 0.45, 0., 1),
                    M(9., 8., 4.4, 0.45, 0., 1),
                    M(10., 10., 5., 0.45, 0., 1),
                ],
            ),
            item: paint(
                16,
                &[0xd05f8a, 0xffd86a, 0xf0a0c0],
                &[
                    E(8., 10., 5., 4.4, 0., 0),
                    M(6.2, 8.6, 1.3, 0.9, -30., 2),
                    P(&[(5., 3.), (8., 4.6), (11., 3.), (10.2, 6.4), (5.8, 6.4)], 0),
                    E(8., 6.3, 2.6, 0.9, 0., 1),
                ],
            ),
            beacon: [beacon(0), beacon(1), beacon(2)],
            crystal: paint(
                22,
                &[0x8f7fe0, 0xc9b8ff, 0xf0e8ff],
                &[
                    P(&[(3., 20.), (2., 13.), (5., 8.), (8., 13.), (9., 20.)], 0),
                    P(&[(13., 20.), (14., 12.), (18., 7.), (20.5, 13.), (20., 20.)], 0),
                    P(&[(7., 20.), (7., 7.), (11., 1.5), (15., 7.), (15., 20.)], 1),
                    P(&[(8.6, 18.5), (8.6, 8.), (10.6, 4.6), (10.6, 18.5)], 2),
                ],
            ),
            grass: tuft(false, Biome::Meadow),
            reeds: tuft(true, Biome::Meadow),
        }
    }
}

impl Default for Props {
    fn default() -> Self {
        Self::new()
    }
}
