//! The game itself. Platform-independent:
//! call `tick(buttons)` 60 times a second, then show `canvas.px` and pull audio from `synth`.
//!
//! This file is the state and the clock. Each other one is a concern of its own: `title`, `walking`, `talking` (who is
//! there, and what they say), `events` (what happens next), `dialog`, `fights` (how battles begin and end), `blaze`,
//! `travel` (from one place or screen to another), `places` (what stands where), `saving`, and for the picture `drawing`,
//! `scene`, `figures` and `ending`. Menus are in src/menus, and everything else the player can do is in src/features.
mod blaze;
mod dialog;
mod drawing;
mod ending;
mod events;
mod favours;
mod fights;
mod figures;
mod pacing;
mod places;
mod saving;
mod scene;
mod talking;
mod testing;
mod title;
mod travel;
mod walking;
mod watching;
pub use crate::engine::pad::Pad;
use crate::menus::Menu;
pub use events::Event;
pub(crate) use figures::{Figure, What};
pub(crate) use travel::Go;
pub(crate) use walking::WAYS;

use crate::battle::arena::Arena;
use crate::battle::*;
use crate::data::*;
use crate::engine::audio::{Sfx, Synth, Tune};
use crate::engine::gfx::*;
use crate::features::bicycle;
use crate::features::candlewood;
use crate::features::cooking::Cooking;
use crate::features::deeps::Deeps;
use crate::features::evening::Evening;
use crate::features::feats::Feats;
use crate::features::festival::Calendar;
use crate::features::friendship::Friends;
use crate::features::garden::Garden;
use crate::features::gather;
use crate::features::hall::Hall;
use crate::features::hearth::Cottage;
use crate::features::hearths::Hearths;
use crate::features::leaf;
use crate::features::lessons;
use crate::features::letters::Letters;
use crate::features::nursery::Nursery;
use crate::features::pairs::Tandem;
use crate::features::puzzle::Live;
use crate::features::rekindle;
use crate::features::skills;
use crate::features::solmark::Desert;
use crate::features::treasure::Treasure;
use crate::features::village::{Gain, Play, Village};
use crate::features::wardrobe::Wardrobe;
use crate::features::wicks::Wicks;
use crate::platform::host::Host;
use crate::story::{self, Show};
use crate::world::maps::*;
use crate::world::tiles::Props;
use crate::world::worldmap;
use dialog::Dialog;
use std::collections::VecDeque;

