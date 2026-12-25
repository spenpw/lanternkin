//! A frame out in the world: the player walks, and is noticed.

use crate::battle::Foe;
use crate::engine::audio::Sfx;
use crate::engine::pad::Pad;
use crate::game::{Ev, Game, Go};
use crate::kin::Kin;
use crate::menus::Menu;
use crate::story;
use crate::world::maps::{delta, wild_tile, Ent, DOWN, LEFT, MAPS, RIGHT, UP};

impl Game {
    pub(super) fn world(&mut self, p: &Pad) {
        self.banner = (self.banner - 1).max(0);
        self.toast.0 = (self.toast.0 - 1).max(0);
        self.puzzle_frame();
        story::tick(self);
        if let Some(d) = &mut self.dlg {
            let total: usize = d.pages[d.page].iter().map(|l| l.len()).sum();
            let last = d.page + 1 == d.pages.len();
            if d.typed < total {
                if d.typed % 3 == 0 {
                    self.synth.sfx(Sfx::Blip);
                }
                d.typed += if self.fast_text || p.held(Pad::B) { 4 } else { 1 };
                if p.hit(Pad::A) {
                    d.typed = total;
                }
            } else {
                let ask = last && d.yes.is_some();
                if ask && (p.hit(Pad::UP) || p.hit(Pad::DOWN)) {
                    d.cur = 1 - d.cur;
                    self.synth.sfx(Sfx::Blip);
                }
                if p.hit(Pad::A) || (p.hit(Pad::B)) {
                    if !last {
                        d.page += 1;
                        d.typed = 0;
                    } else {
                        let yes = d.yes.take().filter(|_| d.cur == 0 && !p.hit(Pad::B));
                        self.dlg = None;
                        if let Some(v) = yes {
                            self.synth.sfx(Sfx::Ok);
                            for e in v.into_iter().rev() {
                                self.ev.push_front(e);
                            }
                        }
                    }
                }
            }
            return;
        }
        if !self.menu.is_empty() {
            return self.menu_keys(p);
        }
        self.wheels_frame(p);
        if self.prog > 0 {
            return self.walk(p);
        }
        if let Some(e) = self.ev.pop_front() {
            return self.event(e, p);
        }
        if p.hit(Pad::START) || p.hit(Pad::SELECT) {
            self.menu.push(Menu::Main(0));
            self.synth.sfx(Sfx::Ok);
            return;
        }
        if p.hit(Pad::A) {
            return self.interact();
        }
        self.turn_wait = (self.turn_wait - 1).max(0);
        let want = if self.cycling() {
            self.steer()
        } else {
            [(Pad::UP, UP), (Pad::DOWN, DOWN), (Pad::LEFT, LEFT), (Pad::RIGHT, RIGHT)]
                .iter()
                .find(|b| p.held(b.0))
                .map(|b| b.1)
        };
        let Some(d) = want else {
            self.step = 0;
            return;
        };
        if d != self.dir {
            self.dir = d;
            if self.step == 0 {
                self.turn_wait = 5;
            }
        }
        if self.turn_wait > 0 {
            return;
        }
        let (dx, dy) = delta(d);
        let (nx, ny) = (self.x + dx, self.y + dy);
        // Something solid may give way: `None` if it doesn't, `Some(false)` while it is thinking about it.
        let gives = if !self.blocked(self.map, nx, ny) || self.paddles(nx, ny) || self.lean(nx, ny, d) {
            Some(true)
        } else {
            story::shove(self, nx, ny, d)
        };
        if gives != Some(true) {
            if gives.is_none()
                && p.hit(Pad::UP | Pad::DOWN | Pad::LEFT | Pad::RIGHT)
                && !self.puzzle.can_push(nx, ny, d)
            {
                self.synth.sfx(Sfx::Bump);
                if matches!(self.here(self.map, nx, ny), Some(Ent::Fog(_) | Ent::Mist(..)))
                    || self.across_the_road(nx, ny)
                {
                    self.interact();
                }
            }
            self.step = 0;
            return;
        }
        self.glide(nx, ny);
        self.step += 1;
        self.walk(p);
    }

    /// Sets off for the next tile, with the lead kin close behind.
    pub(crate) fn glide(&mut self, nx: i32, ny: i32) {
        self.tail_from = (self.tail.0, self.tail.1);
        let (tx, ty) = (self.x - self.tail.0, self.y - self.tail.1);
        let td = if tx > 0 {
            RIGHT
        } else if tx < 0 {
            LEFT
        } else if ty > 0 {
            DOWN
        } else if ty < 0 {
            UP
        } else {
            self.tail.2
        };
        self.tail = (self.x, self.y, td);
        self.from = (self.x, self.y);
        (self.x, self.y) = (nx, ny);
        self.prog = 1;
    }

    fn walk(&mut self, p: &Pad) {
        self.prog += if self.puzzle.rolling() { 3 } else { self.pace(p) };
        if self.prog < 48 {
            return;
        }
        self.prog = 0;
        self.village.pass(1);
        self.gather();
        self.from = (self.x, self.y);
        self.tail_from = (self.tail.0, self.tail.1);
        if let Some(Ent::Warp(to, mk, d)) = self.here(self.map, self.x, self.y) {
            let (mx, my) = MAPS[*to].find(*mk).expect("checked by tests");
            let (dx, dy) = delta(*d);
            self.synth.sfx(Sfx::Door);
            return self.fade_to(Go::Warp(*to, mx + dx, my + dy, *d));
        }
        if story::step(self) {
            return;
        }
        if self.party.iter().any(|k| k.alive()) && self.spotted() {
            return;
        }
        self.grace -= 1;
        if self.afloat() {
            return self.bob();
        }
        if self.rolled() {
            return;
        }
        let m = self.m();
        if self.grace < 0
            && wild_tile(self.tile(self.map, self.x, self.y))
            && !m.wild.is_empty()
            && self.party.iter().any(|k| k.alive())
            && !story::quiet(self)
            && self.rng.pct(10)
        {
            let mut r = self.rng.below(m.wild.iter().map(|w| w.1).sum());
            let sp = m
                .wild
                .iter()
                .find(|w| {
                    if r < w.1 {
                        true
                    } else {
                        r -= w.1;
                        false
                    }
                })
                .unwrap()
                .0;
            let l = m.lvls.0 + self.rng.below((m.lvls.1 - m.lvls.0 + 1) as u32) as u8;
            self.synth.sfx(Sfx::Alert);
            let k = Kin::wild(sp, l, &mut self.rng);
            let k = self.flock(k);
            self.fade_to(Go::Fight(Foe::Wild, vec![k]));
        }
    }

    /// Keepers challenge anyone who crosses their line of sight.
    fn spotted(&mut self) -> bool {
        let m = self.m();
        for y in 0..m.h() {
            for x in 0..m.w() {
                let Some(Ent::Keeper(k, d)) = self.here(self.map, x, y) else { continue };
                if self.flags[*k] || self.story.rested.contains(k) || story::waits(*k, &self.flags).is_some() {
                    continue;
                }
                let (dx, dy) = delta(*d);
                for i in 1..=story::duel(*k).map_or(4, |d| d.sight) {
                    let (sx, sy) = (x + dx * i, y + dy * i);
                    if (sx, sy) == (self.x, self.y) {
                        self.synth.sfx(Sfx::Alert);
                        self.ev.push_back(Ev::Emote(x, y, 0));
                        self.duel(*k);
                        return true;
                    }
                    if self.blocked(self.map, sx, sy) {
                        break;
                    }
                }
            }
        }
        false
    }
}
