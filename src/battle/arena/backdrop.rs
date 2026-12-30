//! What is behind a battle: the country it is fought in, or a room, and the weather in front of that.
use crate::data::Weather;
use crate::engine::gfx::*;
use crate::world::maps::Biome;

/// Falling, blowing or drifting weather over the top `h` real pixels of the screen.
pub fn weather(c: &mut Canvas, sky: Weather, snow: bool, t: i32, h: i32) {
    match sky {
        Weather::Rain => rain(c, t, h),
        Weather::Sun => sunbeams(c, t, h),
        Weather::Gale => leaves(c, t, h),
        Weather::Fog => fog(c, t, h),
        Weather::Clear if snow => snowflakes(c, t, h),
        Weather::Clear => {}
    }
}

/// Things that leave the screen on one side come back in on the other.
fn wrap(v: i32, n: i32) -> i32 {
    v.rem_euclid(n)
}

fn rain(c: &mut Canvas, t: i32, h: i32) {
    for i in 0..110 {
        let (x, y) = (wrap(i * 97 - t * 4, PW + 40) - 20, wrap(i * 61 + t * (13 + i % 4), h));
        for k in 0..12 {
            if y + k < h {
                c.blend_dot(x - k / 3, y + k, 0xd4ecff, 120);
            }
        }
    }
}

fn sunbeams(c: &mut Canvas, t: i32, h: i32) {
    for i in 0..4 {
        // Slanting shafts of light.
        let (x0, w) = (wrap(i * 190 + t / 3, PW + 260) - 60, 34 + i * 9);
        for y in 0..h {
            let a = 46 - 40 * y / h;
            for x in 0..w {
                c.blend_dot(x0 + x - y / 2, y, 0xfff0b0, a as u32);
            }
        }
    }
}

fn leaves(c: &mut Canvas, t: i32, h: i32) {
    for i in 0..26 {
        let (len, y) = (50 + i % 5 * 22, wrap(i * 53 + 17, h));
        let x = wrap(i * 131 + t * (9 + i % 5), PW + 200) - 160;
        for k in 0..len {
            let dy = ((k as f32 * 0.06 + i as f32).sin() * 3.0) as i32;
            if (0..h).contains(&(y + dy)) {
                c.blend_dot(x + k, y + dy, 0xf4fbff, (110 * k / len) as u32);
            }
        }
        if i % 4 == 0 && y + 6 < h {
            for (dx, dy) in [(0, 0), (1, 0), (2, 1), (1, 1), (3, 1)] {
                c.blend_dot(x + len + dx, y + dy, 0x9fd06a, 230);
            }
        }
    }
}

fn fog(c: &mut Canvas, t: i32, h: i32) {
    for i in 0..8 {
        let x = wrap(i * 71 + t / (3 + i % 3), W + 180) - 90;
        c.ellipse(x, 12 + i * h / RES / 8, 74, 13, 0xc4c9de, 0.17);
    }
}

fn snowflakes(c: &mut Canvas, t: i32, h: i32) {
    for i in 0..90 {
        let (x, y) = (
            wrap(i * 97 + ((t as f32 * 0.02 + i as f32).sin() * 14.0) as i32 - t / 2, PW),
            wrap(i * 61 + t * (2 + i % 3) / 2, h),
        );
        let z = 1 + i % 3;
        for a in 0..z {
            for b in 0..z {
                if y + b < h {
                    c.blend_dot(x + a, y + b, 0xffffff, 200);
                }
            }
        }
    }
}

