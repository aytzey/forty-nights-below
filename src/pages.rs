//! Every page that isn't the board.
use crate::{battle::{band, dressed, gift_icon, relic_icon, skill_icon, title as rank}, game::*, night::{clearing, emblem, most, prove}, paint::*, show::*};
use crate::kit::*;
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
    lesson(p, g);
    p.title_left(112., 214., 82., BONE, "Forty Nights");
    p.title_left(112., 306., 82., BONE, "Below");
    p.whisper_left(116., 380., 31., GOLD, 1., "The wood learns how you hunt.");
    let run = g.run().filter(|r| !matches!(r.stage, Stage::End(_)));
    let mut y = 484.;
    if let Some(r) = run {
        p.button(292., y, 360., 84., "Continue", Cmd::Resume, true);
        p.pic("gen/glow", 610., y, 480., 150., INK, 0.8);
        p.left(494., y - 12., 19., BONE, format!("{}, night {} of {NIGHTS}", r.hero.class.name(), r.night()));
        let place = match &r.stage { Stage::Fight(f) => format!("On a hunt: {}", f.board.goal.name()), Stage::Home => "At home".into(), _ => "Night in the wood".into() };
        p.left(494., y + 14., 18., MILK, place);
        y += 98.;
    }
    p.button(292., y, 360., if run.is_some() { 70. } else { 84. }, "New winter", Cmd::Heroes, run.is_none());
    p.button(292., y + 92., 360., 70., "How to play", Cmd::Open(Menu::Help), false);
    p.button(292., y + 176., 360., 70., "Quit", Cmd::Quit, false);
    if g.save.best > 1 {
        let wins = if g.save.wins > 0 { format!("    Dawns seen: {}", g.save.wins) } else { String::new() };
        p.left(116., 868., 17., GRAY, format!("Farthest night: {}{wins}", g.save.best));
    }
    switches(p, g, 1552.);
}
/// The whole game without a word: how somebody dies, and what gets up again.
fn lesson(p: &mut Canvas, g: &Game) {
    const LONG: f32 = 4.4;
    const BLOOM: f32 = 1.75;
    const ALL: [(Body, Way); 4] = [(Body::Boar, Way::Shot), (Body::Fox, Way::Slam), (Body::Newt, Way::Kin), (Body::Toad, Way::Strike)];
    let (n, t) = ((g.now / LONG) as usize, g.now % LONG);
    let both = |i: usize| { let (b, w) = ALL[i % ALL.len()]; [Hunter::new(0, b, None), Hunter::new(0, b, Some(w.gift()))] };
    let way = ALL[n % ALL.len()].1;
    let [was, now] = both(n).map(|h| wear(&h, p.art));
    // The next two are fetched in time.
    for h in both(n + 1) { let sheet = wear(&h, p.art).0; p.art.get(&sheet); }
    let (at, bloom, k) = (vec2(640., 824.), t - BLOOM, 1.15);
    let a = span(t, 0.1, 0.3) * (1. - span(t, LONG - 0.35, 0.3));
    p.glow(at.x, at.y - 60., 480., 0xffc25a, 0.22 * a);
    ground_shadow(p, at.x, at.y - 2., 140., a);
    let mut f = figure(was.0.clone(), at.x, at.y, was.1 * k, 1., g.now);
    if bloom > -0.9 { evolve(&mut f, (was.0, was.1 * k), (now.0, now.1 * k), bloom) } else { scene(&mut f, false, t, &[(-9., 0.1, Pose::Rest), (0.46, 0.06, Pose::Hurt)]) }
    f.flash = (0xffe4b8, f.flash.1 * 0.5);
    f.fade = a;
    if bloom > 0.75 { prove(p, &both(n)[1], way.gift(), f, bloom - 0.75, 1.) } else { p.puppet(&f) }
    // How it died falls on it, and what it learned hangs there afterwards.
    let (down, turn) = (span(t, 0.3, 0.16), span(bloom, -0.1, 0.25));
    let hit = ((t - 0.44) / 0.3).clamp(0., 1.);
    let over = vec2(at.x + 14., at.y - 200.);
    if t > 0.44 && hit < 1. { p.piece(fx::BLOOM, over.x, over.y, 170. + 90. * hit, 170. + 90. * hit, 0., WHITE, 1. - hit) }
    emblem(p, way, over.x, over.y, 84. * (2.4 - 1.4 * down), down * (1. - turn) * a);
    if turn > 0. && a > 0.5 { p.badge(gift_icon(way.gift()), over.x, over.y, 68. * turn, WHITE) }
}
fn switches(p: &mut Canvas, g: &Game, x: f32) {
    p.small(x, 42., if g.save.sound { Icon::Sound } else { Icon::Mute }, Cmd::Sound, if g.save.sound { "Sound on" } else { "Sound off" });
}

