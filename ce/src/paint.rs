//! Colours, letters and windows on the calculator's screen.
use lanternkin_core::int::i32;
use ferrisce::gfx::Gfx;
use lanternkin_core::{data::Ty, font::{face, text_w}};

// Which of the 256 colours belong to whom; the first four and HERO to PETS must match examples/ce_assets.rs.
pub const INK: u8 = 1;
pub const CREAM: u8 = 2;
pub const AMBER: u8 = 3;
/// While walking, 4 to 27 dress the player, and in battle they draw the windows.
pub const HERO: u8 = 4;
pub const PETS: u8 = 28;
pub const LAND: u8 = 52;
pub const FOE: u8 = 128;
pub const MINE: u8 = 160;

pub const NAVY: u8 = 4;
pub const WOOD: u8 = 5;
pub const DIM: u8 = 6;
pub const PICK: u8 = 7;
pub const TROUGH: u8 = 8;
pub const RED: u8 = 9;
pub const GREEN: u8 = 10;
pub const YELLOW: u8 = 11;
pub const SKY: u8 = 12;
pub const GREY: u8 = 13;
const TYPES: u8 = 14;
pub const LAMP: u8 = 23;
pub const LIGHT: u8 = 24;
pub fn hue(t: Ty) -> u8 { TYPES + t as u8 }

pub static BASE: [u16; 4] = [0, rgb(0x1a1430), rgb(0xfdf3d8), rgb(0xffc14d)];
/// The window colours, from NAVY on.
pub fn windows() -> [u16; 21] {
    let mut v = [0; 21];
    for (a, c) in v.iter_mut().zip([0x2a2350, 0xb9793f, 0xa99fc0, 0x5a4a9a, 0x4a3f70, 0xe8584f, 0x6fcf6a, 0xf2b63c, 0x7fc8f0, 0x7a6f98]) { *a = rgb(c); }
    for t in Ty::ALL { v[(hue(t) - NAVY) as usize] = rgb(t.color()); }
    v[(LAMP - NAVY) as usize] = rgb(0xe88a4a);
    v[(LIGHT - NAVY) as usize] = rgb(0xffe9a0);
    v
}

/// The screen takes 5 bits each of red, green and blue.
pub const fn rgb(c: u32) -> u16 { ((c >> 19 & 31) << 10 | (c >> 11 & 31) << 5 | c >> 3 & 31) as u16 }
/// `k` parts in 32 of the way from one colour to another.
#[inline(never)]
pub fn blend(a: u16, b: u16, k: u8) -> u16 {
    let part = |sh: u8| { let (x, y) = ((a >> sh & 31) as i16, (b >> sh & 31) as i16); ((x + (y - x) * k.min(32) as i16 / 32) as u16) << sh };
    part(10) | part(5) | part(0)
}
/// Every colour at once, `k` parts in 8 as bright as they should be.
pub fn show(g: &mut Gfx, pal: &[u16], k: u8) {
    if k >= 8 { return g.set_palette(pal, 0); }
    let p: alloc::vec::Vec<u16> = pal.iter().map(|c| blend(0, *c, k * 4)).collect();
    g.set_palette(&p, 0);
}
pub fn fade(g: &mut Gfx, pal: &[u16], out: bool) {
    let mut c = ferrisce::time::FrameClock::new(40);
    for i in 1..=8 {
        show(g, pal, if out { 8 - i } else { i });
        if let Some(c) = &mut c { c.wait(); }
    }
}

/// The hidden screen, 320 bytes a row. Wait for the last swap before writing to it.
pub fn hidden(_: &mut Gfx) -> *mut u8 {
    // SAFETY: GraphX keeps the address of the 320x240 buffer it draws to here, and a `Gfx` shows it is running.
    unsafe { *(0xE30014 as *const *mut u8) }
}
/// Copies `n` finished rows to the top of the hidden screen, from row `y` on.
pub fn rows(g: &mut Gfx, y: usize, from: &[u8]) {
    let n = from.len().min((240 - y.min(240)) * 320);
    // SAFETY: the buffer has 240 rows of 320 bytes, and `n` stops at the last.
    unsafe { core::ptr::copy_nonoverlapping(from.as_ptr(), hidden(g).add(y * 320), n); }
}

