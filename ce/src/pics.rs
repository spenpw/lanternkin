//! Pictures of kin, which are squeezed in the archive and unpacked for as long as they are needed.
use lanternkin_core::int::i32;
use crate::{archive, paint::{blend, rgb}};
use alloc::{format, vec, vec::Vec};
use crate::screen::Gfx;

extern "C" { fn zx0_Decompress(to: *mut u8, from: *const u8); }

pub struct Pic {
    pub pal: Vec<u16>,
    size: (usize, usize),
    /// A byte for every dot.
    dots: Vec<u8>,
}
impl Pic {
    /// Finds a kin's picture in the files called `pack` and a number. Its dots are numbered from 1 in the big ones, and
    /// `up` is added to that.
    pub fn load(pack: &str, sp: u16, up: u8, flip: bool, gild: bool) -> Option<Pic> {
        for i in 0..10 {
            let b = archive::file(&format!("{pack}{i}"))?;
            let two = |at: usize| Some(u16::from_le_bytes([*b.get(at)?, *b.get(at + 1)?]));
            let Some(e) = (0..two(0)? as usize).map(|e| 2 + e * 4).find(|e| two(*e) == Some(sp)) else { continue };
            let at = two(e + 2)? as usize;
            let (n, w, h) = (*b.get(at)? as usize, *b.get(at + 1)? as usize, *b.get(at + 2)? as usize);
            let mut pal = Vec::with_capacity(n);
            for c in 0..n { pal.push(two(at + 3 + c * 2)?); }
            if gild { for c in &mut pal { *c = blend(*c, rgb(0xffd060), 13); } }
            let from = b.get(at + 3 + n * 2..)?;
            let mut dots = vec![0; w * h];
            // SAFETY: the exporter squeezed exactly w * h bytes here, and there is room for them.
            unsafe { zx0_Decompress(dots.as_mut_ptr(), from.as_ptr()); }
            if up > 0 { for d in &mut dots { if *d != 0 { *d += up; } } }
            if flip { for r in dots.chunks_exact_mut(w) { r.reverse(); } }
            return Some(Pic { pal, size: (w, h), dots });
        }
        None
    }
    pub fn width(&self) -> i32 { self.size.0 as i32 }
    pub fn height(&self) -> i32 { self.size.1 as i32 }
    /// Draws the top `rows` rows, with the top left at (x, y).
    pub fn draw(&self, g: &mut Gfx, x: i32, y: i32, rows: i32) {
        g.sprite(&self.dots[..self.size.0 * rows.clamp(0, self.height()) as usize], self.width(), x, y);
    }
}
