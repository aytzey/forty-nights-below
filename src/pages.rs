//! The first page, the menus, and what every page needs.
use crate::{book, game::*, icon, kit::*, paint::*};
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
    if run.is_none() && g.save.lost {
        y = 504.;
        p.left(116., 384., 18., CORAL, "Your last expedition could not be read.");
        p.left(116., 408., 18., CORAL, "It was kept beside the save.");
    }
    if let Some(r) = run {
        // Whoever waits for you.
        for (i, q) in r.alive().enumerate() { face(p, q, 162. + 100. * i as f32, 432., 88.) }
        y = 546.;
        p.button(292., y, 360., 84., "Continue", Cmd::Resume, true);
        p.left(490., y, 20., MILK, match &r.stage { Stage::Party => format!("Expedition {}, before the stairs", r.trip), Stage::Night(_) | Stage::End(_) => format!("Expedition {}", r.trip), Stage::Camp => format!("Expedition {}, at the fire", r.trip), _ => format!("Expedition {}, room {}", r.trip, room(r.layer.min(LAYERS - 1))) });
        y += 96.;
    }
    p.button(292., y, 360., if run.is_some() { 66. } else { 84. }, "New wood", Cmd::New, run.is_none());
    let next = if run.is_some() { [69., 131., 193.] } else { [79., 143., 207.] };
    for (d, name, cmd) in [(next[0], "Lessons", Cmd::Open(Menu::Book(book::LESSON, 0))), (next[1], "How to play", Cmd::Open(Menu::Book(book::ROUND, 0))), (next[2], "Quit", Cmd::Quit)] {
        p.button(292., y + d, 360., 58., name, cmd, false);
    }
    p.small(1552., 42., if g.save.sound { Icon::Sound } else { Icon::Mute }, Cmd::Sound, if g.save.sound { "Sound on" } else { "Sound off" });
}
/// The way into the book, on every page.
pub fn ask(p: &mut Canvas, g: &Game) {
    let alone = g.page == Page::Run && g.fight().is_none();
    let x = if alone { 1552. } else { 1494. };
    let over = p.disc(x, 42., Cmd::Open(book::about(g)), "How to play (H)");
    p.cap(x, 41., 28., if over { WHITE } else { MILK }, "?");
}
pub fn menu(p: &mut Canvas, g: &Game, m: Menu) {
    p.cover(0.72);
    let toggle = |on| if on { "on" } else { "off" };
    match m {
        Menu::Pause => {
            p.card(800., 456., 470., 724., true);
            p.title(800., 170., 42., BONE, "Paused");
            p.button(800., 252., 330., 72., "Go on", Cmd::Close, true);
            p.button(800., 336., 330., 62., "How to play", Cmd::Open(book::about(g)), false);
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
            p.card(800., 440., 580., 380., true);
            p.title(800., 330., 36., BONE, "Turn back?");
            p.prose(800., 394., 20., MILK, 40, 0, &format!("You go home with all that has grown on you. {elder} stays down here, and so does everybody you let go."));
            p.button(670., 538., 230., 68., "Go on down", Cmd::Close, true);
            p.button(930., 538., 230., 68., "Turn back", Cmd::Back, false);
        }
        Menu::Learn(id, s) => {
            let Some(q) = g.run().and_then(|r| r.people.iter().find(|q| q.id == id)) else { return };
            p.card(800., 440., 620., 420., true);
            p.title(800., 306., 38., BONE, &format!("{} learns {}?", q.name(), s.name()));
            let all: Vec<Skill> = q.skills[..3].iter().flatten().copied().chain([s]).collect();
            for (i, &k) in all.iter().enumerate() {
                let at = vec2(800. + 88. * (i as f32 - (all.len() - 1) as f32 * 0.5), 386.);
                if k == s { p.glow(at.x, at.y, 170., GOLD, 0.6) }
                sign(p, &icon::skill(k), at.x, at.y, 70., k.name(), k.text());
            }
            p.center(800., 470., 21., if q.skills[3].is_some() { CORAL } else { MILK }, q.skills[3].map_or("It stays for good.".into(), |o| format!("It stays for good, and {} is forgotten.", o.name())));
            p.button(660., 566., 240., 68., "Learn it", Cmd::Learn(id, s), true);
            p.button(940., 566., 240., 68., "Not yet", Cmd::Close, false);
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
        Menu::Book(n, k) => book::draw(p, g, n, k),
    }
}
/// The number of a room, counted from 1. The camp is no room.
pub fn room(layer: usize) -> usize {
    layer + 1 - (layer > CAMP) as usize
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
        p.tip = Some((format!("{} of 10 fear", q.fear), if q.broken { "Broken until you reach the fire. At ten again they fall to the Edge" } else { "At ten they break, or they rise" }.into()));
    }
}
/// The five steps down: what you have done, where you are, the fire, the Elder.
pub fn steps(p: &mut Canvas, run: &Run, x: f32, y: f32) {
    const GAP: f32 = 62.;
    p.rect(x, y, GAP * (LAYERS - 1) as f32, 3., 0x8f7446, 0.7);
    for i in 0..LAYERS {
        let x = x + GAP * (i as f32 - (LAYERS - 1) as f32 * 0.5);
        let took = run.taken.get(i).and_then(|&d| run.rooms.get(i)?.get(d));
        let (pic, name) = match (i, took) {
            (CAMP, _) => ("goods/fire", "The fire"),
            _ if i == LAYERS - 1 => ("icons/elder", "The Elder"),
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
