//! The evening at home: who goes down, which ruin is mended, which part of the Market is worn. And the last page of a winter.
use crate::{dress::*, game::*, icon, kit::*, pages::*, paint::*, road::*, talk};
use nights_rules::*;

/// Where a house stands on the painting: from here to there, 0 to 1 from the left, and on the page the middle of its foot and how high its roof reaches.
fn plot(h: House) -> (f32, f32, Vec2, f32) {
    match h { House::Den => (0., 0.201, vec2(171., 556.), 330.), House::Market => (0.201, 0.385, vec2(462., 552.), 364.), House::Forge => (0.605, 0.817, vec2(1146., 552.), 294.), House::Tower => (0.817, 1., vec2(1440., 556.), 210.) }
}

pub fn home(p: &mut Canvas, g: &Game, run: &Run) {
    let Some(elder) = run.beast(run.elder).copied() else { return };
    p.backdrop("fields/home", 0., WHITE);
    for &h in &run.houses {
        let a = g.risen.filter(|r| r.0 == h).map_or(1., |r| span(g.now - r.1, 0.1, 0.9));
        p.pane("fields/home-whole", plot(h).0, plot(h).1, a);
    }
    let flick = 1. + 0.04 * (g.now * 8.3).sin() + 0.03 * (g.now * 13.1).sin();
    p.hour = Some(Light { room: vec3(0.95, 0.96, 1.05), sky: -999., grade: 0.15, lamps: vec![(vec2(800., 470.), 520. * flick, 0.45, 0xffb45a)], ..default() });
    let held = g.held.and_then(|i| run.shelf.get(i)).copied();
    let (mut look, mut over) = (None, None);
    // ---- who leads the wood, at the foot of the stairs
    if stand(p, g, &Kind::Beast(elder), vec2(848., 516.), 0.72, -1., |f| f.light = vec3(0.5, 0.78, 0.8)) { look = Some(Kind::Beast(elder)) }
    let line = match held {
        Some(_) => "Now click who will wear it.".into(),
        _ if run.mend > 0 => "The Elder has fallen. Choose a ruin to mend.".into(),
        _ => run.say(),
    };
    heading(p, &format!("Night {} of {}", run.night(), TRIPS * NIGHTS), &line);
    // Between the antlers, over the lamps.
    p.pic("gen/glow", 804., 262., 420., 190., INK, 0.75);
    for (k, l) in even(&below(run), 26).iter().enumerate() { p.murmur(804., 226. + 22. * k as f32, 18., BONE, 1., l) }
    good_at(p, &elder, vec2(804., 290.));
    // ---- the houses
    for &h in HOUSES {
        let ((_, _, at, roof), stands) = (plot(h), run.stands(h));
        let (mid, high) = ((at.y + roof) * 0.5, at.y - roof);
        let on = p.inside(at.x, mid, 280., high) && g.menu.is_none();
        let may = run.mend > 0 && !stands;
        if on { over = Some(h) }
        if may {
            p.hit(at.x, mid, 280., high, Cmd::Mend(h));
            p.glow(at.x, mid + 40., 420., GOLD, if on { 0.5 } else { 0.22 + 0.1 * (g.now * 3.).sin() });
        }
        let top = roof - if may { 62. } else { 16. };
        p.pic("gen/glow", at.x, top + if may { 22. } else { 0. }, 330., if may { 170. } else { 90. }, INK, 0.95);
        let (c, name) = match stands { true => (GOLD, h.name().to_string()), false if run.fell == Some(h) => (CORAL, format!("The {} fell in", h.name())), false if may => (BONE, format!("Mend the {}", h.name())), false => (0xb9c4cc, format!("The {}, a ruin", h.name())) };
        p.murmur(at.x, top, 20., c, 1., name);
        if may { for (k, l) in even(h.text(), 30).iter().enumerate() { p.murmur(at.x, top + 24. + 20. * k as f32, 16., MILK, 1., l) } }
        else if on { p.tip = Some((if stands { format!("{} looks after it", h.who()) } else { "A ruin".into() }, format!("{}.{}", h.text(), if stands { "" } else { "\nEvery fallen Elder mends one ruin." }))) }
    }
    // ---- what lies on the Market's table
    let table = plot(House::Market).2;
    for (i, &w) in run.shelf.iter().enumerate() {
        let (at, mine) = (vec2(table.x + 78. * (i as f32 - (run.shelf.len() - 1) as f32 * 0.5), table.y - 78.), g.held == Some(i));
        let on = p.hit(at.x, at.y, 76., 80., Cmd::Take(i));
        p.glow(at.x, at.y, 116., GOLD, if mine { 0.9 } else if on { 0.6 } else { 0.25 });
        p.glyph(Icon::Dot, at.x, at.y, 72., 72., INK, 0.75);
        part_pic(p, w, at.x, at.y - if on { 4. } else { 0. }, 62.);
        if on { p.tip = Some((w.name().into(), format!("{}.\nOne of the three is yours tonight.", w.text()))) }
    }
    // ---- those who live here
    p.foot(792., 250., 0.9);
    let n = run.people.len();
    let step = (1500. / n as f32).min(300.);
    let mid = |i: usize| 800. + (i as f32 - (n - 1) as f32 * 0.5) * step;
    for (i, q) in run.people.iter().enumerate() {
        let (x, goes) = (mid(i), run.party.contains(&q.id));
        let same = held.is_some_and(|w| q.has(w));
        let cmd = if held.is_some() { if same { Cmd::No("They wear that already.") } else { Cmd::Sew(q.id) } } else if goes || run.party.len() < PARTY { Cmd::Choose(q.id) } else { Cmd::No("Three go down. Click one of them and they stay.") };
        let on = p.hit(x, 694., step - 14., 262., cmd);
        let shown = held.filter(|_| on && !same).map_or(*q, |w| with(q, w));
        let grew = g.told.as_ref().filter(|t| t.who == q.id).map_or(9., |t| t.t);
        // Whoever goes stands in front.
        stand(p, g, &Kind::Person(shown), vec2(x, if goes { 726. } else { 684. }), if goes { 1.12 } else { 0.92 }, if x > 801. { -1. } else { 1. }, |f| {
            if !goes && held.is_none() { f.light = Vec3::splat(if on { 1. } else { 0.78 }) }
            if on { f.glow = (GOLD, 1.) } else if held.is_some() && !same { f.glow = (TEAL, 0.7) } else if goes { f.glow = (GOLD, 0.5) }
            bloom(f, grew);
        });
        if on && held.is_none() { look = Some(Kind::Person(*q)) }
        for (k, w) in q.worn().enumerate() { worn(p, w, vec2(x - step * 0.5 + 26., 700. - 38. * k as f32), 34.) }
        p.whisper(x, 750., 26., if goes { GOLD } else { BONE }, 1., q.name());
        let (c, state) = if q.wound.is_some() { (CORAL, "hurt: 4 HP less, well after a rest".to_string()) } else if q.trips == 0 { (TEAL, format!("{}, new here", q.class.name())) } else { (MILK, format!("{}, came back {}", q.class.name(), times(q.trips))) };
        p.murmur(x, 774., 16., c, 1., state);
        let all: Vec<Skill> = q.skills.iter().flatten().copied().collect();
        for (k, s) in all.iter().enumerate() { sign(p, &icon::skill(*s), x + 44. * (k as f32 - (all.len() - 1) as f32 * 0.5), 804., 36., s.name(), s.text()) }
        if goes { p.glyph(Icon::Check, x + 46. + q.name().len() as f32 * 6., 750., 22., 22., GOLD, 1.) }
    }
    // ---- who stayed below
    if !run.graves.is_empty() {
        let names: Vec<String> = run.graves.iter().rev().take(5).map(|b| b.who.name().to_string()).collect();
        p.left(34., 850., 16., GRAY, "Stayed below");
        p.left(34., 874., 19., 0xa8cfd6, names.join(", "));
        if p.inside(190., 862., 340., 56.) { p.tip = Some(("Stayed below".into(), run.graves.iter().rev().take(5).map(|b| format!("{}, expedition {}. {}", b.who.name(), b.trip, b.lines[0])).collect::<Vec<_>>().join("\n"))) }
    }
    // Whoever is new says something, one after the other. Otherwise two of those who have been here longer.
    let new: Vec<(u32, String)> = run.people.iter().filter(|q| q.trips == 0).map(|q| (q.id, talk::first(run, q))).collect();
    let said = if new.is_empty() || new.len() < n && run.graves.last().is_some_and(|b| b.trip + 1 == run.trip) { talk::evening(run, run.people.iter().collect()) } else { new };
    for (i, (id, line)) in said.iter().enumerate() {
        let (Some(k), t) = (run.people.iter().position(|q| q.id == *id), g.t - 1. - 4.2 * i as f32) else { continue };
        says(p, line, vec2(mid(k), 520.), if mid(k) > 800. { -1. } else { 1. }, span(t, 0., 0.3) * (1. - span(t, 3.9, 0.3)));
    }
    match PARTY - run.party.len().min(PARTY) {
        0 => p.button(800., 858., 300., 62., "Go down", Cmd::Next, true),
        k => p.button(800., 858., 300., 62., ["", "Choose one more", "Choose two more", "Choose three"][k], Cmd::No("Click those who should go down."), false),
    };
    // ---- what one sees from the Tower
    if over == Some(House::Tower) && !run.view().is_empty() { from_above(p, run, &mut look) }
    about(p, run, look);
}
/// The first room and both doors behind it: who stands there, and on what ground.
fn from_above(p: &mut Canvas, run: &Run, look: &mut Option<Kind>) {
    p.tip = None;
    p.slab(620., 330., 1180., 400.);
    let all: Vec<&Door> = run.view().iter().take(2).flatten().collect();
    for (i, d) in all.iter().enumerate() {
        let x = 620. + 390. * (i as f32 - 1.);
        p.whisper(x, 158., 24., GOLD, 1., ["The first room", "Then on the left", "Or on the right"][i.min(2)]);
        match (&d.room, &d.board) {
            (Room::Beasts(_), Some(b)) => {
                faces(p, &run.pack(&d.room), vec2(x, 214.), 60., look);
                map(p, b, vec2(x, 380.), 350.);
            }
            (Room::Strange(t), _) => { thing(p, *t, vec2(x, 400.), 190., 1.); p.murmur(x, 440., 19., MILK, 1., t.name()) }
            _ => { prop(p, "chest-shut", vec2(x, 400.), 150., 1.); p.murmur(x, 440., 19., MILK, 1., "A chest") }
        }
    }
}

