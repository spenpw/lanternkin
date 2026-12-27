//! Your own hearth: a cottage on Buttercup Down that the player can buy and furnish. Whoever rests at the lodge
//! wanders about in it.
//!
//! `pieces` is the list of everything that can stand there, `roamers` moves the kin, and `pages` draws the carpenter's
//! catalogue and the store cupboard. A piece is never lost: whatever is owned and doesn't stand somewhere is in store.
mod pages;
mod pieces;
mod roamers;
use super::Feature;
use crate::data::look;
use crate::engine::audio::{Sfx, Tune};
use crate::game::{Event, Figure, Game};
use crate::menus::Menu;
use crate::world::maps::{Entity::*, *};
use crate::world::patches::Patch;
use crate::world::tiles::P;
pub(crate) use pages::Page;
use pieces::{From, CLOCK, N, PIECES, RUG, STOOL, TABLE};
use roamers::Roamer;

pub static FEATURE: Feature = Feature {
    maps: &[COTTAGE_MAP],
    patches: &[Patch::Add(DOWNS, &[(6, 13)], '%', '.', Actor(CARPENTER, DOWN, carpenter))],
    save: |g| {
        let c = &g.cottage;
        if !c.bought {
            return String::new();
        }
        let owned: String = c.owned.iter().map(|count| format!(" {count}")).collect();
        let stands: String = c.stands.iter().map(|s| format!(" {} {} {}", s.piece, s.at.0, s.at.1)).collect();
        format!("cottage{owned}\nfurniture{stands}\n")
    },
    load: |g, key, numbers| match key {
        "cottage" => {
            g.cottage.bought = true;
            for (count, saved) in g.cottage.owned.iter_mut().zip(numbers) {
                *count = (*saved).clamp(0, MOST);
            }
        }
        "furniture" => {
            let stand = |n: &[i32]| Stand { piece: usize::try_from(n[0]).unwrap_or(N), at: (n[1], n[2]) };
            g.cottage.stands = numbers.chunks_exact(3).map(stand).collect();
        }
        _ => {}
    },
    forget: |g| g.cottage = Cottage::default(),
    // Whatever makes no sense goes back into the store.
    loaded: |g| {
        for stand in std::mem::take(&mut g.cottage.stands) {
            if stand.piece < N && g.in_store(stand.piece) > 0 && g.fits(stand.piece, stand.at) {
                g.cottage.stands.push(stand);
            }
        }
    },
    arrive: Game::let_kin_in,
    frame: |g, _| g.let_kin_roam(),
    blocks: |g, x, y| g.map == MYHOUSE && (g.standing((x, y)).is_some() || g.roamer_at((x, y)).is_some()),
    poke: |g, x, y| {
        if g.map != MYHOUSE {
            return false;
        }
        if g.pet_roamer((x, y)) {
            return true;
        }
        let piece = g.standing((x, y));
        if let Some(piece) = piece {
            g.touch_furniture(piece);
        }
        piece.is_some()
    },
    idle: |g| {
        let spot = g.ahead();
        if g.map == MYHOUSE && g.cottage.bought && g.is_floor(spot) {
            g.arrange(spot);
        }
    },
    floor: |g, c, t| {
        if g.map == MYHOUSE {
            let org = c.org;
            for stand in g.cottage.stands.iter().filter(|s| PIECES[s.piece].flat) {
                c.org = (org.0 + stand.at.0 * P, org.1 + stand.at.1 * P);
                (PIECES[stand.piece].draw)(g, c, t);
            }
            c.org = org;
        }
    },
    stand: |g, figures| {
        if g.map == MYHOUSE {
            for stand in g.cottage.stands.iter().filter(|s| !PIECES[s.piece].flat) {
                let draw = PIECES[stand.piece].draw;
                figures.push(Figure::own(stand.at.0, stand.at.1, move |g, t| g.lend(|g, c| draw(g, c, t))));
            }
            g.show_roamers(figures);
        }
    },
    ..Feature::PLAIN
};

