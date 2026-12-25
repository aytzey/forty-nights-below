//! Every page that isn't the board.
use crate::{battle::{portrait, relic_icon, skill_icon, title as rank}, game::*, paint::*, show::*};
use crate::kit::*;
use nights_rules::*;

/// A figure that only breathes.
pub fn figure(sheet: String, x: f32, y: f32, h: f32, face: f32, t: f32) -> Puppet {
    let k = x * 0.013;
    Puppet { sheet, x, y, h, face, sway: (t * 1.5 + k).sin() * 0.025, breath: (t * 2.1 + k).sin() * 0.02, t: if t > 0. { t + k } else { 0. }, ..default() }
}
pub fn ground_shadow(p: &mut Canvas, x: f32, y: f32, w: f32, a: f32) {
    p.glyph(Icon::Dot, x, y - 2., w, w * 0.2, 0x020507, 0.5 * a);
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
    p.left(116., 376., 23., GOLD, "The wood learns how you hunt.");
    let run = g.run().filter(|r| !matches!(r.stage, Stage::End(_)));
    let mut y = 484.;
    if let Some(r) = run {
        p.button(292., y, 360., 84., "Continue", Cmd::Resume, true);
        p.left(494., y - 12., 19., MILK, format!("{}, night {} of {NIGHTS}", r.hero.class.name(), r.night()));
        let place = match &r.stage { Stage::Fight(f) => format!("On a hunt: {}", f.board.goal.name()), Stage::Home => "At home".into(), _ => "Night in the wood".into() };
        p.left(494., y + 13., 17., 0xb4c0c8, place);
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
fn switches(p: &mut Canvas, g: &Game, x: f32) {
    p.small(x, 42., if g.save.sound { Icon::Sound } else { Icon::Mute }, Cmd::Sound, if g.save.sound { "Sound on" } else { "Sound off" });
}

pub fn heroes(p: &mut Canvas, g: &Game) {
    p.backdrop("fields/ridge", 0., 0xb9c2d6);
    p.vignette(0.8);
    p.whisper(800., 78., 46., BONE, 1., "Who goes after her?");
    let lines = ["Pushes them from afar, leaps clear.", "Knocks and throws whoever comes near.", "Burns crowds, trades places."];
    // Who they are to her.
    let ties = ["The archer. Climbed every branch here with Mina.", "The warden. Carried the great bell up the tower.", "The witch. Dreams what the Hart dreams."];
    for (i, c) in CLASSES.into_iter().enumerate() {
        let x = 400. + i as f32 * 400.;
        let on = g.save.hero == i;
        let over = p.hit(x, 440., 380., 660., Cmd::Hero(i));
        if on {
            p.glow(x, 400., 900., GOLD, 0.35);
        }
        ground_shadow(p, x, 596., 260., 1.);
        let mut f = figure(hero_sheet(c), x, 604., if on { 470. } else { 410. }, 1., g.now);
        f.tint = if on || over { WHITE } else { 0x8794a8 };
        if on {
            // A short show of what the hero does.
            scene(&mut f, true, g.t % 4.2, &[(-1., 0.1, Pose::Rest), (0.5, 0.16, Pose::Wind), (0.95, 0.06, Pose::Hit), (1.4, 0.24, Pose::Rest)]);
            f.glow = (GOLD, 0.6);
        }
        p.puppet(&f);
        p.whisper(x - 22., 652., 40., if on { GOLD } else { MILK }, 1., c.name());
        p.left(x + 58., 657., 18., GRAY, format!("{} HP", c.hp()));
        p.center(x, 691., 17.5, if on { 0xe9d9a8 } else { 0x9fabb3 }, ties[i]);
        p.center(x, 716., 17.5, MILK, lines[i]);
        for (j, s) in c.kit().into_iter().enumerate() {
            let sx = x - 42. + j as f32 * 84.;
            p.badge(skill_icon(s), sx, 766., 58., if on { WHITE } else { 0x98a0a8 });
            if p.inside(sx, 766., 64., 64.) {
                p.tip = Some((s.name().into(), format!("{} AP. {}", s.cost(), s.text())));
            }
        }
    }
    p.button(800., 842., 320., 80., "Descend", Cmd::Begin, true);
    p.button(130., 842., 170., 60., "Back", Cmd::Home, false);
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
        let next = match run.until() { 0 => "Tonight".to_string(), 1 => "One hunt".into(), n => format!("{n} hunts") };
        p.tip = Some((format!("Hunt {} of {HUNTS}, night {} of {NIGHTS}", run.hunt, run.night()), format!("{next} until {}.", if run.land() == 3 && run.hunt > 15 { "the White Hart" } else { "the next Elder" })));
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
    let lines = wrap(text, 62);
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
    p.slab(800., 752., 1180., 204.);
    p.rect(318., 752., 172., 172., 0x8f7446, 1.);
    p.pic(&format!("folk/{}-large", crate::village::FACES[i]), 318., 752., 166., 166., WHITE, 1.);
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
    // It is her own beast that sleeps on her coat.
    let cub = g.run().and_then(|r| r.tree.iter().find(|h| h.minas())).map_or("fox cub", |h| ["fox cub", "small shellback", "moth child", "boar piglet", "small toad", "small newt"][h.body as usize % 6]);
    leaf(p, g, picture, &format!("Mina's diary, {}", night.to_lowercase()), &text.replace("fox cub", cub));
}

// ---- choices

/// Three cards in a row, each with a picture, a name and a line or two.
#[expect(clippy::too_many_arguments)]
fn choice(p: &mut Canvas, g: &Game, i: usize, n: usize, cmd: Cmd, icon: &str, name: &str, lines: &[(&str, u32)]) {
    let x = 800. + (i as f32 - (n - 1) as f32 * 0.5) * 384.;
    let over = p.hit(x, 552., 346., 500., cmd);
    let y = 552. + (1. - span(g.t, 0.1 + i as f32 * 0.08, 0.3)) * 60. - if over { 8. } else { 0. };
    if over {
        p.glow(x, y, 740., GOLD, 0.25);
    }
    p.card(x, y, 346., 500., over);
    let low = -46.;
    p.badge(icon, x, y - 22. + low, 126., WHITE);
    p.title(x, y + 78. + low, 33., if over { GOLD } else { MILK }, name);
    let mut line = y + 122. + low;
    for &(text, c) in lines {
        line += p.prose(x, line, 20., c, 26, 0, text) as f32 * 26.4 + 12.;
    }
    if n > 1 {
        p.key(x - 132., y - 208., &(i + 1).to_string());
    }
}
/// What an Elder leaves behind: each of these gives and takes.
pub fn relic(p: &mut Canvas, g: &Game, all: &[Relic]) {
    p.backdrop("fields/wood", 0., 0x8c97ad);
    p.vignette(0.8);
    let a = span(g.t, 0., 0.35);
    p.glow(800., 330., 900., GOLD, 0.2 * a);
    p.badge("elder", 800., 108., 92., WHITE);
    p.whisper(800., 206., 46., GOLD, a, "The Elder leaves something behind");
    p.whisper(800., 254., 20., MILK, a, "Take one. It gives, and it takes.");
    for (i, r) in all.iter().enumerate() {
        let (gives, takes) = r.text();
        choice(p, g, i, all.len(), Cmd::Relic(i), relic_icon(*r), r.name(), &[(gives, MILK), (takes, CORAL)]);
    }
}
/// The picture of a boon.
pub fn boon_icon(b: Boon) -> &'static str {
    ["stride", "boon-second-wind", "boon-bulwark", "boon-landslide", "boon-daze", "boon-sleepwalk", "boon-domino", "boon-goad", "boon-rot", "boon-plague", "boon-wildfire", "boon-pyre"][b as usize]
}
pub fn cards(p: &mut Canvas, g: &Game, all: &[Card]) {
    let Some(run) = g.run() else { return };
    p.backdrop("fields/wood", 0., 0x8c97ad);
    p.vignette(0.8);
    let h = &run.hero;
    let a = span(g.t, 0., 0.35);
    p.glow(800., 330., 900., GOLD, 0.2 * a);
    portrait(p, h.class as usize, 800., 112., 168.);
    p.whisper(800., 232., 46., GOLD, a, format!("{} reaches level {}", h.class.name(), h.level));
    p.whisper(800., 276., 19., MILK, a, "1 more max HP, and one of these.");
    for (i, c) in all.iter().enumerate() {
        match c {
            Card::Boon(b) => choice(p, g, i, all.len(), Cmd::Card(i), boon_icon(*b), b.name(), &[(b.text(), MILK)]),
            Card::Skill(s) => {
                let from = BODIES.into_iter().find(|b| b.skill() == *s).map_or(String::new(), |b| format!("You learned this from the {}.", b.plural().to_lowercase()));
                choice(p, g, i, all.len(), Cmd::Card(i), skill_icon(*s), s.name(), &[(s.text(), MILK), (&from, GOLD)]);
            }
        }
    }
}
/// The Hart kneels, and Mina's question is yours.
pub fn mercy(p: &mut Canvas, g: &Game) {
    let Some(run) = g.run() else { return };
    p.backdrop("fields/end-dawn", 40., 0xb0b8c8);
    p.vignette(0.8);
    let (sheet, size) = wear(&run.hart(), p.art);
    ground_shadow(p, 800., 640., size, 1.);
    let mut f = figure(sheet, 800., 648., size * 1.5, -1., g.now);
    f.now = Pose::Down.frame(false);
    p.puppet(&f);
    p.glyph(Icon::Dot, 800., 130., 1500., 330., INK, 0.55);
    p.whisper(800., 96., 52., BONE, span(g.t, 0.1, 0.5), "The White Hart kneels");
    p.whisper(800., 154., 24., MILK, span(g.t, 0.6, 0.5), "It knows everything you did here, and it waits.");
    p.button(630., 800., 300., 80., "Let it live", Cmd::Judge(true), true);
    p.button(970., 800., 300., 80., "End it", Cmd::Judge(false), false);
}
pub fn goal_icon(g: Goal) -> &'static str {
    ["icons/goal-alpha", "icons/goal-lanterns", "icons/goal-stones", "icons/goal-cage", "icons/goal-elder", "icons/goal-hart"][g as usize]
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
            let x = 800. + (i as f32 - (n - 1) as f32 * 0.5) * 270.;
            let a = span(g.t, 1.4 + i as f32 * 0.45, 0.4);
            let (sheet, size) = wear(h, p.art);
            ground_shadow(p, x, 660., size, a);
            let mut f = figure(sheet, x, 668., size * 1.45, 1., g.now);
            f.fade = a;
            if i == n - 1 { f.glow = (CORAL, 0.6) }
            p.puppet(&f);
            p.whisper(x, 702., 23., BONE, a, &h.name);
            p.whisper(x, 729., 16., GRAY, a, rank(h));
            if i > 0 { p.arrow(x - 135., 600., 34., 0., BONE, a * 0.8) }
        }
    }
    // What the wood has learned from you, the most first.
    let mut ways: Vec<(i32, Way)> = WAYS.into_iter().map(|w| (run.lessons[w as usize], w)).filter(|l| l.0 > 0).collect();
    ways.sort_by_key(|l| (-l.0, l.1));
    for (i, (n, w)) in ways.iter().enumerate() {
        let x = 800. + (i as f32 - (ways.len() - 1) as f32 * 0.5) * 108.;
        crate::night::emblem(p, *w, x - 16., 764., 50., a);
        p.whisper_left(x + 14., 764., 24., BONE, a, n);
    }
    p.whisper(800., 804., 18., MILK, a, format!("Hunts {}     Kills {}     Falls {}     Level {}", run.hunt, run.kills, run.falls, run.hero.level));
    p.button(800., 852., 320., 76., "To the surface", Cmd::Home, true);
}

