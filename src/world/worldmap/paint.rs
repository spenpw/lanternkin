//! Paints a page of the map: land, sea, roads and landmarks.
use super::*;

/// Soft light or mist, in real pixels.
pub(super) fn glow(c: &mut Canvas, cx: i32, cy: i32, rx: i32, ry: i32, col: Rgb, k: u32) {
    for y in -ry..=ry {
        for x in -rx..=rx {
            let d = (x as f32 / rx as f32).powi(2) + (y as f32 / ry as f32).powi(2);
            if d < 1.0 {
                c.blend_dot(cx + x, cy + y, col, (k as f32 * (1.0 - d)) as u32);
            }
        }
    }
}

pub(super) fn beam(c: &mut Canvas, cx: i32, cy: i32, a: f32) {
    let (s, k) = a.sin_cos();
    for y in -46..=46i32 {
        for x in -78..=78i32 {
            // Squashed, as if seen from a little above.
            let (u, v) = (x as f32, y as f32 * 1.7);
            let (along, off) = (u * k + v * s, (v * k - u * s).abs());
            if along < 6.0 || along > 78.0 || off > along * 0.2 {
                continue;
            }
            c.blend_dot(
                cx + x,
                cy + y,
                0xfff4bc,
                ((1.0 - along / 78.0) * (1.0 - off / (along * 0.2)).min(0.6) * 220.0) as u32,
            );
        }
    }
}

/// Centre of the lamp room, in real pixels.
pub(super) fn lamp_at(q: &Place) -> (i32, i32) {
    if MAPS[q.map].biome == Biome::Tower {
        (q.x * RES, q.y * RES - 34)
    } else {
        (q.x * RES + 20, q.y * RES - 32)
    }
}

// ---------------------------------------------------------------- painting
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Points along a road, a gentle bend in real pixels.
fn trail(a: &Place, b: &Place) -> Vec<(i32, i32)> {
    let (x0, y0) = ((a.x * RES) as f32, (a.y * RES) as f32);
    // The ferry leaves by the bottom of the page.
    let (x1, y1) = if a.page == b.page {
        ((b.x * RES) as f32, (b.y * RES) as f32)
    } else {
        (x0 + 8.0, (DEEP * RES) as f32)
    };
    let bend = if hash(a.map as i32, b.map as i32).is_multiple_of(2) { 0.16 } else { -0.16 };
    let (mx, my) = ((x0 + x1) / 2.0 - (y1 - y0) * bend, (y0 + y1) / 2.0 + (x1 - x0) * bend);
    let n = (x1 - x0).hypot(y1 - y0) as i32 + 1;
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let f = |a: f32, m: f32, b: f32| a * (1.0 - t) * (1.0 - t) + 2.0 * m * t * (1.0 - t) + b * t * t;
            ((f(x0, mx, x1) + (i as f32 * 0.16).sin() * 1.6) as i32, f(y0, my, y1) as i32)
        })
        .collect()
}

/// A page of the map while it is being painted. Everything is measured in real pixels.
struct Chart<'a> {
    view: &'a View,
    page: usize,
    on_page: Vec<(usize, &'static Place)>,
    w: i32,
    h: i32,
    /// Slow-changing fields on a coarse grid, blended between its points:
    /// how far inland, how far into lit country, how far into known country.
    grid: Vec<[f32; 3]>,
    grid_w: i32,
    /// The nearest place to each point of the grid.
    owner: Vec<usize>,
    /// How far inland each pixel is, in logical pixels, with a ragged coast.
    shore: Vec<f32>,
}

/// Pixels between two points of the grid.
const G: i32 = 4;

/// Paints a page: sea, land, roads, scenery, landmarks, then the Hush over whatever is still dark.
/// Country nobody has walked yet is left as bare paper with a pencilled coast.
pub(super) fn paint(view: &View, page: usize) -> Sprite {
    let chart = Chart::new(view, page);
    let (w, h) = (chart.w, chart.h);
    let mut sprite = Sprite { w, h, px: vec![0xff000000; (w * h) as usize] };
    for y in 0..h {
        for x in 0..w {
            let c = if chart.inland(x, y) <= 0.0 { chart.sea(x, y) } else { chart.land(x, y) };
            put(&mut sprite, x, y, c);
        }
    }
    let busy = chart.roads(&mut sprite);
    let art = Art::get();
    let mut standing = chart.scenery(art, &busy);
    standing.extend(chart.landmarks(art));
    standing.sort_by_key(|l| (l.0, l.1));
    chart.stand(&mut sprite, &standing);
    if page != SOLMARK {
        chart.hush(&mut sprite);
    }
    compass(&mut sprite, 296 * RES, 154 * RES);
    sprite
}

/// Something that stands on the map: its foot (y first, so that they sort back to front) and its picture.
type Standing<'a> = (i32, i32, &'a Sprite);

