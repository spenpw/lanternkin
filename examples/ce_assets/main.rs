//! Makes the calculator edition's files, with the game's own maps, words and art, in ce/gen. story.rs does the words.
//! Each map becomes one finished picture with its own colours, cut into squares that are squeezed one by one, so that the
//! calculator only ever unpacks what comes into view. Whatever is only there at times is a second layer of small pictures.
//! CONVBIN is the path of CEdev's convbin, which does the squeezing.
use lanternkin::{arena, data::{self, look, KEEPERS, SPECIES}, game::Game, gfx::{Canvas, Sprite, INK, PH, PW}, houses, kin_art, maps::*, skill_art, skills::{self, LESSONS, WATERS}, tiles, village};
use lanternkin_core::tale::{F_GAP, NEVER};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;
use std::sync::{atomic::{AtomicUsize, Ordering::Relaxed}, Mutex};
mod story;

/// A square of the map's picture has this many dots a side; must match ce/src/view.rs.
const SIDE: usize = 64;
/// Files bigger than this need more room in one piece than an old archive tends to have.
const FILE: usize = 28000;
/// Kin come in smaller files, which fit into the gaps that the others leave between the archive's 64 KB blocks. Up to ten.
const KINS: usize = 12000;
/// Who owns which of the 256 colours; must match ce/src/paint.rs. Below 4: see-through and the text colours.
const HERO: (usize, usize) = (4, 24);
const PET: (usize, usize) = (28, 24);
const LAND: (usize, usize) = (52, 204);
const BACK: (usize, usize) = (52, 76);
/// Colours in the picture of a kin, and its size.
const KIN: usize = 32;
const SIZE: i32 = 80;

