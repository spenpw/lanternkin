//! Lanternkin on the TI-84 Plus CE: walk around a village, with a kin behind you.
#![no_std]
#![no_main]
use ferrisce::{gfx::{Gfx, Sprite}, keypad as key, os, time::FrameClock};
use lanternkin_core::{walk::{camera, solid, Walker, DOWN, LEFT}, Pad};

mod map { include!("../gen/map.rs"); }
use map::*;

const STRIP: usize = 96;
const STRIPS: usize = (H as usize * 16).div_ceil(STRIP);
const WIDE: usize = W as usize * 16;
const INK: u8 = 1;
const CREAM: u8 = 2;
const AMBER: u8 = 3;

static HERO: [&[u8]; 9] = [
    include_bytes!("../gen/hero0.bin"), include_bytes!("../gen/hero1.bin"), include_bytes!("../gen/hero2.bin"),
    include_bytes!("../gen/hero3.bin"), include_bytes!("../gen/hero4.bin"), include_bytes!("../gen/hero5.bin"),
    include_bytes!("../gen/hero6.bin"), include_bytes!("../gen/hero7.bin"), include_bytes!("../gen/hero8.bin"),
];
static KIN: &[u8] = include_bytes!("../gen/kin.bin");

extern "C" {
    fn ti_Open(name: *const u8, mode: *const u8) -> u8;
    fn ti_Close(handle: u8) -> isize;
    fn ti_GetSize(handle: u8) -> u16;
    fn ti_GetDataPtr(handle: u8) -> *const u8;
}

/// The map's picture, read where it lies in the archive.
struct Picture([&'static [u8]; STRIPS]);
impl Picture {
    fn open() -> Option<Self> {
        let mut strips: [&'static [u8]; STRIPS] = [&[]; STRIPS];
        for (i, s) in strips.iter_mut().enumerate() {
            let name = [b'L', b'K', b'M', b'A', b'P', b'0' + i as u8, 0];
            let want = STRIP.min(H as usize * 16 - i * STRIP) * WIDE;
            // SAFETY: names are NUL-terminated. The data stays put while the program runs, since nothing here
            // creates, archives or deletes a variable, and the slice is no longer than the variable.
            unsafe {
                let h = ti_Open(name.as_ptr(), b"r\0".as_ptr());
                if h == 0 { return None; }
                let (p, n) = (ti_GetDataPtr(h), ti_GetSize(h) as usize);
                ti_Close(h);
                if p.is_null() || n != want { return None; }
                *s = core::slice::from_raw_parts(p, n);
            }
        }
        Some(Picture(strips))
    }
    /// Fill the hidden screen with the view from (cx, cy), which must lie on the map.
    fn draw(&self, g: &mut Gfx, cx: usize, cy: usize) {
        g.wait();
        // SAFETY: GraphX keeps the address of the 320x240 buffer it draws to here, and `g` shows it is running.
        let mut to = unsafe { *(0xE30014 as *const *mut u8) };
        for y in cy..cy + 240 {
            let row = &self.0[y / STRIP][y % STRIP * WIDE + cx..][..320];
            // SAFETY: 240 rows of 320 bytes, and the row was just checked.
            unsafe { core::ptr::copy_nonoverlapping(row.as_ptr(), to, 320); to = to.add(320); }
        }
    }
}

fn blocked(x: i32, y: i32) -> bool { x < 0 || y < 0 || x >= W || y >= H || solid(GRID[(y * W + x) as usize] as char) }

fn buttons(k: &key::State) -> u16 {
    [(key::UP, Pad::UP), (key::DOWN, Pad::DOWN), (key::LEFT, Pad::LEFT), (key::RIGHT, Pad::RIGHT), (key::SECOND, Pad::A), (key::ENTER, Pad::A), (key::ALPHA, Pad::B)]
        .iter().fold(0, |b, (k1, p)| if k.is_down(*k1) { b | p } else { b })
}

/// Draw a 24x24 picture so that its feet stand on the tile at (x, y), turned round if `flip`.
fn stand(g: &mut Gfx, data: &[u8], x: i32, y: i32, flip: bool) {
    let mut back = [0u8; 2 + 24 * 24];
    let data = if flip {
        back[..2].copy_from_slice(&data[..2]);
        for (a, b) in back[2..].chunks_exact_mut(24).zip(data[2..].chunks_exact(24)) { for i in 0..24 { a[i] = b[23 - i]; } }
        &back[..]
    } else { data };
    if let Some(s) = Sprite::new(data) { g.sprite(s, (x - 4) as isize, (y - 9) as isize, true); }
}

fn dialog(g: &mut Gfx, text: &str) {
    g.set_color(INK);
    g.fill_rect(6, 180, 308, 54);
    g.set_color(AMBER);
    g.rect(8, 182, 304, 50);
    g.set_text_colors(CREAM, 0, 0);
    for (i, l) in text.split('\n').enumerate() { g.text(16, 190 + i as i32 * 13, l.as_bytes()); }
}

ferrisce::entry!(run);
fn run() -> u8 {
    let Some(pic) = Picture::open() else {
        os::clear_home();
        os::print("LKMAP files are missing.");
        os::wait_key();
        return 1;
    };
    let mut g = Gfx::begin();
    g.set_palette(&PALETTE, 0);
    g.transparent_color(0);
    g.draw_to_buffer();
    let mut pad = Pad::default();
    let mut me = Walker::new(START, DOWN);
    let mut talk: Option<(&'static [&'static str], usize)> = None;
    let mut clock = FrameClock::new(30);
    loop {
        let keys = key::scan();
        if keys.is_down(key::CLEAR) { break; }
        pad.feed(buttons(&keys));
        if let Some((t, page)) = talk {
            if pad.hit(Pad::A | Pad::B) { talk = (page + 1 < t.len()).then_some((t, page + 1)); }
        } else {
            me.tick(&pad, if pad.held(Pad::B) { 4 } else { 2 }, blocked);
            if pad.hit(Pad::A) && !me.moving() {
                let f = me.facing();
                talk = TALK.iter().find(|t| (t.0, t.1) == f).map(|t| (t.2, 0));
            }
        }
        let ((x, y), (tx, ty)) = (me.pos(), me.tail_pos());
        let (cx, cy) = (camera(x, W * 16, 320), camera(y, H * 16, 240));
        pic.draw(&mut g, cx as usize, cy as usize);
        let kin = |g: &mut Gfx| if (tx, ty) != (x, y) { stand(g, KIN, tx - cx, ty - cy, me.tail_dir == LEFT) };
        if ty <= y { kin(&mut g); }
        stand(&mut g, HERO[(me.dir as usize).min(2) * 3 + me.stride()], x - cx, y - cy, me.dir == LEFT);
        if ty > y { kin(&mut g); }
        if let Some((t, page)) = talk { dialog(&mut g, t[page]); }
        g.swap();
        if let Some(c) = &mut clock { c.wait(); }
    }
    key::reset();
    0
}
