//! The expedition outside of its fights: who goes, the doors, what lies on the ground, strange things and the fire.
use crate::{card, dress::*, field, game::*, icon, kit::*, pages::*, paint::*, talk};
use nights_rules::*;

/// Somebody on their feet, `k` times as large as on the board. `how` is the last word on the figure. True under the cursor.
fn stand(p: &mut Canvas, g: &Game, who: &Kind, at: Vec2, k: f32, face: f32, how: impl FnOnce(&mut Puppet)) -> bool {
    let (sheet, h) = wear(who, p.art);
    let mut f = figure(sheet, at.x, at.y, h * k, face, g.now);
    if matches!(who, Kind::Beast(b) if b.body == Body::Moth) { f.y -= (12. + (g.now * 2.6 + at.x).sin() * 5.) * k }
    how(&mut f);
    ground_shadow(p, at.x, at.y, 110. * k, f.fade);
    dressed(p, &f, who);
    let high = h * k * crown(who);
    p.inside(at.x, at.y - high * 0.5, if matches!(who, Kind::Person(_)) { 130. } else { 170. } * k, high)
}
/// The card of whoever is under the cursor, on the other side of the page.
fn about(p: &mut Canvas, who: Option<Kind>) {
    if let Some(k) = who.filter(|_| p.tip.is_none()) { card::card(p, &k, None, if p.mouse.x > 800. { 190. } else { 1410. }) }
}
fn times(n: u8) -> String {
    match n { 1 => "once".into(), 2 => "twice".into(), _ => format!("{n} times") }
}
fn number(n: usize) -> &'static str {
    ["nothing", "one", "two", "three", "four", "five"][n.min(5)]
}

// ---- before the stairs
pub fn party(p: &mut Canvas, g: &Game, run: &Run) {
    let elder = run.herd.iter().find(|b| b.id == run.elder).unwrap();
    p.backdrop("fields/rim", 0., WHITE);
    let flick = 1. + 0.04 * (g.now * 8.3).sin() + 0.03 * (g.now * 13.1).sin();
    let light = Light { room: vec3(0.92, 0.95, 1.05), sky: -999., grade: 0.15, lamps: vec![(vec2(362., 250.), 520. * flick, 0.45, 0xffb45a), (vec2(1238., 250.), 520. * flick, 0.45, 0xffb45a)], ..default() };
    p.light(&light);
    p.hour = Some(light);
    let mut look = None;
    // Whoever stayed below stands down there with it.
    for (i, (q, trip)) in run.graves.iter().rev().take(6).enumerate() {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let at = vec2(800. + side * (205. + 34. * (i / 2) as f32), 404. - 8. * (i / 2) as f32);
        let on = stand(p, g, &Kind::Person(*q), at, 0.62, -side, |f| (f.grey, f.fade, f.light) = (1., 0.5, vec3(0.5, 0.8, 0.95)));
        p.murmur(at.x, 262. - 20. * (i / 2) as f32, 16., 0xa8cfd6, 1., q.name());
        if on { p.tip = Some((q.name().into(), format!("{}. Stayed below on expedition {trip}", q.class.name()))) }
    }
    if stand(p, g, &Kind::Beast(*elder), vec2(800., 414.), 1.42, -1., |f| f.light = Vec3::splat(0.66)) { look = Some(Kind::Beast(*elder)) }
    heading(p, &format!("Expedition {}", run.trip), &below(run));
    good_at(p, elder, vec2(948., 388.));
    p.foot(760., 320., 0.85);
    for (i, q) in run.people.iter().enumerate() {
        let x = 800. + 430. * (i as f32 - 1.);
        if stand(p, g, &Kind::Person(*q), vec2(x, 606.), 1.36, 1., |_| {}) { look = Some(Kind::Person(*q)) }
        for (k, w) in q.worn().enumerate() { worn(p, w, vec2(x - 160., 580. - 54. * k as f32), 50.) }
        p.whisper(x, 646., 32., BONE, 1., q.name());
        let past = if q.trips == 0 { "new here".into() } else { format!("came back {}", times(q.trips)) };
        p.murmur(x, 676., 18., if q.trips == 0 { TEAL } else { GOLD }, 1., format!("{}, {past}", q.class.name()));
        // What was a flaw can have become a good one.
        let quirk = |k: Quirk| (icon::quirk(k), k.name(), k.text(), if k.good() { TEAL } else { 0xffa08a });
        for (k, (pic, name, text, c)) in [(icon::nature(q.nature), q.nature.name(), q.nature.text(), BONE), quirk(q.good), quirk(q.flaw)].into_iter().enumerate() {
            let x = x + 128. * (k as f32 - 1.);
            sign(p, &pic, x, 716., 42., name, text);
            p.center(x, 750., 16., c, name);
        }
        for (k, s) in q.skills.iter().enumerate() { sign(p, &icon::skill(*s), x + 62. * (k as f32 - 1.5), 794., 50., s.name(), s.text()) }
    }
    // Whoever is new says something, one after the other.
    for (i, q) in run.people.iter().filter(|q| q.trips == 0).enumerate() {
        let (t, slot) = (g.t - 1. - 4.2 * i as f32, run.people.iter().position(|o| o.id == q.id).unwrap_or(0));
        // None of the bubbles lies over the Elder.
        let (at, side) = [(vec2(300., 338.), -1.), (vec2(905., 470.), 1.), (vec2(1300., 338.), 1.)][slot];
        says(p, &talk::first(run, q), at, side, span(t, 0., 0.3) * (1. - span(t, 3.9, 0.3)));
    }
    p.button(800., 858., 300., 66., "Go down", Cmd::Next, true);
    about(p, look);
}
/// Words in a bubble whose tail ends at `at`. It opens to the right, or to the left.
fn says(p: &mut Canvas, line: &str, at: Vec2, side: f32, a: f32) {
    if a <= 0. { return }
    let l = even(line, 28);
    let (w, h) = (l.iter().map(|l| l.chars().count()).max().unwrap_or(0) as f32 * 9.4 + 76., 72. + 25. * l.len() as f32);
    let c = vec2(at.x + side * w * 0.22, at.y - h * 0.5);
    p.paper(c.x, c.y, w, h, side < 0., a);
    for (k, t) in l.iter().enumerate() { p.written(c.x, c.y - h * 0.09 + 25. * (k as f32 - (l.len() - 1) as f32 * 0.5), 19., 0x2a1a08, a, t) }
}
/// A part somebody has, with its name and what it does under the cursor.
fn worn(p: &mut Canvas, w: Part, at: Vec2, s: f32) {
    p.glyph(Icon::Dot, at.x, at.y, s * 1.12, s * 1.12, 0x0b1a22, 0.95);
    p.glyph(Icon::Halo, at.x, at.y, s * 1.16, s * 1.16, 0xb48d4c, 1.);
    part_pic(p, w, at.x, at.y, s * 0.92);
    if p.inside(at.x, at.y, s, s) { p.tip = Some((w.name().into(), w.text().into())) }
}
/// Who leads the wood, and what is between the two of you.
pub fn below(run: &Run) -> String {
    let Some(b) = run.herd.iter().find(|b| b.id == run.elder) else { return String::new() };
    match (b.killed, b.away) {
        (Some(n), _) => format!("{} killed {} and is still down there.", b.name(), PEOPLE[n as usize % PEOPLE.len()]),
        (_, 0) => format!("{}, a {}, leads the wood.", b.name(), b.kind()),
        (_, n) => format!("{} got away from you {}, and leads the wood.", b.name(), times(n)),
    }
}

