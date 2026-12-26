//! People, in three directions and three steps.
use crate::data::{look, Look};
use crate::engine::gfx::{mix, Painter, Sprite, INK, RES, S};
use crate::features::wardrobe::art::{self, Side};
use crate::features::wardrobe::pieces::{Outfit, COAT, HAT, SKIN};
use S::*;

/// The colour of a Bushel hat.
const WICKER: u32 = 0xcf9f5c;

/// People are built from the same painter shapes as the kin, on a 24-unit square.
/// frames[dir][step], dir: up, down, side (facing right); step: standing, left foot, right foot.
pub fn person(look: Look) -> [[Sprite; 3]; 3] {
    let (style, colours) = look::cut(look);
    paint(&palette(style, colours), style, None)
}

/// The hero, dressed.
pub fn hero(outfit: &Outfit) -> [[Sprite; 3]; 3] {
    paint(&hero_palette(outfit), look::SHORT, Some(*outfit))
}

/// The hero's colours: everybody's, and then those of `wardrobe::art`.
pub fn hero_palette(outfit: &Outfit) -> Vec<u32> {
    let colours = [outfit.colour(HAT), outfit.colour(COAT), outfit.colour(SKIN), look::HERO[3]];
    art::palette(palette(look::SHORT, colours), outfit)
}

fn paint(palette: &[u32], style: u32, hero: Option<Outfit>) -> [[Sprite; 3]; 3] {
    std::array::from_fn(|dir| {
        std::array::from_fn(|step| {
            let mut painter = Painter::new(24 * RES, 24.0, palette);
            painter.draw(&Figure::new(style, hero, dir, step).shapes());
            painter.finish()
        })
    })
}

/// 0 hair/hat, 1 coat, 2 skin, 3 trousers, 4 boots, 5 trim, 6 dark coat, 7 blush, 8 hair under hats, 9 and 10 the eyes,
/// then the basket's shadow, its weave and band, sacking, the ladle's tin and leather.
fn palette(style: u32, colours: Look) -> [u32; 17] {
    [
        colours[0],
        colours[1],
        colours[2],
        colours[3],
        0x5a3a30,
        0xffc14d,
        mix(colours[1], INK, 0.24),
        mix(colours[2], 0xe8584f, 0.35),
        0x5f4038,
        0x241a3a,
        0xffffff,
        mix(WICKER, INK, 0.42),
        WICKER,
        look::band(style).unwrap_or(mix(WICKER, INK, 0.2)),
        0x3f3f86,
        0xb8bccb,
        0x7a5236,
    ]
}

/// One picture of a person. `L`, `E`, `M`, `D` and `P` are the painter's shapes (see `engine::gfx`); their last
/// number, or the one before the layer in `D`, is a colour of the palette.
struct Figure {
    style: u32,
    /// What the hero has on, if this is the hero.
    hero: Option<Outfit>,
    dir: usize,
    step: usize,
    /// How far the body drops while a foot is in the air.
    bob: f32,
    /// Which way the arms swing.
    sway: f32,
    /// The colour of the hair, which is not the hat's.
    hair: u8,
    shapes: Vec<S>,
}

impl Figure {
    fn new(style: u32, hero: Option<Outfit>, dir: usize, step: usize) -> Self {
        let mut figure = Figure {
            style,
            hero,
            dir,
            step,
            bob: if step == 0 { 0.0 } else { -0.6 },
            sway: [0.0, 1.0, -1.0][step],
            hair: 0,
            shapes: vec![],
        };
        if figure.covered() && !figure.corrie() {
            figure.hair = 8;
        }
        figure
    }

    fn ada(&self) -> bool {
        self.style == look::ADA_CUT
    }

    fn corrie(&self) -> bool {
        matches!(self.style, look::SATCHEL | look::SATCHEL_BASKET)
    }

    /// Whether the hat is one of the Bushel's baskets.
    fn basket(&self) -> bool {
        matches!(self.style, look::PINT | look::SATCHEL_BASKET) || look::band(self.style).is_some()
    }

    /// Whether there is any hat at all.
    fn covered(&self) -> bool {
        self.hero.is_some() || self.style == look::CAP || self.style == look::HARD || self.basket()
    }

