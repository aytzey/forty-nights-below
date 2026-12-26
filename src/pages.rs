//! The first page, the menus, and what every page needs.
use crate::{game::*, kit::*, paint::*};

/// A figure that only breathes.
pub fn figure(sheet: String, x: f32, y: f32, h: f32, face: f32, t: f32) -> Puppet {
    let k = x * 0.013;
    Puppet { sheet, x, y, h, face, sway: (t * 1.5 + k).sin() * 0.025, breath: (t * 2.1 + k).sin() * 0.02, t: if t > 0. { t + k } else { 0. }, ..default() }
}
/// The soft dark under somebody's feet, as on the board.
pub fn ground_shadow(p: &mut Canvas, x: f32, y: f32, w: f32, a: f32) {
    p.pic("gen/glow", x, y - 1., w * 1.75, w * 0.48, 0x030608, 0.85 * a);
}
pub fn title(p: &mut Canvas, g: &Game) {
    p.backdrop("art/below", 0., WHITE);
    let bell = 1. + 0.12 * (g.now * 1.7).sin();
    let light = Light { room: Vec3::splat(0.98), sun: 0.05, shine: 0.22, grade: 0.2, beam: vec3(0.9, 1.5, 1.1), sky: -999., lamps: vec![(vec2(995., 620.), 300. * bell, 0.35 * bell, 0xffc25a)] };
    p.light(&light);
    p.mist(&light, 0.02);
    p.glyph(Icon::ShadeLeft, 420., 450., 860., 920., 0x050d14, 0.75);
    for i in 0..16 {
        let a = i as f32 * 0.618;
        let k = (g.now * (0.02 + 0.01 * (i % 3) as f32) + a).fract();
        p.glow(700. + (i as f32 * 61.) % 880. + (g.now * 0.6 + a * 7.).sin() * 30., 900. - k * 860., 14. + (i % 4) as f32 * 5., 0xffc25a, 0.75 * (k * 3.14).sin());
    }
    p.title_left(112., 214., 82., BONE, "Forty Nights");
    p.title_left(112., 306., 82., BONE, "Below");
    p.whisper_left(116., 380., 31., GOLD, 1., "The wood learns how you hunt.");
    let run = g.run();
    let mut y = 484.;
    if let Some(r) = run {
        p.button(292., y, 360., 84., "Continue", Cmd::Resume, true);
        p.left(494., y, 19., BONE, format!("Expedition {}", r.trip));
        y += 98.;
    }
    p.button(292., y, 360., if run.is_some() { 70. } else { 84. }, "New wood", Cmd::New, run.is_none());
    p.button(292., y + 92., 360., 70., "How to play", Cmd::Open(Menu::Help), false);
    p.button(292., y + 176., 360., 70., "Quit", Cmd::Quit, false);
    p.small(1552., 42., if g.save.sound { Icon::Sound } else { Icon::Mute }, Cmd::Sound, if g.save.sound { "Sound on" } else { "Sound off" });
}
pub fn menu(p: &mut Canvas, g: &Game, m: Menu) {
    p.cover(0.72);
    let toggle = |on| if on { "on" } else { "off" };
    match m {
        Menu::Pause => {
            p.card(800., 450., 470., 700., true);
            p.title(800., 170., 42., BONE, "Paused");
            p.button(800., 252., 330., 72., "Go on", Cmd::Close, true);
            p.button(800., 336., 330., 62., "How to play", Cmd::Open(Menu::Help), false);
            p.button(800., 408., 330., 62., &format!("Sound {}", toggle(g.save.sound)), Cmd::Sound, false);
            p.button(800., 480., 330., 62., &format!("Music {}", toggle(g.save.music)), Cmd::Music, false);
            p.button(800., 552., 330., 62., &format!("Screen shake {}", toggle(!g.save.still)), Cmd::Shake, false);
            p.button(800., 624., 330., 62., &format!("Full screen {}", toggle(g.save.full)), Cmd::Full, false);
            p.button(800., 708., 330., 62., "Save and leave", Cmd::Home, false);
            p.center(800., 753., 15., GRAY, "Music by Scott Buckley");
            p.center(800., 771., 15., GRAY, "CC BY 4.0, scottbuckley.com.au");
        }
        Menu::Bury => {
            p.card(800., 440., 560., 360., true);
            p.title(800., 336., 36., BONE, "A new wood?");
            p.prose(800., 394., 20., MILK, 40, 0, "Your people and everything that lives in this wood will be gone.");
            p.button(670., 510., 230., 68., "Keep it", Cmd::Close, true);
            p.button(930., 510., 230., 68., "New wood", Cmd::New, false);
        }
        Menu::Help => {
            p.card(800., 450., 1080., 560., true);
            p.title(800., 230., 44., BONE, "How to play");
            for (i, t) in [
                "Click a beast. Whoever's turn it is walks there and uses the skill you have chosen.",
                "The sign over a beast says whom it goes for and how much it can hurt.",
                "At half its HP a beast runs, or something grows on it.",
                "Whatever gets away comes back older, with an answer to what hurt it.",
                "Dead beasts leave parts. Sew them onto your people.",
            ].into_iter().enumerate() { p.left(330., 300. + 52. * i as f32, 23., MILK, t) }
            p.button(800., 640., 260., 66., "Good", Cmd::Close, true);
        }
    }
}
/// A dark page over a painting, for lists and choices.
pub fn desk(p: &mut Canvas, field: &str, head: &str, line: &str) {
    p.backdrop(field, 40., 0x8a929a);
    p.rect(800., 450., 5000., 3000., INK, 0.35);
    p.title(800., 78., 48., BONE, head);
    p.whisper(800., 128., 24., GOLD, 1., line);
}
/// A line of small words under each other, centred.
pub fn lines(p: &mut Canvas, x: f32, y: f32, px: f32, c: u32, all: &[String]) {
    for (i, l) in all.iter().enumerate() { p.center(x, y + i as f32 * px * 1.25, px, c, l) }
}