impl<'a> Chart<'a> {
    fn new(view: &'a View, page: usize) -> Self {
        let (w, h) = (PW, DEEP * RES);
        let on_page: Vec<_> = PLACES.iter().enumerate().filter(|p| p.1.page == page).collect();
        let near = |x: i32, y: i32| on_page.iter().min_by_key(|p| (p.1.x - x).pow(2) + (p.1.y - y).pow(2)).unwrap().0;
        // Isles nobody has heard of are left off the chart; Tarnholm's own outline is common knowledge.
        // Solmark's could be seen from the ship.
        let shown = |p: usize| page != 1 || view.visible(p);
        let mut land: Vec<(f32, f32, f32)> =
            on_page.iter().filter(|p| shown(p.0)).map(|p| (p.1.x as f32, p.1.y as f32, p.1.r as f32)).collect();
        land.extend(
            LAND.iter()
                .filter(|l| l.0 == page && shown(near(l.1, l.2)))
                .map(|l| (l.1 as f32, l.2 as f32, l.3 as f32)),
        );

        let (gw, gh) = (w / G + 2, h / G + 2);
        let mut grid = vec![[0f32; 3]; (gw * gh) as usize];
        let mut owner = vec![0usize; (gw * gh) as usize];
        for gy in 0..gh {
            for gx in 0..gw {
                let (x, y) = ((gx * G) as f32 / RES as f32, (gy * G) as f32 / RES as f32);
                let mut l = -99f32;
                for a in &land {
                    let d = a.2 - (x - a.0).hypot((y - a.1) * 1.12);
                    let k = (10.0 - (l - d).abs()).max(0.0) / 10.0;
                    l = l.max(d) + k * k * 2.5;
                }
                let far = |f: &dyn Fn(usize) -> bool| {
                    on_page
                        .iter()
                        .filter(|p| f(p.0))
                        .map(|p| (x - p.1.x as f32).hypot(y - p.1.y as f32))
                        .fold(200f32, f32::min)
                };
                let i = (gy * gw + gx) as usize;
                let walked = far(&|p| view.known(p));
                // Solmark goes on for a long way past its last known place, and that part stays bare paper.
                let beyond = if page == SOLMARK { walked - 38.0 } else { -200.0 };
                grid[i] = [
                    l,
                    far(&|p| view.lit(p)) - far(&|p| !view.lit(p)),
                    f32::max(walked - far(&|p| !view.known(p)), beyond),
                ];
                owner[i] = near(x as i32, y as i32);
            }
        }
        let mut chart = Chart { view, page, on_page, w, h, grid, grid_w: gw, owner, shore: vec![] };
        chart.shore = (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                chart.at(x, y)[0] + (cloud(x, y, 34) - 0.5) * 11.0 + (cloud(x + 90, y, 11) - 0.5) * 5.0
            })
            .collect();
        chart
    }

    /// The fields of the grid at a pixel.
    fn at(&self, x: i32, y: i32) -> [f32; 3] {
        let (w, h, gw, grid) = (self.w, self.h, self.grid_w, &self.grid);
        let (x, y) = (x.clamp(0, w - 1), y.clamp(0, h - 1));
        let (gx, gy, u, t) = (x / G, y / G, (x % G) as f32 / G as f32, (y % G) as f32 / G as f32);
        let i = (gy * gw + gx) as usize;
        let j = i + gw as usize;
        std::array::from_fn::<f32, 3, _>(|k| {
            (grid[i][k] * (1.0 - u) + grid[i + 1][k] * u) * (1.0 - t)
                + (grid[j][k] * (1.0 - u) + grid[j + 1][k] * u) * t
        })
    }

    fn inland(&self, x: i32, y: i32) -> f32 {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            -50.0
        } else {
            self.shore[(y * self.w + x) as usize]
        }
    }

    /// The place whose country a pixel lies in.
    fn who(&self, x: i32, y: i32) -> usize {
        let (x, y) = (x + ((cloud(x, y, 22) - 0.5) * 26.0) as i32, y + ((cloud(x, y + 70, 22) - 0.5) * 26.0) as i32);
        self.owner[(y.clamp(0, self.h - 1) / G * self.grid_w + x.clamp(0, self.w - 1) / G) as usize]
    }

    /// How much of the bare paper shows: 0 in country the player knows, 1 far from it.
    fn paper(&self, x: i32, y: i32) -> f32 {
        smooth(-5.0, 5.0, self.at(x, y)[2] + (cloud(x, y, 18) - 0.5) * 16.0)
    }

    /// A little cliff below every south-facing coast, foam, then the old mapmakers' ripple lines.
    fn sea(&self, x: i32, y: i32) -> u32 {
        let (d, n) = (self.inland(x, y), hash(x, y));
        let drop = (1..=7).find(|k| self.inland(x, y - k) > 0.0);
        let bare = self.paper(x, y);
        if let Some(k) = drop {
            let c = if k <= 1 {
                0x6a5040
            } else if k > 6 {
                0xd6f2f2
            } else if (x / 3 + (n % 2) as i32) % 4 == 0 {
                0x8a6a4c
            } else {
                0xa88460
            };
            mix(c, 0x9a8468, bare)
        } else if d > -1.1 {
            0xd6f2f2
        } else if d > -2.2 {
            0x8acce4
        } else {
            let deep = smooth(-4.0, -34.0, d);
            let base = mix(0x5aa2d2, 0x3a72ac, deep);
            let ring = [(-5.2f32, 0.62), (-9.2, 0.40), (-14.5, 0.22)]
                .iter()
                .find(|r| (d - r.0).abs() < 0.42)
                .map_or(0.0, |r| r.1);
            let gap = cloud(x + 31, y, 15) > 0.3;
            let row = y.div_euclid(26);
            let along = (x + row * 57 + (hash(row, 5) % 40) as i32).rem_euclid(104);
            let crest = y.rem_euclid(26) - 10 - ((along % 12) - 6).abs() / 3;
            if ring > 0.0 && gap {
                mix(base, 0xb8e4f0, ring)
            } else if d < -20.0 && along < 24 && crest == 0 {
                mix(base, 0xb8e4f0, 0.5)
            } else if cloud(x, y, 44) > 0.6 {
                mix(base, 0x2f5f95, 0.14)
            } else {
                base
            }
        }
    }

    /// Beach, then the colours of the country, or paper where nobody has been.
    fn land(&self, x: i32, y: i32) -> u32 {
        let (d, n) = (self.inland(x, y), hash(x, y));
        let map = &MAPS[PLACES[self.who(x, y)].map];
        let g = region(map.biome).grass;
        let g = match map.biome {
            Biome::Cave | Biome::Deep | Biome::Tower => [0x9a94a4, 0xa6a0ae, 0xb2acb8],
            Biome::Marsh => [0x5f9068, 0x6a9a70, 0x78a67c],
            _ => g,
        };
        let lie = cloud(x, y, 30) * 0.7 + cloud(x, y, 9) * 0.3;
        let mut c = if d < 0.8 {
            0x6f5a48
        } else if d < 2.6 && map.biome != Biome::Snow {
            if n % 6 == 0 {
                0xe0c890
            } else {
                0xf0dca8
            }
        } else {
            let c = g[if lie > 0.56 {
                2
            } else if lie > 0.42 {
                1
            } else {
                0
            }];
            if n % 19 == 0 {
                mix(c, 0x2a4a48, 0.14)
            } else {
                c
            }
        };
        let bare = self.paper(x, y);
        if bare > 0.0 {
            let grain = (cloud(x, y, 26) * 0.6 + (n & 15) as f32 / 40.0).min(1.0);
            let mut q = mix(0xf2e2b8, 0xdcc592, grain);
            if d < 0.8 {
                q = 0x8a6c50;
            } else if d < 5.5 && (x + y) % 6 == 0 {
                q = mix(q, 0x8a6c50, 0.45);
            }
            // Paint dries darkest where a wash ends.
            if bare < 0.5 && d >= 0.8 {
                c = mix(c, 0x3a4a50, bare * 0.35);
            }
            c = mix(c, q, bare);
        }
        c
    }

    /// Roads: trodden over land, dashed over water, and only pencilled in towards the unknown.
    /// Returns points along them, for the scenery to keep clear of.
    fn roads(&self, sprite: &mut Sprite) -> Vec<(i32, i32)> {
        let mut busy: Vec<(i32, i32)> = vec![];
        for &(a, b) in roads() {
            let (a, b) = if PLACES[a].page == self.page { (a, b) } else { (b, a) };
            if PLACES[a].page != self.page
                || !self.view.visible(a)
                || !self.view.visible(b)
                || !(self.view.known(a) || self.view.known(b))
            {
                continue;
            }
            let pts = trail(&PLACES[a], &PLACES[b]);
            let sure = self.view.known(a) && self.view.known(b);
            for pass in 0..2 {
                for (i, &(x, y)) in pts.iter().enumerate() {
                    let dry = self.inland(x, y) > 0.5;
                    if dry && sure && self.paper(x, y) < 0.6 {
                        let r = if pass == 0 { 4 } else { 2 };
                        for yy in -r..=r {
                            for xx in -r..=r {
                                if xx * xx + yy * yy <= r * r + 1 && self.inland(x + xx, y + yy) > 0.0 {
                                    put(
                                        sprite,
                                        x + xx,
                                        y + yy,
                                        if pass == 0 {
                                            0x9a7a58
                                        } else if hash(x + xx, y + yy).is_multiple_of(7) {
                                            0xd4aa78
                                        } else {
                                            0xe9c896
                                        },
                                    );
                                }
                            }
                        }
                    } else if i % 13 < if dry { 6 } else { 8 } {
                        if pass == 1 {
                            tiles::rect(sprite, x - 1, y - 1, 3, 3, if dry { 0x8a6c50 } else { 0xf6f0dc });
                        } else if !dry {
                            tiles::rect(sprite, x - 1, y + 1, 4, 2, 0x2f5f95);
                        }
                    }
                }
            }
            busy.extend(pts.iter().step_by(6));
        }
        busy
    }

    /// Trees, rocks and the like over all known country.
    fn scenery<'s>(&self, art: &'s Art, busy: &[(i32, i32)]) -> Vec<Standing<'s>> {
        let mut list = vec![];
        for gy in 0..self.h / 15 {
            for gx in 0..self.w / 17 {
                let n = hash(gx * 3 + 1, gy * 5 + self.page as i32 * 77);
                let (x, y) = (gx * 17 + (n % 11) as i32 + gy % 2 * 8, gy * 15 + (n >> 5) as i32 % 9);
                let p = self.who(x, y);
                if !self.view.known(p)
                    || self.paper(x, y) > 0.35
                    || self.inland(x, y) < 6.0
                    || self.inland(x, y - 14) < 1.0
                {
                    continue;
                }
                if self
                    .on_page
                    .iter()
                    .any(|q| ((q.1.x * RES - x) as f32 / 40.0).hypot((q.1.y * RES + 2 - y) as f32 / 30.0) < 1.0)
                {
                    continue;
                }
                if busy.iter().any(|q| (q.0 - x).pow(2) + (q.1 - y + 5).pow(2) < 190) {
                    continue;
                }
                let k = (n >> 9) as usize % 12;
                if let Some(a) = scenery(MAPS[PLACES[p].map].biome, k) {
                    list.push((y, x, &art.0[a]));
                }
            }
        }
        list
    }

    /// A landmark or some houses for each known place.
    fn landmarks<'s>(&self, art: &'s Art) -> Vec<Standing<'s>> {
        let mut list = vec![];
        for (p, q) in &self.on_page {
            if !self.view.known(*p) {
                continue;
            }
            let (x, y, m) = (q.x * RES, q.y * RES, &MAPS[q.map]);
            let lit = self.view.lit(*p);
            if beacon(*p).is_some() {
                list.push((y + 2, x + 20, &art.0[if lit { LAMP_ON } else { LAMP_OFF }]));
            }
            if m.roof != 0 {
                let r = &art.0[HOUSE + ROOFS.iter().position(|r| *r == m.roof).unwrap_or(0)];
                // A place without street lamps is no village, only somebody's cottage.
                let village = m.rows.iter().any(|row| row.contains('L'));
                if village {
                    for (dx, dy) in [(-18, -2), (2, -9), (-4, 13)] {
                        list.push((y + dy, x + dx, r));
                    }
                    continue;
                }
                list.push((y - 2, x - 22, r));
            }
            for &(dx, dy, a) in landmark(m.biome, lit) {
                list.push((y + dy, x + dx, &art.0[a]));
            }
        }
        list
    }

    /// Draws what stands on the map, each with its shadow.
    fn stand(&self, sprite: &mut Sprite, standing: &[Standing]) {
        let (w, h) = (self.w, self.h);
        for &(y, x, a) in standing {
            for sx in -a.w / 3..=a.w / 3 {
                for sy in -2..=2 {
                    if sx * sx * 36 + sy * sy * a.w * a.w <= a.w * a.w * 4 {
                        let (px, py) = (x + sx, y + sy);
                        if px >= 0 && py >= 0 && px < w && py < h {
                            let i = (py * w + px) as usize;
                            sprite.px[i] = 0xff000000 | mix(sprite.px[i] & 0xffffff, INK, 0.25);
                        }
                    }
                }
            }
            stamp(sprite, a, x - a.w / 2, y - a.h + 2);
        }
    }

    /// The Hush: no colour, no warmth.
    fn hush(&self, sprite: &mut Sprite) {
        let (w, h) = (self.w, self.h);
        for y in 0..h {
            for x in 0..w {
                let k = smooth(-11.0, 11.0, self.at(x, y)[1] + (cloud(x + 200, y, 26) - 0.5) * 18.0);
                if k <= 0.0 {
                    continue;
                }
                let i = (y * w + x) as usize;
                let c = sprite.px[i] & 0xffffff;
                let grey = ((c >> 16 & 255) * 3 + (c >> 8 & 255) * 5 + (c & 255) * 2) / 10;
                let dull = mix(mix(c, grey << 16 | grey << 8 | grey, 0.62), 0x3a3560, 0.40);
                sprite.px[i] =
                    0xff000000 | mix(c, dull, if self.shore[i] > 0.0 { k * (1.0 - 0.3 * self.paper(x, y)) } else { k });
            }
        }
    }
}

