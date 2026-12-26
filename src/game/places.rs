//! What is where at this point in the story, and where somebody can stand.

use crate::features::puzzle::Live;
use crate::features::{hooks, skills};
use crate::game::Game;
use crate::world::maps::{delta, item_flag, solid, Entity, Map, F_END, F_START, MAPS};

impl Game {
    pub fn this_map(&self) -> &'static Map {
        &MAPS[self.map]
    }

    /// Terrain as it is at this point in the story.
    pub fn tile(&self, map: usize, x: i32, y: i32) -> char {
        MAPS[map].tile_in(x, y, &self.flags)
    }

    /// Who or what is at this spot just now, seen through any condition.
    pub fn here(&self, map: usize, x: i32, y: i32) -> Option<&'static Entity> {
        let paced = if map == self.map { self.paced((x, y)) } else { None };
        paced.unwrap_or_else(|| self.posted(map, x, y))
    }

    /// The same, but with everybody at their post, even those who are walking about.
    pub(super) fn posted(&self, map: usize, x: i32, y: i32) -> Option<&'static Entity> {
        let mut entity = MAPS[map].ent(x, y)?;
        while let Entity::If(when, _, inner) = entity {
            if !when.holds(&self.flags) {
                return None;
            }
            entity = inner;
        }
        Some(entity)
    }

    /// Which entities currently stand on the map and block the way.
    pub(crate) fn present(&self, entity: &Entity) -> bool {
        match entity {
            Entity::Fog(until) => !self.flags[*until],
            Entity::Item(i, ..) => !self.flags[item_flag(*i)],
            Entity::Nook(i, _) => !self.cleared[*i],
            Entity::Guardian(_, _, met) => !self.flags[*met],
            Entity::Trial => self.flags[F_END],
            Entity::Starter(_) => !self.flags[F_START],
            Entity::Boss => !self.flags[F_END],
            Entity::Later(f, ..) | Entity::Stall(_, _, f) => self.flags[*f],
            Entity::If(when, _, entity) => when.holds(&self.flags) && self.present(entity),
            Entity::Mist(when, _) => !when.holds(&self.flags),
            Entity::Thing(thing) => thing.solid,
            Entity::Warp(..) | Entity::Piece(_) => false,
            _ => true,
        }
    }

    pub fn blocked(&self, map: usize, x: i32, y: i32) -> bool {
        solid(self.tile(map, x, y))
            || self.here(map, x, y).is_some_and(|entity| self.present(entity))
            || hooks::fixed(self, map, x, y)
            || (map == self.map && hooks::blocks(self, x, y))
    }

    /// This spot if someone can stand there, or else the nearest one that isn't walled in. None if the whole map is.
    pub(super) fn open_spot(&self, map: usize, x: i32, y: i32) -> Option<(i32, i32)> {
        let live = Live::new(map, &self.flags);
        let open = |x, y| self.open_ground(&live, map, (x, y));
        // In an unsolved puzzle room, `settle_pos` goes to the bell from wherever this is.
        if open(x, y) || live.safe(x, y).is_some() || skills::swimmable(map, x, y) {
            return Some((x, y));
        }
        let (w, h) = (MAPS[map].w(), MAPS[map].h());
        let (x, y) = (x.clamp(0, w - 1), y.clamp(0, h - 1));
        // Everywhere that someone coming in through a door could walk to.
        let doors = (0..w * h)
            .map(|i| (i % w, i / w))
            .filter(|spot| open(spot.0, spot.1) && matches!(self.here(map, spot.0, spot.1), Some(Entity::Warp(..))))
            .collect();
        self.reach(&live, map, doors)
            .into_iter()
            .filter(|spot| !matches!(self.here(map, spot.0, spot.1), Some(Entity::Warp(..))))
            .min_by_key(|spot| ((spot.0 - x).pow(2) + (spot.1 - y).pow(2), spot.1, spot.0))
    }

    /// Whether someone could stand here, whoever is walking about just now.
    fn open_ground(&self, live: &Live, map: usize, (x, y): (i32, i32)) -> bool {
        !solid(self.tile(map, x, y))
            && !live.solid(x, y)
            && !self.posted(map, x, y).is_some_and(|entity| self.present(entity))
            && !hooks::fixed(self, map, x, y)
    }

    /// These spots, and everywhere on the map that can be walked to from any of them.
    fn reach(&self, live: &Live, map: usize, from: Vec<(i32, i32)>) -> Vec<(i32, i32)> {
        let (w, h) = (MAPS[map].w(), MAPS[map].h());
        let mut seen = from.clone();
        let mut queue = from;
        let mut new = vec![true; (w * h) as usize];
        for spot in &queue {
            new[(spot.1 * w + spot.0) as usize] = false;
        }
        while let Some(spot) = queue.pop() {
            for d in 0..4 {
                let (dx, dy) = delta(d);
                let next = (spot.0 + dx, spot.1 + dy);
                if self.open_ground(live, map, next) && std::mem::take(&mut new[(next.1 * w + next.0) as usize]) {
                    seen.push(next);
                    queue.push(next);
                }
            }
        }
        seen
    }

    /// Everywhere on the map that can be walked to from each way in that leads to somewhere the player has been.
    pub(crate) fn common_ground(&self, map: usize) -> Vec<(i32, i32)> {
        let live = Live::new(map, &self.flags);
        let (w, h) = (MAPS[map].w(), MAPS[map].h());
        let mut doors = (0..w * h).map(|i| (i % w, i / w)).filter(|&(x, y)| {
            matches!(self.here(map, x, y), Some(Entity::Warp(to, ..)) if self.been[*to]) && !solid(self.tile(map, x, y))
        });
        let Some(first) = doors.next() else { return vec![] };
        // An unsolved puzzle room puts people back where they came in.
        if live.safe(first.0, first.1).is_some() {
            return vec![];
        }
        let ground = self.reach(&live, map, vec![first]);
        if doors.all(|door| ground.contains(&door)) {
            ground
        } else {
            vec![]
        }
    }

    /// The player is suddenly here, on their own feet: pieces go back, and off a puzzle nobody could leave.
    pub(crate) fn settle_pos(&mut self) {
        self.been[self.map] = true;
        self.story.rested.clear();
        self.puzzle = Live::new(self.map, &self.flags);
        if let Some(spot) = self.puzzle.safe(self.x, self.y) {
            (self.x, self.y) = spot;
        }
        self.from = (self.x, self.y);
        self.tail = (self.x, self.y, self.dir);
        self.tail_from = (self.x, self.y);
        self.stride = 0;
    }
}
