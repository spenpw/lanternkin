//! The ground of a whole map as one picture: which terrain each pixel belongs to, then its colour.
mod dunes;

use super::{cloud, detail, hash, kind, Terrain, P};
use crate::engine::gfx::{mix, ramp, Sprite, INK};
use crate::world::houses::{self, region, Region};
use crate::world::maps::{Biome, Map};

struct Ground<'a> {
    map: &'a Map,
    flags: &'a [bool],
    region: Region,
    /// The picture's size in pixels.
    w: i32,
    h: i32,
    /// The terrain of every pixel.
    terrain: Vec<Terrain>,
}

/// Two pictures of the map, alike but for the moving water and fire.
pub fn ground(map: &Map, flags: &[bool]) -> [Sprite; 2] {
    let ground = Ground::new(map, flags);
    let (w, h) = (ground.w, ground.h);
    let mut px = vec![0u32; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            px[(y * w + x) as usize] = 0xff000000 | ground.colour(x, y);
        }
    }
    let mut first = Sprite { w, h, px };
    let mut second = first.clone();
    for y in 0..h {
        for x in 0..w {
            if ground.at(x, y) == Terrain::Water {
                second.px[(y * w + x) as usize] = 0xff000000 | ground.sea(x, y, 1);
            }
        }
    }
    for (phase, sprite) in [&mut first, &mut second].into_iter().enumerate() {
        for ty in 0..map.h() {
            for tx in 0..map.w() {
                detail::detail(sprite, map, flags, tx, ty, phase as i32);
            }
        }
        houses::all(sprite, map, phase as i32, map.biome == Biome::Star && !flags[map.lit_by]);
    }
    [first, second]
}

impl<'a> Ground<'a> {
    fn new(map: &'a Map, flags: &'a [bool]) -> Self {
        let (w, h) = (map.w() * P, map.h() * P);
        let terrain = vec![Terrain::Void; (w * h) as usize];
        let mut ground = Ground { map, flags, region: region(map.biome), w, h, terrain };
        ground.lay();
        ground
    }

    /// Gives every pixel its tile's terrain, with outer corners rounded off.
    fn lay(&mut self) {
        let (map, w) = (self.map, self.w);
        for ty in 0..map.h() {
            for tx in 0..map.w() {
                let k = self.tile(tx, ty);
                let soft = |q: Terrain| matches!(q, Terrain::Grass | Terrain::Sand) && q != k;
                let near = [self.tile(tx, ty - 1), self.tile(tx, ty + 1), self.tile(tx - 1, ty), self.tile(tx + 1, ty)];
                let rounds = matches!(k, Terrain::Path | Terrain::Sand | Terrain::Water)
                    || matches!(k, Terrain::Rock | Terrain::Dune)
                        && matches!(self.map.biome, Biome::Jungle | Biome::Desert);
                for iy in 0..P {
                    for ix in 0..P {
                        let mut q = k;
                        if rounds {
                            let (a, b) = (near[if ix < 16 { 2 } else { 3 }], near[if iy < 16 { 0 } else { 1 }]);
                            if soft(a) && soft(b) {
                                let (dx, dy) =
                                    (if ix < 16 { 13 - ix } else { ix - 18 }, if iy < 16 { 13 - iy } else { iy - 18 });
                                if dx > 0 && dy > 0 && dx * dx + dy * dy > 172 {
                                    q = a;
                                }
                            }
                        }
                        self.terrain[((ty * P + iy) * w + tx * P + ix) as usize] = q;
                    }
                }
            }
        }
    }

    fn tile(&self, tx: i32, ty: i32) -> Terrain {
        let (tx, ty) = (tx.clamp(0, self.map.w() - 1), ty.clamp(0, self.map.h() - 1));
        // Lamps, reeds and the like stand on whatever surrounds them.
        match self.map.tile_in(tx, ty, self.flags) {
            'L' if self.map.biome == Biome::Tower => Terrain::Floor,
            letter => kind(letter),
        }
    }

    fn at(&self, x: i32, y: i32) -> Terrain {
        self.terrain[(y.clamp(0, self.h - 1) * self.w + x.clamp(0, self.w - 1)) as usize]
    }

