//! The story, the village, and everything between two fights.
use crate::{battle::*, game::*, life, pages::*, paint::*, show::*};
use crate::kit::*;
use nights_rules::*;

/// Where you are in the village.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Place {
    #[default]
    Village,
    Den,
    Market,
    Forge,
    Ways,
}
const BLOOD: [&str; 6] = ["fox", "shell", "moth", "boar", "toad", "newt"];
pub const FACES: [&str; 4] = ["edda", "orrin", "tamsin", "bly"];
const LAND_ART: [&str; 4] = ["hollow", "grotto", "frost", "brink"];

// ---- small things that come back on many pages

pub fn tool_pic(t: Tool) -> String {
    format!("goods/{}", ["cake", "salt", "smoke", "firepot", "bait", "oil"][t as usize])
}
fn gear_pic(i: &Item) -> String {
    format!("gear/{}-{}", BLOOD[i.blood as usize], ["hand", "coat", "charm"][i.slot as usize])
}
/// The more a piece can do, the brighter its frame.
fn frame(i: &Item) -> u32 {
    [0x8f7446, 0x8f7446, TEAL, GOLD, 0xff9a4a][i.lines.len().min(4)]
}
/// A piece of gear, `h` high.
pub fn piece(p: &mut Canvas, i: &Item, x: f32, y: f32, h: f32, c: u32) {
    let w = h * 0.75;
    p.rect(x, y, w + 7., h + 7., 0x05090d, 1.);
    p.rect(x, y, w + 4., h + 4., frame(i), 1.);
    p.pic(&gear_pic(i), x, y, w, h, c, 1.);
}
pub fn good(p: &mut Canvas, g: &Good, x: f32, y: f32, h: f32, c: u32) {
    let name = match g {
        Good::Item(i) => return piece(p, i, x, y, h, c),
        Good::Tool(t) => tool_pic(*t),
        Good::Part(g) => format!("goods/part-{}", *g as usize),
    };
    tile(p, &name, x, y, h * 0.88, c);
}
fn tile(p: &mut Canvas, name: &str, x: f32, y: f32, s: f32, c: u32) {
    p.rect(x, y, s + 6., s + 6., 0x05090d, 1.);
    p.rect(x, y, s + 3., s + 3., 0x8f7446, 1.);
    p.pic(name, x, y, s, s, c, 1.);
}
/// What a piece does, what it would do for you, and where it has been.
pub fn about(run: &Run, i: &Item, worn: bool) -> (String, String) {
    let list = |i: &Item| i.lines.iter().map(|l| l.0.text(l.1)).collect::<Vec<_>>().join("\n");
    let mut v = list(i);
    let kin = run.hero.worn.iter().enumerate().filter(|(s, w)| *s != i.slot as usize && w.as_ref().is_some_and(|w| w.blood == i.blood)).count();
    v += &format!("\n{}", match kin {
        0 => format!("Two {} pieces lend {} to your attack.", BLOOD[i.blood as usize], i.blood.name()),
        1 => format!("With what you wear: {} on your attack.", i.blood.name()),
        _ => format!("With what you wear: {} on every skill.", i.blood.name()),
    });
    if !i.past.is_empty() { v += &format!("\n{}", i.past) }
    if let Some(w) = run.hero.worn[i.slot as usize].as_ref().filter(|_| !worn) { v += &format!("\n \nYou wear {}:\n{}", w.name, list(w)) }
    (i.name.clone(), v)
}
fn told_good(run: &Run, g: &Good) -> (String, String) {
    match g {
        Good::Item(i) => about(run, i, false),
        Good::Tool(t) => (t.name().into(), format!("{} Used up, costs no AP.", t.text())),
        Good::Part(g) => (part_name(*g).into(), "Orrin makes gear from two of a kind. Others pay for it.".into()),
    }
}
/// A drop of amber and how much.
pub fn amber(p: &mut Canvas, x: f32, y: f32, s: f32, c: u32, n: impl ToString) {
    p.pic("goods/amber", x, y, s * 1.35, s * 1.35, WHITE, 1.);
    p.left(x + s * 0.85, y, s, c, n);
}
/// Everybody in the village looks at you when they talk.
fn keeper(p: &mut Canvas, run: &Run, f: Folk) {
    let text = run.home.talk.get(f as usize).cloned().unwrap_or_default();
    says(p, f, &text)
}
fn says(p: &mut Canvas, f: Folk, text: &str) {
    p.rect(166., 268., 232., 232., 0x05090d, 1.);
    p.rect(166., 268., 226., 226., 0x8f7446, 1.);
    p.pic(&format!("folk/{}", FACES[f as usize]), 166., 268., 222., 222., WHITE, 1.);
    let lines = wrap(text, 27);
    let tall = 46. + lines.len() as f32 * 23.;
    p.rect(166., 382. + tall * 0.5, 232., tall, INK, 0.82);
    p.title(166., 402., 23., GOLD, f.name());
    for (i, l) in lines.iter().enumerate() { p.center(166., 432. + i as f32 * 23., 16., MILK, l) }
}
fn back(p: &mut Canvas) {
    p.button(130., 838., 180., 64., "Back", Cmd::Place(Place::Village), false);
}
fn improve(p: &mut Canvas, run: &Run, h: House) {
    let n = run.home.level(h);
    if n < 3 {
        let over = p.button(1450., 838., 220., 64., "", Cmd::Open(Menu::House(h)), false);
        p.cap(1430., 836., 20., if over { WHITE } else { MILK }, "Improve");
        p.pic("goods/amber", 1498., 836., 30., 30., if run.home.amber >= BUILD[n] { WHITE } else { 0x6b7780 }, 1.);
    }
}
/// The whole piece on a card, to choose or to look at.
#[expect(clippy::too_many_arguments)]
fn gear_card(p: &mut Canvas, g: &Game, run: &Run, i: &Item, x: f32, y: f32, n: usize, cmd: Option<Cmd>) {
    let over = cmd.is_some_and(|c| p.hit(x, y, 300., 430., c));
    let y = y + (1. - span(g.t, 0.1 + n as f32 * 0.08, 0.3)) * 50. - if over { 8. } else { 0. };
    if over { p.glow(x, y, 640., GOLD, 0.25) }
    p.card(x, y, 300., 430., over);
    piece(p, i, x, y - 100., 176., WHITE);
    let mut line = y + 16.;
    line += p.prose(x, line, 20., if over { GOLD } else { MILK }, 24, 0, &i.name) as f32 * 26.4 + 8.;
    for l in &i.lines {
        line += p.prose(x, line, 16., MILK, 31, 0, &l.0.text(l.1)) as f32 * 21. + 5.;
    }
    // What you would take off for it.
    if let Some(w) = run.hero.worn[i.slot as usize].as_ref().filter(|w| *w != i) {
        p.center(x, y + 128., 14., GRAY, "Instead of");
        let old: Vec<String> = w.lines.iter().map(|l| l.0.text(l.1)).collect();
        for (k, l) in wrap(&old.join(", "), 32).iter().take(2).enumerate() { p.center(x, y + 147. + k as f32 * 17., 14., GRAY, l) }
    } else {
        p.badge(gift_icon(i.blood), x, y + 128., 28., WHITE);
        p.center(x, y + 156., 14., GRAY, format!("Two {} pieces lend {}", BLOOD[i.blood as usize], i.blood.name()));
    }
}
/// Everything you could sell, in one row. Outside the market it is only there to look at.
fn sellables(p: &mut Canvas, run: &Run, y: f32) {
    let all = run.packed();
    for i in 0..STASH {
        let x = 356. + i as f32 * 71.;
        let Some(item) = all.get(i) else {
            p.rect(x, y, 60., 80., 0x050d13, 0.55);
            continue;
        };
        let over = p.hit(x, y, 68., 100., Cmd::Sell(i));
        piece(p, item, x, y - if over { 4. } else { 0. }, 80., WHITE);
        amber(p, x - 18., y + 56., 15., if over { GOLD } else { MILK }, run.home.offer(&Good::Item(item.clone())));
        if over { p.tip = Some(about(run, item, false)) }
    }
    for (k, gift) in GIFTS.into_iter().enumerate() {
        let (x, n) = (1240. + k as f32 * 58., run.parts()[k]);
        let over = n > 0 && p.hit(x, y, 56., 100., Cmd::SellPart(gift));
        tile(p, &format!("goods/part-{k}"), x, y - 12. - if over { 4. } else { 0. }, 46., if n > 0 { WHITE } else { 0x3c474e });
        p.loud(x + 17., y + 8., 18., if n > 0 { BONE } else { FAINT }, 1., n);
        if n > 0 { amber(p, x - 14., y + 56., 15., if over { GOLD } else { MILK }, run.home.offer(&Good::Part(gift))) }
        if p.inside(x, y, 56., 100.) { p.tip = Some(told_good(run, &Good::Part(gift))) }
    }
}
fn shelf(p: &mut Canvas, run: &Run, x: f32, y: f32) {
    let y = if run.wares().len() > 4 { y } else { y + 90. };
    for (i, w) in run.wares().iter().enumerate() {
        let (x, y) = (x + (i % 4) as f32 * 158., y + (i / 4) as f32 * 222.);
        let can = run.purse() >= w.price;
        let over = p.hit(x, y + 16., 150., 212., Cmd::Buy(i));
        if over { p.glow(x, y, 300., GOLD, 0.3) }
        good(p, &w.good, x, y - 14. - if over { 4. } else { 0. }, 132., if can { WHITE } else { 0x8a8f94 });
        for (j, l) in wrap(&w.good.name(), 19).iter().take(2).enumerate() {
            p.center(x, y + 70. + j as f32 * 17., 14., if over { GOLD } else { MILK }, l);
        }
        amber(p, x - 20., y + 109., 19., if can { BONE } else { CORAL }, w.price);
        if over { p.tip = Some(told_good(run, &w.good)) }
    }
    if run.wares().is_empty() { p.whisper(x + 237., y + 60., 22., GRAY, 1., "Sold out") }
}
/// You, how you are, and whoever walks with you.
fn you(p: &mut Canvas, g: &Game, run: &Run) {
    p.rect(1450., if run.beast.is_some() { 812. } else { 772. }, 290., if run.beast.is_some() { 160. } else { 80. }, INK, 0.72);
    p.left(1376., 772., 17., MILK, format!("{} HP {}/{}", run.hero.class.name(), run.hero.hp, run.hero.max_hp));
    if let Some(e) = epithet(&run.hero) { p.left(1376., 750., 15., GOLD, e) }
    p.bar(1466., 794., 180., 10., run.hero.hp as f32 / run.hero.max_hp as f32, 0., 0xd8483c);
    portrait(p, run.hero.class as usize, 1336., 790., 74.);
    if let Some((b, limps)) = &run.beast {
        let (sheet, size) = wear(b, p.art);
        p.puppet(&Puppet { grey: if *limps { 0.7 } else { 0. }, ..figure(sheet, 1400., 878., size * 0.5, 1., g.now) });
        p.left(1448., 838., 17., TEAL, &b.name);
        p.left(1448., 858., 14., GRAY, if *limps { "Limping, half HP".to_string() } else { crate::battle::title(b) });
        if p.inside(1470., 846., 240., 60.) { p.tip = Some((b.name.clone(), told(b))) }
    }
}
/// Opens your bag from anywhere outside a fight.
fn things(p: &mut Canvas, run: &Run, x: f32, y: f32) {
    let over = p.button(x, y, 250., 62., "", Cmd::Open(Menu::Bag), false);
    p.pic("goods/chest", x - 88., y - 2., 38., 38., WHITE, 1.);
    p.left(x - 60., y - 2., 19., if over { WHITE } else { MILK }, if run.trip.is_some() { "Your sack  [B]" } else { "Your things  [B]" });
    let better = run.packed().iter().any(|i| run.hero.worn[i.slot as usize].as_ref().is_none_or(|w| w.worth() < i.worth()));
    if better { mark(p, x + 116., y - 26., 0.) }
}
/// Words on a busy picture.
pub fn tag(p: &mut Canvas, x: f32, y: f32, px: f32, c: u32, text: &str) {
    let w = text.chars().count() as f32 * px * 0.52 + 26.;
    p.rect(x, y, w, px * 1.55, INK, 0.72);
    p.rect(x, y + px * 0.78, w, 1.5, 0x8f7446, 0.9);
    p.center(x, y - 1., px, c, text);
}
/// Something can be done here.
/// Somebody has a story, if you have a moment.
pub fn hint(p: &mut Canvas, x: f32, y: f32, t: f32) {
    p.rect(x, y, 45., 27., 0x8f7446, 0.9);
    p.rect(x, y, 42., 24., 0x0d1c25, 1.);
    for i in 0..3 { p.glyph(Icon::Dot, x + (i as f32 - 1.) * 11., y - ((t * 3. - i as f32 * 0.7).sin().max(0.)) * 4., 7., 7., BONE, 1.) }
}
pub fn mark(p: &mut Canvas, x: f32, y: f32, t: f32) {
    let y = y + (t * 3.).sin() * 4.;
    p.glow(x, y, 80., GOLD, 0.7);
    p.glyph(Icon::Dot, x, y, 24., 24., GOLD, 1.);
    p.cap(x, y - 1., 17., INK, "!");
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
/// Everybody stands at the top of the stairs. One after the other says what they do and what you can do for them.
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
        let mut f = figure(format!("folk/{}-figure", FACES[k]), x, y + 8., tall * if on { 1.06 } else { 1. }, 1., g.now + k as f32);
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
    p.pic(&format!("folk/{}-large", FACES[i]), 318., 752., 166., 166., WHITE, 1.);
    p.title_left(432., 688., 30., GOLD, who.name());
    p.left(432. + who.name().len() as f32 * 17. + 22., 692., 19., GRAY, does);
    let a = span(g.t, 0.1, 0.3);
    for (k, l) in wrap(text, 74).iter().enumerate() { p.whisper_left(432., 736. + k as f32 * 34., 25., BONE, a, l) }
    pearls(p, i, FAREWELL.len() + 1);
    p.button(1490., 850., 140., 52., "Skip", Cmd::Skip, false);
}
/// A page of Mina's diary.
pub fn page(p: &mut Canvas, g: &Game, i: usize) {
    let (picture, night, text) = PAGES[i.min(PAGES.len() - 1)];
    // It is her own beast that sleeps on her coat.
    let cub = g.run().and_then(Run::minas).map_or("fox cub", |h| ["fox cub", "small shellback", "moth child", "boar piglet", "small toad", "small newt"][h.body as usize % 6]);
    leaf(p, g, picture, &format!("Mina's diary, {}", night.to_lowercase()), &text.replace("fox cub", cub));
}