/// What fills the screen. A number is the frame it has reached.
pub(crate) enum Mode {
    /// With the cursor.
    Title(usize),
    World,
    Battle(Box<Arena>),
    Ending(i32),
    /// One of the village's pastimes.
    Play(Box<Play>),
    /// A full-screen scene of the story.
    Show(&'static Show, i32),
    /// A visit to Candlewood.
    Wood(Box<candlewood::Inside>),
}

pub struct Game {
    pub canvas: Canvas,
    pub synth: Synth,
    /// Set whenever progress should be written to storage. The shell answers with `save_done`.
    pub save_out: Option<String>,
    pub host: Host,
    pub quit: bool,
    /// Tests turn this off to run the rules without rendering.
    pub drawing: bool,
    /// What has happened so far. Every number is listed in src/flags.rs.
    pub flags: [bool; N_FLAGS],
    // Where the player is. While they walk, this is already the tile they walk to.
    pub map: usize,
    pub x: i32,
    pub y: i32,
    pub dir: u8,
    pub party: Vec<Kin>,
    /// Kin that stayed at the hearth.
    pub lodge: Vec<Kin>,
    pub bag: [i32; N_ITEMS],
    /// Loose charms by kind, crafting materials, and favours as (state, count): 0 unasked, 1 under way, 2 done.
    pub charms: [i32; N_CHARMS],
    pub mats: [i32; 4],
    pub quests: [(u8, i32); N_QUESTS],
    /// Best round reached in the endless trial.
    pub trial: u32,
    pub village: Village,
    /// Keepers who will want a rematch, and when.
    pub embers: rekindle::Embers,
    pub gathering: gather::Gathering,
    /// Prizes taken for filling the journal.
    pub leaf: [bool; leaf::N],
    pub wood: candlewood::Wood,
    /// Lessons owned.
    pub lessons: [bool; lessons::N],
    /// 0 gentle, 1 standard, 2 fierce.
    pub difficulty: u8,
    pub coins: i32,
    /// By species: met, and befriended.
    pub seen: Vec<bool>,
    pub friend: Vec<bool>,
    /// Maps visited so far, for the map screen.
    pub been: Vec<bool>,
    pub rng: Rng,
    /// Frames since the game was opened.
    pub ticks: u64,
    pub puzzle: Live,
    pub story: story::State,
    /// Hedges cut, rocks broken and hidden things found, by number: see features/skills.
    pub cleared: Vec<bool>,
    /// The bicycle, and whether walking runs: see features/bicycle.
    pub wheels: bicycle::Wheels,
    /// What the hero wears and owns. Change it with `dress`.
    pub(crate) wardrobe: Wardrobe,
    /// Moods and warmth.
    pub(crate) friends: Friends,
    pub(crate) cooking: Cooking,
    pub treasure: Treasure,
    pub letters: Letters,
    pub(crate) evening: Evening,
    pub(crate) desert: Desert,
    pub(crate) nursery: Nursery,
    pub(crate) cottage: Cottage,
    pub(crate) garden: Garden,
    pub(crate) hall: Hall,
    pub(crate) deeps: Deeps,
    /// The party, while others battle for it in the Shuttered Hall. Never saved: there is no saving in a battle.
    pub(crate) resting: Option<Vec<Kin>>,
    pub(crate) tandem: Tandem,
    /// Drowsy wicks: those in the bag, and the one in the lantern.
    pub(crate) wicks: Wicks,
    pub(crate) hearths: Hearths,
    pub(crate) festival: Calendar,
    pub(crate) feats: Feats,
    /// The last hearth: map, x, y.
    pub(crate) home: (usize, i32, i32),
    /// The tile being left, and how far the step has got, in 48ths. 0 is standing still.
    pub(crate) from: (i32, i32),
    pub(crate) stride: i32,
    /// Steps taken without stopping.
    pub(crate) steps: i32,
    /// Frames for which holding a button only turns the player round.
    pub(crate) turn_wait: i32,
    /// The lead kin, one tile behind: where it is, where it looks, and which tile it is leaving.
    pub(crate) tail: (i32, i32, u8),
    pub(crate) tail_from: (i32, i32),
    /// Frames for which keepers have been on the watch here, and the one who has left their post to challenge the player.
    pub(crate) watch: i32,
    pub(crate) challenger: Option<watching::Challenger>,
    /// Keepers who walk about near their post, as long as the player is on this map. Not saved.
    pub(crate) pacers: Vec<pacing::Pacer>,
    /// Steps left before wild kin come out again.
    pub(crate) grace: i32,
    pub(crate) fast_text: bool,
    pub(crate) pad: Pad,
    pub(crate) mode: Mode,
    /// Open menus. The last one is on top.
    pub(crate) menu: Vec<Menu>,
    /// What happens next, one after another.
    pub(crate) events: VecDeque<Event>,
    pub(crate) dialog: Option<Dialog>,
    /// Going dark, and light again from frame 16 on. In between it goes there.
    pub(crate) fade: Option<(i32, Option<Go>)>,
    /// Frames for which the place's name still shows.
    pub(crate) banner: i32,
    /// Frames left, and a few words in the corner.
    pub(crate) toast: (i32, String),
    /// The save that the title screen offers to continue.
    pub(crate) saved: Option<String>,
    /// The painted ground of the current map, in the two pictures that its water moves between.
    pub(crate) ground: [Sprite; 2],
    /// The map it shows, and which conditional things were there.
    pub(crate) ground_map: (usize, u64),
    pub(crate) props: Props,
    /// Everyone drawn so far: down, up and sideways, standing and with either foot forward.
    pub(crate) people: Vec<(Look, [[Sprite; 3]; 3])>,
    pub(crate) chart: worldmap::Chart,
    /// Temporary: per-phase tick timings in ns, read by the stats log. 0 logic, 1 draw total,
    /// then the parts of draw_world: 2 ground, 3 floor, 4 figures, 5 paint, 6 light, 7 rest.
    pub stats: bool,
    pub ph: [u128; 8],
}

pub(crate) const N_CHARMS: usize = CHARMS.len();
pub(crate) const N_QUESTS: usize = QUESTS.len();

/// Frames that go by in a scene for each real one: holding A hurries it.
fn hurry(pad: &Pad) -> i32 {
    if pad.held(Pad::A) {
        4
    } else {
        1
    }
}

impl Game {
    pub fn new(seed: u64, save: Option<&str>) -> Self {
        let mut g = Game {
            canvas: Canvas::new(),
            synth: Synth::new(),
            save_out: None,
            host: Host::default(),
            quit: false,
            drawing: true,
            flags: [false; N_FLAGS],
            map: WICK,
            x: 6,
            y: 9,
            dir: DOWN,
            party: vec![],
            lodge: vec![],
            bag: std::array::from_fn(|i| [2, 0, 0, 0, 3].get(i).copied().unwrap_or(0)),
            charms: [0; N_CHARMS],
            mats: [0; 4],
            quests: [(0, 0); N_QUESTS],
            trial: 0,
            village: Village::new(seed),
            embers: Default::default(),
            gathering: Default::default(),
            leaf: [false; leaf::N],
            wood: Default::default(),
            lessons: [false; lessons::N],
            difficulty: 1,
            coins: 200,
            seen: vec![false; SPECIES.len()],
            friend: vec![false; SPECIES.len()],
            been: (0..MAPS.len()).map(|m| m == WICK).collect(),
            rng: Rng(seed | 1),
            ticks: 0,
            puzzle: Live::default(),
            story: Default::default(),
            cleared: vec![false; skills::N_NOOKS],
            wheels: Default::default(),
            wardrobe: Default::default(),
            wicks: Default::default(),
            friends: Default::default(),
            cooking: Default::default(),
            treasure: Default::default(),
            letters: Default::default(),
            evening: Default::default(),
            desert: Default::default(),
            nursery: Default::default(),
            cottage: Default::default(),
            garden: Default::default(),
            hall: Default::default(),
            deeps: Default::default(),
            resting: None,
            tandem: Default::default(),
            hearths: Default::default(),
            festival: Default::default(),
            feats: Default::default(),
            home: (LODGE, 7, 7),
            from: (6, 9),
            stride: 0,
            steps: 0,
            turn_wait: 0,
            tail: (6, 9, DOWN),
            tail_from: (6, 9),
            watch: 0,
            challenger: None,
            pacers: vec![],
            grace: 6,
            fast_text: false,
            pad: Pad::default(),
            mode: Mode::Title(0),
            menu: vec![],
            events: VecDeque::new(),
            dialog: None,
            fade: None,
            banner: 0,
            toast: (0, String::new()),
            saved: save.map(|s| s.to_string()),
            ground: std::array::from_fn(|_| Sprite { w: 0, h: 0, px: vec![] }),
            ground_map: (999, 0),
            props: Props::new(),
            people: vec![],
            chart: Default::default(),
            stats: false,
            ph: [0; 8],
        };
        g.flags[F_ALWAYS] = true;
        if let Some(s) = save {
            if !g.load(s) {
                g.saved = None;
            }
        }
        g.synth.play(Tune::Title);
        g
    }

