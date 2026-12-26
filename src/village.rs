//! The village, and everything between two hunts.
use crate::{battle::*, game::*, pages::{figure, ground_shadow, trail}, paint::*, show::*};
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
const LANDS: [&str; 5] = ["hollow", "grotto", "frost", "brink", "heart"];
const COUNT: [&str; 13] = ["None", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten", "Eleven", "Twelve"];
/// A gold line round a picture.
const BRASS: u32 = 0x8f7446;

// ---- small things that come back on many pages

pub fn tool_pic(t: Tool) -> String {
    ["goods/cake", "goods/salt", "goods/smoke", "goods/firepot", "goods/snare"][t as usize].into()
}
fn gear_pic(i: &Item) -> String {
    format!("gear/{}-{}", BLOOD[i.gift as usize], ["hand", "coat", "charm"][i.slot as usize])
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
    p.pic("gen/glow", 104., 44., 300., 130., 0x04090d, 0.85);
    amber(p, 66., 44., 28., BONE, run.camp.amber);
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
fn head(h: &Hunter) -> f32 {
    [0.66, 0.74, 0.84, 0.76, 0.68, 0.62, 0.92][h.body as usize]
}
/// The crown on its brow.
fn crown(p: &mut Canvas, h: &Hunter, x: f32, y: f32, size: f32, face: f32) {
    let (along, up) = [(0.37, 0.5), (0.37, 0.5), (0.25, 0.71), (0.33, 0.48), (0.19, 0.6), (0.36, 0.47), (0., 0.)][h.body as usize];
    p.pic("props/crown", x + size * along * face, y - size * up, size * 0.24, size * 0.16, WHITE, 1.);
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
/// One house with its light and its smoke.
pub fn house_at(p: &mut Canvas, g: &Game, i: usize) {
    let (_, at, feet, sign, (w, tall), k) = SITES[i];
    let (w, tall) = (w * k, tall * k);
    let over = at.is_some_and(|a| g.menu.is_none() && (p.hit(feet.x, feet.y - tall * 0.45, w, tall, Cmd::Place(a)) | p.hit(sign.x, sign.y, 160., 48., Cmd::Place(a))));
    p.glyph(Icon::Dot, feet.x, feet.y - 6., w * 1.05, w * 0.24, 0x05080c, 0.5);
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
    let (name, Some(at), feet, sign, (w, tall), k) = SITES[i] else { return };
    let over = p.inside(feet.x, feet.y - tall * k * 0.45, w * k, tall * k) || p.inside(sign.x, sign.y, 160., 48.);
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
    for r in &run.roads { p.art.get(&stage(run, r)); }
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

/// The painting of the stage you will stand on.
fn stage(run: &Run, r: &Road) -> String {
    let land = LANDS[run.land()];
    format!("kit/{land}-plate{}", ["", "2", "3"][if land == "heart" { 0 } else { r.board.view % 3 }])
}
/// A window onto it, `from` pixels of the painting wide: all of the sky, and the floor as far as it goes.
#[expect(clippy::too_many_arguments)]
fn window(p: &mut Canvas, run: &Run, r: &Road, x: f32, y: f32, w: f32, h: f32, from: f32, c: u32) {
    p.stamp(&stage(run, r), Some(Rect::from_corners(vec2(836. - from * 0.5, 0.), vec2(836. + from * 0.5, from * h / w))), x, y, w, h, 0., c, 1.);
}
/// Whoever will wear the crown if you hunt the Alpha.
fn alpha(run: &Run) -> Option<&Hunter> {
    run.wood.iter().max_by_key(|h| (h.age, h.max_hp(), Reverse(h.id)))
}
/// What you came for, on its feet at `y`.
fn aim(p: &mut Canvas, g: &Game, run: &Run, r: &Road, x: f32, y: f32) {
    let n = r.board.sites.len().max(1) as f32;
    let spots = (0..r.board.sites.len()).map(|i| (x + (i as f32 - (n - 1.) * 0.5) * 118., y - if i == 1 { 0. } else { 16. }));
    match r.goal {
        Goal::Lanterns => for (x, y) in spots {
            p.glow(x, y - 52., 230. + 10. * (g.now * 9. + x).sin(), 0xffb84a, 0.5);
            ground_shadow(p, x, y, 60., 1.);
            p.pic("props/lantern-lit", x, y - 58., 62., 123., WHITE, 1.);
        },
        Goal::Stones => for (x, y) in spots {
            p.glow(x, y - 50., 190., GOLD, 0.3);
            ground_shadow(p, x, y, 96., 1.);
            p.pic("props/idol", x, y - 54., 90., 115., WHITE, 1.);
        },
        Goal::Cage => {
            let Some(Prize::Cub(h)) = &r.prize else { return };
            let (sheet, size) = wear(h, p.art);
            ground_shadow(p, x, y, 150., 1.);
            p.glow(x, y - 60., 330., BONE, 0.35);
            p.pic("props/cage", x, y - 76., 158., 170., WHITE, 1.);
            p.puppet(&Puppet { look: 0.12, ..figure(sheet, x, y - 14., size * 0.76, -1., g.now) });
            p.pic("props/cage", x, y - 76., 158., 170., WHITE, 0.24);
        }
        _ => if let Some(h) = alpha(run) {
            let (sheet, size) = wear(h, p.art);
            let size = size * 1.05;
            ground_shadow(p, x, y, size * 0.6, 1.);
            p.puppet(&Puppet { glow: (GOLD, 0.6), ..figure(sheet, x, y + 6., size, -1., g.now) });
            crown(p, h, x, y, size, -1.);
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
    let mut marked = None;
    if let [r] = &run.roads[..] { single(p, g, run, r) } else {
        p.whisper(800., 86., 38., BONE, 1., format!("Night {}. Where will you hunt?", run.night()));
        for (i, r) in run.roads.iter().enumerate() {
            let x = 800. + (i as f32 - (run.roads.len() - 1) as f32 * 0.5) * 508.;
            if card(p, g, run, r, i, x) && r.goal == Goal::Alpha { marked = alpha(run).map(|h| h.id) }
        }
    }
    let pack: Vec<&Hunter> = run.wood.iter().filter(|h| !run.elder() || Some(h.id) != run.heir().map(|e| e.id)).collect();
    p.pic("gen/glow", 800., 548., 2100., 190., 0x05090d, 0.9);
    match herd(p, g, &pack, marked) {
        Some(h) => about(p, h, 800., 548.),
        None => becoming(p, &pack, 800., 548.),
    }
    back(p);
}
/// One hunt: what you do there, what you get for it, and what else happens. True under the cursor.
fn card(p: &mut Canvas, g: &Game, run: &Run, r: &Road, i: usize, x: f32) -> bool {
    const W: f32 = 488.;
    let over = p.hit(x, 317., W, 390., Cmd::Road(i));
    let top = 122. - if over { 6. } else { 0. };
    if over { p.glow(x, 317., 1000., GOLD, 0.4) }
    p.rect(x, top + 195., W + 12., 402., 0x05090d, 1.);
    p.rect(x, top + 195., W + 6., 396., if over { GOLD } else { BRASS }, 1.);
    window(p, run, r, x, top + 135., W, 270., 1000., if over { WHITE } else { 0xe4e6ec });
    aim(p, g, run, r, x, top + 246.);
    // What to do there, on the sky above the thing itself.
    if over {
        p.glyph(Icon::ShadeTop, x, top + 50., W, 100., 0x05090d, 0.75);
        tell(p, x - W * 0.5 + 18., top + 26., 18., BONE, -1, 36, r.goal.text());
    }
    // What else happens there.
    if let Some(s) = r.scene {
        let (sx, sy) = (x + W * 0.5 - 64., top + 46.);
        framed(p, scene_pic(s), sx, sy, 104., 70., WHITE, BRASS);
        tag(p, sx, sy + 52., 17., BONE, s.name());
        if p.inside(sx, sy + 10., 110., 100.) { p.tip = Some((s.name().into(), s.text().into())) }
    }
    let foot = top + 270.;
    p.rect(x, foot + 60., W, 120., 0x0b1c25, 1.);
    p.glyph(Icon::ShadeTop, x, foot + 30., W, 60., 0x2a4a52, 0.5);
    let (left, words) = (x - W * 0.5 + 70., x - W * 0.5 + 142.);
    p.title_left(words, foot + 25., 29., if over { GOLD } else { BONE }, r.goal.name());
    let Some(prize) = &r.prize else { return over };
    let y = foot + 48.;
    match prize {
        Prize::Good(q @ Good::Item(_)) => good(p, q, left, y, 136., WHITE),
        Prize::Good(q) => good(p, q, left, y, 112., WHITE),
        Prize::Heart(_) => {
            framed(p, "gen/white", left, y, 112., 112., 0x12313c, BRASS);
            p.pic("ui/heart", left, y, 92., 92., WHITE, 1.);
        }
        Prize::Cub(h) => {
            framed(p, "gen/white", left, y, 112., 112., 0x12313c, BRASS);
            let (sheet, size) = wear(h, p.art);
            p.puppet(&figure(sheet, left, y + 46., size * 0.62, 1., g.now));
        }
    }
    let (name, text) = worth(run, prize);
    say(p, words, foot + 55., 19., GOLD, -1, name);
    tell(p, words, foot + 80., 16., MILK, -1, 40, &text);
    if let Prize::Cub(h) = prize { gives(p, run, lends(h), words + 18., foot + 90., 34.); say(p, words + 92., foot + 90., 16., MILK, -1, lends(h).graft()) }
    p.key(x + W * 0.5 - 20., foot + 100., &(i + 1).to_string());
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
    window(p, run, r, x, y, w, tall, 1672., WHITE);
    let (sheet, size) = wear(&h, p.art);
    let size = size * if last { 1.42 } else { 1.95 };
    let (fx, fy) = (380., y + tall * 0.5 - 30.);
    p.glow(fx, fy - size * 0.4, 700., if last { BONE } else { CORAL }, 0.35);
    p.stamp("gen/fade", None, 600., y, tall, 380., std::f32::consts::FRAC_PI_2, 0x06121a, 0.86);
    p.rect(1170., y, 760., tall, 0x06121a, 0.86);
    ground_shadow(p, fx, fy, size * 0.62, 1.);
    p.puppet(&Puppet { glow: (if last { BONE } else { CORAL }, 0.6), ..figure(sheet, fx, fy + 8., size, 1., g.now) });
    if !last { crown(p, &h, fx, fy, size, 1.) }
    let left = 790.;
    say(p, left, y - 190., 19., GOLD, -1, if last { "The last hunt" } else { "The Elder of the wood" });
    p.title_left(left, y - 154., 48., BONE, &h.name);
    say(p, left, y - 112., 19., MILK, -1, if last { "It felt every one of them die, and it remembers how.".into() } else { format!("{}. It has lived through {} of your hunts.", title(&h), COUNT[(h.age.max(1) as usize).min(12)].to_lowercase()) });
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
            at += 54.;
        }
        at += 10.;
    }
    p.button(1400., y + 158., 250., 76., if last { "Face it" } else { "Hunt it" }, Cmd::Road(0), true);
}
/// What the wood is becoming, and what hurts it most: the trait most of them have, and the way most of them can't stand.
fn drift(pack: &[&Hunter]) -> Option<(Gift, String, Option<(Way, String)>)> {
    let n = pack.len();
    let has = |g: Gift| pack.iter().filter(|h| h.has(g)).count();
    let gift = GIFTS.into_iter().max_by_key(|&g| (has(g), Reverse(g)))?;
    let k = has(gift);
    if k == 0 { return None }
    let is = [["is swift", "are swift"], ["has a shell", "have shells"], ["has wings", "have wings"], ["has tusks", "have tusks"], ["spits venom", "spit venom"], ["burns", "burn"]][gift as usize][(k > 1) as usize];
    let say = if k == n && n > 1 { format!("All {} {is}.", COUNT[n.min(12)].to_lowercase()) } else { format!("{} of {} {is}.", COUNT[k.min(12)], COUNT[n.min(12)].to_lowercase()) };
    let soft = |w: Way| pack.iter().filter(|h| h.takes(w) == 2).count();
    let way = WAYS.into_iter().max_by_key(|&w| (soft(w), Reverse(w))).filter(|&w| soft(w) > 0);
    Some((gift, say, way.map(|w| {
        let what = ["Shots hurt", "Strikes up close hurt", "Slams hurt", "Fire hurts", "Blows of their own kind hurt", "Venom hurts"][w as usize];
        let m = soft(w);
        (w, if m == n { format!("{what} them all double.") } else { format!("{what} {} of them double.", COUNT[m.min(12)].to_lowercase()) })
    })))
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
fn becoming(p: &mut Canvas, pack: &[&Hunter], x: f32, y: f32) {
    let Some((gift, now, soft)) = drift(pack) else { return };
    let mut bits = vec![Bit::Gift(gift), Bit::Say(&now, BONE)];
    if let Some((w, much)) = &soft { bits.extend([Bit::Say(" ", BONE), Bit::Way(*w), Bit::Say(much, GOLD)]) }
    row(p, x, y, 23., &bits);
}
/// Everybody who waits out there, the oldest in front and in the middle.
fn herd<'a>(p: &mut Canvas, g: &Game, pack: &[&'a Hunter], marked: Option<u32>) -> Option<&'a Hunter> {
    let mut all = pack.to_vec();
    all.sort_by_key(|h| (Reverse(h.age), Reverse(h.max_hp()), h.id));
    let front = if all.len() > 5 { all.len().div_ceil(2) } else { all.len() };
    let (mut seen, mut learned) = (None, vec![]);
    for (i, h) in all.iter().enumerate().rev() {
        let behind = i >= front;
        let (k, m) = if behind { (i - front, all.len() - front) } else { (i, front) };
        // From the middle outwards, one to the right, one to the left.
        let k = if k % 2 == 1 { (m - 1) / 2 + k.div_ceil(2) } else { (m - 1) / 2 - k / 2 };
        let gap = if all.len() > 5 { 218. } else { 262. };
        let x = 840. + (k as f32 - (m - 1) as f32 * 0.5 + if behind && m == front { 0.5 } else { 0. }) * gap;
        let (y, size) = if behind { (698., 0.76) } else if all.len() > 5 { (808., 1.) } else { (802., 1.18) };
        let (sheet, tall) = wear(h, p.art);
        let tall = tall * size;
        let a = span(g.t, 0.04 * i as f32, 0.35);
        ground_shadow(p, x, y, tall * 0.6, a);
        let mut f = figure(sheet, x, y + 5., tall, if x < 840. { 1. } else { -1. }, g.now);
        (f.fade, f.tint) = (a, if behind { 0xb9c4d8 } else { WHITE });
        if h.felled { f.glow = (CORAL, 0.8) }
        if marked == Some(h.id) { f.glow = (GOLD, 1.) }
        if p.inside(x, y - tall * head(h) * 0.5, gap * 0.8, tall * head(h)) { seen = Some((*h, f.clone())) }
        p.puppet(&f);
        let gifts: Vec<Gift> = h.gifts().skip(1).collect();
        for (j, &q) in gifts.iter().enumerate() { learned.push((q, x + (j as f32 - (gifts.len() - 1) as f32 * 0.5) * 34., y + 21., 30. * a)) }
    }
    for (q, x, y, s) in learned { p.badge(gift_icon(q), x, y, s, WHITE) }
    // The one under the cursor steps in front of the others.
    seen.map(|(h, f)| {
        p.puppet(&Puppet { glow: (GOLD, 0.9), tint: WHITE, ..f });
        h
    })
}

// ---- the den

/// Whoever is yours: at your side, and in the straw.
pub fn den(p: &mut Canvas, g: &Game) {
    let Some(run) = g.run() else { return };
    p.backdrop("fields/in-den", 0., WHITE);
    p.vignette(0.4);
    p.glyph(Icon::ShadeBottom, 800., 730., 5000., 380., 0x0a0c0c, 0.92);
    p.whisper(800., 66., 40., BONE, 1., "Who walks with you tonight?");
    ground_shadow(p, 236., 684., 200., 1.);
    p.puppet(&figure(hero_sheet(run.hero.class), 236., 692., 440., 1., g.now));
    let mine = run.beasts.len() as f32;
    for (i, (h, limps)) in run.beasts.iter().enumerate() {
        let x = 470. + (i as f32 - (mine - 1.) * 0.5) * 210. + (mine - 1.) * 60.;
        beast(p, g, run, h, x, 690., if mine > 1. { 1.35 } else { 1.7 }, true);
        if *limps { tag(p, x, 868., 17., CORAL, "It still limps") }
    }
    if run.camp.den.is_empty() {
        p.pic("props/cage", 1010., 540., 150., 162., WHITE, 1.);
        framed(p, "goods/snare", 1210., 555., 120., 120., WHITE, BRASS);
        say(p, 1110., 690., 24., BONE, 0, "Nobody sleeps here yet.");
        say(p, 1110., 722., 19., MILK, 0, "Open a cage or set a snare, and somebody will.");
    }
    // Bly has been sitting with them, as long as there was room.
    let bly = figure("folk/bly-figure".into(), 742., 606., 330., if run.camp.den.is_empty() { -1. } else { 1. }, g.now);
    if mine + run.camp.den.len() as f32 <= 4. {
        ground_shadow(p, 742., 600., 120., 1.);
        p.puppet(&Puppet { now: if g.t < 1.3 { 3 } else { 2 }, ..bly });
    }
    let n = run.camp.den.len() as f32;
    let (mid, room) = if mine > 1. { (1190., 740.) } else { (1130., 904.) };
    for (i, h) in run.camp.den.iter().enumerate() {
        let x = mid + (i as f32 - (n - 1.) * 0.5) * (room / n).min(room * 0.32);
        beast(p, g, run, h, x, 690. - (i % 2) as f32 * 46., 1.4 - (i % 2) as f32 * 0.12, false);
    }
    back(p);
}
/// One of yours, and what your attack gets from it. A click on it is a hand on its head.
#[expect(clippy::too_many_arguments)]
fn beast(p: &mut Canvas, g: &Game, run: &Run, h: &Hunter, x: f32, y: f32, k: f32, mine: bool) {
    let (sheet, size) = wear(h, p.art);
    let size = size * k;
    let over = p.hit(x, y - size * 0.35, 200., size * 0.75, Cmd::Pet(h.id));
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
    p.puppet(&f);
    for i in 0..5 {
        let t = (since - 0.09 * i as f32) / 1.1;
        if (0. ..1.).contains(&t) { p.pic("ui/heart", x + (i as f32 - 2.) * 34. + (t * 6. + i as f32).sin() * 8., y - size * head(h) + 20. - t * 90., 30., 30., WHITE, (1. - t).min(t * 6.)) }
    }
    if over { say(p, 800., 116., 21., GOLD, 0, format!("{}, {}.{}", h.name, title(h).to_lowercase(), if h.minas() { " It was Mina's." } else { "" })) }
    let (attack, gift) = (run.hero.class.kit()[0], lends(h));
    say(p, x, 732., 23., if mine { TEAL } else { BONE }, 0, &h.name);
    // Your attack with its trait on it.
    gives(p, run, gift, x - 32., 772., 45.);
    let (text, c) = match gift {
        g if run.hero.worn[Slot::Hand as usize].is_some_and(|i| i.gift == g) => ("Your gloves do that already".to_string(), GRAY),
        Gift::Shell if attack.push() == 0 => (format!("Nothing. {} pushes nobody", attack.name()), GRAY),
        g => (g.graft().into(), GOLD),
    };
    tell(p, x, 812., 17., c, 0, 25, &text);
    if !mine { p.button(x, 868., 190., 46., "Take along", Cmd::Take(h.id), true); }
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
    for (k, i) in run.camp.bag.iter().take(5).enumerate() {
        let x = 1190. + k as f32 * 82.;
        let over = p.hit(x, 790., 78., 130., Cmd::SellItem(*i));
        piece(p, i, x, 770. - if over { 4. } else { 0. }, 84., WHITE, BRASS);
        amber(p, x - 18., 836., 18., if over { GOLD } else { MILK }, PIECE * PART_WORTH);
        if over { p.tip = Some((i.name(), i.text())) }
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
    ground_shadow(p, 1402., 624., 190., 1.);
    p.puppet(&figure(hero_sheet(run.hero.class), 1396., 632., 460., 1., g.now));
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
        None => say(p, 1000., 780., 24., MILK, 0, format!("{} parts of a kind make a piece.", COUNT[PIECE as usize])),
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
        // Tusks answer strikes, so only two of the three swift ones mind them.
        let (gift, now, soft) = drift(&[&a, &b, &c]).unwrap();
        assert_eq!((gift, now.as_str()), (Gift::Swift, "All three are swift."));
        assert_eq!(soft.unwrap(), (Way::Strike, "Strikes up close hurt two of them double.".to_string()));
        assert!(drift(&[]).is_none());
    }
}
