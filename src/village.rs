//! The village, and everything between two hunts.
use crate::{battle::*, game::*, night::count, pages::{figure, ground_shadow, trail}, paint::*, show::*};
use crate::kit::*;
use nights_rules::*;
use std::cmp::Reverse;

/// Where you are in the village.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Place {
    #[default]
    Village,
    Den,
    Market,
    Forge,
    /// Where tonight's hunts begin.
    Roads,
}
const BLOOD: [&str; 6] = ["fox", "shell", "moth", "boar", "toad", "newt"];
pub const FACES: [&str; 4] = ["edda", "orrin", "tamsin", "bly"];
/// A gold line round a picture.
const BRASS: u32 = 0x8f7446;

// ---- small things that come back on many pages
fn gear_pic(i: &Item) -> String {
    format!("gear/{}-{}", BLOOD[i.gift as usize], ["hand", "coat", "charm"][i.slot as usize])
}
pub fn tool_pic(t: Tool) -> String {
    ["goods/cake", "goods/firepot", "goods/snare"][t as usize].into()
}
pub fn good_pic(g: &Good) -> String {
    match g {
        Good::Item(i) => gear_pic(i),
        Good::Tool(t) => tool_pic(*t),
        Good::Part(g, _) => format!("goods/part-{}", *g as usize),
        Good::Amber(_) => "goods/amber".into(),
    }
}
/// A piece of gear, `h` high.
fn piece(p: &mut Canvas, i: &Item, x: f32, y: f32, h: f32, c: u32, edge: u32) {
    framed(p, &gear_pic(i), x, y, h * 0.75, h, c, edge)
}
/// Something you can own, `h` high.
pub fn good(p: &mut Canvas, g: &Good, x: f32, y: f32, h: f32, c: u32) {
    framed(p, &good_pic(g), x, y, if let Good::Item(_) = g { h * 0.75 } else { h }, h, c, BRASS)
}
#[expect(clippy::too_many_arguments)]
fn framed(p: &mut Canvas, name: &str, x: f32, y: f32, w: f32, h: f32, c: u32, edge: u32) {
    p.rect(x, y, w + 8., h + 8., 0x05090d, 1.);
    p.rect(x, y, w + 5., h + 5., edge, 1.);
    p.pic(name, x, y, w, h, c, 1.);
}
/// A drop of amber and how much.
fn amber(p: &mut Canvas, x: f32, y: f32, s: f32, c: u32, n: impl ToString) {
    p.pic("goods/amber", x, y, s * 1.35, s * 1.35, WHITE, 1.);
    say(p, x + s * 0.85, y, s, c, -1, n);
}
/// How much amber you have.
fn purse(p: &mut Canvas, run: &Run) {
    p.pic("gen/glow", 150., 44., 480., 130., 0x04090d, 0.85);
    amber(p, 66., 44., 28., BONE, run.camp.amber);
    // How you are. What you buy, and where you go, hangs on it.
    let (hp, max) = (run.hero.hp, run.hero.max_hp);
    p.pic("ui/heart", 170., 44., 30., 27., WHITE, 1.);
    say(p, 192., 43., 28., if hp * 3 <= max { CORAL } else { BONE }, -1, hp);
    say(p, 192. + if hp > 9 { 38. } else { 22. }, 46., 18., MILK, -1, format!("of {max}"));
}
/// Plain words that stay sharp on a painting.
fn say(p: &mut Canvas, x: f32, y: f32, px: f32, c: u32, align: i8, v: impl ToString) {
    let v = v.to_string();
    for (dx, dy, a) in [(-1., 1., 0.6), (1.5, 2., 0.9)] { p.text(x + dx, y + dy, px, 0x04090d, a, 1, align, &v) }
    p.text(x, y, px, c, 1., 1, align, v);
}
/// As narrow as it can be without one more line: no word stands alone on the last one.
pub fn even(v: &str, wide: usize) -> Vec<String> {
    let most = wrap(v, wide);
    (wide / 2..wide).map(|w| wrap(v, w)).find(|l| l.len() == most.len()).unwrap_or(most)
}
/// Several lines of them, and where the last one stands.
#[expect(clippy::too_many_arguments)]
fn tell(p: &mut Canvas, x: f32, y: f32, px: f32, c: u32, align: i8, wide: usize, v: &str) -> f32 {
    let mut at = y;
    for (i, l) in even(v, wide).iter().enumerate() {
        at = y + i as f32 * px * 1.25;
        say(p, x, at, px, c, align, l);
    }
    at
}
/// Pictures and words in one centred row.
enum Bit<'a> {
    Say(&'a str, u32),
    Gift(Gift),
    Way(Way),
}
fn row(p: &mut Canvas, x: f32, y: f32, px: f32, bits: &[Bit]) {
    let pic = px * 1.7;
    let wide: Vec<f32> = bits.iter().map(|b| if let Bit::Say(v, _) = b { p.art.letters.line(1, px, v).wide } else { pic }).collect();
    let gap = px * 0.5;
    let mut at = x - (wide.iter().sum::<f32>() + gap * (bits.len() - 1) as f32) * 0.5;
    for (b, w) in bits.iter().zip(wide) {
        match b {
            Bit::Say(v, c) => say(p, at, y, px, *c, -1, v),
            Bit::Gift(g) => p.badge(gift_icon(*g), at + w * 0.5, y, pic, WHITE),
            Bit::Way(v) => crate::night::emblem(p, *v, at + w * 0.5, y, pic * 1.15, 1.),
        }
        at += w + gap;
    }
}
fn back(p: &mut Canvas) {
    p.button(130., 838., 180., 64., "Back", Cmd::Place(Place::Village), false);
}
/// The name of somebody on a busy picture.
pub fn tag(p: &mut Canvas, x: f32, y: f32, px: f32, c: u32, text: &str) {
    let w = p.art.letters.line(1, px, text).wide + 24.;
    p.rect(x, y, w, px * 1.55, INK, 0.72);
    say(p, x, y - 1., px, c, 0, text);
}
/// How high the head is, as a part of the cell.
pub fn head(h: &Hunter) -> f32 {
    [0.66, 0.74, 0.84, 0.76, 0.68, 0.62, 0.92][h.body as usize]
}
// ---- the village

