//! The display. This does what the game needs of the GraphX library, which is loaded whole into the same memory as the
//! program and takes 11 KB of it. This takes about one.
use lanternkin_core::int::i32;
use core::ptr::{copy_nonoverlapping, read_volatile, write_bytes, write_volatile};

extern "C" { fn os_DrawStatusBar(); }

/// Copies `n` dots, but not those that are 0. `n` is at least 1.
type Row = unsafe extern "C" fn(to: *mut u8, from: *const u8, n: u8);
/// That, for the processor itself: pictures are most of the work in a battle, and this is far quicker than what the compiler
/// makes of the same loop. The compiler takes no assembly. All jumps are relative, so it can lie anywhere.
static ROW: [u8; 26] = [
    0xFD, 0x21, 0, 0, 0, // ld iy, 0
    0xFD, 0x39, //          add iy, sp
    0xFD, 0x17, 3, //       ld de, (iy + 3)
    0xFD, 0x27, 6, //       ld hl, (iy + 6)
    0xFD, 0x46, 9, //       ld b, (iy + 9)
    0x7E, //             1: ld a, (hl)
    0xB7, //                or a, a
    0x28, 1, //             jr z, 2f
    0x12, //                ld (de), a
    0x23, //             2: inc hl
    0x13, //                inc de
    0x10, 0xF7, //          djnz 1b
    0xC9, //                ret
];

const VRAM: *mut u8 = 0xD40000 as *mut u8;
const DOTS: usize = 320 * 240;
/// The display's own registers: what it shows, what is drawn on (it doesn't use that one itself), how, and since when.
const SHOWN: *mut *mut u8 = 0xE30010 as *mut *mut u8;
const DRAWN: *mut *mut u8 = 0xE30014 as *mut *mut u8;
const CONTROL: *mut u16 = 0xE30018 as *mut u16;
const HAPPENED: *const u8 = 0xE30020 as *const u8;
const FORGET: *mut u8 = 0xE30028 as *mut u8;
const PALETTE: *mut u16 = 0xE30200 as *mut u16;
/// The display has begun to show what SHOWN says.
const TAKEN: u8 = 4;

/// The display in 8-bit mode, with two screens to draw on in turn. Everything is cut to the 320x240 dots there are.
pub struct Gfx { colour: u8 }

/// Black until there are colours.
pub fn begin() -> Gfx {
    // SAFETY: this is all the display's own memory, which nothing else uses while the game runs.
    unsafe {
        write_bytes(VRAM, 0, DOTS * 2);
        write_bytes(PALETTE, 0, 512);
        write_volatile(SHOWN, VRAM);
        write_volatile(DRAWN, VRAM.add(DOTS));
        write_volatile(CONTROL, 0x927);
    }
    Gfx { colour: 0 }
}
/// Gives the display back to the calculator, as a `Gfx` does when it goes. Also for when the program is about to stop short.
pub fn end() {
    // SAFETY: as above, and this is how the calculator itself has the display.
    unsafe {
        write_bytes(VRAM, 0xFF, DOTS * 2);
        write_volatile(SHOWN, VRAM);
        write_volatile(CONTROL, 0x92D);
        os_DrawStatusBar();
    }
}
impl Drop for Gfx { fn drop(&mut self) { end(); } }

// SAFETY, for all of these: a `Gfx` shows that the display is in 8-bit mode, DRAWN is always one of the two screens, and
// what is written has been cut to that.
impl Gfx {
    /// The screen that isn't being shown, 320 dots a row. Wait for the last swap before writing to it.
    pub fn hidden(&self) -> *mut u8 { unsafe { read_volatile(DRAWN) } }
    /// The one that is.
    pub fn shown(&self) -> *const u8 { unsafe { read_volatile(SHOWN).cast_const() } }
    pub fn set_palette(&mut self, colours: &[u16], first: u8) {
        let n = colours.len().min(256 - first as usize);
        unsafe { copy_nonoverlapping(colours.as_ptr(), PALETTE.add(first as usize), n); }
    }
    pub fn set_color(&mut self, c: u8) { self.colour = c; }
    pub fn swap(&mut self) {
        let (shown, hidden) = (self.shown().cast_mut(), self.hidden());
        unsafe { write_volatile(SHOWN, hidden); write_volatile(DRAWN, shown); write_volatile(FORGET, TAKEN); }
    }
    /// Until the display shows the new screen, so that the old one can be drawn on.
    pub fn wait(&mut self) { while unsafe { read_volatile(HAPPENED) } & TAKEN == 0 {} }

    pub fn fill_screen(&mut self, c: u8) { unsafe { write_bytes(self.hidden(), c, DOTS); } }
    #[inline(never)]
    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let (x0, y0, x1, y1) = (x.max(0), y.max(0), (x + w).min(320), (y + h).min(240));
        if x0 >= x1 || y0 >= y1 { return; }
        let mut row = self.hidden().wrapping_add((y0 * 320 + x0) as usize);
        for _ in y0..y1 { unsafe { write_bytes(row, self.colour, (x1 - x0) as usize); } row = row.wrapping_add(320); }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for (x, y, w, h) in [(x, y, w, 1), (x, y + h - 1, w, 1), (x, y, 1, h), (x + w - 1, y, 1, h)] { self.fill_rect(x, y, w, h); }
    }
    #[inline(never)]
    pub fn line(&mut self, mut x: i32, mut y: i32, x1: i32, y1: i32) {
        let (dx, dy) = ((x1 - x).abs(), -(y1 - y).abs());
        let (sx, sy) = ((x1 - x).signum(), (y1 - y).signum());
        let mut e = dx + dy;
        loop {
            self.fill_rect(x, y, 1, 1);
            if x == x1 && y == y1 { return; }
            let two = e * 2;
            if two >= dy { e += dy; x += sx; }
            if two <= dx { e += dx; y += sy; }
        }
    }
    #[inline(never)]
    pub fn fill_circle(&mut self, x: i32, y: i32, r: i32) {
        let mut half = r;
        for d in 0..=r {
            while half * half + d * d > r * r + r { half -= 1; }
            for y in [y - d, y + d] { self.fill_rect(x - half, y, half * 2 + 1, 1); }
        }
    }
    /// Dots in rows of `w`, up to 255; 0 is see-through.
    #[inline(never)]
    pub fn sprite(&mut self, dots: &[u8], w: i32, x: i32, y: i32) {
        if x <= -w || x >= 320 { return; }
        let (left, right) = ((-x).max(0) as usize, (320 - x).min(w) as usize);
        // SAFETY: ROW is that function.
        let row: Row = unsafe { core::mem::transmute(ROW.as_ptr()) };
        for (y, r) in (y..).zip(dots.chunks_exact(w as usize)) {
            if y < 0 || y >= 240 { continue; }
            let to = self.hidden().wrapping_add((y * 320 + x + left as i32) as usize);
            unsafe { row(to, r[left..right].as_ptr(), (right - left) as u8); }
        }
    }
}
