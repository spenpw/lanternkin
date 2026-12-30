//! The ground of the great desert: rippled sand, dunes too steep to climb, the cracked clay of a river that has gone, and
//! cliffs in stripes.
use super::{cloud, hash, mix, ramp, Ground, Terrain, INK, P};

/// Sand in the sun, and on the side of a ripple that has none.
const SAND: [u32; 3] = [0xd99e70, 0xe4ac7c, 0xedbb8c];
/// Layers of a cliff, from the top down.
const LAYERS: [u32; 6] = [0xd0694a, 0xc05a44, 0xe08a5a, 0xb04c40, 0xcf7450, 0xa04540];
/// How far apart the crests of the high dunes are.
const CREST: i32 = 42;

impl Ground<'_> {
    /// Long ripples, all blown the same way.
    pub(super) fn ripples(&self, x: i32, y: i32) -> u32 {
        let bend = cloud(x, y, 58) * 22.0 + (x as f32 * 0.045).sin() * 3.0;
        let row = (y + bend as i32).rem_euclid(13);
        let shade = cloud(x, y, 70);
        let base = SAND[if shade > 0.64 {
            2
        } else if shade < 0.3 {
            0
        } else {
            1
        }];
        // They come and go, so that the ground doesn't look ruled.
        let blown = cloud(x + 400, y, 38) > 0.46;
        match row {
            0 if blown => mix(base, 0xa8604a, 0.34),
            1 if blown => mix(base, 0xfff0c8, 0.34),
            _ if hash(x, y).is_multiple_of(311) => mix(base, 0x8a4a3a, 0.4),
            _ => base,
        }
    }

    /// Crest behind crest, each bright along its top and in the shade on the near side.
    pub(super) fn dune(&self, x: i32, y: i32) -> u32 {
        // A soft foot where it runs out on the flat.
        let foot = (1..=12).find(|down| self.at(x, y + down) != Terrain::Dune && y + down < self.h);
        if let Some(depth) = foot {
            let ragged = 5 + (cloud(x, 3, 11) * 6.0) as i32;
            return match depth {
                1 => 0x8f5048,
                _ if depth < ragged => 0xb4705a,
                _ if depth == ragged => 0xf6cf9c,
                _ => 0xd0906a,
            };
        }
        if self.edge(x, y, 2, Terrain::Dune) {
            return 0xfbdcae;
        }
        let sway = (x as f32 * 0.035).sin() * 9.0 + cloud(x, y / 2, 64) * 26.0;
        let row = y + sway as i32;
        let down = row.rem_euclid(CREST);
        // A crest runs out sideways now and then, and the next one takes over.
        let tall = cloud(x + row.div_euclid(CREST) * 97, row.div_euclid(CREST) * 31, 80);
        match down {
            0..=1 => 0xffe6bc,
            2..=3 => 0x9a5a50,
            _ if down < 8 + (tall * 14.0) as i32 => {
                if (x + down * 2) % 9 == 0 {
                    0xb06c58
                } else {
                    0xba7860
                }
            }
            _ => {
                let light = (down - 8) as f32 / (CREST - 8) as f32;
                let base = mix(0xd8966c, 0xf4c794, light);
                if (row + x / 5) % 7 == 0 && down % 3 == 0 {
                    mix(base, 0xb87858, 0.35)
                } else {
                    base
                }
            }
        }
    }

    /// Where the river was: plates of clay, curled a little at the edges.
    pub(super) fn cracked(&self, x: i32, y: i32) -> u32 {
        if self.edge(x, y, 2, Terrain::Sand) {
            return 0x9a7068;
        }
        const APART: i32 = 19;
        let (mut first, mut second) = ((f32::MAX, 0), f32::MAX);
        for j in -1..=1 {
            for i in -1..=1 {
                let (cx, cy) = (x.div_euclid(APART) + i, y.div_euclid(APART) + j);
                let luck = hash(cx * 7 + 3, cy * 11 + 5);
                let (mx, my) = (cx * APART + (luck % 19) as i32, cy * APART + (luck >> 7) as i32 % 19);
                let far = (((x - mx).pow(2) + (y - my).pow(2)) as f32).sqrt();
                if far < first.0 {
                    second = first.0;
                    first = (far, luck);
                } else if far < second {
                    second = far;
                }
            }
        }
        let plate = [0xc7a294, 0xcfac9c, 0xbf9a8e][(first.1 >> 14) as usize % 3];
        match second - first.0 {
            gap if gap < 1.3 => 0x8a625e,
            gap if gap < 2.7 => mix(plate, 0xfff0dc, 0.3),
            _ => plate,
        }
    }

    /// A red cliff: flat and dusty on top, and in stripes down the face of it.
    pub(super) fn mesa(&self, x: i32, y: i32) -> u32 {
        let face = (1..P).find(|down| self.at(x, y + down) != Terrain::Rock && y + down < self.h);
        if let Some(up) = face {
            let wave = (cloud(x, 5, 26) * 7.0) as i32;
            let layer = LAYERS[((up + wave) / 5).rem_euclid(6) as usize];
            let gully = (x + (hash(x / 23, y / P) % 9) as i32) % 23;
            return match (up, gully) {
                (1..=2, _) => 0x6a3038,
                (28.., _) => 0xffd0a0,
                (_, 0) => mix(layer, INK, 0.35),
                (_, 1) => ramp(layer, 3),
                _ if (up + wave) % 5 == 0 => mix(layer, INK, 0.18),
                _ => layer,
            };
        }
        let shade = cloud(x, y, 24);
        if self.edge(x, y, 2, Terrain::Rock) {
            0xffd0a0
        } else if (y + (shade * 30.0) as i32).rem_euclid(27) < 1 {
            0xc26a4c
        } else if shade > 0.66 {
            0xe08e66
        } else {
            0xd67f5a
        }
    }

    /// Steps cut into a cliff, worn in the middle.
    pub(super) fn cut_steps(&self, x: i32, y: i32) -> u32 {
        let worn = cloud(x, 9, 16);
        if self.at(x - 2, y) != Terrain::Dock || self.at(x + 2, y) != Terrain::Dock {
            return 0x7a3a3c;
        }
        match y.rem_euclid(8) {
            0 => 0xffd8a8,
            1..=4 if worn > 0.6 => 0xeaa87c,
            1..=4 => 0xe09a70,
            5 => 0xb8664c,
            _ => 0x944a40,
        }
    }

    /// Bright and green-blue: what everybody walks towards.
    pub(super) fn oasis(water: u32) -> u32 {
        mix(water, 0x28b8b0, 0.52)
    }
}