// ---- the doors
/// What becomes of a beast that you leave in peace.
fn grows(b: &Beast) -> &'static str {
    let older = Beast { age: b.age + 1, ..*b }.stage() > b.stage();
    match (b.gift.is_none() && b.body != Body::Boar, older, b.stage()) { (true, ..) => "gets tusks", (_, true, 0) => "grows up", (_, true, _) => "gets old", _ => "gets older" }
}
/// Where a door is: the middle of its opening, and the ground before it.
const DOORS: [Vec2; 2] = [vec2(307., 320.), vec2(1295., 320.)];
pub fn path(p: &mut Canvas, g: &Game, run: &Run) {
    let doors = run.doors().to_vec();
    if doors.len() < 2 { return last_door(p, g, run, &doors) }
    p.backdrop("fields/fork", 100., WHITE);
    let on = (0..2).find(|&i| p.inside(DOORS[i].x, 460., 520., 720.)).filter(|_| g.menu.is_none());
    let mut light = lit(run);
    light.lamps = vec![(vec2(806., 90.), 760., if run.dark() { 0. } else { 0.5 }, 0xffb45a)];
    light.lamps.extend(on.map(|i| (DOORS[i] + vec2(0., 90.), 380., 0.55, 0xffc98a)));
    p.light(&light);
    p.hour = Some(light);
    let mut look = None;
    for (i, r) in doors.iter().enumerate() {
        let (x, y) = (DOORS[i].x, 512.);
        let (here, gone) = (on == Some(i), on == Some(1 - i));
        p.hit(x, y - 190., 430., 400., Cmd::Door(i));
        match r {
            Room::Beasts(_) => look = look.or(pack(p, g, run, &run.pack(r), vec2(x, y), 1., 500., here, gone)),
            Room::Strange(t) => {
                thing(p, *t, vec2(x, y + 8.), 330., if here { 1. } else { 0.72 });
                p.whisper(x, 566., 30., BONE, 1., t.name());
                p.murmur(x, 600., 19., MILK, 1., t.text());
                promise(p, x, "No fight. Something for one of you.", gone.then_some("It won't wait for you."));
            }
            Room::Chest => {
                prop(p, "chest-shut", vec2(x, y + 8.), 260., if here { 1. } else { 0.72 });
                p.whisper(x, 566., 30., BONE, 1., "A chest");
                p.murmur(x, 600., 19., MILK, 1., "Somebody was here before you.");
                promise(p, x, if run.light > 1 { "No fight. One part of three." } else { "No fight. Two parts of four." }, gone.then_some("It won't wait for you."));
            }
        }
        p.button(x, 742., 230., 62., "This way", Cmd::Door(i), true);
    }
    lantern(p, run, vec2(806., 84.), 146., if on.is_some() { -1 } else { 0 });
    cost(p, run, vec2(806., 206.));
    p.title(800., 256., 46., BONE, "Which way?");
    p.whisper(800., 299., 22., GOLD, 1., "The beasts you leave behind grow.");
    steps(p, run, 800., 352.);
    ours(p, g, run, vec2(800., 742.), on.map_or(0., |i| [-1., 1.][i]), &mut look);
    turn_round(p);
    about(p, look);
}
/// What this door gives, or what it does when you take the other one.
fn promise(p: &mut Canvas, x: f32, gain: &str, loss: Option<&str>) {
    p.murmur(x, 668., 20., if loss.is_some() { CORAL } else { TEAL }, 1., loss.unwrap_or(gain));
}
/// What has grown on a beast, and its trick once it is old.
fn good_at(p: &mut Canvas, b: &Beast, at: Vec2) {
    let mut signs: Vec<(String, &str, &str)> = vec![];
    if let Some(w) = b.wild { signs.push((icon::wild(w), w.name(), w.text())) }
    if let Some(q) = b.gift { signs.push((icon::gift(q), q.name(), q.text())) }
    if b.stage() == 2 { let t = b.body.trick(); signs.push((icon::trick(t), t.name(), t.text())) }
    for (j, s) in signs.iter().enumerate() { sign(p, &s.0, at.x + 40. * (j as f32 - (signs.len() - 1) as f32 * 0.5), at.y, 34., s.1, s.2) }
}
/// Beasts in the dark. Under each what it is called and what it is good at, and what becomes of it if you go the other way.
#[expect(clippy::too_many_arguments)]
fn pack(p: &mut Canvas, g: &Game, run: &Run, all: &[Beast], at: Vec2, k: f32, wide: f32, here: bool, gone: bool) -> Option<Kind> {
    let n = all.len();
    let step = wide / n as f32;
    let mut look = None;
    let dim = match (here, run.dark()) { (true, _) => 1., (_, true) => 0.3, _ => 0.6 };
    // The Elder stands before its own. Without it every second one stands a step behind.
    let lead = all.iter().any(|b| b.id == run.elder);
    let back = |i: usize| if lead { all[i].id != run.elder } else { i % 2 == 1 };
    let many = n > 3 && !lead;
    for i in (0..n).filter(|&i| back(i)).chain((0..n).filter(|&i| !back(i))) {
        let (x, far) = (at.x + (i as f32 - (n - 1) as f32 * 0.5) * step, back(i));
        let k = if many { 0.78 } else { 1. } * k * match (lead, far) { (true, false) => 1.4, (_, true) => 0.88, _ => 1. };
        let on = stand(p, g, &Kind::Beast(all[i]), vec2(x, at.y - if far { k * if many { 105. } else { 74. } } else { 0. }), k, if x > at.x + 1. { -1. } else { 1. }, |f| {
            f.light = Vec3::splat(dim * if far { 0.85 } else { 1. });
            if here { f.glow = (GOLD, 0.8) } else if gone { f.glow = (CORAL, 0.8) }
        });
        if on { look = Some(Kind::Beast(all[i])) }
    }
    for (i, b) in all.iter().enumerate() {
        let x = at.x + (i as f32 - (n - 1) as f32 * 0.5) * step;
        p.murmur(x, at.y + 46., if b.named() { 22. } else { 19. }, if b.named() { GOLD } else { MILK }, 1., if b.named() { b.name() } else { b.body.name().into() });
        good_at(p, b, vec2(x, at.y + 82.));
        if gone {
            let t = grows(b);
            if t == "gets tusks" { p.pic("icons/tusks", x, at.y + 126., 40., 40., WHITE, 1.) } else { p.glyph(Icon::Up, x, at.y + 126., 30., 30., CORAL, 1.) }
            p.murmur(x, at.y + 156., 17., CORAL, 1., t);
        }
    }
    let kinds: Vec<String> = BODIES.iter().filter(|&&b| all.iter().any(|o| o.body == b)).map(|b| format!("a {}", b.name().to_lowercase())).collect();
    if !gone { p.murmur(at.x, at.y + 156., 20., TEAL, 1., format!("Parts of {}", list(&kinds))) }
    look
}
/// The Elder's own: no second way.
fn last_door(p: &mut Canvas, g: &Game, run: &Run, doors: &[Room]) {
    let Some(room) = doors.first() else { return };
    p.backdrop("fields/down", 20., WHITE);
    let mut light = lit(run);
    light.lamps = vec![(vec2(408., 268.), 620., if run.dark() { 0. } else { 0.5 }, 0xffb45a), (vec2(1080., 520.), 520., 0.35, 0xffc98a)];
    p.light(&light);
    p.hour = Some(light);
    let mut all = run.pack(room);
    let mid = all.len() / 2;
    all.swap(0, mid);
    let elder = all.iter().find(|b| b.id == run.elder).copied();
    let on = p.hit(1080., 440., 900., 560., Cmd::Door(0));
    let mut look = pack(p, g, run, &all, vec2(1080., 566.), 1.45, 960., on, false);
    lantern(p, run, vec2(408., 268.), 170., if on { -1 } else { 0 });
    cost(p, run, vec2(408., 402.));
    p.title(1080., 70., 46., BONE, "The bottom of the stairs");
    p.whisper(1080., 114., 22., GOLD, 1., elder.map_or("They are waiting.".into(), |b| format!("{} is here. It won't run this time.", b.name())));
    steps(p, run, 1080., 172.);
    p.button(1080., 788., 260., 66., "Go in", Cmd::Door(0), true);
    ours(p, g, run, vec2(330., 726.), 1., &mut look);
    turn_round(p);
    if let Some(Kind::Beast(b)) = look && b.id == run.elder && p.tip.is_none() { card::boss(p, &b, if p.mouse.x > 800. { 190. } else { 1410. }) } else { about(p, look) }
}
/// Far from everything that leads on: nobody clicks there by habit.
fn turn_round(p: &mut Canvas) {
    if p.button(130., 858., 200., 54., "Turn back", Cmd::Back, false) { p.tip = Some(("Turn back".into(), "Go home with everything that has grown on you.".into())) }
}
/// What the next room does to the lantern, or what the dark does to you.
fn cost(p: &mut Canvas, run: &Run, at: Vec2) {
    if run.light > 1 { p.murmur(at.x, at.y, 16., GRAY, 1., "Every room burns one flame") } else { p.murmur(at.x, at.y, 16., 0xc7a4ff, 1., "Dark ahead: 2 fear each, but one part more") }
}
/// The hour of the way: warm while the lantern burns.
fn lit(run: &Run) -> Light {
    Light { room: if run.dark() { vec3(0.5, 0.62, 0.82) } else { vec3(0.95, 0.96, 1.) }, sky: -999., grade: 0.15, ..default() }
}
/// Your people on the way, small, with what they have left.
fn ours(p: &mut Canvas, g: &Game, run: &Run, at: Vec2, face: f32, look: &mut Option<Kind>) {
    let all: Vec<&Person> = run.alive().collect();
    for (i, q) in all.iter().enumerate() {
        let x = at.x + (i as f32 - (all.len() - 1) as f32 * 0.5) * 138.;
        if stand(p, g, &Kind::Person(**q), vec2(x, at.y + if i % 2 == 1 { 10. } else { 0. }), 0.86, if face != 0. { face } else if x > at.x + 1. { -1. } else { 1. }, |_| {}) { *look = Some(Kind::Person(**q)) }
        state(p, q, x, at.y + 38., 104., 0, 0);
    }
}
/// A thing of the wood on its patch of ground, or hanging over it.
fn thing(p: &mut Canvas, t: Thing, at: Vec2, h: f32, light: f32) {
    let (name, k) = [("fruit", 1.), ("grave", 0.72), ("ring", 0.62), ("water", 0.62), ("rope", 1.)][t as usize];
    prop(p, name, at, h * k, light);
}
fn prop(p: &mut Canvas, name: &str, at: Vec2, h: f32, light: f32) {
    let name = format!("props/{name}");
    let size = p.art.size(&name);
    let w = h * size.x / size.y;
    p.pic("gen/glow", at.x, at.y - h * 0.06, w * 1.35, w * 0.42, 0x030608, 0.8);
    let c = (light * 255.) as u32;
    p.pic(&name, at.x, at.y - h * 0.5, w, h, c << 16 | c << 8 | c, 1.);
}