    /// All the shapes, from the back to the front.
    fn shapes(mut self) -> Vec<S> {
        self.legs();
        self.long_hair();
        self.body();
        self.head();
        self.clothes();
        self.long_coat();
        self.lantern_basket();
        self.neckerchief();
        self.satchel();
        if self.basket() {
            self.basket_hat();
        } else if let Some(outfit) = self.hero.filter(|outfit| outfit.0[HAT] != 0) {
            self.shapes.extend(art::hat(&outfit, self.side(), 12., 8. + self.bob));
        } else if self.covered() {
            self.hat();
        }
        self.shapes
    }

    /// Trousers and boots.
    fn legs(&mut self) {
        let &mut Figure { dir, step, .. } = self;
        if dir < 2 {
            for (i, x) in [10.0f32, 14.0].into_iter().enumerate() {
                let up = if step == i + 1 { 2.0 } else { 0.0 };
                self.shapes.push(L(x, 17.5, 1.5, x, 20.6 - up, 1.5, 3));
                self.shapes.push(E(x, 21.9 - up, 1.9, 1.3, 0., 4));
            }
        } else {
            let (a, b) = [(0.4, -0.4), (3.0, -3.0), (-2.6, 2.8)][step];
            for (d, lift) in [(b, if step == 2 { 0.0 } else { 0.5 }), (a, 0.0f32)] {
                self.shapes.push(L(12., 17.5, 1.6, 12. + d, 20.6 - lift, 1.5, 3));
                self.shapes.push(E(12.6 + d, 21.9 - lift, 2.1, 1.3, 0., 4));
            }
        }
    }

    fn side(&self) -> Side {
        [Side::Back, Side::Front, Side::Right][self.dir]
    }

    /// The hero's hair, scarf and bag, where they show over the coat.
    fn clothes(&mut self) {
        let (side, bob) = (self.side(), self.bob);
        if let Some(outfit) = self.hero {
            self.shapes
                .extend(art::scarf(&outfit, side, if side == Side::Right { 13. } else { 12. }, 13.2 + bob));
            self.shapes.extend(art::hair_before(&outfit, side, 12., 8. + bob));
            self.shapes.extend(art::bag(&outfit, side, bob));
        }
    }

    /// Hair that falls behind the shoulders.
    fn long_hair(&mut self) {
        let &mut Figure { dir, bob, .. } = self;
        if let Some(outfit) = self.hero {
            self.shapes.extend(art::hair_behind(&outfit, self.side(), 12., 8. + bob));
        }
        if self.style == look::LONG && dir != 1 {
            self.shapes.push(E(if dir == 2 { 10. } else { 12. }, 12. + bob, 4.4, 5., 0., 0));
        }
        if self.style == look::LONG && dir == 1 {
            self.shapes.push(E(12., 11.5 + bob, 5.8, 5., 0., 0));
        }
    }

    /// Coat, arms and hands.
    fn body(&mut self) {
        let &mut Figure { dir, bob, sway, .. } = self;
        if dir < 2 {
            self.shapes.push(L(7.9, 13.6 + bob, 1.3, 7.2, 16.6 + bob + sway * 0.7, 1.3, 6));
            self.shapes.push(E(7.2, 18. + bob + sway * 0.7, 1.1, 1.1, 0., 2));
            self.shapes.push(L(16.1, 13.6 + bob, 1.3, 16.8, 16.6 + bob - sway * 0.7, 1.3, 6));
            self.shapes.push(E(16.8, 18. + bob - sway * 0.7, 1.1, 1.1, 0., 2));
            self.shapes.push(L(12., 13.8 + bob, 3.3, 12., 16.2 + bob, 3.9, 1));
            if dir == 1 {
                self.shapes.extend([M(12., 16. + bob, 0.35, 4., 0., 6), M(12., 12.6 + bob, 3., 1., 0., 5)]);
            } else {
                self.shapes.push(M(12., 17.4 + bob, 4., 0.6, 0., 6));
            }
        } else {
            self.shapes.push(L(12., 13.8 + bob, 2.9, 11.8, 16.2 + bob, 3.4, 1));
            self.shapes.push(M(13.4, 12.4 + bob, 2.6, 0.9, 0., 5));
            self.shapes.push(L(11.8, 13.8 + bob, 1.3, 12. + sway * 1.8, 16.8 + bob, 1.3, 6));
            self.shapes.push(E(12.2 + sway * 2., 18.1 + bob, 1.1, 1.1, 0., 2));
        }
    }