    /// Whether a pixel of terrain `k` has something else within `r` pixels.
    fn edge(&self, x: i32, y: i32, r: i32, k: Terrain) -> bool {
        self.at(x, y - r) != k || self.at(x, y + r) != k || self.at(x - r, y) != k || self.at(x + r, y) != k
    }

    fn colour(&self, x: i32, y: i32) -> u32 {
        match self.at(x, y) {
            Terrain::Grass if self.map.biome == Biome::Desert => self.ripples(x, y),
            Terrain::Grass => self.grass(x, y),
            Terrain::Path => self.path(x, y),
            Terrain::Sand if self.map.biome == Biome::Desert => self.cracked(x, y),
            Terrain::Sand => self.beach(x, y),
            Terrain::Dune => self.dune(x, y),
            Terrain::Dock if self.map.biome == Biome::Jungle => self.rope_bridge(x, y),
            Terrain::Dock if self.map.biome == Biome::Desert => self.cut_steps(x, y),
            Terrain::Dock => self.dock(x, y),
            Terrain::Cave => self.cave(x, y),
            Terrain::Slab if self.map.biome == Biome::Buried => mix(self.slab(x, y), 0xe8b070, 0.62),
            Terrain::Slab => self.slab(x, y),
            Terrain::Rock if self.map.biome == Biome::Jungle => self.drop(x, y),
            Terrain::Rock if self.map.biome == Biome::Desert => self.mesa(x, y),
            Terrain::Rock | Terrain::CaveWall => self.rock(x, y),
            Terrain::Floor => self.floor(x, y),
            Terrain::Wall => self.wall(x, y),
            Terrain::Water => self.sea(x, y, 0),
            Terrain::House | Terrain::Void => self.region.grass[1],
        }
    }

    /// On a cold coast the sand is shingle, up the river it's mud, and in the jungle it's red clay. Everywhere else it stays as it is.
    fn beach(&self, x: i32, y: i32) -> u32 {
        let sand = self.sand(x, y);
        match self.map.biome {
            Biome::Strand => mix(sand, 0x8f9aa6, 0.62),
            Biome::River => mix(sand, 0x9a8a62, 0.55),
            Biome::Jungle => mix(sand, 0xa8623c, 0.6),
            _ => sand,
        }
    }

    /// The sea is grey off a cold coast, a river is slow and green, and in the jungle all water is.
    fn sea(&self, x: i32, y: i32, phase: i32) -> u32 {
        let water = self.water(x, y, phase);
        match self.map.biome {
            Biome::Strand => mix(water, 0x3f5f74, 0.45),
            Biome::River => mix(water, 0x4f7a5c, 0.38),
            Biome::Jungle => mix(water, 0x1f8a78, 0.5),
            Biome::Desert => Self::oasis(water),
            _ => water,
        }
    }

    /// Water with a foam line at the shore and small waves that move with `phase`.
    fn water(&self, x: i32, y: i32, phase: i32) -> u32 {
        if self.edge(x, y, 2, Terrain::Water) {
            return if self.at(x, y - 2) != Terrain::Water { 0x2f5f95 } else { 0xd6f2f2 };
        }
        if self.at(x, y - 7) != Terrain::Water {
            return 0x3a72ac;
        }
        if self.edge(x, y, 5, Terrain::Water) {
            return 0x8acce4;
        }
        let row = y.div_euclid(12);
        let along = (x + phase * 7 + row * 23).rem_euclid(64);
        let crest = y.rem_euclid(12) - 5 - (along - 8).abs() / 4;
        if along < 17 && crest == 0 {
            return 0x9ad6ec;
        }
        if along < 17 && crest == 1 {
            return 0x3f80ba;
        }
        if cloud(x, y, 40) > 0.62 {
            0x4588c2
        } else {
            0x4a90c8
        }
    }

    /// Lawn in three soft shades.
    fn grass(&self, x: i32, y: i32) -> u32 {
        let n = hash(x, y);
        let g = cloud(x, y, 46) + (n % 100) as f32 * 0.0012;
        // Land casts a soft lip where it meets something lower.
        if g > 0.66 {
            self.region.grass[2]
        } else if g < 0.30 {
            self.region.grass[0]
        } else {
            self.region.grass[1]
        }
    }

