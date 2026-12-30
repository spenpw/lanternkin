//! Whole buildings, foliage and regional colours. A building is drawn in one piece over the
//! block of roof and wall tiles that marks it on the map, so no two towns look alike.
use crate::engine::gfx::{mix, ramp, Sprite, INK, RES};
use crate::world::maps::{Biome, Entity, Map, MAPS};
use crate::world::tiles::{blob, block, cloud, hash, put, rect, P};

/// Regional colours: grass dark, mid, light; tuft dark, tuft tip; tall grass dark, body, tip, seed; tree kinds.
pub struct Region {
    pub grass: [u32; 3],
    pub tuft: [u32; 2],
    pub tall: [u32; 4],
    pub trees: [usize; 2],
    pub path: [u32; 3],
}

pub fn region(biome: Biome) -> Region {
    let path = [0xd4aa78, 0xdcb482, 0xe3bd8c];
    match biome {
        Biome::Forest => Region {
            grass: [0x4f8a5a, 0x589662, 0x64a26a],
            tuft: [0x3f7450, 0x7fbc78],
            tall: [0x24624a, 0x337a54, 0x5fae68, 0xd8f0a0],
            trees: [0, 2],
            path: [0xa88460, 0xb4906a, 0xbe9a74],
        },
        Biome::Fell => Region {
            grass: [0x8a9a68, 0x96a672, 0xa4b27c],
            tuft: [0x748552, 0xc4cc8c],
            tall: [0x7a7a48, 0x98985a, 0xc8c078, 0xb088c8],
            trees: [2, 2],
            path: [0xaaa090, 0xb6ac9a, 0xc2b8a6],
        },
        Biome::Snow => Region {
            grass: [0xd4e0f0, 0xe2ecf6, 0xf0f6fc],
            tuft: [0xb0c4de, 0xffffff],
            tall: [0x7a9ab4, 0x9ab8cc, 0xe8f4fc, 0xffffff],
            trees: [6, 6],
            path: [0xb8c4d8, 0xc4d0e0, 0xd0dcea],
        },
        Biome::Ash => Region {
            grass: [0x5f545c, 0x6a5e66, 0x766a70],
            tuft: [0x4a4048, 0x94868a],
            tall: [0x5a3038, 0x8a4038, 0xe0703a, 0xffc050],
            trees: [4, 4],
            path: [0x857278, 0x907c80, 0x9c888a],
        },
        Biome::Flats => Region {
            grass: [0xc4b064, 0xd0bc6e, 0xdcc87c],
            tuft: [0xa8944c, 0xf0e09c],
            tall: [0x9a8238, 0xc0a448, 0xf0dc80, 0xffffff],
            trees: [4, 0],
            path: [0xb89c74, 0xc4a87e, 0xd0b48a],
        },
        Biome::Orchard => Region {
            grass: [0x7cba5c, 0x88c666, 0x96d072],
            tuft: [0x62a04c, 0xb4e48a],
            tall: [0x3f8a4a, 0x57a858, 0x94d874, 0xff9ab0],
            trees: [5, 0],
            path,
        },
        Biome::Night => Region {
            grass: [0x3f4a72, 0x485480, 0x525f8c],
            tuft: [0x343e64, 0x7a86b8],
            tall: [0x33305e, 0x4a4480, 0x8a78c0, 0xffe08a],
            trees: [4, 7],
            path: [0x6a6488, 0x746e94, 0x807aa0],
        },
        Biome::Foundry => Region {
            grass: [0x74685c, 0x807466, 0x8c8070],
            tuft: [0x5f5448, 0xa89a84],
            tall: [0x5f5030, 0x8a7440, 0xc8a858, 0x8ff0e8],
            trees: [4, 4],
            path: [0x8a8a94, 0x9696a0, 0xa2a2ac],
        },
        Biome::Deep => Region {
            grass: [0xb4b094, 0xc0bb9c, 0xccc6a6],
            tuft: [0x8fa088, 0xe0d8b8],
            tall: [0x1f6a58, 0x2f8f6c, 0x6cc88a, 0xf08a8a],
            trees: [0, 2],
            path: [0x8a8478, 0x969082, 0xa49e8e],
        },
        Biome::Star => Region {
            grass: [0x4a3f6e, 0x55497c, 0x60548a],
            tuft: [0x3a3058, 0x9084c0],
            tall: [0x3a2f68, 0x5f4f9a, 0xa890e8, 0xfff0a0],
            trees: [7, 7],
            path: [0x7a6e98, 0x867aa4, 0x9286b0],
        },
        Biome::Shore => Region {
            grass: [0x6fb56a, 0x7cc074, 0x88ca7e],
            tuft: [0x58a05c, 0xa8dc90],
            tall: [0x3f8a56, 0x56a666, 0x90d080, 0xf6d877],
            trees: [0, 3],
            path,
        },
        Biome::Strand => Region {
            grass: [0x9db3a4, 0xa9bfae, 0xb7cbb8],
            tuft: [0x7f9a8c, 0xdcebdc],
            tall: [0x4f7370, 0x6b918a, 0xb4cfc0, 0xf4f8ff],
            trees: [2, 4],
            path: [0xa9a097, 0xb5aca2, 0xc1b9ae],
        },
        Biome::River => Region {
            grass: [0x86a35c, 0x92ae64, 0x9fba6e],
            tuft: [0x6c8a4a, 0xcfdc90],
            tall: [0x5d7440, 0x8a9148, 0xcdb968, 0x8a5636],
            trees: [8, 0],
            path: [0xb09a78, 0xbca684, 0xc8b290],
        },
        Biome::Jungle => Region {
            grass: [0x3f8f58, 0x499c5e, 0x57aa66],
            tuft: [0x2f7650, 0x9ade7a],
            tall: [0x14564a, 0x1f7356, 0x4fb668, 0xff7ab0],
            trees: [9, 10],
            path: [0xb8714e, 0xc47d56, 0xd08c62],
        },
        Biome::Desert => Region {
            grass: [0xd99e70, 0xe4ac7c, 0xedbb8c],
            tuft: [0xa87a58, 0xd8c08a],
            tall: [0x5f7a6a, 0x86a084, 0xc8d4a4, 0xe8829a],
            trees: [11, 12],
            path: [0xf2dcb0, 0xf8e6c0, 0xfdf0d0],
        },
        Biome::Marsh => Region {
            grass: [0x5a8a6c, 0x649676, 0x70a282],
            tuft: [0x4a765c, 0x94bc94],
            tall: [0x2f6656, 0x458068, 0x80b490, 0xd8c8f0],
            trees: [4, 0],
            path,
        },
        _ => Region {
            grass: [0x6aaa69, 0x72b26c, 0x7bbb71],
            tuft: [0x559a5e, 0x93cf82],
            tall: [0x2f7a50, 0x419660, 0x74c474, 0xf6d877],
            trees: [0, 1],
            path,
        },
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Thatch,
    Log,
    Brick,
    Clap,
}

/// Draws every building on the map.
/// With `empty`, nobody is home: no smoke, and no light in any window.
pub fn all(sprite: &mut Sprite, m: &Map, phase: i32, empty: bool) {
    for house in on(m, phase, empty) {
        house.draw(sprite);
    }
}

/// The middle of every window and porch lamp on the map. A tile is 16 across.
pub fn windows(m: &Map) -> Vec<(i32, i32)> {
    let lights = |house: House| {
        let lamp = (house.x + house.door + 21, house.foot - 28);
        let panes = house.panes().into_iter().map(move |x| (x + 10, house.wall_top + 27));
        panes.chain([lamp]).map(|(x, y)| (x / RES, y / RES))
    };
    on(m, 0, false).into_iter().flat_map(lights).collect()
}

/// Finds every building on the map.
fn on(m: &Map, phase: i32, empty: bool) -> Vec<House> {
    let mut houses = vec![];
    for ty in 0..m.h() {
        for tx in 0..m.w() {
            let r = |x: i32, y: i32| m.tile(x, y) == 'R';
            if !r(tx, ty) || r(tx - 1, ty) || r(tx, ty - 1) {
                continue;
            }
            let mut w = 1;
            while r(tx + w, ty) {
                w += 1;
            }
            let mut h = 1;
            while r(tx, ty + h) {
                h += 1;
            }
            let mut walls = 0;
            while "WwD".contains(m.tile(tx, ty + h + walls)) {
                walls += 1;
            }
            let style = match m.roof {
                0xc65a45 => Style::Thatch,
                0x4f9a68 => Style::Log,
                0xd98a3f => Style::Brick,
                _ => Style::Clap,
            };
            // Hearth-houses get the sign and the awning.
            let door = (0..w).find(|i| m.tile(tx + i, ty + h + walls - 1) == 'D').unwrap_or(w / 2);
            let hearth = |map: &usize| MAPS[*map].all().any(|e| matches!(e, Entity::Host(_) | Entity::Starter(_)));
            let inn = matches!(m.ent(tx + door, ty + h + walls - 1), Some(Entity::Warp(to, ..)) if hearth(to));
            let (y, wall_top) = (ty * P, (ty + h) * P);
            houses.push(House {
                x: tx * P,
                y,
                w: w * P,
                wall_top,
                foot: wall_top + walls * P,
                eave: wall_top + 3,
                door: door * P + P / 2,
                style,
                inn,
                roof: m.roof,
                trim: style.trim(),
                phase,
                empty,
            });
        }
    }
    houses
}

fn shingle(style: Style, base: u32, x: i32, y: i32) -> u32 {
    match style {
        Style::Thatch => {
            let band = (y + (cloud(x, 3, 13) * 5.0) as i32).rem_euclid(17);
            let straw = hash(x, (y + (hash(x, 1) % 9) as i32) / 9) % 7;
            let c = [0xc79a4e, 0xd6ab5c, 0xb98a44, 0xe0b968, 0xcfa354, 0xd9b062, 0xa97c3c][straw as usize];
            if band < 2 {
                mix(c, INK, 0.38)
            } else if band < 5 {
                mix(c, 0xfff0b8, 0.22)
            } else {
                c
            }
        }
        Style::Log => {
            let row = y.div_euclid(9);
            let q = x + (hash(row, 5) % 13) as i32;
            let gx = q.rem_euclid(14);
            let h = hash(q.div_euclid(14), row);
            let c = [0x5f8a4e, 0x54805a, 0x6c955a, 0x4c7650][(h % 4) as usize];
            let c = if h.is_multiple_of(6) { 0x8fae58 } else { c };
            let end = 7 + (h % 3) as i32 / 2;
            if y.rem_euclid(9) >= end || gx == 0 {
                ramp(c, 0)
            } else if y.rem_euclid(9) == 0 {
                ramp(c, 1)
            } else if y.rem_euclid(9) < 3 {
                ramp(c, 3)
            } else {
                c
            }
        }
        Style::Brick => {
            // Barrel tiles in long columns.
            let gx = x.rem_euclid(10);
            let row = (y + (x.div_euclid(10) & 1) * 4).rem_euclid(12);
            let c = if hash(x.div_euclid(10), (y + (x.div_euclid(10) & 1) * 4).div_euclid(12)).is_multiple_of(5) {
                mix(base, 0x8a3a2a, 0.35)
            } else {
                base
            };
            if gx == 0 || row == 11 {
                ramp(c, 0)
            } else if gx < 3 {
                ramp(c, 1)
            } else if (4..6).contains(&gx) || row == 0 {
                ramp(c, 3)
            } else {
                c
            }
        }
        Style::Clap => {
            let row = y.div_euclid(8);
            let q = x + row * 7;
            let c = [base, mix(base, 0x2f3f66, 0.22), mix(base, 0x9fc0e0, 0.18)]
                [(hash(q.div_euclid(13), row) % 3) as usize];
            if y.rem_euclid(8) == 7 || q.rem_euclid(13) == 0 {
                ramp(c, 0)
            } else if y.rem_euclid(8) == 0 || q.rem_euclid(13) == 1 {
                ramp(c, 3)
            } else {
                c
            }
        }
    }
}

fn wall(style: Style, x: i32, y: i32, wy: i32) -> u32 {
    match style {
        Style::Thatch => {
            let g = cloud(x, y, 12);
            if g > 0.72 {
                0xfaeed4
            } else if g < 0.22 {
                0xead8b4
            } else {
                0xf4e6c6
            }
        }
        Style::Log => {
            let r = wy.rem_euclid(11);
            let c = [0x9a6e48, 0xa67850, 0x8f6440][(hash(wy.div_euclid(11), 3) % 3) as usize];
            if r == 10 {
                0x4f3428
            } else if r == 0 {
                ramp(c, 3)
            } else if r < 3 {
                mix(c, 0xfff0b8, 0.14)
            } else if r > 7 {
                ramp(c, 1)
            } else if hash(x / 7, y).is_multiple_of(6) {
                mix(c, INK, 0.14)
            } else {
                c
            }
        }
        Style::Brick => {
            let row = wy.div_euclid(7);
            let q = x + (row & 1) * 7;
            let c = [0xb8624a, 0xc26e52, 0xa85644, 0xcc7c5c][(hash(q.div_euclid(14), row) % 4) as usize];
            if wy.rem_euclid(7) == 6 || q.rem_euclid(14) == 0 {
                0xd8b89c
            } else if wy.rem_euclid(7) == 0 {
                ramp(c, 3)
            } else {
                c
            }
        }
        Style::Clap => {
            let r = wy.rem_euclid(8);
            let c = if hash(wy.div_euclid(8), 9).is_multiple_of(3) { 0xe8eef0 } else { 0xf2f5f2 };
            if r == 7 {
                0xa8b8c4
            } else if r == 0 {
                0xffffff
            } else {
                c
            }
        }
    }
}

fn window(sprite: &mut Sprite, x: i32, y: i32, w: i32, h: i32, frame: u32, shutter: Option<u32>) {
    if let Some(c) = shutter {
        for sx in [x - 9, x + w + 1] {
            block(sprite, sx, y - 1, 8, h + 2, c);
            for k in 0..(h - 2) / 4 {
                rect(sprite, sx + 2, y + 2 + k * 4, 4, 1, ramp(c, 0));
            }
        }
    }
    rect(sprite, x - 1, y - 1, w + 2, h + 2, mix(frame, INK, 0.7));
    rect(sprite, x, y, w, h, frame);
    for yy in 2..h - 2 {
        for xx in 2..w - 2 {
            let c = if xx + yy < w / 2 {
                0xfff6cc
            } else if yy > h * 3 / 5 {
                0xffc95e
            } else {
                0xffdc82
            };
            put(sprite, x + xx, y + yy, c);
        }
    }
    rect(sprite, x + w / 2 - 1, y + 1, 2, h - 2, frame);
    rect(sprite, x + 1, y + h / 2 - 1, w - 2, 2, frame);
    rect(sprite, x - 2, y + h, w + 4, 3, ramp(frame, 3));
    rect(sprite, x - 2, y + h + 3, w + 4, 1, mix(frame, INK, 0.6));
}

fn planter(sprite: &mut Sprite, x: i32, y: i32, w: i32, seed: i32) {
    block(sprite, x, y, w, 7, 0x9a5a40);
    for i in 0..w / 4 {
        let h = hash(seed + i, 4);
        blob(sprite, x + 2 + i * 4, y - 1 - (h % 2) as i32, 2, 2, 0x4f9a5c);
        if !h.is_multiple_of(3) {
            rect(
                sprite,
                x + 1 + i * 4,
                y - 4 - (h % 3) as i32,
                3,
                3,
                [0xf6a5c0, 0xfff2a0, 0xe8584f][(h >> 4) as usize % 3],
            );
        }
    }
}

/// A beam between two points.
fn beam(sprite: &mut Sprite, a: (i32, i32), b: (i32, i32), w: i32, c: u32) {
    let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).max(1);
    for pass in 0..2 {
        for i in 0..=n {
            let (x, y) = (a.0 + (b.0 - a.0) * i / n, a.1 + (b.1 - a.1) * i / n);
            if pass == 0 {
                rect(sprite, x - 1, y - 1, w + 2, w + 2, mix(c, INK, 0.62));
            } else {
                rect(sprite, x, y, w, w, c);
                put(sprite, x, y, ramp(c, 3));
            }
        }
    }
}

