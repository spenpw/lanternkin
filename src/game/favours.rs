//! How far along each favour is.

use crate::data::{Goal, MATS, QUESTS, SPECIES};
use crate::game::Game;

impl Game {
    pub(crate) fn progress(&self, q: usize) -> (i32, i32) {
        match QUESTS[q].goal {
            Goal::Bring(m, n) => (self.mats[m].min(n), n),
            Goal::Befriend(kind) => (self.friend[kind as usize] as i32, 1),
            Goal::Friends(n) => ((self.friend.iter().filter(|f| **f).count() as i32).min(n as i32), n as i32),
            Goal::Defeat(_, n) | Goal::Blaze(n) => (self.quests[q].1.min(n), n),
        }
    }

    pub(crate) fn goal_line(&self, q: usize) -> String {
        let (a, b) = self.progress(q);
        let what = match QUESTS[q].goal {
            Goal::Bring(m, _) => format!("{}s gathered", MATS[m]),
            Goal::Befriend(kind) => format!("{} befriended", SPECIES[kind as usize].name),
            Goal::Friends(_) => "Kinds befriended".into(),
            Goal::Defeat(t, _) => format!("{} kin bested", t.name()),
            Goal::Blaze(_) => "Kin blazed up".into(),
        };
        format!("{what}: {a}/{b}")
    }
}