    /// Trodden earth with a darker edge.
    fn path(&self, x: i32, y: i32) -> u32 {
        let n = hash(x, y);
        if self.edge(x, y, 2, Terrain::Path) {
            mix(self.region.path[0], INK, 0.22)
        } else if self.at(x, y - 5) != Terrain::Path {
            mix(self.region.path[0], INK, 0.05)
        } else if n.is_multiple_of(211) {
            ramp(self.region.path[2], 3)
        } else {
            let g = cloud(x, y, 22);
            if g > 0.7 {
                self.region.path[2]
            } else if g < 0.25 {
                self.region.path[0]
            } else {
                self.region.path[1]
            }
        }
    }

    /// Rippled sand with a shell or two.
    fn sand(&self, x: i32, y: i32) -> u32 {
        let n = hash(x, y);
        if self.edge(x, y, 2, Terrain::Sand) {
            0xd9b97c
        } else {
            let r = (y + (cloud(x, 7, 30) * 10.0) as i32).rem_euclid(15);
            if r == 0 && cloud(x, y, 26) > 0.5 {
                0xe4c98e
            } else if n.is_multiple_of(173) {
                0xfff4d0
            } else if n.is_multiple_of(197) {
                0xdcc08a
            } else {
                0xf0d8a0
            }
        }
    }

    /// Planks over water.
    fn dock(&self, x: i32, y: i32) -> u32 {
        let n = hash(x, y);
        let b = y / 11;
        if y % 11 == 0 {
            0x5f4030
        } else if y % 11 == 1 {
            0xcfa074
        } else if n.is_multiple_of(9) && y % 3 == 0 {
            0x9c6f4c
        } else if (x + b * 37) % 64 == 0 {
            0x6d4a35
        } else {
            [0xb0825a, 0xb88a62, 0xa97b54][(hash(b, 3) % 3) as usize]
        }
    }

    /// The dock tiles in a row from this one, on both sides of it, this way and that. Four are as good as any number.
    fn run_of_dock(&self, (tx, ty): (i32, i32), (dx, dy): (i32, i32)) -> i32 {
        let along =
            |way: i32| (1..4).take_while(|i| self.tile(tx + dx * i * way, ty + dy * i * way) == Terrain::Dock).count();
        1 + along(1) as i32 + along(-1) as i32
    }

    /// Slats with rope along the open sides. They lie across whichever way the bridge goes, and a wide deck is laid like any other.
    fn rope_bridge(&self, x: i32, y: i32) -> u32 {
        let open = |r: i32| {
            [(0, -r), (0, r), (-r, 0), (r, 0)].iter().any(|(dx, dy)| {
                let near = self.at(x + dx, y + dy);
                matches!(near, Terrain::Rock | Terrain::Water)
            })
        };
        let tile = (x / P, y / P);
        let (wide, tall) = (self.run_of_dock(tile, (1, 0)), self.run_of_dock(tile, (0, 1)));
        let (along, across) = if tall <= 2 && wide > tall { (x, y) } else { (y, x) };
        // Two strands of rope, twisted, with a dark line on either side of them.
        if open(1) || open(5) && !open(4) {
            return mix(0x5f4030, INK, 0.45);
        }
        if open(4) {
            return if (x + y) % 6 < 2 { 0xb08a4c } else { 0xf0d490 };
        }
        let slat = along.div_euclid(8);
        let wood = [0xc08a58, 0xb47e4e, 0xca9664][(hash(slat, 3) % 3) as usize];
        match along.rem_euclid(8) {
            0 => 0x4a3028,
            1 => ramp(wood, 3),
            7 => ramp(wood, 1),
            _ if (across + slat * 5) % 32 == 6 => ramp(wood, 0),
            _ => wood,
        }
    }