// ---- the village

/// Where a house stands, where its name lies, and how large its two paintings are.
const SITES: [(House, Vec2, Vec2, [(f32, f32); 2]); 4] = [
    (House::Den, vec2(352., 642.), vec2(330., 692.), [(357., 365.), (363., 375.)]),
    (House::Market, vec2(238., 384.), vec2(196., 426.), [(348., 337.), (345., 386.)]),
    (House::Forge, vec2(1396., 384.), vec2(1430., 426.), [(391., 381.), (401., 458.)]),
    (House::Tower, vec2(832., 254.), vec2(808., 294.), [(303., 406.), (277., 463.)]),
];
/// The lanterns in the painting.
const LANTERNS: [(f32, f32); 6] = [(644., 338.), (981., 338.), (264., 474.), (1347., 474.), (712., 594.), (900., 594.)];
/// Its feet, and how large it is now.
pub fn site(h: House) -> (Vec2, f32) {
    (SITES[h as usize].1, [0.58, 0.55, 0.52, 0.35][h as usize])
}
/// Whether there is something to do in a house right now.
fn calls(run: &Run, h: House) -> bool {
    let home = &run.home;
    home.level(h) > 0 && match h {
        House::Den => !home.errands.is_empty() && home.den.iter().any(|k| k.tired <= run.night),
        House::Forge => !home.forged.is_empty() || home.amber >= run.fee() && home.parts.iter().any(|&n| n > 1),
        _ => false,
    }
}
/// One house with its light, its name and its smoke. `works` is how long somebody has been hammering on it.
pub fn house_at(p: &mut Canvas, g: &Game, run: &Run, h: House, works: Option<f32>) {
    let (_, at, label, sizes) = SITES[h as usize];
    let n = run.home.level(h);
    let name = ["den", "market", "forge", "tower"][h as usize];
    let open = g.menu.is_none() && works.is_none();
    // The old house stands until the new one is through.
    let new = works.map_or(1., |t| span(t, 2.3, 0.35));
    let show = |p: &mut Canvas, n: usize, a: f32, up: f32, over: bool| {
        let (w, tall) = sizes[(n > 0) as usize];
        let k = site(h).1 * [0.9, 0.9, 1., 1.1][n];
        let (w, tall) = (w * k, tall * k * up);
        p.glyph(Icon::Dot, at.x, at.y - 6., w * 1.05, w * 0.24, 0x05080c, 0.5 * a);
        if n > 0 { p.glow(at.x, at.y - tall * 0.3, w * 2., 0xffb45a, (0.22 + 0.05 * (g.now * 2.3 + at.x).sin()) * a) }
        if over { p.glow(at.x, at.y - tall * 0.45, w * 2.3, GOLD, 0.4) }
        let name = format!("village/{name}-{}", (n > 0) as usize);
        match p.falls(at).filter(|_| a >= 1.) {
            Some((light, lamp)) => p.lit(&name, at.x, at.y - tall * 0.5, w, tall, false, light * if over { 1.15 } else if n > 0 { 1. } else { 0.6 }, lamp, 0.),
            None => p.pic(&name, at.x, at.y - tall * 0.5, w, tall, if over || n > 0 { WHITE } else { 0xb4bcc6 }, a),
        }
        (w, tall)
    };
    let (w, tall) = { let (w, t) = sizes[(n > 0) as usize]; let k = site(h).1 * [0.9, 0.9, 1., 1.1][n]; (w * k, t * k) };
    let over = open && p.hit(at.x, at.y - tall * 0.45, w, tall, if n == 0 || h == House::Tower { Cmd::Open(Menu::House(h)) } else { Cmd::Place([Place::Den, Place::Market, Place::Forge, Place::Village][h as usize]) });
    if new < 1. { show(p, n - 1, 1., 1., false); }
    // It comes up with a small jump.
    let jump = works.map_or(0., |t| { let k = span(t, 2.3, 0.6); (k * 3.14).sin() * 0.06 * (1. - k * 0.5) });
    show(p, n, new, 1. + jump, over);
    if h == House::Forge && n > 0 && new >= 1. { crate::town::smoke(p, g.now, at.x + w * 0.2, at.y - tall * 0.95, 0.8) }
    if let Some(t) = works {
        let a = span(t, 0.2, 0.4) * (1. - span(t, 2.5, 0.4));
        let s = tall.max(w) * 0.98;
        p.pic("village/scaffold", at.x, at.y - s * 0.47, s, s, WHITE, a);
        p.pic("village/boards", at.x + w * 0.5, at.y - 14., 66., 66., WHITE, span(t, 0.1, 0.3) * (1. - span(t, 1.6, 0.6)));
        for (i, beat) in [1., 1.45, 1.9, 2.35].into_iter().enumerate() {
            // Dust from every blow.
            let k = span(t, beat, 0.7);
            if k > 0. && k < 1. {
                for j in 0..5 {
                    let a = j as f32 * 1.3 + i as f32;
                    let d = 20. + 60. * k;
                    p.pic("gen/glow", at.x + a.cos() * d * 1.2, at.y - 26. - a.sin().abs() * d * 0.7, 70. + 80. * k, 60. + 70. * k, 0xd8cdb8, 0.7 * (1. - k));
                }
                p.glow(at.x - 34., at.y - 30., 80., 0xffb45a, 0.9 * (1. - k));
            }
        }
        p.glow(at.x, at.y - tall * 0.4, w * 3.2, GOLD, 0.8 * span(t, 2.3, 0.2) * (1. - span(t, 2.6, 0.9)));
    }
    tag(p, label.x, label.y, 19., if over { GOLD } else { BONE }, &if n == 0 { format!("{}, a ruin", h.name()) } else { h.name().to_string() });
    // The next step blinks when you can pay for it.
    let can = n < 3 && run.home.amber >= BUILD[n];
    for i in 0..3 {
        let x = label.x + (i as f32 - 1.) * 15.;
        p.glyph(Icon::Dot, x, label.y + 25., 11., 11., if i < n { GOLD } else { 0x3a4650 }, 1.);
        if can && i == n && works.is_none() { p.glyph(Icon::Dot, x, label.y + 25., 11., 11., GOLD, 0.5 + 0.5 * (g.now * 4.).sin()) }
    }
    if open && calls(run, h) && run.folk.wish == 0 { mark(p, at.x + w * 0.42, at.y - tall * 0.92, g.now + at.x) }
}
pub fn village(p: &mut Canvas, g: &Game) {
    let Some(run) = g.run() else { return };
    let home = &run.home;
    p.backdrop("fields/village", 0., WHITE);
    // The moon over the ridge, and every lantern on the bridges.
    let flick = |i: usize| 1. + 0.05 * (g.now * 7.3 + i as f32 * 2.1).sin() + 0.04 * (g.now * 12.7 + i as f32).sin();
    let mut light = Light { room: vec3(0.86, 0.95, 1.12), sun: 0.3, shine: 0.3, grade: 0.35, beam: vec3(0.42, 0.72, 1.35), sky: -999., lamps: vec![] };
    light.lamps = LANTERNS.iter().enumerate().map(|(i, &(x, y))| (vec2(x, y + 22.), 235. * flick(i), 0.62 * flick(i), 0xffa84c)).collect();
    p.light(&light);
    p.hour = Some(light);
    // The Hart sinks: every night the dark below stands a little higher.
    p.glyph(Icon::ShadeBottom, 800., 740., 5000., 200. + 9. * run.night as f32, 0x040a10, 0.35 + 0.012 * run.night as f32);
    for i in 0..26 {
        let k = (g.now * (0.05 + 0.02 * (i % 3) as f32) + i as f32 * 0.618).fract();
        p.glow((i as f32 * 127.) % 1600. + (g.now * 0.5 + i as f32).sin() * 30., k * 900., 8. + (i % 3) as f32 * 4., 0xe8f0ff, 0.5);
    }
    g.town.draw(p, g, run);
    p.hour = None;
    trail(p, run, 44., 0);
    p.rect(100., 112., 130., 46., INK, 0.7);
    amber(p, 66., 112., 28., BONE, home.amber);
    if p.inside(100., 112., 120., 44.) { p.tip = Some(("Amber".into(), "The village lives on it. Valleys, errands and the market bring it.".into())) }
    // What is still open, and news of whoever can't tell it.
    let here = |id: u32| home.den.iter().map(|k| &k.h).chain(run.beast.iter().chain(&run.other).map(|b| &b.0)).any(|h| h.id == id);
    let told = home.tidings.iter().filter(|t| !t.who.as_ref().is_some_and(|w| here(w.id) || home.caught.iter().any(|c| c.0.id == w.id))).map(|t| (if t.good { 0xa7e58a } else { CORAL }, t.text.clone()));
    let out = home.away.iter().map(|a| (MILK, format!("{} is back in {}", a.h.name, nights((a.back - run.night).max(1)))));
    let caged = home.caught.iter().map(|(h, land, till)| (CORAL, format!("{} sits in a cage in {}, {} left", h.name, LANDS[*land].replace("The ", "the "), nights(till - run.night))));
    for (k, (c, line)) in told.chain(out).chain(caged).take(7).enumerate() {
        let y = 154. + k as f32 * 27.;
        p.rect(44. + line.chars().count() as f32 * 4., y, line.chars().count() as f32 * 8. + 18., 26., INK, 0.66);
        p.left(46., y - 1., 16., c, line);
    }
    if g.menu.is_none() { g.town.talk(p) }
    if g.menu.is_none() && g.town.quiet() { wish(p, g, run) }
    things(p, run, 165., 842.);
    let down = p.button(800., 838., 340., 80., "Go down", Cmd::Place(Place::Ways), !run.folk.dig && !(1..3).contains(&run.folk.wish));
    if down { p.glow(800., 690., 420., TEAL, 0.5) }
    if run.night + 1 < run.eve() {
        if run.folk.dig { p.glow(1450., 842., 420., GOLD, 0.35 + 0.15 * (g.now * 3.).sin()) }
        let over = p.button(1450., 842., 230., 62., "Sleep a night", Cmd::Sleep, run.folk.dig);
        if over { p.tip = Some(("Sleep a night".into(), "Errands go on and the market has new things. The pack below grows too.".into())) }
    }
    let dark = g.town.dark();
    if dark > 0. {
        p.tip = None;
        p.rect(800., 450., 5000., 3000., INK, dark);
        p.whisper(800., 440., 44., BONE, dark * span(g.town.t, 0., 0.15), format!("Night {} of {NIGHTS}", run.night));
    }
}
/// The one small thing somebody would like from you next.
fn wish(p: &mut Canvas, g: &Game, run: &Run) {
    let cub = run.minas().map_or("The cub", |h| &h.name);
    let (f, text, cmd) = match run.folk.wish {
        1 => (Folk::Edda, "Edda has the key to Mina's chest.".to_string(), Cmd::Talk(Folk::Edda)),
        2 if run.folk.dig => (Folk::Bly, format!("{cub} is digging. Sleep, and it's back."), Cmd::Sleep),
        2 if run.wish().is_some_and(|w| w.1) => (Folk::Bly, format!("Bly has a job for {cub}."), Cmd::Talk(Folk::Bly)),
        3 => (Folk::Orrin, "Orrin wants a roof and a fire.".into(), Cmd::Talk(Folk::Orrin)),
        4 => (Folk::Tamsin, "Tamsin has bought something silly.".into(), Cmd::Talk(Folk::Tamsin)),
        5 => (Folk::Orrin, "Orrin makes your first piece for nothing.".into(), Cmd::Place(Place::Forge)),
        _ => return,
    };
    let (x, y) = (1372. + (1. - span(g.town.t, 3.4, 0.4)) * 40., 124.);
    let over = p.hit(x, y, 404., 84., cmd);
    if over { p.glow(x, y, 560., GOLD, 0.35) }
    p.slab(x, y, 396., 76.);
    p.pic(&format!("folk/{}", FACES[f as usize]), x - 160., y, 68., 68., WHITE, 1.);
    let lines = wrap(&text, 34);
    for (i, l) in lines.iter().enumerate() { p.left(x - 114., y - 11. * (lines.len() - 1) as f32 + i as f32 * 22., 17., if over { WHITE } else { BONE }, l) }
    mark(p, x + 190., y - 34., g.now);
}
/// One thing you can say. What it brings stands at the end of the line.
fn say(p: &mut Canvas, y: f32, text: &str, brings: &str, c: u32, cmd: Cmd) {
    let (x, w) = (930., 840.);
    let over = p.hit(x, y, w, 46., cmd);
    p.rect(x, y, w, 44., if over { 0x27454c } else { 0x14282f }, 0.96);
    p.rect(x - w * 0.5 + 2., y, 4., 44., if over { GOLD } else { 0x8f7446 }, 1.);
    p.left(x - w * 0.5 + 22., y - 1., 18., if over { WHITE } else { BONE }, text);
    p.prose(x + w * 0.5 - 18., y - 1., 15.5, c, 99, 1, brings);
}
pub const THANKS: [&str; 4] = [
    "You remembered. Most people only nod.", "Good. That's... yes. Good. Here.", "Paid in full. Don't tell anybody I smiled.", "You did it! I told everybody you would!",
];
/// Face to face: who it is, what they say, and what you can answer.
pub fn talk(p: &mut Canvas, g: &Game, f: Folk) {
    let Some(run) = g.run() else { return };
    let i = f as usize;
    let face = |p: &mut Canvas, x: f32, y: f32, s: f32| {
        p.rect(x, y, s + 10., s + 10., 0x05090d, 1.);
        p.rect(x, y, s + 5., s + 5., 0x8f7446, 1.);
        p.pic(&format!("folk/{}-large", FACES[i]), x, y, s, s, WHITE, 1.);
    };
    if f == Folk::Edda && run.folk.wish == 1 {
        // Mina's chest.
        p.rect(800., 450., 5000., 3000., INK, 0.35);
        face(p, 218., 430., 300.);
        tag(p, 218., 612., 24., GOLD, "Edda");
        p.whisper(900., 108., 40., BONE, 1., "Mina's chest");
        p.whisper(900., 156., 21., MILK, 1., "\"She won't mind. Take one thing, and put it on.\"");
        for (k, it) in run.folk.chest.iter().enumerate() { gear_card(p, g, run, it, 570. + k as f32 * 330., 440., k, Some(Cmd::Chest(k))) }
        return;
    }
    p.slab(800., 676., 1180., 360.);
    face(p, 352., 652., 262.);
    p.title(352., 812., 26., GOLD, f.name());
    for k in 0..3 { p.glyph(Icon::Dot, 334. + k as f32 * 18., 838., 13., 13., if k < run.folk.trust[i] as i32 { GOLD } else { 0x3a4650 }, 1.) }
    if p.inside(352., 826., 200., 50.) { p.tip = Some(("Trust".into(), format!("{} So does filling what they ask for.", LIKES[i]))) }
    let cub = run.minas().map_or("The cub".to_string(), |h| h.name.clone());
    let part = part_name(run.leftover()).to_lowercase();
    let wish = run.wish().filter(|w| w.0 == f && g.reply.is_none() && (w.1 || run.folk.wish != 2 || run.folk.dig)).map(|_| run.folk.wish);
    let scene = run.scene(f).filter(|_| g.reply.is_none() && wish.is_none());
    let order = run.home.orders.iter().enumerate().find(|(_, o)| o.folk == f);
    let mut says: Vec<String> = match (&g.reply, &scene, wish) {
        (Some((text, _)), ..) => vec![text.clone()],
        (_, _, Some(2)) if run.folk.dig => vec![format!("{cub} is down there already. It'll be back by morning, all mud. Go to sleep!")],
        (_, _, Some(2)) => vec!["There's old amber under the roots, right by the stairs. Nobody small enough ever went.".into(), format!("{cub} can smell it. It's only one night, and nothing bites there. I asked.")],
        (_, _, Some(3)) => vec!["I hammer on a tree stump. A stump. Look at it.".into(), "Get me a roof and a fire, and I'll make you anything.".into()],
        (_, _, Some(4)) => vec![format!("I bought two of these. {}, very cheap. I've got no idea why.", { let mut c = part.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str()) }), "Take them to Orrin before I write them down. He makes things out of two of a kind.".into()],
        (_, Some(s), _) => s.says.clone(),
        _ => vec![run.home.talk.get(i).cloned().unwrap_or_default()],
    };
    if let (None, None, None, Some((_, o))) = (&g.reply, &scene, wish, order) {
        // The market says it about them, they say it themselves.
        says.push(["wants", "needs", "bets"].iter().fold(o.text().replacen(f.name(), "I", 1), |t, w| t.replacen(w, &w[..w.len() - 1], 1)));
    }
    let (first, second, third) = (712., 764., 816.);
    // One short sentence gets a larger voice, and all of it sits in the middle of the free space.
    let size = if says.len() < 2 && says[0].len() < 60 { 28. } else { 23. };
    let lines: Vec<Vec<String>> = says.iter().map(|v| wrap(v, (1750. / size) as usize)).collect();
    let tall = lines.iter().map(|l| l.len() as f32 * size * 1.35 + 10.).sum::<f32>() - 10.;
    let mut y = 598. - tall * 0.5 + size * 0.7;
    for (k, l) in lines.iter().enumerate() {
        let a = span(g.spoke, 0.05 + 0.3 * k as f32, 0.35);
        for l in l { p.whisper_left(512., y, size, BONE, a, l); y += size * 1.35; }
        y += 10.;
    }
    if let Some((_, gain)) = &g.reply {
        p.whisper_left(512., 764., 20., GOLD, span(g.spoke, 0.4, 0.3), gain);
        return say(p, third, "Good.", "", GOLD, Cmd::Close);
    }
    if let Some(s) = &scene {
        for (k, (text, gives, _)) in s.ways.iter().enumerate() { say(p, [first, second][k], text, &gives.text(f), GOLD, Cmd::Answer(k)) }
        return say(p, third, "Tell me another time.", "One story a night.", GRAY, Cmd::Close);
    }
    match wish {
        Some(2) if !run.folk.dig => say(p, second, &format!("Off you go, {cub}."), &format!("{DIG} amber by morning"), GOLD, Cmd::SendCub),
        Some(3) => say(p, second, "Let's build it.", &format!("{} amber, you have {}", BUILD[0], run.home.amber), if run.home.amber >= BUILD[0] { GOLD } else { CORAL }, if run.home.amber >= BUILD[0] { Cmd::Build(House::Forge) } else { Cmd::No("Not enough amber.") }),
        Some(4) => say(p, second, "I'll take them.", &format!("2 x {part}"), GOLD, Cmd::TakeParts),
        _ => {
            let mut note = match run.vow(f) {
                0 if run.folk.trust[i] < 3 => (GRAY, LIKES[i].to_string()),
                0 => (GRAY, String::new()),
                n => (GOLD, VOWS[i][n as usize - 1].to_string()),
            };
            if let Some((k, o)) = order {
                let pay = o.item.as_ref().map_or(format!("{} amber", o.amber), |i| i.name.clone());
                if run.fills(o).is_some() { say(p, first, "Here you are.", &pay, GOLD, Cmd::Deliver(k)) } else { note = (GRAY, if o.till < NIGHTS { format!("Worth {pay} until night {}.", o.till) } else { format!("Worth {pay}.") }) }
            }
            if run.folk.wish == 0 { p.whisper_left(512., 712. - 48. * order.is_some_and(|o| run.fills(o.1).is_some()) as i32 as f32, 17., note.0, 1., note.1) }
            let h = [House::Tower, House::Forge, House::Market, House::Den][i];
            let inside = run.home.level(h) > 0 && h != House::Tower;
            say(p, second, ["Let me see the tower.", "Show me the forge.", "Show me what you have.", "Let me see the Den."][i], "", GOLD, if inside { Cmd::Place([Place::Den, Place::Market, Place::Forge, Place::Village][h as usize]) } else { Cmd::Open(Menu::House(h)) });
        }
    }
    say(p, third, if wish == Some(2) && run.folk.dig { "Good night, Bly." } else if wish.is_some() { "Not now." } else { "See you." }, "", GOLD, Cmd::Close);
}
pub fn den(p: &mut Canvas, g: &Game) {
    let Some(run) = g.run() else { return };
    let home = &run.home;
    p.backdrop("fields/in-den", 0., WHITE);
    p.vignette(0.45);
    p.whisper(800., 58., 42., BONE, 1., "The Den");
    tag(p, 800., 100., 17., MILK, &format!("{} of {} beds taken. Choose a beast, then its errand.", home.den.len() + home.away.len(), home.beds()));
    // Bly knows how the night went.
    if run.lore.evening.is_empty() { keeper(p, run, Folk::Bly) } else { says(p, Folk::Bly, &run.lore.evening.join("\n \n")) }
    let on = picked(g, run);
    let kin = on.and_then(|id| home.den.iter().find(|k| k.h.id == id));
    // Errands.
    for (i, e) in home.errands.iter().enumerate() {
        let (x, y) = (520. + i as f32 * 370., 232.);
        let ready = kin.filter(|k| k.tired <= run.night);
        let cmd = if ready.is_some() { Cmd::Send(i) } else { Cmd::No("Choose a rested beast first.") };
        let over = p.hit(x, y, 350., 210., cmd);
        if over && ready.is_some() { p.glow(x, y, 560., GOLD, 0.25) }
        p.card(x, y, 350., 210., over);
        p.title(x, y - 60., 21., if over { GOLD } else { MILK }, e.name());
        // It would do the work, but it has no reason to come back.
        let strays = kin.filter(|k| run.strays(k.h.id));
        p.center(x, y - 34., 16., if strays.is_some() { CORAL } else { GRAY }, strays.map_or(e.text().to_string(), |k| format!("{} won't come home", k.h.name)));
        p.left(x - 140., y + 2., 17., MILK, format!("{}, {}", LANDS[e.land], nights(e.nights)));
        p.badge(gift_icon(e.likes), x - 126., y + 46., 32., WHITE);
        p.left(x - 100., y + 46., 16., MILK, format!("{} helps", e.likes.name()));
        let mut about = "The number is its chance. If it fails, it limps home or lands in a cage. Then you can go and get it.".to_string();
        if let Some(k) = kin {
            let n = run.chance(&k.h, e);
            p.loud(x + 112., y + 40., 36., if n > 74 { 0xa7e58a } else if n > 49 { GOLD } else { CORAL }, 1., format!("{n}%"));
            if strays.is_some() {
                about = format!("{} has no heart for you. It does this and never comes home.", k.h.name);
            }
        }
        if p.inside(x, y, 350., 210.) { p.tip = Some((e.name(), about)) }
    }
    if home.errands.is_empty() { p.whisper(890., 230., 22., GRAY, 1., "No more errands tonight") }

    // Who is here: whoever walks with you first, friends side by side, rivals apart.
    let mine: Vec<&Hunter> = run.beast.iter().chain(&run.other).map(|b| &b.0).collect();
    let all: Vec<(&Hunter, i32)> = mine.iter().map(|h| (*h, 0)).chain(home.den.iter().map(|k| (&k.h, k.tired))).collect();
    let row = life::row(run, &all.iter().map(|a| a.0.id).collect::<Vec<_>>());
    let wide = row.last().map_or(0., |l| l.1);
    let gap = (1080. / (wide + 0.9)).min(205.);
    for (i, &(id, at, tie)) in row.iter().enumerate() {
        let &(h, tired) = all.iter().find(|a| a.0.id == id).unwrap();
        let x = 890. + (at - wide * 0.5) * gap;
        let near = |t: Option<Tie>| matches!(t, Some(Tie::Kin | Tie::Friend));
        let (left, right) = (near(tie), row.get(i + 1).is_some_and(|r| near(r.2)));
        let (own, sleepy, bond) = (mine.iter().any(|m| m.id == id), tired > run.night, run.bond(id));
        let sel = on == Some(id);
        let room = gap * if left || right { 0.84 } else { 1. };
        let over = p.hit(x, 580., room - 6., 270., if sel { Cmd::Open(Menu::Life(id)) } else { Cmd::Pick(id) });
        if over { p.alt = Some(Cmd::Open(Menu::Life(id))) }
        let (sheet, size) = wear(h, p.art);
        // Whoever likes you comes close. Whoever doesn't stays by the wall and shows you its back.
        let cold = bond == 0;
        let size = size * (gap / 200.).max(0.62) * if cold { 0.82 } else { 0.92 + 0.035 * bond as f32 };
        let y = 656. - if cold { 26. } else { 0. };
        let hello = g.t - 0.25 - i as f32 * 0.07;
        let fresh = g.petted.filter(|q| q.0 == id).map(|q| g.now - q.1).filter(|t| *t < 2.);
        let asleep = !own && !sel && !over && !cold && (sleepy || left || right) && fresh.is_none() && hello > 0.9;
        if sel { p.glow(x, 600., 330., GOLD, 0.45) }
        // Friends look at each other, everybody else looks at you.
        let to_you = if x < 800. { 1. } else { -1. };
        let face = if cold { -to_you } else if left && !right { -1. } else if right && !left { 1. } else { to_you };
        let mut f = figure(sheet, x, y, size, face, g.now);
        if asleep { (f.now, f.was) = (3, 3); f.breath = (g.now * 1.3 + x).sin() * 0.03; f.sway = 0.; }
        // It hops when you come in, and when you pet it.
        let hop = |t: f32, n: f32| if (0. ..n).contains(&t) { (t * std::f32::consts::PI * 2.4).sin().abs() } else { 0. };
        let jump = if bond > 1 { hop(hello, 0.83 * (bond - 1) as f32) * 26. } else { 0. } + fresh.map_or(0., |t| hop(t - 0.5, 0.83) * 14.);
        f.y -= jump;
        f.grey = if sleepy { 0.55 } else { 0. };
        if cold { f.tint = 0x8b97a8 }
        if own { f.glow = (TEAL, 0.8) } else if sel || over { f.glow = (GOLD, 0.8) }
        ground_shadow(p, x, y - 6., size * 0.6, 1. - jump * 0.015);
        life::beast(p, run, h, f);
        let top = y - size * 0.62;
        if asleep { p.glyph(Icon::Sleep, x + size * 0.2, top + size * 0.22 + (g.now * 1.6 + x).sin() * 5., 24., 24., 0xcdb0ff, 0.9) }
        if let Some(t) = fresh { life::petting(p, x, top, t) }
        let w = 176_f32.min(room - 8.);
        p.rect(x, 716., w, 100., INK, if sel { 0.86 } else { 0.7 });
        if sel { p.rect(x, 666., w, 2., GOLD, 1.) }
        p.center(x, 683., 19., if own { TEAL } else if sel { GOLD } else { MILK }, &h.name);
        p.center(x, 704., 14., MILK, if own { "walks with you".to_string() } else if sleepy { format!("rests until {tired}") } else { temper(h).name().to_string() });
        life::hearts(p, x, 727., 15., bond);
        gifts(p, h, x, 750., 19.);
        if over {
            p.tip = Some(if p.inside(x, 727., 80., 20.) { life::heart_tip(run, id) } else {
                let tie = |t: Tie| row.iter().find(|o| o.0 != id && run.tie(id, o.0) == Some(t)).and_then(|o| run.known(o.0));
                let mut text = vec![temper(h).text().to_string()];
                if let Some(o) = tie(Tie::Rival) { text.push(format!("It can't stand {}.", o.name)) }
                if let Some(o) = tie(Tie::Friend) { text.push(format!("It gets on with {}.", o.name)) }
                text.push("Right click for its story.".into());
                (format!("{}, {}", h.name, temper(h).name().to_lowercase()), text.join("\n"))
            });
        }
    }
    // Words about a beast hang over the row, not in front of it.
    if p.tip.is_some() && g.menu.is_none() && (445. ..716.).contains(&p.mouse.y) { p.mouse.y = 478. }
    if all.is_empty() { p.whisper(890., 560., 24., MILK, 1., "Nobody sleeps here yet. Spare somebody, and choose its child.") }
    if let Some(id) = on {
        if kin.is_some() {
            p.button(720., 840., 250., 66., "Walk with me", Cmd::WalkWith(Some(id)), true);
        } else {
            p.button(720., 840., 250., 66., "Stay home", if home.full() { Cmd::No("No bed is free.") } else { Cmd::WalkWith(None) }, false);
        }
        let done = run.lore.petted && run.bond(id) < HEARTS;
        let over = p.button(960., 840., 206., 60., if done { "Tomorrow" } else { "Pet it" }, if done { Cmd::No("You've petted somebody already.") } else { Cmd::Pet(id) }, false);
        if over && !done && run.bond(id) < HEARTS { p.tip = Some(("Pet it".into(), "It gets a heart. You have time for one each visit.".into())) }
        p.button(1174., 840., 190., 60., "Its story", Cmd::Open(Menu::Life(id)), false);
    }
    back(p);
    improve(p, run, House::Den);
}
/// The beast you are thinking about: the one you clicked, or the first that is rested.
pub fn picked(g: &Game, run: &Run) -> Option<u32> {
    let home = &run.home;
    let here = |id: &u32| home.den.iter().map(|k| k.h.id).chain(run.beast.iter().chain(&run.other).map(|b| b.0.id)).any(|h| h == *id);
    g.pick.filter(here).or(home.den.iter().find(|k| k.tired <= run.night).or(home.den.first()).map(|k| k.h.id)).or(run.beast.as_ref().map(|b| b.0.id))
}
pub fn market(p: &mut Canvas, g: &Game) {
    let Some(run) = g.run() else { return };
    let home = &run.home;
    p.backdrop("fields/in-market", 0., WHITE);
    p.vignette(0.45);
    keeper(p, run, Folk::Tamsin);
    amber(p, 116., 60., 30., BONE, home.amber);
    p.whisper(690., 150., 26., GOLD, 1., "For sale");
    shelf(p, run, 453., 258.);
    p.whisper(1310., 150., 26., GOLD, 1., "Wanted");
    for (i, o) in home.orders.iter().enumerate() {
        let (x, y) = (1310., 262. + i as f32 * 196.);
        let can = run.fills(o).is_some();
        let over = p.hit(x, y, 430., 182., if can { Cmd::Deliver(i) } else { Cmd::No("Not yet.") });
        if can { p.glow(x, y, 600., GOLD, if over { 0.4 } else { 0.22 }) }
        p.card(x, y, 430., 182., over && can);
        p.pic(&format!("folk/{}", FACES[o.folk as usize]), x - 148., y - 6., 100., 100., WHITE, 1.);
        for (j, l) in wrap(&o.text(), 30).iter().enumerate() { p.left(x - 86., y - 50. + j as f32 * 22., 16., MILK, l) }
        if let Want::Parts(gift, n) = o.want { p.left(x - 86., y + 14., 15., if can { 0xa7e58a } else { GRAY }, format!("You have {} of {n}", home.parts[gift as usize])) }
        match &o.item {
            Some(it) => {
                piece(p, it, x + 164., y + 18., 76., WHITE);
                if p.inside(x + 164., y + 18., 60., 80.) { p.tip = Some(about(run, it, false)) }
            }
            None => amber(p, x + 118., y + 44., 22., BONE, o.amber),
        }
        p.left(x - 86., y + 46., 15., if can { GOLD } else { GRAY }, if can { "Click to hand it over".to_string() } else { format!("until night {}", o.till) });
    }
    p.whisper(746., 668., 18., MILK, 1., "Yours. Click a thing to sell it.");
    sellables(p, run, 738.);
    // What everybody wants, and what nobody can see any more.
    let word = |n: i32| if n > 0 { ("wanted", 0xa7e58a) } else { ("too many", CORAL) };
    for (k, &m) in home.mood.iter().enumerate().filter(|m| m.1.abs() > 1) { p.whisper(1240. + k as f32 * 58., 682., 14., word(m).1, 1., word(m).0) }
    back(p);
    improve(p, run, House::Market);
}
pub fn forge(p: &mut Canvas, g: &Game) {
    let Some(run) = g.run() else { return };
    let home = &run.home;
    p.backdrop("fields/in-forge", 0., WHITE);
    p.vignette(0.45);
    p.glow(110., 480., 700. + 30. * (g.now * 7.).sin(), 0xff7a2c, 0.25);
    keeper(p, run, Folk::Orrin);
    amber(p, 116., 60., 30., BONE, home.amber);
    if !home.forged.is_empty() {
        p.whisper(890., 110., 38., BONE, 1., "Take one of the three");
        for (i, it) in home.forged.iter().enumerate() { gear_card(p, g, run, it, 560. + i as f32 * 330., 400., i, Some(Cmd::Forged(i))) }
        return;
    }
    p.whisper(890., 100., 38., BONE, 1., "What shall I make?");
    p.whisper(890., 146., 18., MILK, 1., if run.fee() > 0 { format!("Two parts of a kind and {} amber. You choose one of three pieces.", run.fee()) } else { "Two parts of a kind, no amber. You choose one of three pieces.".into() });
    for (k, gift) in GIFTS.into_iter().enumerate() {
        let (x, y) = (660. + (k % 3) as f32 * 230., 290. + (k / 3) as f32 * 230.);
        let n = home.parts[k];
        let can = n > 1 && home.amber >= run.fee();
        let over = p.hit(x, y, 210., 212., if can { Cmd::Forge(gift) } else { Cmd::No(if n < 2 { "Two of a kind, please." } else { "Not enough amber." }) });
        if can { p.glow(x, y, 330., GOLD, if over { 0.5 } else { 0.2 }) }
        p.card(x, y, 210., 212., over && can);
        tile(p, &format!("goods/part-{k}"), x, y - 26., 108., if n > 0 { WHITE } else { 0x4a555c });
        p.center(x, y + 48., 17., if can { MILK } else { GRAY }, part_name(gift));
        p.center(x, y + 72., 17., if n > 1 { 0xa7e58a } else { GRAY }, format!("{n} of 2"));
        if p.inside(x, y, 210., 212.) { p.tip = Some((part_name(gift).into(), format!("Makes {} gear. Two worn pieces lend {} to your attack.", BLOOD[k], gift.name()))) }
    }
    back(p);
    improve(p, run, House::Forge);
}
/// A house, what it can become and what that costs.
pub fn house(p: &mut Canvas, g: &Game, h: House) {
    let Some(run) = g.run() else { return };
    let n = run.home.level(h);
    p.card(800., 440., 760., 560., true);
    p.title(800., 218., 38., BONE, h.name());
    let sizes = SITES[h as usize].3;
    let (w, tall) = sizes[1];
    let k = 250. / tall;
    p.pic(&format!("village/{}-{}", ["den", "market", "forge", "tower"][h as usize], (n > 0) as usize), 570., 420., w * k, 250., WHITE, 1.);
    for i in 1..=3 {
        let y = 320. + (i - 1) as f32 * 84.;
        let c = if i <= n { GOLD } else if i == n + 1 { MILK } else { FAINT };
        p.glyph(Icon::Dot, 724., y, 28., 28., if i <= n { GOLD } else { 0x2b4048 }, 1.);
        p.cap(724., y - 1., 16., if i <= n { INK } else { c }, i);
        p.prose(752., y - 10. * (wrap(h.text(i), 34).len() > 1) as i32 as f32, 18., c, 34, -1, h.text(i));
    }
    if n < 3 {
        let can = run.home.amber >= BUILD[n];
        p.button(690., 640., 260., 72., "", if can { Cmd::Build(h) } else { Cmd::No("Not enough amber.") }, can);
        p.cap(656., 638., 23., if can { 0x2a1a08 } else { GRAY }, if n == 0 { "Repair" } else { "Improve" });
        amber(p, 730., 638., 22., if can { 0x2a1a08 } else { CORAL }, BUILD[n]);
        p.button(930., 640., 180., 64., "Later", Cmd::Close, false);
    } else {
        p.button(800., 640., 220., 68., "Good", Cmd::Close, true);
    }
}
/// What you wear and what you carry.
pub fn bag(p: &mut Canvas, g: &Game) {
    let Some(run) = g.run() else { return };
    let away = run.trip.is_some();
    p.card(800., 450., 1240., 760., true);
    p.title(800., 122., 38., BONE, if away { "Your sack" } else { "Your things" });
    p.center(800., 160., 17., if away { CORAL } else { GRAY }, if away { "If you fall, the sack is lost and somebody takes the best piece." } else { "Safe at home. Click a piece to put it on." });
    // You, dressed.
    p.glow(380., 420., 520., TEAL, 0.14);
    ground_shadow(p, 380., 610., 190., 1.);
    p.puppet(&figure(hero_sheet(run.hero.class), 380., 620., 350., 1., g.now));
    for (s, slot) in SLOTS.into_iter().enumerate() {
        let (x, y) = (604., 262. + s as f32 * 158.);
        match &run.hero.worn[s] {
            Some(i) => {
                let over = p.hit(x, y, 112., 146., Cmd::Unwear(s));
                piece(p, i, x, y, 138., if over { WHITE } else { 0xe4e0d8 });
                if over { p.tip = Some(about(run, i, true)) }
            }
            None => {
                p.rect(x, y, 108., 142., 0x8f7446, 0.6);
                p.rect(x, y, 104., 138., 0x081219, 1.);
                p.center(x, y, 16., FAINT, ["Hand", "Coat", "Charm"][slot as usize]);
            }
        }
    }
    let line = run.hero.set().map_or("Two pieces of one blood lend its gift to your attack.".to_string(), |(g, all)| format!("{} on {}", g.name(), if all > 2 { "every skill" } else { "your attack" }));
    p.center(454., 700., 17., if run.hero.set().is_some() { GOLD } else { GRAY }, line);
    let all = run.packed();
    for i in 0..STASH {
        let (x, y) = (790. + (i % 5) as f32 * 128., 268. + (i / 5) as f32 * 158.);
        let Some(item) = all.get(i) else {
            p.rect(x, y, 104., 138., 0x081219, 0.8);
            continue;
        };
        let over = p.hit(x, y, 116., 150., Cmd::Wear(i));
        if over { p.glow(x, y, 260., GOLD, 0.3) }
        piece(p, item, x, y - if over { 4. } else { 0. }, 138., WHITE);
        if over { p.tip = Some(about(run, item, false)) }
    }
    for k in 0..POCKETS {
        let x = 1078. + k as f32 * 80.;
        match run.hero.tools.get(k) {
            Some(t) => {
                tile(p, &tool_pic(*t), x, 584., 62., WHITE);
                if p.inside(x, 584., 66., 66.) { p.tip = Some(told_good(run, &Good::Tool(*t))) }
            }
            None => p.rect(x, 584., 62., 62., 0x081219, 0.8),
        }
    }
    p.center(1158., 636., 15., GRAY, if run.home.tools.is_empty() || away { "Pockets".to_string() } else { format!("Pockets, {} more at home", run.home.tools.len()) });
    for (k, gift) in GIFTS.into_iter().enumerate() {
        let (x, n) = (770. + k as f32 * 66., run.parts()[k]);
        tile(p, &format!("goods/part-{k}"), x, 700., 48., if n > 0 { WHITE } else { 0x3c474e });
        p.loud(x + 18., 720., 18., if n > 0 { BONE } else { FAINT }, 1., n);
        if p.inside(x, 700., 56., 56.) { p.tip = Some(told_good(run, &Good::Part(gift))) }
    }
    amber(p, 1190., 700., 26., BONE, if away { run.sack.amber } else { run.home.amber });
    p.button(800., 784., 220., 60., "Good", Cmd::Close, true);
}

