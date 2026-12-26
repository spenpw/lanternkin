//! Draws the place around the player. Its picture is squeezed in the archive, a square at a time, and only what comes into
//! view is unpacked. The rest of each frame is the last one, moved along: that is what makes walking quick.
use crate::{archive, paint::*};
use alloc::{format, rc::Rc, vec, vec::Vec};
use crate::screen::Gfx;
use lanternkin_core::{int::i32, tale::{Flags, Place}};

extern "C" { fn zx0_Decompress(to: *mut u8, from: *const u8); }

/// Dots a side in a square of picture; must match examples/ce_assets.
const SIDE: i32 = 64;
const AREA: usize = 64 * 64;
/// How many squares stay unpacked. A walk along either side of the screen needs up to six at a time.
const HELD: usize = 7;
/// Dots a side in everyone who walks about, and how far left of and above their tile that starts.
const BODY: i32 = 24;
const LEAN: (i32, i32) = (4, 9);

/// Left, top, right and bottom, on the screen or on the map.
type Rect = (i32, i32, i32, i32);
fn both(a: Rect, b: Rect) -> Option<Rect> { let r = (a.0.max(b.0), a.1.max(b.1), a.2.min(b.2), a.3.min(b.3)); (r.0 < r.2 && r.1 < r.3).then_some(r) }
const SCREEN: Rect = (0, 0, 320, 240);

struct Square { which: usize, used: u32, dots: Vec<u8> }
/// What a walker is standing on, by where that is on the map.
struct Under { at: (i32, i32), dots: Vec<u8> }

pub struct View {
    land: Rc<Place>,
    files: Vec<&'static [u8]>,
    held: Vec<Square>,
    extra: Vec<u8>,
    clock: u32,
    /// What part of the map the screen shows now, if it is any use for the next frame.
    at: Option<(i32, i32)>,
    under: Vec<Under>,
    /// Where a window lies over the picture.
    window: Option<Rect>,
}
/// Reading from the archive: None if a file is missing.
impl View {
    pub fn new(land: &Rc<Place>) -> Option<View> {
        let files: Vec<_> = (0..99).map_while(|i| archive::file(&format!("LKMAP{i}"))).collect();
        (!files.is_empty()).then(|| View { land: land.clone(), files, held: vec![], extra: vec![], clock: 0, at: None, under: vec![], window: None })
    }
    /// The next frame starts from nothing. Everything unpacked goes, which makes room for other things too.
    pub fn rest(&mut self) { (self.held, self.extra, self.under, self.at, self.window) = (vec![], vec![], vec![], None, None); }
    pub fn place(&mut self, land: &Rc<Place>) { if !Rc::ptr_eq(&self.land, land) { self.land = land.clone(); self.rest(); } }