    /// Where the ground stops. Right under a ledge there's a bank with roots in it, and then only the tops of trees, a long
    /// way down and rather blue.
    fn drop(&self, x: i32, y: i32) -> u32 {
        let above = (1..=26).find(|up| self.at(x, y - up) != Terrain::Rock && y >= *up);
        if let Some(depth) = above {
            let over = self.at(x, y - depth);
            if over == Terrain::Dock {
                // Under a deck: its beam, posts, and shade below.
                return match depth {
                    1..=2 => 0x3a2630,
                    3..=7 => 0x8a5c3c,
                    8 => 0x3a2630,
                    _ if depth < 20 && (x % 64 - 8).abs() < 4 => 0x5a3c34,
                    _ => mix(self.treetops(x, y), 0x0a1c30, 0.42 - depth as f32 * 0.012),
                };
            }
            let ragged = 15 + (hash(x / 5, y / P) % 7) as i32;
            if depth <= 2 {
                return mix(self.region.grass[0], INK, 0.45);
            }
            if depth < ragged {
                let root = (x + (cloud(x, y, 9) * 6.0) as i32).rem_euclid(13) < 2;
                let earth = if root { 0xc08a62 } else { 0x7a4438 };
                return mix(earth, 0x241a38, depth as f32 / 34.0);
            }
            return mix(self.treetops(x, y), 0x0a1c30, 0.5 - depth as f32 * 0.013);
        }
        if self.edge(x, y, 2, Terrain::Rock) {
            return 0x123040;
        }
        self.treetops(x, y)
    }

    /// Crowns seen from above, in a haze.
    fn treetops(&self, x: i32, y: i32) -> u32 {
        const APART: i32 = 26;
        let mut best = (f32::MAX, 0.0, 0);
        for j in -1..=1 {
            for i in -1..=1 {
                let (cx, cy) = (x.div_euclid(APART) + i, y.div_euclid(APART) + j);
                let luck = hash(cx * 3 + 1, cy * 5 + 2);
                let (mx, my) = (cx * APART + 6 + (luck % 14) as i32, cy * APART + 6 + (luck >> 6) as i32 % 14);
                let (dx, dy) = ((x - mx) as f32, (y - my) as f32 * 1.15);
                let far = (dx * dx + dy * dy).sqrt() + (hash(x / 3, y / 3) % 4) as f32;
                if far < best.0 {
                    best = (far, -dx - dy, luck);
                }
            }
        }
        let (far, light, luck) = best;
        let crown = [0x24606a, 0x2a6a6e, 0x1f5862][(luck >> 12) as usize % 3];
        if far > 15.5 {
            0x123c50
        } else if light > 9.0 {
            mix(crown, 0x7ab8a0, 0.32)
        } else if light < -8.0 {
            mix(crown, 0x123c50, 0.45)
        } else {
            crown
        }
    }

    /// Bare cave floor.
    fn cave(&self, x: i32, y: i32) -> u32 {
        let n = hash(x, y);
        let g = cloud(x, y, 34);
        if self.map.biome == Biome::Deep {
            // Fine sand, in long ripples.
            let ripple = (y + (cloud(x, y, 26) * 14.0) as i32).rem_euclid(13);
            return match (n % 173, ripple) {
                (0, _) => 0xf2dcc8,
                (_, 0) => self.region.grass[0],
                (_, 1) => self.region.grass[2],
                _ => self.region.grass[1],
            };
        }
        if n.is_multiple_of(149) {
            0x9a8fa8
        } else if g > 0.68 {
            0x877a9a
        } else if g < 0.28 {
            0x766a8a
        } else {
            0x7f7492
        }
    }

    /// Fitted flagstones, one or two to a tile, chipped at the corners and swept clean.
    fn slab(&self, x: i32, y: i32) -> u32 {
        let n = hash(x, y);
        let tx = x / P;
        let ty = y / P;
        let iy = y % P;
        let split = hash(tx * 7, ty * 5) % 4;
        let (ix, sx, sy, sw, sh) = (
            x % P,
            x % P % if split == 1 { 16 } else { P },
            iy % if split == 2 { 16 } else { P },
            if split == 1 { 16 } else { P },
            if split == 2 { 16 } else { P },
        );
        let id = hash(tx * 2 + ix / sw, ty * 2 + iy / sh);
        let base = [0x8a82a0, 0x928aa8, 0x857d9a, 0x8e86a2][(id % 4) as usize];
        let edge = sx.min(sy).min(sw - 1 - sx).min(sh - 1 - sy);
        let corner = sx.min(sw - 1 - sx) + sy.min(sh - 1 - sy);
        if self.edge(x, y, 2, Terrain::Slab) {
            0x4f4668
        } else if edge == 0 || corner < 3 {
            0x5d5476
        } else if sy == 1 || sx == 1 {
            0xa8a0ba
        } else if sy == sh - 2 || sx == sw - 2 {
            0x766d8c
        } else if cloud(x, y, 9) > 0.86 {
            ramp(base, 1)
        } else if n.is_multiple_of(97) {
            0xa49cb6
        } else {
            base
        }
    }

