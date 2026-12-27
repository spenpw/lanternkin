//! Everyone and everything that stands on a map, drawn from the back to the front.
use super::Game;
use crate::data::{look, Look};
use crate::engine::gfx::{Canvas, Sprite, CREAM, INK, RES};
use crate::features::wardrobe;
use crate::features::{hooks, skills, village};
use crate::kin::{self, Kin};
use crate::story::keeper;
use crate::world::houses::region;
use crate::world::maps::{delta, wild_tile, Entity, Thing, DOWN, F_BEACON, LEFT, WICK};
use crate::world::tiles::{hash, P};
use crate::world::trees::BUSH;

/// One of them. Depth and place are in real pixels from the map's corner, and whoever is deeper is drawn later.
pub(crate) struct Figure {
    pub depth: i32,
    pub x: i32,
    pub y: i32,
    pub what: What,
}

pub(crate) enum What {
    Tree(usize),
    Bush(usize),
    Lamp,
    Sign,
    Item,
    Beacon(bool),
    Crystal,
    Person(Look, u8),
    /// Somebody on the move, and which foot is forward.
    Walker(Look, u8, i32),
    /// The player, and which foot is forward.
    Hero(i32),
    /// Species, facing, whether it is on the up, and whether it is gilded.
    Kin(u16, u8, i32, bool),
    Fog,
    Boss,
    /// Something too big for one tile, that waits to be met.
    Great(u16),
    /// Over somebody's head: a favour is done and can be handed in, or there is something new to hear.
    Mark(bool),
    Stall(usize, Look),
    Thing(&'static Thing, (i32, i32)),
    /// Hedges, rocks and the like, each in its own time.
    Nook(skills::Thing, i32),
    /// Anything a feature draws itself. The canvas starts at the tile's corner, and the number is the frame.
    Own(Box<dyn Fn(&mut Game, i32)>),
}

impl Figure {
    pub fn at(x: i32, y: i32, what: What) -> Figure {
        Figure { depth: y * P, x: x * P, y: y * P, what }
    }

    /// Just in front of whoever stands on this tile.
    fn before(x: i32, y: i32, what: What) -> Figure {
        Figure { depth: y * P + 1, ..Figure::at(x, y, what) }
    }

    pub fn person(x: i32, y: i32, look: Look, dir: u8) -> Figure {
        Figure::at(x, y, What::Person(look, dir))
    }

    /// A kin, this many 48ths of the way between two tiles.
    pub fn kin(kin: &Kin, (from, to): ((i32, i32), (i32, i32)), step: i32, dir: u8) -> Figure {
        let (x, y) = slide(from, to, step);
        let bob = (step / 12) % 2;
        Figure { depth: y, x, y, what: What::Kin(kin.kind, dir, bob, kin.gild) }
    }

    pub fn mark(x: i32, y: i32, ready: bool) -> Figure {
        Figure::before(x, y, What::Mark(ready))
    }

    pub fn own(x: i32, y: i32, draw: impl Fn(&mut Game, i32) + 'static) -> Figure {
        Figure::at(x, y, What::Own(Box::new(draw)))
    }

    pub fn above(x: i32, y: i32, draw: impl Fn(&mut Game, i32) + 'static) -> Figure {
        Figure::before(x, y, What::Own(Box::new(draw)))
    }
}

impl Game {
    /// The player is talking, and faces this tile.
    pub(crate) fn talking_to(&self, x: i32, y: i32) -> bool {
        let (dx, dy) = delta(self.dir);
        self.dialog.is_some() && (self.x + dx, self.y + dy) == (x, y)
    }

    /// Which way somebody here looks. Townsfolk turn to face you while you talk to them.
    pub(crate) fn facing_of(&self, x: i32, y: i32, usual: u8) -> u8 {
        if self.talking_to(x, y) {
            self.dir ^ 1
        } else {
            hooks::heed(self, x, y).unwrap_or(usual)
        }
    }