fn stamp(sprite: &mut Sprite, a: &Sprite, x: i32, y: i32) {
    for yy in 0..a.h {
        for xx in 0..a.w {
            let p = a.px[(yy * a.w + xx) as usize];
            if p != 0 {
                put(sprite, x + xx, y + yy, p & 0xffffff);
            }
        }
    }
}

fn compass(sprite: &mut Sprite, cx: i32, cy: i32) {
    for r in [27.0f32, 22.0] {
        for i in 0..400 {
            let a = i as f32 * 0.0157;
            put(sprite, cx + (a.cos() * r) as i32, cy + (a.sin() * r) as i32, 0xd8c08a);
        }
    }
    for (dir, long, light, dark) in [(0.785f32, 13.0f32, 0xd8c08a, 0xa8854f), (0.0, 25.0, 0xfdf3d8, 0xb9793f)] {
        for y in -27..=27i32 {
            for x in -27..=27i32 {
                let (sn, cs) = dir.sin_cos();
                let (u, v) = (x as f32 * cs + y as f32 * sn, y as f32 * cs - x as f32 * sn);
                let (a, b) = (u.abs().max(v.abs()), u.abs().min(v.abs()));
                if a / long + b / 5.0 > 1.0 {
                    continue;
                }
                let up = v < 0.0 && v.abs() > u.abs() && dir == 0.0;
                put(
                    sprite,
                    cx + x,
                    cy + y,
                    if (u * v > 0.0) ^ (u.abs() > v.abs()) {
                        if up {
                            0x9a3a3a
                        } else {
                            dark
                        }
                    } else if up {
                        0xe8584f
                    } else {
                        light
                    },
                );
            }
        }
    }
}

