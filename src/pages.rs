//! Every page that isn't the board.
use crate::{battle::*, game::*, paint::*, show::*};
use crate::kit::*;
use nights_rules::*;

const CLASSES: [Class; 3] = [Class::Lal, Class::Boran, Class::Saye];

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
    p.left(116., 376., 23., GOLD, "What you spare comes back stronger.");
    let run = g.run().filter(|r| !matches!(r.stage, Stage::End(_)));
    let mut y = 484.;
    if let Some(r) = run {
        p.button(292., y, 360., 84., "Continue", Cmd::Resume, true);
        p.left(494., y - 12., 19., MILK, format!("{}, night {} of {NIGHTS}", r.hero.class.name(), r.night));
        let place = match &r.stage { Stage::Fight(f) => format!("In a valley: {}", f.board.goal.name()), Stage::Home => "At home".into(), _ => "On the way".into() };
        p.left(494., y + 13., 17., 0xb4c0c8, place);
        y += 98.;
    }
    p.button(292., y, 360., if run.is_some() { 70. } else { 84. }, "New winter", Cmd::Heroes, run.is_none());
    p.button(292., y + 92., 360., 70., "How to play", Cmd::Open(Menu::Help), false);
    p.button(292., y + 176., 360., 70., "Quit", Cmd::Quit, false);
    if g.save.best > 1 {
        let wins = if g.save.wins > 0 { format!("    Dawns seen: {}", g.save.wins) } else { String::new() };
        p.left(116., 868., 17., GRAY, format!("Farthest night: {}{wins}    Grove: {} of {BLOODS}", g.save.best, g.save.grove.len()));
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
    // Who comes along, from the Grove.
    let with = g.save.with.filter(|b| g.save.grove.contains(b));
    let over = p.button(1290., 842., 520., 72., "", Cmd::Grove, false);
    p.pic(&with.map_or("icons/grove".into(), portrait_of), 1080., 840., if with.is_some() { 78. } else { 50. }, if with.is_some() { 62. } else { 50. }, WHITE, 1.);
    p.left(1130., 831., 20., if over { GOLD } else { MILK }, with.map_or("The Grove".to_string(), |b| format!("{} comes along", blood_name(b))));
    let line = if g.save.grove.is_empty() { "Empty. Every blood you spare takes root.".to_string() } else { format!("{} of {BLOODS} bloods. {}", g.save.grove.len(), if with.is_some() { "Click to change." } else { "Click to take one along." }) };
    p.left(1130., 855., 15., GRAY, line);
    if g.save.coldest > 0 {
        let n = g.save.cold.min(g.save.coldest);
        p.button(430., 842., 370., 72., "", Cmd::Colder, false);
        p.badge("cold", 280., 840., 46., if n > 0 { WHITE } else { 0x6b7780 });
        p.left(316., 831., 20., if n > 0 { 0x9fd8ff } else { MILK }, if n > 0 { format!("Cold {n} of {}", g.save.coldest) } else { "No cold yet".into() });
        p.left(316., 855., 15., GRAY, if n > 0 { COLD[n - 1] } else { "Click for harder nights." });
        if n > 1 && p.inside(430., 842., 370., 72.) {
            p.tip = Some((format!("Cold {n}"), COLD[..n].join("\n")));
        }
    }
}

// ---- the family scene