/// One building, measured in pixels of the map's picture.
struct House {
    x: i32,
    y: i32,
    w: i32,
    /// Where the front wall starts below the roof tiles, and where it meets the ground.
    wall_top: i32,
    foot: i32,
    /// The lower edge of the roof, a little over the wall.
    eave: i32,
    /// The middle of the door, from the left wall.
    door: i32,
    style: Style,
    inn: bool,
    roof: u32,
    trim: u32,
    phase: i32,
    empty: bool,
}

impl Style {
    /// The colour of its beams and boards.
    fn trim(self) -> u32 {
        match self {
            Style::Thatch => 0x7a4e36,
            Style::Log => 0x6d4630,
            Style::Brick => 0xe0c8a8,
            Style::Clap => 0x4a7098,
        }
    }
}

impl House {
    /// Paints it from the back to the front.
    fn draw(&self, sprite: &mut Sprite) {
        self.shadow(sprite);
        self.chimney(sprite);
        self.walls(sprite);
        self.framing(sprite);
        self.footing(sprite);
        self.windows(sprite);
        self.roof(sprite);
        self.gable(sprite);
        self.door(sprite);
        if self.inn {
            self.inn_sign(sprite);
        }
        if self.empty {
            self.lights_out(sprite);
        }
        self.ivy(sprite);
        self.leaning(sprite);
    }

