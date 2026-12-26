//! Keepers on the watch. They look round now and then, and challenge whoever is right in front of them, so a player who
//! would rather not can wait for the moment. Whoever notices the player walks over first, and goes back to their post
//! once it's all been said.
use super::figures::slide;
use super::walking::{TILE, WALK};
use crate::data::KEEPERS;
use crate::engine::audio::Sfx;
use crate::game::{Event, Game};
use crate::story;
use crate::world::maps::{delta, solid, Entity};
use crate::world::tiles::hash;

/// Frames between looking somewhere and noticing who is there.
pub(super) const NOTICE: i32 = 18;
/// How long a keeper looks straight ahead, to one side, ahead again, and to another side.
const LOOKS: [i32; 4] = [150, 85, 120, 85];

/// Somebody away from their post.
pub(crate) struct Challenger {
    pub home: (i32, i32),
    /// The tile they are on, or walking to, and the one they come from.
    at: (i32, i32),
    from: (i32, i32),
    pub dir: u8,
    /// How much of a step is done, in 48ths. 0 is standing still.
    stride: i32,
    /// Where they stop.
    goal: (i32, i32),
}

impl Challenger {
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

    /// One frame on the way to the goal. True once there.
    fn walk(&mut self) -> bool {
        if self.stride == 0 {
            if self.at == self.goal {
                return true;
            }
            let (dx, dy) = delta(self.dir);
            self.from = self.at;
            self.at = (self.at.0 + dx, self.at.1 + dy);
        }
        self.stride += WALK;
        if self.stride >= TILE {
            self.stride = 0;
        }
        self.stride == 0 && self.at == self.goal
    }
}

impl Game {
    /// Every frame that the player is free to walk.
    pub(super) fn keep_watch(&mut self) {
        if !self.events.is_empty() || self.fade.is_some() {
            return;
        }
        self.go_back();
        self.pace_about();
        // Whoever has only just come in, or has been loaded right here, may first have a look round themselves.
        if self.watch == 0 && self.stride == 0 {
            return;
        }
        self.watch += 1;
        if self.watch == 1 {
            self.start_pacing();
        }
        // Standing about doesn't help once somebody turns this way.
        if self.stride == 0 && self.can_fight() {
            self.spotted(true);
        }
    }

    /// Which way a keeper is looking just now. Wardens have their place, those of the story theirs, and whoever has been
    /// beaten is done looking.
    pub(crate) fn gaze(&self, keeper: usize, at: (i32, i32), usual: u8) -> u8 {
        match self.pacer(keeper) {
            Some(pacer) => pacer.dir,
            None => self.gaze_then(self.watch, keeper, at, usual),
        }
    }

    fn gaze_then(&self, watch: i32, keeper: usize, (x, y): (i32, i32), usual: u8) -> u8 {
        let restless = KEEPERS.get(keeper).is_some_and(|who| !who.name.starts_with("Warden")) && !self.flags[keeper];
        if !restless || watch < 0 {
            return usual;
        }
        // Nobody stares at a wall.
        let open = |dir: &u8| {
            let (dx, dy) = delta(*dir);
            *dir != usual && !solid(self.tile(self.map, x + dx, y + dy))
        };
        let sides: Vec<u8> = (0..4).filter(open).collect();
        if sides.is_empty() {
            return usual;
        }
        // Everyone in their own time, but always straight ahead when the player comes in.
        let own = hash(keeper as i32, 5) as usize;
        let mut left = (watch + own as i32 % 90) % LOOKS.iter().sum::<i32>();
        for (i, look) in LOOKS.into_iter().enumerate() {
            if left < look {
                return if i % 2 == 0 { usual } else { sides[(own + i / 2) % sides.len()] };
            }
            left -= look;
        }
        usual
    }

    /// Keepers challenge anyone who crosses their line of sight, or who stands in it as they `turn` or walk.
    pub(super) fn spotted(&mut self, turn: bool) -> bool {
        let m = self.this_map();
        for y in 0..m.h() {
            for x in 0..m.w() {
                let Some(&Entity::Keeper(keeper, usual)) = self.here(self.map, x, y) else {
                    continue;
                };
                if !self.wants_battle(keeper) {
                    continue;
                }
                let Some(dir) = self.noticing((x, y)) else { continue };
                let anew = match self.pacer(keeper) {
                    Some(pacer) => pacer.sees_anew(),
                    None => self.gaze_then(self.watch - NOTICE - 1, keeper, (x, y), usual) != dir,
                };
                let sight = story::duel(keeper).map_or(4, |duel| duel.sight);
                if (!turn || anew) && self.in_sight((x, y), dir, sight) {
                    self.synth.sfx(Sfx::Alert);
                    self.events.push_back(Event::Emote(x, y, 0));
                    self.challenge_from((x, y), dir);
                    self.duel(keeper);
                    return true;
                }
            }
        }
        false
    }

    /// Which way the keeper who stands here would notice somebody just now. None in the moment after turning.
    pub fn noticing(&self, (x, y): (i32, i32)) -> Option<u8> {
        let Some(&Entity::Keeper(keeper, usual)) = self.here(self.map, x, y) else {
            return None;
        };
        if let Some(pacer) = self.pacer(keeper) {
            return pacer.alert().then_some(pacer.dir);
        }
        let dir = self.gaze(keeper, (x, y), usual);
        (self.gaze_then(self.watch - NOTICE, keeper, (x, y), usual) == dir).then_some(dir)
    }

    pub(super) fn wants_battle(&self, keeper: usize) -> bool {
        !self.flags[keeper]
            && !self.story.rested.contains(&keeper)
            && !self.lacks_a_second(keeper)
            && story::waits(keeper, &self.flags).is_none()
    }