// ---- the ways down

pub fn nights(n: i32) -> String {
    format!("{n} night{}", if n == 1 { "" } else { "s" })
}
fn prize(p: &mut Canvas, g: &Game, run: &Run, z: &Prize, x: f32, y: f32, s: f32) -> String {
    match z {
        Prize::Nothing => String::new(),
        Prize::Item(i) => {
            piece(p, i, x, y, s, WHITE);
            if p.inside(x, y, s * 0.8, s) { p.tip = Some(about(run, i, false)) }
            i.name.clone()
        }
        Prize::Amber(n) => {
            tile(p, "goods/amber", x, y, s * 0.85, WHITE);
            format!("{n} amber")
        }
        Prize::Page => {
            tile(p, "goods/page", x, y, s * 0.85, WHITE);
            "A page of Mina's diary".into()
        }
        Prize::Kin(h) => {
            let (sheet, size) = wear(h, p.art);
            p.glow(x, y, s * 1.6, GOLD, 0.3);
            p.puppet(&figure(sheet, x, y + s * 0.42, size * s / 190., -1., g.now));
            if p.inside(x, y, s, s) { p.tip = Some((format!("{}, {}", h.name, crate::battle::title(h)), told(h))) }
            if h.known { format!("{}, one of yours", h.name) } else { format!("{}, a {}", h.name, blood_name(h.blood()).to_lowercase()) }
        }
    }
}
/// Three ways down, and what waits at the end of each.
pub fn ways(p: &mut Canvas, g: &Game) {
    let Some(run) = g.run() else { return };
    p.backdrop("fields/map", 0., 0x9aa4ae);
    p.vignette(0.5);
    trail(p, run, 44., 0);
    let trips = &run.home.trips;
    if let [t] = &trips[..] && matches!(t.stops[0].goal, Goal::Elder | Goal::Hart) {
        return summons(p, g, run, t);
    }
    p.whisper(800., 118., 40., BONE, 1., "Which way down?");
    for (i, t) in trips.iter().enumerate() {
        let x = 800. + (i as f32 - (trips.len() - 1) as f32 * 0.5) * 450.;
        let over = p.hit(x, 456., 430., 580., Cmd::Trip(i));
        let y = 456. + (1. - span(g.t, 0.05 + i as f32 * 0.1, 0.35)) * 50. - if over { 8. } else { 0. };
        if over { p.glow(x, y, 900., GOLD, 0.25) }
        p.card(x, y, 430., 580., over);
        p.rect(x, y - 168., 368., 184., 0x05090d, 1.);
        p.stamp(&format!("kit/{}-plate", LAND_ART[t.land]), Some(Rect::new(260., 140., 1412., 700.)), x, y - 168., 362., 178., 0., if over { WHITE } else { 0xcfcfcf }, 1.);
        let name = prize(p, g, run, &t.prize, x, y - 160., 138.);
        p.title(x, y - 48., 25., if over { GOLD } else { MILK }, &t.name);
        p.center(x, y - 16., 17., GOLD, name);
        p.prose(x, y + 12., 16., GRAY, 42, 0, &t.why);
        p.rect(x, y + 64., 330., 1.5, 0x8f7446, 0.8);
        // Who lives there this winter, and what is odd about it.
        for (j, b) in run.lands[t.land].fauna.iter().enumerate() {
            let x = x - 96. + j as f32 * 64.;
            p.pic(&portrait_of((*b, None)), x, y + 98., 62., 50., WHITE, 1.);
            if p.inside(x, y + 98., 60., 50.) { p.tip = Some((b.plural().into(), b.threat().into())) }
        }
        let mut echoes: Vec<&Echo> = t.stops.iter().filter_map(|s| s.echo.as_ref()).collect();
        echoes.sort_by_key(|e| run.echoes.iter().all(|o| o != *e));
        echoes.dedup();
        for (j, e) in echoes.iter().take(2).enumerate() {
            for (k, l) in wrap(&e.why, 44).iter().take(1).enumerate() { p.center(x, y + 146. + (j + k) as f32 * 24., 15., if e.twist.kind() { 0xa7e58a } else { CORAL }, l) }
        }
        let n = t.steps();
        for k in 0..n { p.pic("ui/moon", x + (k as f32 - (n - 1) as f32 * 0.5) * 27., y + 206., 24., 24., WHITE, 1.) }
        p.center(x, y + 234., 15., MILK, format!("{n} stop{}, a night each", if n == 1 { "" } else { "s" }));
        if trips.len() > 1 { p.key(x - 178., y - 246., &(i + 1).to_string()) }
    }
    back(p);
    things(p, run, 400., 838.);
    let edda = run.home.talk.first().map_or("", |s| s.as_str());
    p.pic("folk/edda", 640., 838., 64., 64., WHITE, 1.);
    for (i, l) in wrap(edda, 60).iter().enumerate() { p.whisper_left(686., 830. + i as f32 * 22., 17., MILK, 1., l) }
    p.button(1450., 838., 230., 60., "The Grove", Cmd::Grove, false);
}
/// The night of an Elder, or the last one.
fn summons(p: &mut Canvas, g: &Game, run: &Run, t: &Trip) {
    let goal = t.stops[0].goal;
    let met = run.met(&Road { goal, hard: false, strangers: vec![], board: Board::first(&mut Dice(1)), nights: 1, stop: 0, echo: None });
    let Some(old) = met.first() else {
        // Nobody of the old pack is left to be one.
        p.whisper(800., 122., 44., GOLD, 1., "A stranger is coming up");
        p.whisper(800., 168., 20., MILK, 1., "You finished everybody who could have led them.");
        p.glow(800., 440., 800., GOLD, 0.3);
        p.badge("elder", 800., 440., 200., 0x9a9a9a);
        p.button(800., 806., 320., 80., "Face it", Cmd::Trip(0), true);
        back(p);
        things(p, run, 400., 838.);
        return you(p, g, run);
    };
    let hart = goal == Goal::Hart;
    p.whisper(800., 122., 44., GOLD, 1., if hart { "The last night".to_string() } else { format!("{} is coming up", old.name) });
    p.whisper(800., 168., 20., MILK, 1., if hart { "Everybody you let live is watching." } else if old.family() { "You let it live. Now it leads the pack, and wears two gifts." } else { goal.text() });
    let (sheet, _) = wear(old, p.art);
    p.glow(800., 440., 1000., GOLD, 0.3);
    ground_shadow(p, 800., 610., 330., 1.);
    let mut f = figure(sheet, 800., 620., if hart { 420. } else { 350. }, -1., g.now);
    f.glow = (GOLD, 0.8);
    p.puppet(&f);
    let skill = old.body.skill();
    let all: Vec<(&str, &str, String)> = std::iter::once((skill_icon(skill), skill.name(), skill.text().to_string())).chain(old.gift.into_iter().chain(old.second).map(|x| (gift_icon(x), x.name(), x.text().to_string()))).collect();
    for (j, (icon, name, text)) in all.iter().enumerate() {
        let x = 800. + (j as f32 - (all.len() - 1) as f32 * 0.5) * 120.;
        p.badge(icon, x, 668., 48., WHITE);
        p.center(x, 706., 16., MILK, *name);
        if p.inside(x, 668., 60., 60.) { p.tip = Some((name.to_string(), text.clone())) }
    }
    pack(p, g, &met[1..], vec2(1240., 640.), 0.62, g.t);
    if run.home.stalked { p.whisper(360., 520., 20., 0xa7e58a, 1., "Somebody watched it sleep.") }
    p.button(800., 806., 320., 80., "Face it", Cmd::Trip(0), true);
    back(p);
    things(p, run, 400., 838.);
    you(p, g, run);
}
/// Where the stops lie on the page.
fn spot_of(t: &Trip, i: usize) -> Vec2 {
    let s = &t.stops[i];
    let row: Vec<usize> = (0..t.stops.len()).filter(|&k| t.stops[k].step == s.step).collect();
    let (n, k) = (row.len() as f32, row.iter().position(|&k| k == i).unwrap() as f32);
    let (x, gap) = start_of(t);
    vec2(x + gap * (s.step + 1) as f32, 366. + (k - (n - 1.) * 0.5) * if n > 2. { 158. } else { 196. } + if s.step % 2 == 1 { 12. } else { -12. })
}
/// Where the way begins, and how far apart the stops lie.
fn start_of(t: &Trip) -> (f32, f32) {
    let n = t.steps() as f32;
    let gap = (960. / n).min(300.);
    (740. - gap * n * 0.5, gap)
}
fn way(p: &mut Canvas, a: Vec2, b: Vec2, c: u32, alpha: f32) {
    let n = (a.distance(b) / 17.) as i32;
    for i in 3..n - 3 {
        let k = i as f32 / n as f32;
        let q = a.lerp(b, k) + vec2(0., (k * 6.28).sin() * 9.);
        p.glyph(Icon::Dot, q.x, q.y, 7., 6., c, alpha);
    }
}
/// The map of a trip. Everything on it can be known before you go there.
pub fn map(p: &mut Canvas, g: &Game, roads: &[Road]) {
    let Some(run) = g.run() else { return };
    let Some(t) = &run.trip else { return };
    p.backdrop("fields/map", 0., WHITE);
    trail(p, run, 44., 0);
    let title_y = 116.;
    p.whisper(800., title_y, 34., BONE, 1., &t.name);
    let ahead = t.ahead();
    let open = t.open();
    let start = vec2(start_of(t).0, 366.);
    let at = t.at.map_or(start, |i| spot_of(t, i));
    for (i, s) in t.stops.iter().enumerate() {
        for &n in &s.next { way(p, spot_of(t, i), spot_of(t, n), BONE, if open.contains(&n) && (open.contains(&i) || t.at == Some(i)) { 0.75 } else { 0.18 }) }
    }
    if t.at.is_none() { ahead.iter().for_each(|&i| way(p, start, spot_of(t, i), BONE, 0.75)) }
    if t.at.is_none() { p.pic("goods/home", start.x, start.y, 104., 104., WHITE, 1.) }
    let mut seen = None;
    let pulse = (g.now * 3.).sin() * 0.5 + 0.5;
    for (i, s) in t.stops.iter().enumerate() {
        let c = spot_of(t, i);
        let (next, live) = (ahead.contains(&i), open.contains(&i));
        let over = if next { p.hit(c.x, c.y, 134., 134., Cmd::Stop(i)) } else { p.inside(c.x, c.y, 134., 134.) };
        if over && live { seen = Some(i) }
        let size = if over && next { 132. } else if next { 122. } else { 104. };
        if next { p.glow(c.x, c.y, 230., GOLD, 0.3 + 0.25 * pulse) }
        let tint = if next || t.at == Some(i) { WHITE } else if live { 0xb9bdc2 } else { 0x4c545c };
        let hard = s.kind == Kind::Lair;
        p.rect(c.x, c.y, size + 10., size + 10., 0x05090d, 1.);
        p.rect(c.x, c.y, size + 6., size + 6., if hard { CORAL } else if next { GOLD } else { 0x8f7446 }, if live || t.at == Some(i) { 1. } else { 0.3 });
        match s.kind {
            Kind::Valley | Kind::Lair => p.stamp(goal_icon(s.goal), Some(Rect::new(144., 16., 624., 496.)), c.x, c.y, size, size, 0., tint, 1.),
            k => p.pic(["", "", "goods/light", "goods/cart", "goods/fire", "goods/chest"][k as usize], c.x, c.y, size, size, tint, 1.),
        }
        if hard { p.pic("props/crown", c.x, c.y - size * 0.5 - 6., 46., 31., tint, 1.) }
        if s.next.is_empty() && !matches!(t.prize, Prize::Nothing) { prize(p, g, run, &t.prize, c.x + 136., c.y, 118.); }
        if let Some(e) = s.echo.as_ref().filter(|_| live) {
            // Somebody is waiting, or something is off.
            let q = c + vec2(size * 0.5, -size * 0.5);
            p.glow(q.x, q.y, 100., if e.twist.kind() { TEAL } else { CORAL }, 0.6);
            p.glyph(Icon::Dot, q.x, q.y, 34., 34., if e.twist.kind() { TEAL } else { CORAL }, 1.);
            match &e.who {
                Some(h) => p.pic(&portrait_of(h.blood()), q.x, q.y, 42., 34., WHITE, 1.),
                None => p.cap(q.x, q.y - 1., 19., INK, if e.twist.kind() { "+" } else { "!" }),
            }
        }
        if let Some(x) = s.scene.filter(|_| live) {
            let q = c + vec2(size * 0.5 - 8., -size * 0.5 + 4.);
            p.rect(q.x, q.y, 74., 52., 0x05090d, 1.);
            p.rect(q.x, q.y, 70., 48., GOLD, 1.);
            p.pic(crate::battle::scene::scene_icon(x), q.x, q.y, 66., 44., WHITE, 1.);
        }
        if next && ahead.len() > 1 { p.key(c.x - size * 0.5, c.y - size * 0.5, &(ahead.iter().position(|&a| a == i).unwrap() + 1).to_string()) }
    }
    portrait(p, run.hero.class as usize, at.x - 58., at.y + 52., 74.);
    // The stop you look at, in words.
    let i = seen.or(ahead.first().copied()).unwrap_or(0);
    let s = &t.stops[i];
    p.rect(800., 690., 900., 124., INK, 0.7);
    p.rect(800., 628., 900., 1.5, 0x8f7446, 0.9);
    let head = if s.kind.fight() { format!("{}{}", if s.kind == Kind::Lair { "A lair: " } else { "" }, s.goal.name()) } else { s.kind.name().to_string() };
    p.whisper(800., 648., 27., if seen.is_some() { GOLD } else { MILK }, 1., head);
    p.whisper(800., 678., 17., MILK, 1., if s.kind.fight() { s.goal.text() } else { s.kind.text() });
    let deep = run.deep(i);
    let note = if s.kind == Kind::Lair { "Its leader is strong, and it pays double.".to_string() } else if deep > 0 && s.kind.fight() { "Farther from home they are stronger, and there is more to find.".into() } else { String::new() };
    if let Some(e) = &s.echo {
        p.whisper(800., 707., 18., if e.twist.kind() { 0xa7e58a } else { CORAL }, 1., &e.why);
        p.whisper(800., 733., 16., MILK, 1., format!("{}: {}", e.twist.name(), e.twist.text()));
    } else if let Some(x) = s.scene {
        p.whisper(800., 707., 19., GOLD, 1., x.name());
        p.whisper(800., 733., 17., MILK, 1., x.text());
    } else {
        p.whisper(800., 712., 16., GRAY, 1., note);
    }
    if let Some(r) = roads.iter().find(|r| r.stop == i) {
        let mut all = run.met(r);
        if !matches!(r.goal, Goal::Hart | Goal::Elder) && !r.hard && r.echo.is_none() { all.sort_by_key(|h| h.id) }
        if s.scene == Some(Scene::Duel) { all = run.met(r)[..1].to_vec() }
        pack(p, g, &all, vec2(800., 856.), 0.6, g.t);
    }
    if t.at.is_some() {
        let over = p.button(165., 772., 250., 66., "Go home  [H]", Cmd::GoHome, false);
        if over { p.tip = Some(("Go home".into(), "With everything in your sack. What waits at the end stays there.".into())) }
    } else {
        p.button(165., 772., 250., 60., "Not this way", Cmd::Turn, false);
    }
    things(p, run, 165., 846.);
    you(p, g, run);
}

