//! The village, and everything between two hunts.
use crate::{battle::*, game::*, night::crowd, pages::{figure, goal_icon, ground_shadow, told, trail}, paint::*, show::*};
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
    /// Where tonight's hunts begin.
    Roads,
}
const BLOOD: [&str; 6] = ["fox", "shell", "moth", "boar", "toad", "newt"];
pub const FACES: [&str; 4] = ["edda", "orrin", "tamsin", "bly"];
pub const LAND_ART: [&str; 5] = ["hollow", "grotto", "frost", "brink", "heart"];

// ---- small things that come back on many pages

pub fn tool_pic(t: Tool) -> String {
    ["goods/cake", "goods/salt", "goods/smoke", "goods/firepot", "icons/tale-snare"][t as usize].into()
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
pub fn piece(p: &mut Canvas, i: &Item, x: f32, y: f32, h: f32, c: u32, edge: u32) {
    let w = h * 0.75;
    p.rect(x, y, w + 7., h + 7., 0x05090d, 1.);
    p.rect(x, y, w + 4., h + 4., edge, 1.);
    p.pic(&gear_pic(i), x, y, w, h, c, 1.);
}
pub fn good(p: &mut Canvas, g: &Good, x: f32, y: f32, h: f32, c: u32) {
    if let Good::Item(i) = g { return piece(p, i, x, y, h, c, 0x8f7446) }
    tile(p, &good_pic(g), x, y, h * 0.88, c);
}
fn tile(p: &mut Canvas, name: &str, x: f32, y: f32, s: f32, c: u32) {
    p.rect(x, y, s + 6., s + 6., 0x05090d, 1.);
    p.rect(x, y, s + 3., s + 3., 0x8f7446, 1.);
    p.pic(name, x, y, s, s, c, 1.);
}
/// A drop of amber and how much.
pub fn amber(p: &mut Canvas, x: f32, y: f32, s: f32, c: u32, n: impl ToString) {
    p.pic("goods/amber", x, y, s * 1.35, s * 1.35, WHITE, 1.);
    p.left(x + s * 0.85, y, s, c, n);
}
/// Whoever runs the house looks at you.
fn keeper(p: &mut Canvas, f: Folk, text: &str) {
    p.rect(166., 268., 232., 232., 0x05090d, 1.);
    p.rect(166., 268., 226., 226., 0x8f7446, 1.);
    p.pic(&format!("folk/{}", FACES[f as usize]), 166., 268., 222., 222., WHITE, 1.);
    let lines = wrap(text, 27);
    let tall = 46. + lines.len() as f32 * 23.;
    p.rect(166., 382. + tall * 0.5, 232., tall, INK, 0.82);
    p.title(166., 402., 23., GOLD, f.name());
    for (i, l) in lines.iter().enumerate() { p.center(166., 432. + i as f32 * 23., 16., MILK, l) }
}
fn back(p: &mut Canvas, run: &Run) {
    p.button(130., 838., 180., 64., "Back", Cmd::Place(Place::Village), false);
    p.rect(100., 60., 130., 46., INK, 0.7);
    amber(p, 66., 60., 28., BONE, run.camp.amber);
}
/// Words on a busy picture.
pub fn tag(p: &mut Canvas, x: f32, y: f32, px: f32, c: u32, text: &str) {
    let w = text.chars().count() as f32 * px * 0.52 + 26.;
    p.rect(x, y, w, px * 1.55, INK, 0.72);
    p.rect(x, y + px * 0.78, w, 1.5, 0x8f7446, 0.9);
    p.center(x, y - 1., px, c, text);
}
pub fn mark(p: &mut Canvas, x: f32, y: f32, t: f32) {
    let y = y + (t * 3.).sin() * 4.;
    p.glow(x, y, 80., GOLD, 0.7);
    p.glyph(Icon::Dot, x, y, 24., 24., GOLD, 1.);
    p.cap(x, y - 1., 17., INK, "!");
}

// ---- the village

/// Where a house stands, where its name lies, how large its painting is, and by how much it is drawn smaller.
const SITES: [(&str, Option<Place>, Vec2, Vec2, (f32, f32), f32); 4] = [
    ("Den", Some(Place::Den), vec2(352., 642.), vec2(330., 692.), (363., 375.), 0.58),
    ("Market", Some(Place::Market), vec2(238., 384.), vec2(196., 426.), (345., 386.), 0.55),
    ("Forge", Some(Place::Forge), vec2(1396., 384.), vec2(1430., 426.), (401., 458.), 0.52),
    ("Bell tower", None, vec2(832., 254.), vec2(808., 294.), (277., 463.), 0.35),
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
        Place::Forge => GIFTS.iter().any(|&g| run.camp.parts[g as usize] >= PIECE),
        _ => false,
    }
}
/// One house with its light, its name and its smoke.
pub fn house_at(p: &mut Canvas, g: &Game, run: &Run, i: usize) {
    let (name, at, feet, label, (w, tall), k) = SITES[i];
    let (w, tall) = (w * k, tall * k);
    let over = at.is_some_and(|a| g.menu.is_none() && p.hit(feet.x, feet.y - tall * 0.45, w, tall, Cmd::Place(a)));
    p.glyph(Icon::Dot, feet.x, feet.y - 6., w * 1.05, w * 0.24, 0x05080c, 0.5);
    p.glow(feet.x, feet.y - tall * 0.3, w * 2., 0xffb45a, 0.22 + 0.05 * (g.now * 2.3 + feet.x).sin());
    if over { p.glow(feet.x, feet.y - tall * 0.45, w * 2.3, GOLD, 0.4) }
    let pic = format!("village/{}-1", ["den", "market", "forge", "tower"][i]);
    match p.falls(feet) {
        Some((light, lamp)) => p.lit(&pic, feet.x, feet.y - tall * 0.5, w, tall, false, light * if over { 1.15 } else { 1. }, lamp, 0.),
        None => p.pic(&pic, feet.x, feet.y - tall * 0.5, w, tall, WHITE, 1.),
    }
    if i == 2 { crate::town::smoke(p, g.now, feet.x + w * 0.2, feet.y - tall * 0.95, 0.8) }
    let Some(at) = at else { return };
    tag(p, label.x, label.y, 21., if over { GOLD } else { BONE }, name);
    if g.menu.is_none() && calls(run, at) { mark(p, feet.x + w * 0.42, feet.y - tall * 0.92, g.now + feet.x) }
}
pub fn village(p: &mut Canvas, g: &Game) {
    let Some(run) = g.run() else { return };
    p.backdrop("fields/village", 0., WHITE);
    // The moon over the ridge, and every lantern on the bridges.
    let flick = |i: usize| 1. + 0.05 * (g.now * 7.3 + i as f32 * 2.1).sin() + 0.04 * (g.now * 12.7 + i as f32).sin();
    let mut light = Light { room: vec3(0.86, 0.95, 1.12), sun: 0.3, shine: 0.3, grade: 0.35, beam: vec3(0.42, 0.72, 1.35), sky: -999., lamps: vec![] };
    light.lamps = LANTERNS.iter().enumerate().map(|(i, &(x, y))| (vec2(x, y + 22.), 235. * flick(i), 0.62 * flick(i), 0xffa84c)).collect();
    p.light(&light);
    p.hour = Some(light);
    // The Hart sinks: every night the dark below stands a little higher.
    let night = run.night() as f32;
    p.glyph(Icon::ShadeBottom, 800., 740., 5000., 200. + 9. * night, 0x040a10, 0.35 + 0.012 * night);
    for i in 0..26 {
        let k = (g.now * (0.05 + 0.02 * (i % 3) as f32) + i as f32 * 0.618).fract();
        p.glow((i as f32 * 127.) % 1600. + (g.now * 0.5 + i as f32).sin() * 30., k * 900., 8. + (i % 3) as f32 * 4., 0xe8f0ff, 0.5);
    }
    g.town.draw(p, g, run);
    p.hour = None;
    trail(p, run, 44.);
    p.rect(100., 60., 130., 46., INK, 0.7);
    amber(p, 66., 60., 28., BONE, run.camp.amber);
    if g.menu.is_none() { g.town.talk(p) }
    if p.button(800., 838., 340., 80., "Hunt", Cmd::Place(Place::Roads), true) { p.glow(800., 690., 420., TEAL, 0.5) }
    p.small(1552., 42., Icon::Menu, Cmd::Open(Menu::Pause), "Menu");
}

