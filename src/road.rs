//! The expedition outside of its fights: who goes, the doors, what lies on the ground, strange things and the fire.
use crate::{card, dress::*, field::{self, HEX, spot}, game::*, icon, kit::*, pages::*, paint::*, talk};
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
fn about(p: &mut Canvas, run: &Run, who: Option<Kind>) {
    if let Some(k) = who.filter(|_| p.tip.is_none()) { card::before(p, run, &k, if p.mouse.x > 800. { 190. } else { 1410. }) }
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
        let quirk = |k: Quirk| (icon::quirk(k), k.name(), k.text(), if k.mark() { TEAL } else { 0xffa08a });
        let all: Vec<_> = [(icon::nature(q.nature), q.nature.name(), q.nature.text(), BONE)].into_iter().chain(q.mark.into_iter().chain([q.flaw]).map(quirk)).collect();
        let mid = (all.len() - 1) as f32 * 0.5;
        for (k, (pic, name, text, c)) in all.into_iter().enumerate() {
            let x = x + 128. * (k as f32 - mid);
            sign(p, &pic, x, 716., 42., name, text);
            p.center(x, 750., 16., c, name);
        }
        let all: Vec<Skill> = q.skills.iter().flatten().copied().collect();
        for (k, s) in all.iter().enumerate() { sign(p, &icon::skill(*s), x + 62. * (k as f32 - (all.len() - 1) as f32 * 0.5), 794., 50., s.name(), s.text()) }
    }
    // Whoever is new says something, one after the other.
    for (i, q) in run.people.iter().filter(|q| q.trips == 0).enumerate() {
        let (t, slot) = (g.t - 1. - 4.2 * i as f32, run.people.iter().position(|o| o.id == q.id).unwrap_or(0));
        // None of the bubbles lies over the Elder.
        let (at, side) = [(vec2(300., 338.), -1.), (vec2(905., 470.), 1.), (vec2(1300., 338.), 1.)][slot];
        says(p, &talk::first(run, q), at, side, span(t, 0., 0.3) * (1. - span(t, 3.9, 0.3)));
    }
    p.button(800., 858., 300., 66., "Go down", Cmd::Next, true);
    about(p, run, look);
}
/// Words in a bubble whose tail ends at `at`. It opens to the right, or to the left.
fn says(p: &mut Canvas, line: &str, at: Vec2, side: f32, a: f32) {
    if a <= 0. { return }
    let l = even(line, 28);
    let (w, h) = (l.iter().map(|l| l.chars().count()).max().unwrap_or(0) as f32 * 9.4 + 44., 26. + 25. * l.len() as f32);
    let c = vec2(at.x + side * w * 0.22, at.y - 26. - h * 0.5);
    // A line down to whoever speaks.
    p.line(vec2(at.x, c.y + h * 0.5), at, 1.5, RIM, a);
    p.rect(c.x, c.y, w, h, 0x121311, 0.92 * a);
    p.frame(c.x, c.y, w, h, 1.5, RIM, a);
    for (k, t) in l.iter().enumerate() { p.written(c.x, c.y + 25. * (k as f32 - (l.len() - 1) as f32 * 0.5), 19., BONE, a, t) }
}
/// A part somebody has, with its name and what it does under the cursor.
fn worn(p: &mut Canvas, w: Part, at: Vec2, s: f32) {
    p.glyph(Icon::Dot, at.x, at.y, s * 1.12, s * 1.12, 0x0b1a22, 0.95);
    p.glyph(Icon::Halo, at.x, at.y, s * 1.16, s * 1.16, RIM, 1.);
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

// ---- what the rules know before you go in
/// The ground behind this door, hex for hex. The rules only draw it when you enter, but from the same dice every time.
fn behind(run: &Run, door: usize) -> Option<Board> {
    let mut then = run.clone();
    then.enter(door);
    then.fight().map(|f| f.board.clone())
}
/// Everybody who got away on this expedition and is alive.
fn away(run: &Run) -> Vec<Beast> {
    run.gone.iter().filter_map(|id| run.herd.iter().find(|b| b.id == *id)).copied().collect()
}
/// Those of them who will stand in the den, through this door or through any. Nobody knows before the camp: that is when the den is dealt.
fn waiting(run: &Run, door: Option<usize>) -> Vec<Beast> {
    let den = |r: &Run| -> Vec<Beast> { r.rooms.get(LAYERS - 1).map_or(vec![], |d| r.pack(&d[0])).into_iter().filter(|b| r.gone.contains(&b.id)).collect() };
    let after = |door: Option<usize>| {
        let mut then = run.clone();
        if let Some(i) = door { then.stage = Stage::Strange(Thing::Ring); then.taken.push(i) }
        then.pass();
        den(&then)
    };
    match (&run.stage, door) {
        // Whoever the bell has woken may stand behind the door instead.
        _ if run.layer != CAMP + 1 || run.more > 0 => den(run),
        (Stage::Path, None) => { let other = after(Some(1)); after(Some(0)).into_iter().filter(|b| other.contains(b)).collect() }
        (_, door) => after(door),
    }
}
/// Under the way down: the faces of those you let go. As soon as the den is dealt, those who stand in it.
fn let_go(p: &mut Canvas, run: &Run, at: Vec2, door: Option<usize>, look: &mut Option<Kind>) {
    let known = run.layer > CAMP;
    let all = if known { waiting(run, door) } else { away(run) };
    if all.is_empty() { return }
    let elder = run.herd.iter().find(|b| b.id == run.elder).map(|b| b.name()).unwrap_or_default();
    let it = if all.len() == 1 { "it" } else { "them" };
    p.murmur(at.x, at.y - 46., 19., CORAL, 1., if known { format!("Waiting with {elder}") } else if all.len() <= SURE { format!("Got away. You'll meet {it} again.") } else { "Got away".into() });
    faces(p, &all, at, 58., look);
}
/// So many that got away before the camp are all met again after it, behind the door you take or in the den.
const SURE: usize = 4;
/// Three faces at most, and how many more there are. Under each its name.
fn faces(p: &mut Canvas, all: &[Beast], at: Vec2, s: f32, look: &mut Option<Kind>) {
    let (n, step) = (all.len().min(3), s + 34.);
    for (i, b) in all[..n].iter().enumerate() {
        let x = at.x + (i as f32 - (n - 1) as f32 * 0.5) * step;
        bust(p, &Kind::Beast(*b), x, at.y, s, -1.);
        p.murmur(x, at.y + s * 0.5 + 14., 16., MILK, 1., b.name());
        if p.inside(x, at.y, s, s) { *look = Some(Kind::Beast(*b)) }
    }
    if all.len() > n { p.murmur(at.x + n as f32 * 0.5 * step + 8., at.y, 20., MILK, 1., format!("+{}", all.len() - n)) }
}
/// The ground as the fight will show it: a small painting, `w` wide.
fn map(p: &mut Canvas, b: &Board, at: Vec2, w: f32) {
    // What a fight's page shows of it, from here to there.
    const TOP: f32 = 296.;
    const LOW: f32 = 806.;
    let (here, mid, k) = (field::place(b), vec2(800., (TOP + LOW) * 0.5), w / 1600.);
    let high = (LOW - TOP) * k;
    field::scene(false);
    p.rect(at.x + 2., at.y + 5., w + 8., high + 8., 0x020609, 0.5);
    p.rect(at.x, at.y, w + 6., high + 6., 0x070707, 1.);
    p.rect(at.x, at.y, w + 3., high + 3., RIM, 1.);
    let was = (std::mem::replace(&mut p.lens, (Vec2::ZERO, k)), std::mem::replace(&mut p.off, at - mid * k));
    let cut = p.art.size(here.plate) / PLATE;
    p.stamp(here.plate, Some(Rect { min: (vec2(0., TOP) + EDGE) * cut, max: (vec2(1600., LOW) + EDGE) * cut }), mid.x, mid.y, 1600., LOW - TOP, 0., 0xc8ccd2, 1.);
    p.lie = Lie::Ground;
    let full = |p: &mut Canvas, name: &str, h: Hex, c: u32, a: f32| p.pic(name, spot(h).x, spot(h).y, HEX.x * 1.01, HEX.y * 1.01, c, a);
    for h in Hex::all() {
        full(p, "gen/groove", h, here.line.0, here.line.1);
    }
    for rim in [false, true] { for h in Hex::all() {
        let (name, c) = match b.tile(h) {
            Tile::Water => (format!("kit/{}-pool", field::water(here.land)), 0x8d9a98),
            Tile::Pit => (format!("kit/{}-pit", here.land), WHITE),
            Tile::Ice => ("kit/frost-ice".into(), 0x7d8894),
            Tile::Thorn if !rim => { full(p, "gen/hex", h, 0x1c1408, 0.42); full(p, "kit/hollow-bramble", h, WHITE, 1.); continue }
            _ => continue,
        };
        // As on the board: first what fills the hole, then the shore where the neighbour is something else.
        let shore = |i: &usize| if rim { *i > 0 && !(h.step(i - 1).valid() && b.tile(h.step(i - 1)) == b.tile(h)) } else { *i == 0 };
        for i in (0..7).filter(shore) { p.stamp(&name, Some(Rect::new(i as f32 * 378. + 0.5, 0.5, i as f32 * 378. + 377.5, 290.5)), spot(h).x, spot(h).y, HEX.x * 1.02, HEX.y * 1.02, 0., c, 1.) }
    } }
    for h in Hex::all().filter(|&h| b.tile(h) == Tile::Rock) {
        let (c, (kind, w, tall)) = (spot(h), field::block(here.land, field::salt(h, 3)));
        p.lie = Lie::Foot(c);
        p.pic(&format!("kit/{}-{kind}", here.land), c.x, c.y + 34. - w * tall * 0.5, w, w * tall, WHITE, 1.);
    }
    p.lie = Lie::Page;
    (p.lens, p.off) = was;
    let does = [(Tile::Thorn, "thorns", format!("Thorns: {SLAM} to a beast pushed in.")), (Tile::Water, "water", format!("Water: {SLAM} and two lost turns for a beast pushed in.")), (Tile::Ice, "ice", "Ice: whoever is pushed here slides on.".into()), (Tile::Pit, "pits", "Pits: a beast pushed in is dead.".into())];
    let all: Vec<_> = does.into_iter().filter(|t| b.tiles.contains(&t.0)).collect();
    let names: Vec<String> = all.iter().map(|t| t.1.into()).collect();
    p.murmur(at.x, at.y + high * 0.5 + 20., 20., BONE, 1., if names.is_empty() { "Open ground".into() } else { crate::night::capital(&list(&names)) });
    if p.inside(at.x, at.y, w, high) { p.clear = Some((at.y - high * 0.5, at.y + high * 0.5 + 34.)); p.tip = Some(("The ground you will fight on".into(), all.into_iter().map(|t| t.2 + "\n").collect::<String>() + "Your three start on the left.")) }
}
/// How large a fight's page paints its plate, and how much of that lies beside the page.
const PLATE: Vec2 = vec2(1616., 909.6);
const EDGE: Vec2 = vec2(8., 4.8);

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
    let mut light = lit();
    light.lamps = vec![(vec2(806., 90.), 760., 0.5, 0xffb45a)];
    light.lamps.extend(on.map(|i| (DOORS[i] + vec2(0., 90.), 380., 0.55, 0xffc98a)));
    p.light(&light);
    p.hour = Some(light);
    let mut look = None;
    for (i, r) in doors.iter().enumerate() {
        let (x, y) = (DOORS[i].x, 512.);
        let (here, gone) = (on == Some(i), on == Some(1 - i));
        p.hit(x, y - 190., 430., 400., Cmd::Door(i));
        match r {
            Room::Beasts(_) => {
                if let Some(b) = behind(run, i) { map(p, &b, vec2(x + if i == 0 { 28. } else { -8. }, 206.), 350.) }
                look = look.or(pack(p, g, run, &run.pack(r), vec2(x, y), 1., 500., here, on.filter(|_| gone)))
            }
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
                promise(p, x, "No fight. One part of four.", gone.then_some("It won't wait for you."));
            }
        }
        p.button(x, 742., 230., 62., "This way", Cmd::Door(i), true);
    }
    p.title(800., 256., 46., BONE, "Which way?");
    p.whisper(800., 299., 22., GOLD, 1., "The beasts you leave behind grow.");
    steps(p, run, 800., 352.);
    let_go(p, run, vec2(800., 462.), on, &mut look);
    ours(p, g, run, vec2(800., 742.), on.map_or(0., |i| [-1., 1.][i]), &mut look);
    turn_round(p);
    about(p, run, look);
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
/// Beasts in the dark. Under each what it is called and what it is good at, and what becomes of it if you go the `other` way.
#[expect(clippy::too_many_arguments)]
fn pack(p: &mut Canvas, g: &Game, run: &Run, all: &[Beast], at: Vec2, k: f32, wide: f32, here: bool, other: Option<usize>) -> Option<Kind> {
    let (n, gone) = (all.len(), other.is_some());
    let step = wide / n as f32;
    let mut look = None;
    let dim = if here { 1. } else { 0.6 };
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
        let (size, c, name) = if b.named() || b.elder { (22., GOLD, b.name()) } else { (19., MILK, b.body.name().into()) };
        p.murmur(x, at.y + 46., size, c, 1., name);
        good_at(p, b, vec2(x, at.y + 82.));
        let below = gone && waiting(run, other).contains(b);
        if !gone && run.gone.contains(&b.id) { p.murmur(x, at.y + 116., 17., CORAL, 1., "got away") }
        if gone {
            let t = if below { "waits below" } else { grows(b) };
            if below { p.pic("icons/elder", x, at.y + 126., 34., 34., WHITE, 1.) } else if t == "gets tusks" { p.pic("icons/tusks", x, at.y + 126., 40., 40., WHITE, 1.) } else { p.glyph(Icon::Up, x, at.y + 126., 30., 30., CORAL, 1.) }
            p.murmur(x, at.y + 156., 17., CORAL, 1., t);
        }
    }
    let kinds: Vec<String> = BODIES.iter().filter(|&&b| all.iter().any(|o| o.body == b)).map(|b| format!("a {}", b.name().to_lowercase())).collect();
    if !gone && !lead { p.murmur(at.x, at.y + 156., 20., TEAL, 1., format!("Parts of {}", list(&kinds))) }
    look
}
/// The Elder's own: no second way.
fn last_door(p: &mut Canvas, g: &Game, run: &Run, doors: &[Room]) {
    let Some(room) = doors.first() else { return };
    p.backdrop("fields/down", 20., WHITE);
    let mut light = lit();
    light.lamps = vec![(vec2(408., 268.), 620., 0.5, 0xffb45a), (vec2(1080., 520.), 520., 0.35, 0xffc98a)];
    p.light(&light);
    p.hour = Some(light);
    let mut all = run.pack(room);
    let mid = all.len() / 2;
    all.swap(0, mid);
    let elder = all.iter().find(|b| b.id == run.elder).copied();
    let on = p.hit(1080., 440., 900., 560., Cmd::Door(0));
    let mut look = pack(p, g, run, &all, vec2(1080., 566.), 1.45, 960., on, None);
    p.title(1080., 70., 46., BONE, "The bottom of the stairs");
    p.whisper(1080., 114., 22., GOLD, 1., elder.map_or("They are waiting.".into(), |b| format!("{} is here. It won't run this time.", b.name())));
    steps(p, run, 1080., 172.);
    map(p, &run.den, vec2(1398., 762.), 368.);
    let_go(p, run, vec2(744., 778.), None, &mut look);
    p.button(1072., 788., 250., 66., "Go in", Cmd::Door(0), true);
    ours(p, g, run, vec2(330., 726.), 1., &mut look);
    turn_round(p);
    about(p, run, look);
}
/// Far from everything that leads on: nobody clicks there by habit.
fn turn_round(p: &mut Canvas) {
    if p.button(130., 858., 200., 54., "Turn back", Cmd::Back, false) { p.tip = Some(("Turn back".into(), "Go home with everything that has grown on you.".into())) }
}
fn lit() -> Light {
    Light { room: vec3(0.95, 0.96, 1.), sky: -999., grade: 0.15, ..default() }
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
    let (name, k) = [("fruit", 1.), ("grave", 0.72), ("ring", 0.62), ("rope", 1.)][t as usize];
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
    let land = PLACE[run.layer.min(LAYERS - 1)];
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
/// How many parts one may take after a fight, and why it is more than one.
fn share(run: &Run, take: usize, away: &[Beast]) -> String {
    let greedy = run.alive().find(|q| q.nature == Nature::Greedy).map(|q| format!(", and {} is greedy", q.name()));
    if away.is_empty() { format!("Nobody got away{}: take {}.", greedy.unwrap_or_default(), number(take)) } else { format!("Take {}.", number(take)) }
}
/// Those who got away from this fight: their faces, what they will have learnt, and where you meet them, if that is certain.
fn ran(p: &mut Canvas, run: &Run, away: &[Beast], at: Vec2, look: &mut Option<Kind>) {
    const S: f32 = 60.;
    let elder = run.herd.iter().find(|b| b.id == run.elder).map(|b| b.name()).unwrap_or_default();
    // The next night comes for certain, and it learns by what hurt it most.
    let learns = |b: &Beast| b.sore().map(Way::answer).filter(|&g| !b.has(g) && b.id != run.elder);
    let one = match away { [b] => Some((b.name(), learns(b))), _ => None };
    let den = if run.layer + 1 < LAYERS { waiting(run, None) } else { vec![] };
    let text = if run.layer < CAMP && self::away(run).len() <= SURE {
        match one { Some((n, Some(g))) => format!("{n} ran down. You'll meet it again, with {}.", crate::night::THING[g as usize].to_lowercase()), Some((n, _)) => format!("{n} ran down. You'll meet it again."), None => "They ran down. You'll meet them again.".into() }
    } else if away.iter().all(|b| den.contains(b)) {
        one.map_or(format!("They ran down. They wait with {elder}."), |o| format!("{} ran down. It waits with {elder}.", o.0))
    } else {
        match one { Some((n, Some(g))) => format!("{n} got away. Tonight it learns: {}.", g.name()), Some((n, _)) => format!("{n} got away."), None => "They got away. Tonight they learn from it.".into() }
    };
    let (shown, wide) = (away.len().min(3), p.art.letters.line(1, 22., &text).wide);
    let row = shown as f32 * (S + 34.) + if away.len() > 3 { 34. } else { 0. };
    let left = at.x - (row + wide) * 0.5;
    for _ in 0..2 { p.pic("gen/glow", at.x, at.y, (row + wide) * 1.5, 130., INK, 0.75) }
    faces(p, away, vec2(left + shown as f32 * (S + 34.) * 0.5, at.y), S, look);
    for (i, b) in away[..shown].iter().enumerate() {
        if let Some(g) = learns(b) { p.badge(gift_icon(g), left + (i as f32 + 0.5) * (S + 34.) + S * 0.5, at.y + S * 0.34, 30., WHITE) }
    }
    p.murmur(left + row + wide * 0.5, at.y, 22., BONE, 1., text);
}
pub fn spoils(p: &mut Canvas, g: &Game, run: &Run, parts: &[Part], take: usize, away: &[Beast]) {
    ground(p, g, run, vec2(800., 380.));
    let chest = run.taken.last().is_some_and(|&i| run.rooms[run.layer].get(i) == Some(&Room::Chest));
    let got = g.waits().and_then(|t| Some((run.people.iter().find(|q| q.id == t.who)?, t.all.first()?)));
    let line = match got {
        Some((q, Deal::Grows(w))) => format!("{} has the {} now.", q.name(), w.name()),
        _ if g.held.is_some() => "Now click who will wear it.".into(),
        _ if parts.is_empty() => "Nothing of them is left here.".into(),
        _ if g.save.took => format!("Take {} more.", number(take)),
        _ if chest => format!("You may take {}.", number(take)),
        _ => share(run, take, away),
    };
    let mut look = None;
    if chest { prop(p, "chest-open", vec2(800., 326.), 190., 0.85) }
    heading(p, match (parts.is_empty(), chest) { (true, _) => "They all got away", (_, true) => "Somebody's chest", _ => "What is left of them" }, &line);
    if !away.is_empty() { ran(p, run, away, vec2(800., 180.), &mut look) }
    let y = 350.;
    let mut eye = g.held.and_then(|i| parts.get(i)).copied();
    for (i, w) in parts.iter().enumerate() {
        let x = 800. + (i as f32 - (parts.len() - 1) as f32 * 0.5) * 232.;
        let mine = g.held == Some(i);
        let over = p.hit(x, y + 46., 224., 260., Cmd::Take(i));
        let up = if over && !mine { 8. } else { 0. };
        p.pic("gen/glow", x, y + 40., 330., 380., INK, 0.7);
        p.pic("gen/glow", x, y + 126., 380., 150., INK, 0.85);
        if over { p.glow(x, y, 260., GOLD, 0.45); eye = eye.or(Some(*w)) }
        if !mine { part_pic(p, *w, x, y - up, 164.) }
        p.murmur(x, y + 100., 24., if mine { FAINT } else { GOLD }, 1., w.name());
        for (k, l) in even(w.text(), 24).iter().enumerate() { p.murmur(x, y + 129. + 22. * k as f32, 18., if mine { FAINT } else { MILK }, 1., l) }
    }
    p.foot(790., 260., 0.8);
    let held = g.held.and_then(|i| parts.get(i)).copied();
    let all: Vec<&Person> = run.alive().collect();
    for (i, q) in all.iter().enumerate() {
        let at = vec2(745. + (i as f32 - (all.len() - 1) as f32 * 0.5) * 430., 762.);
        let same = eye.is_some_and(|w| q.has(w));
        let on = held.is_some() && p.hit(at.x + 60., 700., 400., 400., if same { Cmd::No("They wear that already.") } else { Cmd::Sew(q.id) });
        let shown = held.filter(|_| on).map_or(**q, |w| with(q, w));
        // What the fight has made of them, for life.
        let mark = q.mark.filter(|_| g.save.bare.contains(&q.id));
        let k = g.told.as_ref().filter(|t| t.who == q.id).map_or(if mark.is_some() && g.t > 0.7 { g.t - 0.7 } else { 9. }, |t| t.t);
        let over = stand(p, g, &Kind::Person(shown), at, 1.02, 1., |f| {
            if held.is_some() && !same { f.glow = if on { (GOLD, 1.) } else { (TEAL, 0.7) } }
            bloom(f, k);
        });
        if over && held.is_none() { look = Some(Kind::Person(**q)) }
        state(p, q, at.x, 787., 150., 0, 0);
        // What they wear, by name, beside them. The part you look at says what it would cost them, and what of theirs it goes with.
        let lost = eye.filter(|_| !same).and_then(|w| q.parts[w.1 as usize].map(|b| Part(b, w.1)));
        if let Some(m) = mark {
            let x = at.x + 104.;
            for _ in 0..2 { p.pic("gen/glow", x + 110., 592., 420., 130., INK, 0.7) }
            p.badge(icon::quirk(m).trim_start_matches("icons/"), x, 590., 50., WHITE);
            p.left(x + 32., 574., 21., GOLD, m.name());
            for (k, l) in even(m.text(), 28).iter().enumerate() { p.left(x + 32., 596. + 19. * k as f32, 16., MILK, l) }
        }
        for (k, w) in q.worn().enumerate() {
            let (x, y, half) = (at.x + 104., if mark.is_some() { 650. } else { 580. } + 38. * k as f32, p.art.letters.line(1, 18., w.name()).wide * 0.5);
            p.pic("gen/glow", x + 50., y, 270., 84., INK, 0.6);
            worn(p, w, vec2(x, y), 34.);
            p.murmur(x + 26. + half, y, 18., if lost == Some(w) { CORAL } else { MILK }, 1., w.name());
            if lost == Some(w) { p.glyph(Icon::Cross, x, y, 36., 36., CORAL, 1.) }
        }
        let Some(w) = eye.filter(|_| got.is_none()) else {
            if q.wound { p.murmur(at.x, 858., 17., CORAL, 1., "Went down: 4 HP less until home") }
            continue
        };
        let (c, t) = match lost { _ if same => (GRAY, "Wears it already".into()), Some(l) => (CORAL, format!("Loses {}", l.name())), None => (TEAL, "Nothing there yet".into()) };
        p.murmur(at.x, 858., 18., c, 1., t);
        let with: Vec<Perk> = if same { vec![] } else { goes(run.alive(), q, w).into_iter().map(|g| g.1).take(4).collect() };
        if with.is_empty() { continue }
        let x = at.x - (with.len() as f32 * 32. + 84.) * 0.5;
        p.murmur(x + 40., 883., 17., GOLD, 1., "Goes with");
        for (k, s) in with.into_iter().enumerate() {
            let at = vec2(x + 100. + 32. * k as f32, 883.);
            match s { Perk::Part(w) => worn(p, w, at, 26.), Perk::Skill(s) => sign(p, &icon::skill(s), at.x, at.y, 26., s.name(), s.text()), _ => {} }
        }
    }
    p.button(1500., 858., 170., 50., if parts.is_empty() { "Go on" } else { "Leave it" }, Cmd::Pass, parts.is_empty());
    if let Some(w) = held.filter(|_| !p.hot.is_some_and(|c| matches!(c, Cmd::Sew(_)))) { part_pic(p, w, p.mouse.x, p.mouse.y - 20., 130.) }
    if held.is_none() && g.told.as_ref().is_none_or(|t| t.t > 2.) { about(p, run, look) }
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
        Deal::Learns(s) => (GOLD, q.skills[3].map_or(d.text(), |o| format!("Learns {}, forgets {}", s.name(), o.name())), (s.name(), s.text())),
        Deal::Wakes => (CORAL, "Wakes one more beast".into(), ("The bell is loud", "One more beast in the next fight")),
        Deal::Heals(_) => (TEAL, d.text(), none),
        Deal::Fear(n) | Deal::All(n) if *n < 0 => (TEAL, d.text(), none),
        _ => (CORAL, d.text(), none),
    };
    let half = text.chars().count() as f32 * 4.6;
    let at = vec2(x - half - 6., y);
    let icon = match d {
        Deal::Learns(s) => icon::skill(*s),
        Deal::Wakes => "icons/beast".into(),
        Deal::Drowsy => icon::is("asleep"),
        Deal::Heals(_) => "ui/heart".into(),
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
    all.iter().fold((0, 0), |(hp, fear), d| match d { Deal::Heals(n) => (hp + n, fear), Deal::Fear(n) | Deal::All(n) => (hp, fear + n), _ => (hp, fear) })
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
    about(p, run, look);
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
/// Where they sit, in the order of their class, and which way they look.
const BEDS: [(Vec2, f32); 3] = [(vec2(506., 470.), 1.), (vec2(966., 590.), -1.), (vec2(1112., 470.), -1.)];
pub fn camp(p: &mut Canvas, g: &Game, run: &Run) {
    p.backdrop("fields/fire", 0., WHITE);
    let flick = 1. + 0.05 * (g.now * 8.3).sin() + 0.04 * (g.now * 13.1).sin();
    let light = Light { room: vec3(0.8, 0.86, 1.), sky: -999., grade: 0.15, lamps: vec![(vec2(800., 454.), 600. * flick, 0.7, 0xffa84c)], ..default() };
    p.light(&light);
    // Whoever is about at night looks in.
    for i in 0..7 {
        let a = i as f32 * 1.618;
        let on = ((g.now * 0.4 + a * 3.).sin() * 3.).clamp(0., 1.);
        let at = vec2(480. + (a * 377.) % 640., 322. + (a * 91.) % 70.);
        for d in [-7., 7.] { p.shine("gen/glow", at + vec2(d, 0.), 11., 9., 0., 0xffd05a, 0.8 * on) }
    }
    p.hour = Some(light);
    prop(p, "camp", vec2(800., 622.), 388., 1.);
    p.shine("gen/glow", vec2(785., 496.), 430. * flick, 330. * flick, 0., 0xffa040, 0.22);
    p.embers(vec2(785., 480.), 10, g.now);
    p.foot(780., 330., 0.95);
    // Whose skill is under the cursor, and which. Three columns of two.
    let mut look = None;
    let mut learns = None;
    for (i, &(id, two)) in run.offers.iter().enumerate() {
        let x = 800. + 510. * (i as f32 - (run.offers.len() - 1) as f32 * 0.5);
        let Some(q) = run.alive().find(|q| q.id == id) else { continue };
        let old = q.skills[3];
        let (head, less) = (format!("{} could learn", q.name()), old.map_or(String::new(), |s| format!("and would forget {}", s.name())));
        let [w, v] = [(2, 27., &head), (1, 18., &less)].map(|(f, px, s)| p.art.letters.line(f, px, s).wide);
        p.whisper(x - v * 0.5, 672., 27., BONE, 1., &head);
        p.murmur(x + 12. + w * 0.5, 673., 18., CORAL, 1., less);
        for (k, s) in two.into_iter().enumerate() {
            if offer(p, q, s, vec2(x, 741. + 101. * k as f32)) { learns = Some(id) }
        }
    }
    for q in run.alive() {
        let (at, face) = BEDS[q.class as usize];
        if stand(p, g, &Kind::Person(*q), at, 0.96, face, |f| if learns == Some(q.id) { f.glow = (GOLD, 1.) }) { look = Some(Kind::Person(*q)) }
    }
    for q in run.alive() {
        let (at, face) = BEDS[q.class as usize];
        // The fire does this for everybody.
        state(p, q, at.x - face * 156., at.y - 60., 120., run.heals(q), -q.fear.min(3));
    }
    heading(p, "The fire", "One of you learns one skill tonight.");
    steps(p, run, 1370., 60.);
    let_go(p, run, vec2(1370., 172.), None, &mut look);
    for (i, (who, line)) in talk::evening(run).iter().enumerate() {
        let a = span(g.t, 0.9 + 3. * i as f32, 0.35);
        let Some(q) = run.alive().find(|q| q.id == *who) else { continue };
        let (at, face) = BEDS[q.class as usize];
        says(p, line, vec2(at.x + face * 36., at.y - 180.), face, a);
    }
    about(p, run, look);
}
/// A skill somebody could learn: a click does it. Picture, name, numbers, and what it does in at most two lines. True under the cursor.
fn offer(p: &mut Canvas, q: &Person, s: Skill, at: Vec2) -> bool {
    const W: f32 = 484.;
    const H: f32 = 92.;
    let on = p.hit(at.x, at.y, W, H, Cmd::Learn(q.id, s));
    if on { p.glow(at.x, at.y, W * 1.2, GOLD, 0.3); p.rect(at.x, at.y, W + 8., H + 8., GOLD, 1.) }
    p.slab(at.x, at.y, W, H);
    if on { p.rect(at.x, at.y, W, H, GOLD, 0.1) }
    let left = at.x - W * 0.5;
    p.rect(left + 48., at.y, 78., 78., RIM, 1.);
    p.pic(&icon::skill(s), left + 48., at.y, 74., 74., WHITE, 1.);
    let u = Figure::of_person(q, Hex(0, 0));
    let rest = match s.rest() { 0 => String::new(), 1 => "rests a turn".into(), n => format!("rests {n} turns") };
    let harm = s.harm(u.lo, u.hi).map(|(a, b)| if a == b { format!("{a} damage") } else { format!("{a} to {b} damage") });
    p.text(left + 102., at.y - 27., 23., GOLD, 1., 1, -1, s.name());
    p.text(at.x + W * 0.5 - 14., at.y - 27., 15.5, GRAY, 1., 1, 1, harm.into_iter().chain([rest]).filter(|t| !t.is_empty()).collect::<Vec<_>>().join(", "));
    for (k, l) in even(s.text(), 44).iter().enumerate() { p.left(left + 102., at.y + 3. + 23. * k as f32, 18.5, BONE, l) }
    on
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
    let asks = |g: &mut Game| { g.refusal = None; g.command(Cmd::Pass); g.refusal.is_some() && matches!(g.run().unwrap().stage, Stage::Spoils { .. }) };
    assert!(asks(&mut g));
    g.command(Cmd::Take(0));
    g.command(Cmd::Sew(who));
    assert!(g.told.is_some() && g.waits().is_none(), "one more lies there");
    assert!(asks(&mut g), "the other part is another question");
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
/// Whoever clicks on and on in one place gets to the fire, or to something strange, and there it ends. What is for good has to be meant.
#[test]
fn clicking_on_and_on_changes_nobody() {
    let path = std::env::temp_dir().join(format!("nights-hasty-{}.json", std::process::id()));
    let mut art = Art::new();
    let look = |g: &mut Game, art: &mut Art, at: Vec2, hit: bool, t: f32| for i in 0..(t * 60.) as usize { frame(g, art, &Input { dt: 1. / 60., size: [1600., 900.], mouse: at.to_array(), left: hit && i < 4, left_hit: hit && i == 0, focused: true, ..default() }); };
    let spot = |g: &Game, c: Cmd| g.spots.iter().rfind(|s| s.1 == c).unwrap_or_else(|| panic!("no {c:?}")).0.center();
    let mut run = Run::new(3);
    run.go();
    (run.layer, run.taken) = (1, vec![0]);
    run.people[2].skills[3] = Some(Skill::Frost);
    let strange = |t: Thing, i: usize| { let mut r = run.clone(); r.stage = Stage::Path; let k = r.rooms[1].iter().position(|r| !matches!(r, Room::Beasts(_))).unwrap(); r.rooms[1][k] = Room::Strange(t); r.rooms[1].swap(k, i); r };
    let mut left = run.clone();
    left.stage = Stage::Spoils { parts: vec![Part(Body::Fox, Place::Head)], take: 1, away: vec![] };
    for apart in [0.3, 0.5, 0.8, 1.2] {
        for (from, on) in [(left.clone(), Cmd::Pass), (strange(Thing::Grave, 0), Cmd::Door(0)), (strange(Thing::Fruit, 1), Cmd::Door(1))] {
            // A second and more apart somebody may well mean it, and what comes of it is written there.
            if apart > 1. && on != Cmd::Pass { continue }
            let mut g = Game::open(path.clone());
            g.save.run = Some(from);
            g.command(Cmd::Resume);
            look(&mut g, &mut art, Vec2::splat(5.), false, 1.);
            let at = spot(&g, on);
            look(&mut g, &mut art, at, false, 0.2);
            for _ in 0..6 { look(&mut g, &mut art, at, true, apart) }
            let now = g.run().unwrap();
            assert!(matches!(now.stage, Stage::Camp | Stage::Strange(_)) && now.people.iter().zip(&run.people).all(|(a, b)| (a.skills, a.parts, a.fear) == (b.skills, b.parts, b.fear)), "{on:?}, {apart} s apart");
            // Whoever means it: a click, and another one somewhere else.
            let Some(&(id, [s, _])) = now.offers.last() else { continue };
            g.command(Cmd::Drop);
            g.menu = None;
            for _ in 0..2 {
                look(&mut g, &mut art, Vec2::splat(5.), false, 0.1);
                let at = spot(&g, Cmd::Learn(id, s));
                look(&mut g, &mut art, at, false, 0.1);
                assert!(g.run().unwrap().people[2].skills[3] == Some(Skill::Frost));
                look(&mut g, &mut art, at, true, 0.1);
            }
            assert!(g.menu.is_none() && g.run().unwrap().people.iter().any(|q| q.id == id && q.skills[3] == Some(s)));
        }
    }
    let _ = std::fs::remove_file(path);
}
/// A mark for life is told on the page after the fight that has made it, and only there.
#[test]
fn a_new_mark_is_told_once() {
    let path = std::env::temp_dir().join(format!("nights-mark-{}.json", std::process::id()));
    let (mut g, mut art) = (Game::open(path.clone()), Art::new());
    let mut run = Run::new(3);
    run.people[0].mark = Some(Quirk::Hums);
    run.go();
    let Stage::Fight(f) = &mut run.stage else { panic!("no fight") };
    f.over = Some(true);
    for u in &mut f.units { if u.man() { u.earned = 1 << Quirk::BigHands as u8 } else { u.up = false } }
    g.save.run = Some(run);
    g.command(Cmd::Resume);
    let mut told = |g: &mut Game| {
        for _ in 0..80 { frame(g, &mut art, &Input { dt: 0.05, size: [1600., 900.], mouse: [-9999.; 2], focused: true, ..default() }); }
        assert!(matches!(g.run().unwrap().stage, Stage::Spoils { .. }));
        [Quirk::Hums, Quirk::BigHands].map(|q| g.words.iter().any(|w| w.1 == q.name()))
    };
    assert_eq!(told(&mut g), [false, true]);
    // After a break too.
    g = Game::open(path.clone());
    g.command(Cmd::Resume);
    assert_eq!(told(&mut g), [false, true]);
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
/// What the doors say comes true: the ground behind them, what the cards say of the beasts, and who waits below.
#[test]
fn the_doors_dont_lie() {
    let (mut met, mut below) = (0, 0);
    for seed in 0..60 {
        let mut run = Run::new(seed);
        run.trip = 1 + seed as u32 % 4;
        run.go();
        let cards = |run: &Run| for u in run.fight().unwrap().units.iter().filter(|u| !u.man()) {
            let c = card::meets(run, &u.kind);
            assert_eq!((c.hp, c.max, c.lo, c.hi, c.steps, c.role), (u.hp, u.max, u.lo, u.hi, u.steps, u.role));
        };
        // Some got away, and a night by the fire.
        for b in run.herd.iter_mut().filter(|b| !b.elder).take(1 + seed as usize % 6) { (b.today, b.away) = (Today::Away, 1); run.gone.push(b.id) }
        let q = run.people[0];
        (run.stage, run.offers) = (Stage::Camp, vec![(q.id, [q.class.skills()[4]; 2])]);
        run.taken = vec![0, 0];
        assert!(run.learn(q.id, q.class.skills()[4]));
        run.wake();
        for door in 0..run.rooms[run.layer].len() {
            let (mut run, ids) = (run.clone(), |all: Vec<Beast>| { let mut all: Vec<u32> = all.iter().map(|b| b.id).collect(); all.sort(); all });
            let (ground, told, sure) = (behind(&run, door), ids(waiting(&run, Some(door))), ids(waiting(&run, None)));
            run.enter(door);
            assert!(ground.map(|b| b.tiles) == run.fight().map(|f| f.board.tiles.clone()) && run.fight().is_some());
            cards(&run);
            run.stage = Stage::Spoils { parts: vec![], take: 0, away: vec![] };
            run.pass();
            assert_eq!(run.layer, LAYERS - 1);
            let there = ids(run.pack(&run.rooms[run.layer][0]).into_iter().filter(|b| run.gone.contains(&b.id)).collect());
            assert_eq!(told, there, "{seed} {door}");
            assert!(sure.iter().all(|b| there.contains(b)));
            // Few enough of them, and you meet every one: here or there.
            let here = ids(run.pack(&run.rooms[CAMP + 1][door]));
            if run.gone.len() <= SURE { assert!(run.gone.iter().all(|b| here.contains(b) || there.contains(b)), "{seed} {door}") }
            run.enter(0);
            cards(&run);
            (met, below) = (met + run.gone.iter().filter(|b| here.contains(b)).count(), below + there.len());
        }
    }
    assert!(met > 20 && below > 60, "{met} {below}");
}
