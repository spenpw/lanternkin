//! Draws what the calculator edition needs, with the game's own art, into ce/gen: ce_assets [maps...]
//! Each map becomes one finished picture with its own colours, split into strips that each fit an AppVar. CONVBIN is the
//! path of CEdev's convbin, which does the squeezing.
use lanternkin::{arena, data::{self, look, KEEPERS, SPECIES}, gfx::{Sprite, PH, PW}, houses, kin_art, maps::*, tiles};
use std::collections::{BTreeSet, HashMap};
use std::fmt::Write;

/// Rows of the map picture in each strip; must match ce/src/main.rs.
const STRIP: usize = 96;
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
fn stamp(to: &mut Sprite, s: &Sprite, x: i32, y: i32) {
    for sy in 0..s.h { for sx in 0..s.w {
        let (p, tx, ty) = (s.px[(sy * s.w + sx) as usize], x + sx, y + sy);
        if p >> 24 != 0 && tx >= 0 && ty >= 0 && tx < to.w && ty < to.h { to.px[(ty * to.w + tx) as usize] = p; }
    } }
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
        if size + e.1.len() + 4 > 60000 { files.push(std::mem::take(&mut now)); size = 0; }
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
        println!("{name}{i}: {} pictures, {} bytes", f.len(), b.len());
    }
}
/// The backdrop of a battle, above the message window.
fn backdrop(b: Biome) -> (Vec<u8>, Vec<u16>) {
    let mut p = halve(&Sprite { w: PW, h: PH, px: arena::backdrop(b).into_iter().map(|p| p | 0xff000000).collect() });
    p.px.truncate(p.w * 180);
    let pal = palette(&[&p], BACK.1);
    (index(&p, &pal, BACK.0), colours(&pal))
}