// ---- where a fight was, and where strange things are
/// The ground of the layer you are in: that of the fight, if there was one.
fn ground(p: &mut Canvas, g: &Game, run: &Run, lamp: Vec2) -> f32 {
    let land = [0, 0, 1, 1, 2, 3, 3][run.layer.min(6)];
    let (land, view) = g.save.ground.unwrap_or((land, (run.trip as usize + run.layer) % 3));
    let here = field::lies(land, view);
    p.backdrop(here.plate, 0., 0x3a4048);
    p.ground(here.plate);
    let light = Light { room: vec3(0.62, 0.66, 0.74), lamps: vec![(lamp, 760., 0.6, 0xffc98a)], sky: 0., grade: 0.15, ..default() };
    p.light(&light);
    p.hour = Some(light);
    p.vignette(0.6);
    here.edge
}
fn heading(p: &mut Canvas, head: &str, line: &str) {
    p.glyph(Icon::ShadeTop, 800., 70., 5000., 210., INK, 0.85);
    // The moon of some lands stands right behind the words.
    p.pic("gen/glow", 800., 106., 260. + 17. * line.len() as f32, 150., INK, 0.85);
    p.title(800., 60., 46., BONE, head);
    p.whisper(800., 108., 24., GOLD, 1., line);
}
/// How many parts one may take after a fight, and why.
fn share(run: &Run, take: usize, away: &[Beast]) -> String {
    // The Elder of the first room can't be stopped, so nobody counts it.
    let fled: Vec<String> = away.iter().filter(|b| b.id != run.elder || run.layer > 0).map(|b| b.name()).collect();
    let dark = if run.dark() { "nobody counts in the dark" } else { "" };
    let greedy = run.alive().find(|q| q.nature == Nature::Greedy).map(|q| format!("{} is greedy", q.name()));
    let nobody = if away.is_empty() { "Nobody got away" } else { "Nobody else got away" };
    let why = match (fled.is_empty(), greedy, dark) {
        (false, _, "") => format!("{} got away", list(&fled)),
        (false, ..) => format!("{} got away, but {dark}", list(&fled)),
        (_, None, "") => nobody.into(),
        (_, Some(g), "") => format!("{nobody}, and {g}"),
        (_, None, _) => format!("{nobody}, and {dark}"),
        (_, Some(g), _) => format!("{nobody}, {g}, and {dark}"),
    };
    format!("{why}: take {}.", number(take))
}
pub fn spoils(p: &mut Canvas, g: &Game, run: &Run, parts: &[Part], take: usize, away: &[Beast]) {
    let edge = ground(p, g, run, vec2(800., 380.));
    let chest = run.taken.last().is_some_and(|&i| run.rooms[run.layer].get(i) == Some(&Room::Chest));
    let got = g.waits().and_then(|t| Some((run.people.iter().find(|q| q.id == t.who)?, t.all.first()?)));
    let line = match got {
        Some((q, Deal::Grows(w))) => format!("{} has the {} now.", q.name(), w.name()),
        _ if g.held.is_some() => "Now click who will wear it.".into(),
        _ if parts.is_empty() => "They will be back, and older.".into(),
        _ if g.save.took => format!("Take {} more.", number(take)),
        _ if chest => format!("You may take {}.", number(take)),
        _ => share(run, take, away),
    };
    let mut look = None;
    // Those who got away, at the edge of the light. They have turned round once more.
    for (i, b) in away.iter().enumerate() {
        let (side, k) = (if i % 2 == 0 { 1. } else { -1. }, span(g.t, 0.2 + 0.25 * i as f32, 1.6));
        let at = vec2(800. + side * (430. + 205. * k + 40. * (i / 2) as f32), edge + 62. + 106. * (i / 2) as f32);
        let on = stand(p, g, &Kind::Beast(*b), at, 0.62, if k < 1. { side } else { -side }, |f| {
            if k < 1. { walk(f, Some(b.body), k * 2.2) }
            f.light = vec3(0.6, 0.66, 0.8);
        });
        if on { look = Some(Kind::Beast(*b)) }
        p.murmur(at.x, at.y + 18., 18., CORAL, k, b.name());
    }
    if chest { prop(p, "chest-open", vec2(800., 326.), 190., 0.85) }
    heading(p, match (parts.is_empty(), chest) { (true, _) => "They all got away", (_, true) => "Somebody's chest", _ => "What is left of them" }, &line);
    let y = 338.;
    for (i, w) in parts.iter().enumerate() {
        let x = 800. + (i as f32 - (parts.len() - 1) as f32 * 0.5) * 232.;
        let mine = g.held == Some(i);
        let over = p.hit(x, y + 46., 224., 270., Cmd::Take(i));
        let up = if over && !mine { 8. } else { 0. };
        p.pic("gen/glow", x, y + 40., 330., 380., INK, 0.7);
        p.pic("gen/glow", x, y + 126., 380., 150., INK, 0.85);
        if over { p.glow(x, y, 260., GOLD, 0.45) }
        if !mine { part_pic(p, *w, x, y - up, 172.) }
        p.murmur(x, y + 108., 24., if mine { FAINT } else { GOLD }, 1., w.name());
        for (k, l) in even(w.text(), 24).iter().enumerate() { p.murmur(x, y + 138. + 23. * k as f32, 18., if mine { FAINT } else { MILK }, 1., l) }
    }
    p.foot(790., 260., 0.8);
    let held = g.held.and_then(|i| parts.get(i)).copied();
    let all: Vec<&Person> = run.alive().collect();
    for (i, q) in all.iter().enumerate() {
        let at = vec2(800. + (i as f32 - (all.len() - 1) as f32 * 0.5) * 400., 752.);
        let same = held.is_some_and(|w| q.has(w));
        let on = held.is_some() && p.hit(at.x, 690., 320., 420., if same { Cmd::No("They wear that already.") } else { Cmd::Sew(q.id) });
        let shown = held.filter(|_| on).map_or(**q, |w| with(q, w));
        let k = g.told.as_ref().filter(|t| t.who == q.id).map_or(9., |t| t.t);
        let over = stand(p, g, &Kind::Person(shown), at, 1.02, if at.x > 801. { -1. } else { 1. }, |f| {
            if held.is_some() && !same { f.glow = if on { (GOLD, 1.) } else { (TEAL, 0.7) } }
            bloom(f, k);
        });
        if over && held.is_none() { look = Some(Kind::Person(**q)) }
        state(p, q, at.x, 779., 150., 0, 0);
        let lost = held.filter(|_| on && !same).and_then(|w| q.parts[w.1 as usize].map(|b| Part(b, w.1)));
        let has: Vec<Part> = q.worn().collect();
        for (k, w) in has.iter().enumerate() {
            let spot = vec2(at.x + 47. * (k as f32 - (has.len() - 1) as f32 * 0.5), 858.);
            worn(p, *w, spot, 40.);
            if lost == Some(*w) { p.glyph(Icon::Cross, spot.x, spot.y, 40., 40., CORAL, 1.) }
        }
        if let Some(w) = held.filter(|_| on) {
            let (c, t) = match lost { _ if same => (GRAY, format!("Wears {} already", w.name())), Some(l) => (CORAL, format!("Loses {}", l.name())), None => (TEAL, "Nothing there yet".into()) };
            p.murmur(at.x, if has.is_empty() { 858. } else { 889. }, 18., c, 1., t);
        }
    }
    p.button(1490., 850., 170., 54., if parts.is_empty() { "Go on" } else { "Leave it" }, Cmd::Pass, parts.is_empty());
    if let Some(w) = held.filter(|_| !p.hot.is_some_and(|c| matches!(c, Cmd::Sew(_)))) { part_pic(p, w, p.mouse.x, p.mouse.y - 20., 130.) }
    if held.is_none() && g.told.as_ref().is_none_or(|t| t.t > 2.) { about(p, look) }
    // It is on them. Any click leads on.
    if g.waits().is_some() { p.hit(800., 450., 5000., 3000., Cmd::Next); }
}
/// Somebody with one part more.
fn with(q: &Person, w: Part) -> Person {
    let mut q = *q;
    q.parts[w.1 as usize] = Some(w.0);
    q
}
/// A flash and a jolt when something has grown, `t` seconds ago.
fn bloom(f: &mut Puppet, t: f32) {
    if t > 1.4 { return }
    f.flash = (BONE, 0.9 * (1. - span(t, 0., 0.7)));
    f.glow = (GOLD, 1. - span(t, 0.6, 0.8));
    f.squash = thump(t, 0.16);
}
/// Somebody after all of this has happened to them, as far as one can see it.
fn after(q: &Person, all: &[Deal]) -> Person {
    all.iter().fold(*q, |q, d| if let Deal::Grows(w) = d { with(&q, *w) } else { q })
}
/// One line of what a strange thing does: a picture and few words. Gold grows, red hurts.
fn deal(p: &mut Canvas, q: &Person, d: &Deal, x: f32, y: f32) {
    let none = ("", "");
    let (c, text, tip) = match d {
        Deal::Grows(w) => (GOLD, match q.parts[w.1 as usize] { None => format!("Grows {}", w.name()), Some(b) if b == w.0 => format!("Grows {} again", w.name()), Some(b) => format!("Grows {}, loses {}", w.name(), Part(b, w.1).name()) }, (w.name(), w.text())),
        Deal::Learns(s, slot) => (GOLD, format!("Learns {}, forgets {}", s.name(), q.skills[*slot].name()), (s.name(), s.text())),
        Deal::Sheds(k) => (GOLD, format!("Gets {}, loses {}", k.name(), q.flaw.name()), (k.name(), k.text())),
        Deal::Wakes => (CORAL, "Wakes one more beast".into(), ("The bell is loud", "One more beast in the next fight")),
        Deal::Heals(_) => (TEAL, d.text(), none),
        Deal::Fear(n) | Deal::All(n) if *n < 0 => (TEAL, d.text(), none),
        _ => (CORAL, d.text(), none),
    };
    let half = text.chars().count() as f32 * 4.6;
    let at = vec2(x - half - 6., y);
    let icon = match d {
        Deal::Learns(s, _) => icon::skill(*s),
        Deal::Sheds(k) => icon::quirk(*k),
        Deal::Wakes => "icons/beast".into(),
        Deal::Drowsy => icon::is("asleep"),
        Deal::Heals(_) => "ui/heart".into(),
        Deal::Bleeds(_) => "ui/heart-broken".into(),
        _ => "icons/fear".into(),
    };
    match (d, icon.strip_prefix("icons/")) {
        (Deal::Grows(w), _) => part_pic(p, *w, at.x, at.y, 38.),
        (_, Some(name)) => p.badge(name, at.x, at.y, 28., WHITE),
        _ => p.pic(&icon, at.x, at.y, 28., 26., WHITE, 1.),
    }
    p.left(x - half + 16., y, 18., c, text);
    if tip != none && p.inside(x, y, half * 2. + 50., 32.) { p.tip = Some((tip.0.into(), tip.1.into())) }
}
/// What it does to HP and fear, for the bars.
fn sums(all: &[Deal]) -> (i32, i32) {
    all.iter().fold((0, 0), |(hp, fear), d| match d { Deal::Heals(n) => (hp + n, fear), Deal::Bleeds(n) => (hp - n, fear), Deal::Fear(n) | Deal::All(n) => (hp, fear + n), _ => (hp, fear) })
}
pub fn strange(p: &mut Canvas, g: &Game, run: &Run, t: Thing) {
    let all: Vec<&Person> = run.alive().collect();
    // They stand round it, and nobody before it.
    let (mid, xs): (f32, &[f32]) = match all.len() { 3 => (985., &[300., 670., 1300.]), 2 => (800., &[400., 1200.]), _ => (960., &[560.]) };
    ground(p, g, run, vec2(mid, 480.));
    heading(p, t.name(), t.text());
    thing(p, t, vec2(mid, 600.), 430., 1.);
    p.foot(780., 280., 0.8);
    let mut look = None;
    for (i, q) in all.iter().enumerate() {
        let at = vec2(xs[i], 636.);
        let deals = run.deal(q.id);
        let on = deals.is_some() && p.hit(at.x, 660., 380., 460., Cmd::Touch(q.id));
        let shown = deals.as_ref().filter(|_| on).map_or(**q, |d| after(q, d));
        let over = stand(p, g, &Kind::Person(shown), at, 1.2, if at.x > mid { -1. } else { 1. }, |f| if on { f.glow = (GOLD, 1.) } else if deals.is_none() { f.light = Vec3::splat(0.65) });
        if over && !on { look = Some(Kind::Person(**q)) }
        let (hp, fear) = deals.as_ref().filter(|_| on).map_or((0, 0), |d| sums(d));
        state(p, q, at.x, 668., 150., hp, fear);
        match &deals {
            Some(all) => {
                p.button(at.x, 748., 270., 54., &format!("{} touches it", q.name()), Cmd::Touch(q.id), on);
                for (k, d) in all.iter().enumerate() { deal(p, q, d, at.x, 800. + 34. * k as f32) }
            }
            None => p.murmur(at.x, 742., 20., GRAY, 1., format!("{} won't go near it.", q.name())),
        }
    }
    p.button(mid, 748., 200., 54., "Leave it", Cmd::Pass, false);
    about(p, look);
}
/// It has happened: who touched it, changed, and what they got.
pub fn touched(p: &mut Canvas, g: &Game, run: &Run, t: Thing, told: &Told) {
    let Some(q) = run.people.iter().find(|q| q.id == told.who) else { return };
    ground(p, g, run, vec2(800., 430.));
    heading(p, t.name(), "");
    const SHOWS: f32 = 0.8;
    let k = span(told.t, 0., 0.7);
    thing(p, t, vec2(560., 560.), 360., 1.);
    let who = if told.t < SHOWS { *q } else { after(q, &told.all) };
    p.shine("gen/glow", vec2(900., 480.), 620., 560., 0., GOLD, 0.5 * (1. - span((told.t - SHOWS).abs(), 0., 0.8)));
    stand(p, g, &Kind::Person(who), vec2(1010. - 110. * k, 640.), 1.75, -1., |f| {
        if k < 1. { walk(f, None, k * 1.5) }
        if told.t > SHOWS { bloom(f, told.t - SHOWS) } else { f.flash = (BONE, 0.9 * span(told.t, 0.5, 0.3)) }
    });
    p.foot(780., 280., 0.8);
    p.whisper(900., 684., 30., BONE, 1., q.name());
    for (i, d) in told.all.iter().enumerate() {
        if told.t > SHOWS + 0.3 + 0.35 * i as f32 { deal(p, q, d, 900., 726. + 34. * i as f32) }
    }
    p.button(1470., 850., 200., 60., "Go on", Cmd::Next, true);
}