    /// Shadow on the lawn.
    fn shadow(&self, sprite: &mut Sprite) {
        let &House { x, w, foot, .. } = self;
        for yy in 0..10 {
            for xx in 0..w + 14 {
                let (px, py) = (x + xx, foot - 2 + yy);
                if px < sprite.w && py < sprite.h && px >= 0 && yy < 8 - (xx < 4) as i32 * 3 {
                    let c = sprite.px[(py * sprite.w + px) as usize];
                    put(sprite, px, py, mix(c & 0xffffff, 0x1f2a48, 0.24));
                }
            }
        }
    }

    /// Chimney behind the ridge, smoking when somebody is home.
    fn chimney(&self, sprite: &mut Sprite) {
        let &House { x, y, w, door, style, phase, empty, .. } = self;
        let cx = if door > w / 2 { x + 22 } else { x + w - 40 };
        let stone = match style {
            Style::Brick => 0xa85644,
            Style::Clap => 0xc8d0d8,
            _ => 0x948a98,
        };
        rect(sprite, cx - 1, y - 27, 20, 50, mix(stone, INK, 0.7));
        for yy in 0..48 {
            for xx in 0..18 {
                let row = yy / 6;
                let q = xx + (row & 1) * 4;
                let c = [stone, ramp(stone, 1), mix(stone, 0xffffff, 0.12)][(hash(q / 8, row) % 3) as usize];
                put(
                    sprite,
                    cx + xx,
                    y - 26 + yy,
                    if yy % 6 == 5 || q % 8 == 0 {
                        ramp(stone, 0)
                    } else if xx > 13 {
                        ramp(c, 1)
                    } else {
                        c
                    },
                );
            }
        }
        block(sprite, cx - 3, y - 30, 24, 6, ramp(stone, 1));
        rect(sprite, cx + 3, y - 32, 12, 3, 0x3a2a30);
        if !empty {
            for i in 0..4 {
                let r = 3 + i;
                blob(
                    sprite,
                    cx + 9 + i * 3 + (phase * 2 - 1) * (i & 1),
                    y - 38 - i * 8 - phase * 2,
                    r,
                    r - 1,
                    mix(0xf4f0f4, 0xb8b4c8, i as f32 * 0.2),
                );
            }
        }
    }