/// Where a house stands, where its sign hangs, how large its painting is, and by how much it is drawn smaller.
const SITES: [(&str, Option<Place>, Vec2, Vec2, (f32, f32), f32); 4] = [
    ("Den", Some(Place::Den), vec2(336., 646.), vec2(336., 676.), (363., 375.), 0.7),
    ("Market", Some(Place::Market), vec2(232., 386.), vec2(232., 414.), (345., 386.), 0.66),
    ("Forge", Some(Place::Forge), vec2(1404., 386.), vec2(1404., 414.), (401., 458.), 0.62),
    ("Bell tower", None, vec2(832., 254.), vec2(0., 0.), (277., 463.), 0.38),
];
/// The lanterns in the painting.
const LANTERNS: [(f32, f32); 6] = [(644., 338.), (981., 338.), (264., 474.), (1347., 474.), (712., 594.), (900., 594.)];
/// The feet of a house.
pub fn site(i: usize) -> Vec2 {
    SITES[i].2
}
/// Whether there is something to do in a house right now.
fn calls(run: &Run, at: Place) -> bool {
    match at {
        Place::Den => run.beasts.len() < run.leads() && !run.camp.den.is_empty(),
        Place::Forge => Item::all().any(|i| run.forges(i)),
        _ => false,
    }
}
/// The house under the cursor. A sign that hangs over another house still belongs to its own.
fn pointed(p: &Canvas) -> Option<usize> {
    let all = || SITES.iter().enumerate().filter(|s| s.1.1.is_some());
    all().find(|(_, s)| p.inside(s.3.x, s.3.y, 160., 48.)).or_else(|| all().find(|(_, s)| p.inside(s.2.x, s.2.y - s.4.1 * s.5 * 0.45, s.4.0 * s.5, s.4.1 * s.5))).map(|s| s.0)
}
/// One house with its light and its smoke.
pub fn house_at(p: &mut Canvas, g: &Game, i: usize) {
    let (_, at, feet, _, (w, tall), k) = SITES[i];
    let (w, tall) = (w * k, tall * k);
    let over = g.menu.is_none() && pointed(p) == Some(i);
    if over { p.hot = at.map(Cmd::Place) }
    ground_shadow(p, feet.x, feet.y - 4., w * 0.9, 1.);
    p.glow(feet.x, feet.y - tall * 0.3, w * 2., 0xffb45a, 0.22 + 0.05 * (g.now * 2.3 + feet.x).sin());
    if over { p.glow(feet.x, feet.y - tall * 0.45, w * 2.3, GOLD, 0.45) }
    let pic = format!("village/{}-1", ["den", "market", "forge", "tower"][i]);
    match p.falls(feet) {
        Some((light, lamp)) => p.lit(&pic, feet.x, feet.y - tall * 0.5, w, tall, false, light * if over { 1.25 } else { 1.08 }, lamp, 0.),
        None => p.pic(&pic, feet.x, feet.y - tall * 0.5, w, tall, WHITE, 1.),
    }
    if i == 2 { crate::town::smoke(p, g.now, feet.x + w * 0.2, feet.y - tall * 0.95, 0.8) }
}
/// Its name on a sign, and one mark if something waits for you inside.
fn sign(p: &mut Canvas, g: &Game, run: &Run, i: usize) {
    let (name, Some(at), _, sign, ..) = SITES[i] else { return };
    let over = pointed(p) == Some(i);
    p.plate(sign.x, sign.y, 160., 46., false, if over { WHITE } else { 0xe8e4dc });
    p.cap(sign.x, sign.y - 1., 20., if over { GOLD } else { BONE }, name);
    if !calls(run, at) { return }
    let (x, y) = (sign.x + 76., sign.y - 20. + (g.now * 3.).sin() * 3.);
    p.glow(x, y, 76., GOLD, 0.7);
    p.glyph(Icon::Dot, x, y, 26., 26., GOLD, 1.);
    p.cap(x, y - 1., 18., INK, "!");
}
pub fn village(p: &mut Canvas, g: &Game) {
    let Some(run) = g.run() else { return };
    // Tonight's stages stand ready before you look at them.
    for r in &run.roads { p.art.get(crate::battle::place(&r.board).plate); }
    if run.hunt == HUNTS { p.art.get("units/hart"); }
    p.backdrop("fields/village", 0., WHITE);
    // The moon over the ridge, and every lantern on the bridges.
    let flick = |i: usize| 1. + 0.05 * (g.now * 7.3 + i as f32 * 2.1).sin() + 0.04 * (g.now * 12.7 + i as f32).sin();
    let mut light = Light { room: vec3(0.86, 0.95, 1.12), sun: 0.3, shine: 0.3, grade: 0.35, beam: vec3(0.42, 0.72, 1.35), sky: -999., lamps: vec![] };
    light.lamps = LANTERNS.iter().enumerate().map(|(i, &(x, y))| (vec2(x, y + 22.), 235. * flick(i), 0.62 * flick(i), 0xffa84c)).collect();
    p.light(&light);
    p.hour = Some(light);
    // The Hart sinks: every night the dark below stands a little higher.
    let night = run.night() as f32;
    p.glyph(Icon::ShadeBottom, 800., 790. - 4.5 * night, 5000., 240. + 9. * night, 0x040a10, 0.35 + 0.012 * night);
    for i in 0..26 {
        let k = (g.now * (0.05 + 0.02 * (i % 3) as f32) + i as f32 * 0.618).fract();
        p.glow((i as f32 * 127.) % 1600. + (g.now * 0.5 + i as f32).sin() * 30., k * 900., 8. + (i % 3) as f32 * 4., 0xe8f0ff, 0.5);
    }
    g.town.draw(p, g, run);
    p.hour = None;
    for i in 0..SITES.len() { sign(p, g, run, i) }
    trail(p, run, 44.);
    purse(p, run);
    if g.menu.is_none() { g.town.talk(p) }
    let hunt = if run.hunt == HUNTS { "Face the White Hart" } else if run.elder() { "Face the Elder" } else { "Hunt" };
    if p.button(800., 838., 380., 84., hunt, Cmd::Place(Place::Roads), true) { p.glow(800., 690., 420., TEAL, 0.5) }
    p.small(1552., 42., Icon::Menu, Cmd::Open(Menu::Pause), "Menu");
}

// ---- tonight's hunts

