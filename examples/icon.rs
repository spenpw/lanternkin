//! Writes the app icon as a raw PPM: icon.rs SIZE PATH
use lanternkin::kin_art;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (n, k) = (a[1].parse::<i32>().unwrap(), 1);
    let s = kin_art::render(2, 46);
    let mut v = format!("P6 {n} {n} 255\n").into_bytes();
    for y in 0..n { for x in 0..n {
        let _ = k; let (px, py) = (x * 128 / n, y * 128 / n);
        let r = (((px - 64).pow(2) + (py - 64).pow(2)) as f32).sqrt();
        let mut c = if r < 36.0 { 0xffd27a } else if r < 50.0 { 0xd98a5a } else if r < 64.0 { 0x7a4a78 } else { 0x2a2350 };
        let (sx, sy) = (px - 18, py - 18);
        if (0..92).contains(&sx) && (0..92).contains(&sy) { let p = s.px[(sy * 92 + sx) as usize]; if p != 0 { c = p & 0xffffff; } }
        v.extend_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8]);
    } }
    std::fs::write(&a[2], v).unwrap();
}
