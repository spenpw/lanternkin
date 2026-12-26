//! Keepers who can't stand still. They walk a short beat to either side of their post and look straight ahead at each
//! end of it, so slipping past one takes good timing. Once they've had their battle, they stay at their post.
use super::figures::slide;
use super::walking::TILE;
use super::watching::NOTICE;
use crate::game::Game;
use crate::world::maps::{delta, Entity};

/// Which keepers of the first story do this. Each needs room to at least one side.
pub(super) const PACERS: [usize; 10] = [7, 10, 12, 16, 18, 21, 22, 23, 25, 31];
/// The most tiles they go to either side.
const REACH: i32 = 2;
/// 48ths of a tile in a frame: a stroll.
const STROLL: i32 = 2;
/// Frames they stop for at each end.
const PAUSE: i32 = 100;

/// Somebody on their beat.
pub(crate) struct Pacer {
    keeper: usize,
    who: &'static Entity,
    post: (i32, i32),
    /// Where they look at each end.
    ahead: u8,
    /// The tile they are on, or walking to, and the one they come from.
    pub at: (i32, i32),
    from: (i32, i32),
    pub dir: u8,
    /// How much of a step is done, in 48ths. 0 is standing still.
    stride: i32,
    /// Which way along the beat they go next.
    way: u8,
    /// Frames left to stand here.
    pause: i32,
    /// Frames since they last turned.
    since: i32,
    /// They have only just come to a stop on this tile.
    arrived: bool,
}

impl Pacer {
    /// In real pixels.
    pub fn place(&self) -> (i32, i32) {
        slide(self.from, self.at, if self.stride > 0 { self.stride } else { TILE })
    }

    pub fn foot(&self) -> i32 {
        if (1..34).contains(&self.stride) {
            1 + (self.at.0 + self.at.1).rem_euclid(2)
        } else {
            0
        }
    }

    fn turn(&mut self, dir: u8) {
        if self.dir != dir {
            (self.dir, self.since) = (dir, 0);
        }
    }

    /// Whether they have looked this way for long enough to notice somebody, and stand still enough to say so.
    pub fn alert(&self) -> bool {
        self.stride == 0 && self.since >= NOTICE
    }

    /// Whether what they see has just changed.
    pub fn sees_anew(&self) -> bool {
        self.arrived || self.since == NOTICE
    }

    /// How far from the post a tile is, along the beat.
    fn off(&self, (x, y): (i32, i32)) -> i32 {
        (x - self.post.0).abs() + (y - self.post.1).abs()
    }
}

impl Game {
    /// Sets off everybody on this map who has a beat to walk.
    pub(super) fn start_pacing(&mut self) {
        let m = self.this_map();
        for (x, y) in (0..m.h()).flat_map(|y| (0..m.w()).map(move |x| (x, y))) {
            let Some(who @ &Entity::Keeper(keeper, ahead)) = self.posted(self.map, x, y) else {
                continue;
            };
            if !PACERS.contains(&keeper) || !self.wants_battle(keeper) {
                continue;
            }
            // To the left and right of where they look.
            let way = ahead ^ 2;
            self.pacers.push(Pacer {
                keeper,
                who,
                post: (x, y),
                ahead,
                at: (x, y),
                from: (x, y),
                dir: ahead,
                stride: 0,
                way,
                pause: PAUSE,
                since: NOTICE,
                arrived: false,
            });
        }
    }

    pub(super) fn pacer(&self, keeper: usize) -> Option<&Pacer> {
        self.pacers.iter().find(|pacer| pacer.keeper == keeper)
    }