struct Pic { w: usize, h: usize, px: Vec<Option<[u8; 3]>> }
/// Two real pixels a side become one; mostly see-through blocks stay see-through.
fn halve(s: &Sprite) -> Pic {
    let (w, h) = (s.w as usize / 2, s.h as usize / 2);
    let px = (0..w * h).map(|i| {
        let (x, y) = (i % w * 2, i / w * 2);
        let on: Vec<u32> = [(0, 0), (1, 0), (0, 1), (1, 1)].iter().map(|(a, b)| s.px[(y + b) * s.w as usize + x + a]).filter(|p| p >> 24 != 0).collect();
        (on.len() >= 2).then(|| [16, 8, 0].map(|sh| (on.iter().map(|p| p >> sh & 255).sum::<u32>() / on.len() as u32) as u8))
    }).collect();
    Pic { w, h, px }
}
/// Median cut over the colours the screen can show.
fn palette(pics: &[&Pic], n: usize) -> Vec<[u8; 3]> {
    let mut count: HashMap<[u8; 3], usize> = HashMap::new();
    for p in pics.iter().flat_map(|p| p.px.iter().flatten()) { *count.entry([p[0] & 0xf8, p[1] & 0xf8, p[2] & 0xf8]).or_default() += 1; }
    let mut all: Vec<_> = count.into_iter().collect();
    all.sort();
    let mut boxes = vec![all];
    let spread = |b: &Vec<([u8; 3], usize)>| (0..3).map(|c| { let v = b.iter().map(|p| p.0[c]); (v.clone().max().unwrap() - v.min().unwrap(), c) }).max().unwrap();
    while boxes.len() < n {
        let Some(i) = (0..boxes.len()).filter(|&i| boxes[i].len() > 1).max_by_key(|&i| spread(&boxes[i]).0 as usize * (boxes[i].iter().map(|p| p.1).sum::<usize>() as f64).sqrt() as usize) else { break };
        let mut b = boxes.swap_remove(i);
        let c = spread(&b).1;
        b.sort_by_key(|p| p.0[c]);
        let (half, mut seen, mut at) = (b.iter().map(|p| p.1).sum::<usize>() / 2, 0, 0);
        while at < b.len() - 1 && (at == 0 || seen < half) { seen += b[at].1; at += 1; }
        let rest = b.split_off(at);
        boxes.extend([b, rest]);
    }
    boxes.iter().map(|b| { let t: usize = b.iter().map(|p| p.1).sum(); [0, 1, 2].map(|c| (b.iter().map(|p| p.0[c] as usize * p.1).sum::<usize>() / t) as u8) }).collect()
}
/// Colour numbers for a picture, starting from `first`; 0 where it is see-through.
fn index(p: &Pic, pal: &[[u8; 3]], first: usize) -> Vec<u8> {
    let mut memo: HashMap<[u8; 3], u8> = HashMap::new();
    p.px.iter().map(|c| c.map_or(0, |c| *memo.entry(c).or_insert_with(|| {
        let far = |q: &[u8; 3]| (0..3).map(|i| { let d = q[i] as i32 - c[i] as i32; d * d * [3, 6, 1][i] }).sum::<i32>();
        (first + (0..pal.len()).min_by_key(|&i| far(&pal[i])).unwrap()) as u8
    }))).collect()
}
/// The screen takes 5 bits each of red, green and blue, with green's sixth and lowest bit on top.
fn rgb(c: &[u8; 3]) -> u16 { (c[1] as u16 >> 2 & 1) << 15 | (c[0] as u16 >> 3) << 10 | (c[1] as u16 >> 3) << 5 | c[2] as u16 >> 3 }
fn colours(pal: &[[u8; 3]]) -> Vec<u16> { pal.iter().map(rgb).collect() }
fn write(name: &str, b: &[u8]) { std::fs::write(format!("ce/gen/{name}"), b).unwrap(); }
fn squeeze(name: &str, b: &[u8]) -> Vec<u8> {
    let (raw, out) = (format!("ce/gen/{name}.raw"), format!("ce/gen/{name}.zx0"));
    std::fs::write(&raw, b).unwrap();
    let tool = std::env::var("CONVBIN").expect("CONVBIN is the path of convbin");
    let done = std::process::Command::new(tool).args(["-l", "1", "-j", "bin", "-k", "bin", "-c", "zx0", "-i", &raw, "-o", &out]).status().unwrap();
    assert!(done.success(), "convbin failed on {name}");
    std::fs::read(out).unwrap()
}
/// A picture on its own: how many colours, width, height, the colours, and the squeezed dots, numbered from `first`.
fn picture(name: &str, s: &Sprite, first: usize, n: usize) -> Vec<u8> {
    let p = halve(s);
    let pal = palette(&[&p], n);
    let mut b = vec![pal.len() as u8, p.w as u8, p.h as u8];
    for c in &pal { b.extend(rgb(c).to_le_bytes()); }
    b.extend(squeeze(name, &index(&p, &pal, first)));
    b
}
/// Files of pictures: how many, then a species and a place for each, then the pictures.
fn pack(name: &str, all: &[(u16, Vec<u8>)]) {
    let (mut files, mut now, mut size) = (vec![], vec![], 0);
    for e in all {
        if size + e.1.len() + 4 > if name == "LKKIN" { KINS } else { FILE } { files.push(std::mem::take(&mut now)); size = 0; }
        size += e.1.len() + 4;
        now.push(e);
    }
    files.push(now);
    for (i, f) in files.iter().enumerate() {
        let mut b = (f.len() as u16).to_le_bytes().to_vec();
        let mut at = 2 + f.len() * 4;
        for e in f { b.extend(e.0.to_le_bytes()); b.extend((at as u16).to_le_bytes()); at += e.1.len(); }
        for e in f { b.extend(&e.1); }
        write(&format!("{name}{i}.bin"), &b);
        }
}
/// The backdrop of a battle, above the message window.
fn backdrop(b: Biome) -> (Vec<u8>, Vec<u16>) {
    let mut p = halve(&Sprite { w: PW, h: PH, px: arena::backdrop(b).into_iter().map(|p| p | 0xff000000).collect() });
    p.px.truncate(p.w * 180);
    let pal = palette(&[&p], BACK.1);
    (index(&p, &pal, BACK.0), colours(&pal))
}