// ---- the fire
pub fn camp(p: &mut Canvas, g: &Game, run: &Run) {
    p.backdrop("fields/fire", 0., WHITE);
    let flick = 1. + 0.05 * (g.now * 8.3).sin() + 0.04 * (g.now * 13.1).sin();
    let fire = vec2(800., 540.);
    let light = Light { room: vec3(0.8, 0.86, 1.), sky: -999., grade: 0.15, lamps: vec![(fire, 620. * flick, 0.7, 0xffa84c)], ..default() };
    p.light(&light);
    // Whoever is about at night looks in.
    for i in 0..7 {
        let a = i as f32 * 1.618;
        let on = ((g.now * 0.4 + a * 3.).sin() * 3.).clamp(0., 1.);
        let at = vec2(480. + (a * 377.) % 640., 372. + (a * 91.) % 90.);
        for d in [-7., 7.] { p.shine("gen/glow", at + vec2(d, 0.), 11., 9., 0., 0xffd05a, 0.8 * on) }
    }
    p.hour = Some(light);
    prop(p, "camp", vec2(800., 742.), 470., 1.);
    p.shine("gen/glow", vec2(782., 588.), 520. * flick, 400. * flick, 0., 0xffa040, 0.22);
    p.embers(vec2(782., 570.), 10, g.now);
    let on = RESTS.iter().enumerate().position(|(i, _)| p.inside(800. + 460. * (i as f32 - 1.), 822., 440., 150.));
    // What each of them would do. The rules say it themselves.
    let then: Vec<Run> = RESTS.iter().map(|&r| { let mut then = run.clone(); then.rest(r); then }).collect();
    let gives = |i: usize, q: &Person| then[i].people.iter().find(|o| o.id == q.id).map_or((0, 0), |o| (o.hp - q.hp, o.fear - q.fear));
    let mut look = None;
    let beds = [(vec2(440., 560.), 1.), (vec2(1180., 560.), -1.), (vec2(1010., 706.), -1.)];
    for q in run.alive() {
        let (at, face) = beds[q.class as usize];
        if stand(p, g, &Kind::Person(*q), at, 1.1, face, |_| {}) { look = Some(Kind::Person(*q)) }
    }
    p.foot(800., 250., 0.9);
    for q in run.alive() {
        let (at, face) = beds[q.class as usize];
        let (hp, fear) = on.map_or((0, 0), |i| gives(i, q));
        state(p, q, at.x - face * 170., at.y - 60., 130., hp, fear);
    }
    heading(p, "The fire", "One thing for all of you. Then the wood has its night.");
    lantern(p, run, vec2(1500., 110.), 130., on.map_or(0, |i| then[i].light - run.light));
    for (i, (who, line)) in talk::evening(run).iter().enumerate() {
        let a = span(g.t, 0.9 + 3. * i as f32, 0.35);
        let Some(q) = run.alive().find(|q| q.id == *who) else { continue };
        let (at, face) = beds[q.class as usize];
        says(p, line, vec2(at.x + face * 40., at.y - 206.), face, a);
    }
    for (i, &r) in RESTS.iter().enumerate() {
        let x = 800. + 460. * (i as f32 - 1.);
        p.button(x, 778., 330., 62., r.name(), Cmd::Rest(r), true);
        p.murmur(x, 824., 18., GOLD, 1., r.text());
        let all: Vec<&Person> = run.alive().collect();
        for (k, q) in all.iter().enumerate() {
            let x = x + 140. * (k as f32 - (all.len() - 1) as f32 * 0.5);
            bust(p, &Kind::Person(**q), x - 46., 864., 44., 1.);
            let (hp, fear) = gives(i, q);
            p.pic("ui/heart", x - 13., 864., 18., 18., if hp > 0 { WHITE } else { 0x5b6871 }, 1.);
            p.left(x - 3., 864., 18., if hp > 0 { TEAL } else { GRAY }, format!("+{hp}"));
            if fear < 0 { p.pic("icons/fear", x + 37., 864., 16., 16., WHITE, 1.); p.left(x + 46., 864., 18., 0xc7a4ff, fear) }
        }
    }
    about(p, look);
}