// ---- the last page
pub fn spring(p: &mut Canvas, g: &Game, run: &Run, won: bool) {
    p.backdrop(if won { "fields/end-dawn" } else { "fields/end-dark" }, 0., WHITE);
    let light = Light { room: if won { vec3(1., 0.95, 0.95) } else { vec3(0.72, 0.84, 1.1) }, sky: -999., grade: 0.2, lamps: vec![(vec2(1190., 170.), 900., if won { 0.5 } else { 0.1 }, 0xffb45a)], ..default() };
    p.light(&light);
    p.hour = Some(light);
    let killed = run.fallen.len();
    heading(p, if won { "The snow melts" } else { "The antlers go under" }, &format!("Forty nights. {} fallen, {} beasts still live down there.", if killed == 1 { "One Elder has".into() } else { format!("{killed} Elders have") }, run.herd.len()));
    p.foot(780., 330., 0.96);
    let (n, mut look) = (run.people.len(), None);
    for (i, q) in run.people.iter().enumerate() {
        let x = 800. + (i as f32 - (n - 1) as f32 * 0.5) * (1400. / n as f32).min(290.);
        if stand(p, g, &Kind::Person(*q), vec2(x, 560.), 1.2, if x > 801. { -1. } else { 1. }, |f| f.fade = span(g.t, 0.3 + 0.2 * i as f32, 0.4)) { look = Some(Kind::Person(*q)) }
        p.whisper(x, 596., 28., BONE, 1., q.name());
        p.murmur(x, 624., 17., MILK, 1., if q.trips == 0 { "never went down".into() } else { format!("came back {}, killed {}", times(q.trips), q.kills) });
    }
    let names = |all: Vec<String>, none: &str| if all.is_empty() { none.to_string() } else { list(&all) };
    p.murmur(800., 668., 20., 0xa8cfd6, 1., format!("Stayed below: {}", names(run.graves.iter().map(|b| b.who.name().into()).collect(), "nobody")));
    p.murmur(800., 696., 20., GOLD, 1., format!("Still standing: {}", names(run.houses.iter().map(|h| format!("the {}", h.name())).collect(), "no house")));
    // Every trick of this winter, and whoever did it first.
    let left = 800. - (run.ruses.len() as f32 - 1.) * 31.;
    for (i, &(r, n, who)) in run.ruses.iter().enumerate() {
        sign(p, &icon::ruse(r), left + 62. * i as f32, 752., 48., r.name(), &format!("In {n} {}. {} did it first", if n == 1 { "fight" } else { "fights" }, run.person(who).map_or("Somebody", |q| q.name())));
    }
    p.button(800., 846., 320., 66., "Another winter", Cmd::New, true);
    about(p, run, look);
}