    /// Makes sure a square is unpacked, with whatever is on it at the moment, and says where.
    #[inline(never)]
    fn square(&mut self, which: usize, flags: &Flags) -> Option<usize> {
        self.clock += 1;
        if let Some(i) = self.held.iter().position(|s| s.which == which) { self.held[i].used = self.clock; return Some(i); }
        let land = self.land.clone();
        let at = land.squares.get(which * 3..which * 3 + 3)?;
        let from = self.files.get(at[0] as usize)?.get(u16::from_le_bytes([at[1], at[2]]) as usize..)?;
        let i = if self.held.len() < HELD { self.held.push(Square { which, used: 0, dots: vec![0; AREA] }); self.held.len() - 1 }
            else { (0..HELD).min_by_key(|i| self.held[*i].used)? };
        (self.held[i].which, self.held[i].used) = (which, self.clock);
        // SAFETY: the exporter squeezed exactly this many bytes into every square, and layers are never bigger than one.
        unsafe { zx0_Decompress(self.held[i].dots.as_mut_ptr(), from.as_ptr()); }
        let across = (land.w * 16 + SIDE - 1) / SIDE;
        let (sx, sy) = (which as i32 % across * SIDE, which as i32 / across * SIDE);
        for o in &land.overlays {
            let (x, y) = (o.x - sx, o.y - sy);
            if x < 0 || y < 0 || x >= SIDE || y >= SIDE || !o.seen(flags) { continue; }
            let Some(from) = land.blobs.get(o.at..) else { continue };
            self.extra.resize(AREA, 0);
            unsafe { zx0_Decompress(self.extra.as_mut_ptr(), from.as_ptr()); }
            for (r, row) in self.extra.chunks_exact(o.w as usize).take(o.h as usize).enumerate() {
                let to = &mut self.held[i].dots[((y + r as i32) * SIDE + x) as usize..][..o.w as usize];
                for (a, b) in to.iter_mut().zip(row) { if *b != 0 { *a = *b; } }
            }
        }
        Some(i)
    }
    /// Draws this part of the map, given in its own dots, where the screen shows it.
    #[inline(never)]
    fn patch(&mut self, g: &mut Gfx, flags: &Flags, cam: (i32, i32), part: Rect) {
        let (w, h) = (self.land.w * 16, self.land.h * 16);
        let Some(part) = both(part, (0, 0, w, h)).and_then(|p| both(p, (cam.0, cam.1, cam.0 + 320, cam.1 + 240))) else { return };
        let across = (w + SIDE - 1) / SIDE;
        let to = g.hidden();
        for sy in part.1 / SIDE..=(part.3 - 1) / SIDE { for sx in part.0 / SIDE..=(part.2 - 1) / SIDE {
            let Some((x0, y0, x1, y1)) = both(part, (sx * SIDE, sy * SIDE, sx * SIDE + SIDE, sy * SIDE + SIDE)) else { continue };
            let Some(i) = self.square((sy * across + sx) as usize, flags) else { continue };
            let n = (x1 - x0) as usize;
            let mut from = self.held[i].dots[((y0 % SIDE) * SIDE + x0 % SIDE) as usize..].as_ptr();
            // SAFETY: the part lies within the square and, as was just checked, on the screen.
            unsafe {
                let mut row = to.add(((y0 - cam.1) * 320 + x0 - cam.0) as usize);
                for y in y0..y1 {
                    core::ptr::copy_nonoverlapping(from, row, n);
                    if y + 1 < y1 { (from, row) = (from.add(SIDE as usize), row.add(320)); }
                }
            }
        } }
    }
    /// The map from `cam` on, in the hidden screen, with nobody on it. Wait for the last swap before this.
    #[inline(never)]
    pub fn ground(&mut self, g: &mut Gfx, flags: &Flags, cam: (i32, i32)) {
        let old = self.at.replace(cam);
        let all = (cam.0, cam.1, cam.0 + 320, cam.1 + 240);
        let window = self.window.take();
        let under = core::mem::take(&mut self.under);
        let small = self.land.w < 20 || self.land.h < 15;
        let Some(old) = old.filter(|o| (o.0 - cam.0).abs() < 40 && (o.1 - cam.1).abs() < 40) else {
            // A small room sits in the middle of a dark screen.
            if small { g.fill_screen(INK); }
            return self.patch(g, flags, cam, all);
        };
        let (dx, dy) = (cam.0 - old.0, cam.1 - old.1);
        let (wide, tall) = (320 - dx.abs(), 240 - dy.abs());
        let (from, to) = (g.shown(), g.hidden());
        // SAFETY: both screens have 240 rows of 320 dots, and what is copied is on both.
        unsafe {
            if dx == 0 { core::ptr::copy_nonoverlapping(from.add((dy.max(0) * 320) as usize), to.add(((-dy).max(0) * 320) as usize), (tall * 320) as usize); }
            else {
                let mut a = from.add((dy.max(0) * 320 + dx.max(0)) as usize);
                let mut b = to.add(((-dy).max(0) * 320 + (-dx).max(0)) as usize);
                for y in 0..tall { core::ptr::copy_nonoverlapping(a, b, wide as usize); if y + 1 < tall { (a, b) = (a.add(320), b.add(320)); } }
            }
        }
        // Whoever was drawn last goes first.
        for u in under.iter().rev() { self.back(g, u, cam, None); }
        // Around a small room there is only dark, and the picture doesn't cover that.
        if let (Some(w), true) = (window, small) { fill(g, w.0, w.1, w.2 - w.0, w.3 - w.1, INK); }
        if let Some(w) = window { self.patch(g, flags, cam, (w.0 + old.0, w.1 + old.1, w.2 + old.0, w.3 + old.1)); }
        if dy != 0 { self.patch(g, flags, cam, if dy > 0 { (all.0, all.3 - dy, all.2, all.3) } else { (all.0, all.1, all.2, all.1 - dy) }); }
        if dx != 0 { self.patch(g, flags, cam, if dx > 0 { (all.2 - dx, all.1, all.2, all.3) } else { (all.0, all.1, all.0 - dx, all.3) }); }
    }
    /// Puts back what somebody was standing on, or only the dots that `mask` names on one tile: where on the map, and its rows.
    fn back(&self, g: &mut Gfx, u: &Under, cam: (i32, i32), mask: Option<((i32, i32), &[u8])>) {
        let to = g.hidden();
        let box_ = (u.at.0, u.at.1, u.at.0 + BODY, u.at.1 + BODY);
        let Some(r) = both(box_, (cam.0, cam.1, cam.0 + 320, cam.1 + 240)) else { return };
        let Some(((mx, my), rows)) = mask else {
            for y in r.1..r.3 {
                let from = &u.dots[((y - u.at.1) * BODY + r.0 - u.at.0) as usize..][..(r.2 - r.0) as usize];
                // SAFETY: these dots are on the screen, as was just checked.
                unsafe { core::ptr::copy_nonoverlapping(from.as_ptr(), to.add(((y - cam.1) * 320 + r.0 - cam.0) as usize), from.len()); }
            }
            return;
        };
        for (i, m) in rows.chunks_exact(2).enumerate() {
            let (y, mut bits) = (my + i as i32, u16::from_be_bytes([m[0], m[1]]));
            if y < r.1 || y >= r.3 { continue; }
            let mut x = mx;
            while bits != 0 {
                // SAFETY: the dot was just found to be on the screen.
                if bits & 0x8000 != 0 && x >= r.0 && x < r.2 { unsafe { *to.add(((y - cam.1) * 320 + x - cam.0) as usize) = u.dots[((y - u.at.1) * BODY + x - u.at.0) as usize]; } }
                bits <<= 1;
                x += 1;
            }
        }
    }
    /// Draws somebody whose tile is at (x, y) on the map with `f`, which gets the corner of their picture on the screen, `up`
    /// dots above the ground. Then come the treetops and the like that hide them.
    #[inline(never)]
    pub fn walker(&mut self, g: &mut Gfx, (x, y): (i32, i32), up: i32, f: &mut dyn FnMut(&mut Gfx, i32, i32)) {
        let Some(cam) = self.at else { return };
        let at = (x - LEAN.0, y - LEAN.1 - up);
        let mut u = Under { at, dots: vec![0; (BODY * BODY) as usize] };
        if let Some(r) = both((at.0, at.1, at.0 + BODY, at.1 + BODY), (cam.0, cam.1, cam.0 + 320, cam.1 + 240)) {
            let from = g.hidden();
            for y in r.1..r.3 {
                let to = &mut u.dots[((y - at.1) * BODY + r.0 - at.0) as usize..][..(r.2 - r.0) as usize];
                // SAFETY: these dots are on the screen, as was just checked.
                unsafe { core::ptr::copy_nonoverlapping(from.add(((y - cam.1) * 320 + r.0 - cam.0) as usize), to.as_mut_ptr(), to.len()); }
            }
        }
        f(g, at.0 - cam.0, at.1 - cam.1);
        let land = self.land.clone();
        let row = (y + 15) / 16;
        for (ty, half) in [(row - 1, 32), (row, 0)] {
            for tx in (x - 4).div_euclid(16)..=(x + 19).div_euclid(16) {
                if tx < 0 || ty < 0 || tx >= land.w || ty >= land.h { continue; }
                let t = (ty * land.w + tx) as usize * 2;
                let Some(at) = land.tops.get(t..t + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize) else { continue };
                if let Some(mask) = land.tops.get(at + half..at + half + 32).filter(|_| at > 0) { self.back(g, &u, cam, Some(((tx * 16, ty * 16), mask))); }
            }
        }
        self.under.push(u);
    }
    /// Says that a window was drawn over this part of the screen, so that the picture comes back once it is gone.
    pub fn over(&mut self, r: Rect) { self.window = both(r, SCREEN); }
}