/// A finished piece of the screen, put away to be drawn again: far quicker than windows and letters are.
#[derive(Default)]
pub struct Stamp { dots: alloc::vec::Vec<u8>, at: (usize, usize), wide: usize }
impl Stamp {
    /// Keeps what is on the hidden screen here now. The place must lie on the screen.
    pub fn keep(&mut self, g: &mut Gfx, x: usize, y: usize, w: usize, h: usize) {
        assert!(w > 0 && x + w <= 320 && y + h <= 240);
        (self.at, self.wide) = ((x, y), w);
        self.dots.resize(w * h, 0);
        let from = hidden(g);
        for (i, r) in self.dots.chunks_exact_mut(w).enumerate() {
            // SAFETY: these rows are on the screen, as was just checked.
            unsafe { core::ptr::copy_nonoverlapping(from.add((y + i) * 320 + x), r.as_mut_ptr(), w); }
        }
    }
    pub fn draw(&self, g: &mut Gfx) {
        if self.wide == 0 { return; }
        let to = hidden(g);
        for (i, r) in self.dots.chunks_exact(self.wide).enumerate() {
            // SAFETY: it goes back where it came from.
            unsafe { core::ptr::copy_nonoverlapping(r.as_ptr(), to.add((self.at.1 + i) * 320 + self.at.0), self.wide); }
        }
    }
}

#[inline(never)]
pub fn text(g: &mut Gfx, mut x: i32, y: i32, s: &str, c: u8) {
    let to = hidden(g);
    for ch in s.chars() {
        if ch == ' ' { x += 4; continue; }
        let f = face(ch);
        let top = y + f.top as i32;
        if x < 0 || top < 0 || x + 8 > 320 || top + 10 > 240 { return; }
        // SAFETY: eight dots by ten rows from here are on the screen, as was just checked.
        let mut row = unsafe { to.add(top as usize * 320 + x as usize) };
        for bits in &f.rows[..f.h as usize] {
            let (mut b, mut p) = (*bits, row);
            while b != 0 { unsafe { if b & 0x80 != 0 { *p = c; } p = p.add(1); } b <<= 1; }
            row = unsafe { row.add(320) };
        }
        x += f.w as i32 + 1;
    }
}
#[inline(never)]
pub fn text_right(g: &mut Gfx, x: i32, y: i32, s: &str, c: u8) { text(g, x - text_w(s), y, s, c); }

#[inline(never)]
pub fn fill(g: &mut Gfx, x: i32, y: i32, w: i32, h: i32, c: u8) { g.set_color(c); g.fill_rect(x as _, y as _, w as _, h as _); }
// The library takes 32-bit numbers and then cuts them short again.
pub fn line(g: &mut Gfx, x: i32, y: i32, x1: i32, y1: i32) { g.line(x as _, y as _, x1 as _, y1 as _); }
pub fn frame(g: &mut Gfx, x: i32, y: i32, w: i32, h: i32) { g.rect(x as _, y as _, w as _, h as _); }
/// Builds made with LK_FPS set are for testing: wild kin come at every step, and there are numbers in the corner.
pub const TEST: bool = option_env!("LK_FPS").is_some();
/// Pictures a second, deepest stack and most memory used, in the corner. `last` is when the previous one was drawn.
pub fn speed(g: &mut Gfx, last: &mut u32) {
    if !TEST { return; }
    let now = ferrisce::time::ticks();
    let deep = ferrisce::stack::high_water().unwrap_or(0);
    let n = ferrisce::time::HZ / now.wrapping_sub(*last).max(1);
    *last = now;
    fill(g, 0, 0, 80, 12, INK);
    text(g, 2, 1, &alloc::format!("{n} {deep} {}", ferrisce::memory::stats().peak), CREAM);
}
/// A window framed in wood, in battle colours.
#[inline(never)]
pub fn panel(g: &mut Gfx, x: i32, y: i32, w: i32, h: i32) {
    fill(g, x + 1, y, w - 2, h, INK);
    fill(g, x, y + 1, w, h - 2, INK);
    g.set_color(WOOD);
    frame(g, x + 1, y + 1, w - 2, h - 2);
    fill(g, x + 3, y + 3, w - 6, h - 6, NAVY);
}
/// A bar, `n` of `max` full.
#[inline(never)]
pub fn bar(g: &mut Gfx, x: i32, y: i32, w: i32, n: i32, max: i32, c: u8) {
    fill(g, x - 1, y - 1, w + 2, 6, INK);
    fill(g, x, y, w, 4, TROUGH);
    let f = (w * n.clamp(0, max) + max - 1) / max.max(1);
    if f > 0 { fill(g, x, y, f, 4, c); }
}
#[inline(never)]
pub fn life(g: &mut Gfx, x: i32, y: i32, w: i32, n: i32, max: i32) { bar(g, x, y, w, n, max, if n * 2 > max { GREEN } else if n * 100 > max * 22 { YELLOW } else { RED }); }
