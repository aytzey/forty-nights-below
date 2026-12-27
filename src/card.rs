//! Everything there is to know about somebody, on one card. The same on the board and on every page.
use crate::{battle::{Omen, from_kin, lesson, wish}, dress::*, icon, paint::*};
use nights_rules::*;

/// Whatever is small and has a name: its picture, its name, what it does.
pub type Word = (String, &'static str, String);

/// What everybody calls them. An Elder has a name from the beginning.
pub fn called(k: &Kind, role: Role) -> String {
    match k {
        Kind::Person(q) => q.name().into(),
        Kind::Beast(b) if b.named() || b.elder || role != Role::Plain => b.name(),
        Kind::Beast(b) => b.kind(),
    }
}
/// What you and it have been through. Nothing for a stranger.
pub fn story(b: &Beast) -> String {
    let away = match b.away { 0 => String::new(), 1 => "Got away once.".into(), 2 => "Got away twice.".into(), n => format!("Got away {n} times.") };
    let killed = b.killed.map_or(String::new(), |n| format!("Killed {}.", PEOPLE[n as usize % PEOPLE.len()]));
    [away, killed].join(" ").trim().into()
}
/// What a beast has grown: the wild thing, what it learnt, what it is born with, its trick.
pub fn words(b: &Beast) -> Vec<Word> {
    let mut all: Vec<Word> = b.wild.map(|w| (icon::wild(w), w.name(), w.text().into())).into_iter().collect();
    all.extend([b.gift, Some(b.body.gift()).filter(|&g| b.gift != Some(g))].into_iter().flatten().map(|g| (icon::gift(g), g.name(), g.text().into())));
    let t = b.body.trick();
    if b.stage() > 0 { all.push((icon::trick(t), t.name(), t.text().into())) }
    all
}
/// The words that mean something of their own here, for a text that uses one and doesn't say what it means.
pub fn gloss(text: &str) -> Vec<String> {
    let has = |v: &str| text.contains(v);
    let mut all = vec![];
    if (has("critical") || has("Critical")) && !has("three times") { all.push("Critical: three times the damage to a beast, twice to one of yours.".into()) }
    if has("Edge") && !has("0 HP") && !has(" 0 of") { all.push(format!("The Edge: 0 HP. They still act, but every hit brings them down {}.", often(DEATH))) }
    all
}
/// The same words at the beginning of a sentence.
pub fn big(v: &str) -> String {
    v.get(..1).map_or(String::new(), str::to_uppercase) + v.get(1..).unwrap_or("")
}
/// The same words in the middle of a sentence.
pub fn low(v: &str) -> String {
    v[..1].to_lowercase() + &v[1..]
}
/// What is wrong with somebody just now, and what they have set up.
pub fn state(f: &Fight, u: &Figure) -> Vec<Word> {
    states(f, u).into_iter().map(|s| s.1).collect()
}
/// The same with the place of each in the list of all twelve.
pub fn states(f: &Fight, u: &Figure) -> Vec<(u8, Word)> {
    let is = |n: &str| icon::is(n);
    let turns = |n: i32| if n == 1 { "for 1 more turn".into() } else { format!("for {n} more turns") };
    let name = |id: Option<u32>| id.and_then(|id| f.find(id)).map_or(String::new(), |o| called(&o.kind, o.role));
    let man = u.man();
    let nature = u.person().map_or(String::new(), |q| format!("One turn in 3: {}", low(q.nature.broken())));
    let all: [(bool, Word); 12] = [
        (u.broken, ("icons/fear".into(), "Broken", nature)),
        (u.asleep, (is("asleep"), "Asleep", if man { "Loses the turn. A hit wakes" } else { "Loses its turn. The next hit does three times as much and wakes it" }.into())),
        (u.wet, ("icons/undertow".into(), "In the water", if man { "Loses the next turn" } else { "Can't act until it has climbed out. Every hit does three times as much" }.into())),
        (u.weak, (is("weak"), "Weak", "Bites for half next turn".into())),
        (u.pinned, (is("pinned"), "Pinned", if man { "Can't walk next turn" } else { "Can't walk. Every hit does three times as much" }.into())),
        (u.poison > 0, (is("poisoned"), "Poisoned", format!("Loses {} when the next turn begins, then 1 less each turn", u.poison))),
        (u.burning, (is("burning"), "Burning", format!("Loses {} when a turn begins, until it goes out", u.bruise()))),
        (u.hexed > 0, (is("hexed"), "Hexed", format!("Every hit on it does 2 more, {}", turns(u.hexed)))),
        (u.watch, (icon::skill(Skill::Watch), "Watching", "Shoots the first beast to come near. Critical, and stops it".into())),
        (u.brace, (icon::skill(Skill::Brace), "Braced", "Takes half of every hit, then hits 3 harder".into())),
        (u.roar.is_some(), (icon::skill(Skill::Roar), "Angry", format!("Goes for {} and nobody else", name(u.roar)))),
        (u.risen && !u.broken, (icon::nature(Nature::Brave), "Risen", "2 more damage, no fear".into())),
    ];
    all.into_iter().zip(0..).filter(|x| x.0.0).map(|(x, i)| (i, x.1)).collect()
}

/// What stands at the front of a line.
enum Mark {
    Pic(String),
    Part(Part),
    /// Two heads: its own kind.
    Kin,
}
struct Row {
    mark: Mark,
    name: String,
    text: Vec<String>,
}
const WIDE: f32 = 340.;
/// How high a card is at most, if it can be helped: above the skills.
const LOW: f32 = 660.;
/// Somebody as they stand in a fight, and what the beasts there are up to. `x` is the middle of the card, 340 wide, from y 120 down.
pub fn card(p: &mut Canvas, f: &Fight, u: &Figure, signs: &[Omen], x: f32) {
    full(p, Some((f, signs)), u, x)
}
/// Somebody outside of a fight, once the mouse has moved: a page doesn't open under a card.
pub fn before(p: &mut Canvas, run: &Run, k: &Kind, x: f32) {
    if !p.still { full(p, None, &meets(run, k), x) }
}
/// As they would stand in the next fight of this expedition.
pub fn meets(run: &Run, k: &Kind) -> Figure {
    match k {
        Kind::Person(q) => Figure::of_person(q, Hex(0, 0)),
        Kind::Beast(b) => {
            let mut u = Figure::of_beast(b, if b.id == run.elder { Role::Boss } else { Role::Plain }, Hex(0, 0));
            (u.max, u.hp) = (u.max + run.extra(), u.hp + run.extra());
            u
        }
    }
}
fn full(p: &mut Canvas, f: Option<(&Fight, &[Omen])>, u: &Figure, x: f32) {
    let k = &u.kind;
    let mut rows: Vec<Row> = vec![];
    let mut add = |mark: Mark, name: &str, text: &str| rows.push(Row { mark, name: name.into(), text: text.lines().flat_map(|l| even(l, 35)).collect() });
    let mut say = |w: Word| add(Mark::Pic(w.0), w.1, &w.2);
    let now = f.map_or(vec![], |f| state(f.0, u));
    let states = now.len();
    now.into_iter().for_each(&mut say);
    let under = match k {
        Kind::Beast(b) => {
            // Asleep or in the water: that stands over it already.
            let next = f.filter(|(f, _)| f.find(u.id).is_some_and(|u| !u.asleep && !u.wet)).map_or(String::new(), |(f, signs)| wish(f, signs, u.id));
            let (pic, wants) = if u.runs.is_some() { ("icons/runs", "On its way out") } else if b.wild == Some(Wild::Moonmad) { ("icons/focus", "Wants whoever is nearest") } else { ("icons/focus", b.body.wants()) };
            add(Mark::Pic(pic.into()), wants, &next);
            if let Some(why) = f.and_then(|(f, signs)| from_kin(f, signs, u.id)) { add(Mark::Kin, "In the way", &why) }
            if u.role == Role::Boss { add(Mark::Pic("icons/elder".into()), "Acts twice", "It never runs, and nothing moves it") }
            words(b).into_iter().for_each(|(i, n, t)| add(Mark::Pic(i), n, &t));
            // What the wood gets out of it, if it can still run.
            let back = lesson(u);
            match half(u).filter(|_| f.is_some()) {
                Some("Changes") => add(Mark::Pic("icons/runs".into()), "At half its HP", "Changes"),
                Some(what) => add(Mark::Pic("icons/runs".into()), "At half its HP", &back.map_or(what.into(), |b| format!("{what}.\n{b}"))),
                None => if let Some(b) = back.filter(|_| u.runs.is_some()) { add(Mark::Pic("icons/lore".into()), "If it gets away", b) }
            }
            let age = ["Young", "Grown", "Old"][b.stage()];
            let what = if b.named() || b.elder { b.kind() } else { age.into() };
            match (u.role, story(b)) {
                (Role::Plain, s) if s.is_empty() => what,
                (Role::Plain, s) => format!("{what}\n{s}"),
                (_, s) => format!("The Elder. {}\n{s}", b.kind()),
            }
        }
        Kind::Person(q) => {
            // Broken already says what the nature does then.
            let more = if u.broken { String::new() } else { format!("\nBroken: {}", low(q.nature.broken())) };
            add(Mark::Pic(icon::nature(q.nature)), q.nature.name(), &format!("{}{more}", q.nature.text()));
            for k in q.mark.into_iter().chain([q.flaw]) { add(Mark::Pic(icon::quirk(k)), k.name(), k.text()) }
            for w in q.worn() { add(Mark::Part(w), w.name(), w.text()) }
            let trips = match q.trips { 0 => String::new(), 1 => ", down here once before".into(), n => format!(", {n} expeditions") };
            let kills = match q.kills { 0 => String::new(), 1 => "\n1 beast killed".into(), n => format!("\n{n} beasts killed") };
            format!("{}{trips}{kills}", q.class.name())
        }
    };
    drop(add);
    let name = even(&called(k, u.role), 16);
    let under: Vec<String> = under.lines().flat_map(|l| even(l, 30)).collect();
    // The head ends under the portrait, or under the last of its lines.
    let top = (132. + 24. * name.len() as f32 + 17. * under.len() as f32 + 34.).max(218.);
    // Whatever doesn't fit goes closer together.
    let need = |rows: &[Row], line: f32, gap: f32| top - 118. + rows.iter().map(|r| line * (1 + r.text.len()) as f32 + gap).sum::<f32>();
    // What the words on it mean, as long as there is room.
    for g in gloss(&rows.iter().flat_map(|r| &r.text).cloned().collect::<Vec<_>>().join(" ")) {
        let Some((name, text)) = g.split_once(": ") else { continue };
        if need(&rows, 19.5, 13.) > LOW - 80. { break }
        rows.push(Row { mark: Mark::Pic(if name == "Critical" { "icons/mark" } else { "ui/heart-broken" }.into()), name: name.into(), text: even(&big(text), 35) });
    }
    let (line, gap) = if need(&rows, 19.5, 13.) < LOW { (19.5, 13.) } else { (18., 6.) };
    // Six parts and three things wrong: the pictures over the bar have told what is wrong already.
    if need(&rows, line, gap) > LOW + 60. { for r in &mut rows[..states] { r.text.clear() } }
    let high = need(&rows, line, gap);
    p.slab(x, 118. + high * 0.5, WIDE, high);
    let left = x - WIDE * 0.5;
    let man = matches!(k, Kind::Person(_));
    p.rect(left + 52., 166., 79., 79., if man { 0x3b8478 } else { 0xa33827 }, 1.);
    bust(p, k, left + 52., 166., 74., if man { 1. } else { -1. });
    let mut y = 138.;
    for l in &name { p.title_left(left + 100., y, if l.len() > 13 { 21. } else { 26. }, if man { BONE } else { 0xffb0a0 }, l); y += 24. }
    for l in &under { p.left(left + 100., y - 1., 15., GRAY, l); y += 17. }
    // Four numbers, and what they are is painted.
    let harm = format!("{} to {}", u.lo, u.hi);
    let hp = if man && u.hp <= 0 { "Edge".to_string() } else { format!("{}/{}", u.hp.max(0), u.max) };
    let mut at = left + 108.;
    y += 8.;
    for (pic, text, c) in [("ui/heart", hp, BONE), ("", harm, BONE), ("icons/stride", u.steps.to_string(), BONE), ("icons/fear", u.fear.to_string(), 0xc7a4ff)] {
        if pic == "icons/fear" && !man { continue }
        if pic.is_empty() { emblem(p, u.way, at, y, 22., 1.) } else { p.pic(pic, at, y, 19., 19., WHITE, 1.) }
        p.text(at + 13., y, 17., c, 1., 1, -1, &text);
        at += 30. + p.art.letters.line(1, 17., &text).wide;
    }
    let mut y = top + 4.;
    p.rect(x, top - 4., WIDE - 34., 1.5, RIM, 0.6);
    for (n, r) in rows.into_iter().enumerate() {
        let mid = y + line * 0.5 * (1 + r.text.len()) as f32 - 4.;
        let s = if n < states && r.text.is_empty() { 22. } else { 34. };
        match r.mark {
            Mark::Pic(i) => p.pic(&i, left + 32., mid, s, s, WHITE, 1.),
            Mark::Part(w) => part_pic(p, w, left + 32., mid, 42.),
            Mark::Kin => emblem(p, Way::Kin, left + 32., mid, 36., 1.),
        }
        p.text(left + 58., y + 7., 17.5, GOLD, 1., 1, -1, &r.name);
        for l in &r.text { y += line; p.left(left + 58., y + 7., 16., MILK, l) }
        y += line + gap;
    }
}
/// What a beast does when half its HP is gone. Nothing for one that doesn't care.
pub fn half(u: &Figure) -> Option<&'static str> {
    let b = u.beast().filter(|_| u.runs.is_none())?;
    let bold = b.stage() == 2 || b.wild == Some(Wild::Moonmad);
    match u.role {
        Role::Boss => None,
        _ if b.wild == Some(Wild::Golden) => Some("Runs"),
        _ if u.asked => None,
        _ => match (bold, b.wild) { (true, None) => Some("Changes"), (true, _) => None, (_, None) => Some("Runs or changes"), _ => Some("May run") },
    }
}
/// The picture of a kind of damage.
pub fn way_pic(way: Way) -> &'static str {
    ["icons/shoot", "icons/hammer", "icons/heave", "icons/blaze", "icons/is-poisoned", "icons/kin"][way as usize]
}
/// How a beast hits, in one picture: jaws for a bite, an arrow for whatever flies, two heads for a beast that hits its own kind.
pub fn emblem(p: &mut Canvas, way: Way, x: f32, y: f32, s: f32, a: f32) {
    p.pic(match way { Way::Arrow => "icons/flies", Way::Kin => "icons/kin", _ => "icons/bites" }, x, y, s, s, WHITE, a);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::*;
    /// The longest of everything, on one card: nothing leaves the page or its card, and no line lies on another.
    #[test]
    fn every_card_holds_what_it_says() {
        let (mut art, mut dice) = (Art::new(), Dice(5));
        let mut run = crate::home::ready(3);
        run.go();
        let room = (0..9).find(|&i| { let mut r = run.clone(); r.enter(i); r.fight().is_some() }).unwrap();
        run.enter(room);
        let f = run.fight().unwrap();
        let signs = crate::battle::omens(f);
        let mut look = |k: &Kind, u: &Figure| {
            let mut p = Canvas::new(&mut art, Vec2::splat(-99.), vec2(1600., 900.), 1.);
            card(&mut p, f, u, &signs, 204.);
            for (i, (r, w)) in p.words.iter().enumerate() {
                assert!(r.min.x > 40. && r.max.x < 370. && r.max.y < 895., "{w} leaves the card of {}", called(k, u.role));
                for (o, v) in &p.words[i + 1..] { let both = r.intersect(*o); assert!(both.is_empty() || both.width() < 3. || both.height() < 4., "{w} lies on {v}") }
            }
        };
        for n in 0..400 {
            let mut q = Person::new(FOLK, dice.pick(27) as u8, CLASSES[n % 3], 0, &mut dice);
            q.parts = std::array::from_fn(|_| Some(BODIES[dice.pick(6)]));
            (q.trips, q.kills) = (n as u8, 14);
            let k = Kind::Person(q);
            let mut u = Figure::of_person(&q, Hex(2, 2));
            (u.fear, u.broken, u.watch) = (9, n % 2 == 0, n % 3 == 0);
            (u.burning, u.poison) = (n % 5 == 0, n as i32 % 4);
            look(&k, &u);
            let mut b = Beast::new(dice.pick(300) as u32, BODIES[n % 6]);
            (b.gift, b.wild, b.age, b.away) = (Some(GIFTS[dice.pick(6)]), Some(WILDS[dice.pick(8)]), 3, n as u8 % 5);
            b.killed = (n % 3 == 0).then_some(20);
            let mut u = Figure::of_beast(&b, [Role::Plain, Role::Boss][n / 2 % 2], Hex(5, 2));
            (u.asleep, u.burning, u.poison, u.hexed) = (n % 2 == 0, true, 3, 2);
            look(&Kind::Beast(b), &u);
        }
    }
}