    /// Everything to draw in this part of the map, given in tiles.
    pub(super) fn figures(
        &self,
        columns: std::ops::RangeInclusive<i32>,
        rows: std::ops::RangeInclusive<i32>,
    ) -> Vec<Figure> {
        let mut figures = vec![];
        let exits = self.this_map().side_exits();
        for y in rows {
            for x in columns.clone() {
                let scenery = match self.tile(self.map, x, y) {
                    'T' => {
                        let kind = region(self.this_map().biome).trees[hash(x, y).is_multiple_of(4) as usize];
                        // A tree is two tiles taller than its own, and would hide the player on their way out.
                        let hides = exits.iter().any(|exit| (x - exit.0).abs() <= 2 && (1..=2).contains(&(y - exit.1)));
                        Some(if hides { What::Bush(kind) } else { What::Tree(kind) })
                    }
                    'L' => Some(What::Lamp),
                    '^' => Some(What::Crystal),
                    _ => None,
                };
                figures.extend(scenery.map(|what| Figure::at(x, y, what)));
                if let Some(ent) = self.here(self.map, x, y) {
                    self.add_ent(&mut figures, ent, x, y);
                }
            }
        }
        hooks::stand(self, &mut figures);
        self.add_travellers(&mut figures);
        // Those at the same depth stay in the order they were added.
        figures.sort_by_key(|figure| figure.depth);
        figures
    }

    fn add_ent(&self, figures: &mut Vec<Figure>, ent: &'static Entity, x: i32, y: i32) {
        if let Entity::Thing(thing) = ent {
            let lying = Figure::at(x, y, What::Thing(thing, (x, y)));
            let depth = if thing.solid { lying.depth } else { i32::MIN };
            return figures.push(Figure { depth, ..lying });
        }
        if !self.present(ent) {
            return;
        }
        let away = self.challenger.as_ref().filter(|who| who.home == (x, y));
        if away.is_none() && hooks::beckons(self, x, y) {
            figures.push(Figure::mark(x, y, false));
        }
        let person = |look: Look, dir: u8| What::Person(look, self.facing_of(x, y, dir));
        let m = self.this_map();
        let what = match *ent {
            Entity::Actor(look, dir, _)
            | Entity::Npc(look, dir, _)
            | Entity::Pastime(_, look, dir, _)
            | Entity::Later(_, look, dir, _) => person(look, dir),
            Entity::Host(look) | Entity::Shop(look) => person(look, DOWN),
            Entity::Trial => person(look::INDIGO, DOWN),
            Entity::Asker(quest, look, dir) => {
                let (have, need) = self.progress(quest);
                let state = self.quests[quest].0;
                if state == 0 || (state == 1 && have >= need) {
                    figures.push(Figure::mark(x, y, state == 1));
                }
                person(look, dir)
            }
            // Keepers never look round for a bell: where they look is where they'd see you.
            Entity::Keeper(number, dir) => What::Person(
                keeper(number).map_or(look::HERO, |k| k.look),
                if self.talking_to(x, y) {
                    self.dir ^ 1
                } else {
                    self.gaze(number, (x, y), dir)
                },
            ),
            Entity::Stall(cart, look, _) if m.raw(x - 1, y) != m.raw(x, y) => What::Stall(cart, look),
            Entity::Fog(_) | Entity::Mist(..) => What::Fog,
            Entity::Item(..) | Entity::Nook(_, skills::Thing::Find(_)) => What::Item,
            Entity::Nook(_, thing) => What::Nook(thing, hash(x, y) as i32 & 63),
            Entity::Sign(_) if self.tile(self.map, x, y) != 'r' => What::Sign,
            Entity::Beacon(n) => What::Beacon(self.flags[F_BEACON + n]),
            Entity::Starter(kind) => What::Kin(kind, DOWN, (self.ticks as i32 / 18 + x) % 2, false),
            Entity::Guardian(kind, ..) => What::Great(kind),
            Entity::Boss if m.raw(x - 1, y) != '3' && m.raw(x, y + 1) == '3' => What::Boss,
            _ => return,
        };
        figures.push(match (away, what) {
            (Some(who), What::Person(look, _)) => {
                let (x, y) = who.place();
                Figure { depth: y, x, y, what: What::Walker(look, who.dir, who.foot()) }
            }
            (None, What::Person(look, dir)) => match self.pacers.iter().find(|pacer| pacer.at == (x, y)) {
                Some(pacer) => {
                    let (x, y) = pacer.place();
                    Figure { depth: y, x, y, what: What::Walker(look, dir, pacer.foot()) }
                }
                None => Figure::at(x, y, What::Person(look, dir)),
            },
            (_, what) => Figure::at(x, y, what),
        });
    }

