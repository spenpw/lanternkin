//! What is where at this point in the story, and where somebody can stand.

use crate::features::puzzle::Live;
use crate::features::{bicycle, lessons, skills};
use crate::game::Game;
use crate::story;
use crate::world::maps::{delta, item_flag, solid, Ent, Map, F_END, F_START, MAPS};

impl Game {
    pub fn m(&self) -> &'static Map {
        &MAPS[self.map]
    }

    /// Terrain as it is at this point in the story.
    pub fn tile(&self, m: usize, x: i32, y: i32) -> char {
        MAPS[m].tile_in(x, y, &self.flags)
    }

    /// Who or what is at this spot at this point in the story, seen through any condition.
    pub fn here(&self, m: usize, x: i32, y: i32) -> Option<&'static Ent> {
        let mut e = MAPS[m].ent(x, y)?;
        while let Ent::If(w, _, inner) = e {
            if !w.holds(&self.flags) {
                return None;
            }
            e = inner;
        }
        Some(e)
    }

    /// Which entities currently stand on the map and block the way.
    pub(crate) fn present(&self, e: &Ent) -> bool {
        match e {
            Ent::Fog(f) => !self.flags[*f],
            Ent::Item(i, ..) => !self.flags[item_flag(*i)],
            Ent::Nook(i, _) => !self.cleared[*i],
            Ent::Guardian(_, _, f) => !self.flags[*f],
            Ent::Trial => self.flags[F_END],
            Ent::Starter(_) => !self.flags[F_START],
            Ent::Boss => !self.flags[F_END],
            Ent::Later(f, ..) | Ent::Stall(_, _, f) => self.flags[*f],
            Ent::If(w, _, e) => w.holds(&self.flags) && self.present(e),
            Ent::Mist(w, _) => !w.holds(&self.flags),
            Ent::Thing(t) => t.solid,
            Ent::Warp(..) | Ent::Piece(_) => false,
            _ => true,
        }
    }

    pub fn blocked(&self, m: usize, x: i32, y: i32) -> bool {
        solid(self.tile(m, x, y))
            || self.here(m, x, y).is_some_and(|e| self.present(e))
            || (m == self.puzzle.map && self.puzzle.solid(x, y))
            || (m == self.map && story::blocks(self, x, y))
            || lessons::at(m, x, y, &self.lessons).is_some()
            || bicycle::at(m, x, y, &self.flags).is_some()
    }

    /// This spot if someone can stand there, or else the nearest one that isn't walled in. None if the whole map is.
    pub(super) fn open_spot(&self, m: usize, x: i32, y: i32) -> Option<(i32, i32)> {
        let live = Live::new(m, &self.flags);
        let open = |x: i32, y: i32| {
            !solid(self.tile(m, x, y))
                && !live.solid(x, y)
                && !self.here(m, x, y).is_some_and(|e| self.present(e))
                && lessons::at(m, x, y, &self.lessons).is_none()
                && bicycle::at(m, x, y, &self.flags).is_none()
        };
        // In an unsolved puzzle room, `settle_pos` goes to the bell from wherever this is.
        if open(x, y) || live.safe(x, y).is_some() || skills::swimmable(m, x, y) {
            return Some((x, y));
        }
        let (w, h) = (MAPS[m].w(), MAPS[m].h());
        let (x, y) = (x.clamp(0, w - 1), y.clamp(0, h - 1));
        // Everywhere that someone coming in through a door could walk to.
        let mut q: Vec<(i32, i32)> = (0..w * h)
            .map(|i| (i % w, i / w))
            .filter(|p| open(p.0, p.1) && matches!(self.here(m, p.0, p.1), Some(Ent::Warp(..))))
            .collect();
        let mut seen = q.clone();
        let mut new = vec![true; (w * h) as usize];
        for p in &q {
            new[(p.1 * w + p.0) as usize] = false;
        }
        while let Some(p) = q.pop() {
            for d in 0..4 {
                let n = (p.0 + delta(d).0, p.1 + delta(d).1);
                if open(n.0, n.1) && std::mem::take(&mut new[(n.1 * w + n.0) as usize]) {
                    seen.push(n);
                    q.push(n);
                }
            }
        }
        seen.into_iter()
            .filter(|p| !matches!(self.here(m, p.0, p.1), Some(Ent::Warp(..))))
            .min_by_key(|p| ((p.0 - x).pow(2) + (p.1 - y).pow(2), p.1, p.0))
    }

    pub(crate) fn settle_pos(&mut self) {
        self.been[self.map] = true;
        self.story.rested.clear();
        self.puzzle = Live::new(self.map, &self.flags);
        if let Some(p) = self.puzzle.safe(self.x, self.y) {
            (self.x, self.y) = p;
        }
        self.from = (self.x, self.y);
        self.tail = (self.x, self.y, self.dir);
        self.tail_from = (self.x, self.y);
        self.prog = 0;
    }
}