const TREE: usize = 0;
const PINE: usize = 1;
const SNOWPINE: usize = 2;
const PEAK: usize = 3;
const SNOWPEAK: usize = 4;
const APPLE: usize = 5;
const NIGHTTREE: usize = 6;
const DEAD: usize = 7;
const REED: usize = 8;
const TUFT: usize = 9;
const ROCK: usize = 10;
const CRYSTAL: usize = 11;
const MOUTH: usize = 12;
const VOLCANO: usize = 13;
const WORKS: usize = 14;
const POST: usize = 15;
const LAMP_OFF: usize = 16;
const LAMP_ON: usize = 17;
const TOWER_OFF: usize = 18;
const TOWER_ON: usize = 19;
const GROVE: usize = 20;
const STORM: usize = 21;
const PALM: usize = 22;
const BOAT: usize = 23;
const STAR_STONE: usize = 24;
const GOLD: usize = 25;
const CACTUS: usize = 26;
const DUNE: usize = 27;
const HOUSE: usize = 28;

/// Village roofs that have their own little houses. Any other colour borrows the first.
const ROOFS: [u32; 6] = [0xc65a45, 0x4f9a68, 0xd98a3f, 0x4a7fc0, 0x4f8f9a, 0x5a6a80];

pub(super) fn scenery(biome: Biome, k: usize) -> Option<usize> {
    let set: [Option<usize>; 4] = match biome {
        Biome::Forest => [Some(TREE), Some(PINE), Some(PINE), Some(TREE)],
        Biome::Fell => [Some(PEAK), Some(ROCK), Some(PEAK), Some(PINE)],
        Biome::Cave | Biome::Buried | Biome::Deep => [Some(PEAK), Some(ROCK), Some(PINE), None],
        Biome::Snow => [Some(SNOWPINE), Some(SNOWPEAK), Some(SNOWPINE), None],
        Biome::Ash => [Some(DEAD), Some(ROCK), None, None],
        Biome::Flats => [Some(GOLD), Some(GOLD), Some(DEAD), None],
        Biome::Orchard => [Some(APPLE), Some(APPLE), Some(APPLE), Some(TUFT)],
        Biome::Night => [Some(NIGHTTREE), Some(NIGHTTREE), Some(CRYSTAL), None],
        Biome::Foundry | Biome::Tower => [Some(ROCK), Some(ROCK), None, None],
        Biome::Star => [Some(CRYSTAL), Some(NIGHTTREE), None, None],
        Biome::Marsh => [Some(REED), Some(REED), None, Some(REED)],
        Biome::Jungle => [Some(PALM), Some(TREE), Some(TREE), Some(PALM)],
        Biome::Desert => [Some(CACTUS), Some(DUNE), Some(CACTUS), Some(DUNE)],
        Biome::River => [Some(REED), Some(TREE), Some(REED), None],
        Biome::Strand => [Some(PINE), Some(ROCK), Some(DEAD), Some(TUFT)],
        Biome::Shore => [Some(PALM), Some(TUFT), None, Some(PALM)],
        Biome::Meadow | Biome::Indoor => [Some(TREE), Some(TUFT), Some(PINE), Some(TREE)],
    };
    set[k % 4]
}