    /// The player, and the lead kin behind them.
    fn add_travellers(&self, figures: &mut Vec<Figure>) {
        let step = self.step_done();
        let (x, y) = slide(self.from, (self.x, self.y), step);
        let (tail_x, tail_y, tail_dir) = self.tail;
        let left_behind = (tail_x, tail_y) != (self.x, self.y) || self.stride > 0;
        if let Some(lead) = self.party.first() {
            if left_behind && !hooks::alone(self) && self.tile(self.map, tail_x, tail_y) != '~' {
                let (kin_x, kin_y) = slide(self.tail_from, (tail_x, tail_y), step);
                if (kin_x, kin_y) != (x, y) {
                    let bob = if self.stride > 0 { self.stride / 12 % 2 } else { self.ticks as i32 / 24 % 2 };
                    let what = What::Kin(lead.kind, tail_dir, bob, lead.gild);
                    figures.push(Figure { depth: kin_y - 1, x: kin_x, y: kin_y, what });
                }
            }
        }
        let what = match hooks::hero(self) {
            Some(draw) => What::Own(Box::new(draw)),
            None => What::Hero(if self.stride > 0 && self.stride < 34 { 1 + self.steps % 2 } else { 0 }),
        };
        figures.push(Figure { depth: y, x, y, what });
    }

    /// Draws one of them. The canvas starts at its tile's corner. `hero` is where the player is from here, and `front`
    /// says that this stands before them.
    pub(super) fn draw_figure(&mut self, figure: Figure, hero: (i32, i32), front: bool) {
        let t = self.ticks as i32;
        match figure.what {
            What::Tree(kind) => {
                self.canvas.ellipse(8, 14, 11, 4, INK, 0.25);
                let tree = &self.props.tree[kind];
                if front {
                    self.canvas.blit_thin(tree, -12, -30, hero)
                } else {
                    self.canvas.blit(tree, -12, -30, false)
                }
            }
            What::Bush(kind) => {
                self.canvas.ellipse(8, 14, 14, 4, INK, 0.25);
                self.canvas.blit(&self.props.bush[kind], -12, 16 - BUSH, false);
            }
            What::Lamp => {
                let on = self.flags[self.this_map().lit_by] || self.map == WICK;
                self.canvas.blit(&self.props.lamp[on as usize], -6, -13, false);
                if on {
                    self.canvas.ellipse(8, -5, 11, 11, 0xffe08a, 0.22);
                }
            }
            What::Crystal => self.canvas.blit(&self.props.crystal, -3, -6, false),
            What::Sign => self.canvas.blit(&self.props.sign, -2, -5, false),
            What::Item => {
                self.canvas.ellipse(8, 13, 6, 2, INK, 0.25);
                self.canvas.blit(&self.props.item, 0, -((t / 20) % 2), false);
            }
            What::Beacon(on) => {
                let picture = if on { 1 + (t / 10 % 2) as usize } else { 0 };
                self.canvas.blit(&self.props.beacon[picture], -12, -25, false);
                if on {
                    self.canvas.ellipse(8, -10, 30, 28, 0xffc860, 0.18);
                }
            }
            What::Person(look, dir) => self.draw_person(look, dir, 0),
            What::Walker(look, dir, foot) => self.draw_person(look, dir, foot),
            What::Hero(stride) => {
                self.draw_person(look::HERO, self.dir, stride);
                self.draw_lantern();
            }
            What::Stall(cart, look) => {
                let i = self.person(look);
                village::stall(&mut self.canvas, &self.people[i].1[1][0], cart, t);
            }
            What::Thing(thing, at) => self.lend(|g, c| (thing.draw)(g, c, at, t)),
            What::Nook(thing, shift) => {
                let biome = self.this_map().biome;
                skills::art::snag(&mut self.canvas, thing, biome, t + shift);
            }
            What::Great(kind) => {
                let bob = (t / 28) % 2;
                self.canvas.ellipse(8, 13, 26, 9, 0xffe9a0, 0.16 + 0.05 * (t as f32 * 0.06).sin());
                self.canvas.ellipse(8, 13, 16, 4, INK, 0.35);
                self.canvas.blit(&kin::art::sprite(kind as usize, 46), -15, -31 - bob, false);
            }
            What::Mark(ready) => draw_mark(&mut self.canvas, ready, t),
            What::Kin(kind, dir, bob, gilded) => {
                self.canvas.ellipse(8, 13, 7, 2, INK, 0.28);
                self.canvas.blit(&kin::art::finish(kind as usize, 24, gilded), -4, -8 - bob, dir == LEFT);
            }
            What::Fog => draw_fog(&mut self.canvas, t, figure.x / RES),
            What::Boss => {
                self.canvas.ellipse(16, 47, 30, 6, INK, 0.5);
                self.canvas.blit(&kin::art::sprite(24, 60), -14, -10 + (t / 30) % 2, false);
            }
            What::Own(draw) => draw(self, t),
        }
    }