/// When the child of the night stands there, and when the scene is told.
const BORN: f32 = 0.75;
const TOLD: f32 = 3.;
pub fn dusk_length(d: &Dusk) -> f32 {
    if d.born.is_empty() { 0. } else { TOLD }
}
/// The next moment worth seeing: nobody clicks past a birth.
pub fn next_beat(_: &Dusk, t: f32) -> f32 {
    if t < BORN { BORN } else { TOLD }
}
/// Sounds of the scene and when they are due.
pub fn dusk_cues(d: &Dusk) -> Vec<(f32, &'static str)> {
    if !d.born.is_empty() {
        return vec![(BORN + 0.78, "step"), (BORN + 1.85, "yelp"), (TOLD, "long-bell")];
    }
    let mut v = vec![(0.05, "step"), (0.3, "step")];
    // The bloom of the sound lies 0.9 s in.
    v.extend(evolved(d).enumerate().map(|(i, _)| (evolve_at(i) - 0.9, "evolve")));
    v
}
/// Hunters that came of age overnight.
fn evolved(d: &Dusk) -> impl Iterator<Item = u32> {
    d.grown.iter().filter(|g| g.1.stage() > g.0.stage()).map(|g| g.1.id)
}
fn evolve_at(i: usize) -> f32 {
    1.5 + 0.6 * i as f32
}
/// The two who will have a child: the ones you picked, or the likeliest pair.
pub fn parents(run: &Run, pair: (Option<u32>, Option<u32>)) -> Option<(Hunter, Hunter)> {
    let Stage::Dusk(d) = &run.stage else { return None };
    let a = pair.0.filter(|a| d.mothers.contains(a)).or(d.mothers.first().copied()).or(d.grown.first().map(|g| g.1.id))?;
    let mother = d.grown.iter().find(|g| g.1.id == a)?.1.clone();
    let all = run.fathers(a);
    let new = |h: &&Hunter| !d.mothers.is_empty() && child(&mother, h, 0).gift.is_some();
    let father = all.iter().find(|h| pair.1 == Some(h.id)).or(all.iter().find(new)).or(all.first())?.clone();
    Some((mother, father))
}
/// What Enter does here.
pub fn onward(g: &Game, d: &Dusk) -> Cmd {
    let Some(run) = g.run() else { return Cmd::Home };
    match () {
        _ if g.t < dusk_length(d) => Cmd::Next,
        _ if !d.born.is_empty() || d.grown.is_empty() => Cmd::Leave,
        _ if d.freed.is_some() => Cmd::Mate(None),
        _ => Cmd::Mate(Some(likely(run, d))),
    }
}
/// What most people would do with the child: a first beast walks along, the next ones go home while there are beds.
fn likely(run: &Run, d: &Dusk) -> Fate {
    match () {
        _ if d.mothers.is_empty() => Fate::Pack,
        _ if run.beast.is_none() => Fate::With,
        _ if run.home.full() => Fate::Pack,
        _ => Fate::Home,
    }
}
/// What the gifts of a beast at your side do for your own attack.
fn worth(c: Class, h: &Hunter) -> String {
    let own = c.kit()[0].name();
    let what = |g: Gift| ["costs 1 AP less", "blocks 3", "reaches farther", "hits harder", "poisons", "burns"][g as usize];
    let gifts: Vec<_> = h.gift.into_iter().chain(h.second).map(what).collect();
    if gifts.is_empty() { "It strikes where you send it.".into() } else { format!("Your {own} {}.", gifts.join(" and ")) }
}
/// What somebody would hand down.
fn gives(mother: &Hunter, h: &Hunter) -> String {
    match child(mother, h, 0).gift.filter(|g| Some(*g) != mother.gift) {
        Some(g) => format!("gives {}", ["speed", "a shell", "wings", "tusks", "venom", "fire"][g as usize]),
        None => "gives nothing new".into(),
    }
}
/// One of the pack on the ridge. Whoever came of age overnight changes before your eyes.
#[expect(clippy::too_many_arguments)]
fn stander(p: &mut Canvas, g: &Game, d: &Dusk, h: &Hunter, x: f32, y: f32, k: f32, face: f32, rim: Option<u32>) {
    let a = span(g.t, 0., 0.5);
    let old = d.grown.iter().find(|o| o.1.id == h.id && o.1.stage() > o.0.stage()).filter(|_| d.born.is_empty());
    let bloom = old.map_or(9., |_| g.t - evolve_at(evolved(d).position(|id| id == h.id).unwrap_or(0)));
    let (sheet, size) = wear(h, p.art);
    let size = size * k;
    let x = x - (1. - a) * 130. * face;
    ground_shadow(p, x, y, size * 0.62, a);
    if (-0.1..0.7).contains(&bloom) {
        let w = span(bloom, -0.1, 0.7);
        p.glow(x, y - size * 0.4, 700. * w, 0xffe2a0, 0.5 * (1. - w));
        p.piece(fx::WHIRL, x, y - 20., 200. + 420. * w, 150. + 240. * w, 0., WHITE, 1. - span(bloom, 0.35, 0.35));
        p.whisper(x, y - size - 8., 26., GOLD, 1. - span(bloom, 0.5, 0.2), "Evolved!");
    }
    let mut f = figure(sheet, x, y + 8., size, face, g.now);
    if let Some(c) = rim {
        f.glow = (c, 0.85);
    }
    if let Some(o) = old.filter(|_| bloom < 1.3) {
        let (was, small) = wear(&o.0, p.art);
        let new = (f.sheet.clone(), size);
        evolve(&mut f, (was, small * k), new, bloom);
    }
    if g.t < 0.5 {
        walk(&mut f, Some(h.body), 1.99 * a);
    }
    f.fade = a;
    p.puppet(&f);
}