    /// Whether the player stands right where someone at this spot is looking, at most `sight` tiles away and with
    /// nothing in between. Nobody may start a battle with a player they can't see.
    pub(crate) fn in_sight(&self, (x, y): (i32, i32), dir: u8, sight: i32) -> bool {
        let (dx, dy) = delta(dir);
        for i in 1..=sight {
            let (x, y) = (x + dx * i, y + dy * i);
            if (x, y) == (self.x, self.y) {
                return true;
            }
            if self.blocked(self.map, x, y) {
                return false;
            }
        }
        false
    }

    /// Whoever stands here has the player right in front of them, and will walk up to them next. Tells where they stop.
    pub(crate) fn challenge_from(&mut self, home: (i32, i32), dir: u8) -> (i32, i32) {
        let (dx, dy) = delta(dir);
        let goal = (self.x - dx, self.y - dy);
        self.challenger = Some(Challenger { home, at: home, from: home, dir, stride: 0, goal });
        self.events.push_back(Event::Approach);
        goal
    }

    /// One frame of walking up to the player, who turns to meet them. True once they are face to face.
    pub(super) fn approach(&mut self) -> bool {
        let Some(who) = &mut self.challenger else { return true };
        let there = who.walk();
        if there {
            self.dir = who.dir ^ 1;
        }
        there
    }

    /// One frame of walking back to the post. A player in the way is waited for.
    fn go_back(&mut self) {
        let me = (self.x, self.y);
        let Some(who) = &mut self.challenger else { return };
        if who.goal != who.home {
            (who.goal, who.dir) = (who.home, who.dir ^ 1);
        }
        let (dx, dy) = delta(who.dir);
        if who.stride == 0 && (who.at.0 + dx, who.at.1 + dy) == me && who.at != who.home {
            return;
        }
        if who.walk() {
            self.challenger = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Pad;
    use crate::kin::Kin;
    use crate::world::maps::{DOWN, FERN, F_START, MAPS, RIGHT, UP};

    const ODD: usize = 0;

    /// On Fernway, this many tiles in front of Rambler Odd, who looks to the right.
    fn before_odd(tiles: i32) -> (Game, (i32, i32)) {
        let mut g = Game::new(3, None);
        g.party = vec![Kin::new(10, 12)];
        g.flags[F_START] = true;
        g.drawing = false;
        let mark = MAPS[FERN].entities.iter().find(|e| matches!(e.2, Entity::Keeper(ODD, _))).expect("Odd").0;
        let post = MAPS[FERN].find(mark).expect("on the map");
        (g.map, g.x, g.y, g.dir) = (FERN, post.0 + tiles, post.1, UP);
        g.mode = crate::game::Mode::World;
        g.settle_pos();
        (g, post)
    }

    /// Reads whatever is said, until nothing is.
    fn hear_out(g: &mut Game) {
        for _ in 0..4000 {
            if g.idle() || g.in_battle() {
                return;
            }
            g.tick(Pad::A);
            g.tick(0);
        }
        panic!("still busy: {}", g.debug());
    }

    #[test]
    fn whoever_notices_you_walks_over_and_goes_home_again() {
        let (mut g, post) = before_odd(3);
        assert!(g.spotted(false));
        let mut frames = 0;
        while g.dialog.is_none() {
            g.tick(0);
            frames += 1;
            assert!(frames < 300, "never came: {}", g.debug());
        }
        let who = g.challenger.as_ref().expect("on the road");
        assert_eq!((who.at, who.dir, g.dir), ((g.x - 1, g.y), RIGHT, RIGHT ^ 1), "face to face");
        hear_out(&mut g);
        assert!(g.in_battle());
        g.finish(crate::battle::Outcome::Won);
        hear_out(&mut g);
        for _ in 0..60 {
            g.tick(0);
        }
        assert!(g.challenger.is_none() && g.flags[ODD] && g.blocked(FERN, post.0, post.1) && g.idle());
    }

    #[test]
    fn a_player_who_waits_for_the_moment_gets_past() {
        let (mut g, post) = before_odd(2);
        let away = (0..900).filter(|watch| g.gaze_then(*watch, ODD, post, RIGHT) != RIGHT).count();
        assert!((250..500).contains(&away), "looks away for {away} of 900 frames");
        while (0..=NOTICE).any(|ago| g.gaze_then(g.watch - ago, ODD, post, RIGHT) == RIGHT) {
            g.watch += 1;
        }
        assert!(!g.spotted(false), "Odd is looking the other way");
        // Standing there until Odd looks back is another matter.
        assert!(g.watch > 0);
        for _ in 0..300 {
            g.tick(0);
        }
        assert!(g.challenger.is_some());
    }

    #[test]
    fn nobody_sees_sideways_and_wardens_never_turn() {
        for map in 0..MAPS.len() {
            for (mark, _, who) in MAPS[map].entities {
                let &Entity::Keeper(keeper, usual) = who else { continue };
                let (mut g, _) = before_odd(1);
                g.map = map;
                let at = MAPS[map].find(*mark).expect("on the map");
                let fixed = KEEPERS.get(keeper).is_none_or(|who| who.name.starts_with("Warden"));
                for watch in (0..900).step_by(20) {
                    g.watch = watch;
                    let gaze = g.gaze(keeper, at, usual);
                    assert!(!fixed || gaze == usual);
                    for turned in 0..4 {
                        let (dx, dy) = delta(turned);
                        (g.x, g.y) = (at.0 + dx, at.1 + dy);
                        assert_eq!(g.in_sight(at, gaze, 4), turned == gaze);
                    }
                }
            }
        }
        assert_eq!(delta(DOWN), (0, 1));
    }
}