    /// The front wall, darker under the eave.
    fn walls(&self, sprite: &mut Sprite) {
        let &House { x, w, foot, style, wall_top, .. } = self;
        for yy in 0..foot - wall_top {
            for xx in 0..w {
                let c = wall(style, x + xx, wall_top + yy, yy);
                let c = if yy < 5 {
                    mix(c, 0x2f2258, 0.42)
                } else if yy < 10 {
                    mix(c, 0x2f2258, 0.2)
                } else if xx > w - 9 {
                    mix(c, 0x2f2258, 0.12)
                } else {
                    c
                };
                put(sprite, x + xx, wall_top + yy, c);
            }
        }
    }

    /// What holds the wall up: half-timbering, corner boards, brick quoins or log ends.
    fn framing(&self, sprite: &mut Sprite) {
        let &House { x, w, style, trim, foot, wall_top, .. } = self;
        if style == Style::Thatch {
            // Half-timbering.
            let bays = w / 32;
            rect(sprite, x, wall_top + 28, w, 1, mix(trim, INK, 0.6));
            rect(sprite, x, wall_top + 29, w, 4, trim);
            rect(sprite, x, wall_top + 33, w, 1, mix(trim, INK, 0.6));
            for i in 0..=bays {
                let bx = (x + i * 32 - 2).clamp(x, x + w - 5);
                beam(sprite, (bx, wall_top + 2), (bx, foot - 9), 4, trim);
            }
            beam(sprite, (x + 6, foot - 12), (x + 26, wall_top + 36), 3, trim);
            beam(sprite, (x + w - 9, foot - 12), (x + w - 30, wall_top + 36), 3, trim);
        } else {
            for bx in [x, x + w - 7] {
                block(
                    sprite,
                    bx,
                    wall_top,
                    7,
                    foot - wall_top - 4,
                    if style == Style::Brick { 0xe0c8a8 } else { trim },
                );
            }
            if style == Style::Brick {
                for k in 0..5 {
                    for bx in [x, x + w - 11] {
                        block(sprite, bx, wall_top + 4 + k * 12, 11, 6, 0xe0c8a8);
                    }
                }
            }
            if style == Style::Log {
                for k in 0..5 {
                    for bx in [x - 3, x + w - 4] {
                        blob(sprite, bx + 3, wall_top + 6 + k * 11, 4, 4, 0xb8875c);
                        put(sprite, bx + 3, wall_top + 6 + k * 11, 0x6d4630);
                    }
                }
            }
        }
    }