const CARPENTER: crate::data::Look = look::wear(look::CAP, [0x8a4a2a, 0x7a8a4a, 0xe0b08a, 0x5a4634]);
const PRICE: i32 = 1500;
/// The most of one piece that anybody can own.
const MOST: i32 = 24;

const COTTAGE_MAP: Map = Map {
    name: "Wendle's Spare Cottage",
    biome: Biome::Indoor,
    tune: Tune::Town,
    roof: 0,
    lit_by: F_ALWAYS,
    dark: false,
    wild: &[],
    lvls: (0, 0),
    rows: &[
        "||||||||||||||||",
        "|_____hh_____bb|",
        "|____________bb|",
        "|______________|",
        "|______________|",
        "|______________|",
        "|______________|",
        "|______________|",
        "|______________|",
        "|||||||1||||||||",
    ],
    entities: &[('1', 'x', Warp(DOWNS, '9', DOWN))],
};
/// The tile inside the door, which has to stay free.
const DOORSTEP: (i32, i32) = (7, 8);

/// One piece of furniture, and where it stands.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Stand {
    piece: usize,
    at: (i32, i32),
}

#[derive(Default)]
pub struct Cottage {
    bought: bool,
    /// How many of each piece the carpenter has made. Trophies aren't counted: they follow from what the player did.
    owned: [i32; N],
    stands: Vec<Stand>,
    /// Not saved.
    roamers: Vec<Roamer>,
}

impl Game {
    /// What a map is called just now: the cottage takes another name once it is the player's.
    pub(crate) fn place_name(&self, map: usize) -> &'static str {
        if map == MYHOUSE && self.cottage.bought {
            "Your Own Hearth"
        } else {
            MAPS[map].name
        }
    }

    /// The tile the player faces.
    fn ahead(&self) -> (i32, i32) {
        let (dx, dy) = delta(self.dir);
        (self.x + dx, self.y + dy)
    }

    /// How many of this piece aren't standing anywhere.
    fn in_store(&self, piece: usize) -> i32 {
        let owned = match PIECES[piece].from {
            From::Shop(_) => self.cottage.owned[piece],
            From::Won(by) => by(self) as i32,
        };
        owned - self.cottage.stands.iter().filter(|s| s.piece == piece).count() as i32
    }

    /// Whatever stands on this tile, rugs aside.
    fn standing(&self, at: (i32, i32)) -> Option<usize> {
        self.cottage.stands.iter().find(|s| s.at == at && !PIECES[s.piece].flat).map(|s| s.piece)
    }

    fn rug_at(&self, at: (i32, i32)) -> Option<usize> {
        self.cottage.stands.iter().find(|s| s.at == at && PIECES[s.piece].flat).map(|s| s.piece)
    }

    fn is_floor(&self, (x, y): (i32, i32)) -> bool {
        MAPS[MYHOUSE].tile(x, y) == '_'
    }

    /// Whether this piece can go there without shutting off any part of the room.
    fn fits(&self, piece: usize, at: (i32, i32)) -> bool {
        if !self.is_floor(at) {
            return false;
        }
        if PIECES[piece].flat {
            return self.rug_at(at).is_none();
        }
        if at == DOORSTEP || self.standing(at).is_some() {
            return false;
        }
        let free = |spot| self.is_floor(spot) && spot != at && self.standing(spot).is_none();
        let mut reached = vec![DOORSTEP];
        let mut next = 0;
        while let Some(&(x, y)) = reached.get(next) {
            for spot in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if free(spot) && !reached.contains(&spot) {
                    reached.push(spot);
                }
            }
            next += 1;
        }
        let m = &MAPS[MYHOUSE];
        let all = (0..m.h()).flat_map(|y| (0..m.w()).map(move |x| (x, y))).filter(|spot| free(*spot)).count();
        reached.len() == all
    }

    /// Everything that could be brought out of the store.
    fn stored(&self) -> Vec<usize> {
        (0..N).filter(|piece| self.in_store(*piece) > 0).collect()
    }

    /// The player looks at an empty bit of floor.
    fn arrange(&mut self, at: (i32, i32)) {
        if self.stored().is_empty() && self.rug_at(at).is_none() {
            return self.say("There's room for something here. The carpenter outside will have ideas.");
        }
        self.synth.sfx(Sfx::Ok);
        self.menu.push(Menu::Hearth(Page::Store(0, at)));
    }

    fn put(&mut self, piece: usize, at: (i32, i32)) -> bool {
        let fits =
            self.in_store(piece) > 0 && self.fits(piece, at) && (PIECES[piece].flat || self.roamer_at(at).is_none());
        if fits {
            self.cottage.stands.push(Stand { piece, at });
        }
        fits
    }

    fn take_away(&mut self, piece: usize, at: (i32, i32)) {
        self.cottage.stands.retain(|s| *s != Stand { piece, at });
        self.synth.sfx(Sfx::Puff);
    }

    fn touch_furniture(&mut self, piece: usize) {
        let name = PIECES[piece].name.to_lowercase();
        if piece == CLOCK {
            let words = self.clock_words();
            self.say(&words);
        }
        self.events.push_back(Event::Ask(
            format!("Put the {name} back in the store?"),
            vec![Event::Do(|g| {
                let at = g.ahead();
                if let Some(piece) = g.standing(at) {
                    g.take_away(piece, at);
                    g.autosave();
                }
            })],
        ));
    }

    fn buy_cottage(&mut self) {
        if self.cottage.bought {
            return;
        }
        if self.coins < PRICE {
            return self
                .say("Wendle: Ah. Not quite enough, that. It isn't going anywhere. Come back when you have it.");
        }
        self.coins -= PRICE;
        self.cottage.bought = true;
        (self.cottage.owned[RUG], self.cottage.owned[TABLE], self.cottage.owned[STOOL]) = (4, 1, 2);
        self.synth.sfx(Sfx::Level);
        self.say(
            "The cottage is yours!\n\
            Wendle: There's a table in the store cupboard, two stools and a bit of rug. Face an empty spot and press A \
            to put something there.",
        );
        self.say("Wendle: And don't worry about the kin. Once there's a fire lit, whoever is at the lodge will find their way in.");
        self.autosave();
    }
}

