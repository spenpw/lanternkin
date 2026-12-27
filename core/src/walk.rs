//! Directions, which ground can be walked on, and a walker that moves from tile to tile.
use crate::pad::Pad;

pub const UP: u8 = 0;
pub const DOWN: u8 = 1;
pub const LEFT: u8 = 2;
pub const RIGHT: u8 = 3;
pub fn delta(d: u8) -> (i32, i32) {
    [(0, -1), (0, 1), (-1, 0), (1, 0)][d as usize & 3]
}
pub fn solid(c: char) -> bool {
    !".,:\"_rxosu=nDVq".contains(c)
}
pub fn wild_tile(c: char) -> bool {
    "\"un".contains(c)
}

/// Pixels to a tile, on screens with one pixel to a logical unit.
pub const TILE: i32 = 16;

/// Someone walking a grid, with a friend one tile behind. Used by editions that don't run the whole of the full game's `game`.
#[derive(Clone, Debug, PartialEq)]
pub struct Walker {
    pub at: (i32, i32),
    pub dir: u8,
    from: (i32, i32),
    tail: (i32, i32),
    tail_from: (i32, i32),
    pub tail_dir: u8,
    moving: bool,
    /// Pixels walked into the current step, or, just after one, how far the last frame would have gone past it.
    gone: i32,
    steps: u8,
}
impl Walker {
    pub fn new(at: (i32, i32), dir: u8) -> Self {
        Walker {
            at,
            dir,
            from: at,
            tail: at,
            tail_from: at,
            tail_dir: dir,
            moving: false,
            gone: 0,
            steps: 0,
        }
    }
    pub fn moving(&self) -> bool {
        self.moving
    }
    /// The tile being faced.
    pub fn facing(&self) -> (i32, i32) {
        let d = delta(self.dir);
        (self.at.0 + d.0, self.at.1 + d.1)
    }
    /// Moves on by `speed` pixels. True on reaching the next tile, which is the time to see what is there.
    pub fn advance(&mut self, speed: i32) -> bool {
        self.gone = if self.moving { self.gone + speed } else { 0 };
        if self.gone < TILE {
            return false;
        }
        (self.from, self.tail_from) = (self.at, self.tail);
        (self.gone, self.moving) = (self.gone - TILE, false);
        true
    }
    /// Sets off if a direction is held and the way is free. Call it every frame, after `advance`.
    pub fn begin(&mut self, pad: &Pad, blocked: impl Fn(i32, i32) -> bool) {
        if self.moving {
            return;
        }
        let held = [(Pad::UP, UP), (Pad::DOWN, DOWN), (Pad::LEFT, LEFT), (Pad::RIGHT, RIGHT)];
        let Some(&(_, d)) = held.iter().find(|h| pad.held(h.0)) else { return };
        self.dir = d;
        let to = self.facing();
        if blocked(to.0, to.1) {
            return;
        }
        (self.tail_from, self.tail) = (self.tail, self.at);
        self.tail_dir = match (self.tail.0 - self.tail_from.0, self.tail.1 - self.tail_from.1) {
            (1, _) => RIGHT,
            (-1, _) => LEFT,
            (_, 1) => DOWN,
            (_, -1) => UP,
            _ => d,
        };
        (self.from, self.at) = (self.at, to);
        self.steps = self.steps.wrapping_add(1);
        self.moving = true;
    }
    fn between(&self, a: (i32, i32), b: (i32, i32)) -> (i32, i32) {
        let k = if self.moving { self.gone } else { TILE };
        (a.0 * TILE + (b.0 - a.0) * k, a.1 * TILE + (b.1 - a.1) * k)
    }
    /// Top left of the walker's tile, in pixels.
    pub fn pos(&self) -> (i32, i32) {
        self.between(self.from, self.at)
    }
    pub fn tail_pos(&self) -> (i32, i32) {
        self.between(self.tail_from, self.tail)
    }
    /// 0 standing, 1 left foot, 2 right foot.
    pub fn stride(&self) -> usize {
        if self.moving && self.gone < TILE * 7 / 10 {
            1 + (self.steps & 1) as usize
        } else {
            0
        }
    }
}

/// Where the view starts on a map `span` long, keeping `p` in the middle without leaving the map.
pub fn camera(p: i32, span: i32, view: i32) -> i32 {
    if span <= view {
        (span - view) / 2
    } else {
        (p - view / 2 + TILE / 2).clamp(0, span - view)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tick(w: &mut Walker, p: &Pad, speed: i32, wall: impl Fn(i32, i32) -> bool) -> bool {
        let l = w.advance(speed);
        w.begin(p, wall);
        l
    }
    fn pad(b: u16) -> Pad {
        let mut p = Pad::default();
        p.feed(b);
        p
    }
    #[test]
    fn walks_a_tile_and_the_friend_follows() {
        let mut w = Walker::new((5, 5), DOWN);
        for _ in 0..8 {
            tick(&mut w, &pad(Pad::RIGHT), 2, |_, _| false);
        }
        assert_eq!((w.at, w.pos()), ((6, 5), (94, 80)));
        tick(&mut w, &pad(Pad::DOWN), 2, |_, _| false);
        assert_eq!((w.at, w.pos(), w.dir), ((6, 6), (96, 80), DOWN));
        for _ in 0..8 {
            tick(&mut w, &pad(0), 2, |_, _| false);
        }
        assert!(!w.moving());
        assert_eq!((w.pos(), w.tail_pos()), ((96, 96), (96, 80)));
    }
    #[test]
    fn no_pixel_is_lost_between_steps() {
        let mut w = Walker::new((0, 0), RIGHT);
        let landed = (0..=64)
            .filter(|i| {
                let l = tick(&mut w, &pad(Pad::RIGHT), 3, |_, _| false);
                assert_eq!(w.pos().0, i * 3);
                l
            })
            .count();
        assert_eq!(landed, 12);
    }
    #[test]
    fn walls_turn_but_do_not_move() {
        let mut w = Walker::new((5, 5), DOWN);
        for _ in 0..40 {
            tick(&mut w, &pad(Pad::LEFT), 2, |x, _| x < 5);
        }
        assert_eq!((w.at, w.dir, w.moving(), w.facing()), ((5, 5), LEFT, false, (4, 5)));
    }
    #[test]
    fn camera_stays_on_the_map() {
        assert_eq!((camera(0, 512, 320), camera(496, 512, 320), camera(256, 512, 320)), (0, 192, 104));
        assert_eq!(camera(0, 200, 320), -60);
    }
}