/// What marks a place without houses, as (x, y, picture) around its middle.
fn landmark(biome: Biome, lit: bool) -> &'static [(i32, i32, usize)] {
    match biome {
        Biome::Cave | Biome::Buried | Biome::Deep => &[(0, 12, MOUTH)],
        Biome::Tower => {
            if lit {
                &[(0, 12, TOWER_ON)]
            } else {
                &[(0, 12, TOWER_OFF)]
            }
        }
        Biome::Forest => &[(0, 12, GROVE), (-20, 9, PINE), (19, 10, PINE)],
        Biome::Fell => &[(8, 4, PEAK), (-10, 11, SNOWPEAK), (17, 13, ROCK)],
        Biome::Snow => &[(9, 3, SNOWPEAK), (-9, 11, SNOWPEAK), (16, 13, SNOWPINE)],
        Biome::Ash => &[(0, 14, VOLCANO)],
        Biome::Flats => &[(0, 10, STORM)],
        Biome::Orchard => &[(-12, 4, APPLE), (12, 5, APPLE), (0, 14, APPLE)],
        Biome::Night => &[(0, 11, NIGHTTREE), (-15, 6, NIGHTTREE), (15, 13, CRYSTAL)],
        Biome::Foundry => &[(0, 13, WORKS)],
        Biome::Star => &[(0, 12, STAR_STONE)],
        Biome::Marsh => &[(-14, 4, REED), (13, 2, REED), (-9, 14, REED), (15, 13, REED), (0, 9, POST)],
        Biome::Shore => &[(-12, 6, PALM), (8, 13, BOAT)],
        Biome::Jungle => &[(0, 12, GROVE), (-14, 5, PALM), (15, 12, PALM), (13, 2, TREE)],
        Biome::Desert => &[(0, 8, DUNE), (-15, 12, CACTUS), (15, 11, CACTUS)],
        Biome::River => &[(-14, 4, REED), (12, 13, REED), (14, 3, TREE), (-1, 12, BOAT)],
        Biome::Strand => &[(-13, 5, ROCK), (13, 3, PINE), (2, 14, BOAT)],
        Biome::Meadow | Biome::Indoor => &[(0, 9, POST), (-15, 7, TREE), (16, 12, TUFT)],
    }
}