/// Wendle, who built the cottage and makes what goes in it.
fn carpenter(g: &mut Game, _: (i32, i32)) {
    if g.cottage.bought {
        let words = match g.cottage.stands.len() {
            0..=3 => "Wendle: A bit of an echo in there still, isn't there?",
            4..=14 => "Wendle: It's coming along nicely. I looked in through the window. I hope that's all right.",
            _ => "Wendle: Now that's what I call a home! I've started telling people it was my idea.",
        };
        g.say(words);
        let ask = Event::Ask(
            "See what the carpenter can make?".into(),
            vec![Event::Do(|g| {
                g.menu.push(Menu::Hearth(Page::Catalogue(0)));
            })],
        );
        return g.events.push_back(ask);
    }
    g.say("Wendle: I built this one for myself, and then I built a better one. Good walls, dry roof, a hearth that draws. All it wants is somebody in it.");
    let question = format!("Buy the cottage for {PRICE} coins? You have {}.", g.coins);
    g.events.push_back(Event::Ask(question, vec![Event::Do(Game::buy_cottage)]));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::gfx::has_glyph;
    use crate::kin::Kin;

    fn at_home() -> Game {
        let mut g = Game::new(5, None);
        g.flags[F_START] = true;
        g.party = vec![Kin::new(10, 12)];
        g.coins = PRICE + 100;
        (g.map, g.x, g.y) = (MYHOUSE, DOORSTEP.0, DOORSTEP.1);
        g.buy_cottage();
        g
    }

    fn again(g: &Game) -> Game {
        Game::new(2, Some(&g.to_save()))
    }

    #[test]
    fn a_cottage_is_bought_once_and_furnished() {
        let mut g = Game::new(5, None);
        assert!(!g.place_name(MYHOUSE).contains("Your"), "it is Wendle's until it is paid for");
        g = at_home();
        assert_eq!(g.place_name(MYHOUSE), "Your Own Hearth");
        g.buy_cottage();
        assert_eq!((g.coins, g.stored()), (100, vec![RUG, TABLE, STOOL]));
        assert!(g.put(TABLE, (3, 4)) && !g.put(TABLE, (5, 4)), "there is only one table");
        assert!(g.put(RUG, (3, 4)) && !g.put(RUG, (3, 4)), "one rug to a tile, and furniture may stand on it");
        assert!(!g.put(STOOL, DOORSTEP) && !g.put(STOOL, (6, 1)) && !g.put(STOOL, (0, 3)));
        assert!(g.blocked(MYHOUSE, 3, 4) && !g.blocked(MYHOUSE, 4, 4));
        let mut h = again(&g);
        assert_eq!(h.cottage.stands, g.cottage.stands);
        h.take_away(TABLE, (3, 4));
        assert_eq!((h.in_store(TABLE), h.in_store(RUG), h.blocked(MYHOUSE, 3, 4)), (1, 3, false));
    }

    #[test]
    fn nothing_can_wall_off_a_corner() {
        let mut g = at_home();
        g.cottage.owned[STOOL] = MOST;
        assert!(g.put(STOOL, (2, 1)));
        assert!(!g.put(STOOL, (1, 2)), "the corner would be out of reach");
        let everywhere = (1..15).flat_map(|x| (1..9).map(move |y| (x, y)));
        for spot in everywhere {
            g.put(STOOL, spot);
        }
        assert!(g.cottage.stands.len() > 10 && again(&g).cottage.stands == g.cottage.stands);
    }

    #[test]
    fn broken_saves_put_everything_back_in_store() {
        let mut g = at_home();
        g.put(TABLE, (3, 4));
        let save = g.to_save().replace("furniture 2 3 4", "furniture 2 3 4 2 4 4 99 1 1 3 0 0 3 7 8 -5 2 2 1");
        let g = Game::new(2, Some(&save));
        assert_eq!(g.cottage.stands, [Stand { piece: TABLE, at: (3, 4) }]);
        assert!(!Game::new(1, None).to_save().contains("cottage"));
    }

    #[test]
    fn trophies_turn_up_by_themselves() {
        let mut g = at_home();
        let won = |g: &Game| g.stored().into_iter().filter(|p| matches!(PIECES[*p].from, From::Won(_))).count();
        assert_eq!(won(&g), 0);
        g.flags[F_BEACON] = true;
        g.village.glass = 210;
        assert_eq!(won(&g), 3);
        for piece in &PIECES {
            assert!(piece.name.chars().chain(piece.about.chars()).all(has_glyph), "{}", piece.name);
        }
    }

    #[test]
    fn kin_roam_without_walking_into_anything() {
        let mut g = at_home();
        g.lodge = [74, 38, 76, 10, 14, 19].map(|kind| Kin::new(kind, 9)).to_vec();
        g.lodge[1].by_fire = true;
        for (i, spot) in [(3, 4), (4, 6), (9, 3)].into_iter().enumerate() {
            g.put([TABLE, STOOL, STOOL][i], spot);
        }
        g.let_kin_in();
        assert_eq!(g.cottage.roamers.len(), roamers::MOST);
        let start: Vec<_> = g.cottage.roamers.iter().map(|r| r.at).collect();
        for _ in 0..4000 {
            g.let_kin_roam();
            let spots: Vec<_> = g.cottage.roamers.iter().map(|r| r.at).collect();
            for (i, spot) in spots.iter().enumerate() {
                assert!(g.is_floor(*spot) && g.standing(*spot).is_none() && *spot != (g.x, g.y));
                assert!(!spots[..i].contains(spot), "two of them on one tile");
            }
        }
        assert!(start != g.cottage.roamers.iter().map(|r| r.at).collect::<Vec<_>>());
        assert!(g.cottage.roamers.iter().all(|r| !g.lodge[r.place].by_fire));
    }
}