/// Under a roof: a timber wall, two hanging lamps and a boarded floor.
fn room() -> Vec<u32> {
    let mut c = Canvas::new();
    let (wall, beam, floor) = (0x8a6248, 0x4e3444, 0xa87a50);
    c.fine(0, 0, PW, PH, wall);
    for i in 0..=PW / 40 {
        let x = i * 40;
        c.fine(x, 0, 2, 220, mix(wall, beam, 0.6));
        c.fine(x + 2, 0, 1, 220, mix(wall, 0xffe0b0, 0.25));
        for k in 0..5 {
            c.fine(x + 9 + (i * 13 + k * 7) % 22, (i * 53 + k * 47) % 200, 1, 14, mix(wall, beam, 0.25));
        }
    }

    // Posts, the beam they carry, and a rail along the wall.
    for x in [96, 320, 544] {
        c.fine(x - 9, 0, 18, 220, beam);
        c.fine(x - 7, 0, 3, 220, mix(beam, 0xffc890, 0.25));
    }
    for (y, h) in [(0, 22), (176, 8), (212, 8)] {
        c.fine(0, y, PW, h, beam);
        c.fine(0, y, PW, 2, mix(beam, 0xffc890, 0.35));
    }
    for x in [208, 432] {
        for (r, k) in [(74, 0.10), (52, 0.12), (32, 0.16)] {
            c.ellipse(x / RES, 33, r, r * 2 / 3, 0xffd890, k);
        }
        c.fine(x - 1, 22, 2, 24, 0x2f2038);
        c.fine(x - 9, 46, 18, 4, 0x2f2038);
        c.fine(x - 8, 50, 16, 20, 0xffd070);
        c.fine(x - 4, 54, 8, 14, 0xfff4c8);
        c.fine(x - 10, 70, 20, 4, 0x2f2038);
    }
    c.fine(0, 220, PW, PH - 220, floor);
    for (i, y) in [220, 236, 256, 280, 308, 340].into_iter().enumerate() {
        c.fine(0, y, PW, 2, ramp(floor, 1));
        c.fine(0, y + 2, PW, 1, ramp(floor, 3));
        for k in 0..5 {
            c.fine((i as i32 * 83 + k * 151) % PW, y, 2, 16 + i as i32 * 4, ramp(floor, 1));
        }
    }
    for (x, y, rx, ry) in [(252, 130, 56, 11), (82, 174, 72, 14)] {
        c.ellipse(x, y + 2, rx, ry, ramp(0x9a4458, 1), 1.0);
        c.ellipse(x, y, rx, ry, 0x9a4458, 1.0);
        c.ellipse(x, y, rx - 5, ry - 2, 0xe0b070, 1.0);
        c.ellipse(x, y, rx - 7, ry - 3, 0xb0566a, 1.0);
    }
    c.px
}

pub(super) fn backdrop(biome: Biome) -> Vec<u32> {
    if biome == Biome::Indoor {
        return room();
    }
    let (top, low, far, ground) = match biome {
        Biome::Meadow | Biome::Indoor => (0x8fd0e8, 0xfdf0c8, 0x7fb894, 0x86c07a),
        Biome::Cave => (0x2a2444, 0x4a3f66, 0x3a3258, 0x7f7492),
        Biome::Buried => (0x4a2f38, 0xc88a58, 0x8a5a48, 0xd0a070),
        Biome::Deep => (0x10305a, 0x2f7aa0, 0x1f4a70, 0xb0ac90),
        Biome::Shore => (0x7fc4ea, 0xffe8c8, 0x5aa0d0, 0xf0d8a0),
        Biome::Strand => (0x8fa8bc, 0xe4e8e4, 0x5f7f94, 0xb0b8b0),
        Biome::River => (0x9cc4d0, 0xf6ecc8, 0x7f9a68, 0x94aa68),
        Biome::Jungle => (0x5fb0a0, 0xe8f0a8, 0x2a7458, 0x4a9a5c),
        Biome::Desert => (0x6ab8dc, 0xffe4c0, 0xc8694c, 0xe8b484),
        Biome::Marsh => (0x4a5080, 0x8f94b8, 0x5f6690, 0x6a8a78),
        Biome::Forest => (0x7fb8b0, 0xd8f0c0, 0x3f7a5a, 0x5f9a60),
        Biome::Fell => (0x9ab8e0, 0xf8e8e0, 0x8f94a8, 0x98a070),
        Biome::Snow => (0x8ab4e8, 0xf4f8ff, 0xa8c0dc, 0xdce8f4),
        Biome::Ash => (0x4a2f48, 0xf08a50, 0x4a3a48, 0x6f6068),
        Biome::Flats => (0x5f6498, 0xf0d898, 0xa89458, 0xcdb868),
        Biome::Orchard => (0x8ad0f0, 0xfff4d0, 0x6aae5c, 0x8cc868),
        Biome::Night => (0x1f2250, 0x5f5a98, 0x343868, 0x4c5688),
        Biome::Foundry => (0x6a5f70, 0xe8c090, 0x6a5a58, 0x867a6c),
        Biome::Star => (0x14103a, 0x7a5aa0, 0x342a60, 0x5a4c84),
        Biome::Tower => (0x1f1a3a, 0x4a4480, 0x2f2a55, 0x6a5a80),
    };
    let roofed = matches!(biome, Biome::Cave | Biome::Buried | Biome::Deep | Biome::Tower);
    let mut c = Canvas::new();
    sky(&mut c, top, low, !roofed);
    ridges(&mut c, far, low, biome, roofed);
    field(&mut c, ground);
    scatter(&mut c, ground, matches!(biome, Biome::Meadow | Biome::Marsh | Biome::River | Biome::Jungle));
    c.px
}