/// A window onto it, `from` pixels of the painting wide and `sky` of them cut away above.
#[expect(clippy::too_many_arguments)]
fn window(p: &mut Canvas, r: &Road, x: f32, y: f32, w: f32, h: f32, from: f32, sky: f32, c: u32) {
    p.stamp(crate::battle::place(&r.board).plate, Some(Rect::from_corners(vec2(836. - from * 0.5, sky), vec2(836. + from * 0.5, sky + from * h / w))), x, y, w, h, 0., c, 1.);
}
/// Whoever will wear the crown if you hunt the Alpha.
fn alpha(run: &Run) -> Option<&Hunter> {
    run.wood.iter().max_by_key(|h| (h.age, h.max_hp(), Reverse(h.id)))
}
/// The valley as it lies there, small: its water, its rocks and thorns, and what you came for in its place. `y` is the middle of the ground.
fn valley(p: &mut Canvas, g: &Game, run: &Run, r: &Road, x: f32, y: f32) {
    let (b, land) = (&r.board, crate::battle::place(&r.board).land);
    let near = |h: Hex| 0.8 + 0.07 * h.1 as f32;
    let spot = |h: Hex| vec2(x + (h.0 as f32 + (h.1 & 1) as f32 * 0.5 - 3.75) * 55. * near(h), y + [-30., -17., -2., 14., 32.][h.1 as usize]);
    let salt = |h: Hex| (h.0 * 7 + h.1 * 13 + b.view as i32 * 5) as usize;
    for rim in [false, true] { for h in Hex::all() {
        let (name, c) = match b.tile(h) { Tile::Water => ("pool", WHITE), Tile::Pit => ("pit", WHITE), Tile::Ice => ("ice", 0xc4d4e8), _ => continue };
        for i in if rim { 1..7 } else { 0..1 } {
            // The rims lie in this order in their sheet, and only where the neighbour is something else.
            if rim && { let o = h.step(i - 1); o.valid() && b.tile(o) == b.tile(h) } { continue }
            let cut = Rect::new(i as f32 * 378. + 0.5, 0.5, i as f32 * 378. + 377.5, 290.5);
            p.stamp(&format!("kit/{land}-{name}"), Some(cut), spot(h).x, spot(h).y, 58. * near(h), 24. * near(h), 0., c, 1.);
        }
    } }
    // Brambles lie flat, as they do in the hunt.
    for h in Hex::all().filter(|&h| b.tile(h) == Tile::Thorn) { p.stamp("kit/hollow-bramble", Some(Rect::new(0., 0., 512., 390.)), spot(h).x, spot(h).y, 60. * near(h), 26. * near(h), 0., WHITE, 1.) }
    let sites = b.sites.iter().enumerate().map(|(i, &h)| (h, Some(i)));
    // The crowned one stands where there is room.
    let mut all: Vec<(Hex, Option<usize>)> = Hex::all().filter(|&h| b.tile(h) == Tile::Rock).map(|h| (h, None)).chain(sites).collect();
    if r.goal == Goal::Alpha { all.push((Hex(4, 2), Some(0))) }
    all.sort_by_key(|q| (q.0.1, q.1.is_some()));
    for (h, site) in all {
        let (at, k) = (spot(h), near(h));
        let Some(_) = site else {
            let (kind, w, tall) = (["rock", "stone", "rock"][salt(h) % 3], 58., 0.95);
            // Nothing hides the one who wears the crown.
            if r.goal == Goal::Alpha && h.1 > 2 && (3..6).contains(&h.0) { continue }
            ground_shadow(p, at.x, at.y + 6., w * k, 0.8);
            p.pic(&format!("kit/{land}-{kind}"), at.x, at.y + 9. - w * tall * k * 0.5, w * k, w * tall * k, WHITE, 1.);
            continue
        };
        aim(p, g, run, r, at.x, at.y + 6., k)
    }
}
/// What you came for, on its feet at `y`.
fn aim(p: &mut Canvas, g: &Game, run: &Run, r: &Road, x: f32, y: f32, k: f32) {
    match r.goal {
        Goal::Lanterns => {
            p.glow(x, y - 44. * k, 190. * k + 10. * (g.now * 9. + x).sin(), 0xffb84a, 0.7);
            ground_shadow(p, x, y, 60. * k, 1.);
            p.pic("props/lantern-lit", x, y - 53. * k, 57. * k, 113. * k, WHITE, 1.);
        }
        Goal::Stones => {
            p.glow(x, y - 46. * k, 200. * k, GOLD, 0.45);
            ground_shadow(p, x, y, 90. * k, 1.);
            p.pic("props/idol", x, y - 52. * k, 86. * k, 110. * k, WHITE, 1.);
        }
        Goal::Cage => {
            let Some(Prize::Cub(h)) = &r.prize else { return };
            let (sheet, size) = wear(h, p.art);
            ground_shadow(p, x, y, 150., 1.);
            p.glow(x, y - 60., 330., BONE, 0.35);
            p.pic("props/cage", x, y - 70., 146., 157., WHITE, 1.);
            dressed(p, &Puppet { look: 0.12, ..figure(sheet, x, y - 12., size * 0.7, -1., g.now) }, h, false);
            p.pic("props/cage", x, y - 70., 146., 157., WHITE, 0.24);
        }
        _ => if let Some(h) = alpha(run) {
            let (sheet, size) = wear(h, p.art);
            p.glow(x, y - 70., 330., GOLD, 0.3);
            ground_shadow(p, x, y, size * 0.6, 1.);
            dressed(p, &Puppet { glow: (GOLD, 0.6), ..figure(sheet, x, y + 6., size, -1., g.now) }, h, true);
        }
    }
}
/// The prize in words, and what it means for you.
fn worth(run: &Run, prize: &Prize) -> (String, String) {
    match prize {
        Prize::Good(q @ Good::Part(k, _)) => (q.name(), format!("You have {}, and {PIECE} make a piece.", run.camp.parts[*k as usize])),
        Prize::Good(q @ Good::Amber(_)) => (q.name(), format!("You have {}.", run.camp.amber)),
        Prize::Good(q) => (q.name(), q.text()),
        Prize::Heart(k) => (format!("{k} more max HP"), "For good.".into()),
        Prize::Cub(h) => (format!("{}, {}", h.name, title(h).to_lowercase()), String::new()),
    }
}
/// The trait a beast at your side gives your attack.
fn lends(h: &Hunter) -> Gift {
    h.gift.unwrap_or(h.body.gift())
}
/// Your attack with a trait on it, in two pictures.
fn gives(p: &mut Canvas, run: &Run, gift: Gift, x: f32, y: f32, s: f32) {
    p.badge(skill_icon(run.hero.class.kit()[0]), x, y, s, WHITE);
    p.badge(gift_icon(gift), x + s * 1.42, y, s, WHITE);
    p.cap(x + s * 0.71, y - 1., s * 0.5, GOLD, "+");
}
/// Tonight's hunts, each a window onto its stage, and below them everybody who waits out there.
pub fn roads(p: &mut Canvas, g: &Game) {
    let Some(run) = g.run() else { return };
    p.backdrop("fields/wood", 0., 0xd4dae6);
    p.vignette(0.55);
    trail(p, run, 34.);
    purse(p, run);
    let mut marked = None;
    if let [r] = &run.roads[..] { single(p, g, run, r) } else {
        band(p, 86., 34., 0.55);
        p.whisper(800., 86., 38., BONE, 1., format!("Night {}. Where will you hunt?", run.night()));
        for (i, r) in run.roads.iter().enumerate() {
            let x = 800. + (i as f32 - (run.roads.len() - 1) as f32 * 0.5) * 508.;
            if card(p, g, run, r, i, x) && r.goal == Goal::Alpha { marked = alpha(run).map(|h| h.id) }
        }
    }
    let pack: Vec<&Hunter> = run.wood.iter().filter(|h| !run.elder() || Some(h.id) != run.heir().map(|e| e.id)).collect();
    p.pic("gen/glow", 800., 548., 2100., 190., 0x05090d, 0.9);
    // With the cursor on the band it shows whom each line means, else on whom the cursor lies.
    let band = (518. ..578.).contains(&p.mouse.y);
    let meant = if band { becoming(p, run, &pack, 800., 548.) } else { None };
    match herd(p, g, &pack, marked, meant.as_deref()) {
        _ if band => {}
        Some(h) => about(p, h, 800., 548.),
        None => { becoming(p, run, &pack, 800., 548.); }
    }
    back(p);
}
/// One hunt: what you do there, what you get for it, and what else happens. True under the cursor.
fn card(p: &mut Canvas, g: &Game, run: &Run, r: &Road, i: usize, x: f32) -> bool {
    const W: f32 = 488.;
    const SKY: f32 = 244.;
    let over = p.hit(x, 317., W, 390., Cmd::Road(i));
    let top = 122. - if over { 6. } else { 0. };
    if over { p.glow(x, 317., 1000., GOLD, 0.4) }
    p.rect(x, top + 195., W + 12., 402., 0x05090d, 1.);
    p.rect(x, top + 195., W + 6., 396., if over { GOLD } else { BRASS }, 1.);
    window(p, r, x, top + SKY * 0.5, W, SKY, 1000., 70., if over { WHITE } else { 0xe4e6ec });
    valley(p, g, run, r, x, top + 196.);
    // What else happens there.
    if let Some(s) = r.scene {
        let (sx, sy) = (x + W * 0.5 - 64., top + 46.);
        framed(p, scene_pic(s), sx, sy, 104., 70., WHITE, BRASS);
        tag(p, sx, sy + 52., 17., BONE, s.name());
        if p.inside(sx, sy + 10., 110., 100.) { p.tip = Some((s.name().into(), s.text().into())) }
    }
    let foot = top + SKY;
    p.rect(x, foot + 73., W, 146., 0x0b1c25, 1.);
    p.glyph(Icon::ShadeTop, x, foot + 30., W, 60., 0x2a4a52, 0.5);
    let left = x - W * 0.5 + 20.;
    p.title_left(left, foot + 24., 29., if over { GOLD } else { BONE }, r.goal.name());
    let what = if let (Goal::Alpha, Some(h)) = (r.goal, alpha(run)) { format!("Beat {}, the crowned one.", h.name) } else { r.goal.text().into() };
    say(p, left, foot + 50., 16.5, MILK, -1, what);
    p.rect(x, foot + 67., W - 40., 1.5, BRASS, 0.5);
    let Some(prize) = &r.prize else { return over };
    let (y, words) = (foot + 107., left + 78.);
    let pic = left + 30.;
    match prize {
        Prize::Good(q @ Good::Item(_)) => good(p, q, pic, y, 66., WHITE),
        Prize::Good(q) => good(p, q, pic, y, 60., WHITE),
        Prize::Heart(_) => {
            framed(p, "gen/white", pic, y, 60., 60., 0x12313c, BRASS);
            p.pic("ui/heart", pic, y, 48., 43., WHITE, 1.);
        }
        Prize::Cub(h) => {
            framed(p, "gen/white", pic, y, 60., 60., 0x12313c, BRASS);
            let (sheet, size) = wear(h, p.art);
            dressed(p, &figure(sheet, pic, y + 25., size * 0.34, 1., g.now), h, false);
        }
    }
    let (name, text) = worth(run, prize);
    say(p, words, foot + 92., 21., GOLD, -1, name);
    if let Prize::Cub(h) = prize { gives(p, run, lends(h), words + 14., foot + 121., 26.); say(p, words + 74., foot + 121., 16., MILK, -1, lends(h).graft()) }
    else if text.len() < 46 { say(p, words, foot + 119., 16., MILK, -1, &text) } else { tell(p, words, foot + 114., 16., MILK, -1, 44, &text); }
    p.key(x + W * 0.5 - 20., foot + 126., &(i + 1).to_string());
    over
}
fn scene_pic(s: Scene) -> &'static str {
    crate::battle::scene::scene_icon(s)
}
/// How many of the way's victims there were, as you would say it.
fn deed(w: Way, n: i32) -> String {
    match w {
        Way::Shot => format!("You shot {n}."),
        Way::Strike => format!("You struck down {n}."),
        Way::Slam => format!("You slammed {n}."),
        Way::Fire => format!("You burnt {n}."),
        Way::Kin => format!("You let {n} kill each other."),
        Way::Venom => format!("You poisoned {n}."),
    }
}
/// The one that waits tonight: an Elder, or the Hart, with what it has learned from you.
fn single(p: &mut Canvas, g: &Game, run: &Run, r: &Road) {
    let last = run.hunt == HUNTS;
    let Some(h) = (if last { Some(run.hart()) } else { run.heir() }) else { return };
    let (x, y, w, tall) = (800., 292., 1500., 440.);
    let over = p.hit(x, y, w, tall, Cmd::Road(0));
    if over { p.glow(x, y, 2300., GOLD, 0.25) }
    p.rect(x, y, w + 12., tall + 12., 0x05090d, 1.);
    p.rect(x, y, w + 6., tall + 6., if over { GOLD } else { BRASS }, 1.);
    window(p, r, x, y, w, tall, 1672., 0., WHITE);
    let (sheet, size) = wear(&h, p.art);
    let size = size * if last { 1.42 } else { 1.95 };
    let (fx, fy) = (380., y + tall * 0.5 - 30.);
    p.glow(fx, fy - size * 0.4, 700., if last { BONE } else { CORAL }, 0.35);
    p.stamp("gen/fade", None, 600., y, tall, 380., std::f32::consts::FRAC_PI_2, 0x06121a, 0.86);
    p.rect(1170., y, 760., tall, 0x06121a, 0.86);
    ground_shadow(p, fx, fy, size * 0.62, 1.);
    dressed(p, &Puppet { glow: (if last { BONE } else { CORAL }, 0.6), ..figure(sheet, fx, fy + 8., size, 1., g.now) }, &h, true);
    let left = 740.;
    say(p, left, y - 190., 19., GOLD, -1, if last { "The last hunt" } else { "The Elder of the wood" });
    p.title_left(left, y - 154., 48., BONE, &h.name);
    say(p, left, y - 112., 19., MILK, -1, if last { "It felt every one of them die, and it remembers how.".into() } else { format!("{}. It has lived through {} of your hunts.", title(&h), count(h.age.max(1) as usize).to_lowercase()) });
    let mut line = y - 62.;
    if last {
        // Everything this winter taught it, the most first.
        let mut ways: Vec<(i32, Way)> = WAYS.into_iter().map(|w| (run.lessons[w as usize], w)).filter(|l| l.0 > 0).collect();
        ways.sort_by_key(|l| (-l.0, l.1));
        for (i, (n, w)) in ways.into_iter().enumerate() {
            let at = left + 28. + i as f32 * 116.;
            crate::night::emblem(p, w, at, line, 58., 1.);
            say(p, at + 34., line, 24., BONE, -1, n);
            if p.inside(at + 16., line, 110., 60.) { p.tip = Some((deed(w, n), String::new())) }
        }
        line += 74.;
    }
    for q in [h.gift, h.second].into_iter().flatten() {
        p.badge(gift_icon(q), left + 32., line, 60., WHITE);
        say(p, left + 78., line - 15., 23., BONE, -1, q.name());
        let from = p.art.letters.line(1, 23., q.name()).wide + 92.;
        if let Some((n, w)) = WAYS.into_iter().find(|w| w.gift() == q).map(|w| (run.lessons[w as usize], w)).filter(|l| l.0 > 0) { say(p, left + from, line - 14., 19., GOLD, -1, deed(w, n)) }
        say(p, left + 78., line + 15., 17., MILK, -1, q.text());
        line += if last { 70. } else { 78. };
    }
    // What to bring, and what to leave at home.
    let mut at = left;
    line += 4.;
    for (much, word, c) in [(2, "Hurts it double", GOLD), (0, "Can't hurt it", GRAY)] {
        let ways: Vec<Way> = WAYS.into_iter().filter(|&w| h.takes(w) == much).collect();
        if ways.is_empty() { continue }
        say(p, at, line, 19., c, -1, word);
        at += p.art.letters.line(1, 19., word).wide + 32.;
        for w in ways {
            crate::night::emblem(p, w, at, line, 50., if much == 0 { 0.55 } else { 1. });
            if p.inside(at, line, 50., 50.) { p.tip = Some((w.name().into(), if much == 0 { "It has learned the answer.".into() } else { "Hurts it twice as much.".into() })) }
            at += 50.;
        }
        at += 10.;
    }
    p.button(1424., y + 162., 220., 72., if last { "Face it" } else { "Hunt it" }, Cmd::Road(0), true);
}
/// What a pack is like, and what that means for you.
pub struct Drift {
    /// The trait most of them have.
    pub gift: Gift,
    pub now: String,
    /// Which way of yours can't hurt the most of them.
    pub hard: Option<(Way, String)>,
    /// And which hurts the most of them double: your own hands first, then the beast at your side.
    pub soft: Option<(Way, String)>,
}
pub fn drift(run: &Run, pack: &[&Hunter]) -> Option<Drift> {
    let n = pack.len();
    let (gift, k) = crate::night::most(pack)?;
    let is = if k > 1 { crate::night::HAVE[gift as usize] } else { ["is swift", "has a shell", "has wings", "has tusks", "spits venom", "carries fire"][gift as usize] };
    let all = count(n).to_lowercase();
    let now = match () { _ if k == n && n > 1 => format!("All {all} {is}"), _ if k == n => format!("{} {is}", pack[0].name), _ => format!("{} of {all} {is}", count(k)) };
    let some = |k: usize, any: &'static str| if k == n { any.to_string() } else { format!("{} of them", count(k).to_lowercase()) };
    let beast = run.beasts.first().map(|b| &b.0);
    let bar = run.hero.skills(beast.map(lends));
    // Who does it: a skill of yours, the fire on it, or whoever walks with you.
    let own = |w: Way| bar.iter().find(|k| k.way() == w && (k.damage() > 0 || w == Way::Slam)).map(|k| format!("Your {}", k.skill.name())).or_else(|| (w == Way::Fire && bar.iter().any(|k| k.has(Gift::Ember))).then(|| "Your fire".into()));
    let of = |w: Way, much: i32| pack.iter().filter(|h| h.takes(w) == much).count();
    // The worst first: whom nothing of yours hurts. Then your own attack, and then whatever fails most often.
    let (first, bite) = (bar[0].way(), beast.map(|_| Way::Kin));
    let lost = pack.iter().filter(|h| WAYS.into_iter().filter(|&w| own(w).is_some() || bite == Some(w)).all(|w| h.takes(w) == 0)).count();
    let hard = if lost > 0 { Some((first, format!("Nothing of yours hurts {}", some(lost, "any of them")))) } else {
        WAYS.into_iter().filter_map(|w| Some((of(w, 0), w, own(w)?))).filter(|x| x.0 > 0).max_by_key(|x| (x.1 == first, x.0, Reverse(x.1))).map(|(k, w, who)| (w, format!("{who} can't hurt {}", some(k, "any of them"))))
    };
    let soft = WAYS.into_iter().filter_map(|w| {
        // Whoever your push moves can meet a rock, and your beast can always bite.
        let (much, who) = match (own(w), beast) {
            (Some(s), _) => (3, s),
            (_, Some(h)) if w == Way::Kin => (2, h.name.clone()),
            _ if w == Way::Slam && bar.iter().any(|k| k.push() > 0) => (2, "A push into a rock".into()),
            _ => (1, String::new()),
        };
        let open = |h: &&&Hunter| h.takes(w) == 2 && (much != 2 || w == Way::Kin || bar.iter().any(|k| k.push() > 0 && h.takes(k.way()) > 0));
        Some((pack.iter().filter(open).count(), much, w, who)).filter(|x| x.0 > 0)
    }).max_by_key(|x| (x.0 as i32 * x.1, Reverse(x.2)));
    let soft = match soft {
        Some((k, 2.., w, who)) => Some((w, format!("{who} hurts {} double", some(k, "them all")))),
        // Nothing of yours hurts double. Then whatever of it still hurts, and else what somebody would have to teach you.
        other => WAYS.into_iter().filter(|&w| hard.as_ref().is_some_and(|h| h.0 != w)).filter_map(|w| Some((of(w, 1), w, own(w).or_else(|| beast.filter(|_| w == Way::Kin).map(|h| h.name.clone()))?))).filter(|x| x.0 > 0).max_by_key(|x| (x.0, Reverse(x.1))).map(|(k, w, who)| (w, format!("{who} still hurts {}", some(k, "them all"))))
            .or(other.map(|(k, _, w, _)| (w, format!("{} {} double", ["Shots hurt", "Strikes up close hurt", "Slams hurt", "Fire hurts", "Their own blows hurt", "Venom hurts"][w as usize], some(k, "them all"))))),
    };
    Some(Drift { gift, now, hard, soft })
}
/// One of them: its traits, and how to hurt it.
fn about(p: &mut Canvas, h: &Hunter, x: f32, y: f32) {
    let mut bits = vec![Bit::Say(&h.name, BONE)];
    bits.extend(h.gifts().map(Bit::Gift));
    for (much, word, c) in [(2, " Hurts it double", GOLD), (0, " Can't hurt it", MILK)] {
        let ways: Vec<Bit> = WAYS.into_iter().filter(|&w| h.takes(w) == much).map(Bit::Way).collect();
        if !ways.is_empty() { bits.push(Bit::Say(word, c)) }
        bits.extend(ways);
    }
    row(p, x, y, 23., &bits);
}
/// The three things to know tonight. The one under the cursor returns whom it speaks of.
fn becoming(p: &mut Canvas, run: &Run, pack: &[&Hunter], x: f32, y: f32) -> Option<Vec<u32>> {
    let d = drift(run, pack)?;
    let ids = |fit: &dyn Fn(&Hunter) -> bool| pack.iter().filter(|h| fit(h)).map(|h| h.id).collect::<Vec<u32>>();
    let mut all = vec![(Bit::Gift(d.gift), &d.now, BONE, ids(&|h| h.has(d.gift)))];
    if let Some((w, say)) = &d.hard { all.push((Bit::Way(*w), say, CORAL, ids(&|h| h.takes(*w) == 0))) }
    // What is said is the best there is: double, or at least once.
    if let Some((w, say)) = &d.soft { let best = pack.iter().map(|h| h.takes(*w)).max().unwrap_or(0); all.push((Bit::Way(*w), say, GOLD, ids(&|h| h.takes(*w) == best))) }
    let wide: Vec<f32> = all.iter().map(|a| p.art.letters.line(1, 23., a.1).wide + 51.).collect();
    let mut at = x - (wide.iter().sum::<f32>() + 46. * (all.len() - 1) as f32) * 0.5;
    let mut seen = None;
    for ((pic, say, c, who), w) in all.into_iter().zip(wide) {
        let over = p.inside(at + w * 0.5, y, w + 30., 52.);
        row(p, at + w * 0.5, y, 23., &[pic, Bit::Say(say, if over { WHITE } else { c })]);
        at += w + 46.;
        if over { seen = Some(who) }
    }
    seen
}
/// Everybody who waits out there, the oldest in front and in the middle. If some are `meant`, the others step into the dark.
fn herd<'a>(p: &mut Canvas, g: &Game, pack: &[&'a Hunter], marked: Option<u32>, meant: Option<&[u32]>) -> Option<&'a Hunter> {
    let mut all = pack.to_vec();
    all.sort_by_key(|h| (Reverse(h.age), Reverse(h.max_hp()), h.id));
    let (gap, at) = crate::night::portrait(all.len(), 0., 1160., 268.);
    let mut seen = None;
    for (i, (h, (x, behind))) in all.into_iter().zip(at).enumerate().rev() {
        let (x, y) = (890. + x, if behind { 720. } else { 842. });
        let (sheet, tall) = wear(h, p.art);
        let tall = (tall * 1.16).min(gap * 1.1) * if behind { 0.76 } else { 1. };
        let a = span(g.t, 0.04 * i as f32, 0.35);
        ground_shadow(p, x, y, tall * 0.62, a);
        let mut f = figure(sheet, x, y + 4., tall, if x < 890. { 1. } else { -1. }, g.now);
        (f.fade, f.tint) = (a, if behind { 0xc4cddf } else { WHITE });
        if h.felled { f.glow = (CORAL, 0.8) }
        if marked == Some(h.id) { f.glow = (GOLD, 1.) }
        if let Some(who) = meant { if who.contains(&h.id) { (f.glow, f.tint) = ((GOLD, 1.), WHITE) } else { f.tint = 0x5a6678 } }
        if p.inside(x, y - tall * head(h) * 0.5, gap * 0.8, tall * head(h)) { seen = Some((h, f.clone())) }
        dressed(p, &f, h, false);
    }
    // The one under the cursor steps in front of the others.
    seen.map(|(h, f)| {
        dressed(p, &Puppet { glow: (GOLD, 0.9), tint: WHITE, ..f }, h, false);
        h
    })
}

