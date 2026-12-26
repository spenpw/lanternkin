//! Pictures of kin, which are squeezed in the archive and unpacked for as long as they are needed.
use lanternkin_core::int::i32;
use crate::{archive, paint::{blend, rgb}};
use alloc::{format, vec, vec::Vec};
use ferrisce::gfx::{Gfx, Sprite};

extern "C" { fn zx0_Decompress(to: *mut u8, from: *const u8); }

pub struct Pic {
    pub pal: Vec<u16>,
    size: (usize, usize),
    /// Width, height, and a byte for every dot, as GraphX likes it.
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
            let mut dots = vec![0; 2 + w * h];
            (dots[0], dots[1]) = (w as u8, h as u8);
            // SAFETY: the exporter squeezed exactly w * h bytes here, and there is room for them after the size.
            unsafe { zx0_Decompress(dots.as_mut_ptr().add(2), from.as_ptr()); }
            if up > 0 { for d in &mut dots[2..] { if *d != 0 { *d += up; } } }
            if flip { for r in dots[2..].chunks_exact_mut(w) { r.reverse(); } }
            return Some(Pic { pal, size: (w, h), dots });
        }
        None
    }
    pub fn width(&self) -> i32 { self.size.0 as i32 }
    pub fn height(&self) -> i32 { self.size.1 as i32 }
    /// Draws the top `rows` rows, with the top left at (x, y).
    pub fn draw(&mut self, g: &mut Gfx, x: i32, y: i32, rows: i32) {
        self.dots[1] = rows.clamp(0, self.height()) as u8;
        if self.dots[1] == 0 { return; }
        let n = 2 + self.size.0 * self.dots[1] as usize;
        if let Some(s) = Sprite::new(&self.dots[..n]) { g.sprite(s, x as isize, y as isize, true); }
    }
}