/// Which dots hide someone behind them. For each tile, where its two masks are, or 0 for none. A mask has 16 rows of 16
/// bits, leftmost on top: the first for someone standing on this tile, the second for the head of someone one row down.
fn covers(owner: &[i32], w: usize, h: usize) -> Vec<u8> {
    let (mut places, mut masks) = (vec![], Vec::<Vec<u8>>::new());
    for t in 0..w * h {
        let mut mask = vec![];
        for below in 0..2 {
            for y in 0..16 {
                let mut bits = 0u16;
                for x in 0..16 {
                    let at = (t / w * 16 + y) * 2 * (w * 32) + (t % w * 16 + x) * 2;
                    if owner[at] > (t / w + below) as i32 + 1 { bits |= 0x8000 >> x; }
                }
                mask.extend(bits.to_be_bytes());
            }
        }
        if mask.iter().all(|b| *b == 0) { places.push(0); continue; }
        let i = masks.iter().position(|m| *m == mask).unwrap_or_else(|| { masks.push(mask); masks.len() - 1 });
        places.push((w * h * 2 + i * 64) as u16);
    }
    places.iter().flat_map(|p| p.to_le_bytes()).chain(masks.into_iter().flatten()).collect()
}
/// A map on its way to becoming a picture. Everything is drawn at the full game's size, two dots for each of the calculator's.
struct Page { pic: Sprite, /** For each dot, the row of whatever stands there, plus one: it hides anyone further back. */ owner: Vec<i32>, cv: Canvas }
impl Page {
    /// Lets `f` draw around a tile, as the game does: (0, 0) is the tile's corner. What it draws belongs to that row if it is `tall`.
    fn at(&mut self, tx: i32, ty: i32, tall: bool, f: impl FnOnce(&mut Canvas)) {
        let (x0, y0) = (tx * tiles::P - PW / 2, ty * tiles::P - PH / 2);
        let cell = |x: i32, y: i32, w: i32, h: i32| if x + x0 >= 0 && y + y0 >= 0 && x + x0 < w && y + y0 < h { Some(((y + y0) * w + x + x0) as usize) } else { None };
        let (w, h) = (self.pic.w, self.pic.h);
        self.cv.org = (0, 0);
        // Nothing reaches further than this from its tile.
        let near = || (PH / 2 - 130..PH / 2 + 130).flat_map(|y| (PW / 2 - 100..PW / 2 + 160).map(move |x| (x, y)));
        for (x, y) in near() { if let Some(i) = cell(x, y, w, h) { self.cv.px[(y * PW + x) as usize] = self.pic.px[i] & 0xffffff; } }
        self.cv.org = (PW / 2, PH / 2);
        f(&mut self.cv);
        for (x, y) in near() { if let Some(i) = cell(x, y, w, h) {
            let c = self.cv.px[(y * PW + x) as usize] & 0xffffff;
            if c != self.pic.px[i] & 0xffffff { self.pic.px[i] = c | 0xff000000; if tall { self.owner[i] = ty + 1; } }
        } }
    }
}
type Cond = (u8, u8);
/// Draws a map with nothing on it that comes or goes, except what is there under `now`.
fn paint(id: usize, now: Option<Cond>, props: &tiles::Props) -> Page {
    let m = &MAPS[id];
    let mut flags = vec![false; N_FLAGS];
    for f in [F_ALWAYS, F_START, F_GAP as usize] { flags[f] = true; }
    if let Some((on, off)) = now { if on != NEVER { flags[on as usize] = true; } if off == F_GAP { flags[off as usize] = false; } }
    let pic = tiles::ground(m, &flags)[0].clone();
    let mut p = Page { owner: vec![0; pic.px.len()], pic, cv: Canvas::new() };
    let cast = story::cast(id);
    let seen = |on: u8, off: u8| (on, off) == (NEVER, NEVER) || now == Some((on, off));
    let person = |c: &mut Canvas, l: data::Look, d: u8| { c.ellipse(8, 13, 6, 2, INK, 0.28); c.blit(&tiles::person(l, l == look::HERO)[(d as usize).min(2)][0], -4, -9, d == LEFT); };
    for y in 0..m.h() { for x in 0..m.w() {
        match m.tile_in(x, y, &flags) {
            'T' => p.at(x, y, true, |c| { c.ellipse(8, 14, 11, 4, INK, 0.25); c.blit(&props.tree[houses::region(m.biome).trees[(tiles::hash(x, y) % 4 == 0) as usize]], -12, -30, false); }),
            'L' => { let on = id == WICK || flags[m.lit_by]; p.at(x, y, true, |c| { c.blit(&props.lamp[on as usize], -6, -13, false); if on { c.ellipse(8, -5, 11, 11, 0xffe08a, 0.22); } }) }
            '^' => p.at(x, y, true, |c| c.blit(&props.crystal, -3, -6, false)),
            _ => {}
        }
        for t in cast.iter().filter(|t| (t.x, t.y) == (x, y) && seen(t.on, t.off)) {
            match *t.ent {
                Ent::Npc(l, d, _) | Ent::Pastime(_, l, d, _) | Ent::Later(_, l, d, _) => p.at(x, y, true, |c| person(c, l, d)),
                Ent::Host(l) | Ent::Shop(l) => p.at(x, y, true, |c| person(c, l, DOWN)),
                Ent::Keeper(k, d) => p.at(x, y, true, |c| person(c, KEEPERS[k].look, d)),
                Ent::Stall(i, l, _) => if m.raw(x - 1, y) != m.raw(x, y) { p.at(x, y, true, |c| village::stall(c, &tiles::person(l, false)[1][0], i, 0)) },
                Ent::Item(..) | Ent::Nook(_, skills::Thing::Find(_)) => p.at(x, y, true, |c| { c.ellipse(8, 13, 6, 2, INK, 0.25); c.blit(&props.item, 0, 0, false); }),
                Ent::Nook(_, k) => p.at(x, y, true, |c| skill_art::snag(c, k, m.biome, 60 + (tiles::hash(x, y) as i32 & 63))),
                Ent::Sign(_) => if m.tile(x, y) != 'r' { p.at(x, y, true, |c| c.blit(&props.sign, -2, -5, false)) },
                Ent::Beacon(n) => { let on = flags[F_BEACON + n]; p.at(x, y, true, |c| { c.blit(&props.beacon[on as usize], -12, -25, false); if on { c.ellipse(8, -10, 30, 28, 0xffc860, 0.18); } }) }
                Ent::Starter(sp) => p.at(x, y, true, |c| { c.ellipse(8, 13, 7, 2, INK, 0.28); c.blit(&kin_art::finish(sp as usize, 24, false), -4, -8, false); }),
                Ent::Fog(_) => p.at(x, y, true, |c| for i in 0..5 {
                    let a = i as f32 * 1.7 + (x * 16) as f32 * 0.1;
                    c.ellipse(8 + (a.cos() * 5.0) as i32, 10 + (a.sin() * 4.0) as i32 - i * 5, 12, 8, [0x8f97ba, 0xb4bad4, 0xd4d8ea, 0xa2a9c8, 0xc4c9de][i as usize], 0.8);
                }),
                Ent::Boss => if m.raw(x - 1, y) != '3' && m.raw(x, y + 1) == '3' { p.at(x, y, true, |c| { c.ellipse(16, 47, 30, 6, INK, 0.5); c.blit(&kin_art::sprite(24, 60), -14, -10, false); }) },
                Ent::If(_, _, Ent::Thing(_)) => if m.raw(x, y) == 'Y' { let g = Game::new(1, None); p.at(x, y, false, |c| skill_art::stumps(&g, c, (x, y), 0)) },
                Ent::Thing(_) => { let g = Game::new(1, None); p.at(x, y, true, |c| skill_art::winch(&g, c, (x, y), 60)) }
                _ => {}
            }
        }
    } }
    for &(at, x, y, n, f) in village::BUNTING { if at == id && now == Some((f as u8, NEVER)) { p.at(x, y, true, |c| village::bunting(c, n, 0)); } }
    p
}
/// Squares shared by every place, and the files they go in.
#[derive(Default)]
struct Store { files: Vec<Vec<u8>>, had: HashMap<Vec<u8>, (u8, u16)> }
impl Store {
    fn put(&mut self, raw: Vec<u8>, packed: &[u8]) -> (u8, u16) {
        if let Some(p) = self.had.get(&raw) { return *p; }
        if self.files.last().is_none_or(|f| f.len() + packed.len() > FILE) { self.files.push(vec![]); }
        let n = self.files.len() - 1;
        let at = (n as u8, self.files[n].len() as u16);
        self.files[n].extend(packed);
        self.had.insert(raw, at);
        at
    }
}
struct Drawn { front: Vec<u8>, colours: Vec<u16>, overlays: Vec<Vec<u8>>, squares: Vec<(Vec<u8>, Vec<u8>)>, tops: Vec<u8>, blobs: Vec<u8>, note: String }
/// Draws a place and squeezes it. `Place::read` in core/src/tale.rs says how it is written down.
fn area(id: usize, back: usize) -> Drawn {
    let m = &MAPS[id];
    let props = tiles::Props::new();
    let base = paint(id, None, &props);
    let ground = halve(&base.pic);
    let (w, h) = (ground.w, ground.h);
    // Every layer: when it is there, and its picture, see-through wherever it changes nothing.
    let mut conds: BTreeSet<Cond> = story::cast(id).iter().map(|t| (t.on, t.off)).collect();
    if m.lit_by != F_ALWAYS { conds.insert((m.lit_by as u8, NEVER)); }
    conds.extend(village::BUNTING.iter().filter(|b| b.0 == id).map(|b| (b.4 as u8, NEVER)));
    conds.extend(m.ents.iter().filter_map(|e| if let Ent::Beacon(n) = e.2 { Some(((F_BEACON + n) as u8, NEVER)) } else { None }));
    conds.remove(&(NEVER, NEVER));
    let layers: Vec<(Cond, Pic)> = conds.into_iter().map(|c| {
        let mut p = halve(&paint(id, Some(c), &props).pic);
        for (a, b) in p.px.iter_mut().zip(&ground.px) { if a == b { *a = None; } }
        (c, p)
    }).filter(|l| l.1.px.iter().any(|p| p.is_some())).collect();
    let pal = palette(&std::iter::once(&ground).chain(layers.iter().map(|l| &l.1)).collect::<Vec<_>>(), LAND.1);
    let dots = index(&ground, &pal, LAND.0);
    let cut = |d: &[u8], x: usize, y: usize, cw: usize, ch: usize| (y..y + ch).flat_map(|r| (x..x + cw).map(move |c| (r, c))).map(|(r, c)| if r < h && c < w { d[r * w + c] } else { 0 }).collect::<Vec<u8>>();
    let mut squares = vec![];
    let (mut overlays, mut blobs) = (vec![], vec![]);
    for sy in 0..h.div_ceil(SIDE) { for sx in 0..w.div_ceil(SIDE) {
        let raw = cut(&dots, sx * SIDE, sy * SIDE, SIDE, SIDE);
        let z = squeeze(&format!("sq{id}"), &raw);
        squares.push((raw, z));
    } }
    let mut worst = 0;
    for ((on, off), p) in &layers {
        let d = index(p, &pal, LAND.0);
        for sy in 0..h.div_ceil(SIDE) { for sx in 0..w.div_ceil(SIDE) {
            let on_it: Vec<(usize, usize)> = (sy * SIDE..h.min((sy + 1) * SIDE)).flat_map(|y| (sx * SIDE..w.min((sx + 1) * SIDE)).map(move |x| (x, y))).filter(|(x, y)| d[y * w + x] > 0).collect();
            if on_it.is_empty() { continue; }
            let (x0, x1) = (on_it.iter().map(|p| p.0).min().unwrap(), on_it.iter().map(|p| p.0).max().unwrap() + 1);
            let (y0, y1) = (on_it.iter().map(|p| p.1).min().unwrap(), on_it.iter().map(|p| p.1).max().unwrap() + 1);
            let mut o = vec![*on, *off];
            for n in [x0, y0, x1 - x0, y1 - y0, blobs.len()] { o.extend(u16::try_from(n).unwrap().to_le_bytes()); }
            worst = worst.max((x1 - x0) * (y1 - y0));
            overlays.push(o);
            // The tool gives up on a few dots with no pattern to them; some nothing at the end makes one.
            let mut raw = cut(&d, x0, y0, x1 - x0, y1 - y0);
            raw.resize((raw.len() + 200).min(SIDE * SIDE), 0);
            blobs.extend(squeeze(&format!("ov{id}"), &raw));
        } }
    }
    let tops = covers(&base.owner, m.w() as usize, m.h() as usize);
    let note = format!("{:22} {w}x{h}, {} squares, {} bytes; {} layers in {} pieces, {} bytes; {} of cover", m.name, squares.len(), squares.iter().map(|s| s.1.len()).sum::<usize>(), layers.len(), overlays.len(), blobs.len(), tops.len());
    let _ = std::fs::create_dir_all("shots").and_then(|_| if std::env::var("LK_LOOK").is_ok() {
        // For a look on this computer: the place as it is at the start, and with every layer on.
        for (n, all) in [("a", false), ("b", true)] {
            let mut px = ground.px.clone();
            if all { for (_, p) in &layers { for (a, b) in px.iter_mut().zip(&p.px) { if b.is_some() { *a = *b; } } } }
            let mut b = format!("P6 {w} {h} 255\n").into_bytes();
            for c in &px { b.extend(c.unwrap_or_default()); }
            std::fs::write(format!("shots/ce{id}{n}.ppm"), b)?;
        }
        Ok(())
    } else { Ok(()) });
    Drawn { front: story::front(id, back), colours: colours(&pal), overlays, squares, tops, blobs, note }
}
fn file(d: &Drawn, store: &mut Store) -> Vec<u8> {
    let mut b = d.front.clone();
    b.push(d.colours.len() as u8);
    for c in &d.colours { b.extend(c.to_le_bytes()); }
    b.push(u8::try_from(d.overlays.len()).unwrap());
    b.extend(d.overlays.iter().flatten());
    let sq: Vec<u8> = d.squares.iter().flat_map(|(raw, z)| { let (f, at) = store.put(raw.clone(), z); let a = at.to_le_bytes(); [f, a[0], a[1]] }).collect();
    b.extend((sq.len() as u16).to_le_bytes());
    b.extend(sq);
    b.extend((d.tops.len() as u16).to_le_bytes());
    b.extend(&d.tops);
    b.extend(&d.blobs);
    assert!(b.len() < 60000);
    b
}
/// Runs `f` on each, on as many threads as there are processors.
fn each<T: Send, A: Sync>(all: &[A], f: impl Fn(&A) -> T + Sync) -> Vec<T> {
    let (next, done) = (AtomicUsize::new(0), Mutex::new(BTreeMap::new()));
    std::thread::scope(|s| for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
        s.spawn(|| loop { let i = next.fetch_add(1, Relaxed); let Some(a) = all.get(i) else { return }; let t = f(a); done.lock().unwrap().insert(i, t); });
    });
    done.into_inner().unwrap().into_values().collect()
}