    /// Rock seen from above, or its cliff face where the ground below is open.
    fn rock(&self, x: i32, y: i32) -> u32 {
        let k = self.at(x, y);
        let tx = x / P;
        let ty = y / P;
        let iy = y % P;
        let (top, side) = match (k, self.map.biome) {
            (_, Biome::Deep) => (0x3a5478, 0xa8687a),
            (_, Biome::Buried) => (0x5a3838, 0xc08458),
            (Terrain::CaveWall, _) => (0x4a4260, 0x635878),
            (_, Biome::Ash) => (0x4f4048, 0x7a4a44),
            (_, Biome::Foundry) => (0x7a6458, 0x8f5a42),
            (_, Biome::Fell) => (0x8f94a0, 0x6f7288),
            (_, Biome::Snow) => (0xb4c6dc, 0x7f98ba),
            (_, Biome::Strand) => (0x8d939c, 0x646c7c),
            _ => (0xa58f86, 0x7f6a6a),
        };
        if self.tile(tx, ty + 1) != k && ty + 1 < self.map.h() {
            // Cliff face: courses of rounded stones under a bright lip.
            if iy < 5 {
                if iy < 2 {
                    ramp(top, 3)
                } else {
                    ramp(top, 2)
                }
            } else if iy == 5 || iy > 29 {
                ramp(side, 0)
            } else {
                let row = (iy - 6) / 8;
                let bx = (x + row * 9 + (hash(row, ty) % 7) as i32).rem_euclid(18);
                let by = (iy - 6) % 8;
                if bx == 0 || by == 7 {
                    ramp(side, 0)
                } else if by == 0 || bx == 1 {
                    ramp(side, 3)
                } else if by > 4 || bx > 14 {
                    ramp(side, 1)
                } else {
                    side
                }
            }
        } else {
            let g = cloud(x, y, 20);
            if self.edge(x, y, 2, k) {
                ramp(top, 3)
            } else if g > 0.72 {
                mix(top, 0xffffff, 0.06)
            } else if g < 0.26 {
                mix(top, INK, 0.12)
            } else {
                top
            }
        }
    }

    /// Floorboards indoors.
    fn floor(&self, x: i32, y: i32) -> u32 {
        let n = hash(x, y);
        let b = y / 11;
        if y % 11 == 0 || (x + b * 29) % 58 == 0 {
            0xa07048
        } else if y % 11 == 1 {
            0xdcae80
        } else if n.is_multiple_of(7) && (y + b) % 4 == 0 {
            0xc28f62
        } else {
            [0xcb996a, 0xd0a072, 0xc69464][(hash(b, (x + b * 29) / 58) % 3) as usize]
        }
    }

    /// Papered wall over panelling, or the dark top of a wall.
    fn wall(&self, x: i32, y: i32) -> u32 {
        let tx = x / P;
        let ty = y / P;
        let iy = y % P;
        if self.tile(tx, ty + 1) != Terrain::Wall && ty + 1 < self.map.h() {
            if iy < 3 {
                0x5a3f4a
            } else if iy == 3 {
                0xd4bd92
            } else if iy == 21 {
                0xc49068
            } else if iy == 22 {
                0x7a4e3a
            } else if iy > 22 {
                if x % 11 == 0 {
                    0x8a5f48
                } else if x % 11 == 1 {
                    0xbd8a62
                } else if iy > 29 {
                    0x7a4e3a
                } else {
                    0xa87450
                }
            } else if x % 16 < 2 {
                0xe8d4aa
            } else if (x % 16 - 8).abs() + (iy % 12 - 6).abs() < 2 {
                0xe0c490
            } else {
                0xf2e2bc
            }
        } else {
            0x3a2f48
        }
    }
}
