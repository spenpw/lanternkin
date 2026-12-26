//! What follows the last battle: the sun comes up over Tarnholm.
use crate::{buttons, paint::*, pics::Pic, stand, WHO};
use crate::screen::Gfx;
use ferrisce::{keypad as key, time::FrameClock};
use lanternkin_core::{font::text_w, int::i32, Pad};

const SKY: u8 = 100;
const SEA: u8 = 124;
const SUN: u8 = 140;
const HILL: u8 = 144;
const PAGES: [&[&str]; 4] = [
    &["The Hush lifted from Tarnholm."],
    &["Lamps were lit in every window,", "and nobody asked who would tend", "the Tallow Light."],
    &["There was already someone up there."],
    &["LANTERNKIN", "Thank you for playing.", "The island is yours to wander."],
];
/// Two colours for each: before and after sunrise.
fn mixed(a: (u32, u32), k: u8) -> u16 { blend(rgb(a.0), rgb(a.1), k) }
fn colours(g: &mut Gfx, day: u8) {
    let mut c = [0u16; 48];
    let (top, low) = (mixed((0x1a1440, 0x7fc4ea), day), mixed((0x5a3a78, 0xffe0a0), day));
    for i in 0..24 { c[i as usize] = blend(top, low, (i * 4 / 3) as u8); }
    let (near, far) = (mixed((0x3a6aa5, 0x7ac0e4), day), mixed((0x244578, 0x4a98cc), day));
    for i in 0..16 { c[24 + i as usize] = blend(near, far, i * 2); }
    for (i, a) in [(0x5a3a60, 0xffe8a8), (0x8a6a70, 0xfff8d8), (0x5a3a60, 0xffe8a8), (0x5a3a60, 0xffe8a8)].into_iter().enumerate() { c[40 + i] = mixed(a, day); }
    for (i, a) in [(0x1f3a38, 0x35704e), (0x28483f, 0x4f9460), (0x1a1430, 0x2f5f44), (0, 0)].into_iter().enumerate() { c[44 + i] = mixed(a, day); }
    g.set_palette(&c, SKY);
}
fn oval(g: &mut Gfx, x: i32, y: i32, rx: i32, ry: i32, c: u8) {
    for d in -ry..=ry {
        let mut w = rx;
        while w > 0 && w * w / 4 * ry * ry / 64 + d * d * (rx * rx / 256) > rx * rx / 256 * ry * ry { w -= 1; }
        fill(g, x - w, y + d, w * 2, 1, c);
    }
}
#[inline(never)]
fn scene(g: &mut Gfx, looks: &[u8], kin: &mut [Option<Pic>; 2]) {
    for i in 0..21 { fill(g, 0, i * 8, 320, 8, SKY + i as u8); }
    for i in 0..16 { fill(g, 0, 168 + i * 5, 320, 5, SEA + i as u8); }
    g.set_color(SUN);
    g.fill_circle(160, 120, 30);
    g.set_color(SUN + 1);
    g.fill_circle(160, 120, 22);
    fill(g, 0, 168, 320, 24, SEA);
    oval(g, 150, 214, 128, 20, HILL);
    oval(g, 150, 212, 126, 18, HILL + 1);
    for (p, x) in kin.iter_mut().zip([122, 178]) { if let Some(p) = p { p.draw(g, x, 188, 24); } }
    stand(g, &looks[WHO * 3..][..WHO], 150, 188, false);
}
/// Until the last page has been read.
#[inline(never)]
pub fn show(g: &mut Gfx, looks: &[u8], first: Option<u16>) {
    g.wait();
    show_all(g);
    // The stag wears other colours than whoever came along.
    let mut kin = [first.and_then(|sp| Pic::load("LKPET", sp, 0, false, false)), Pic::load("LKPET", 25, 52 - PETS, true, false)];
    if let Some(p) = &kin[0] { g.set_palette(&p.pal, PETS); }
    if let Some(p) = &kin[1] { g.set_palette(&p.pal, 52); }
    g.set_palette(crate::HERO_COLOURS, HERO);
    let mut pad = Pad::default();
    pad.feed(buttons(&key::scan()));
    let mut c = FrameClock::new(20);
    let mut day = 0;
    for page in PAGES {
        g.wait();
        scene(g, looks, &mut kin);
        for (i, l) in page.iter().enumerate() {
            let (x, y) = (160 - text_w(l) / 2, 30 + i as i32 * 18);
            text(g, x + 1, y + 1, l, INK);
            text(g, x, y, l, CREAM);
        }
        g.swap();
        for t in 0.. {
            if day < 96 { day += 1; colours(g, day / 3); }
            pad.feed(buttons(&key::scan()));
            if t > 20 && pad.hit(Pad::A | Pad::B) { break; }
            if let Some(c) = &mut c { c.wait(); }
        }
    }
    g.wait();
}
fn show_all(g: &mut Gfx) { g.set_palette(&[0; 256], 0); g.set_palette(&BASE, 0); colours(g, 0); }