    /// Stone footing.
    fn footing(&self, sprite: &mut Sprite) {
        let &House { x, w, foot, .. } = self;
        for i in 0..=w / 11 {
            let bx = x + i * 11 - (i % 2);
            let c = [0x9a8f98, 0x8f8490, 0xa89ea6][(hash(i, x) % 3) as usize];
            let e = (bx + 11).min(x + w);
            if bx < e {
                rect(sprite, bx, foot - 9, e - bx, 9, 0x5a5060);
                rect(sprite, bx, foot - 8, e - bx - 1, 7, c);
                rect(sprite, bx, foot - 8, e - bx - 1, 1, ramp(c, 3));
            }
        }
    }

    /// Where the windows either side of the door begin.
    fn panes(&self) -> Vec<i32> {
        let &House { x, w, door, .. } = self;
        [x + 26, x + w - 46].into_iter().filter(|wx| (wx + 10 - x - door).abs() >= 30).collect()
    }

    fn windows(&self, sprite: &mut Sprite) {
        let &House { style, trim, wall_top, .. } = self;
        let shutter = match style {
            Style::Thatch => Some(0x5f8a6a),
            Style::Clap => Some(0x4a7fc0),
            Style::Brick => Some(0x4f6a5a),
            Style::Log => None,
        };
        for wx in self.panes() {
            window(
                sprite,
                wx,
                wall_top + 17,
                20,
                20,
                if style == Style::Clap {
                    0xffffff
                } else if style == Style::Brick {
                    0xf0e0c8
                } else {
                    trim
                },
                shutter,
            );
            planter(sprite, wx - 3, wall_top + 41, 26, wx);
        }
    }

