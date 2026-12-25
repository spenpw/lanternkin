//! The small joys on screen: joys OUT_DIR. Names, rivals, gatherings, the gold leaf and flames.
use lanternkin::{battle::*, game::*, gfx::*, maps::*};
fn tap(g: &mut Game, b: u16) { g.tick(b); g.tick(b); for _ in 0..4 { g.tick(0); } }
fn taps(g: &mut Game, b: &[u16]) { for b in b { tap(g, *b); } }
fn start(m: usize, x: i32, y: i32, flags: &[usize], more: &str, f: impl Fn(&mut Game)) -> Game {
    let mut h = Game::new(9, None);
    h.party = [(5u8, 18), (10, 8), (7, 14), (17, 20), (13, 16), (19, 11)].map(|(s, l)| Kin::wild(s as _, l, &mut Rng(s as u64 * 977 + 5))).to_vec();
    h.lodge = vec![Kin::new(22, 9), Kin::new(18, 12)];
    h.flags[F_START] = true;
    for f in flags { h.flags[*f] = true; }
    f(&mut h);
    let s = h.to_save().lines().filter(|l| more.is_empty() || l.split(' ').next() != more.split(' ').next()).map(|l| if l.starts_with("pos") { format!("pos {m} {x} {y} 0") } else { l.into() }).collect::<Vec<_>>().join("\n") + "\n" + more;
    let mut g = Game::new(77, Some(&s));
    assert!(g.has_save());
    tap(&mut g, Pad::A);
    for _ in 0..200 { g.tick(0); }
    g
}
fn main() {
    let dir = std::env::args().nth(1).expect("output directory");
    std::fs::create_dir_all(&dir).unwrap();
    let out = |n: &str, g: &Game| save_ppm(&g.cv, &format!("{dir}/{n}.ppm"));
    names(&out);
}
fn names(out: &dyn Fn(&str, &Game)) {
    let wide = |g: &mut Game| { g.party[1].nick = lanternkin::names::clean("Miss Ember"); g.party[2].nick = lanternkin::names::clean("WWWWWWWWWWWWWWWWW"); g.lodge[0].nick = g.party[2].nick; };
    let mut g = start(HMOSS, 6, 4, &[F_BEACON], "", |_| ());
    g.party.pop();
    g.debug_event(Ev::Join(9, 5));
    for i in 0..200 { if g.naming_at().is_some() { break; } g.tick(if i % 2 == 0 { 0 } else { Pad::A }); }
    for _ in 0..12 { g.tick(0); }
    out("name0", &g);
    let mut g = start(HMOSS, 6, 4, &[F_BEACON], "", wide);
    taps(&mut g, &[Pad::START, Pad::A]);
    out("name1", &g);
    taps(&mut g, &[Pad::DOWN, Pad::A]);
    out("name2", &g);
    taps(&mut g, &[Pad::A]);
    out("name3", &g);
    taps(&mut g, &[Pad::UP]);
    out("name4", &g);
    taps(&mut g, &[Pad::A, Pad::DOWN]);
    out("name5", &g);
    taps(&mut g, &[Pad::B; 14]);
    taps(&mut g, &[Pad::B; 4]);
    g.debug_event(Ev::Lodge);
    taps(&mut g, &[0, Pad::RIGHT]);
    out("name6", &g);
    let mut g = start(FERN, 6, 4, &[F_BEACON], "", |g| { wide(g); g.party.swap(0, 2); });
    let foe = Kin::new(6, 4);
    g.debug_event(Ev::Fight(Foe::Wild, vec![foe]));
    for i in 0..600 { if g.arena().is_some_and(|a| a.screen().0 == 1) { break; } g.tick(if i % 2 == 0 { Pad::A } else { 0 }); }
    for _ in 0..30 { g.tick(0); }
    out("name7", &g);
}