    pub fn in_battle(&self) -> bool {
        matches!(self.mode, Mode::Battle(_))
    }

    pub fn arena(&self) -> Option<&Arena> {
        if let Mode::Battle(a) = &self.mode {
            Some(a)
        } else {
            None
        }
    }

    pub fn pastime(&self) -> Option<&Play> {
        if let Mode::Play(a) = &self.mode {
            Some(a)
        } else {
            None
        }
    }

    pub(crate) fn banner_gone(&self) -> bool {
        self.banner == 0
    }

    pub fn in_wood(&self) -> Option<&candlewood::Inside> {
        if let Mode::Wood(i) = &self.mode {
            Some(i)
        } else {
            None
        }
    }

    pub fn in_world(&self) -> bool {
        matches!(self.mode, Mode::World)
    }

    /// Nothing is going on, so the player can walk.
    pub fn idle(&self) -> bool {
        self.in_world()
            && self.menu.is_empty()
            && self.events.is_empty()
            && self.dialog.is_none()
            && self.fade.is_none()
            && self.stride == 0
    }

    /// One frame. `buttons` are those held down now, as bits: see `Pad`.
    pub fn tick(&mut self, buttons: u16) {
        self.ticks += 1;
        self.pad.feed(buttons);
        let t0 = std::time::Instant::now();
        if let Some((frame, go)) = self.fade.take() {
            if frame == 16 {
                if let Some(go) = go {
                    self.go(go);
                }
                self.fade = Some((17, None));
            } else if frame < 32 {
                self.fade = Some((frame + 1, go));
            }
            self.veil();
            self.ph[0] += t0.elapsed().as_nanos();
            let t1 = std::time::Instant::now();
            self.draw();
            self.ph[1] += t1.elapsed().as_nanos();
            return;
        }
        let pad = self.pad.clone();
        match std::mem::replace(&mut self.mode, Mode::World) {
            Mode::World => self.world(&pad),
            Mode::Title(cursor) => {
                self.mode = Mode::Title(cursor);
                self.title(&pad);
            }
            Mode::Battle(mut arena) => {
                arena.tick(&pad, &mut self.bag, &mut self.rng, &mut self.synth);
                let done = arena.done;
                self.mode = Mode::Battle(arena);
                if done {
                    self.fade_to(Go::EndFight);
                }
            }
            Mode::Play(mut play) => {
                let gains = play.tick(&pad, &mut self.village, &mut self.rng, &mut self.synth);
                self.mode = Mode::Play(play);
                for gain in gains {
                    self.gain(gain);
                }
            }
            Mode::Wood(mut inside) => {
                self.wood_tick(&mut inside, &pad);
                self.mode = Mode::Wood(inside);
            }
            Mode::Ending(mut frame) => {
                frame += hurry(&pad);
                self.mode = Mode::Ending(frame);
                if frame > ending::LENGTH {
                    self.fade_to(Go::Title);
                }
            }
            Mode::Show(show, mut frame) => {
                frame = (frame + hurry(&pad)).min(show.len);
                self.mode = Mode::Show(show, frame);
                if frame == show.len {
                    self.fade_to(Go::Leave);
                }
            }
        }
        self.veil();
        self.ph[0] += t0.elapsed().as_nanos();
        let t1 = std::time::Instant::now();
        self.draw();
        self.ph[1] += t1.elapsed().as_nanos();
    }

    /// The music is held back until this place's light is back.
    fn veil(&mut self) {
        let on = self.hushed();
        self.synth.veil(on);
    }

    /// The Hush lies over this place, until its light is back. It never crossed the sea: Solmark is only dark.
    pub(crate) fn hushed(&self) -> bool {
        !self.flags[self.this_map().lit_by] && !in_solmark(self.map)
    }

    /// Something won in a pastime.
    fn gain(&mut self, gain: Gain) {
        match gain {
            Gain::Coins(coins) => self.coins += coins,
            Gain::Mat(mat) => self.mats[mat] = (self.mats[mat] + 1).min(999),
            Gain::Item(item) => self.bag[item] = (self.bag[item] + 1).min(99),
            Gain::Luck => self.treasure_luck(),
            Gain::Save => self.autosave(),
            Gain::Wild(kin) => {
                self.synth.sfx(Sfx::Alert);
                self.fade_to(Go::Fight(Foe::Wild, vec![kin]))
            }
            Gain::Leave => self.fade_to(Go::Leave),
        }
    }
}