    /// Roof: overhanging slopes, a lit ridge and a deep eave.
    fn roof(&self, sprite: &mut Sprite) {
        let &House { x, y, w, style, roof, trim, eave, .. } = self;
        let over = 6;
        let hip = if style == Style::Thatch { 16 } else { 10 };
        let top = y - 8;
        for yy in top..eave {
            let t = (yy - top) as f32 / (eave - top) as f32;
            let inset = (hip as f32 * (1.0 - t).powf(if style == Style::Thatch { 1.7 } else { 1.0 })) as i32;
            let (a, b) = (x - over + inset, x + w + over - inset);
            for xx in a..b {
                let sag = if style == Style::Thatch { (cloud(xx, 1, 9) * 4.0) as i32 } else { 0 };
                if yy >= eave - 4 + sag {
                    continue;
                }
                let c = shingle(style, roof, xx, yy);
                let edge = xx - a < 2 || b - xx < 3 || yy < top + 2;
                let c = if edge {
                    mix(c, INK, 0.62)
                } else if yy < top + 6 {
                    mix(c, 0xfff0b8, 0.4)
                } else if xx - a < 6 {
                    ramp(c, 3)
                } else if b - xx < 10 || t > 0.86 {
                    ramp(c, 1)
                } else {
                    c
                };
                put(sprite, xx, yy, c);
            }
        }
        if style != Style::Thatch {
            rect(sprite, x - over, eave - 4, w + over * 2, 1, ramp(trim, 3));
            rect(sprite, x - over, eave - 3, w + over * 2, 4, trim);
            rect(sprite, x - over, eave + 1, w + over * 2, 2, mix(trim, INK, 0.7));
        } else {
            for xx in x - over + 1..x + w + over - 1 {
                let sag = (cloud(xx, 1, 9) * 4.0) as i32;
                rect(sprite, xx, eave - 5 + sag, 1, 2, 0x6d4a28);
            }
        }
    }

