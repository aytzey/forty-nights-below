//! The first page, the menus, and what every page needs.
use crate::{game::*, kit::*, paint::*, show::*};
use nights_rules::*;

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
    p.title_left(112., 176., 82., BONE, "Forty Nights");
    p.title_left(112., 268., 82., BONE, "Below");
    let run = g.run();
    p.whisper_left(116., 342., 27., GOLD, 1., run.map_or("The wood learns how you hunt.".into(), crate::road::below));
    let mut y = 452.;
    if let Some(r) = run {
        // Whoever waits for you.
        for (i, q) in r.alive().enumerate() { face(p, q, 162. + 100. * i as f32, 432., 88.) }
        y = 546.;
        p.button(292., y, 360., 84., "Continue", Cmd::Resume, true);
        p.left(490., y, 20., MILK, match &r.stage { Stage::Party => format!("Expedition {}, before the stairs", r.trip), Stage::Night(_) | Stage::End(_) => format!("Expedition {}", r.trip), _ => format!("Expedition {}, step {}", r.trip, r.layer.min(LAYERS - 1) + 1) });
        y += 96.;
    }
    p.button(292., y, 360., if run.is_some() { 66. } else { 84. }, "New wood", Cmd::New, run.is_none());
    p.button(292., y + 82., 360., 66., "How to play", Cmd::Open(Menu::Help), false);
    p.button(292., y + 158., 360., 66., "Quit", Cmd::Quit, false);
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
        Menu::Turn => {
            let elder = g.run().and_then(|r| r.herd.iter().find(|b| b.id == r.elder)).map(|b| b.name()).unwrap_or_default();
            p.card(800., 440., 560., 360., true);
            p.title(800., 336., 36., BONE, "Turn round?");
            p.prose(800., 394., 20., MILK, 40, 0, &format!("You go home with everybody who still walks, and with all that has grown on them. {elder} stays down here, and so does everybody you let go."));
            p.button(670., 530., 230., 68., "Go on down", Cmd::Close, true);
            p.button(930., 530., 230., 68., "Turn round", Cmd::Back, false);
        }
        Menu::Bury => {
            p.card(800., 440., 620., 480., true);
            p.title(800., 278., 38., BONE, "A new wood?");
            let all: Vec<&Person> = g.run().map_or(vec![], |r| r.alive().collect());
            for (i, q) in all.iter().enumerate() { face(p, q, 800. + 112. * (i as f32 - (all.len() - 1) as f32 * 0.5), 372., 96.) }
            let names: Vec<String> = all.iter().map(|q| q.name().into()).collect();
            p.prose(800., 462., 21., MILK, 44, 0, &format!("{} and everything that lives in this wood will be gone for good.", list(&names)));
            p.button(660., 584., 240., 68., "Keep this one", Cmd::Close, true);
            p.button(940., 584., 240., 68., "New wood", Cmd::New, false);
        }
        Menu::Help => {
            p.card(800., 450., 1000., 760., true);
            p.title(800., 142., 44., BONE, "How to play");
            for (i, (pic, t)) in [
                ("icons/hammer", "Click a beast. Whoever's turn it is walks there and strikes."),
                ("icons/mark", "Over every beast stands whom it goes for, and how hard."),
                ("icons/runs", "Half dead, a beast runs, or something grows on it."),
                ("icons/young", "Whatever gets away comes back older, and has learnt from you."),
                ("", "Dead beasts leave parts. Sew them onto your people."),
            ].into_iter().enumerate() {
                let y = 232. + 100. * i as f32;
                if pic.is_empty() { p.badge("blank", 410., y, 78., WHITE); crate::dress::part_pic(p, Part(Body::Fox, Place::Tail), 410., y, 74.) } else { p.badge(&pic[6..], 410., y, 78., WHITE) }
                p.left(480., y, 24., MILK, t);
            }
            p.button(800., 752., 260., 66., "Good", Cmd::Close, true);
        }
    }
}
/// "a", "a and b", "a, b and c".
pub fn list(all: &[String]) -> String {
    match all { [] => String::new(), [a] => a.clone(), [most @ .., last] => format!("{} and {last}", most.join(", ")) }
}
/// The face of one of yours in a gold setting, with the name under the cursor.
pub fn face(p: &mut Canvas, q: &Person, x: f32, y: f32, s: f32) {
    p.slab(x, y, s, s);
    p.pic(&format!("people/{}{}", ["lal", "boran", "saye"][q.class as usize], ["", "-b", "-c"][q.look as usize % 3]), x, y, s, s, WHITE, 1.);
    if p.inside(x, y, s, s) { p.tip = Some((q.name().into(), format!("{}, {} of {} HP", q.class.name(), q.hp, q.max_hp()))) }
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
/// A small picture in its setting. Under the cursor it says what it is.
#[expect(clippy::too_many_arguments)]
pub fn sign(p: &mut Canvas, pic: &str, x: f32, y: f32, s: f32, name: &str, text: &str) {
    match pic.strip_prefix("icons/") {
        Some(icon) => p.badge(icon, x, y, s, WHITE),
        None => {
            p.rect(x, y, s + 4., s + 4., 0x05090d, 1.);
            p.rect(x, y, s + 2., s + 2., 0xb48d4c, 1.);
            p.pic(pic, x, y, s, s, WHITE, 1.);
        }
    }
    if p.inside(x, y, s + 4., s + 4.) { p.tip = Some((name.into(), text.into())) }
}
/// Name, HP and fear of one of yours, `w` wide and the same on every page. `hp` and `fear` are what they would get or lose.
#[expect(clippy::too_many_arguments)]
pub fn state(p: &mut Canvas, q: &Person, x: f32, y: f32, w: f32, hp: i32, fear: i32) {
    p.pic("gen/glow", x, y + 18., w * 2.1, 130., INK, 0.6);
    p.whisper(x, y, 26., if q.broken { CORAL } else { BONE }, 1., q.name());
    let (max, then) = (q.max_hp() as f32, (q.hp + hp).clamp(0, q.max_hp()));
    p.bar(x, y + 26., w, 17., q.hp.min(then) as f32 / max, q.hp.max(then) as f32 / max, if q.hp * 3 <= q.max_hp() { 0xc9503c } else { 0x2f8f8a });
    if hp != 0 {
        let (a, b) = (q.hp.min(then) as f32 / max * w, q.hp.max(then) as f32 / max * w);
        p.rect(x - w * 0.5 + (a + b) * 0.5, y + 26., b - a, 17., if hp > 0 { 0x5fae3c } else { 0x7a1f1a }, 1.);
    }
    p.murmur(x, y + 25., 16., WHITE, 1., if hp == 0 { format!("{} of {}", q.hp, q.max_hp()) } else { format!("{} to {then}", q.hp) });
    // Ten small flames of fear. What would go is pale, what would come is red.
    let now = q.fear + fear;
    for i in 0..TERROR {
        let at = vec2(x + (i as f32 - 4.5) * w * 0.1, y + 47.);
        let c = if i < q.fear.min(now) { 0x8fd0ff } else if i < now { CORAL } else if i < q.fear { 0xffffff } else { 0x2c3f4a };
        p.glyph(Icon::Dot, at.x, at.y, 9.5, 9.5, 0x04090d, 0.9);
        p.glyph(Icon::Dot, at.x, at.y, 7., 7., c, 1.);
    }
    if p.inside(x, y + 47., w, 14.) {
        p.tip = Some((format!("{} of 10 fear", q.fear), if q.broken { format!("{} is broken until the camp: {}", q.name(), q.nature.broken().to_lowercase()) } else { "At ten they break, or they rise".into() }));
    }
}
/// The lantern around `at`, and its flames one by one. `more` of them would come or go.
pub fn lantern(p: &mut Canvas, run: &Run, at: Vec2, h: f32, more: i32) {
    let w = h * 223. / 238.;
    let flick = 1. + 0.05 * (p.now * 8.3).sin() + 0.04 * (p.now * 13.1).sin();
    // One is painted here already, and it never goes out.
    p.pic("gen/glow", at.x, at.y, h * 2.6, h * 2.6, 0x07141a, if run.dark() { 0.95 } else { 0.4 });
    p.stamp(if run.dark() { "props/lantern" } else { "props/lantern-lit" }, Some(Rect::new(1., 1., 222., 238.)), at.x, at.y, w, h, 0.02 * (p.now * 1.1).sin(), WHITE, 1.);
    if !run.dark() { p.shine("gen/glow", at + vec2(0., h * 0.12), h * 2.1 * flick, h * 2.1 * flick, 0., 0xffb45a, 0.25) }
    let (all, y) = (run.light.max(run.light + more).max(LIGHT), at.y + h * 0.5 + 22.);
    for i in 0..all {
        let on = i < run.light;
        let new = on != (i < run.light + more);
        p.piece(fx::EMBER, at.x + 28. * (i as f32 - (all - 1) as f32 * 0.5), y, 42., 42., 0.3, if on || new { WHITE } else { 0x1c2a33 }, if new { 0.6 + 0.35 * (p.now * 5.).sin() } else { 1. });
    }
    if p.inside(at.x, at.y + 18., h, h + 60.) {
        p.tip = Some((match run.light { 0 => "The lantern is out".into(), 1 => "One flame left".into(), n => format!("{n} flames left") }, "Every room burns one. In the dark you gain 2 fear in every fight, and beasts strike harder".into()));
    }
}
/// The seven steps down: what you have done, where you are, the fire, the Elder.
pub fn steps(p: &mut Canvas, run: &Run, x: f32, y: f32) {
    const GAP: f32 = 62.;
    p.rect(x, y, GAP * 6., 3., 0x8f7446, 0.7);
    for i in 0..LAYERS {
        let x = x + GAP * (i as f32 - 3.);
        let took = run.taken.get(i).and_then(|&d| run.rooms.get(i)?.get(d));
        let (pic, name) = match (i, took) {
            (CAMP, _) => ("goods/fire", "The fire"),
            (0, _) | (6, _) => ("icons/elder", "The Elder"),
            (_, Some(Room::Beasts(_))) => ("icons/beast", "A fight"),
            (_, Some(Room::Strange(t))) => ("icons/root", t.name()),
            (_, Some(Room::Chest)) => ("goods/chest", "A chest"),
            _ => ("goods/lair", "Two doors"),
        };
        let (now, done) = (i == run.layer, i < run.layer);
        if now { p.pic("gen/glow", x, y, 110., 110., GOLD, 0.55 + 0.15 * (p.now * 3.).sin()) }
        sign(p, pic, x, y, if now { 46. } else { 32. }, name, if done { "Behind you" } else if now { "You are here" } else { "Still to come" });
        if done {
            p.rect(x, y, 34., 34., 0x05090d, 0.55);
            p.glyph(Icon::Check, x, y, 26., 26., GOLD, 1.);
        }
    }
}