// ---- the den

/// Whoever is yours: at your side, and in the straw.
pub fn den(p: &mut Canvas, g: &Game) {
    let Some(run) = g.run() else { return };
    p.backdrop("fields/in-den", 0., WHITE);
    p.hour = Some(Light { room: vec3(1., 0.97, 0.94), lamps: vec![(vec2(350., 215.), 1100., 0.7, 0xffb45a), (vec2(1366., 215.), 800., 0.5, 0xffb45a)], sky: -999., ..default() });
    p.vignette(0.4);
    p.glyph(Icon::ShadeBottom, 800., 730., 5000., 380., 0x0a0c0c, 0.92);
    band(p, 66., 34., 0.55);
    p.whisper(800., 66., 40., BONE, 1., "Who walks with you tonight?");
    ground_shadow(p, 236., 684., 200., 1.);
    p.puppet(&figure(hero_sheet(run.hero.class), 236., 692., 440., 1., g.now));
    let mine = run.beasts.len() as f32;
    // Everybody has a place of the same width, and nobody stands in front of somebody else.
    let n = run.camp.den.len() as f32;
    let room = (1220. / (mine + n.max(1.) + 0.25)).min(330.);
    for (i, (h, limps)) in run.beasts.iter().enumerate() {
        let x = 344. + (i as f32 + 0.5) * room;
        beast(p, g, run, h, x, 690., room, true);
        if *limps { tag(p, x, 868., 17., CORAL, "It still limps") }
    }
    if run.camp.den.is_empty() {
        // In the middle of what is left of the room.
        let x = 954. + mine * room * 0.5;
        p.pic("props/cage", x - 100., 540., 150., 162., WHITE, 1.);
        framed(p, "goods/snare", x + 100., 555., 120., 120., WHITE, BRASS);
        say(p, x, 690., 24., BONE, 0, "Nobody sleeps here yet.");
        say(p, x, 722., 19., MILK, 0, "Open a cage or set a snare, and somebody will.");
    }
    // Bly has been sitting with them, as long as there was room.
    let bly = figure("folk/bly-figure".into(), 344. + mine * room + 40., 606., 330., if run.camp.den.is_empty() { -1. } else { 1. }, g.now);
    if mine + n <= 3. && (n > 0. || mine < 2.) {
        ground_shadow(p, bly.x, 602., 120., 1.);
        p.puppet(&Puppet { now: if g.t < 1.3 { 3 } else { 2 }, ..bly });
    }
    let left = 1564. - n * room;
    for (i, h) in run.camp.den.iter().enumerate() { beast(p, g, run, h, left + (i as f32 + 0.5) * room, 690. - (i % 2) as f32 * 26., room, false) }
    back(p);
}
/// How far it goes in a turn.
pub fn steps(h: &Hunter) -> String { match h.speed() { 1 => "1 step".into(), n => format!("{n} steps") } }
/// One of yours, and what your attack gets from it. A click on it is a hand on its head.
#[expect(clippy::too_many_arguments)]
fn beast(p: &mut Canvas, g: &Game, run: &Run, h: &Hunter, x: f32, y: f32, room: f32, mine: bool) {
    let (sheet, size) = wear(h, p.art);
    let size = (size * 1.6).min(room * 1.08);
    let over = p.hit(x, y - size * 0.35, room * 0.94, size * 0.75, Cmd::Pet(h.id));
    ground_shadow(p, x, y, size * 0.62, 1.);
    let mut f = figure(sheet, x, y + 8., size, if x > 700. { -1. } else { 1. }, g.now);
    if mine { f.glow = (TEAL, 0.7) }
    if over { (f.glow, f.look) = ((GOLD, 0.9), 0.15) }
    // They jump up when you come in, and again when you pet them.
    let since = g.petted.filter(|q| q.0 == h.id).map_or(9., |q| g.now - q.1);
    let late = 0.35 + 0.17 * (h.id % 5) as f32;
    let hop = |t: f32| if (0. ..0.7).contains(&t) { (t * 9.).sin().abs() * 24. * (1. - t) } else { 0. };
    f.y -= hop(g.t - late) + hop(since);
    if since < 0.8 || (late..late + 0.6).contains(&g.t) { f.now = Pose::Call.frame(false) }
    dressed(p, &f, h, false);
    for i in 0..5 {
        let t = (since - 0.09 * i as f32) / 1.1;
        if (0. ..1.).contains(&t) { p.pic("ui/heart", x + (i as f32 - 2.) * 34. + (t * 6. + i as f32).sin() * 8., y - size * head(h) + 20. - t * 90., 30., 30., WHITE, (1. - t).min(t * 6.)) }
    }
    if over { say(p, 800., 116., 21., GOLD, 0, format!("{}, {}.{}", h.name, title(h).to_lowercase(), if h.minas() { " It was Mina's." } else { "" })) }
    let (attack, gift) = (run.hero.class.kit()[0], lends(h));
    say(p, x, 726., 23., if mine { TEAL } else { BONE }, 0, &h.name);
    say(p, x, 749., 16., MILK, 0, format!("{} HP, bites for {}, {}", h.max_hp(), h.bite(), steps(h)));
    // Your attack with its trait on it.
    gives(p, run, gift, x - 30., 782., 42.);
    let (text, c) = match gift {
        g if run.hero.worn[Slot::Hand as usize].is_some_and(|i| i.gift == g) => ("Your gloves do that already".to_string(), GRAY),
        Gift::Shell if attack.push() == 0 => (format!("Nothing. {} pushes nobody", attack.name()), GRAY),
        g => (g.graft().into(), GOLD),
    };
    tell(p, x, 817., 17., c, 0, (room / 8.4) as usize, &text);
    if !mine { p.button(x, 868., room.min(190.) - 6., 46., "Take along", Cmd::Take(h.id), true); }
}