fn main() {
    std::fs::create_dir_all("ce/gen").unwrap();
    let ids: Vec<usize> = story::LITE.collect();
    // Backdrops, one for each kind of place with battles in it: how many colours, the colours, and the squeezed dots.
    let fights = |i: usize| !MAPS[i].wild.is_empty() || MAPS[i].ents.iter().any(|e| matches!(e.2, Ent::Keeper(..) | Ent::Boss));
    let mut kinds: Vec<Biome> = vec![];
    for i in &ids { if fights(*i) && !kinds.contains(&MAPS[*i].biome) { kinds.push(MAPS[*i].biome); } }
    for (i, b) in kinds.iter().enumerate() {
        let (dots, pal) = backdrop(*b);
        let mut b = vec![pal.len() as u8];
        b.extend(pal.iter().flat_map(|c| c.to_le_bytes()));
        b.extend(squeeze(&format!("back{i}"), &dots));
        println!("backdrop {i}: {} bytes", b.len());
        write(&format!("LKBACK{i}.bin"), &b);
    }
    let mut store = Store::default();
    for (d, id) in each(&ids, |i| area(*i, kinds.iter().position(|k| *k == MAPS[*i].biome).unwrap_or(0))).iter().zip(&ids) {
        let b = file(d, &mut store);
        println!("{}; file {}", d.note, b.len());
        write(&format!("LKLAND{id}.bin"), &b);
    }
    for (i, f) in store.files.iter().enumerate() { write(&format!("LKMAP{i}.bin"), f); }
    println!("{} files of squares, {} bytes", store.files.len(), store.files.iter().map(|f| f.len()).sum::<usize>());
    write("LKTALE.bin", &story::tale());
    // The player wears the same colours everywhere.
    let hero: Vec<Pic> = tiles::person(look::HERO, true).iter().flatten().map(halve).collect();
    let pal = palette(&hero.iter().collect::<Vec<_>>(), HERO.1);
    let mut out = String::from("// Made by examples/ce_assets.\n");
    writeln!(out, "pub static HERO_COLOURS: &[u16] = &{:?};", colours(&pal)).unwrap();
    let mut b = vec![];
    for p in &hero { b.extend([p.w as u8, p.h as u8]); b.extend(index(p, &pal, HERO.0)); }
    write("LKHERO.bin", &b);
    std::fs::write("ce/gen/world.rs", out).unwrap();
    write("LKBOOK.bin", &lanternkin_core::book::bind());
    // Every kin that can be met or given, and whatever those can turn into.
    let mut cast: BTreeSet<u16> = [0, 2, 4, 24, 25].into();
    cast.extend(LESSONS.iter().filter_map(|l| l.spare.map(|s| s.0)));
    for i in &ids {
        cast.extend(MAPS[*i].wild.iter().map(|w| w.0));
        cast.extend(WATERS.iter().filter(|w| w.0 == *i).flat_map(|w| w.1).map(|k| k.0 as u16));
        for e in MAPS[*i].ents { if let Ent::Keeper(k, _) = e.2 { cast.extend(KEEPERS[k].team.iter().map(|t| t.0)); } }
    }
    // Heartstones that nobody sells or hides change nobody.
    let stones: Vec<usize> = vec![data::FERNHEART, data::COALHEART, data::RILLHEART, data::GALEHEART, data::CRAGHEART, data::BOLTHEART, data::NIGHTHEART];
    loop {
        let more: Vec<u16> = cast.iter().flat_map(|k| { let s = &SPECIES[*k as usize]; s.evo.iter().map(|e| e.1).chain(s.alt.iter().filter(|a| stones.contains(&a.0)).map(|a| a.1)).collect::<Vec<_>>() }).filter(|k| !cast.contains(k)).collect();
        if more.is_empty() { break; }
        cast.extend(more);
    }
    let cast: Vec<u16> = cast.into_iter().collect();
    let made = each(&cast, |&k| ((k, picture(&format!("kin{k}"), &kin_art::render(k as usize, SIZE), 1, KIN)), (k, picture(&format!("pet{k}"), &kin_art::render(k as usize, 24), PET.0, PET.1))));
    let (big, small): (Vec<_>, Vec<_>) = made.into_iter().unzip();
    println!("{} kin, {} bytes", cast.len(), big.iter().chain(&small).map(|p| p.1.len()).sum::<usize>());
    pack("LKKIN", &big);
    pack("LKPET", &small);
}