/// You choose who has the night's one child, and see it before you do.
pub fn dusk(p: &mut Canvas, g: &Game, d: &Dusk) {
    let Some(run) = g.run() else { return };
    p.backdrop("fields/ridge", 0., 0xd4d8e6);
    p.vignette(0.6);
    trail(p, run, 44., 0);
    let a = span(g.t, 0., 0.4);
    if !d.born.is_empty() {
        return birth(p, g, run, d);
    }
    let Some((mother, father)) = parents(run, g.pair) else {
        p.whisper(800., 128., 44., BONE, a, "You left nobody alive");
        p.whisper(800., 176., 21., MILK, a, "Wild hunters move in tonight.");
        tidings(p, &d.news, 240., a);
        // Except the young one from the cage.
        if let Some(cub) = &d.freed {
            let (sheet, size) = wear(cub, p.art);
            ground_shadow(p, 800., 640., size * 1.1, a);
            let mut f = figure(sheet, 800., 648., size * 1.7, 1., g.now);
            (f.fade, f.glow) = (a, (BONE, 0.9));
            p.puppet(&f);
            p.whisper(800., 690., 27., GOLD, a, format!("{}, whom you set free", cub.name));
            p.whisper(800., 724., 18., MILK, a, worth(run.hero.class, cub));
            p.button(655., 806., 270., 74., "Take it along", Cmd::Take(cub.id), true);
            p.button(945., 806., 270., 74., "Let it go", Cmd::Leave, false);
            return;
        }
        p.button(800., 806., 320., 76., "Go on", Cmd::Leave, true);
        return;
    };
    let chosen = !d.mothers.is_empty();
    p.whisper(800., 120., 44., BONE, a, if chosen { "Whose child is born tonight?" } else { "They have a child tonight" });
    let line = match () {
        _ if d.fell => format!("You fell, and it is night {} now.", run.night),
        _ if chosen => "You spared, so you choose both parents.".into(),
        _ => "You spared nobody, so the pack chose.".to_string(),
    };
    p.whisper(800., 164., 20., if d.fell { CORAL } else { MILK }, a, line);
    tidings(p, &d.news, 226., span(g.t, 0.3, 0.5));
    // Left whoever gives the body, right whoever gives the gift.
    let mothers: Vec<Hunter> = d.grown.iter().map(|g| g.1.clone()).filter(|h| if chosen { d.mothers.contains(&h.id) } else { h.id == mother.id }).collect();
    let fathers: Vec<Hunter> = if chosen { run.fathers(mother.id) } else { vec![father.clone()] };
    for (left, all, on) in [(true, &mothers, &mother), (false, &fathers, &father)] {
        let rest: Vec<&Hunter> = all.iter().filter(|h| h.id != on.id).collect();
        let face = if left { 1. } else { -1. };
        // The others wait behind, in rows of two.
        for (i, h) in rest.iter().enumerate().rev() {
            let row = (i / 2) as f32;
            let (x, y) = (800. - face * (712. - 128. * (i % 2) as f32 - 40. * row), 640. - 92. * row);
            let over = p.hit(x, y - 40., 122., 128., if left { Cmd::Mother(h.id) } else { Cmd::Father(h.id) });
            let mine = run.beast.as_ref().is_some_and(|b| b.0.id == h.id);
            stander(p, g, d, h, x, y, 0.72, face, if over { Some(GOLD) } else if mine { Some(TEAL) } else { None });
            if row == 0. {
                p.whisper(x, y + 32., 18., if over { GOLD } else if mine { TEAL } else { MILK }, a, if d.stranger.as_ref().is_some_and(|s| s.id == h.id) { "A stranger" } else { &h.name });
            }
            if over {
                p.tip = Some((format!("{}, {}", h.name, title_of(h)), if left { "Gives the body.".into() } else { gives(&mother, h) }));
            }
        }
        let x = 800. - face * 318.;
        stander(p, g, d, on, x, 706., 1.42, face, Some(if run.beast.as_ref().is_some_and(|b| b.0.id == on.id) { TEAL } else { GOLD }));
        p.whisper(x, 744., 29., GOLD, a, if d.stranger.as_ref().is_some_and(|s| s.id == on.id) { "A stranger" } else { &on.name });
        p.whisper(x, 773., 18., MILK, a, if left { "gives the body".to_string() } else { gives(&mother, on) });
        if p.inside(x, 610., 230., 230.) {
            p.tip = Some((format!("{}, {}", on.name, title_of(on)), told(on)));
        }
    }
    // The child as it would be.
    let young = child(&mother, &father, run.next);
    let show = span(g.t, 0.35, 0.4);
    let (sheet, size) = wear(&young, p.art);
    let size = size * 1.3;
    let bob = (g.now * 1.4).sin() * 5.;
    p.glow(800., 480., 560., 0xfff0cf, 0.4 * show);
    let mut f = figure(sheet, 800., 566. + bob, size, 1., g.now);
    (f.fade, f.glow) = (0.94 * show, (BONE, 0.9));
    p.puppet(&f);
    let kind = blood_name(young.blood());
    let gifts: Vec<Gift> = young.gift.into_iter().chain(young.second).collect();
    let line = if d.freed.is_none() { worth(run.hero.class, &young) } else { "Born tonight".into() };
    let wide = line.len() as f32 * 8.9;
    p.rect(800., 640., (wide + 40. + 29. * gifts.len() as f32).max(330.), 92., INK, 0.8 * show);
    p.whisper(800., 618., 27., BONE, show, kind);
    for (i, &x) in gifts.iter().enumerate() {
        p.badge(gift_icon(x), 800. - wide * 0.5 - 4. - 29. * (gifts.len() - 1 - i) as f32, 657., 26., WHITE);
    }
    p.whisper(800. + if gifts.is_empty() { 0. } else { 15. }, 657., 18., GOLD, show, line);
    // What becomes of it.
    if d.freed.is_some() {
        p.button(800., 812., 300., 74., "Let it be born", Cmd::Mate(None), true);
    } else if d.mothers.is_empty() {
        p.button(800., 812., 300., 74., "Go on", Cmd::Mate(Some(Fate::Pack)), true);
        p.whisper(800., 866., 16., GRAY, a, "It runs with the pack.");
    } else {
        // Two things you can do with it, the likelier one in gold.
        let first = likely(run, d);
        let home = if run.home.full() { (Fate::Pack, "Let it run", "No bed is free. It joins the pack.".to_string()) } else { (Fate::Home, "It goes home", "To the Den, for errands.".to_string()) };
        let with = (Fate::With, "It walks with you", run.beast.as_ref().map_or("It fights at your side.".into(), |b| if run.home.full() { format!("{} waits below for you.", b.0.name) } else { format!("{} goes home.", b.0.name) }));
        for (x, (fate, label, what)) in [(640., home), (960., with)] {
            p.button(x, 829., 290., 70., label, Cmd::Mate(Some(fate)), fate == first);
            p.whisper(x, 879., 16., GRAY, a, what);
        }
    }
}
/// It is there: a flash, first steps, and then the whole brood.
fn birth(p: &mut Canvas, g: &Game, run: &Run, d: &Dusk) {
    let (t, child) = (g.t, &d.born[0]);
    let told = t >= TOLD;
    if !told {
        p.hot = Some(Cmd::Next);
    }
    let birth = t - BORN;
    let find = |id: u32| run.tree.iter().find(|h| h.id == id);
    let up = span(t, TOLD - 0.5, 0.45);
    // Its parents step back once it stands on its own feet.
    if let Some((a, b)) = child.parents {
        for (id, x, face) in [(a, 420., 1.), (b, 1180., -1.)] {
            let Some(h) = find(id).or(d.stranger.as_ref().filter(|s| s.id == id)) else { continue };
            let (sheet, size) = wear(h, p.art);
            // They come together over the light, bow to what lies there, jump when it falls and step back at last.
            let near = span(t, 0., BORN - 0.15);
            let back = span(t, TOLD - 0.6, 0.55);
            let (x, fade) = (x - face * 90. * (1. - near) + face * 24. * near - face * 90. * back, 1. - up);
            ground_shadow(p, x, 700., size, fade);
            let mut f = figure(sheet, x, 708., size * 1.42, face, g.now);
            let late = if face > 0. { 0. } else { 0.07 };
            scene(&mut f, false, birth - late, &[(-9., 0.1, Pose::Rest), (-0.1, 0.5, Pose::Wind), (0.78, 0.1, Pose::Rest), (1.9, 0.16, Pose::Call), (2.4, 0.2, Pose::Rest)]);
            let fright = ((birth - late - 0.78) / 0.26).clamp(0., 1.);
            f.y -= (fright * 3.14).sin() * 20.;
            f.squash = thump(birth - late - 1.04, 0.1);
            f.look = -0.3 * near * (1. - span(birth, 1.8, 0.2));
            if near < 1. {
                walk(&mut f, Some(h.body), 1.99 * near);
            } else if back > 0. && back < 1. {
                walk(&mut f, Some(h.body), 1.99 * (1. - back));
            }
            (f.fade, f.glow) = (fade, (BONE, 0.7 * span(t, 0., 0.3)));
            p.puppet(&f);
            for i in 0..9 {
                // A trail of light that arcs from each parent to the middle.
                let k = (span(t, 0.1, BORN - 0.1) - i as f32 * 0.05).max(0.);
                p.glow(x + (800. - x) * k, 590. - (k * 3.14).sin() * 130., 74. - i as f32 * 6., BONE, (0.9 - i as f32 * 0.09) * (1. - span(birth, 0., 0.4)));
            }
        }
    }
    let y = 640. - 60. * up;
    if birth > 0. {
        let k = span(birth, 0., 0.4);
        let burst = (birth / 0.7).min(1.);
        p.glow(800., y - 90., 800. * k, 0xfff0cf, 0.55 * (1. - 0.5 * burst));
        p.glyph(Icon::Halo, 800., y - 60., 720. * burst, 420. * burst, BONE, 1. - burst);
        let (sheet, size) = wear(child, p.art);
        // Curled up in the light; it tries to stand, falls on its face, stands, shakes itself, walks to one of them and calls.
        let gone = (span(birth, 1.32, 0.42) - span(birth, 2.2, 0.35)) * 74.;
        ground_shadow(p, 800. - gone, y, size * 1.1, k);
        let mut f = figure(sheet, 800. - gone, y + 8., size * (1.15 + 0.6 * up) * (0.45 + 0.55 * k), -1., g.now);
        f.flash = (BONE, 1. - span(birth, 0.1, 0.5));
        f.glow = (BONE, 0.9);
        scene(&mut f, false, birth, &[(-9., 0.1, Pose::Down), (0.42, 0.22, Pose::Rest), (0.7, 0.1, Pose::Down), (1.02, 0.2, Pose::Rest), (1.85, 0.14, Pose::Call), (2.15, 0.16, Pose::Rest)]);
        f.lean = (birth * 23.).sin() * 0.09 * span(birth, 0.45, 0.1) * (1. - span(birth, 0.64, 0.08));
        f.squash = thump(birth, 0.14) * thump(birth - 0.79, 0.2) * thump(birth - 1.2, 0.08);
        f.drag = vec2((birth * 46.).sin() * 70. * span(birth, 1.16, 0.05) * (1. - span(birth, 1.28, 0.06)), 0.);
        if (1.32..1.74).contains(&birth) {
            walk(&mut f, Some(child.body), 1.99 * span(birth, 1.32, 0.42));
        } else if (2.2..2.55).contains(&birth) {
            f.face = 1.;
            walk(&mut f, Some(child.body), 0.99 * span(birth, 2.2, 0.35));
        }
        f.look = 0.35 * span(birth, 0.5, 0.2) * (1. - span(birth, 0.7, 0.05)) + 0.2 * span(birth, 1.3, 0.2);
        p.puppet(&f);
    }
    let a = span(birth, 0.25, 0.35);
    p.whisper(800., 128., 48., BONE, a, &child.name);
    let line = match g.fate {
        Some(Fate::With) => ("walks with you now", TEAL),
        Some(Fate::Home) => ("goes home to the Den", GOLD),
        Some(Fate::Pack) => ("runs with the pack", MILK),
        None => ("is born", MILK),
    };
    p.whisper(800., 176., 23., line.1, a, format!("{} {}", blood_name(child.blood()), line.0));
    if !told {
        return;
    }
    let first = &d.freed;
    if g.fate.is_none() && let Some(cub) = first {
        // Two young ones, and room for one at your side.
        for (h, x) in [(cub, 545.), (child, 1055.)] {
            p.button(x, 700., 330., 70., &format!("Take {} along", h.name), Cmd::Take(h.id), false);
            p.whisper(x, 750., 17., GOLD, 1., worth(run.hero.class, h));
        }
        let (sheet, size) = wear(cub, p.art);
        ground_shadow(p, 420., y, size, 1.);
        p.puppet(&figure(sheet, 420., y + 8., size * 1.5, 1., g.now));
        p.whisper(420., y - size * 1.4, 24., BONE, 1., format!("{}, whom you set free", cub.name));
        p.button(800., 842., 300., 66., if run.home.full() { "Let both go" } else { "Both go home" }, Cmd::Leave, false);
        return;
    }
    let brood: Vec<Hunter> = d.pack.iter().filter(|h| !matches!(g.fate, Some(Fate::With | Fate::Home)) || h.id != child.id).cloned().collect();
    pack(p, g, &brood, vec2(800., 738.), 0.66, t - TOLD);
    p.whisper(800., 791., 18., GRAY, 1., brood_name(run));
    p.button(800., 846., 300., 66., "Go on", Cmd::Leave, true);
}
/// Whose pack this is by now.
fn brood_name(run: &Run) -> String {
    run.heir().or(run.old.first().cloned()).map_or("The pack".into(), |h| format!("{}'s brood", h.name))
}
/// Three cards in a row, each with a picture, a name and a line or two.
#[expect(clippy::too_many_arguments)]
fn choice(p: &mut Canvas, g: &Game, i: usize, n: usize, cmd: Cmd, icon: &str, name: &str, lines: &[(&str, u32)], face: Option<(&Hunter, &str)>) {
    let x = 800. + (i as f32 - (n - 1) as f32 * 0.5) * 384.;
    let over = p.hit(x, 552., 346., 500., cmd);
    let y = 552. + (1. - span(g.t, 0.1 + i as f32 * 0.08, 0.3)) * 60. - if over { 8. } else { 0. };
    if over {
        p.glow(x, y, 740., GOLD, 0.25);
    }
    p.card(x, y, 346., 500., over);
    let low = if face.is_some() { 0. } else { -46. };
    if let Some((h, whose)) = face {
        // Whose blood this is.
        let (sheet, _) = wear(h, p.art);
        p.glow(x, y - 170., 230., BONE, 0.16);
        p.puppet(&figure(sheet, x, y - 126., 108., if i == 0 { 1. } else { -1. }, g.now));
        p.center(x, y - 104., 17., GRAY, whose);
    }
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
    p.backdrop("fields/ridge", 0., 0x8c97ad);
    p.vignette(0.8);
    let a = span(g.t, 0., 0.35);
    p.glow(800., 330., 900., GOLD, 0.2 * a);
    p.badge("elder", 800., 108., 92., WHITE);
    p.whisper(800., 206., 46., GOLD, a, "The Elder leaves something behind");
    p.whisper(800., 254., 20., MILK, a, "Take one. It gives, and it takes.");
    for (i, r) in all.iter().enumerate() {
        let (gives, takes) = r.text();
        choice(p, g, i, all.len(), Cmd::Relic(i), relic_icon(*r), r.name(), &[(gives, MILK), (takes, CORAL)], None);
    }
}
/// What is new since the last page, in one row: bloods, what the Grove turned up, what a tale gave you.
fn tidings(p: &mut Canvas, news: &[News], y: f32, a: f32) {
    let wide = |n: &News| if matches!(n, News::Got(_) | News::Learned(_)) { 400. } else { 220. };
    let mut x = 800. - news.iter().map(wide).sum::<f32>() * 0.5;
    for n in news {
        let (name, line, c, tip) = match *n {
            News::Blood(b) => {
                p.glow(x + 38., y + 1., 90., BONE, 0.4 * a);
                p.pic(&portrait_of(b), x + 38., y - 5., 70., 56., WHITE, a);
                (blood_name(b), "New in the Grove".to_string(), BONE, None)
            }
            News::Got(f) => {
                p.badge(relic_icon(f), x + 34., y, 54. * a, WHITE);
                (format!("You got {}", f.name()), f.text().0.into(), GOLD, None)
            }
            News::Learned(k) => {
                p.badge(skill_icon(k.skill), x + 34., y, 54. * a, WHITE);
                (format!("You learned {}", k.skill.name()), k.skill.text().into(), GOLD, Some(k.gift.map_or(String::new(), |g| format!("{}: {}", g.name(), g.graft()))))
            }
        };
        p.whisper_left(x + 72., y - 10., 16., c, a, &name);
        p.whisper_left(x + 72., y + 10., 13., GRAY, a, line);
        if let Some(text) = tip.filter(|t| !t.is_empty() && p.inside(x + wide(n) * 0.5, y, wide(n) - 10., 50.)) {
            p.tip = Some((name, text));
        }
        x += wide(n);
    }
}
/// Everything about a hunter that a row has no room for.
pub fn told(h: &Hunter) -> String {
    let mut text = format!("{}.{}", title_of(h), if h.felled > 0 { " It brought you down." } else if h.parents.is_some() { " Born of hunters you let live." } else if h.known { " You let it live." } else { "" });
    for g in h.gift.into_iter().chain(h.second) {
        text += &format!(" {}: {}", g.name(), g.text());
    }
    if h.stage() > 0 {
        text += &format!("\n{}", h.body.threat());
    }
    text
}
/// Level and gifts of a hunter in one small row.
pub fn gifts(p: &mut Canvas, h: &Hunter, x: f32, y: f32, s: f32) {
    let n = h.gift.iter().chain(&h.second).count() as f32;
    let x = x - n * s * 0.65;
    p.glyph(Icon::Dot, x, y, s * 1.25, s * 1.25, if h.family() { BONE } else { 0x2b4048 }, 1.);
    p.cap(x, y, s * 0.68, if h.family() { INK } else { MILK }, h.level);
    for (i, gift) in h.gift.into_iter().chain(h.second).enumerate() {
        p.badge(gift_icon(gift), x + s * 1.3 * (i + 1) as f32, y, s * 1.1, WHITE);
    }
}
/// The pack in a row, each with its level and gift.
pub fn pack(p: &mut Canvas, g: &Game, pack: &[Hunter], mid: Vec2, k: f32, t: f32) {
    let (n, y) = (pack.len(), mid.y);
    let gap = (165. * k).min(960. / n as f32);
    for (i, h) in pack.iter().enumerate() {
        let x = mid.x + (i as f32 - (n - 1) as f32 * 0.5) * gap;
        let a = span(t, 0.05 * i as f32, 0.4);
        let (sheet, size) = wear(h, p.art);
        ground_shadow(p, x, y, size * k * 0.62, a);
        let mut f = figure(sheet, x + (1. - a) * 70., y + 6. * k, size * k, -1., g.now);
        f.fade = a;
        if a < 1. {
            walk(&mut f, Some(h.body), 0.99 * a);
        }
        if h.felled > 0 {
            f.glow = (CORAL, 0.7);
        } else if h.family() {
            f.glow = (BONE, 0.6);
        }
        p.puppet(&f);
        if a > 0.5 {
            gifts(p, h, x, y + 14. + 16. * k, 13. + 9. * k);
        }
        if p.inside(x, y - size * k * 0.35 + 20. * k, gap * 0.9, size * k + 60. * k) {
            p.tip = Some((h.name.clone(), told(h)));
        }
    }
}
/// All forty nights on one line: how far you are, and who waits where. `ahead` nights light up.
pub fn trail(p: &mut Canvas, run: &Run, y: f32, ahead: i32) {
    let at = |n: i32| 800. + (n as f32 - 20.5) * 30.;
    p.rect(800., y, 1256., 26., INK, 0.5);
    p.line(vec2(at(1), y), vec2(at(NIGHTS), y), 2., 0x4a5a66, 0.8);
    p.line(vec2(at(1), y), vec2(at(run.night), y), 4., GOLD, 0.8);
    for n in 1..=NIGHTS {
        if n % REGION == 0 {
            let past = n / REGION <= run.elders;
            if n == NIGHTS {
                p.glow(at(n), y, 90., GOLD, 0.4);
                p.pic("props/crown", at(n), y - 2., 50., 34., WHITE, 1.);
            } else {
                let heir = run.heir().filter(|_| n == run.eve());
                p.badge("elder", at(n), y, 36., if past || heir.is_some() { 0x59636b } else { WHITE });
                if let Some(h) = heir {
                    // The first one you spared here waits for you.
                    let (sheet, _) = wear(&h, p.art);
                    p.glow(at(n), y, 120., GOLD, 0.4);
                    p.puppet(&figure(sheet, at(n), y + 27., 82., -1., 0.));
                    p.pic("props/crown", at(n), y - 26., 32., 21., WHITE, 1.);
                }
            }
            if n == NIGHTS {
                for (i, h) in run.old.iter().enumerate() {
                    let (sheet, _) = wear(h, p.art);
                    p.puppet(&figure(sheet, at(n) - 44. + 44. * i as f32, y + 60., 52., -1., 0.));
                }
            }
            if p.inside(at(n), y, 44., 44.) {
                p.tip = Some(if n == NIGHTS { ("Night 40".into(), if run.old.is_empty() { "The White Hart. Elders you spare will stand with it.".into() } else { format!("The White Hart, and with it {}.", run.old.iter().map(|h| h.name.as_str()).collect::<Vec<_>>().join(", ")) }) } else { (format!("Night {n}"), run.heir().filter(|_| n == run.eve()).map_or("An Elder waits. The first hunter you spare here becomes it.".into(), |h| format!("{} waits here as the Elder. You spared it first.", h.name))) });
            }
        } else if (run.night + 1..=run.night + ahead).contains(&n) {
            p.glyph(Icon::Dot, at(n), y, 13., 13., GOLD, 1.);
        } else if n != run.night {
            p.glyph(Icon::Dot, at(n), y, 6., 6., if n < run.night { GOLD } else { 0x8a98a0 }, 0.9);
        }
    }
    if run.night < NIGHTS {
        p.pic("ui/moon", at(run.night), y, 30., 30., WHITE, 1.);
    }
}
pub fn blood_name(b: Blood) -> String {
    let body = b.0.name().split(' ').next_back().unwrap_or("hunter").to_lowercase();
    match b.1 {
        Some(g) => format!("{} {body}", ["Swift", "Armored", "Winged", "Tusked", "Venomous", "Burning"][g as usize]),
        None => b.0.name().to_string(),
    }
}
/// The small painting of a blood in the Grove.
pub fn portrait_of(b: Blood) -> String {
    let body = ["fox", "shell", "moth", "boar", "toad", "newt", "hart"][b.0 as usize];
    format!("grove/{body}-{}", b.1.map_or("1", |g| ["swift", "shell", "wings", "tusks", "venom", "ember"][g as usize]))
}
pub fn boon_icon(b: Boon) -> &'static str {
    [
        "stride", "boon-feint", "boon-second-wind", "boon-bulwark", "boon-thorn-hide", "boon-landslide", "boon-daze", "boon-nightmare", "boon-sleepwalk",
        "avalanche", "boon-domino", "boon-goad", "boon-rot", "boon-plague", "boon-fever", "boon-cinder-trail", "boon-wildfire", "boon-pyre",
    ][b as usize]
}
/// How many bloods there are: every body plain and with each gift but its own.
const BLOODS: usize = 36;

