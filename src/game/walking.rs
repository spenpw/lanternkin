//! A frame out in the world: the player walks, and is noticed.
use crate::battle::Foe;
use crate::engine::audio::Sfx;
use crate::engine::pad::Pad;
use crate::features::hooks;
use crate::game::{Event, Game, Go};
use crate::kin::Kin;
use crate::menus::Menu;
use crate::story;
use crate::world::maps::{delta, wild_tile, Entity, DOWN, LEFT, MAPS, RIGHT, UP};

/// The buttons that walk, and which way.
pub(crate) const WAYS: [(u16, u8); 4] = [(Pad::UP, UP), (Pad::DOWN, DOWN), (Pad::LEFT, LEFT), (Pad::RIGHT, RIGHT)];
/// A step is over once it has covered this much.
const TILE: i32 = 48;
/// How much of a step each frame covers.
const WALK: i32 = 4;
const RUN: i32 = 7;
/// Frames for which a tap on a button only turns the player round.
const TURN: i32 = 5;
/// How likely each step through the grass is to meet somebody, in a hundred.
const WILD: u32 = 10;

impl Game {
    pub(super) fn world(&mut self, pad: &Pad) {
        self.banner = (self.banner - 1).max(0);
        self.toast.0 = (self.toast.0 - 1).max(0);
        hooks::tick(self);
        if self.dialog.is_some() {
            return self.dialog_keys(pad);
        }
        if !self.menu.is_empty() {
            return self.menu_keys(pad);
        }
        hooks::frame(self, pad);
        if self.stride > 0 {
            return self.walk(pad);
        }
        if let Some(event) = self.events.pop_front() {
            return self.event(event, pad);
        }
        if pad.hit(Pad::START | Pad::SELECT) {
            self.menu.push(Menu::Main(0));
            return self.synth.sfx(Sfx::Ok);
        }
        if pad.hit(Pad::A) {
            return self.interact();
        }
        self.set_off(pad);
    }

    /// Standing still, with nothing going on: turns or takes a step if a button says so.
    fn set_off(&mut self, pad: &Pad) {
        self.turn_wait = (self.turn_wait - 1).max(0);
        let held = || WAYS.iter().find(|way| pad.held(way.0)).map(|way| way.1);
        let Some(dir) = hooks::steer(self).unwrap_or_else(held) else {
            self.steps = 0;
            return;
        };
        if dir != self.dir {
            self.dir = dir;
            if self.steps == 0 {
                self.turn_wait = TURN;
            }
        }
        if self.turn_wait > 0 {
            return;
        }
        let (dx, dy) = delta(dir);
        let (x, y) = (self.x + dx, self.y + dy);
        let gives = if self.blocked(self.map, x, y) {
            hooks::shove(self, x, y, dir)
        } else {
            Some(true)
        };
        if gives == Some(true) {
            self.glide(x, y);
            self.steps += 1;
            return self.walk(pad);
        }
        self.steps = 0;
        if gives.is_none() && pad.hit(Pad::UP | Pad::DOWN | Pad::LEFT | Pad::RIGHT) {
            self.synth.sfx(Sfx::Bump);
            let fog = matches!(self.here(self.map, x, y), Some(Entity::Fog(_) | Entity::Mist(..)));
            if fog || hooks::bump(self, x, y) {
                self.interact();
            }
        }
    }

    /// Sets off for the next tile, with the lead kin close behind.
    pub(crate) fn glide(&mut self, x: i32, y: i32) {
        self.tail_from = (self.tail.0, self.tail.1);
        let dir = match (self.x - self.tail.0, self.y - self.tail.1) {
            (1.., _) => RIGHT,
            (..=-1, _) => LEFT,
            (0, 1..) => DOWN,
            (0, ..=-1) => UP,
            (0, 0) => self.tail.2,
        };
        self.tail = (self.x, self.y, dir);
        self.from = (self.x, self.y);
        (self.x, self.y) = (x, y);
        self.stride = 1;
    }

    fn walk(&mut self, pad: &Pad) {
        let run = pad.held(Pad::B) != self.wheels.always;
        self.stride += hooks::pace(self, pad).unwrap_or(if run { RUN } else { WALK });
        if self.stride >= TILE {
            self.stride = 0;
            self.stepped();
        }
    }

    /// A step is finished. The first thing that comes of it is the only one.
    fn stepped(&mut self) {
        hooks::time(self, 1);
        self.from = (self.x, self.y);
        self.tail_from = (self.tail.0, self.tail.1);
        if let Some(Entity::Warp(to, marker, dir)) = self.here(self.map, self.x, self.y) {
            let (x, y) = MAPS[*to].find(*marker).expect("checked by tests");
            let (dx, dy) = delta(*dir);
            self.synth.sfx(Sfx::Door);
            return self.fade_to(Go::Warp(*to, x + dx, y + dy, *dir));
        }
        if hooks::step(self) || self.can_fight() && self.spotted() {
            return;
        }
        self.grace -= 1;
        if !hooks::strolled(self) {
            self.rustle();
        }
    }

    pub(crate) fn can_fight(&self) -> bool {
        self.party.iter().any(|kin| kin.alive())
    }

    /// Now and then somebody steps out of the grass.
    fn rustle(&mut self) {
        let m = self.this_map();
        if self.grace >= 0
            || !wild_tile(self.tile(self.map, self.x, self.y))
            || m.wild.is_empty()
            || !self.can_fight()
            || hooks::quiet(self)
            || !self.rng.pct(WILD)
        {
            return;
        }
        let kind = self.rng.weighted(m.wild);
        let (least, most) = m.lvls;
        let level = least + self.rng.below((most - least + 1) as u32) as u8;
        self.synth.sfx(Sfx::Alert);
        let kin = Kin::wild(kind, level, &mut self.rng);
        let kin = hooks::wild(self, kin);
        self.fade_to(Go::Fight(Foe::Wild, vec![kin]));
    }

    /// Keepers challenge anyone who crosses their line of sight.
    fn spotted(&mut self) -> bool {
        let m = self.this_map();
        for y in 0..m.h() {
            for x in 0..m.w() {
                let Some(&Entity::Keeper(keeper, dir)) = self.here(self.map, x, y) else {
                    continue;
                };
                let sight = story::duel(keeper).map_or(4, |duel| duel.sight);
                if self.wants_battle(keeper) && self.in_sight((x, y), dir, sight) {
                    self.synth.sfx(Sfx::Alert);
                    self.events.push_back(Event::Emote(x, y, 0));
                    self.duel(keeper);
                    return true;
                }
            }
        }
        false
    }

    fn wants_battle(&self, keeper: usize) -> bool {
        !self.flags[keeper] && !self.story.rested.contains(&keeper) && story::waits(keeper, &self.flags).is_none()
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
}
