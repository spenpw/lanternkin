//! Draws the controls screen for each device and every save message into shots/.
use lanternkin::{battle::Kin, engine::gfx::save_ppm, game::*, world::maps::*};
#[allow(dead_code)]
#[path = "../src/platform/bindings.rs"]
mod bindings;
use bindings::{rows, Pads};

fn run(g: &mut Game, b: u16, n: usize) {
    for _ in 0..n {
        g.tick(b);
    }
}

fn tap(g: &mut Game, b: u16) {
    run(g, b, 2);
    run(g, 0, 4);
}

fn main() {
    std::fs::create_dir_all("shots").unwrap();
    let shot = |g: &Game, n: &str| save_ppm(&g.cv, &format!("shots/hs_{n}.ppm"));
    for (n, hand, pads) in [
        ("keyboard", false, Pads::None),
        ("gamepad", false, Pads::Mapped),
        ("unknown_pad", false, Pads::Raw),
        ("handheld", true, Pads::Mapped),
    ] {
        let mut g = Game::new(5, None);
        g.host.controls = rows(hand, pads);
        g.host.open = true;
        run(&mut g, 0, 5);
        shot(&g, n);
    }
    let mut g = Game::new(5, None);
    g.host.set_notice(
        "Your save could not be loaded. It may be damaged, or from a newer version. If you begin again, it is kept \
        as lanternkin-old.sav.",
    );
    run(&mut g, 0, 60);
    shot(&g, "title_damaged");
    g.flags[F_START] = true;
    g.party = vec![Kin::new(2, 9)];
    let s = g.to_save();
    let mut g = Game::new(7, Some(&s));
    g.host.controls = rows(false, Pads::None);
    run(&mut g, 0, 5);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 150);
    g.save_out = None;
    g.save_done(Err("The disk or card is read-only.".into()));
    run(&mut g, 0, 150);
    shot(&g, "failed_1");
    tap(&mut g, Pad::A);
    run(&mut g, 0, 150);
    shot(&g, "failed_2");
    tap(&mut g, Pad::A);
    run(&mut g, 0, 5);
    shot(&g, "failing");
    tap(&mut g, Pad::START);
    tap(&mut g, Pad::UP);
    tap(&mut g, Pad::UP);
    tap(&mut g, Pad::A);
    for _ in 0..4 {
        tap(&mut g, Pad::DOWN);
    }
    shot(&g, "options");
    tap(&mut g, Pad::A);
    shot(&g, "options_controls");
    tap(&mut g, Pad::B);
    tap(&mut g, Pad::B);
    tap(&mut g, Pad::UP);
    tap(&mut g, Pad::A);
    let r = g.save_out.take();
    assert!(r.is_some(), "{}", g.debug());
    g.save_done(Ok(()));
    run(&mut g, 0, 5);
    shot(&g, "saved");
    g.host.report(Err("The disk or card is read-only.".into()));
    tap(&mut g, Pad::START);
    tap(&mut g, Pad::UP);
    tap(&mut g, Pad::UP);
    tap(&mut g, Pad::A);
    tap(&mut g, Pad::UP);
    tap(&mut g, Pad::A);
    run(&mut g, 0, 60);
    shot(&g, "title_failing");
}