/// The chart's little pictures, painted once.
struct Art(Vec<Sprite>);

impl Art {
    fn get() -> &'static Art {
        static A: OnceLock<Art> = OnceLock::new();
        A.get_or_init(Art::new)
    }

    fn new() -> Art {
        use S::*;
        let draw = |n: i32, pal: &[Rgb], sh: &[S]| {
            let mut p = Painter::new(n, n as f32, pal);
            p.draw(sh);
            p.finish()
        };
        let tree = |leaf: Rgb, fruit: Option<Rgb>| {
            let mut a = draw(
                24,
                &[0x7a5040, leaf],
                &[
                    L(12., 21., 1.8, 12., 14., 1.6, 0),
                    E(7.5, 11., 5., 4.6, 0., 1),
                    E(16.5, 11., 5., 4.6, 0., 1),
                    E(12., 7.5, 6.4, 5.6, 0., 1),
                ],
            );
            if let Some(c) = fruit {
                for (x, y) in [(7, 11), (12, 6), (16, 12), (11, 12), (17, 7)] {
                    blob(&mut a, x, y, 1, 1, c);
                }
            }
            a
        };
        let pine = |leaf: Rgb, snow: bool| {
            let mut v = vec![
                L(11., 20., 1.5, 11., 15., 1.5, 0),
                P(&[(3., 17.5), (11., 8.), (19., 17.5)], 1),
                P(&[(5., 12.), (11., 4.), (17., 12.)], 1),
                P(&[(7., 7.), (11., 1.), (15., 7.)], if snow { 2 } else { 1 }),
            ];
            if snow {
                v.push(M(8., 11., 2., 1.2, 0., 2));
                v.push(M(13., 15., 3., 1.2, 0., 2));
            }
            draw(22, &[0x7a5040, leaf, 0xf4faff], &v)
        };
        let peak = |rock: Rgb, snow: bool| {
            let mut a = draw(
                40,
                &[rock],
                &[P(&[(2., 37.), (12., 20.), (16., 14.), (20., 5.), (25., 13.), (30., 22.), (38., 37.)], 0)],
            );
            for y in 0..40 {
                for x in 0..40i32 {
                    let i = (y * 40 + x) as usize;
                    if a.px[i] == 0 {
                        continue;
                    }
                    let c = a.px[i] & 0xffffff;
                    // Lit from the west, with a ragged ridge between light and shade.
                    let ridge = 20 + (y - 5) / 5 + [0, 1, 2, 1, -1, -2][(y / 2 % 6) as usize];
                    let edge = 13 + [0, 3, 1, 4, 2, 0, 3][(x / 2 % 7) as usize];
                    let c = if snow && y < edge {
                        if x < ridge {
                            0xf8fcff
                        } else {
                            0xc4d2ea
                        }
                    } else if x >= ridge {
                        mix(c, 0x3a3058, 0.38)
                    } else if hash(x / 2, y / 2).is_multiple_of(9) {
                        ramp(rock, 1)
                    } else {
                        c
                    };
                    a.px[i] = 0xff000000 | c;
                }
            }
            a
        };
        let lamp = |n: i32, on: bool| {
            let k = n as f32 / 40.0;
            let mut v = vec![];
            let bands = 5;
            for i in 0..bands {
                let (a, b) = (37.0 - i as f32 * 4.6, 37.0 - (i + 1) as f32 * 4.6);
                let wd = |y: f32| 3.4 + (y - 14.0) * 0.13;
                v.push(Q(
                    [(20. - wd(a), a), (20. - wd(b), b), (20. + wd(b), b), (20. + wd(a), a), (0., 0.), (0., 0.)]
                        .map(|p| (p.0 * k, p.1 * k)),
                    4,
                    (i % 2) as u8,
                ));
            }
            v.extend([
                M(20. * k, 35. * k, 1.4 * k, 2.4 * k, 0., 4),
                L(15.4 * k, 14. * k, 0.9 * k, 24.6 * k, 14. * k, 0.9 * k, 4),
                E(20. * k, 10.4 * k, 3.4 * k, 3.4 * k, 0., 2),
                Q([(14.8, 8.), (20., 2.), (25.2, 8.), (0., 0.), (0., 0.), (0., 0.)].map(|p| (p.0 * k, p.1 * k)), 3, 3),
            ]);
            draw(n, &[0xf0e6da, 0xc85a55, if on { 0xffe27a } else { 0x4a4668 }, 0xb8504a, 0x4a3448], &v)
        };
        let mut art: Vec<Sprite> = vec![
            tree(0x5fa85e, None),
            pine(0x3f7a5a, false),
            pine(0x4f7a80, true),
            peak(0x94889c, false),
            peak(0x8a8aa8, true),
            tree(0x74b858, Some(0xe0504a)),
            tree(0x6a5aa8, Some(0xffe9a0)),
            draw(
                22,
                &[0x6a5a5c],
                &[
                    L(11., 20., 1.8, 11., 11., 1.3, 0),
                    L(11., 12., 1.2, 5., 5., 0.7, 0),
                    L(11., 11., 1.1, 16., 4., 0.7, 0),
                    L(8., 9., 0.8, 3., 9., 0.6, 0),
                    L(13., 8., 0.8, 19., 9., 0.6, 0),
                ],
            ),
            draw(
                18,
                &[0x4a8a5c, 0x9a6a48],
                &[
                    L(5., 16., 0.8, 3., 6., 0.6, 0),
                    L(9., 16., 0.8, 9., 5., 0.6, 0),
                    L(13., 16., 0.8, 15., 7., 0.6, 0),
                    E(9., 4.6, 1.2, 2.4, 0., 1),
                    E(15., 6.4, 1.1, 2., 10., 1),
                ],
            ),
            draw(
                14,
                &[0x4f9a55],
                &[
                    L(4., 12., 0.7, 2.4, 6.5, 0.6, 0),
                    L(7., 12., 0.8, 7., 4.5, 0.6, 0),
                    L(10., 12., 0.7, 11.8, 6.5, 0.6, 0),
                ],
            ),
            draw(18, &[0x8a8094], &[E(6., 12., 4.4, 3.6, 0., 0), E(12., 11., 4.4, 4.8, 0., 0)]),
            draw(
                20,
                &[0xa08ff0, 0xd6c9ff],
                &[
                    P(&[(3., 18.), (3., 11.), (6., 7.), (9., 18.)], 0),
                    P(&[(12., 18.), (13., 10.), (17., 7.), (17., 18.)], 0),
                    P(&[(7., 18.), (7., 6.), (10., 1.5), (13., 6.), (13., 18.)], 1),
                ],
            ),
            // A cave mouth in a hillock.
            draw(
                48,
                &[0x94889c, 0x2a1f3a, 0x7fb06a],
                &[
                    E(24., 32., 21., 14., 0., 0),
                    E(13., 27., 9., 10., 0., 0),
                    E(33., 24., 10., 11., 0., 0),
                    P(&[(14., 46.), (15., 34.), (20., 28.), (28., 28.), (33., 34.), (34., 46.)], 1),
                    M(11., 19., 5., 1.6, -20., 2),
                    M(35., 14.6, 5., 1.6, 10., 2),
                ],
            ),
            draw(
                56,
                &[0x86707c, 0xff8a3a, 0xffd070, 0x9a90a0],
                &[
                    E(33., 9., 7., 5., 0., 3),
                    E(24., 5., 5., 4., 0., 3),
                    P(&[(3., 53.), (13., 34.), (19., 18.), (37., 18.), (43., 34.), (53., 53.)], 0),
                    E(28., 18., 9., 3., 0., 1),
                    M(28., 18., 6., 1.6, 0., 2),
                    M(24., 27., 1.6, 9., 4., 1),
                    M(33., 31., 1.6, 12., -6., 1),
                    M(33., 27., 0.7, 7., -6., 2),
                ],
            ),
            draw(
                52,
                &[0xa07858, 0x6a5f78, 0x8ff0e8, 0xb9a9b8, 0x5a4a58],
                &[
                    E(17., 7., 5., 4., 0., 3),
                    E(24., 4., 4., 3., 0., 3),
                    P(&[(12., 34.), (13., 12.), (20., 12.), (21., 34.)], 0),
                    P(&[(30., 34.), (31., 17.), (37., 17.), (38., 34.)], 0),
                    P(
                        &[
                            (5., 49.),
                            (5., 32.),
                            (16., 25.),
                            (16., 32.),
                            (27., 25.),
                            (27., 32.),
                            (38., 25.),
                            (38., 32.),
                            (47., 32.),
                            (47., 49.),
                        ],
                        1,
                    ),
                    M(13., 40., 2.6, 3., 0., 2),
                    M(23., 40., 2.6, 3., 0., 2),
                    M(36., 43., 4., 6., 0., 4),
                ],
            ),
            draw(
                22,
                &[0x9a6a48, 0xd2a670, 0x6a4a40],
                &[
                    L(11., 20., 1.3, 11., 4., 1.3, 0),
                    P(&[(4., 4.), (16., 4.), (19.5, 7.), (16., 10.), (4., 10.)], 1),
                    M(10., 7., 4.5, 0.6, 0., 2),
                ],
            ),
            lamp(46, false),
            lamp(46, true),
            lamp(54, false),
            lamp(54, true),
            draw(
                44,
                &[0x7a5040, 0x2f7050, 0x4a9060],
                &[
                    L(22., 41., 4., 22., 26., 3., 0),
                    E(12., 23., 9., 8., 0., 1),
                    E(32., 23., 9., 8., 0., 1),
                    E(15., 13., 9., 8., 0., 2),
                    E(29., 13., 9., 8., 0., 2),
                    E(22., 9., 9., 7.4, 0., 2),
                ],
            ),
            // A thundercloud over the gold.
            draw(
                52,
                &[0x6a6a90, 0x8a8ab0, 0xffe27a],
                &[
                    P(&[(26., 24.), (32., 24.), (28., 33.), (33., 33.), (23., 48.), (26., 37.), (21., 37.)], 2),
                    E(13., 20., 10., 7., 0., 0),
                    E(39., 20., 10., 7., 0., 0),
                    E(20., 12., 10., 9., 0., 1),
                    E(32., 13., 10., 9., 0., 1),
                    E(26., 21., 13., 6., 0., 0),
                ],
            ),
            draw(
                28,
                &[0x9a7050, 0x57a862],
                &[
                    L(12., 26., 1.5, 14., 17., 1.4, 0),
                    L(14., 17., 1.4, 16., 10., 1.2, 0),
                    L(16., 9., 1.7, 7., 9., 0.8, 1),
                    L(7., 9., 1.3, 4., 14., 0.5, 1),
                    L(16., 9., 1.7, 23., 8., 0.9, 1),
                    L(23., 8., 1.2, 26., 13., 0.5, 1),
                    L(16., 9., 1.6, 11., 3., 0.7, 1),
                    L(16., 9., 1.6, 21., 3., 0.7, 1),
                ],
            ),
            draw(
                28,
                &[0x9a5a40, 0xfdf3d8, 0x7a5040],
                &[
                    L(14., 21., 0.8, 14., 3., 0.7, 2),
                    P(&[(15.5, 4.), (24., 17.), (15.5, 17.)], 1),
                    P(&[(12.5, 7.), (12.5, 17.), (6., 17.)], 1),
                    P(&[(3., 20.), (25., 20.), (21., 26.), (7., 26.)], 0),
                ],
            ),
            draw(
                46,
                &[0x5a4c80, 0xffe9a0, 0xb8a0f0],
                &[
                    E(23., 38., 19., 6., 0., 0),
                    P(
                        &[
                            (23., 4.),
                            (28., 17.),
                            (41., 19.),
                            (31., 27.),
                            (34., 40.),
                            (23., 33.),
                            (12., 40.),
                            (15., 27.),
                            (5., 19.),
                            (18., 17.),
                        ],
                        1,
                    ),
                    E(7., 37., 3., 4., 0., 2),
                    E(39., 38., 3., 4., 0., 2),
                ],
            ),
            draw(
                16,
                &[0xd8b848],
                &[
                    L(4., 14., 0.8, 2.4, 6., 0.6, 0),
                    L(8., 14., 0.9, 8., 3.5, 0.7, 0),
                    L(12., 14., 0.8, 13.6, 6., 0.6, 0),
                ],
            ),
            draw(
                18,
                &[0x4f9a6c, 0xff7a98],
                &[
                    L(9., 16., 2.2, 9., 4., 2.2, 0),
                    L(9., 11.5, 1.3, 4., 10.5, 1.3, 0),
                    L(4., 10.5, 1.3, 4., 7., 1.3, 0),
                    L(9., 13., 1.3, 14., 11.5, 1.3, 0),
                    L(14., 11.5, 1.3, 14., 8.5, 1.3, 0),
                    E(9., 2., 1.4, 1., 0., 1),
                ],
            ),
            draw(
                30,
                &[0xe8b07c, 0xb87058, 0xffdca8],
                &[
                    P(&[(1., 25.), (8., 17.), (18., 8.), (22., 14.), (29., 25.)], 0),
                    P(&[(18., 8.), (22., 14.), (29., 25.), (17., 25.), (20., 17.)], 1),
                    M(10., 17., 4., 0.6, -38., 2),
                ],
            ),
        ];
        art.extend(ROOFS.map(|r| {
            draw(
                28,
                &[0xf0dcb8, r, 0x7a5040, 0xffe27a, 0x9a8a98],
                &[
                    P(&[(19., 5.), (22., 5.), (22., 11.), (19., 11.)], 4),
                    P(&[(5., 14.), (23., 14.), (23., 26.), (5., 26.)], 0),
                    P(&[(2., 15.5), (7., 5.5), (21., 5.5), (26., 15.5)], 1),
                    M(10., 22.5, 1.9, 3.6, 0., 2),
                    M(18., 20., 2., 2., 0., 3),
                ],
            )
        }));
        Art(art)
    }
}
