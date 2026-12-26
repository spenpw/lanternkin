//! Exports creature art and journal text for the website: site_assets OUT_DIR
use lanternkin::{data::*, engine::gfx::RES, kin};

fn main() {
    let out = std::env::args().nth(1).expect("output directory");
    // A spread of early friends and late finds. The rarest are left as surprises.
    const SHOW: [usize; 48] = [
        0, 2, 4, 10, 12, 14, 18, 8, 50, 53, 59, 62, 65, 68, 71, 74, 77, 80, 86, 98, 107, 110, 112, 114, 28, 34, 127,
        131, 139, 146, 160, 167, 172, 176, 181, 188, 199, 203, 208, 210, 217, 220, 228, 239, 17, 58, 94, 100,
    ];
    let (n, cols, count) = (128i32, 8i32, 48i32);
    let (w, h) = (n * cols, n * (count / cols));
    let mut px = vec![0u8; (w * h * 4) as usize];
    let mut js = String::from("const KIN=[");
    for i in 0..count {
        let s = kin::art::render(SHOW[i as usize], n / RES);
        for y in 0..n {
            for x in 0..n {
                let p = s.px[(y * n + x) as usize];
                let at = (((i / cols * n + y) * w + i % cols * n + x) * 4) as usize;
                px[at..at + 4].copy_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, p as u8, (p >> 24) as u8]);
            }
        }
        let k = &SPECIES[SHOW[i as usize]];
        js += &format!(
            "[{:?},{:?},\"#{:06x}\",{:?}],",
            k.name,
            k.ty2.map_or(k.ty.name().to_string(), |t| format!("{} / {}", k.ty.name(), t.name())),
            k.ty.color(),
            k.note
        );
    }
    js += "];\nconst FONT={";
    for l in include_str!("../src/engine/gfx/font.txt").lines().filter(|l| l.len() > 4) {
        js += &format!("{:?}:{:?},", &l[..1], l[2..].trim());
    }
    js += "};\n";
    use lanternkin::world::maps::*;
    // Only what a player can find: not the two legends or the maps still waiting for their part of the story.
    let (mut open, mut q) = (vec![WICK], vec![WICK]);
    while let Some(m) = q.pop() {
        for e in MAPS[m].all() {
            if let Entity::Warp(to, ..) = e {
                if !open.contains(to) {
                    open.push(*to);
                    q.push(*to);
                }
            }
        }
    }
    println!(
        "{} {} {} {} {}",
        N_COMMON,
        MOVES.len(),
        KEEPERS.len() + lanternkin::story::duels().count(),
        open.len(),
        QUESTS.len()
    );
    std::fs::write(format!("{out}/data.js"), js).unwrap();
    std::fs::write(format!("{out}/kin.rgba"), px).unwrap();
}