    /// Hair and face.
    fn head(&mut self) {
        let &mut Figure { dir, hair, bob, .. } = self;
        let y = 8.0 + bob;
        if self.style == look::BUN || self.ada() {
            self.shapes.push(E(if dir == 2 { 8. } else { 12. }, y - 4.9, 2.3, 1.9, 0., 0));
        }
        match dir {
            0 => {
                self.shapes.push(E(12., y, 5.4, 5., 0., hair));
                if self.style == look::HOOD {
                    self.shapes.push(M(12., y + 3.6, 4., 0.6, 0., 6));
                }
            }
            1 => {
                self.shapes.push(E(12., y - 0.3, 5.6, 5.1, 0., hair));
                self.shapes.extend([D(12., y + 1.6, 4.5, 3.3, 2, 1), D(12., y + 1.2, 4.4, 2.9, 2, 2)]);
                if !self.style == look::HOOD {
                    self.shapes.push(M(12., y - 1.5, 4.4, 1.1, 0., hair));
                }
                self.shapes.extend([D(9., y + 2.8, 0.8, 0.55, 7, 2), D(15., y + 2.8, 0.8, 0.55, 7, 2)]);
                for x in [10.25, 13.75] {
                    self.shapes.extend([D(x, y + 1.25, 0.6, 1.1, 9, 2), D(x, y + 0.75, 0.3, 0.3, 10, 2)]);
                }
                self.shapes.push(D(12., y + 3.2, 0.8, 0.3, 7, 1));
            }
            _ => {
                self.shapes.push(E(12., y - 0.3, 5.3, 5.1, 0., hair));
                self.shapes.extend([D(15., y + 1.6, 3.4, 3.2, 2, 1), D(15.2, y + 1.2, 3.2, 2.9, 2, 2)]);
                self.shapes.push(M(14., y - 1.5, 3.6, 1.1, 0., hair));
                self.shapes.extend([
                    D(14.2, y + 2.8, 0.8, 0.55, 7, 2),
                    D(15.75, y + 1.25, 0.6, 1.1, 9, 2),
                    D(15.75, y + 0.75, 0.3, 0.3, 10, 2),
                ]);
            }
        }
    }

    /// Ada's coat, almost to the ground, over the legs.
    fn long_coat(&mut self) {
        let &mut Figure { dir, bob, sway, .. } = self;
        if self.ada() {
            let (x, w) = if dir == 2 { (11.8, 3.3) } else { (12., 4.2) };
            self.shapes.push(L(x, 16. + bob, w - 0.5, x + sway * 0.3, 19.2 + bob, w, 1));
            if dir == 1 {
                self.shapes.push(M(12., 18. + bob, 0.35, 4., 0., 6));
            }
        }
    }

    /// The covered basket on Ada's arm, with a thread of light at the lid.
    fn lantern_basket(&mut self) {
        let &mut Figure { dir, bob, .. } = self;
        if self.ada() && dir > 0 {
            let x = if dir == 2 { 15. } else { 18.2 };
            self.shapes.extend([
                L(x - 1.8, 16.2 + bob, 0.45, x, 13.6 + bob, 0.45, 16),
                L(x, 13.6 + bob, 0.45, x + 1.8, 16.2 + bob, 0.45, 16),
                E(x, 18.4 + bob, 2.7, 2., 0., 12),
                M(x, 18.9 + bob, 2.7, 0.35, 0., 11),
                E(x, 16.8 + bob, 2.9, 0.85, 0., 11),
                D(x, 16.9 + bob, 2.2, 0.28, 5, 3),
                E(x, 16.1 + bob, 2.2, 0.8, 0., 1),
            ]);
        }
        if self.ada() && dir == 0 {
            self.shapes.push(E(6., 18.2 + bob, 2.4, 2., 0., 12));
            self.shapes.push(E(6., 16.8 + bob, 2.6, 0.8, 0., 1));
        }
    }