pub fn heroes(p: &mut Canvas, g: &Game) {
    p.backdrop("fields/ridge", 0., 0xb9c2d6);
    p.vignette(0.8);
    p.whisper(800., 52., 46., BONE, 1., "Who goes after her?");
    let best = ["Shoots from afar and leaps away.", "Knocks them into each other.", "Burns crowds and trades places."];
    // Who they are to her.
    let ties = ["Climbed every branch here with Mina", "Carried the great bell up the tower", "Dreams what the Hart dreams"];
    p.glyph(Icon::ShadeBottom, 800., 740., 5000., 380., INK, 0.7);
    for (i, c) in CLASSES.into_iter().enumerate() {
        let x = 390. + i as f32 * 410.;
        let on = g.save.hero == i;
        let over = p.hit(x, 440., 396., 680., Cmd::Hero(i));
        if on {
            p.glow(x, 390., 940., GOLD, 0.35);
        }
        const FEET: f32 = 604.;
        ground_shadow(p, x, FEET - 4., 270., 1.);
        let mut f = figure(hero_sheet(c), x, FEET, if on { 480. } else { 420. }, 1., g.now);
        f.tint = if on || over { WHITE } else { 0x929eb2 };
        if on {
            // A short show of what the hero does.
            scene(&mut f, true, g.t % 4.2, &[(-1., 0.1, Pose::Rest), (0.5, 0.16, Pose::Wind), (0.95, 0.06, Pose::Hit), (1.4, 0.24, Pose::Rest)]);
            f.glow = (GOLD, 0.6);
        }
        p.puppet(&f);
        let wide = p.art.letters.line(2, 44., c.name()).wide;
        p.whisper(x - 40., 628., 44., if on { GOLD } else { MILK }, 1., c.name());
        p.pic("ui/heart", x - 40. + wide * 0.5 + 32., 632., 27., 24., WHITE, 1.);
        p.left(x - 40. + wide * 0.5 + 50., 632., 23., BONE, c.hp());
        p.center(x, 670., 23., if on { BONE } else { MILK }, best[i]);
        p.center(x, 695., 18., if on { 0xd9c48a } else { GRAY }, ties[i]);
        for (j, s) in c.kit().into_iter().enumerate() {
            let sx = x - 64. + j as f32 * 128.;
            p.badge(skill_icon(s), sx, 746., 68., if on { WHITE } else { 0x98a0a8 });
            p.center(sx, 794., 17., if on { MILK } else { GRAY }, s.name());
            if p.inside(sx, 746., 74., 74.) {
                p.tip = Some((s.name().into(), format!("{}. {}", crate::battle::flames(s.cost()), s.text())));
            }
        }
    }
    p.button(800., 852., 320., 72., "Descend", Cmd::Begin, true);
    p.button(130., 852., 170., 60., "Back", Cmd::Home, false);
}
/// Everything about a hunter that a row has no room for.
pub fn told(h: &Hunter) -> String {
    let mut text = format!("{}.{}", rank(h), if h.felled { " It brought you down." } else { "" });
    for g in h.gifts() { text += &format!("\n{}: {} {}", g.name(), g.text(), g.flaw()) }
    text
}
/// The winter on one line: twenty hunts, and who waits where.
pub fn trail(p: &mut Canvas, run: &Run, y: f32) {
    let at = |n: i32| 800. + (n as f32 - 10.5) * 40.;
    p.rect(800., y, 850., 26., INK, 0.55);
    p.line(vec2(at(1), y), vec2(at(HUNTS), y), 2., 0x4a5a66, 0.8);
    p.line(vec2(at(1), y), vec2(at(run.hunt), y), 4., GOLD, 0.8);
    for n in 1..=HUNTS {
        if n == HUNTS { p.pic("props/crown", at(n), y - 2., 44., 30., WHITE, 1.) }
        else if n % LAND == 0 { p.badge("elder", at(n), y, 34., if n < run.hunt { 0x59636b } else { WHITE }) }
        else { p.glyph(Icon::Dot, at(n), y, if n == run.hunt { 17. } else { 9. }, if n == run.hunt { 17. } else { 9. }, if n <= run.hunt { GOLD } else { 0x5b6871 }, 1.) }
        if n == run.hunt { p.glow(at(n), y, 70., GOLD, 0.6) }
    }
    if p.inside(800., y, 850., 30.) {
        let who = if run.hunt > HUNTS - LAND { "the White Hart" } else { "the Elder" };
        let text = match run.until() { 0 => format!("Tonight: {who}."), 1 => format!("After this hunt: {who}."), n => format!("{n} hunts until {who}.") };
        p.tip = Some((format!("Hunt {} of {HUNTS}, night {} of {NIGHTS}", run.hunt, run.night()), text));
    }
}

