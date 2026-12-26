//! What lies round the board: who acts when above it, whoever acts now below it with everything they can do, and the words at the beginning and the end.
use super::*;

/// The middle of the bar at the bottom.
const Y: f32 = 842.;

/// The height of your people's faces, over the bar.
pub(super) const SEAT: f32 = 726.;
/// Your people, and where each has a face to click on.
pub(super) fn seats(f: &Fight, s: &Show) -> Vec<(u32, f32)> {
    let all = s.units.iter().filter(|a| a.man() && a.stands() && f.find(a.id).is_some_and(|u| u.up));
    let mut all: Vec<u32> = all.map(|a| a.id).collect();
    all.sort();
    all.into_iter().enumerate().map(|(i, id)| (id, 66. + 104. * i as f32)).collect()
}
/// Where the skills lie.
fn place_of(i: usize) -> f32 {
    694. + 94. * i as f32
}
pub(super) fn pointed(p: &Canvas, i: usize) -> bool {
    p.inside(place_of(i), Y, 88., 88.)
}

pub(super) fn hud(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, play: bool, look: Option<u32>) {
    p.small(1552., 42., Icon::Menu, Cmd::Open(Menu::Pause), "Menu");
    // The board ends in the dark, and there your things lie.
    p.stamp("gen/fade", None, 800., 806., 5000., 40., std::f32::consts::PI, 0x070f14, 0.82);
    p.rect(800., 1076., 5000., 500., 0x070f14, 0.82);
    faces(p, g, f, s, play, look);
    if f.next() == Next::Place {
        p.title_left(130., 830., 30., BONE, "Before it begins");
        p.left(130., 864., 19., MILK, "They stand as you see them.");
        p.button(1440., Y, 230., 66., "Begin", Cmd::Begin, true);
        return;
    }
    let Some(a) = s.turn.filter(|_| !play).or(f.who_acts()).and_then(|id| s.actor(id)) else { return };
    who(p, a);
    let Some(u) = f.find(a.id) else { return };
    match f.next() {
        Next::You(id) if id == u.id => things(p, g, f, u, play, s.night > 0.4),
        Next::Other(id) if id == u.id && let Some(q) = u.person() => {
            p.title_left(640., 830., 30., CORAL, format!("{} takes over", q.nature.name()));
            p.left(640., 864., 19., MILK, q.nature.broken());
        }
        _ => {}
    }
}
/// Your three: whoever can still act can be clicked, whoever is done is grey.
fn faces(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, play: bool, look: Option<u32>) {
    let hands = f.hands();
    for (id, x) in seats(f, s) {
        let Some(a) = s.actor(id) else { continue };
        let (mine, can) = (f.who_acts() == Some(id), hands.contains(&id) || f.round == 0);
        let rim = if mine && play { GOLD } else if look == Some(id) { BONE } else { 0x57b5ab };
        p.rect(x, SEAT, 86., 87., 0x04090d, 0.9);
        p.rect(x, SEAT, 82., 82., if can { rim } else { 0x3a4a4c }, 1.);
        bust(p, &a.kind, x, SEAT, 76., 1.);
        if !can { p.rect(x, SEAT, 76., 76., INK, 0.55) }
        // What your click changes is here at once.
        let then = g.plan.as_ref().filter(|_| play).and_then(|q| q.then.find(id));
        let (edge, broken) = then.map_or((a.hp <= 0, is_broken(a)), |u| (u.edge() || !u.up, u.broken));
        if edge || broken { p.pic(if edge { "ui/heart-broken" } else { "icons/fear" }, x + 28., SEAT + 28., 30., 30., WHITE, 1.) }
        if play && can && !mine { p.hit(x, SEAT, 88., 88., Cmd::Pick(id)); }
    }
}
/// As far as the picture has got.
fn is_broken(a: &Actor) -> bool {
    a.marks.iter().any(|m| m == "icons/fear")
}
/// Whoever acts: the face, HP, fear, and everything they are, in small pictures that explain themselves.
fn who(p: &mut Canvas, a: &Actor) {
    p.rect(66., Y, 101., 101., if a.man() { 0x57b5ab } else { 0xc0432e }, 1.);
    bust(p, &a.kind, 66., Y, 94., if a.man() { 1. } else { -1. });
    let name = card::called(&a.kind, a.role);
    p.title_left(130., 814., if name.len() > 18 { 22. } else { 30. }, if a.man() { BONE } else { 0xffb0a0 }, &name);
    let edge = a.man() && a.hp <= 0;
    p.pic(if edge { "ui/heart-broken" } else { "ui/heart" }, 142., 846., 24., 24., WHITE, 1.);
    p.bar(254., 846., 190., 14., a.hp.max(0) as f32 / a.max_hp as f32, a.lag.max(0.) / a.max_hp as f32, if a.man() { 0x3fb3a6 } else { 0xd8483c });
    p.loud(254., 845., 19., BONE, 1., if edge { "On the Edge".to_string() } else { format!("{} of {}", a.hp.max(0), a.max_hp) });
    if edge && p.inside(230., 846., 240., 26.) { p.tip = Some(("On the Edge".into(), "From here one hit in four brings them down.".into())) }
    let mut icons: Vec<(String, String, String)> = vec![];
    match &a.kind {
        Kind::Person(q) => {
            p.pic("icons/fear", 142., 876., 24., 24., WHITE, 1.);
            for i in 0..TERROR {
                let x = 168. + 18.6 * i as f32;
                p.glyph(Icon::Dot, x, 876., 15., 15., 0x04090d, 1.);
                p.glyph(Icon::Dot, x, 876., 12., 12., if i < a.fear { 0xb48cff } else { 0x333a44 }, 1.);
            }
            if p.inside(240., 876., 230., 26.) { p.tip = Some((format!("{} of {TERROR} fear", a.fear), if is_broken(a) { "Broken already. At ten again they fall to the Edge." } else { "At ten they break, or they rise above it." }.into())) }
            icons.push((icon::nature(q.nature), q.nature.name().into(), format!("{}.\nBroken: {}.", q.nature.text(), card::low(q.nature.broken()))));
            icons.extend(q.mark.into_iter().chain([q.flaw]).map(|k| (icon::quirk(k), k.name().into(), format!("{}.", k.text()))));
        }
        Kind::Beast(b) => icons.extend(card::words(b).into_iter().map(|(i, n, t)| (i, n.into(), format!("{t}.")))),
    }
    for (i, (pic, name, text)) in icons.into_iter().enumerate() {
        let x = 384. + 42. * i as f32;
        let y = if a.man() { 824. } else { Y };
        p.pic(&pic, x, y, 36., 36., WHITE, 1.);
        if p.inside(x, y, 40., 40.) { p.tip = Some((name, text)) }
    }
    let Some(q) = a.person() else { return };
    for (i, w) in q.worn().enumerate() {
        let x = 384. + 42. * i as f32;
        part_pic(p, w, x, 869., 44.);
        if p.inside(x, 869., 42., 42.) { p.tip = Some((w.name().into(), format!("{}.", w.text()))) }
    }
}
/// Your skills, and the ways to end a turn without one.
fn things(p: &mut Canvas, g: &Game, f: &Fight, u: &Figure, play: bool, dark: bool) {
    let q = u.person().unwrap();
    let from = g.stand.unwrap_or(u.at);
    if f.again {
        p.title_left(652., 830., 30., GOLD, "Once more");
        p.left(652., 864., 19., MILK, "The paws may walk again. Click a hex.");
    }
    for (i, k) in q.skills.iter().enumerate().filter_map(|(i, k)| Some((i, (*k)?))).filter(|_| !f.again) {
        let (x, rest, on) = (place_of(i), u.rest[i], g.slot == i);
        let over = pointed(p, i);
        let y = Y - if on { 8. } else if over { 3. } else { 0. };
        let ready = rest == 0;
        if on || over { p.glow(x, y, 180., GOLD, if on { 0.7 } else { 0.3 }) }
        p.pic(&icon::skill(k), x, y, 74., 74., if ready { WHITE } else { 0x4a545c }, 1.);
        p.pic("ui/slot", x, y, 92., 92., if on { WHITE } else if ready { 0xd8ccb4 } else { 0x7f7a70 }, 1.);
        if !ready { p.loud(x, y, 42., MILK, 1., rest) }
        if on { p.cap(x, 889., 17., GOLD, k.name()) }
        // What needs nobody to aim at happens at the second click on its picture.
        let cmd = if !ready { Cmd::No("Not ready yet.") } else if on && k.aim() == Aim::Me { Cmd::Order(Act::Do(from, Some((i, from)))) } else { Cmd::Aim(i) };
        if play && p.hit(x, Y, 88., 88., cmd) || !play && over && !dark { p.tip = Some((k.name().into(), tells(u, k, rest) + if k.aim() == Aim::Me && ready { "\nChoose it, then click it again." } else { "" })) }
    }
    if !play { return }
    if f.hands().len() > 1 && p.button(1296., Y, 150., 60., "Done", Cmd::Done, false) { p.tip = Some(("Done".into(), "Everybody who hasn't acted stays, and the beasts have their turn.".into())) }
    let walks = g.stand.is_some_and(|h| h != u.at);
    if p.button(1480., Y, 188., 60., if walks { "Only walk" } else { "Stay" }, Cmd::Order(Act::Do(from, None)), false) { p.tip = Some(if walks { ("Only walk".into(), "Go there and end the turn.".into()) } else { ("Stay".into(), "Do nothing and end the turn.".into()) }) }
}
/// A skill in one line of numbers and one of words. The kind of damage is what the wood learns from.
pub fn tells(u: &Figure, k: Skill, rest: i32) -> String {
    let (least, most) = k.reach();
    let mut v = String::new();
    let way = ["arrow", "blow", "push", "fire", "poison", "its own kind"][k.way() as usize];
    if let Some((a, b)) = k.harm(u.lo, u.hi) { v += &if a == b { format!("{a} damage, {way}. ") } else { format!("{a} to {b} damage, {way}. ") } }
    if most > 1 { v += &if least > 1 { format!("{least} to {most} hexes far. ") } else { format!("Up to {most} hexes far. ") } }
    v += &format!("\n{}.", k.text());
    v += &match (rest, k.rest()) {
        (0, 0) => String::new(),
        (0, 1) => "\nThis skill then rests a turn.".into(),
        (0, n) => format!("\nThis skill then rests {n} turns."),
        (1, _) => "\nReady in 1 turn.".into(),
        (n, _) => format!("\nReady in {n} turns."),
    };
    v.trim().into()
}