/// Every blood you have ever spared. One of them can set out with you.
pub fn grove(p: &mut Canvas, g: &Game) {
    p.backdrop("fields/grove", 0., 0x8f9bb0);
    p.vignette(0.7);
    let s = &g.save;
    p.whisper(800., 58., 46., BONE, 1., "The Grove");
    p.whisper(800., 104., 19., MILK, 1., if s.grove.is_empty() { "Every blood you spare takes root here, and stays." } else { "Click one and it sets out with you next time." });
    for (row, body) in BODIES.into_iter().enumerate() {
        let kinds = std::iter::once(None).chain(GIFTS.into_iter().filter(|&x| x != body.gift()).map(Some));
        for (col, gift) in kinds.enumerate() {
            let blood = (body, gift);
            let (x, y) = (430. + col as f32 * 148., 188. + row as f32 * 106.);
            let have = s.grove.contains(&blood);
            let on = have && s.with == Some(blood);
            let over = if have { p.hit(x, y, 142., 100., Cmd::With(blood)) } else { p.inside(x, y, 142., 100.) };
            p.rect(x, y, 142., 100., if on { 0x1d4a4a } else { 0x0a151c }, if have { 0.78 } else { 0.5 });
            if on || over && have {
                p.glow(x, y, 210., if on { TEAL } else { GOLD }, 0.3);
            }
            p.pic(&portrait_of(blood), x, y - 2., 122., 98., if have { WHITE } else { 0x0c161d }, if have { 1. } else { 0.85 });
            if let Some(gift) = gift {
                p.badge(gift_icon(gift), x + 54., y + 34., 25., if have { WHITE } else { 0x46525a });
            }
            if on {
                p.line(vec2(x - 71., y + 49.), vec2(x + 71., y + 49.), 3., TEAL, 1.);
            }
            if over {
                p.tip = Some((blood_name(blood), match gift {
                    _ if !have => "Spare one like this and it takes root here.".into(),
                    Some(gift) => format!("{} {}", body.threat(), gift.text()),
                    None => body.threat().to_string(),
                }));
            }
        }
    }
    p.button(150., 846., 190., 62., "Back", g.way_out, false);
    if !s.stones.is_empty() { p.button(800., 846., 240., 66., "The stones", Cmd::Stones, true); }
    // What a fuller Grove turns up.
    let n = s.grove.len();
    p.whisper(1462., 142., 30., GOLD, 1., format!("{n} of {BLOODS}"));
    for (row, body) in BODIES.into_iter().enumerate() {
        // Three of a body open its last boon.
        let b = BOONS[body.gift() as usize * 3 + 2];
        let (x, y, open) = (1338., 188. + row as f32 * 106., boon_open(&s.grove, b));
        let have = s.grove.iter().filter(|g| g.0 == body).count();
        p.badge(boon_icon(b), x, y - 8., 58., if open { WHITE } else { 0x3a464e });
        p.center(x, y + 34., 14., if open { GOLD } else { GRAY }, if open { b.name().to_string() } else { format!("{have} of {ROW}") });
        if p.inside(x, y, 80., 96.) {
            p.tip = Some((b.name().into(), format!("{}{}", b.text(), if open { "" } else { "\nSpare three kinds of this body to open it." })));
        }
    }
    for (i, &(at, r)) in FINDS.iter().enumerate() {
        let (x, y, open) = (1462., 208. + i as f32 * 118., n >= at);
        p.badge(relic_icon(r), x, y, 64., if open { WHITE } else { 0x3a464e });
        p.center(x, y + 46., 14., if open { GOLD } else { GRAY }, if open { r.name().to_string() } else { format!("at {at} bloods") });
        if p.inside(x, y, 90., 110.) {
            p.tip = Some((r.name().into(), format!("{}\n{}{}", r.text().0, r.text().1, if open { "\nElders may leave it behind." } else { "" })));
        }
    }
}