// ---- the story

/// Big soft flakes and small sharp ones, falling past the painting.
fn snow(p: &mut Canvas, g: &Game, a: f32) {
    if crate::paint::plain() { return }
    for i in 0..44 {
        let (u, v) = ((i as f32 * 0.6180).fract(), (i as f32 * 0.4142).fract());
        let near = i % 6 == 0;
        let k = (g.now * (0.05 + 0.05 * v) * if near { 1.8 } else { 1. } + v).fract();
        let x = u * 1900. - 200. + k * 220. + (g.now * (0.5 + u) + v * 9.).sin() * 30.;
        let size = if near { 34. } else { 5. + 4. * v };
        p.glow(x, -40. + k * 980., size, 0xe8f0ff, a * if near { 0.3 } else { 0.85 });
    }
}
fn leaf(p: &mut Canvas, g: &Game, picture: &str, head: &str, text: &str) {
    // The eye moves slowly into the painting.
    p.lens = (vec2(800., 340.), 1. + 0.05 * ease((g.t / 14.).min(1.)));
    p.backdrop(&format!("fields/{picture}"), 40., WHITE);
    p.lens.1 = 1.;
    if picture < "story-5" { snow(p, g, 1.) }
    p.glyph(Icon::ShadeBottom, 800., 730., 5000., 460., INK, 0.75);
    p.hot = Some(Cmd::Next);
    if !head.is_empty() { p.whisper(800., 668., 30., GOLD, span(g.t, 0.3, 0.8), head) }
    let lines = wrap(text, even(text, 62));
    for (i, l) in lines.iter().enumerate() {
        p.whisper(800., 722. + i as f32 * 42., 30., BONE, span(g.t, 0.6 + 0.45 * i as f32, 0.7), l);
    }
    p.whisper(800., 872., 16., GRAY, span(g.t, 1.8, 0.6), "Click to go on");
}
/// Which of `n` pages this is.
fn pearls(p: &mut Canvas, i: usize, n: usize) {
    for k in 0..n { p.glyph(Icon::Dot, 800. + (k as f32 - (n - 1) as f32 * 0.5) * 22., 846., 9., 9., if k == i { GOLD } else { 0x5b6871 }, 1.) }
}
/// How it begins, one picture at a time.
pub fn story(p: &mut Canvas, g: &Game, i: usize) {
    let (picture, head, text) = STORY[i.min(STORY.len() - 1)];
    leaf(p, g, picture, head, text);
    pearls(p, i, STORY.len());
    p.button(1490., 850., 140., 52., "Skip", Cmd::Skip, false);
}
pub fn farewell(p: &mut Canvas, g: &Game, i: usize) {
    let Some(run) = g.run() else { return };
    p.backdrop("fields/stones", 0., WHITE);
    snow(p, g, 1.);
    p.glyph(Icon::ShadeBottom, 800., 740., 5000., 420., INK, 0.8);
    let last = i >= FAREWELL.len();
    for (k, tall) in [318., 344., 330., 236.].into_iter().enumerate() {
        let on = i == k;
        let (x, y) = (210. + k as f32 * 168., 596. - (k % 2) as f32 * 22.);
        ground_shadow(p, x, y, tall * 0.5, 1.);
        let mut f = figure(format!("folk/{}-figure", crate::village::FACES[k]), x, y + 8., tall * if on { 1.06 } else { 1. }, 1., g.now + k as f32);
        // Whoever speaks lifts a hand now and then, and in the end they all wave.
        let up = if last { (g.now * 0.7 + k as f32 * 0.37).fract() < 0.6 } else { on && (g.t * 0.3).fract() < 0.35 };
        (f.now, f.was) = if up { (3, 3) } else { (0, 0) };
        f.tint = if on || last { WHITE } else { 0xb2bdca };
        if on { f.glow = (GOLD, 0.7) }
        p.puppet(&f);
    }
    ground_shadow(p, 1170., 616., 230., 1.);
    p.puppet(&figure(hero_sheet(run.hero.class), 1170., 624., 420., -1., g.now));
    if last {
        p.whisper(800., 706., 40., BONE, span(g.t, 0.1, 0.5), "Find Mina. You have forty nights.");
        p.button(800., 800., 320., 84., "Go down", Cmd::Next, true);
        return;
    }
    p.hot = Some(Cmd::Next);
    let (who, does, text) = FAREWELL[i];
    p.slab(800., 746., 1180., 184.);
    p.rect(304., 746., 160., 160., 0x8f7446, 1.);
    p.pic(&format!("folk/{}-large", crate::village::FACES[i]), 304., 746., 154., 154., WHITE, 1.);
    p.title_left(432., 688., 30., GOLD, who.name());
    p.left(432. + who.name().len() as f32 * 17. + 22., 692., 19., GRAY, does);
    let a = span(g.t, 0.1, 0.3);
    for (k, l) in wrap(text, 74).iter().enumerate() { p.whisper_left(432., 736. + k as f32 * 34., 25., BONE, a, l) }
    pearls(p, i, FAREWELL.len() + 1);
    p.button(1490., 850., 140., 52., "Skip", Cmd::Skip, false);
}
/// A page of Mina's diary.
pub fn diary(p: &mut Canvas, g: &Game, i: usize) {
    let (picture, night, text) = PAGES[i.min(PAGES.len() - 1)];
    leaf(p, g, picture, &format!("Mina's diary, {}", night.to_lowercase()), text);
}

