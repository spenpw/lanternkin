//! The game's letters, and how text is broken into lines, so that it sits the same way on every screen.
#[cfg(target_arch = "ez80")]
use crate::int::i32;
use alloc::{format, string::String, vec, vec::Vec};

/// A letter: its width and height, the empty rows above it, and its rows with the leftmost dot in the top bit.
#[derive(Clone, Copy)]
pub struct Face { pub w: u8, pub h: u8, pub top: u8, pub rows: [u8; 10] }

/// By ASCII code. Letters without a shape have width 0.
pub static FACES: [Face; 128] = read(include_bytes!("font.txt"));

/// Each line is a letter, the rows above it, and its rows from top to bottom with `/` between them.
const fn read(f: &[u8]) -> [Face; 128] {
    let mut v = [Face { w: 0, h: 0, top: 0, rows: [0; 10] }; 128];
    let mut i = 0;
    while i < f.len() {
        let start = i;
        while i < f.len() && f[i] != b'\n' { i += 1; }
        if i - start > 4 {
            let mut g = Face { w: 0, h: 1, top: f[start + 2] - b'0', rows: [0; 10] };
            let (mut k, mut x) = (start + 4, 0);
            while k < i {
                match f[k] {
                    b'/' => { g.h += 1; x = 0; }
                    b'#' | b'.' => {
                        if f[k] == b'#' { g.rows[g.h as usize - 1] |= 0x80 >> x; }
                        x += 1;
                        if x > g.w { g.w = x; }
                    }
                    _ => {}
                }
                k += 1;
            }
            v[f[start] as usize] = g;
        }
        i += 1;
    }
    v
}

pub fn face(ch: char) -> &'static Face { FACES.get(ch as usize).filter(|f| f.w > 0).unwrap_or(&FACES[b'?' as usize]) }
pub fn has_glyph(ch: char) -> bool { ch == ' ' || ch == '\n' || FACES.get(ch as usize).is_some_and(|f| f.w > 0) }
pub fn text_w(s: &str) -> i32 { s.chars().map(|c| if c == ' ' { 4 } else { face(c).w as i32 + 1 }).sum() }

pub fn wrap(s: &str, w: i32) -> Vec<String> {
    let mut out = vec![];
    for para in s.split('\n') {
        let mut line = String::new();
        for word in para.split(' ') {
            let cand = if line.is_empty() { word.into() } else { format!("{line} {word}") };
            if text_w(&cand) > w && !line.is_empty() {
                out.push(core::mem::replace(&mut line, word.into()));
            } else {
                line = cand;
            }
        }
        out.push(line);
    }
    out
}
