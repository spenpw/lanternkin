//! Mixing and shading colours. A colour is 0xRRGGBB.

pub type Rgb = u32;
pub const INK: Rgb = 0x1a1430;
pub const CREAM: Rgb = 0xfdf3d8;
pub const DIM: Rgb = 0xa99fc0;
pub const AMBER: Rgb = 0xffc14d;
pub const NAVY: Rgb = 0x2a2350;
pub const RED: Rgb = 0xe8584f;

pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let f = |s: u32| {
        let (x, y) = (((a >> s) & 255) as f32, ((b >> s) & 255) as f32);
        ((x + (y - x) * t).round().clamp(0.0, 255.0) as u32) << s
    };
    f(16) | f(8) | f(0)
}

/// Five-step colour ramp: shadows lean violet, highlights lean candle-yellow.
pub fn ramp(base: Rgb, level: u8) -> Rgb {
    match level {
        0 => mix(base, 0x2a1f4a, 0.52),
        1 => mix(base, 0x2f2258, 0.26),
        2 => base,
        3 => mix(base, 0xfff0b8, 0.28),
        _ => mix(base, 0xfffbe6, 0.62),
    }
}

/// The same five steps for living things: tones shift in strength and hue but never go chalky.
pub(super) fn hide(base: Rgb, level: u8) -> Rgb {
    let gain = |k: u32| [16, 8, 0].iter().fold(0, |a, s| a | ((base >> s & 255) * k / 100).min(255) << s);
    match level {
        0 => mix(gain(66), 0x2a1848, 0.30),
        1 => mix(gain(84), 0x3a2470, 0.17),
        2 => base,
        3 => mix(gain(114), 0xfff0c0, 0.13),
        _ => mix(gain(126), 0xfffbe6, 0.44),
    }
}

/// Fast integer blend; `k` runs 0..=256.
#[inline]
pub fn lerp(a: Rgb, b: Rgb, k: u32) -> Rgb {
    let rb = ((a & 0xff00ff) * (256 - k) + (b & 0xff00ff) * k) >> 8 & 0xff00ff;
    let g = ((a & 0xff00) * (256 - k) + (b & 0xff00) * k) >> 8 & 0xff00;
    rb | g
}

pub(super) fn alpha(t: f32) -> u32 {
    (t.clamp(0.0, 1.0) * 256.0) as u32
}