// ---- choices

/// The narrowest column that needs no more lines than `wide` does, so that no word stands alone.
fn even(text: &str, wide: usize) -> usize {
    let n = wrap(text, wide).len();
    (8..=wide).find(|&w| wrap(text, w).len() == n).unwrap_or(wide)
}
#[test]
fn an_even_column_has_no_word_alone() {
    let text = "Stuns a beast: it loses its blow.";
    assert_eq!(wrap(text, even(text, 30)), ["Stuns a beast: it", "loses its blow."]);
}
/// Cards come up from below, one after the other. `fill` paints what stands on one, around its middle.
#[expect(clippy::too_many_arguments)]
fn choice(p: &mut Canvas, g: &Game, i: usize, n: usize, cmd: Cmd, y: f32, size: Vec2, late: f32, fill: impl FnOnce(&mut Canvas, f32, f32, bool)) {
    let x = 800. + (i as f32 - (n - 1) as f32 * 0.5) * (size.x + 38.);
    let k = span(g.t, late + i as f32 * 0.09, 0.34);
    let over = k > 0.9 && p.hit(x, y, size.x, size.y, cmd);
    let y = y + (1. - k) * 560. - if over { 10. } else { 0. };
    if over {
        p.glow(x, y, size.y * 1.6, GOLD, 0.3);
    }
    p.card(x, y, size.x, size.y, over);
    fill(p, x, y, over);
    if n > 1 {
        p.key(x - size.x * 0.5 + 42., y - size.y * 0.5 + 42., &(i + 1).to_string());
    }
}
/// What a skill costs and does, in pictures: a gem for every action point, the way it hurts, and how much.
fn facts(p: &mut Canvas, s: Skill, x: f32, y: f32, k: f32) {
    let (gems, harm) = (s.cost() as f32, s.damage());
    let mut x = x - (gems * 34. + if harm > 0 { 112. } else { 0. }) * 0.5 * k;
    for _ in 0..s.cost() { p.pic("ui/gem", x + 17. * k, y, 34. * k, 34. * k, WHITE, 1.); x += 34. * k }
    if harm > 0 {
        emblem(p, Known::plain(s).way(), x + 50. * k, y, 50. * k, 1.);
        p.left(x + 82. * k, y, 30. * k, BONE, harm);
    }
}
/// What an Elder leaves behind: each of these gives and takes.
pub fn relic(p: &mut Canvas, g: &Game, all: &[Relic]) {
    let Some(run) = g.run() else { return };
    let up = span(g.t, 0., 0.9);
    p.lens = (vec2(805., 300.), 1.04 + 0.06 * up);
    clearing(p, g, 0.2 + 1. * up, vec3(0.4, 0.46, 0.74), 0xffc46a);
    p.lens.1 = 1.;
    p.glyph(Icon::ShadeTop, 800., 70., 5000., 190., INK, 0.85);
    // It stands once more in the light it came from.
    let caught = run.trophy.as_ref().is_some_and(|h| run.spoils.kin.iter().any(|k| k.id == h.id));
    if let Some(h) = run.trophy.clone() {
        let (sheet, tall) = wear(&h, p.art);
        let mut f = figure(sheet, 800., 428., tall * 1.46, 1., g.now);
        p.shine("gen/glow", vec2(800., 290.), 900., 620., 0., 0xffc46a, 0.45 * up);
        scene(&mut f, false, g.t, &[(-9., 0.1, Pose::Down), (0.2, 0.5, Pose::Rest), (0.9, 0.3, Pose::Call), (1.9, 0.4, Pose::Rest)]);
        (f.tint, f.flash, f.glow, f.fade) = (0xe8d8b8, (0xffe6b0, 1. - up), (GOLD, 1.), span(g.t, 0., 0.3));
        ground_shadow(p, 800., 424., 260., up);
        dressed(p, &f, &h, false);
        band(p, 70., 46., 0.6 * up);
        p.whisper(800., 48., 46., GOLD, span(g.t, 0.3, 0.4), format!("{} the Elder {}", h.name, if caught { "is yours now" } else { "is gone" }));
    }
    p.glyph(Icon::ShadeBottom, 800., 690., 5000., 460., INK, 0.75);
    p.murmur(800., 98., 22., MILK, span(g.t, 0.7, 0.4), if caught { "It brings you something. It gives, and it takes." } else { "Take what it leaves. It gives, and it takes." });
    for (i, r) in all.iter().enumerate() {
        choice(p, g, i, all.len(), Cmd::Relic(i), 654., vec2(380., 440.), 0.85, |p, x, y, over| {
            let (gives, takes) = r.text();
            p.badge(relic_icon(*r), x, y - 98., 164., WHITE);
            p.title(x, y + 26., 34., if over { GOLD } else { BONE }, r.name());
            let n = p.prose(x, y + 72., 22., MILK, even(gives, 27), 0, gives) as f32;
            p.prose(x, y + 72. + n * 29. + 12., 22., CORAL, even(takes, 27), 0, takes);
        });
    }
}
/// The picture of a boon.
pub fn boon_icon(b: Boon) -> &'static str {
    ["stride", "boon-second-wind", "boon-bulwark", "boon-landslide", "boon-daze", "boon-sleepwalk", "boon-domino", "boon-goad", "boon-rot", "boon-plague", "boon-wildfire", "boon-pyre"][b as usize]
}
/// Whose skill it was.
fn teacher(s: Skill) -> String {
    BODIES.into_iter().find(|b| b.skill() == s).map_or(String::new(), |b| format!("The {} taught you this", b.plural().to_lowercase()))
}
pub fn cards(p: &mut Canvas, g: &Game, all: &[Card]) {
    let Some(run) = g.run() else { return };
    let h = &run.hero;
    clearing(p, g, 0.45, vec3(0.5, 0.56, 0.8), 0xffc46a);
    let a = span(g.t, 0., 0.35);
    p.glyph(Icon::ShadeTop, 800., 90., 5000., 230., INK, 0.75);
    band(p, 96., 46., 0.6 * a);
    p.whisper(800., 74., 50., GOLD, a, format!("{} reaches level {}", h.class.name(), h.level));
    p.murmur(800., 126., 22., MILK, a, "1 more max HP, and one of these.");
    let full = h.learned.len() >= KNOWS;
    for (i, c) in all.iter().enumerate() {
        choice(p, g, i, all.len(), Cmd::Card(i), 520., vec2(400., 660.), 0.05, |p, x, y, over| {
            let (icon, name, text) = match c { Card::Boon(b) => (boon_icon(*b), b.name(), b.text()), Card::Skill(s) => (skill_icon(*s), s.name(), s.text()) };
            p.badge(icon, x, y - 134., 236., WHITE);
            p.title(x, y + 26., 40., if over { GOLD } else { BONE }, name);
            match c { Card::Skill(s) => facts(p, *s, x, y + 82., 1.), Card::Boon(_) => p.center(x, y + 80., 21., TEAL, "Always on") }
            p.prose(x, y + 134., 24., MILK, even(text, 30), 0, text);
            if let Card::Skill(s) = c { p.center(x, y + 252., 19., if full { CORAL } else { 0xd9c48a }, if full { "Another skill has to go".into() } else { teacher(*s) }) }
        });
    }
}
/// How somebody has hunted: every way that killed, the most first. Returns the end of the row.
fn ways(p: &mut Canvas, run: &Run, x: f32, y: f32, s: f32, a: f32) -> f32 {
    let mut all: Vec<(i32, Way)> = WAYS.into_iter().map(|w| (run.lessons[w as usize], w)).filter(|l| l.0 > 0).collect();
    all.sort_by_key(|l| (-l.0, l.1));
    let step = s * 2.05;
    let mut x = x - all.len() as f32 * step * 0.5;
    for (n, w) in all {
        emblem(p, w, x + s * 0.5, y, s, a);
        p.whisper_left(x + s * 1.12, y, s * 0.5, BONE, a, n);
        x += step;
    }
    x
}
/// The Hart kneels, and Mina's question is yours.
pub fn mercy(p: &mut Canvas, g: &Game) {
    let Some(run) = g.run() else { return };
    let down = span(g.t, 0.9, 0.7);
    p.lens = (vec2(840., 560.), 1.04 + 0.05 * down);
    p.backdrop("kit/heart-plate", 0., WHITE);
    let light = Light { room: vec3(0.62, 0.66, 1.), sun: 0., lamps: vec![(vec2(820., 330.), 1000., 0.9, 0xffc98a), (vec2(890., 640.), 520., 0.45, 0xfff0d8)], beam: vec3(1.3, 1., 0.7), shine: 0.3, sky: -999., grade: 0.3 };
    p.light(&light);
    p.hour = Some(light);
    snow(p, g, 0.8);
    p.vignette(0.6);
    let (sheet, _) = wear(&run.hart(), p.art);
    ground_shadow(p, 890., 652., 470., 1.);
    let mut f = figure(sheet, 890., 660., 720., -1., g.now);
    scene(&mut f, false, g.t, &[(-9., 0.1, Pose::Rest), (0.9, 0.7, Pose::Down)]);
    f.glow = (0xffe9c0, 0.5 * down);
    p.puppet(&f);
    ground_shadow(p, 330., 690., 200., 1.);
    p.puppet(&figure(hero_sheet(run.hero.class), 330., 698., 390., 1., g.now + 1.));
    p.lens.1 = 1.;
    p.glyph(Icon::ShadeTop, 800., 100., 5000., 260., INK, 0.85);
    p.glyph(Icon::ShadeBottom, 800., 780., 5000., 290., INK, 0.85);
    band(p, 116., 74., 0.6 * span(g.t, 0.9, 0.5));
    p.whisper(800., 70., 54., BONE, span(g.t, 0.9, 0.5), "The White Hart kneels");
    p.murmur(800., 124., 22., MILK, span(g.t, 1.3, 0.5), "Its children learned all this from you.");
    ways(p, run, 800., 176., 46., span(g.t, 1.5, 0.4));
    // First you see it kneel.
    if g.t < 1.5 { return }
    for (x, label, line, mercy) in [(560., "Let it live", "It is a mother too. Let it go home.", true), (1040., "End it", "No more dark. No more Hart.", false)] {
        p.button(x, 782., 340., 82., label, Cmd::Judge(mercy), mercy);
        p.key(x - 184., 782., if mercy { "1" } else { "2" });
        p.murmur(x, 846., 20., if mercy { GOLD } else { CORAL }, span(g.t, 1.7, 0.4), line);
    }
}
/// The first parents of a hunter, oldest first.
pub fn lineage(tree: &[Hunter], last: &Hunter) -> Vec<Hunter> {
    let mut line = vec![last.clone()];
    while let Some((a, _)) = line.last().unwrap().parents
        && let Some(h) = tree.iter().find(|h| h.id == a)
        && line.len() < 5
    {
        line.push(h.clone());
    }
    line.reverse();
    line
}
pub fn end(p: &mut Canvas, g: &Game, won: bool) {
    let Some(run) = g.run() else { return };
    let (art, head, line) = match (won, run.mercy) {
        (true, true) => ("fields/end-mercy", "The Hart walks home", "Mina rings the bell and asks. This time it carries you all."),
        (true, false) => ("fields/end-dawn", "Dawn", "The dark is gone, and so is the Hart. You and Mina walk home."),
        _ => ("fields/end-dark", "The Hart still stands", ""),
    };
    p.backdrop(art, 60., WHITE);
    p.vignette(0.8);
    p.glyph(Icon::ShadeBottom, 800., 640., 5000., 560., INK, 0.85);
    if won {
        p.glyph(Icon::Dot, if run.mercy { 560. } else { 800. }, 150., 1100., 420., INK, 0.5);
        // What the wood has become stands behind them, and hunts nobody any more.
        // A few of them, one of every kind before the second of any.
        let mut all: Vec<&Hunter> = run.wood.iter().collect();
        let mut kinds = [0; 8];
        all.sort_by_cached_key(|h| { let k = &mut kinds[h.body as usize]; *k += 1; (*k, (h.id * 37) % 101) });
        all.truncate(6);
        let n = all.len();
        for (i, h) in all.into_iter().enumerate() {
            // The middle is free for whoever made it.
            let side = if i * 2 < n { -1. } else { 1. };
            let x = 800. + (i as f32 - (n - 1) as f32 * 0.5) * 188. + side * 118.;
            let (sheet, tall) = wear(h, p.art);
            let a = span(g.t, 1.2 + 0.08 * i as f32, 0.5);
            let y = 612. + (i % 2) as f32 * 40.;
            ground_shadow(p, x, y - 2., tall * 0.5, a);
            let mut f = figure(sheet, x, y, tall * (0.78 + 0.1 * (i % 2) as f32), -side, g.now);
            (f.fade, f.tint) = (a, 0xc4c8d8);
            dressed(p, &f, h, false);
        }
        // The one who made it.
        let a = span(g.t, 0.9, 0.5);
        ground_shadow(p, 800. - 300. * (1. - span(g.t, 0.9, 1.5)), 690., 190., a);
        let near = span(g.t, 0.9, 1.5);
        let mut f = figure(hero_sheet(run.hero.class), 800. - 300. * (1. - near), 700., 330., 1., g.now);
        f.fade = a;
        if near < 1. { walk(&mut f, None, 1.99 * near) }
        p.puppet(&f);
    }
    // The fallen cloak lies on the left of its painting.
    let x = if won && run.mercy { 560. } else if won { 800. } else { 1130. };
    p.whisper(x, 128., 72., BONE, span(g.t, 0.2, 0.8), head);
    p.whisper(x, 192., 23., MILK, span(g.t, 0.8, 0.6), line);
    let a = span(g.t, 1.1, 0.6);
    if let Some(k) = run.killer.as_ref().filter(|_| !won) {
        // Who it was, and whose child.
        let line = lineage(&run.tree, k);
        p.whisper(x, 206., 25., CORAL, a, match line.len() {
            1 => format!("{} was too strong for you.", k.name),
            _ => format!("You let {} live. This is what came of it.", line[0].name),
        });
        let n = line.len();
        for (i, h) in line.iter().enumerate() {
            // The one who did it stands large under the words, its fathers before it.
            let last = i == n - 1;
            let x = 1190. - (n - 1 - i) as f32 * (900. / n as f32).min(250.) - if last { 0. } else { 50. };
            let a = span(g.t, 1.4 + i as f32 * 0.45, 0.4);
            let (sheet, size) = wear(h, p.art);
            let size = size * if last { 1.95 } else { 1.25 };
            ground_shadow(p, x, 654., size * 0.7, a);
            let mut f = figure(sheet, x, 662., size, 1., g.now);
            f.fade = a;
            if last { f.glow = (CORAL, 0.6) }
            dressed(p, &f, h, false);
            p.whisper(x, 696., 23., if last { CORAL } else { BONE }, a, &h.name);
            if !last { p.arrow(x + (900. / n as f32).min(250.) * 0.5, 680., 34., 0., BONE, a * 0.8) }
        }
    }
    // How you hunted, and what the wood became of it.
    let row = ways(p, run, if run.wood.is_empty() { 800. } else { 740. }, 758., 54., a);
    if let Some((gift, _)) = most(&run.wood.iter().collect::<Vec<_>>()).filter(|_| a > 0.9) {
        p.arrow(row + 14., 760., 32., 0., GOLD, a);
        p.badge(gift_icon(gift), row + 72., 758., 58., WHITE);
        if p.inside(row + 72., 758., 64., 64.) { p.tip = Some((format!("Most of them have {}", gift.name()), gift.text().into())) }
    }
    p.whisper(800., 805., 19., MILK, a, format!("{} killed in {} hunts", run.kills, run.hunt));
    p.button(800., 854., 320., 70., "To the surface", Cmd::Home, true);
}