/// Something beside the road, and the two ways it can end.
pub fn tale(p: &mut Canvas, g: &Game, t: Tale) {
    let Some(run) = g.run() else { return };
    p.backdrop("fields/roads", 0., 0x7c8798);
    p.vignette(0.8);
    let a = span(g.t, 0., 0.4);
    p.rect(800., 282., 652., 424., 0x8f7446, 0.9 * a);
    p.stamp(&format!("icons/tale-{}", ["well", "snare", "truce", "cloak", "mirror", "root"][t as usize]), None, 800., 282., 642., 414., 0., WHITE, a);
    p.whisper(800., 540., 44., BONE, a, t.name());
    p.whisper(800., 588., 21., MILK, span(g.t, 0.2, 0.4), t.text());
    for (i, (name, what)) in t.ways().into_iter().enumerate() {
        let (x, y) = (570. + i as f32 * 460., 716.);
        let open = t.open(run, i);
        let over = open && p.hit(x, y, 430., 150., Cmd::Tale(i));
        let y = y - if over { 5. } else { 0. };
        if over {
            p.glow(x, y, 560., GOLD, 0.25);
        }
        p.card(x, y, 430., 150., over);
        p.title(x, y - 26., 29., if !open { FAINT } else if over { GOLD } else { MILK }, name);
        p.center(x, y + 24., 18., if open { MILK } else { GRAY }, t.shut(run, i).unwrap_or(what));
        if open {
            p.key(x - 186., y - 48., &(i + 1).to_string());
        }
    }
    p.whisper(800., 850., 17., GRAY, 1., format!("{} HP {}/{}     Night {} of {NIGHTS}", run.hero.class.name(), run.hero.hp, run.hero.max_hp, run.night));
}
fn title_of(h: &Hunter) -> String {
    crate::battle::title(h)
}