    /// Neckerchief, and the ladle every Pint carries.
    fn neckerchief(&mut self) {
        let &mut Figure { dir, bob, sway, .. } = self;
        if self.basket() {
            self.shapes.push(M(if dir == 2 { 13. } else { 12. }, 13.2 + bob, 3.2, 1.1, 0., 14));
            if dir == 1 {
                self.shapes.push(D(12., 14.7 + bob, 1.1, 0.9, 14, 1));
            }
        }
        if self.style == look::PINT && dir > 0 {
            let x = if dir == 2 { 15.6 + sway * 1.6 } else { 18.2 };
            self.shapes.extend([
                L(x, 18. + bob, 0.5, x + 1.2, 12.6 + bob, 0.5, 15),
                E(x + 1.6, 11.6 + bob, 1.7, 1.4, 0., 11),
                D(x + 1.6, 11.3 + bob, 1.2, 0.7, 5, 3),
            ]);
        }
    }

    /// Corrie's satchel of manuals, and her hair where no basket hides it.
    fn satchel(&mut self) {
        let &mut Figure { dir, bob, .. } = self;
        let y = 8.0 + bob;
        if self.corrie() {
            let x = if dir == 2 { 10.4 } else { 7. };
            self.shapes.extend([
                L(x + 0.6, 16.6 + bob, 0.5, if dir == 2 { 13. } else { 15.4 }, 12.8 + bob, 0.5, 16),
                E(x, 17.8 + bob, 2.3, 1.9, 0., 16),
                M(x, 17. + bob, 2.3, 0.6, 0., 12),
                M(x + 0.3, 18.2 + bob, 0.5, 0.6, 0., 5),
            ]);
        }
        if self.corrie() && !self.basket() {
            for (x, up, w, t) in [(13.4f32, 5.4f32, 2., -28.), (15., 4.4, 1.6, -40.)] {
                self.shapes.push(E(x - if dir == 2 { 1.2 } else { 0. }, y - up, w, 0.9, t, 0));
            }
        }
    }

    /// Upturned wicker, pulled down to the eyebrows: a round top, a woven side and a rolled rim.
    fn basket_hat(&mut self) {
        let &mut Figure { dir, bob, .. } = self;
        let y = 8.0 + bob;
        let x = if dir == 2 { 12.4 } else { 12. };
        // Upturned wicker, pulled down to the eyebrows: a round top, a woven side and a rolled rim.
        self.shapes.push(L(x, y - 5.2, 4.1, x, y - 2.6, 5.4, 12));
        for (dy, w) in [(-6.4f32, 4.4f32), (-4.6, 5.6)] {
            self.shapes.push(M(x, y + dy, w, 0.28, 0., 11));
        }
        for d in [-3.4f32, -1.2, 1.2, 3.4] {
            self.shapes.push(M(x + d, y - 5.4, 0.26, 3.2, d * 3., 11));
        }
        if look::band(self.style).is_some() {
            self.shapes.push(M(x, y - 3.2, 6.4, 1.25, 0., 13));
        }
        self.shapes.push(L(x - 5.4, y - 1.5, 0.95, x + 5.4, y - 1.5, 0.95, 12));
        for i in 0..6 {
            self.shapes.push(M(x - 5. + i as f32 * 2., y - 1.5, 0.3, 0.9, 24., 11));
        }
    }

    /// A hat with a brim, a cap or a hard hat.
    fn hat(&mut self) {
        let &mut Figure { dir, bob, .. } = self;
        let hero = self.hero.is_some();
        let y = 8.0 + bob;
        let cap = self.style == look::CAP;
        let wide = if hero {
            7.6
        } else if cap {
            5.2
        } else {
            6.
        };
        let x = if dir == 2 { 12.4 } else { 12. };
        self.shapes.push(E(x, y - 2.3, wide, if hero { 1.7 } else { 1.3 }, 0., 0));
        self.shapes.push(E(12., y - 4.1, if hero { 4.3 } else { 5. }, if cap { 2.1 } else { 2.7 }, 0., 0));
        self.shapes.push(M(12., y - 2.9, if hero { 4.4 } else { 5. }, 0.7, 0., if cap { 1 } else { 5 }));
        if self.style == look::HARD && dir > 0 {
            self.shapes.push(E(if dir == 2 { 16. } else { 12. }, y - 4.6, 1.5, 1.5, 0., 5));
        }
    }
}