pub fn menu(p: &mut Canvas, g: &Game, m: Menu) {
    p.cover(0.72);
    let toggle = |on| if on { "on" } else { "off" };
    match m {
        Menu::Swap(i) => {
            let Some(run) = g.run() else { return };
            let Stage::Cards(all) = &run.stage else { return };
            let Some(Card::Skill(new)) = all.get(i) else { return };
            let learned = &run.hero.learned;
            p.rect(800., 450., 5000., 3000., INK, 0.975);
            p.whisper(800., 116., 46., BONE, 1., "Your hands are full. Which one goes?");
            p.badge(skill_icon(*new), 800., 226., 112., WHITE);
            p.whisper(800., 308., 28., GOLD, 1., format!("{} comes in for", new.name()));
            for (k, s) in learned.iter().enumerate() {
                let x = 800. + (k as f32 - (learned.len() - 1) as f32 * 0.5) * 350.;
                let over = p.hit(x, 552., 320., 420., Cmd::Swap(i, k));
                let y = if over { 544. } else { 552. };
                p.card(x, y, 320., 420., over);
                p.badge(skill_icon(*s), x, y - 82., 150., WHITE);
                p.title(x, y + 26., 32., if over { CORAL } else { BONE }, s.name());
                facts(p, *s, x, y + 74., 0.85);
                p.prose(x, y + 116., 20., MILK, even(s.text(), 28), 0, s.text());
            }
            p.button(800., 826., 220., 62., "Back", Cmd::Close, false);
        }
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
            p.title(800., 336., 36., BONE, "Start over?");
            p.prose(800., 394., 20., MILK, 40, 0, "This winter will be lost, and everything you made in it.");
            p.button(670., 510., 230., 68., "Keep it", Cmd::Close, true);
            p.button(930., 510., 230., 68., "Start over", Cmd::Heroes, false);
        }
        Menu::Help => {
            p.card(800., 450., 1080., 780., true);
            p.title(800., 128., 44., BONE, "How to play");
            let rows = [
                ("ui/gem", "Three flames a turn. A step costs one, a skill one or two, and a kill gives one back."),
                ("", "Red hexes are hit when you end your turn. Push a beast into one."),
                ("icons/swift", "What you do to a beast last, its cub is ready for."),
                ("icons/young", "Whoever you leave alive grows up, and its cubs know what it knows."),
                ("icons/shell", "Almost every answer has a weak spot. Hit it there, and it hurts double."),
                ("icons/boots", "The goal opens the way home. Then go, or hunt on for more."),
                ("goods/part-0", "Three parts of a kind make something to wear."),
                ("icons/elder", "Every fifth hunt is an Elder's. Your third fall is the last."),
            ];
            for (i, (icon, text)) in rows.into_iter().enumerate() {
                let y = 206. + i as f32 * 66.;
                if icon.is_empty() {
                    p.pic("gen/hex", 382., y, 58., 45., CORAL, 0.9);
                    p.glyph(Icon::Claw, 382., y, 30., 25., BONE, 1.);
                } else { p.pic(icon, 382., y, 52., 52., WHITE, 1.) }
                p.left(432., y, 23., MILK, text);
            }
            p.button(655., 764., 260., 66., "Good", Cmd::Close, true);
            p.button(945., 764., 260., 66., "Show me again", Cmd::Again, false);
        }
    }
}
