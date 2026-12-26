//! The font: which signs it has, how wide words are, and where lines break. The shapes are in font.txt.
use super::*;

pub struct Glyph {
    pub(super) w: i32,
    pub(super) top: i32,
    /// Shape at RES times the drawn size, with stair-steps rounded off.
    pub(super) fine: Vec<Vec<bool>>,
}

/// Scale2x: doubles a bitmap while smoothing diagonals and corners.
pub(super) fn smooth(g: &[Vec<bool>]) -> Vec<Vec<bool>> {
    let at = |x: i32, y: i32| {
        y >= 0 && x >= 0 && g.get(y as usize).and_then(|r| r.get(x as usize)).copied().unwrap_or(false)
    };
    let (w, h) = (g[0].len() as i32, g.len() as i32);
    let mut out = vec![vec![false; w as usize * 2]; h as usize * 2];
    for y in 0..h {
        for x in 0..w {
            let (e, b, d, f, n) = (at(x, y), at(x, y - 1), at(x - 1, y), at(x + 1, y), at(x, y + 1));
            let (i, j) = (x as usize * 2, y as usize * 2);
            // Rounding a corner off is always fine; filling one in is only for true diagonals,
            // otherwise the joints of letters like "t" clog up.
            let pick = |v: bool, dx: i32, dy: i32| if v && !e && at(x + dx, y + dy) { e } else { v };
            out[j][i] = if d == b && b != f && d != n { pick(d, -1, -1) } else { e };
            out[j][i + 1] = if b == f && b != d && f != n { pick(f, 1, -1) } else { e };
            out[j + 1][i] = if d == n && d != b && n != f { pick(d, -1, 1) } else { e };
            out[j + 1][i + 1] = if n == f && d != n && b != f { pick(f, 1, 1) } else { e };
        }
    }
    out
}

pub(super) fn glyph(ch: char) -> &'static Glyph {
    static F: OnceLock<Vec<Option<Glyph>>> = OnceLock::new();
    let f = F.get_or_init(|| {
        let mut v: Vec<Option<Glyph>> = (0..128).map(|_| None).collect();
        for l in include_str!("font.txt").lines().filter(|l| l.len() > 4) {
            let ch = l.as_bytes()[0] as usize;
            let top = (l.as_bytes()[2] - b'0') as i32;
            let rows: Vec<&str> = l[4..].trim().split('/').collect();
            let bits: Vec<Vec<bool>> = rows.iter().map(|r| r.bytes().map(|b| b == b'#').collect()).collect();
            v[ch] = Some(Glyph { w: rows[0].len() as i32, top, fine: smooth(&bits) });
        }
        v
    });
    f.get(ch as usize).and_then(|g| g.as_ref()).unwrap_or_else(|| f[b'?' as usize].as_ref().unwrap())
}

pub fn has_glyph(ch: char) -> bool {
    ch == ' ' || ch == '\n' || ch == '?' || (ch.is_ascii() && !std::ptr::eq(glyph(ch), glyph('?')))
}

pub fn text_w(s: &str) -> i32 {
    s.chars().map(|c| if c == ' ' { 4 } else { glyph(c).w + 1 }).sum()
}

pub fn wrap(s: &str, w: i32) -> Vec<String> {
    let mut out = vec![];
    for para in s.split('\n') {
        let mut line = String::new();
        for word in para.split(' ') {
            let cand = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if text_w(&cand) > w && !line.is_empty() {
                out.push(std::mem::replace(&mut line, word.to_string()));
            } else {
                line = cand;
            }
        }
        out.push(line);
    }
    out
}