/// Tonight's hunts, each a piece of the land it leads to, and below them everybody who waits there.
pub fn roads(p: &mut Canvas, g: &Game) {
    let Some(run) = g.run() else { return };
    let land = LAND_ART[run.land()];
    p.backdrop("fields/wood", 0., 0x7f8aa0);
    p.vignette(0.8);
    let n = run.roads.len();
    let last = run.hunt == HUNTS;
    p.whisper(800., 92., 44., BONE, 1., if last { "The White Hart".into() } else if run.elder() { "An Elder is waiting".to_string() } else { format!("Night {}. Where will you hunt?", run.night()) });
    trail(p, run, 36.);
    for (i, r) in run.roads.iter().enumerate() {
        let (w, h) = if n == 1 { (940., 400.) } else { (460., 400.) };
        let x = 800. + (i as f32 - (n - 1) as f32 * 0.5) * 492.;
        let over = p.hit(x, 336., w, h, Cmd::Road(i));
        let y = 336. - if over { 6. } else { 0. };
        if over { p.glow(x, y, w * 1.9, GOLD, 0.35) }
        p.rect(x, y, w + 10., h + 10., 0x05090d, 1.);
        p.rect(x, y, w + 4., h + 4., if over { GOLD } else { 0x8f7446 }, 1.);
        let plate = format!("kit/{land}-plate{}", ["", "2", "3"][if land == "heart" { 0 } else { r.board.view as usize % 3 }]);
        // A window into the painting of that place.
        let ratio = h / w;
        p.stamp(&plate, Some(Rect::from_center_size(vec2(836., 400.), vec2(1050., 1050. * ratio))), x, y, w, h, 0., if over { WHITE } else { 0xd8dce6 }, 1.);
        p.glyph(Icon::ShadeBottom, x, y + h * 0.25, w, h * 0.5, INK, 0.85);
        p.badge(goal_icon(r.goal).trim_start_matches("icons/"), x - w * 0.5 + 48., y - h * 0.5 + 48., 70., WHITE);
        p.whisper(x, y + 76., 32., if over { GOLD } else { BONE }, 1., r.goal.name());
        p.whisper(x, y + 108., 17., MILK, 1., r.goal.text());
        if n == 1 {
            // The one that waits, with what it has learned from you.
            let boss = if last { Some(run.hart()) } else { run.heir() };
            if let Some(b) = boss {
                let (sheet, size) = wear(&b, p.art);
                let k = if last { 1.1 } else { 1.7 };
                ground_shadow(p, x, y + 36., size * k * 0.6, 1.);
                p.puppet(&Puppet { glow: (CORAL, 0.7), ..figure(sheet, x, y + 44., size * k, -1., g.now) });
                p.whisper(x + 330., y - 120., 26., BONE, 1., if last { "It has learned" } else { &b.name });
                for (j, q) in b.gifts().enumerate() {
                    p.badge(gift_icon(q), x + 262. + j as f32 * 68., y - 66., 54., WHITE);
                    if p.inside(x + 262. + j as f32 * 68., y - 66., 60., 60.) { p.tip = Some((q.name().into(), format!("{} {}", q.text(), q.flaw()))) }
                }
            }
        }
        let prize = match &r.prize {
            Some(Prize::Good(q)) => Some((good_pic(q), q.name(), q.text())),
            Some(Prize::Heart(k)) => Some(("ui/heart".into(), format!("{k} more max HP"), "For good.".into())),
            Some(Prize::Cub(h)) => {
                let (sheet, size) = wear(h, p.art);
                p.puppet(&figure(sheet, x - w * 0.5 + 52., y + 192., size * 0.62, 1., g.now));
                Some((String::new(), format!("{}, {}", h.name, title(h).to_lowercase()), told(h)))
            }
            None => None,
        };
        if let Some((pic, name, text)) = prize {
            if !pic.is_empty() { p.pic(&pic, x - w * 0.5 + 52., y + 162., 52., 52., WHITE, 1.) }
            p.left(x - w * 0.5 + 90., y + 162., 20., GOLD, &name);
            if p.inside(x, y + 162., w, 56.) { p.tip = Some((name, text)) }
        }
        if let Some(s) = r.scene {
            p.pic(crate::battle::scene::scene_icon(s), x + w * 0.5 - 66., y - h * 0.5 + 46., 104., 70., WHITE, 1.);
            if p.inside(x + w * 0.5 - 66., y - h * 0.5 + 46., 104., 70.) { p.tip = Some((s.name().into(), s.text().into())) }
        }
        if n > 1 { p.key(x + w * 0.5 - 24., y + h * 0.5 - 24., &(i + 1).to_string()) }
    }
    p.whisper(800., 574., 20., MILK, 1., format!("{} of them are out there", run.wood.len()));
    crowd(p, g, &run.wood, vec2(800., 740.), 1240., 0.95, g.t);
    p.button(130., 838., 180., 64., "Back", Cmd::Place(Place::Village), false);
}