pub fn menu(p: &mut Canvas, g: &Game, m: Menu) {
    p.cover(0.72);
    let toggle = |on| if on { "on" } else { "off" };
    match m {
        Menu::Swap(i) => {
            let Some(run) = g.run() else { return };
            let learned = &run.hero.learned;
            p.card(800., 440., 700., 400., true);
            p.title(800., 300., 34., BONE, "Which one goes?");
            for (k, s) in learned.iter().enumerate() {
                let x = 800. + (k as f32 - (learned.len() - 1) as f32 * 0.5) * 190.;
                let over = p.hit(x, 430., 170., 180., Cmd::Swap(i, k));
                p.badge(skill_icon(*s), x, 410., if over { 112. } else { 100. }, WHITE);
                p.center(x, 490., 20., if over { GOLD } else { MILK }, s.name());
                if over { p.tip = Some((s.name().into(), s.text().into())) }
            }
            p.button(800., 580., 220., 62., "Back", Cmd::Close, false);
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
            p.card(800., 450., 900., 700., true);
            p.title(800., 162., 42., BONE, "How to play");
            let rows = [
                ("ui/gem", "You have 3 action points a turn. A step costs 1, a skill 1 or 2. Every kill gives 1 back."),
                ("ui/moon", "Red hexes are hit when you end your turn, whoever stands there. Push one of them in, and its friends do the work."),
                ("icons/swift", "The wood learns from every kill. A child is born that knows the answer to how the last one died."),
                ("icons/young", "Whoever you leave alive grows up, and has the children."),
                ("icons/shell", "Every trait has a weak spot. Hit it the right way, and it hurts twice as much."),
                ("ui/plate-dark", "You can go home whenever you like. Do what you came for, and you bring home the prize too."),
                ("goods/part-0", "What they leave behind, Orrin makes into things to wear. Three of a kind make a piece."),
                ("goods/amber", "Beasts in the den bring you something every night. One walks with you and lends your attack its trait."),
                ("icons/elder", "Every fifth hunt is an Elder's: the one that has lived longest, with the two best answers."),
                ("ui/skull", "The third fall is the last."),
            ];
            for (i, (icon, text)) in rows.into_iter().enumerate() {
                let y = 218. + i as f32 * 50.;
                p.pic(icon, 450., y, 42., 42., WHITE, 1.);
                let up = if wrap(text, 72).len() > 1 { 11.5 } else { 0. };
                p.prose(494., y - up, 17.5, MILK, 72, -1, text);
            }
            p.button(655., 740., 260., 66., "Good", Cmd::Close, true);
            p.button(945., 740., 260., 66., "Show me again", Cmd::Again, false);
        }
    }
}