pub fn boon(p: &mut Canvas, g: &Game, b: &[Boon]) {
    let Some(run) = g.run() else { return };
    p.backdrop("fields/ridge", 0., 0x8c97ad);
    p.vignette(0.8);
    let h = &run.hero;
    let a = span(g.t, 0., 0.35);
    p.glow(800., 330., 900., GOLD, 0.2 * a);
    portrait(p, h.class as usize, 800., 112., 168.);
    p.whisper(800., 232., 46., GOLD, a, format!("{} reaches level {}", h.class.name(), h.level + 1));
    p.whisper(800., 276., 19., MILK, a, format!("+{} max HP     +1 damage", if h.has(Relic::Mirror) { 2 } else { 4 }));
    for (i, k) in b.iter().enumerate() {
        let blood = k.blood();
        let from = run.givers.iter().find(|h| h.body.gift() == blood || h.has(blood));
        let whose = from.map_or(String::new(), |h| format!("{}'s blood", h.name));
        choice(p, g, i, b.len(), Cmd::Boon(i), boon_icon(*k), k.name(), &[(k.text(), MILK)], from.map(|h| (h, whose.as_str())));
    }
}
/// Two words for what you have become, once you carry three boons.
pub fn epithet(h: &Hero) -> Option<String> {
    if h.boons.len() < 3 {
        return None;
    }
    let mut count: Vec<(usize, Gift)> = GIFTS.into_iter().map(|g| (h.boons.iter().filter(|b| b.blood() == g).count(), g)).collect();
    count.sort_by_key(|c| std::cmp::Reverse(c.0));
    let first = count[0].1;
    let second = if count[1].0 > 0 { count[1].1 } else { first };
    Some(format!("{} {}", ["Swift", "Armored", "Dreaming", "Tusked", "Venomous", "Burning"][second as usize], ["Runner", "Wall", "Sleeper", "Breaker", "Plague", "Pyre"][first as usize]))
}