    fn draw_person(&mut self, look: Look, dir: u8, stride: i32) {
        let i = self.person(look);
        self.canvas.ellipse(8, 13, 6, 2, INK, 0.28);
        let side = [0, 1, 2, 2][dir as usize];
        self.canvas.blit(&self.people[i].1[side][stride as usize], -4, -9, dir == LEFT);
    }

    /// The player's lantern, and the grass round their feet.
    fn draw_lantern(&mut self) {
        let hand = [(14, 6), (-1, 6), (0, 7), (12, 7)][self.dir as usize];
        wardrobe::art::lantern(&mut self.canvas, self.wardrobe.outfit(), hand);
        let under = self.tile(self.map, self.x, self.y);
        if wild_tile(under) && self.stride == 0 && under != 'u' {
            let tuft = if under == 'n' { &self.props.reeds } else { &self.props.grass };
            let low = Sprite { w: P, h: 12, px: tuft.px[(P * 20) as usize..].to_vec() };
            self.canvas.blit(&low, 0, 10, false);
        }
    }
}

/// Between two tiles, in real pixels, this many 48ths of the way.
pub(super) fn slide(from: (i32, i32), to: (i32, i32), step: i32) -> (i32, i32) {
    (from.0 * P + (to.0 - from.0) * P * step / 48, from.1 * P + (to.1 - from.1) * P * step / 48)
}

/// The bubble over somebody's head.
fn draw_mark(c: &mut Canvas, ready: bool, t: i32) {
    let top = -25 - (t / 16) % 2;
    let (x, y, paper) = (2 * RES, top * RES, if ready { 0xffd86a } else { CREAM });
    c.rounded(x - 2, y - 2, 28, 28, 9, INK);
    for i in 0..6 {
        c.fine(x + 6 + i, y + 25 + i, 12 - i * 2, 2, INK);
    }
    c.rounded(x, y, 24, 24, 8, paper);
    for i in 0..4 {
        c.fine(x + 8 + i, y + 23 + i, 8 - i * 2, 2, paper);
    }
    c.text_flat(8, top + 2, if ready { "?" } else { "!" }, 0x7a2f3a);
}

fn draw_fog(c: &mut Canvas, t: i32, wave: i32) {
    for (i, color) in [0x8f97ba, 0xb4bad4, 0xd4d8ea, 0xa2a9c8, 0xc4c9de].into_iter().enumerate() {
        let a = t as f32 * 0.03 + i as f32 * 1.7 + wave as f32 * 0.1;
        let (dx, dy) = ((a.cos() * 5.0) as i32, (a.sin() * 4.0) as i32 - i as i32 * 5);
        c.ellipse(8 + dx, 10 + dy, 12, 8, color, 0.8);
    }
}