/// Whoever is yours: at your side, and in the straw.
pub fn den(p: &mut Canvas, g: &Game) {
    let Some(run) = g.run() else { return };
    p.backdrop("fields/in-den", 0., WHITE);
    p.vignette(0.6);
    back(p, run);
    keeper(p, Folk::Bly, "One walks with you, and your attack gets its trait. The others look for things while you're away.");
    let all: Vec<(&Hunter, bool)> = run.beasts.iter().map(|b| (&b.0, true)).chain(run.camp.den.iter().map(|h| (h, false))).collect();
    let on = g.pick.and_then(|id| all.iter().find(|h| h.0.id == id)).or(all.first()).copied();
    for (i, &(h, mine)) in all.iter().enumerate() {
        let x = 420. + i as f32 * 190.;
        let y = 640. + (i % 2) as f32 * 18.;
        let (sheet, size) = wear(h, p.art);
        let over = p.hit(x, y - 70., 170., 190., Cmd::Pick(h.id));
        ground_shadow(p, x, y, size, 1.);
        let mut f = figure(sheet, x, y + 8., size * 1.3, 1., g.now);
        if over || on.is_some_and(|o| o.0.id == h.id) { f.glow = (GOLD, 0.8) } else if mine { f.glow = (TEAL, 0.7) }
        if let Some((id, when)) = g.petted && id == h.id && g.now - when < 0.8 { f.y -= ((g.now - when) * 9.).sin().abs() * 16. }
        p.puppet(&f);
        tag(p, x, y + 36., 19., if mine { TEAL } else { BONE }, &h.name);
        if mine { p.whisper(x, y + 66., 16., TEAL, 1., "walks with you") }
        else if let Some((_, q)) = run.camp.chores.iter().find(|c| c.0.id == h.id) { p.whisper(x, y + 66., 16., GOLD, 1., format!("found {}", q.name().to_lowercase())) }
    }
    let Some((h, mine)) = on else {
        p.whisper(800., 460., 26., MILK, 1., "Nobody sleeps here yet. A cage or a snare brings somebody.");
        return;
    };
    p.slab(900., 250., 900., 280.);
    p.left(500., 148., 34., BONE, &h.name);
    p.left(500., 184., 19., GRAY, format!("{}   HP {}   Bite {}", title(h), h.max_hp(), h.bite()));
    let lends = h.gift.unwrap_or(h.body.gift());
    let own = run.hero.class.kit()[0].name();
    p.left(500., 222., 21., GOLD, format!("{own}: {}", lends.graft().to_lowercase()));
    for (j, q) in h.gifts().enumerate() {
        p.badge(gift_icon(q), 518., 266. + j as f32 * 44., 36., WHITE);
        p.left(546., 266. + j as f32 * 44., 17., MILK, format!("{}: {}", q.name(), q.text()));
    }
    if !mine { p.button(1210., 180., 220., 66., "Take along", Cmd::Take(h.id), true); }
    p.button(1210., if mine { 180. } else { 256. }, 180., 56., "Pet", Cmd::Pet(h.id), false);
}
pub fn market(p: &mut Canvas, g: &Game) {
    let Some(run) = g.run() else { return };
    p.backdrop("fields/in-market", 0., WHITE);
    p.vignette(0.6);
    back(p, run);
    keeper(p, Folk::Tamsin, "Amber for things, things for amber. I'm fair on Tuesdays.");
    p.slab(920., 300., 1180., 400.);
    for (i, w) in run.camp.shelf.iter().enumerate() {
        let (x, y) = (430. + i as f32 * 196., 270.);
        let Some(w) = w else { p.whisper(x, y, 20., GRAY, 1., "Sold"); continue };
        let can = run.buys(i);
        let over = p.hit(x, y + 30., 184., 270., Cmd::Buy(i));
        if over { p.glow(x, y, 320., GOLD, 0.3) }
        good(p, w, x, y - if over { 4. } else { 0. }, 150., if can { WHITE } else { 0x8a8f94 });
        for (j, l) in wrap(&w.name(), 17).iter().take(2).enumerate() { p.center(x, y + 98. + j as f32 * 20., 17., if over { GOLD } else { MILK }, l) }
        amber(p, x - 22., y + 146., 22., if can { BONE } else { CORAL }, w.worth());
        if over { p.tip = Some((w.name(), w.text())) }
    }
    p.slab(920., 640., 1180., 200.);
    p.left(350., 562., 18., GRAY, "You sell");
    for (k, q) in GIFTS.into_iter().enumerate() {
        let (x, y, n) = (400. + k as f32 * 92., 630., run.camp.parts[k]);
        let over = n > 0 && p.hit(x, y + 12., 88., 130., Cmd::SellPart(q));
        tile(p, &format!("goods/part-{k}"), x, y - if over { 4. } else { 0. }, 66., if n > 0 { WHITE } else { 0x3c474e });
        p.loud(x + 26., y + 26., 22., if n > 0 { BONE } else { FAINT }, 1., n);
        if n > 0 { amber(p, x - 14., y + 62., 17., if over { GOLD } else { MILK }, PART_WORTH) }
        if p.inside(x, y, 80., 80.) { p.tip = Some((q.part().into(), format!("{PIECE} make a piece of {}.", q.name()))) }
    }
    for (k, i) in run.camp.bag.iter().take(7).enumerate() {
        let (x, y) = (980. + k as f32 * 78., 630.);
        let over = p.hit(x, y + 12., 74., 130., Cmd::SellItem(*i));
        piece(p, i, x, y - if over { 4. } else { 0. }, 80., WHITE, 0x8f7446);
        amber(p, x - 18., y + 62., 17., if over { GOLD } else { MILK }, ITEM_WORTH / 2);
        if over { p.tip = Some((i.name(), i.text())) }
    }
}
/// Six kinds of parts, and what each of them can be: gloves, a coat, a charm.
pub fn forge(p: &mut Canvas, g: &Game) {
    let Some(run) = g.run() else { return };
    p.backdrop("fields/in-forge", 0., WHITE);
    p.vignette(0.6);
    back(p, run);
    keeper(p, Folk::Orrin, "Three of a kind, and it's yours. What they grew against you, you can wear against them.");
    p.slab(860., 450., 1080., 760.);
    for (s, slot) in SLOTS.into_iter().enumerate() {
        let y = 268. + s as f32 * 186.;
        p.left(350., y - 16., 22., GOLD, slot.name());
        p.left(350., y + 10., 15., GRAY, slot.works_on());
    }
    for (k, gift) in GIFTS.into_iter().enumerate() {
        let (x, n) = (560. + k as f32 * 142., run.camp.parts[k]);
        tile(p, &format!("goods/part-{k}"), x - 22., 130., 58., if n > 0 { WHITE } else { 0x55606a });
        p.loud(x + 36., 130., 24., if n >= PIECE { GOLD } else if n > 0 { BONE } else { FAINT }, 1., format!("{n}/{PIECE}"));
        if p.inside(x, 130., 120., 66.) { p.tip = Some((gift.part().into(), format!("What a beast with {} leaves behind.", gift.name()))) }
        for (s, slot) in SLOTS.into_iter().enumerate() {
            let (i, y) = (Item { slot, gift }, 268. + s as f32 * 186.);
            let (worn, has, can) = (run.hero.worn[s] == Some(i), run.camp.has(i), run.forges(i));
            let over = if has { p.hit(x, y, 126., 168., Cmd::Dress(i)) } else if can { p.hit(x, y, 126., 168., Cmd::Forge(i)) } else { p.inside(x, y, 126., 168.) };
            if worn { p.glow(x, y, 260., TEAL, 0.5) } else if can { p.glow(x, y, 250., GOLD, 0.25 + 0.1 * (g.now * 3.).sin()) }
            piece(p, &i, x, y - if over && (has || can) { 4. } else { 0. }, 148., if worn || has || can { WHITE } else { 0x4a545c }, if worn { TEAL } else if can || has { GOLD } else { 0x3a444c });
            if worn || has { tag(p, x, y + 66., 15., if worn { TEAL } else { GOLD }, if worn { "Worn" } else { "Yours" }) }
            if over { p.tip = Some((i.name(), format!("{}{}", i.text(), if has { "\nClick to put it on." } else if can { "\nClick, and Orrin makes it." } else { "" }))) }
        }
    }
}