/// Seconds the names of the beasts stay up.
pub const TITLE: f32 = 2.6;
/// Who waits in this room, as it opens.
pub(super) fn opening(p: &mut Canvas, f: &Fight, s: &Show, t: f32) {
    if f.round > 1 || s.round > 1 { return }
    let a = span(t, 0.25, 0.35) * (1. - span(t, TITLE - 0.4, 0.4));
    if a <= 0. { return }
    let (big, line) = greeting(s);
    band(p, 176., 130., 0.9 * a);
    p.whisper(800., 156., 58., BONE, a, big);
    p.whisper(800., 214., 27., 0xffdf9a, a, line);
}
/// The one to remember, and what is new about it.
fn greeting(s: &Show) -> (String, String) {
    // As the picture stands: the rules may be a turn ahead.
    let all: Vec<(&Actor, &Beast)> = s.units.iter().filter_map(|u| Some((u, u.beast()?))).collect();
    let Some(&(u, b)) = all.iter().max_by_key(|(u, b)| (u.role != Role::Plain, b.killed.is_some(), b.away, b.wild.is_some(), b.age)) else { return default() };
    let grown = b.gift.and_then(|g| WAYS.iter().find(|w| w.answer() == g)).map(|w| format!("It has grown an answer to {}.", w.name().to_lowercase()));
    let more = match all.len() - 1 { 0 => "It is alone.".into(), 1 => "One more stands with it.".into(), n => format!("{} more stand with it.", ["No", "One", "Two", "Three", "Four", "Five"][n.min(5)]) };
    match u.role {
        Role::Plain if b.named() => (format!("{} is back", b.name()), grown.unwrap_or(if let Some(n) = b.killed { format!("It killed {}.", PEOPLE[n as usize % PEOPLE.len()]) } else { "It remembers you.".into() })),
        Role::Plain => (b.kind(), more),
        Role::Boss => (format!("{}, the Elder", b.name()), grown.unwrap_or_else(|| "It won't run. It acts twice.".into())),
    }
}
/// How it ended, in one breath.
pub(super) fn verdict(p: &mut Canvas, f: &Fight, won: bool, t: f32) {
    let a = span(t, 0.15, 0.3);
    let elder = f.units.iter().any(|u| u.role == Role::Boss && !u.up && !u.away);
    let all = f.units.iter().filter(|u| !u.man());
    let (dead, away) = (all.clone().filter(|u| !u.up && !u.away).count(), all.filter(|u| u.away).count());
    let count = |n: usize| ["None", "One", "Two", "Three", "Four", "Five", "Six"][n.min(6)];
    let line = match (won, dead, away) {
        (false, ..) => "It gets very quiet.".into(),
        (_, _, 0) => "Nobody got away.".into(),
        (_, 0, _) => "They all got away. They will remember.".into(),
        (_, _, 1) => format!("{} dead. One got away, and will remember.", count(dead)),
        _ => format!("{} dead. {} got away, and will remember.", count(dead), count(away)),
    };
    band(p, 180., 140., 0.9 * a);
    p.whisper(800., 156., 62., if won { GOLD } else { CORAL }, a, if !won { "Nobody stands" } else if elder { "The Elder is dead" } else { "It is quiet" });
    p.whisper(800., 218., 27., BONE, a, line);
}