pub fn goal_icon(g: Goal) -> &'static str {
    ["icons/goal-seed", "icons/goal-lanterns", "icons/goal-fire", "icons/goal-stones", "icons/goal-flight", "icons/goal-cage", "icons/goal-alpha", "icons/goal-elder", "icons/goal-hart"][g as usize]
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
        let line = lineage(&run.tree, k);
        let known = line.len() > 1 || k.family();
        p.whisper(x, 206., 25., CORAL, a, if known { format!("You let {} live. This is what came of it.", line[0].name) } else { format!("{} was too strong for you.", k.name) });
        let n = line.len();
        for (i, h) in line.iter().enumerate() {
            let x = 800. + (i as f32 - (n - 1) as f32 * 0.5) * 270.;
            let a = span(g.t, 1.4 + i as f32 * 0.45, 0.4);
            let (sheet, size) = wear(h, p.art);
            ground_shadow(p, x, 660., size, a);
            let mut f = figure(sheet, x, 668., size * 1.45, 1., g.now);
            f.fade = a;
            if i == n - 1 {
                f.glow = (CORAL, 0.6);
            }
            p.puppet(&f);
            p.whisper(x, 702., 23., BONE, a, &h.name);
            p.whisper(x, 729., 16., GRAY, a, title_of(h));
            if i > 0 {
                p.arrow(x - 135., 600., 34., 0., BONE, a * 0.8);
            }
        }
    }
    let new = run.grove.len() - run.roots.min(run.grove.len());
    p.whisper(800., 754., 20., BONE, a, if new > 0 { format!("{new} new in the Grove, {} of {BLOODS}", run.grove.len()) } else { format!("The Grove: {} of {BLOODS}", run.grove.len()) });
    p.whisper(800., 784., 18., MILK, a, format!("{}Valleys {}     Falls {}     Finished {}     Spared {}     Level {}     Diary {} of {}", epithet(&run.hero).map_or(String::new(), |e| format!("{e}     ")), run.valleys, run.falls, run.finished, run.spared, run.hero.level, run.pages, PAGES.len()));
    p.button(800., 842., 320., 76., "To the surface", Cmd::Stones, true);
}