/// Somebody on the spot, facing `d`. The art looks right when it looks sideways.
fn standing(l: data::Look, hero: bool, d: u8) -> Sprite {
    let mut s = tiles::person(l, hero)[(d as usize).min(2)][0].clone();
    if d == LEFT { for r in s.px.chunks_exact_mut(s.w as usize) { r.reverse(); } }
    s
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
/// How many there are, then each.
fn list(o: &mut Vec<u8>, all: &[Vec<u8>]) { o.push(u8::try_from(all.len()).unwrap()); o.extend(all.iter().flatten()); }
/// Where something is, then its other numbers.
fn spot(x: i32, y: i32, more: &[i32]) -> Vec<u8> { [x, y].iter().chain(more).map(|n| u8::try_from(*n).unwrap()).collect() }
/// Draws a map and writes down what is on it. `first` is the number of its first strip, which come after each other. Gives
/// back how many those are, and where to stand below the hearth's door. `Area::open` in ce/src/main.rs reads LKLAND.
fn area(place: usize, all: &[usize], first: usize, back: usize) -> (usize, (i32, i32)) {
    let id = all[place];
    let m = &MAPS[id];
    let mut flags = vec![false; N_FLAGS];
    (flags[F_ALWAYS], flags[F_START]) = (true, true);
    let mut pic = tiles::ground(m, &flags)[0].clone();
    // For each dot, the row of whatever stands there, plus one: it hides anyone further back.
    let mut owner = vec![0i32; pic.px.len()];
    let props = tiles::Props::new();
    let mut grid = vec![];
    let [mut talk, mut warps, mut keepers, mut shut, mut gifts, mut fires] = [const { Vec::<Vec<u8>>::new() }; 6];
    for y in 0..m.h() {
        for x in 0..m.w() {
            let (px, py) = (x * tiles::P, y * tiles::P);
            let mut put = |s: &Sprite, dx: i32, dy: i32| {
                let (x0, y0) = (px + dx * 2, py + dy * 2);
                stamp(&mut pic, s, x0, y0);
                for i in (0..s.px.len() as i32).filter(|i| s.px[*i as usize] >> 24 != 0) {
                    let (x, yy) = (x0 + i % s.w, y0 + i / s.w);
                    if x >= 0 && yy >= 0 && x < pic.w && yy < pic.h { owner[(yy * pic.w + x) as usize] = y + 1; }
                }
            };
            let mut c = m.tile_in(x, y, &flags);
            match c {
                'T' => put(&props.tree[houses::region(m.biome).trees[(tiles::hash(x, y) % 4 == 0) as usize]], -12, -30),
                'L' => put(&props.lamp[1], -6, -13),
                '^' => put(&props.crystal, -3, -6),
                _ => {}
            }
            let mut say = |s: &str| { let mut b = spot(x, y, &[]); b.extend((s.len() as u16).to_le_bytes()); b.extend(s.as_bytes()); talk.push(b); };
            let news = |list: &[(usize, &'static str)]| list.iter().filter(|l| flags[l.0]).last().map(|l| l.1);
            if c == 'h' { fires.push(spot(x, y, &[])); }
            match m.ent(x, y) {
                Some(Ent::Item(i, item, n)) => gifts.push(spot(x, y, &[*i as i32, *item as i32, *n as i32])),
                Some(Ent::Sign(s)) => { if c != 'r' { put(&props.sign, -2, -5); } say(s); c = '#'; }
                Some(Ent::Npc(l, d, list) | Ent::Pastime(_, l, d, list)) => {
                    put(&standing(*l, *l == look::HERO, *d), -4, -9);
                    if let Some(s) = news(list) { say(s); }
                    c = '#';
                }
                Some(Ent::Keeper(k, d)) => {
                    put(&standing(KEEPERS[*k].look, false, *d), -4, -9);
                    keepers.push(spot(x, y, &[*k as i32]));
                    c = '#';
                }
                // Doors and roads to places that aren't there yet stay closed.
                Some(Ent::Warp(to, mark, d)) => match (all.iter().position(|a| a == to), MAPS[*to].find(*mark)) {
                    (Some(i), Some((tx, ty))) => { let (dx, dy) = delta(*d); warps.push(spot(x, y, &[i as i32, tx + dx, ty + dy, *d as i32])); }
                    _ => { c = '#'; shut.push(spot(x, y, &[])); }
                },
                _ => {}
            }
            grid.push(u8::try_from(c).unwrap());
        }
    }
    let ground = halve(&pic);
    let pal = palette(&[&ground], LAND.1);
    let strips = ground.h.div_ceil(STRIP);
    for (i, s) in index(&ground, &pal, LAND.0).chunks(ground.w * STRIP).enumerate() { write(&format!("LKMAP{}.bin", first + i), s); }
    let covers = covers(&owner, m.w() as usize, m.h() as usize);
    println!("{}: {}x{} pixels, {strips} strips, {} bytes of cover", m.name, ground.w, ground.h, covers.len());
    let (sx, sy) = m.ents.iter().find_map(|e| matches!(e.2, Ent::Warp(LODGE, ..)).then(|| m.find(e.0)).flatten()).map_or((m.w() / 2, m.h() / 2), |(x, y)| (x, y + 1));
    let mut b = vec![m.w() as u8, m.h() as u8, first as u8, back as u8, m.lvls.0, m.lvls.1];
    list(&mut b, &m.wild.iter().map(|w| { let mut b = w.0.to_le_bytes().to_vec(); b.push(u8::try_from(w.1).unwrap()); b }).collect::<Vec<_>>());
    for l in [&talk, &warps, &keepers, &shut, &gifts, &fires] { list(&mut b, l); }
    list(&mut b, &colours(&pal).iter().map(|c| c.to_le_bytes().to_vec()).collect::<Vec<_>>());
    b.extend(grid);
    b.extend(covers);
    write(&format!("LKLAND{place}.bin"), &b);
    (strips, (sx, sy))
}

fn main() {
    let mut ids: Vec<usize> = std::env::args().skip(1).map(|s| s.parse().expect("a map number")).collect();
    if ids.is_empty() { ids = vec![WICK, FERN, LODGE, COTTAGE]; }
    std::fs::create_dir_all("ce/gen").unwrap();
    // Backdrops, one for each kind of place with battles in it: how many colours, the colours, and the dots.
    let fights = |i: usize| !MAPS[i].wild.is_empty() || MAPS[i].ents.iter().any(|e| matches!(e.2, Ent::Keeper(..)));
    let mut kinds: Vec<Biome> = vec![];
    for i in &ids { if fights(*i) && !kinds.contains(&MAPS[*i].biome) { kinds.push(MAPS[*i].biome); } }
    for (i, b) in kinds.iter().enumerate() {
        let (dots, pal) = backdrop(*b);
        let mut b = vec![pal.len() as u8];
        b.extend(pal.iter().flat_map(|c| c.to_le_bytes()));
        b.extend(dots);
        write(&format!("LKBACK{i}.bin"), &b);
    }
    let (mut strip, mut start) = (0, (0, 0));
    for (place, i) in ids.iter().enumerate() {
        let (n, at) = area(place, &ids, strip, kinds.iter().position(|k| *k == MAPS[*i].biome).unwrap_or(0));
        if place == 0 { start = at; }
        strip += n;
    }
    let mut out = format!("// Made by examples/ce_assets.rs.\n/// The places' numbers in the full game, which is what saves go by.\npub static IDS: &[u8] = &{ids:?};\n/// Below the door of the hearth in the first of them.\npub const START: (i32, i32) = {start:?};\n");
    // The player wears the same colours everywhere.
    let hero: Vec<Pic> = tiles::person(look::HERO, true).iter().flatten().map(halve).collect();
    let pal = palette(&hero.iter().collect::<Vec<_>>(), HERO.1);
    writeln!(out, "pub static HERO_COLOURS: &[u16] = &{:?};", colours(&pal)).unwrap();
    let mut b = vec![];
    for p in &hero { b.extend([p.w as u8, p.h as u8]); b.extend(index(p, &pal, HERO.0)); }
    write("LKHERO.bin", &b);
    std::fs::write("ce/gen/world.rs", out).unwrap();
    write("LKBOOK.bin", &lanternkin_core::book::bind());
    // Every kin that can be met or chosen so far, and whatever those can turn into.
    let mut cast: BTreeSet<u16> = [0, 2, 4].into();
    for i in &ids {
        cast.extend(MAPS[*i].wild.iter().map(|w| w.0));
        for e in MAPS[*i].ents { if let Ent::Keeper(k, _) = e.2 { cast.extend(KEEPERS[k].team.iter().map(|t| t.0)); } }
    }
    loop {
        let more: Vec<u16> = cast.iter().filter_map(|k| SPECIES[*k as usize].evo.map(|e| e.1)).filter(|k| !cast.contains(k)).collect();
        if more.is_empty() { break; }
        cast.extend(more);
    }
    let cast: Vec<u16> = cast.into_iter().collect();
    let made: Vec<_> = std::thread::scope(|t| {
        let jobs: Vec<_> = cast.chunks(cast.len().div_ceil(8)).map(|c| t.spawn(move || c.iter().map(|&k| {
            let big = picture(&format!("kin{k}"), &kin_art::render(k as usize, SIZE), 1, KIN);
            let small = picture(&format!("pet{k}"), &kin_art::render(k as usize, 24), PET.0, PET.1);
            ((k, big), (k, small))
        }).collect::<Vec<_>>())).collect();
        jobs.into_iter().flat_map(|j| j.join().unwrap()).collect()
    });
    let (big, small): (Vec<_>, Vec<_>) = made.into_iter().unzip();
    pack("LKKIN", &big);
    pack("LKPET", &small);
}