// ---- what happens on the way

/// What a valley or a chest left you.
pub fn spoils(p: &mut Canvas, g: &Game, s: &Spoils) {
    let Some(run) = g.run() else { return };
    p.backdrop("fields/ridge", 0., 0x8c97ad);
    p.vignette(0.8);
    p.glow(800., 380., 1100., GOLD, 0.22);
    p.whisper(800., 92., 46., GOLD, 1., if s.prize { "This is what you came for" } else { "In your sack" });
    let mut small: Vec<(String, String, (String, String))> = vec![];
    if s.xp > 0 { small.push(("ui/gem".into(), format!("{} XP", s.xp), ("Experience".into(), "A level brings a boon.".into()))) }
    if s.amber > 0 { small.push(("goods/amber".into(), format!("{} amber", s.amber), ("Amber".into(), "Spend it in the village.".into()))) }
    for (k, gift) in GIFTS.into_iter().enumerate().filter(|k| s.parts[k.0] > 0) { small.push((format!("goods/part-{k}"), format!("{} x {}", s.parts[k], part_name(gift).to_lowercase()), told_good(run, &Good::Part(gift)))) }
    for t in &s.tools { small.push((tool_pic(*t), t.name().into(), told_good(run, &Good::Tool(*t)))) }
    let (y, big) = if s.items.is_empty() { (420., 1.7) } else { (188., 1.) };
    let gap = (1300. / small.len().max(1) as f32).min(190. * big);
    for (i, (icon, name, tip)) in small.iter().enumerate() {
        let x = 800. + (i as f32 - (small.len() - 1) as f32 * 0.5) * gap;
        let k = ease(span(g.t, 0.1 + i as f32 * 0.09, 0.3));
        if icon.starts_with("ui/") { p.pic(icon, x, y, 72. * k * big, 72. * k * big, WHITE, 1.) } else { tile(p, icon, x, y, 78. * k * big, WHITE) }
        p.whisper(x, y + 40. * big + 20., 15. + 5. * big, MILK, k, name);
        if p.inside(x, y, gap, 110. * big) { p.tip = Some(tip.clone()) }
    }
    for (i, it) in s.items.iter().enumerate() {
        let x = 800. + (i as f32 - (s.items.len() - 1) as f32 * 0.5) * 330.;
        gear_card(p, g, run, it, x, 512., i, None);
        let worn = run.hero.worn.iter().flatten().any(|w| w == it);
        match run.packed().iter().position(|o| o == it) {
            Some(k) => { p.button(x, 762., 200., 56., "Put it on", Cmd::Wear(k), false); }
            None if worn => p.whisper(x, 762., 19., TEAL, 1., "You wear it"),
            None => {}
        }
    }
    p.button(800., 842., 300., 74., "Go on", Cmd::Proceed, true);
}
/// Somebody beside the path, with two offers.
pub fn meet(p: &mut Canvas, g: &Game, m: &Meet) {
    let Some(run) = g.run() else { return };
    p.backdrop("fields/roads", 0., 0x8c98a8);
    p.vignette(0.7);
    let a = span(g.t, 0., 0.5);
    let (sheet, size) = wear(&m.who, p.art);
    p.glow(420., 520., 760., BONE, 0.2);
    ground_shadow(p, 420., 700., size * 1.2, a);
    let mut f = figure(sheet, 420. - 120. * (1. - a), 712., size * 2.05, 1., g.now);
    (f.fade, f.glow) = (a, (BONE, 0.7));
    if a < 1. { walk(&mut f, Some(m.who.body), 0.99 * a) }
    p.puppet(&f);
    p.whisper(420., 760., 28., GOLD, a, &m.who.name);
    p.whisper(420., 792., 17., MILK, a, crate::battle::title(&m.who));
    if p.inside(420., 560., 300., 380.) { p.tip = Some((m.who.name.clone(), told(&m.who))) }
    for (i, l) in wrap(&m.text, 40).iter().enumerate() { p.whisper(1050., 200. + i as f32 * 40., 30., BONE, a, l) }
    for (i, (cost, gain)) in m.ways.iter().enumerate() {
        let (x, y) = (1050., 370. + i as f32 * 170.);
        let can = run.can_pay(cost);
        let over = p.hit(x, y, 620., 150., if can { Cmd::Meet(Some(i)) } else { Cmd::No("You can't pay that.") });
        let y = y - if over && can { 5. } else { 0. };
        if over && can { p.glow(x, y, 760., GOLD, 0.25) }
        p.card(x, y, 620., 150., over && can);
        match gain {
            Gain::Item(it) => piece(p, it, x - 232., y - 2., 100., WHITE),
            Gain::Tool(t) => tile(p, &tool_pic(*t), x - 232., y - 2., 88., WHITE),
            Gain::Parts(g, _) => tile(p, &format!("goods/part-{}", *g as usize), x - 232., y - 2., 88., WHITE),
            Gain::Amber(_) => tile(p, "goods/amber", x - 232., y - 2., 88., WHITE),
            Gain::Xp(_) => p.pic("ui/gem", x - 232., y - 2., 84., 84., WHITE, 1.),
            Gain::Kin | Gain::Friend => p.pic(&portrait_of(m.who.blood()), x - 232., y - 2., 112., 90., WHITE, 1.),
        }
        p.title_left(x - 164., y - 18., 24., if over && can { GOLD } else { MILK }, gain.name(&m.who));
        p.left(x - 164., y + 22., 18., if can { CORAL } else { GRAY }, cost.text());
        p.key(x + 280., y - 48., &(i + 1).to_string());
        if over && let Gain::Item(it) = gain { p.tip = Some(about(run, it, false)) }
        if over && matches!(gain, Gain::Kin) && run.home.full() { p.tip = Some(("The Den is full".into(), "It will wait below and help you once.".into())) }
    }
    p.button(1050., 720., 240., 64., "Walk on", Cmd::Meet(None), false);
    things(p, run, 165., 846.);
    you(p, g, run);
}
pub fn tinker(p: &mut Canvas, g: &Game) {
    let Some(run) = g.run() else { return };
    p.backdrop("fields/roads", 0., 0x7c8798);
    p.vignette(0.7);
    p.rect(800., 446., 1240., 420., INK, 0.55);
    p.pic("folk/tinker", 300., 392., 270., 270., WHITE, 1.);
    p.whisper(300., 556., 26., GOLD, 1., "The Tinker");
    p.whisper(300., 590., 17., MILK, 1., "\"I found it. It was nobody's.\"");
    p.whisper(890., 150., 36., BONE, 1., "A cart beside the path");
    amber(p, 1330., 200., 28., BONE, run.purse());
    shelf(p, run, 650., 380.);
    p.whisper(746., 690., 18., MILK, 1., "Yours. Click a thing to sell it.");
    sellables(p, run, 742.);
    p.button(1450., 856., 230., 62., "Go on", Cmd::Proceed, true);
}
pub fn fire(p: &mut Canvas, g: &Game) {
    let Some(run) = g.run() else { return };
    p.backdrop("fields/roads", 0., 0x6c7484);
    p.vignette(0.8);
    let flick = 1. + 0.05 * (g.now * 8.).sin();
    p.glow(800., 400., 1100. * flick, 0xff8a3c, 0.35);
    p.whisper(800., 110., 44., BONE, 1., "Somebody left a fire burning");
    p.pic("props/fire", 800., 480., 300., 250. * flick, WHITE, 1.);
    ground_shadow(p, 560., 580., 180., 1.);
    p.puppet(&figure(hero_sheet(run.hero.class), 560., 590., 300., 1., g.now));
    if let Some((b, _)) = &run.beast {
        let (sheet, size) = wear(b, p.art);
        ground_shadow(p, 1030., 580., size, 1.);
        p.puppet(&figure(sheet, 1030., 590., size * 1.3, -1., g.now));
    }
    let name = run.beast.as_ref().map(|b| b.0.name.clone());
    let ways = [("Sleep".to_string(), match (run.rest(), run.beast.as_ref().is_some_and(|b| b.1)) { (0, false) => "You aren't tired.".into(), (0, true) => "Your beast stops limping.".into(), (n, false) => format!("+{n} HP."), (n, true) => format!("+{n} HP, and it stops limping.") }), (name.as_ref().map_or("Train your beast".into(), |n| format!("Train {n}")), if name.is_some() { "It gains a level.".into() } else { "Nobody walks with you.".to_string() }), ("Keep watch".into(), "+4 XP.".into())];
    for (i, (head, text)) in ways.into_iter().enumerate() {
        let (x, y) = (440. + i as f32 * 360., 726.);
        let can = i != 1 || name.is_some();
        let over = can && p.hit(x, y, 340., 140., Cmd::Fire(i));
        if over { p.glow(x, y, 480., GOLD, 0.25) }
        p.card(x, y, 340., 140., over);
        p.title(x, y - 22., 26., if !can { FAINT } else if over { GOLD } else { MILK }, head);
        p.center(x, y + 24., 16., if can { MILK } else { FAINT }, text);
        if can { p.key(x - 142., y - 44., &(i + 1).to_string()) }
    }
    p.whisper(800., 846., 17., GRAY, 1., format!("{} HP {}/{}", run.hero.class.name(), run.hero.hp, run.hero.max_hp));
}