    /// Who is on this tile, if somebody's beat has anything to do with it: whoever walks there now, or `Some(None)` if
    /// its keeper is away from it.
    pub(super) fn paced(&self, spot: (i32, i32)) -> Option<Option<&'static Entity>> {
        if let Some(pacer) = self.pacers.iter().find(|pacer| pacer.at == spot) {
            return Some(Some(pacer.who));
        }
        self.pacers.iter().any(|pacer| pacer.post == spot).then_some(None)
    }

    /// One frame of everybody's beat.
    pub(super) fn pace_about(&mut self) {
        for i in 0..self.pacers.len() {
            let challenging = self.challenger.as_ref().is_some_and(|who| who.home == self.pacers[i].at);
            if !challenging {
                self.pace_on(i);
            }
        }
        // Whoever has had their battle, and is back, just stands there from now on.
        let done: Vec<usize> = self.pacers.iter().map(|p| p.keeper).filter(|k| !self.wants_battle(*k)).collect();
        self.pacers.retain(|p| !done.contains(&p.keeper) || p.at != p.post || p.stride > 0);
    }

    fn pace_on(&mut self, i: usize) {
        let done = !self.wants_battle(self.pacers[i].keeper);
        let pacer = &mut self.pacers[i];
        pacer.since += 1;
        pacer.arrived = false;
        if pacer.stride > 0 {
            pacer.stride += STROLL;
            if pacer.stride >= TILE {
                (pacer.stride, pacer.arrived) = (0, true);
            }
            return;
        }
        if done {
            // Straight home.
            if pacer.at == pacer.post {
                return;
            }
            let (dx, dy) = delta(pacer.way);
            if pacer.off((pacer.at.0 + dx, pacer.at.1 + dy)) > pacer.off(pacer.at) {
                pacer.way ^= 1;
            }
        } else if pacer.pause > 0 {
            pacer.pause -= 1;
            pacer.turn(pacer.ahead);
            return;
        }
        let (dx, dy) = delta(pacer.way);
        let next = (pacer.at.0 + dx, pacer.at.1 + dy);
        let far = pacer.off(next) > REACH;
        if !far && self.free_to_pace(next) {
            let pacer = &mut self.pacers[i];
            pacer.turn(pacer.way);
            (pacer.from, pacer.at, pacer.stride) = (pacer.at, next, STROLL);
        } else if !done {
            let pacer = &mut self.pacers[i];
            (pacer.way, pacer.pause) = (pacer.way ^ 1, PAUSE);
        }
    }

    /// Nobody walks into the player, their kin, or a doorway.
    fn free_to_pace(&self, spot: (i32, i32)) -> bool {
        !self.blocked(self.map, spot.0, spot.1)
            && spot != (self.x, self.y)
            && spot != self.from
            && spot != (self.tail.0, self.tail.1)
            && self.here(self.map, spot.0, spot.1).is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::KEEPERS;
    use crate::game::{Mode, Pad};
    use crate::kin::Kin;
    use crate::world::maps::{F_START, MAPS};

    /// On the map of this keeper, far enough away not to be seen. With their post.
    fn near(keeper: usize) -> (Game, (i32, i32)) {
        let mut g = Game::new(3, None);
        g.party = vec![Kin::new(10, 12)];
        g.flags[F_START] = true;
        g.drawing = false;
        g.mode = Mode::World;
        for (map, m) in MAPS.iter().enumerate() {
            for (x, y) in (0..m.h()).flat_map(|y| (0..m.w()).map(move |x| (x, y))) {
                if matches!(m.ent(x, y), Some(Entity::Keeper(k, _)) if *k == keeper) {
                    g.map = map;
                    // A corner: nobody looks there.
                    (g.x, g.y, g.from, g.tail) = (0, 0, (0, 0), (0, 0, 0));
                    g.start_pacing();
                    return (g, (x, y));
                }
            }
        }
        panic!("keeper {keeper} is nowhere");
    }

    fn at(g: &Game, keeper: usize) -> (i32, i32) {
        g.pacer(keeper).expect("on their beat").at
    }

    #[test]
    fn they_walk_a_beat_and_are_only_ever_in_one_place() {
        for keeper in PACERS {
            assert!(!KEEPERS[keeper].name.starts_with("Warden"), "{} has a place to keep", KEEPERS[keeper].name);
            let (mut g, post) = near(keeper);
            let mut been = vec![];
            for _ in 0..1500 {
                g.pace_about();
                let spot = at(&g, keeper);
                assert!((spot.0 - post.0).abs() + (spot.1 - post.1).abs() <= REACH);
                assert!(g.blocked(g.map, spot.0, spot.1));
                assert!(spot == post || !g.blocked(g.map, post.0, post.1), "a ghost stands at the post");
                if !been.contains(&spot) {
                    been.push(spot);
                }
            }
            assert!(been.len() >= 3, "{} has no room to walk: {been:?}", KEEPERS[keeper].name);
        }
    }

    #[test]
    fn they_come_back_to_their_post_for_good_once_beaten() {
        for keeper in PACERS {
            let (mut g, post) = near(keeper);
            while at(&g, keeper) == post {
                g.pace_about();
            }
            g.flags[keeper] = true;
            for _ in 0..200 {
                g.pace_about();
            }
            assert!(g.pacers.iter().all(|p| p.keeper != keeper) && g.blocked(g.map, post.0, post.1));
        }
    }

    #[test]
    fn one_who_paces_into_view_of_the_player_challenges_them() {
        let (mut g, post) = near(16);
        // Three tiles in front of the end of the beat, where nobody at the post would see.
        while at(&g, 16) == post {
            g.pace_about();
        }
        let end = {
            while g.pacer(16).unwrap().pause == 0 {
                g.pace_about();
            }
            at(&g, 16)
        };
        let (mut g, _) = near(16);
        let (dx, dy) = delta(g.pacers[0].ahead);
        (g.x, g.y) = (end.0 + dx * 2, end.1 + dy * 2);
        (g.from, g.tail, g.watch) = ((g.x, g.y), (g.x, g.y, 0), 1);
        let mut frames = 0;
        while !g.in_battle() {
            assert!(!g.idle() || g.challenger.is_none(), "{}", g.debug());
            g.tick(if frames % 8 == 0 { Pad::A } else { 0 });
            frames += 1;
            assert!(frames < 3000, "nobody came: {}", g.debug());
        }
        g.finish(crate::battle::Outcome::Won);
        for frame in 0..4000 {
            g.tick(if frame % 8 == 0 && !g.idle() { Pad::A } else { 0 });
        }
        assert!(g.flags[16] && g.challenger.is_none() && g.pacers.is_empty() && g.blocked(g.map, post.0, post.1));
    }
}