// ---- the market

pub fn market(p: &mut Canvas, g: &Game) {
    let Some(run) = g.run() else { return };
    p.backdrop("fields/in-market", 0., WHITE);
    // Tamsin stands behind her counter.
    p.puppet(&Puppet { now: if g.t < 1.4 { 3 } else if (g.now * 0.12).fract() < 0.5 { 1 } else { 2 }, ..figure("folk/tamsin-figure".into(), 372., 800., 560., 1., g.now) });
    p.stamp("fields/in-market", Some(Rect::new(256., 706., 1672., 941.)), 924., 794., 1368.5, 227.2, 0., WHITE, 1.);
    p.vignette(0.3);
    for (i, w) in run.camp.shelf.iter().enumerate() {
        let (x, y) = (572. + (i % 3) as f32 * 326., 262. + (i / 3) as f32 * 212.);
        if i % 3 == 0 { shelf(p, 976., y + 86.) }
        let Some(w) = w else { say(p, x + 60., y + 10., 22., GRAY, 0, "Sold"); continue };
        let can = run.buys(i);
        let over = p.hit(x + 84., y, 306., 170., Cmd::Buy(i));
        if over { p.glow(x, y, 330., GOLD, 0.5) }
        good(p, w, x, y - if over { 4. } else { 0. }, 132., if can { WHITE } else { 0x9a9fa4 });
        let left = x + 82.;
        let low = tell(p, left, y - 52., 20., if over { GOLD } else { BONE }, -1, 16, &w.name());
        tell(p, left, low + 23., 16., MILK, -1, 21, &worth(run, &Prize::Good(*w)).1);
        amber(p, left + 14., y + 54., 24., if can { BONE } else { CORAL }, w.worth());
        if !can && w.worth() <= run.camp.amber { say(p, left + 72., y + 54., 15., CORAL, -1, "Pockets full") }
    }
    say(p, 560., 706., 22., GOLD, -1, "Sell");
    for (k, q) in GIFTS.into_iter().enumerate().filter(|k| run.camp.parts[k.0] > 0) {
        let (x, n) = (600. + k as f32 * 92., run.camp.parts[k]);
        let over = p.hit(x, 790., 88., 130., Cmd::SellPart(q));
        good(p, &Good::Part(q, 1), x, 774. - if over { 4. } else { 0. }, 70., WHITE);
        if n > 1 { p.loud(x + 26., 802., 24., BONE, 1., n) }
        amber(p, x - 16., 836., 18., if over { GOLD } else { MILK }, PART_WORTH);
        if over { p.tip = Some((q.part().into(), format!("{PIECE} make a piece of gear."))) }
    }
    // Everything you don't wear, the newest first. Many of them lie over each other like cards.
    let n = run.camp.bag.len();
    let step = (344. / (n.max(2) - 1) as f32).min(82.);
    let mut seen = None;
    for (k, i) in run.camp.bag.iter().rev().enumerate().collect::<Vec<_>>().into_iter().rev() {
        let x = 1190. + k as f32 * step;
        if p.hit(x - (78. - step) * 0.5, 790., step.max(26.), 130., Cmd::SellItem(*i)) { seen = Some((x, i)) } else { piece(p, i, x, 770., 84., WHITE, BRASS) }
        if step > 60. { amber(p, x - 18., 836., 18., MILK, PIECE * PART_WORTH) }
    }
    if n > 0 && step <= 60. { amber(p, 1300., 838., 18., MILK, format!("{} each", PIECE * PART_WORTH)) }
    if let Some((x, i)) = seen {
        piece(p, i, x, 764., 92., WHITE, GOLD);
        p.tip = Some((i.name(), i.text()));
    }
    purse(p, run);
    back(p);
}
/// A board on the wall, cut from the counter.
fn shelf(p: &mut Canvas, x: f32, y: f32) {
    p.rect(x, y + 20., 1010., 22., 0x030608, 0.5);
    p.stamp("fields/in-market", Some(Rect::new(420., 766., 1660., 842.)), x, y, 1020., 30., 0., WHITE, 1.);
}

