//! The lesson book, a tutor's page, and choosing who learns.
use super::*;

/// What the pages need to know.
pub struct View<'a> {
    pub party: &'a [Kin],
    pub have: &'a [bool; N],
    pub coins: i32,
    pub mats: &'a [i32; 4],
}

fn paper(c: &mut Canvas, title: &str) {
    c.clear(0x352c63);
    for i in 0..15 {
        c.rect(0, i * 16, W, 8, 0x3a3069);
    }
    c.text(12, 8, title, AMBER);
}

pub(super) fn power(mv: &Move) -> String {
    match (mv.power, mv.effect) {
        (0, _) => "-".into(),
        (p, Effect::Spend) => format!("Pow {p} each"),
        (p, _) => format!("Pow {p}"),
    }
}

/// A move's type, power, cost and description, in a panel 48 high.
fn describe(c: &mut Canvas, y: i32, id: u8) {
    let m = &MOVES[id as usize];
    c.panel(8, y, 304, 48);
    c.chip(18, y + 8, m.ty.color());
    c.text(30, y + 8, m.name, CREAM);
    c.text(136, y + 8, m.ty.name(), m.ty.color());
    c.text(182, y + 8, &power(m), CREAM);
    c.text_right(302, y + 8, &format!("Focus {}", m.cost), AMBER);
    c.text(18, y + 27, m.desc, DIM);
}

/// Who in the party could learn a move right now, in a few words.
pub fn takers(party: &[Kin], m: u8) -> String {
    let v: Vec<&str> = party.iter().filter(|k| can(k, m) == Can::Yes).map(|k| k.name()).collect();
    match v.len() {
        0 => "Nobody with you can learn it now.".into(),
        1 => format!("{} can learn it.", v[0]),
        2 => format!("{} and {} can learn it.", v[0], v[1]),
        n => format!("{n} of your party can learn it."),
    }
}