    /// A front gable: over the door on hearth-houses, to one side on homes.
    fn gable(&self, sprite: &mut Sprite) {
        let &House { x, y, w, door, style, inn, roof, trim, eave, .. } = self;
        let gx = if inn {
            x + door
        } else if door > w / 2 {
            x + 40
        } else {
            x + w - 42
        };
        let (gw, gt) = (if inn { 34 } else { 25 }, y - if inn { 16 } else { 4 });
        let gb = eave - if inn { 2 } else { 12 };
        for yy in gt..gb {
            let half = (yy - gt) * gw / (gb - gt);
            for xx in -half..=half {
                let c = wall(style, gx + xx, yy, yy - gt);
                put(sprite, gx + xx, yy, if (yy - gt) < 14 { mix(c, 0x2f2258, 0.25) } else { c });
            }
        }
        for side in [-1, 1] {
            for yy in gt - 5..gb + 5 {
                let e = side * ((yy - gt) * gw / (gb - gt));
                for k in -3..7 {
                    let c = shingle(style, roof, gx + e + k * side, yy);
                    let c = if k == -3 || k == 6 {
                        mix(c, INK, 0.65)
                    } else if side < 0 {
                        mix(c, 0xfff0b8, 0.25)
                    } else {
                        ramp(c, 1)
                    };
                    if e * side + k >= 0 {
                        put(sprite, gx + e + k * side, yy, c);
                    }
                }
            }
        }
        if style == Style::Thatch {
            beam(sprite, (gx - gw + 12, gb - 4), (gx + gw - 14, gb - 4), 3, trim);
        }
        if style == Style::Clap && !inn {
            for r in (0..8).rev() {
                blob(
                    sprite,
                    gx,
                    gb - 13,
                    r,
                    r,
                    [0xfff2b8, 0xffdc82, 0xffdc82, 0xffc95e, 0xffc95e, 0x3f5f88, 0x4a7098, 0x4a7098][r as usize],
                );
            }
        } else {
            window(sprite, gx - 7, gb - 23, 15, 15, if style == Style::Brick { 0xf0e0c8 } else { trim }, None);
        }
    }

    /// Door, step and porch lamp.
    fn door(&self, sprite: &mut Sprite) {
        let &House { x, door, style, trim, foot, .. } = self;
        let dx = x + door;
        for yy in 0..38 {
            for xx in -13..13i32 {
                let arch = if yy < 11 {
                    13.0 - ((121 - (11 - yy) * (11 - yy)) as f32).sqrt() * 13.0 / 11.0
                } else {
                    0.0
                } as i32;
                if xx < -13 + arch || xx >= 13 - arch {
                    continue;
                }
                let rim = xx < -9 + arch || xx >= 9 - arch || yy < 4;
                let wood = [0xa8583f, 0x5f8a6a, 0x6a4a3a, 0x3f6f9f][style as usize];
                put(
                    sprite,
                    dx + xx,
                    foot - 40 + yy,
                    if xx == -13 + arch || xx == 12 - arch || yy == 0 {
                        mix(trim, INK, 0.75)
                    } else if rim {
                        ramp(0xb8aeb0, if xx < 0 { 3 } else { 1 })
                    } else if (xx + 9) % 6 == 5 {
                        ramp(wood, 0)
                    } else if (xx + 9) % 6 == 0 {
                        ramp(wood, 3)
                    } else {
                        wood
                    },
                );
            }
        }
        block(sprite, dx - 5, foot - 32, 10, 9, 0x5a3a30);
        rect(sprite, dx - 4, foot - 31, 8, 7, 0xffd977);
        rect(sprite, dx - 4, foot - 31, 8, 2, 0xfff2b8);
        rect(sprite, dx - 1, foot - 31, 1, 7, 0x5a3a30);
        blob(sprite, dx + 6, foot - 16, 1, 1, 0xffd977);
        rect(sprite, dx - 16, foot - 3, 32, 6, 0x5a5060);
        rect(sprite, dx - 15, foot - 3, 30, 2, 0xd0c6cc);
        rect(sprite, dx - 15, foot - 1, 30, 3, 0xa89ea6);
        beam(sprite, (dx + 15, foot - 36), (dx + 20, foot - 36), 2, 0x4a3f66);
        block(sprite, dx + 17, foot - 33, 8, 10, 0x4a3f66);
        rect(sprite, dx + 19, foot - 31, 4, 6, 0xffe89a);
    }