pub fn menu(p: &mut Canvas, g: &Game, m: Menu) {
    p.cover(0.72);
    let toggle = |on| if on { "on" } else { "off" };
    match m {
        Menu::Talk(_) => {}
        Menu::Bag => crate::village::bag(p, g),
        Menu::House(h) => crate::village::house(p, g, h),
        Menu::Life(id) => crate::life::book(p, g, id),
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
            p.prose(800., 394., 20., MILK, 40, 0, "This winter will be lost, and the village with it. The Grove stays, and people remember.");
            p.button(670., 510., 230., 68., "Keep it", Cmd::Close, true);
            p.button(930., 510., 230., 68., "Start over", Cmd::Heroes, false);
        }
        Menu::Help => {
            p.card(800., 450., 900., 700., true);
            p.title(800., 162., 42., BONE, "How to play");
            let rows = [
                ("ui/gem", "You have 4 action points a turn. A step costs 1, a skill 1 or 2. Leaving a hunter's side costs 1 more."),
                ("ui/moon", "Red hexes are hit when you end your turn. Whoever stands there takes it: you or another hunter."),
                ("icons/hammer", "Red hexes belong to their hunter. Push it, throw it or trade places, and they move along."),
                ("icons/young", "What eats, grows. A hunter that strikes a moon-hare evolves on the spot. Rest on End turn to see what comes."),
                ("ui/ring", "A golden ring means off balance: crashed, stunned or hit by another hunter. Your next hit counts double."),
                ("ui/skull", "Finish a beaten hunter for XP. Its line ends."),
                ("ui/sprout", "Spare it to learn its skill. At dusk you choose who it has a child with, and the child is yours."),
                ("goods/home", "Beasts in the Den run errands while you are below. The better one fits, the better its chance."),
                ("ui/heart", "Come home together, or pet a beast, and it grows a heart. At three it takes a blow for you, once a trip."),
                ("goods/chest", "On a trip you carry a sack. If you fall it is lost, and a hunter takes the best piece. You may go home after any stop."),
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_line_runs_from_the_first_ancestor_down() {
        let mut dice = Dice(1);
        let mut next = 0;
        let mut tree: Vec<Hunter> = (0..4).map(|_| wild(1, &mut next, &mut dice, &BODIES)).collect();
        tree[2].parents = Some((0, 1));
        tree[3].parents = Some((2, 1));
        let ids: Vec<_> = lineage(&tree, &tree[3]).iter().map(|h| h.id).collect();
        assert_eq!(ids, [0, 2, 3]);
    }
}