fn sky(c: &mut Canvas, top: u32, low: u32, clouds: bool) {
    for y in 0..PH {
        let t = (y / 8 * 8) as f32 / 192.0;
        c.fine(0, y, PW, 1, mix(top, low, t.min(1.0)));
    }
    if clouds {
        // Flat-bottomed clouds in the same soft light as the sky.
        for (x, y, r) in [(60, 40, 13), (150, 22, 10), (228, 48, 12), (300, 26, 9)] {
            for (dx, dy, k) in [(-r, 3, 2), (0, 0, 0), (r, 2, 3), (r / 2, 4, 2)] {
                c.ellipse(x + dx, y + dy, r - k, (r - k) * 2 / 3, mix(low, 0xffffff, 0.55), 0.7);
            }
        }
    }
}

/// Two rows of hills, the nearer one with a ragged treeline, or stalagmites.
fn ridges(c: &mut Canvas, far: u32, low: u32, biome: Biome, roofed: bool) {
    for x in 0..PW {
        let f = x as f32 / RES as f32;
        let h1 = 84.0 + (f * 0.021).sin() * 12.0 + (f * 0.047 + 1.0).sin() * 6.0;
        let h2 = 98.0 + (f * 0.017 + 2.0).sin() * 7.0;
        let (h1, h2) = ((h1 * 2.0) as i32, (h2 * 2.0) as i32);
        c.fine(x, h1, 1, PH, mix(far, low, 0.35));
        c.fine(x, h1, 1, 3, mix(far, low, 0.6));

        let j = (x + (x / 26) * 7) % 26;
        let bump = if matches!(biome, Biome::Shore | Biome::Strand) {
            0
        } else if roofed {
            (13 - (j - 13).abs()) * (1 + (x / 26 * 5) % 3) / 2
        } else {
            ((169 - (j - 13) * (j - 13)) as f32).sqrt() as i32 * (2 + (x / 26 * 5) % 3) / 4
        };
        c.fine(x, h2 - bump, 1, PH, far);
        c.fine(x, h2 - bump, 1, 3, mix(far, low, 0.25));
    }
}

/// The ground, with the two mats that the kin stand on.
fn field(c: &mut Canvas, ground: u32) {
    c.fine(0, 220, PW, PH, ground);
    c.fine(0, 220, PW, 3, ramp(ground, 3));
    for i in 0..15 {
        c.fine(
            0,
            226 + i * i * 9 / 8,
            PW,
            1 + i / 3,
            mix(ground, if i % 2 == 0 { 0xfff0b8 } else { 0x2f2258 }, 0.10),
        );
    }
    for (x, y, rx, ry) in [(252, 130, 56, 11), (82, 174, 72, 14)] {
        c.ellipse(x, y + 3, rx, ry, ramp(ground, 0), 1.0);
        c.ellipse(x, y, rx, ry, ramp(ground, 3), 1.0);
        c.ellipse(x, y + 1, rx - 4, ry - 2, ground, 1.0);
        c.ellipse(x, y + 2, rx - 16, ry - 6, mix(ground, 0x2f2258, 0.08), 1.0);
    }
}

/// Tufts or pebbles tie the ground to the overworld tiles.
fn scatter(c: &mut Canvas, ground: u32, tufts: bool) {
    for i in 0..46i32 {
        let (x, y) = ((i * 197 + 31) % PW, 232 + (i * 89) % 126);
        if tufts {
            for (dx, l) in [(-4, 4), (0, 7), (4, 5)] {
                for k in 0..l {
                    c.fine(x + dx + k * dx / 8, y - k, 2, 1, if k + 2 > l { ramp(ground, 3) } else { ramp(ground, 1) });
                }
            }
        } else {
            c.fine(x, y, 5, 3, ramp(ground, 1));
            c.fine(x, y, 4, 2, ramp(ground, 3));
        }
    }
}