    /// Striped awning and a hanging lantern sign.
    fn inn_sign(&self, sprite: &mut Sprite) {
        let &House { x, w, door, style, roof, foot, wall_top, .. } = self;
        let dx = x + door;
        let c = if style == Style::Brick { 0x4f8a7a } else { roof };
        for yy in 0..13 {
            for xx in (-23 - yy / 3)..(23 + yy / 3) {
                let xx: i32 = xx;
                let on = (xx + 60) / 8 % 2 == 0;
                let hem = 10 + if ((xx + 60) % 8 - 4).abs() < 3 { 2 } else { 0 };
                if yy <= hem {
                    put(
                        sprite,
                        dx + xx,
                        foot - 52 + yy,
                        if yy == 0 || yy == hem {
                            mix(c, INK, 0.6)
                        } else if on {
                            if yy < 3 {
                                ramp(c, 3)
                            } else {
                                c
                            }
                        } else if yy < 3 {
                            0xffffff
                        } else {
                            0xf0e4d0
                        },
                    );
                }
            }
        }
        let sx = x + if door > w / 2 { 4 } else { w - 20 };
        beam(sprite, (sx, wall_top + 12), (sx + 16, wall_top + 12), 2, 0x4a3f66);
        block(sprite, sx, wall_top + 17, 18, 20, 0xc89c5a);
        rect(sprite, sx + 6, wall_top + 20, 6, 2, 0x5a3a30);
        blob(sprite, sx + 9, wall_top + 27, 4, 5, 0xffb347);
        blob(sprite, sx + 9, wall_top + 28, 1, 2, 0xfffbe0);
    }

    /// Puts every light in the house out.
    fn lights_out(&self, sprite: &mut Sprite) {
        let &House { x, y, w, foot, .. } = self;
        for yy in y..foot {
            for xx in x..x + w {
                if xx >= 0
                    && yy >= 0
                    && xx < sprite.w
                    && yy < sprite.h
                    && [0xfff6cc, 0xffc95e, 0xffdc82, 0xffd977, 0xfff2b8, 0xffe89a]
                        .contains(&(sprite.px[(yy * sprite.w + xx) as usize] & 0xffffff))
                {
                    put(sprite, xx, yy, if (xx + yy) % 23 < 4 { 0x4a4a70 } else { 0x33325a });
                }
            }
        }
    }

    /// Climbing ivy.
    fn ivy(&self, sprite: &mut Sprite) {
        let &House { x, w, door, style, foot, .. } = self;
        if matches!(style, Style::Thatch | Style::Log) {
            let left = door > w / 2;
            for i in 0..46 {
                let h = hash(i, x + 3);
                let up = (h % 52) as i32;
                let sp = 15 - up / 5;
                let ox = (h >> 8) as i32 % sp.max(3);
                blob(
                    sprite,
                    if left { x + 1 + ox } else { x + w - 2 - ox },
                    foot - 8 - up,
                    2,
                    2,
                    [0x3f8656, 0x5fa85e, 0x4f9a5c][(h >> 5) as usize % 3],
                );
            }
        }
    }

    /// Something leaning by the wall: logs, a crate or a barrel.
    fn leaning(&self, sprite: &mut Sprite) {
        let &House { x, w, door, style, foot, .. } = self;
        let bx = if door > w / 2 { x + 14 } else { x + w - 24 };
        match style {
            Style::Brick => {
                for (i, j) in [(0, 0), (9, 0), (18, 0), (4, 1), (13, 1)] {
                    blob(sprite, bx - 10 + i, foot - 4 - j * 8, 4, 4, 0xb8875c);
                    put(sprite, bx - 10 + i, foot - 4 - j * 8, 0x7a4e36);
                }
            }
            Style::Clap => {
                block(sprite, bx - 6, foot - 15, 16, 16, 0xb0825a);
                beam(sprite, (bx - 4, foot - 13), (bx + 5, foot - 4), 1, 0x7a5040);
            }
            _ => {
                for yy in 0..17 {
                    let bul = if (3..14).contains(&yy) { 1 } else { 0 };
                    rect(
                        sprite,
                        bx - 6 - bul,
                        foot - 16 + yy,
                        13 + bul * 2,
                        1,
                        if yy == 3 || yy == 12 { 0x5a5060 } else { 0x9a6a48 },
                    );
                    rect(sprite, bx - 5 - bul, foot - 16 + yy, 3, 1, 0xc8946a);
                    rect(sprite, bx - 7 - bul, foot - 16 + yy, 1, 1, 0x3a2430);
                    rect(sprite, bx + 7 + bul, foot - 16 + yy, 1, 1, 0x3a2430);
                }
                rect(sprite, bx - 6, foot - 17, 13, 2, 0x5a3a30);
            }
        }
    }
}