pub fn draw(c: &mut Canvas, page: &Page, v: &View) {
    match *page {
        Page::Book(cur, kin) => {
            let k = kin.and_then(|i| v.party.get(i));
            paper(c, &k.map_or("Lessons".into(), |k| format!("Lessons for {}", k.name())));
            c.text_right(308, 8, &format!("Found {}/{N}", v.have.iter().filter(|h| **h).count()), CREAM);
            c.panel(8, 24, 304, 136);
            let list = order(v.have);
            let top = cur.saturating_sub(4).min(N - 8);
            for (r, &i) in list.iter().enumerate().skip(top).take(8) {
                let y = 31 + (r - top) as i32 * 16;
                if r == cur {
                    c.select(12, y - 3, 296, 16);
                }
                let m = &MOVES[LESSONS[i].mv as usize];
                if !v.have[i] {
                    c.text(30, y, "- - -", 0x7a6f98);
                    continue;
                }
                c.chip(18, y, m.ty.color());
                c.text(30, y, m.name, CREAM);
                if let Some(k) = k {
                    let s = can(k, LESSONS[i].mv);
                    c.text_right(300, y, &s.text(), s.color());
                    continue;
                }
                c.text(136, y, m.ty.name(), m.ty.color());
                c.text(182, y, &power(m), DIM);
                c.text_right(300, y, &format!("Focus {}", m.cost), AMBER);
            }
            if top > 0 {
                c.text(302, 26, "^", DIM);
            }
            c.panel(8, 164, 304, 50);
            let i = list[cur.min(N - 1)];
            if v.have[i] {
                let m = LESSONS[i].mv;
                c.text(18, 174, MOVES[m as usize].desc, CREAM);
                match k {
                    Some(_) => {
                        let m = &MOVES[m as usize];
                        c.text(18, 192, &format!("{}, {}, Focus {}", m.ty.name(), power(m), m.cost), DIM);
                    }
                    None => {
                        c.text(18, 192, &takers(v.party, m), DIM);
                    }
                }
                c.text(12, 222, "A: teach it   Left/Right: page   B: back", DIM);
            } else {
                c.text(18, 174, "You haven't found this one yet.", CREAM);
                c.text(18, 192, LESSONS[i].hint, DIM);
                c.text(12, 222, "Lessons never wear out   B: back", DIM);
            }
        }
        Page::Tutor(who, cur) => {
            let tu = &TUTORS[who];
            paper(c, tu.name);
            c.text_right(308, 8, &format!("$ {}", v.coins), AMBER);
            c.panel(8, 24, 304, 26);
            for (m, n) in MATS.iter().enumerate() {
                c.text(18 + m as i32 * 74, 32, &format!("{n} {}", v.mats[m]), CREAM);
            }
            c.panel(8, 54, 304, 88);
            for (r, &(m, coins, need)) in tu.teach.iter().enumerate() {
                let y = 62 + r as i32 * 26;
                if r == cur {
                    c.select(12, y - 4, 296, 26);
                }
                let mv = &MOVES[m as usize];
                c.chip(18, y + 5, mv.ty.color());
                c.text(30, y + 5, mv.name, CREAM);
                c.text_right(300, y, &format!("$ {coins}"), if v.coins >= coins { AMBER } else { RED });
                let mut x = 300;
                for j in (0..4).rev().filter(|&j| need[j] > 0) {
                    let s = format!("{} {}{}", need[j], MATS[j], if need[j] > 1 { "s" } else { "" });
                    c.text_right(x, y + 11, &s, if v.mats[j] >= need[j] { DIM } else { RED });
                    x -= text_w(&s) + 8;
                }
            }
            describe(c, 146, tu.teach[cur].0);
            c.text(12, 200, &takers(v.party, tu.teach[cur].0), CREAM);
            c.text(12, 222, "A: choose who learns it   B: done", DIM);
        }
        Page::Who(s, cur) => {
            paper(c, "Who should learn this?");
            if let Source::Tutor(t, i) = s {
                c.text_right(
                    308,
                    8,
                    &format!("$ {}", TUTORS[t].teach[i].1),
                    if v.coins >= TUTORS[t].teach[i].1 { AMBER } else { RED },
                );
            }
            describe(c, 22, s.mv());
            c.panel(8, 71, 304, 152);
            for (i, k) in v.party.iter().enumerate() {
                let y = 75 + i as i32 * 24;
                if i == cur {
                    c.select(12, y, 296, 23);
                }
                let st = can(k, s.mv());
                c.blit_fx(
                    &kin::art::finish(k.kind as usize, 22, k.gild),
                    15,
                    y,
                    false,
                    INK,
                    if matches!(st, Can::Yes | Can::Knows) { 0.0 } else { 0.45 },
                    22,
                );
                c.text(42, y + 3, k.name(), CREAM);
                draw_types(c, 42, y + 13, k.species());
                c.text(142, y + 8, &format!("Lv{}", k.level), DIM);
                c.text_right(302, y + 8, &st.text(), st.color());
            }
            let hint = match s {
                Source::Tutor(t, i)
                    if v.coins < TUTORS[t].teach[i].1 || (0..4).any(|m| v.mats[m] < TUTORS[t].teach[i].2[m]) =>
                {
                    "You can't pay for this yet   B: back"
                }
                _ => "A: teach   B: back",
            };
            c.text(12, 227, hint, DIM);
        }
        Page::Slot(s, who, cur) => {
            let Some(k) = v.party.get(who) else { return };
            let mv = &MOVES[s.mv() as usize];
            paper(c, &format!("Teach {} to {}?", mv.name, k.name()));
            describe(c, 22, s.mv());
            c.panel(8, 74, 304, 112);
            let n = slots(k);
            c.text(
                18,
                82,
                if n > 2 {
                    "It uses four moves at a time. Which should make way?"
                } else {
                    "It has room for another move."
                },
                CREAM,
            );
            for r in 0..n {
                let y = 101 + r as i32 * 16;
                if r == cur {
                    c.select(12, y - 3, 296, 16);
                }
                if r + 1 == n {
                    c.text(30, y, if n > 2 { "None of them, just learn it" } else { "Not yet, just learn it" }, CREAM);
                } else if n == 2 {
                    c.text(30, y, "Use it straight away", CREAM);
                } else {
                    let m = &MOVES[k.moves[r] as usize];
                    c.chip(18, y, m.ty.color());
                    c.text(30, y, m.name, CREAM);
                    c.text(136, y, m.ty.name(), m.ty.color());
                    c.text(182, y, &power(m), DIM);
                    c.text_right(300, y, &format!("Focus {}", m.cost), AMBER);
                }
            }
            if n > 2 && cur + 1 < n {
                c.text(12, 192, MOVES[k.moves[cur] as usize].desc, DIM);
            }
            c.text(12, 208, "It keeps everything it already knows.", CREAM);
            c.text(12, 224, "A: teach it   B: not now", DIM);
        }
    }
}
