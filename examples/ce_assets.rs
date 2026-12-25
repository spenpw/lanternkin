//! Draws what the calculator edition needs, with the game's own art, into ce/gen: ce_assets [map]
//! The map becomes one finished picture with a shared palette, split into strips that each fit an AppVar.
use lanternkin::{data::look, gfx::Sprite, houses, kin_art, maps::*, tiles};
use std::collections::HashMap;
use std::fmt::Write;

/// Rows of the map picture in each strip; must match ce/src/main.rs.
const STRIP: usize = 96;
/// Colours below this are the calculator's own: 0 is see-through, then text colours.
const FIRST: usize = 4;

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
fn index(p: &Pic, pal: &[[u8; 3]], memo: &mut HashMap<[u8; 3], u8>) -> Vec<u8> {
    p.px.iter().map(|c| c.map_or(0, |c| *memo.entry(c).or_insert_with(|| {
        let far = |q: &[u8; 3]| (0..3).map(|i| { let d = q[i] as i32 - c[i] as i32; d * d * [3, 6, 1][i] }).sum::<i32>();
        (FIRST + (0..pal.len()).min_by_key(|&i| far(&pal[i])).unwrap()) as u8
    }))).collect()
}
/// The calculator's font has plain ASCII, eight pixels a letter.
fn pages(s: &str) -> Vec<Vec<String>> {
    let s: String = s.chars().map(|c| if c == '\n' || (' '..='~').contains(&c) { c } else { '?' }).collect();
    let mut lines = vec![];
    for para in s.split('\n') {
        let mut l = String::new();
        for w in para.split(' ') {
            if !l.is_empty() && l.len() + 1 + w.len() > 36 { lines.push(std::mem::take(&mut l)); }
            if !l.is_empty() { l.push(' '); }
            l += w;
        }
        lines.push(l);
    }
    lines.chunks(3).map(|c| c.to_vec()).collect()
}

fn main() {
    let id = std::env::args().nth(1).map_or(WICK, |s| s.parse().expect("a map number"));
    let m = &MAPS[id];
    let mut flags = vec![false; N_FLAGS];
    (flags[F_ALWAYS], flags[F_START]) = (true, true);
    let mut pic = tiles::ground(m, &flags)[0].clone();
    let props = tiles::Props::new();
    let (mut grid, mut talk) = (String::new(), String::new());
    for y in 0..m.h() {
        for x in 0..m.w() {
            let (px, py) = (x * tiles::P, y * tiles::P);
            let mut put = |s: &Sprite, dx: i32, dy: i32| stamp(&mut pic, s, px + dx * 2, py + dy * 2);
            let mut c = m.tile_in(x, y, &flags);
            match c {
                'T' => put(&props.tree[houses::region(m.biome).trees[(tiles::hash(x, y) % 4 == 0) as usize]], -12, -30),
                'L' => put(&props.lamp[1], -6, -13),
                '^' => put(&props.crystal, -3, -6),
                _ => {}
            }
            let mut say = |s: &str| writeln!(talk, "    ({x}, {y}, &{:?}),", pages(s).iter().map(|p| p.join("\n")).collect::<Vec<_>>()).unwrap();
            let news = |list: &[(usize, &'static str)]| list.iter().filter(|l| flags[l.0]).last().map(|l| l.1);
            match m.ent(x, y) {
                Some(Ent::Sign(s)) => { if c != 'r' { put(&props.sign, -2, -5); } say(s); c = '#'; }
                Some(Ent::Npc(l, d, list) | Ent::Pastime(_, l, d, list)) => {
                    put(&tiles::person(*l, *l == look::HERO)[(*d as usize).min(2)][0], -4, -9);
                    if let Some(s) = news(list) { say(s); }
                    c = '#';
                }
                // The rest of the world isn't there yet, so its doors and roads stay closed.
                Some(Ent::Warp(..)) => c = '#',
                _ => {}
            }
            grid.push(c);
        }
    }
    let ground = halve(&pic);
    let hero: Vec<Pic> = tiles::person(look::HERO, true).iter().flatten().map(halve).collect();
    let kin = halve(&kin_art::render(0, 24));
    let all: Vec<&Pic> = [&ground, &kin].into_iter().chain(&hero).collect();
    let pal = palette(&all, 256 - FIRST);
    let mut memo = HashMap::new();
    std::fs::create_dir_all("ce/gen").unwrap();
    let write = |name: &str, b: &[u8]| std::fs::write(format!("ce/gen/{name}"), b).unwrap();
    for (i, s) in index(&ground, &pal, &mut memo).chunks(ground.w * STRIP).enumerate() { write(&format!("LKMAP{i}.bin"), s); }
    // The screen takes 5 bits each of red, green and blue, with green's sixth and lowest bit on top.
    let rgb = |c: [u8; 3]| (c[1] as u16 >> 2 & 1) << 15 | (c[0] as u16 >> 3) << 10 | (c[1] as u16 >> 3) << 5 | c[2] as u16 >> 3;
    let colours: Vec<u16> = [[255, 0, 255], [26, 20, 48], [253, 243, 216], [255, 193, 77]].into_iter().chain(pal.iter().copied()).map(rgb).collect();
    let mut sprite = |p: &Pic| { let mut b = vec![p.w as u8, p.h as u8]; b.extend(index(p, &pal, &mut memo)); b };
    for (i, p) in hero.iter().enumerate() { write(&format!("hero{i}.bin"), &sprite(p)); }
    write("kin.bin", &sprite(&kin));
    let (sx, sy) = m.ents.iter().find_map(|e| matches!(e.2, Ent::Warp(LODGE, ..)).then(|| m.find(e.0)).flatten()).map_or((m.w() / 2, m.h() / 2), |(x, y)| (x, y + 1));
    let out = format!("// Made by examples/ce_assets.rs.\npub const W: i32 = {};\npub const H: i32 = {};\npub const START: (i32, i32) = ({sx}, {sy});\npub static GRID: &[u8] = &{:?};\npub static PALETTE: [u16; {}] = {:?};\npub static TALK: &[(i32, i32, &[&str])] = &[\n{talk}];\n",
        m.w(), m.h(), grid.as_bytes(), colours.len(), colours);
    std::fs::write("ce/gen/map.rs", out).unwrap();
    std::fs::write("ce/gen/LKBOOK.bin", lanternkin_core::book::bind()).unwrap();
    println!("{}: {}x{} pixels, {} colours, {} strips", m.name, ground.w, ground.h, colours.len(), ground.h.div_ceil(STRIP));
}