/// What has just grown is seen before the page goes on, by itself after the last part and at a click after a strange thing; nobody turns round by mistake.
#[test]
fn the_page_waits_until_it_was_seen() {
    let path = std::env::temp_dir().join(format!("nights-road-{}.json", std::process::id()));
    let mut g = Game::open(path.clone());
    let mut run = Run::new(3);
    let who = run.people[0].id;
    let part = Part(Body::Fox, Place::Head);
    run.stage = Stage::Spoils { parts: vec![part, Part(Body::Moth, Place::Back)], take: 2, away: vec![] };
    g.save.run = Some(run);
    g.command(Cmd::Resume);
    g.command(Cmd::Take(0));
    g.command(Cmd::Sew(who));
    assert!(g.told.is_some() && g.waits().is_none(), "one more lies there");
    assert!(Game::open(path.clone()).save.took, "that is known after a break too");
    g.command(Cmd::Take(0));
    g.command(Cmd::Sew(who));
    assert!(g.waits().is_some_and(|t| matches!(t.was.as_ref().unwrap().stage, Stage::Spoils { .. })));
    g.command(Cmd::Next);
    assert!(g.told.is_none() && !g.save.took && !matches!(g.run().unwrap().stage, Stage::Spoils { .. }));

    let run = g.save.run.as_mut().unwrap();
    run.stage = Stage::Strange(Thing::Ring);
    let who = run.alive().find(|q| run.deal(q.id).is_some()).unwrap().id;
    g.command(Cmd::Touch(who));
    assert!(g.waits().is_some_and(|t| t.who == who && !t.all.is_empty()));
    g.command(Cmd::Next);
    assert!(g.waits().is_none());

    g.save.run.as_mut().unwrap().stage = Stage::Path;
    g.command(Cmd::Back);
    assert!(matches!(g.run().unwrap().stage, Stage::Path));
    g.command(Cmd::Back);
    assert!(matches!(g.run().unwrap().stage, Stage::End(_)));
    let _ = std::fs::remove_file(path);
}
/// A click takes a part and a click gives it away; so does carrying it there.
#[test]
fn a_part_is_clicked_or_carried() {
    let path = std::env::temp_dir().join(format!("nights-carry-{}.json", std::process::id()));
    let (mut g, mut art) = (Game::open(path.clone()), Art::new());
    let mut run = Run::new(3);
    let who = run.people[1].id;
    run.stage = Stage::Spoils { parts: vec![Part(Body::Fox, Place::Head), Part(Body::Moth, Place::Back), Part(Body::Newt, Place::Eyes)], take: 3, away: vec![] };
    g.save.run = Some(run);
    g.command(Cmd::Resume);
    let mut go = |g: &mut Game, on: Option<Cmd>, left: bool, hit: bool| {
        let at = on.map_or(Vec2::splat(5.), |c| g.spots.iter().find(|s| s.1 == c).unwrap_or_else(|| panic!("no {c:?} in {:?}", g.spots)).0.center());
        frame(g, &mut art, &Input { dt: 0.05, size: [1600., 900.], mouse: at.to_array(), left, left_hit: hit, focused: true, ..default() });
    };
    for _ in 0..30 { go(&mut g, None, false, false) }
    for (left, carried) in [(false, 0), (true, 1)] {
        go(&mut g, Some(Cmd::Take(0)), true, true);
        assert_eq!(g.held, Some(0));
        go(&mut g, None, left, false);
        go(&mut g, Some(Cmd::Sew(who)), left, false);
        go(&mut g, Some(Cmd::Sew(who)), false, !left);
        assert_eq!(g.run().unwrap().people[1].worn().count(), carried + 1);
        go(&mut g, None, false, false);
    }
    // Space hurries the others. It carries nothing. And nobody gets what they wear already.
    let same = g.run().unwrap().people[1].worn().next().unwrap();
    let Stage::Spoils { parts, take, .. } = &mut g.save.run.as_mut().unwrap().stage else { panic!("all parts are gone") };
    (*parts, *take) = (vec![same, Part(Body::Newt, Place::Tail)], 2);
    let other = g.run().unwrap().people[0].id;
    g.command(Cmd::Take(1));
    go(&mut g, None, true, false);
    for held in [true, false] { go(&mut g, Some(Cmd::Sew(other)), held, false) }
    assert_eq!((g.held, g.run().unwrap().people[0].worn().count()), (Some(1), 0));
    g.command(Cmd::Take(0));
    go(&mut g, None, false, false);
    assert!(g.spots.iter().any(|s| s.1 == Cmd::Sew(other)) && !g.spots.iter().any(|s| s.1 == Cmd::Sew(who)));
    let _ = std::fs::remove_file(path);
}