// ---- the forge

/// Six kinds of parts, and what each of them can be: gloves, a coat, a charm. You stand beside it and wear what you have.
pub fn forge(p: &mut Canvas, g: &Game) {
    let Some(run) = g.run() else { return };
    p.backdrop("fields/in-forge", 0., WHITE);
    p.hour = Some(Light { room: vec3(0.95, 0.95, 1.), lamps: vec![(vec2(110., 430.), 1500., 0.9, 0xff9a4a)], sky: -999., ..default() });
    p.vignette(0.3);
    let made = g.town.made();
    // Orrin at his anvil. He swings harder when there is something to make.
    let beat = |t: f32, long: f32| { let k = (t / long).fract(); if k < 0.55 { (1, 2, (k * 7.).min(1.)) } else { (2, 1, ((k - 0.55) * long * 14.).min(1.)) } };
    let mut o = figure("folk/orrin-figure".into(), 446., 716., 500., -1., g.now);
    (o.now, o.was, o.mix) = match made { Some((_, t)) if t < STROKES * 0.42 => beat(t, 0.42), _ if g.t < 1.2 => (3, 0, (g.t * 6.).min(1.)), _ => (0, 3, 1.) };
    p.puppet(&o);
    p.glyph(Icon::ShadeBottom, 800., 760., 5000., 330., 0x07090b, 0.95);
    let all = |s: usize| 206. + s as f32 * 148.;
    let mut seen: Option<Item> = None;
    for (s, slot) in SLOTS.into_iter().enumerate() {
        say(p, 604., all(s) - 12., 21., BONE, 0, slot.name());
        for (i, l) in wrap(slot.works_on(), 12).iter().enumerate() { say(p, 604., all(s) + 12. + 18. * i as f32, 15., GRAY, 0, l) }
    }
    for (k, gift) in GIFTS.into_iter().enumerate() {
        let (x, n) = (708. + k as f32 * 100., run.camp.parts[k]);
        framed(p, &format!("goods/part-{k}"), x, 76., 56., 56., if n > 0 { WHITE } else { 0x6a747c }, if n >= PIECE { GOLD } else { BRASS });
        // Three pips to a piece.
        for i in 0..PIECE { p.glyph(Icon::Dot, x + (i - 1) as f32 * 17., 118., 13., 13., if i < n { GOLD } else { 0x33424b }, 1.) }
        if n > PIECE { p.loud(x + 30., 98., 21., BONE, 1., n) }
        for (s, slot) in SLOTS.into_iter().enumerate() {
            let (i, y) = (Item { slot, gift }, all(s));
            let (worn, has, can) = (run.hero.worn[s] == Some(i), run.camp.has(i), run.forges(i));
            let over = if has { p.hit(x, y, 98., 144., Cmd::Dress(i)) } else if can { p.hit(x, y, 98., 144., Cmd::Forge(i)) } else { p.inside(x, y, 98., 144.) };
            if over { seen = Some(i) }
            if can { p.glow(x, y, 260., GOLD, 0.42 + 0.16 * (g.now * 3. + k as f32).sin()) }
            if over { p.glow(x, y, 250., BONE, 0.3) }
            let (c, edge) = match () { _ if worn => (WHITE, TEAL), _ if can => (WHITE, GOLD), _ if has => (WHITE, BONE), _ => (0x7c8890, 0x3a464e) };
            piece(p, &i, x, y - if over && (has || can) { 4. } else { 0. }, 126., c, edge);
            if worn || has { tag(p, x, y + 52., 15., if worn { TEAL } else { BONE }, if worn { "Worn" } else { "Yours" }) }
        }
    }
    // You, with everything you wear.
    ground_shadow(p, 1402., 690., 240., 1.);
    p.puppet(&figure(hero_sheet(run.hero.class), 1396., 698., 470., 1., g.now));
    for s in 0..3 {
        let (x, y) = (1524., all(s));
        let new = made.filter(|m| m.0.slot as usize == s && m.1 < LANDS_AT);
        match run.hero.worn[s].filter(|_| new.is_none()) {
            Some(i) => {
                piece(p, &i, x, y, 118., WHITE, TEAL);
                if p.inside(x, y, 100., 130.) { seen = Some(i) }
            }
            None => {
                p.rect(x, y, 93., 122., BRASS, 0.6);
                p.rect(x, y, 90., 119., 0x0b151c, 0.9);
                say(p, x, y, 16., FAINT, 0, SLOTS[s].name());
            }
        }
    }
    let first = Item::all().find(|&i| run.forges(i));
    match seen.or(first) {
        Some(i) => reading(p, run, i),
        None => say(p, 1000., 780., 24., MILK, 0, format!("{} parts of a kind make a piece.", count(PIECE as usize))),
    }
    back(p);
    if let Some((i, t)) = made { birth(p, i, t, vec2(1524., all(i.slot as usize))) }
}
/// Everything about one piece, large enough to read.
fn reading(p: &mut Canvas, run: &Run, i: Item) {
    let (worn, has, can, n) = (run.hero.worn.contains(&Some(i)), run.camp.has(i), run.forges(i), run.camp.parts[i.gift as usize]);
    piece(p, &i, 640., 774., 184., if worn || has || can { WHITE } else { 0xa0a6ac }, if worn { TEAL } else if can { GOLD } else { BRASS });
    p.title_left(738., 712., 36., BONE, i.name());
    p.badge(gift_icon(i.gift), 762., 768., 46., WHITE);
    say(p, 800., 768., 23., MILK, -1, i.text());
    let part = i.gift.part().to_lowercase();
    let (text, c) = match () {
        _ if worn => ("You wear it.".to_string(), TEAL),
        _ if has => ("It is yours. Click to put it on.".into(), GOLD),
        _ if can => (format!("Click, and Orrin makes it from {PIECE} {part}s."), GOLD),
        _ => (format!("{} more {part}{}. Beasts with {} leave them.", PIECE - n, if PIECE - n > 1 { "s" } else { "" }, i.gift.name()), GRAY),
    };
    say(p, 740., 824., 21., c, -1, text);
}
/// Blows it takes to make a piece, when the piece is whole, and when it is on you.
const STROKES: f32 = 3.;
const LANDS_AT: f32 = 2.5;
/// A new piece: three blows, sparks, and it grows out of the glow and flies to its place on you.
fn birth(p: &mut Canvas, i: Item, t: f32, to: Vec2) {
    let anvil = vec2(276., 508.);
    let whole = STROKES * 0.42;
    if t > LANDS_AT + 0.7 { return }
    p.rect(800., 450., 5000., 3000., INK, 0.5 * span(t, 0., 0.2) * (1. - span(t, LANDS_AT - 0.3, 0.5)));
    for k in 0..STROKES as i32 {
        let hit = t - 0.23 - 0.42 * k as f32;
        if !(0. ..0.6).contains(&hit) { continue }
        p.glow(anvil.x, anvil.y, 520. * (1. - hit), 0xffa040, 1. - hit / 0.6);
        for j in 0..14 {
            let a = -0.2 - (j as f32 * 0.618 + k as f32 * 0.3).fract() * 2.74;
            let v = 260. + 240. * (j as f32 * 0.414).fract();
            let at = anvil + vec2(a.cos(), a.sin()) * v * hit + vec2(0., 620. * hit * hit);
            p.spark(at.x, at.y, 34. * (1. - hit), 1. - hit / 0.6);
        }
    }
    let up = span(t, whole, 0.35);
    let mid = vec2(800., 330.);
    let go = span(t, LANDS_AT - 0.45, 0.45);
    let at = anvil.lerp(mid, up).lerp(to, go);
    let tall = (60. + 280. * up * thump(t - whole - 0.3, 0.12)).lerp(118., go);
    if t < LANDS_AT {
        // Glowing iron first, then what it is.
        let hot = 1. - span(t, whole - 0.1, 0.5);
        p.glow(at.x, at.y, tall * 3., 0xffb45a, 0.4 + 0.6 * hot);
        let ring = (t - whole - 0.25) / 0.5;
        if (0. ..1.).contains(&ring) { p.pic("gen/wave", mid.x, mid.y, 300. + 700. * ease(ring), 300. + 700. * ease(ring), 0xffd890, 1. - ring) }
        piece(p, &i, at.x, at.y, tall, WHITE, GOLD);
        p.pic("gen/white", at.x, at.y, tall * 0.75, tall, 0xffc878, 0.85 * hot);
        p.whisper(800., 556., 44., GOLD, up * (1. - go), i.name());
    } else {
        p.glow(to.x, to.y, 400., GOLD, 1. - span(t, LANDS_AT, 0.6));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_line_about_the_wood_tells_the_truth() {
        let h = |id, body, gift| Hunter::new(id, body, gift);
        let (a, b, c) = (h(1, Body::Fox, None), h(2, Body::Toad, Some(Gift::Swift)), h(3, Body::Fox, Some(Gift::Tusks)));
        let mut run = Run::new(Class::Boran, 1);
        run.beasts.clear();
        // Tusks answer strikes, so only two of the three swift ones mind them.
        let d = drift(&run, &[&a, &b, &c]).unwrap();
        assert_eq!((d.gift, d.now.as_str()), (Gift::Swift, "All three are swift"));
        assert_eq!(d.soft.unwrap(), (Way::Strike, "Your Hammer hurts two of them double".to_string()));
        assert_eq!(d.hard.unwrap(), (Way::Strike, "Your Hammer can't hurt one of them".to_string()));
        // Her knife still helps against two of them, and nothing of hers against the third.
        run.hero = Hero::new(Class::Lal);
        let d = drift(&run, &[&a, &b, &c]).unwrap();
        assert_eq!((d.hard.unwrap().1.as_str(), d.soft.unwrap().1.as_str()), ("Nothing of yours hurts one of them", "Your Tumble hurts two of them double"));
        assert!(drift(&run, &[]).is_none());
    }
}