/// A wood of this number, with one of each class at the stairs.
#[cfg(test)]
pub fn ready(seed: u64) -> Run {
    let mut run = Run::new(seed);
    for &c in CLASSES { let id = run.people.iter().find(|p| p.class == c).unwrap().id; assert!(run.choose(id)) }
    run
}
/// A whole evening by clicks: a ruin is mended, a part of the Market is worn, three go to the stairs, and only then the way down is open.
#[test]
fn an_evening_goes_by_clicks() {
    let path = std::env::temp_dir().join(format!("nights-home-{}.json", std::process::id()));
    let (mut g, mut art) = (Game::open(path.clone()), Art::new());
    let mut run = Run::new(3);
    run.mend = 1;
    g.save.run = Some(run);
    g.save.learnt |= TAUGHT;
    g.command(Cmd::Resume);
    let mut look = |g: &mut Game, at: Vec2, hit: bool| frame(g, &mut art, &Input { dt: 0.1, size: [1600., 900.], mouse: at.to_array(), left: hit, left_hit: hit, focused: true, ..default() });
    let mut click = |g: &mut Game, c: Cmd| {
        for _ in 0..12 { look(g, Vec2::splat(5.), false); }
        let at = g.spots.iter().rfind(|s| s.1 == c).unwrap_or_else(|| panic!("no {c:?} in {:?}", g.spots)).0.center();
        for hit in [false, true, false] { look(g, at, hit); }
    };
    let home = |g: &Game| matches!(g.run().unwrap().stage, Stage::Home);
    click(&mut g, Cmd::Mend(House::Market));
    let run = g.run().unwrap().clone();
    assert!(run.stands(House::Market) && run.mend == 0 && run.shelf.len() == SHELF, "{:?}", g.refusal);
    assert!(!g.spots.iter().any(|s| s.1 == Cmd::Next), "nobody has been chosen");
    let who: Vec<u32> = run.people.iter().map(|p| p.id).collect();
    for id in &who[..3] { click(&mut g, Cmd::Choose(*id)) }
    // Three stand there: nobody else fits, but one of them can stay.
    assert!(g.run().unwrap().ready() && !g.spots.iter().any(|s| s.1 == Cmd::Choose(who[3])));
    click(&mut g, Cmd::Choose(who[0]));
    click(&mut g, Cmd::Choose(who[3]));
    // The table is asked about once.
    click(&mut g, Cmd::Next);
    assert!(home(&g) && g.refusal.is_some());
    click(&mut g, Cmd::Take(1));
    click(&mut g, Cmd::Sew(who[3]));
    assert!(g.held.is_none() && g.run().unwrap().shelf.is_empty() && g.run().unwrap().people[3].has(run.shelf[1]));
    click(&mut g, Cmd::Next);
    assert!(!home(&g) && g.run().unwrap().party == [who[1], who[2], who[3]]);
    let _ = std::fs::remove_file(path);
}
