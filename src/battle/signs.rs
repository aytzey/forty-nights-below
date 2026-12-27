//! What hangs on everybody: HP and what is wrong with them at the feet, what they are up to over the head, and what your click would change of it.
use super::*;
use card::big;

/// The red of a beast that is about to be hit by its own kind. Nothing else on the page has it.
pub const BLOOD: u32 = 0xff2c16;
/// The threads to yours.
pub const YARN: u32 = 0xffb8a0;

/// A sign, and what comes of it: everybody who is hurt or put to sleep, whoever is hit first before the others, and the most each can lose without a critical hit, with everything a push does.
#[derive(Clone, PartialEq, Debug)]
pub struct Omen {
    pub sign: Sign,
    pub hits: Vec<(u32, i32)>,
}
impl std::ops::Deref for Omen {
    type Target = Sign;
    fn deref(&self) -> &Sign { &self.sign }
}
/// What all of theirs will do. The numbers are read from the round as it goes when everything they roll is high.
pub fn omens(f: &Fight) -> Vec<Omen> {
    let read = |f: &Fight| { let (all, then) = f.forecast(); let hits = blows(&then); (all, hits) };
    let (all, hits) = read(f);
    let mut high = f.clone();
    for u in high.units.iter_mut().filter(|u| !u.man()) { u.lo = u.hi }
    let (tops, most) = read(&high);
    let blow = |n: &&Sign| matches!(n.does, Does::Hits { .. });
    let mut tops = tops.iter().filter(blow).zip(most).collect::<Vec<_>>();
    let mut hits = hits.into_iter();
    all.iter().map(|n| {
        if !blow(&n) { return Omen { sign: n.clone(), hits: vec![] } }
        let mut hits = hits.next().unwrap_or_default();
        // Hit harder, somebody may fall before it, and then it is another round.
        if let Some(i) = tops.iter().position(|t| t.0.id == n.id) { let (t, most) = tops.remove(i); if alike(t, n) { hits = most } }
        if let (true, Does::Hits { hits: said, .. }) = (hits.is_empty(), &n.does) { hits = vec![(said[0], 0)] }
        Omen { sign: n.clone(), hits }
    }).collect()
}
/// Whom each deed of a round that has been played through has hurt or put to sleep, in the order in which they were done.
fn blows(f: &Fight) -> Vec<Vec<(u32, i32)>> {
    let man = |id: u32| f.find(id).is_some_and(Figure::man);
    let (mut all, mut by_whom): (Vec<Vec<(u32, i32)>>, Option<u32>) = (vec![], None);
    for e in f.told() {
        let (id, much) = match *e {
            Event::Cast(id, ..) => { all.push(vec![]); by_whom = Some(id); continue }
            // The next one's turn.
            Event::Walk(..) | Event::Skips(_) | Event::Gone(_) => { by_whom = None; continue }
            Event::Leap(id, _) if !man(id) => { by_whom = None; continue }
            Event::Hurt { id, much, by, way, .. } if by == by_whom || by.is_none() && !matches!(way, Some(Way::Fire | Way::Poison)) => (id, much),
            Event::Asleep(id) => (id, 0),
            _ => continue,
        };
        let Some(hits) = all.last_mut().filter(|_| by_whom.is_some_and(|b| b != id)) else { continue };
        match hits.iter_mut().find(|h| h.0 == id) { Some(h) => h.1 += much, None => hits.push((id, much)) }
    }
    all
}
/// Whoever is about to be hit by its own kind: by whom, with what and how hard. Not those a body is only thrown against: their HP tell that.
fn kin(all: &[Omen]) -> impl Iterator<Item = (u32, &Omen, i32)> {
    let meant = |n: &Omen, id: u32| n.hits[0].0 == id || matches!(&n.does, Does::Hits { hits, .. } if hits.contains(&id));
    all.iter().flat_map(move |n| n.hits.iter().filter(move |h| h.0 < FOLK && meant(n, h.0)).map(move |&(id, much)| (id, n, much)))
}

/// Those of them who stand in the way of somebody else.
pub(super) fn bitten(all: &[Omen]) -> Vec<u32> {
    all.iter().filter_map(|n| n.hits.first()).map(|h| h.0).filter(|&id| id < FOLK).collect()
}

/// What a thread says.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Says {
    /// This one of yours is hit.
    Yours,
    /// One of its own kind is.
    Kin,
    /// It wanted this one, but somebody stands in the way.
    Wanted,
}
/// From one place on the board to another.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Thread {
    /// Whose it is, for which of its acts, and whether it is only the one to whom it wanted.
    key: (u32, usize, bool),
    says: Says,
    from: Vec2,
    to: Vec2,
}
/// The threads of these signs: to whoever is hit first, and from there on to whom it wanted.
fn threads(f: &Fight, all: &[Omen]) -> Vec<Thread> {
    let at = |id: u32| f.find(id).map(|u| spot(u.at));
    let mut out = vec![];
    for (i, n) in all.iter().enumerate() {
        let Does::Hits { on, .. } = &n.does else { continue };
        let Some(first) = n.hits.first().and_then(|h| f.find(h.0)) else { continue };
        let act = all[..i].iter().filter(|o| o.id == n.id).count();
        let mut add = |says: Says, from: u32, to: u32| if let (Some(from), Some(to)) = (at(from), at(to)) { out.push(Thread { key: (n.id, act, says == Says::Wanted), says, from, to }) };
        add(if first.man() { Says::Yours } else { Says::Kin }, n.id, first.id);
        if !n.hits.iter().any(|h| h.0 == *on) { add(Says::Wanted, first.id, *on) }
    }
    out
}
/// What the page remembers of the signs from frame to frame, so that a thread swings over and a changed sign jumps once.
#[derive(Default)]
pub struct Memory {
    seen: f32,
    threads: Vec<Thread>,
    /// Each sign, and since when it is like that.
    signs: Vec<(Omen, f32)>,
}
impl Memory {
    fn follow(&mut self, f: &Fight, all: &[Omen], now: f32) {
        // While somebody acts there are no signs. After that every thread grows out of its beast.
        let fresh = !(0. ..0.3).contains(&(now - self.seen));
        if fresh { *self = Self { seen: now, ..default() } }
        let k = 1. - (-(now - self.seen) * 15.).exp();
        self.threads = threads(f, all).into_iter().map(|t| {
            let (from, to) = self.threads.iter().find(|o| o.key == t.key).map_or((t.from, t.from), |o| (o.from, o.to));
            Thread { from: from.lerp(t.from, k), to: to.lerp(t.to, k), ..t }
        }).collect();
        self.signs = all.iter().enumerate().map(|(i, n)| {
            let since = self.signs.get(i).filter(|o| o.0.id == n.id && same(&o.0, n)).map_or(if fresh { -9. } else { now }, |o| o.1);
            (n.clone(), since)
        }).collect();
        self.seen = now;
    }
}
/// The same deed to the same ones. From where doesn't matter.
fn same(a: &Omen, b: &Omen) -> bool {
    alike(a, b) && a.hits.iter().map(|h| h.0).eq(b.hits.iter().map(|h| h.0))
}
fn alike(a: &Sign, b: &Sign) -> bool {
    a.pit == b.pit && match (&a.does, &b.does) { (Does::Hits { hits: a, deed: x, .. }, Does::Hits { hits: b, deed: y, .. }) => a == b && x == y, (a, b) => a == b }
}
/// The threads to yours, on the ground under everybody. Call it once a frame while signs are shown.
pub(super) fn yarn(p: &mut Canvas, g: &Game, f: &Fight, plan: Option<&Plan>, look: Option<u32>) {
    let (then, all) = plan.map_or((f, &g.signs), |q| (&q.then, &q.signs));
    g.memory.borrow_mut().follow(then, all, g.now);
    let mine = |t: &Thread| look.is_none_or(|l| f.find(l).is_none() || t.key.0 == l || then.find(l).is_some_and(|u| spot(u.at).distance(t.to) < 40.));
    let new = |t: &Thread| all.iter().filter(|n| n.id == t.key.0).nth(t.key.1).is_some_and(|n| turned(g, n, t.key.1));
    for t in g.memory.borrow().threads.iter().filter(|t| t.says != Says::Kin) {
        // Whoever aims looks at what the blow does, and at what it changes.
        let k = if g.look || match plan { Some(q) if aims(q) => new(t), Some(_) => true, None => mine(t) } { 1. } else { 0.25 };
        let (w, c) = if t.says == Says::Yours { (4.6, YARN) } else { (2.6, BONE) };
        let on = rope(p, t.from, t.to, (44., 58.), (6., 0.05 * t.from.distance(t.to)), (w, w), c, if t.says == Says::Yours { 0.95 } else { 0.6 } * k);
        if on && look.is_none() { p.tip = told(then, all, t) }
    }
}
/// The cursor is on a target, not only on a hex to go to.
fn aims(q: &Plan) -> bool {
    matches!(q.act, Act::Do(_, Some(_)))
}
/// What the cursor would make of this sign isn't what it was, the first or the second of the same beast.
fn turned(g: &Game, n: &Omen, nth: usize) -> bool {
    !g.signs.iter().filter(|o| o.id == n.id).nth(nth).is_some_and(|o| same(o, n))
}
/// Where on the ground a red thread ends: before whoever is hit, but never on the number at their feet.
fn tip(t: &Thread) -> Vec2 {
    let way = (t.to - t.from).normalize_or_zero();
    t.to - vec2(way.x, way.y.max(0.)) * 44.
}
/// The red threads to their own kind, over the bodies but under everything that is written.
pub(super) fn red(p: &mut Canvas, g: &Game, f: &Fight, plan: Option<&Plan>, look: Option<u32>) {
    let all = plan.map_or(&g.signs, |q| &q.signs);
    let memory = g.memory.borrow();
    for t in memory.threads.iter().filter(|t| t.says == Says::Kin) {
        // While you place yours they are what it is about, wherever the mouse lies.
        let k = if g.look || plan.is_some() || g.placing() || look.is_none_or(|l| f.find(l).is_none_or(|u| t.key.0 == l || spot(u.at).distance(t.to) < 40.)) { 1. } else { 0.4 };
        // The moment it turns on its own kind.
        let since = all.iter().zip(&memory.signs).filter(|n| n.0.id == t.key.0).nth(t.key.1).filter(|(n, _)| plan.is_some() && turned(g, n, t.key.1)).map_or(1., |(_, m)| ((g.now - m.1) / 0.5).min(1.));
        if since < 1. {
            p.lie = Lie::Ground;
            let w = 120. + 260. * ease(since);
            p.shine("gen/wave", t.to, w, w * 0.76, 0., BLOOD, 1. - since);
            p.lie = Lie::Page;
        }
        let on = rope(p, t.from, tip(t), (20., 0.), (48., 24. + 0.12 * t.from.distance(t.to)), (6., 11.), BLOOD, k);
        if on && look.is_none() { p.tip = told(plan.map_or(f, |q| &q.then), all, t) }
    }
}
/// What the sign says that this thread belongs to.
fn told(f: &Fight, all: &[Omen], t: &Thread) -> Option<(String, String)> {
    all.iter().filter(|n| n.id == t.key.0).nth(t.key.1).map(|n| tale(f, n))
}
/// A thread with a dark edge that thickens on its way from one place on the board to another. It keeps so far from both, hangs so high over the ground and bends upward by so much. Says whether the mouse lies on it.
#[expect(clippy::too_many_arguments)]
fn rope(p: &mut Canvas, from: Vec2, to: Vec2, gap: (f32, f32), (high, arch): (f32, f32), (thin, thick): (f32, f32), c: u32, a: f32) -> bool {
    let len = from.distance(to);
    if len < gap.0 + gap.1 + 12. { return false }
    let way = (to - from) / len;
    let (from, to) = (from + way * gap.0, to - way * gap.1);
    let at = |k: f32| { let (at, s) = far(from.lerp(to, k)); at - vec2(0., (high + arch * 4. * k * (1. - k)) * s) };
    let n = (len / 16.).ceil();
    let lie = std::mem::replace(&mut p.lie, Lie::Page);
    // The point begins where the thread ends.
    let (tip, way) = (at(1.), at(1.) - at(0.94));
    for (more, c, a) in [(4.5, 0x12060a, 0.85 * a), (0., c, a)] {
        for i in 0..n as usize {
            let k = i as f32 / n;
            p.strand(at(k), at(k + 1. / n), thin + (thick - thin) * k + more, c, a);
        }
    }
    wedge(p, tip + way.normalize_or_zero() * thick * 1.2, 16. + thick * 3.2, way, c, a);
    p.lie = lie;
    (0..=n as usize).any(|i| at(i as f32 / n).distance(p.mouse) < 6. + thick)
}
/// What a beast will do, a sentence for each of its signs, two lines on a card at most.
pub fn wish(f: &Fight, signs: &[Omen], id: u32) -> String {
    let name = |id: u32| name(f, id);
    let Some(u) = f.find(id).filter(|u| !u.man()) else { return String::new() };
    let mut all: Vec<String> = signs.iter().filter(|n| n.id == id).map(|n| match &n.does {
        Does::Skips => "It loses its turn.".into(),
        Does::Falls => "Falls before its turn.".into(),
        Does::Half => "Half dead by then. It runs, or it changes.".into(),
        Does::Runs if u.pinned || u.wet => "It can't run next turn.".into(),
        Does::Runs => if f.goes(id) { "Gone at its next turn." } else { "Runs for the border of the wood." }.into(),
        Does::Comes if u.pinned => "Pinned. It reaches nobody.".into(),
        Does::Comes => "Reaches nobody. It comes closer.".into(),
        Does::Hits { on, deed, .. } => {
            let hits: Vec<u32> = n.hits.iter().map(|h| h.0).collect();
            let most = n.hits.first().map_or(0, |h| h.1);
            let whom = match &hits[..] { [a] => name(*a), [a, b] => format!("{} and {}", name(*a), name(*b)), [a, more @ ..] => format!("{} and {} more", name(*a), more.len()), [] => "nobody".into() };
            let deed = deed_of(*deed);
            let what = match n.pit { Some(t) if hits.contains(&t) => format!("{deed} throws {} into the pit.", name(t)), _ if most == 0 && f.find(hits[0]).is_some_and(|u| u.is(Quirk::LightSleeper)) => format!("{deed} can't put {whom} to sleep."), _ if most == 0 => format!("{deed} puts {whom} to sleep."), _ => format!("{deed} hits {whom}, up to {most}.") };
            what + &if hits.contains(on) { String::new() } else { format!(" It wanted {}.", name(*on)) }
        }
    }).collect();
    // An Elder that does the same twice says it once.
    if let [a, b] = &all[..] && a == b && let Some((whom, much)) = a.strip_prefix("Its bite hits ").and_then(|a| a.strip_suffix('.')?.split_once(", up to ")) && !much.contains('.') {
        all = vec![format!("Bites {whom} twice, up to {much} each.")];
    }
    all.join("\n")
}
/// A sign in whole sentences, for whoever lays the mouse on it or on its thread: when, what, to whom, how hard, and who stands in the way.
pub fn tale(f: &Fight, n: &Omen) -> (String, String) {
    let name = |id: u32| name(f, id);
    let Some(u) = f.find(n.id) else { return default() };
    let nth = ["First", "Second", "Third", "Fourth", "Fifth", "Sixth", "Seventh", "Eighth"].get(n.order.max(1) as usize - 1).map_or(format!("Number {}", n.order), |v| v.to_string());
    let does: String = match &n.does {
        Does::Skips if u.wet => "It is in the water and loses its turn.".into(),
        Does::Skips => "It sleeps and loses its turn.".into(),
        Does::Falls => "But it falls before that.".into(),
        Does::Half => "By then it has lost half its HP. So it runs, or something wild grows on it.".into(),
        Does::Runs if u.pinned || u.wet => "It wants to run, but it can't move next turn.".into(),
        Does::Runs if f.goes(n.id) => "Then it is gone, and it has learnt from what hurt it most.".into(),
        Does::Runs => "It runs for the border of the wood.".into(),
        Does::Comes if u.pinned => "It is pinned and reaches nobody.".into(),
        Does::Comes => "It reaches nobody, so it only comes closer.".into(),
        Does::Hits { on, deed, .. } => {
            let whom = name(*on);
            let what = match deed {
                Deed::Trick(Trick::Pounce) => format!("Leaps beside {whom} and bites"),
                Deed::Trick(Trick::Quake) => "Shakes the ground and pushes everybody beside it away".into(),
                Deed::Trick(Trick::Dust) => format!("Blows dust on {whom}, and on beasts within 2 hexes of them"),
                Deed::Trick(Trick::Charge) => format!("Runs straight at {whom} and pushes"),
                Deed::Trick(Trick::Tongue) => format!("Pulls {whom} to its side and bites"),
                Deed::Trick(Trick::Blaze) => format!("Sets three hexes on fire, in a line to {whom}"),
                _ => format!("Bites {whom}"),
            };
            let (first, most) = *n.hits.first().unwrap_or(&(*on, 0));
            let sleeps = |id: u32| if f.find(id).is_some_and(|u| u.is(Quirk::LightSleeper)) { "doesn't fall asleep" } else { "falls asleep" };
            let takes = |id: u32, most: i32| if most > 0 { format!("{} loses up to {most} HP", name(id)) } else { format!("{} {}", name(id), sleeps(id)) };
            let whole = matches!(deed, Deed::Trick(Trick::Quake | Trick::Dust));
            let mut all = if n.hits.iter().any(|h| h.0 == *on) && first == *on && most > 0 && !whole { vec![format!("{what}: up to {most} damage")] } else if whole || first == *on { vec![what, takes(first, most)] } else { vec![what, format!("But {} stands in the way", name(first)), takes(first, most)] };
            all.extend(n.hits.iter().skip(1).map(|h| takes(h.0, h.1)));
            if n.hits.iter().any(|h| h.0 < FOLK && h.1 > 0) { all.push("Beasts hit each other three times as hard".into()) }
            if let Some(t) = n.pit { all.push(format!("{} goes into the pit", name(t))) }
            all.iter().map(|s| big(s) + ". ").collect::<String>().trim_end().into()
        }
    };
    (big(&name(n.id)), format!("{nth} to act. {does}"))
}
/// The HP of somebody in whole sentences. `harm`: what your click takes, or else what the signs say they will lose.
fn health(f: &Fight, u: &Figure, click: bool, (low, high): (i32, i32)) -> (String, String) {
    let mut v = if u.man() && u.hp <= 0 { format!("On the Edge: 0 of {} HP. They still act, but every hit brings them down {}.", u.max, often(DEATH)) } else { format!("{} of {} HP.", u.hp.max(0), u.max) };
    if high > 0 { v += &if click { format!(" Your click takes {}.", if low == high { format!("{high}") } else { format!("{low} to {high}") }) } else { format!(" The signs together say it could lose up to {high}.").replace(" it ", if u.man() { " they " } else { " it " }) } }
    if let Some(what) = card::half(u) { v += &format!(" At the mark in the middle it {}.", card::low(what)) }
    if u.man() && u.fear > 0 { v += &format!("\n{} of {TERROR} fear. At {TERROR} they break, or they rise above it.", u.fear) }
    (big(&name(f, u.id)), v)
}
/// A small picture beside the HP, in whole sentences.
fn mark(f: &Fight, u: &Figure, n: &str) -> Option<(String, String)> {
    let who = big(&name(f, u.id));
    if n.starts_with('x') {
        let why = if u.asleep { "It is asleep" } else if u.wet { "It is in the water" } else if u.pinned { "It is pinned" } else { "It can't move then" };
        return Some((format!("{who}: critical hits"), format!("{why}, so every hit of yours does {} times as much.", ["no", "one", "two", "three", "four"][times(f, u.id) as usize])))
    }
    if n.starts_with('-') { return Some((who, format!("Your click takes {} HP from this one too.", &n[1..]))) }
    match n {
        "icons/pit" => Some((who, "Will be thrown into the pit if you change nothing.".into())),
        "ui/heart-broken" => Some((who, format!("If everybody does what the signs say, this one has no HP left.{}", if u.man() { " That is the Edge." } else { "" }))),
        _ => card::state(f, u).into_iter().find(|w| w.0 == n).map(|(_, name, text)| (format!("{who}: {}", card::low(name)), format!("{text}."))),
    }
}
/// Somebody in the middle of a sentence.
fn name(f: &Fight, id: u32) -> String {
    f.find(id).map_or(String::new(), |u| match u.beast() { Some(b) if !b.named() && u.role == Role::Plain => format!("the {}", b.body.name()), _ => card::called(&u.kind, u.role) })
}
fn deed_of(d: Deed) -> &'static str {
    if let Deed::Trick(t) = d { t.name() } else { "Its bite" }
}
/// What one of its own kind will do to this beast, and whether it walks into that itself: the thread ends where it stands now.
pub fn from_kin(f: &Fight, signs: &[Omen], id: u32) -> Option<String> {
    let (_, n, much) = kin(signs).filter(|k| k.2 > 0).find(|k| k.0 == id)?;
    let (Does::Hits { deed: Deed::Trick(t), .. }, by) = (&n.does, name(f, n.id)) else { return None };
    let walks = signs.iter().take_while(|o| *o != n).any(|o| o.id == id && match &o.does { Does::Hits { from, .. } => f.find(id).is_some_and(|u| u.at != *from), d => matches!(d, Does::Comes | Does::Runs) });
    Some(if walks { format!("It walks into {by}'s {}, up to {much}.", t.name()) } else { let by = by.replacen("the", "The", 1); format!("{by}'s {} hits it, up to {much}.", t.name()) })
}
/// What a beast will have learnt from you if it gets away now.
pub fn lesson(u: &Figure) -> Option<&'static str> {
    let sore = Beast { hurt: u.hurt, ..*u.beast().expect("a beast") }.sore();
    sore.map(Way::answer).filter(|&g| !u.gift(g)).map(|g| ["It will come back Swift.", "It will come back Shelled.", "It will come back Winged.", "It will come back Tusked.", "It will come back Venomous.", "It will come back Burning."][g as usize])
}
/// Everybody's HP at their feet, with what your click takes of it. Below it the fear of your people, beside it what is wrong with them.
/// Says whose is where, and all the room it takes.
pub(super) fn plates(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, plan: Option<&Plan>, look: Option<u32>) -> Vec<(u32, Vec2, Rect)> {
    let (then, signs) = plan.map_or((f, &g.signs), |q| (&q.then, &q.signs));
    let threat = |id: u32| signs.iter().flat_map(|n| &n.hits).filter(|h| h.0 == id).map(|h| h.1).sum::<i32>();
    let aim = |a: &Actor| plan.is_some_and(|q| matches!(q.act, Act::Do(_, Some((_, h))) if h == a.hex));
    let mut all: Vec<(&Actor, Vec2, f32, Vec<String>)> = s.units.iter().filter(|a| a.stands()).map(|a| {
        // Why it is held shows on the body and in its sign. Here stands what it is good for.
        let holds = |n: &String| ["asleep", "pinned", "undertow"].iter().any(|h| n.ends_with(h));
        let mut icons: Vec<String> = a.marks.iter().filter(|n| if a.man() { !n.ends_with("pinned") } else { !holds(n) }).cloned().collect();
        if !a.man() && !aim(a) && (a.marks.iter().any(holds) || plan.is_some() && then.find(a.id).is_some_and(Figure::held)) { icons.insert(0, format!("x{}", times(f, a.id))) }
        if signs.iter().any(|n| n.pit == Some(a.id)) { icons.insert(0, "icons/pit".into()) }
        // Whoever will lose the last HP if everybody does what the signs say.
        if a.hp > 0 && threat(a.id) >= a.hp { icons.insert(0, "ui/heart-broken".into()) }
        // What your click does to those beside the one you aim at.
        if !aim(a) && Some(a.id) != f.who_acts() && let Some(&(_, low, high)) = plan.and_then(|q| q.sight.harm.iter().find(|h| h.0 == a.id)) { icons.insert(0, if low == high { format!("-{high}") } else { format!("-{low} to {high}") }) }
        let half = if a.heavy() { 58. } else { 40. };
        (a, far(a.at + vec2(apart(s, a), 47.)).0, half + 0.5 * icons.iter().map(|n| cell(n)).sum::<f32>(), icons)
    }).collect();
    let faces: Vec<Vec2> = s.units.iter().filter(|a| a.stands()).map(|a| { let (at, k) = head(s, a, p.art); at + vec2(0., 20. * k) }).collect();
    let chests: Vec<(f32, Vec2)> = s.units.iter().filter(|a| a.stands()).map(|a| { let (at, k) = far(a.at + vec2(apart(s, a), 0.)); (a.at.y, at - vec2(0., tall(a, p.art) * 0.45 * k)) }).collect();
    // Those that touch each other move apart sideways, and none lies on a face or on the chest of somebody nearer, but they stay by their owner.
    let home: Vec<f32> = all.iter().map(|t| t.1.x).collect();
    for _ in 0..8 {
        for i in 0..all.len() {
            for j in 0..i {
                let (d, need) = (all[i].1 - all[j].1, all[i].2 + all[j].2 + 8.);
                if d.y.abs() > 26. || d.x.abs() >= need { continue }
                let by = (need - d.x.abs()) * 0.5 * if d.x < 0. { -1. } else { 1. };
                all[i].1.x += by;
                all[j].1.x -= by;
            }
            let near = all[i].0.at.y + 10.;
            for (what, wide, high) in faces.iter().map(|f| (*f, 20., 30.)).chain(chests.iter().filter(|c| c.0 > near).map(|c| (c.1, 40., 45.))) {
                let (d, need) = (all[i].1 - what, all[i].2 + wide);
                if d.y.abs() < high && d.x.abs() < need { all[i].1.x += (need - d.x.abs()) * 0.5 * if d.x < 0. { -1. } else { 1. } }
            }
        }
        for (t, h) in all.iter_mut().zip(&home) { let far = if t.0.heavy() { 74. } else { 46. }; t.1.x = t.1.x.clamp(h - far, h + far) }
    }
    all.sort_by_key(|t| look == Some(t.0.id));
    let named = |a: &Actor| a.beast().is_some_and(|b| b.named() || a.role != Role::Plain);
    let places = all.iter().map(|t| { let low = if named(t.0) { 28. } else if t.0.fear > 0 { 24. } else { 13. }; (t.0.id, t.1, Rect { min: t.1 - vec2(t.2, 13.), max: t.1 + vec2(t.2, low) }) }).collect();
    for (a, at, half, icons) in all {
        // What your click takes, or else what the others are going to.
        let harm = plan.and_then(|q| q.sight.harm.iter().find(|h| h.0 == a.id)).map_or((0, threat(a.id)), |h| (h.1, h.2));
        let more = 0.5 * icons.iter().map(|n| cell(n)).sum::<f32>();
        let w = (half - more) * 2. - 4.;
        let x = at.x - more;
        bar(p, g, a, f.find(a.id), vec2(x, at.y), w, harm, look == Some(a.id));
        if p.inside(x, at.y, w + 8., 28.) && let Some(u) = f.find(a.id) { p.tip = Some(health(f, u, plan.is_some_and(|q| q.sight.harm.iter().any(|h| h.0 == a.id)), harm)) }
        // Whom you have met before has a name.
        if named(a) { p.loud(x, at.y + 19., 17., if a.heavy() { GOLD } else { 0xffd0c4 }, 1., card::called(&a.kind, a.role)) }
        let mut left = x + w * 0.5 + 5.;
        for n in &icons {
            let q = vec2(left + cell(n) * 0.5, at.y + 1.);
            left += cell(n);
            if p.inside(q.x, q.y, cell(n), 26.) && let Some(t) = f.find(a.id).and_then(|u| mark(f, u, n)) { p.tip = Some(t) }
            if n.starts_with('-') {
                let (fall, col) = (plan.and_then(|q| q.sight.falls.iter().find(|h| h.0 == a.id)).map(|h| h.1), if a.man() { CORAL } else { GOLD });
                let sure = fall == Some(true);
                p.rect(q.x, q.y, cell(n), 26., 0x04090d, 0.95);
                if sure { p.rect(q.x, q.y, cell(n) - 2., 24., col, 1.) }
                p.cap(q.x, q.y - 1., 21., if sure { 0x2a1204 } else { col }, n);
                if fall.is_some() { p.glyph(Icon::Skull, q.x, q.y - 26., 26., 26., col, 1.) }
                continue
            }
            p.rect(q.x, q.y, 26., 26., 0x04090d, 0.95);
            if n.starts_with('x') {
                p.rect(q.x, q.y, 25., 24., GOLD, 1.);
                p.cap(q.x, q.y - 1., 21., 0x2a1204, n);
                continue
            }
            p.pic(n, q.x, q.y, 23., 23., WHITE, 1.);
            if n.ends_with("poisoned") && let Some(u) = f.find(a.id) { p.loud(q.x + 7., q.y + 6., 17., BONE, 1., u.poison) }
        }
    }
    places
}
/// The room something small needs beside the HP: a picture, or what your click takes.
fn cell(n: &str) -> f32 {
    if n.starts_with('-') { 10. + 10. * n.len() as f32 } else { 26. }
}
/// How many times harder a critical hit of yours is on this one.
fn times(f: &Fight, id: u32) -> i32 {
    let tail = f.units.iter().any(|u| u.man() && u.up && u.has(Body::Moth, nights_rules::Place::Tail));
    match f.find(id) { Some(u) if u.man() => 2, Some(u) if u.held() && tail => 4, _ => 3 }
}
#[expect(clippy::too_many_arguments)]
fn bar(p: &mut Canvas, g: &Game, a: &Actor, u: Option<&Figure>, at: Vec2, w: f32, (low, high): (i32, i32), look: bool) {
    let (hp, max, h) = (a.hp.max(0), a.max_hp.max(1) as f32, if a.heavy() { 19. } else { 16. });
    let edge = a.man() && hp == 0;
    let beat = (g.now * 2.2).sin().max(0.).powi(3);
    let rim = if look { GOLD } else if edge { blend(0x9a2a1c, CORAL, beat) } else if a.heavy() { GOLD } else { RIM };
    p.rect(at.x, at.y, w + 6., h + 6., 0x070707, 0.95);
    p.rect(at.x, at.y, w + 3., h + 3., rim, 1.);
    p.rect(at.x, at.y, w, h, 0x171816, 1.);
    let part = |p: &mut Canvas, from: f32, to: f32, c: u32, k: f32| {
        let (from, to) = ((from / max).clamp(0., 1.) * w, (to / max).clamp(0., 1.) * w);
        if to > from { p.rect(at.x - w * 0.5 + (from + to) * 0.5, at.y, to - from, h, c, k) }
    };
    let (now, lag) = (hp as f32, a.lag.max(0.));
    part(p, now, lag, 0xfff0c8, 1.);
    part(p, 0., now, if a.man() { 0x3b8478 } else { 0xa33827 }, 1.);
    // What is certainly lost shines, what is perhaps lost glimmers.
    let blink = 0.5 + 0.5 * (g.now * 5.).sin();
    part(p, now - low as f32, now, 0xffe9b8, 0.75 + 0.25 * blink);
    part(p, now - high as f32, now - low as f32, 0xffe9b8, 0.25 + 0.15 * blink);
    p.stamp("gen/fade", None, at.x, at.y - h * 0.25, w, h * 0.5, 0., WHITE, 0.22);
    if u.is_some_and(|u| card::half(u).is_some()) { for y in [-0.5, 0.5] { p.rect(at.x, at.y + y * (h + 6.), 2., 5., BONE, 1.) } }
    if edge { p.loud(at.x, at.y - 1., 18., blend(CORAL, BONE, 0.4 + 0.6 * beat), 1., "Edge") } else { p.loud(at.x, at.y - 1., if a.heavy() { 23. } else { 20. }, WHITE, 1., hp) }
    let fear = a.fear;
    if !a.man() || fear == 0 { return }
    p.rect(at.x, at.y + h * 0.5 + 6.5, w + 8., 9., 0x04090d, 0.95);
    for i in 0..TERROR {
        let step = w / TERROR as f32;
        let c = if i >= fear { 0x2a3038 } else if fear >= 8 { blend(0xb48cff, 0xff7ad0, blink) } else { 0xb48cff };
        p.rect(at.x - w * 0.5 + step * (i as f32 + 0.5), at.y + h * 0.5 + 6., step - 1.6, 5., c, 1.);
    }
}
/// What everybody is up to, over their heads. On top of it what your click does to them.
pub(super) fn signs(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, plan: Option<&Plan>, plates: &[(u32, Vec2, Rect)]) {
    // With the cursor on something you could do, the signs already show what comes of it.
    let (then, all) = plan.map_or((f, &g.signs), |q| (&q.then, &q.signs));
    let memory = g.memory.borrow();
    let new = |n: &Omen, nth: usize| plan.is_some() && turned(g, n, nth);
    let aiming = plan.is_some_and(aims);
    // What will hit it stands on whoever is hit, right over its HP.
    let mut boxes: Vec<Rect> = plates.iter().map(|q| q.2).collect();
    let mut on: Vec<u32> = vec![];
    for (id, n, much) in kin(all) {
        let Some(&(_, at, _)) = plates.iter().find(|q| q.0 == id) else { continue };
        let c = at - vec2(0., 32. + 37. * on.iter().filter(|&&o| o == id).count() as f32);
        on.push(id);
        let v = if much > 0 { much.to_string() } else { String::new() };
        let w = 30. + if much > 0 { 4. + 15. * v.len() as f32 } else { 0. };
        pill(p, c, w, 28., BONE, 0xb81a0a);
        deed(p, then, n, vec2(c.x - w * 0.5 + 14., c.y), 28.);
        if much > 0 { p.cap(c.x + 14., c.y - 1., 26., WHITE, v) }
        if p.inside(c.x, c.y, w, 28.) { p.tip = Some(tale(then, n)) }
        boxes.push(Rect::from_center_size(c, vec2(w + 9., 37.)));
    }
    // What your click does to the one you aim at comes first: no sign lies on it.
    let mut harm = None;
    if let Some(q) = plan && let Act::Do(_, Some((_, h))) = q.act && let Some(a) = s.units.iter().find(|a| a.stands() && Some(a.id) != f.who_acts() && a.hex == h) {
        let (at, k) = head(s, a, p.art);
        harm = wound(p, f, q, a, at - vec2(0., 7. * k), &boxes);
        boxes.extend(harm);
    }
    // What no sign should lie on: faces, and where the red threads end.
    let mut clear: Vec<Rect> = memory.threads.iter().filter(|t| t.says == Says::Kin).map(|t| { let (at, k) = far(tip(t)); Rect::from_center_size(at - vec2(0., 48. * k), Vec2::splat(22.)) }).collect();
    clear.extend(s.units.iter().filter(|a| a.stands()).map(|a| { let (at, k) = head(s, a, p.art); Rect::from_center_size(at + vec2(if a.man() { 0. } else { 26. * a.face * k }, 24. * k), if a.man() { vec2(42., 44.) } else { vec2(70., 48.) } * k) }));
    // The nearest first: it has the least room to give.
    let mut who: Vec<&Actor> = s.units.iter().filter(|a| a.stands() && all.iter().any(|n| n.id == a.id)).collect();
    who.sort_by(|a, b| b.at.y.total_cmp(&a.at.y).then(a.id.cmp(&b.id)));
    for a in who {
        let mine: Vec<(&Omen, Option<String>, bool, f32)> = all.iter().zip(&memory.signs).filter(|n| n.0.id == a.id).enumerate().map(|(i, (n, m))| {
            let new = new(n, i);
            // What stays as it is says no more than when, as long as you aim.
            (n, (!aiming || new || kin(std::slice::from_ref(n)).next().is_some()).then(|| short(then, n)), new, g.now - m.1)
        }).collect();
        let size = vec2(mine.iter().map(|m| wide(m.1.as_deref())).fold(0., f32::max) + 9., 43. * mine.len() as f32);
        let (at, k) = head(s, a, p.art);
        let home = vec2(at.x, (at.y - 2. * k - size.y * 0.5).max(118. + size.y * 0.5));
        let cost = |d: Vec2| {
            let r = Rect::from_center_size(home + d, size);
            overlap(&r, &boxes) * 25. + overlap(&r, &clear) * 3. + d.length_squared() * 0.5 + (8. - r.min.x).max(r.max.x - 1592.).max(0.) * 999.
        };
        let d = (0..13 * 10).map(|i| vec2([0., 15., -15., 30., -30., 45., -45., 60., -60., 75., -75., 90., -90.][i % 13], [0., -10., -20., -30., -40., 10., 20., 40., -60., -80.][i / 13])).min_by(|a, b| cost(*a).total_cmp(&cost(*b))).unwrap();
        let r = Rect::from_center_size(home + d, size);
        boxes.push(r);
        // A stalk to the head of whoever it belongs to: in a crowd it may hang nearer to somebody else.
        let (from, to) = (at.clamp(r.min + 14., (r.max - 14.).max(r.min + 14.)), at + vec2(0., 8. * k));
        if from.distance(to) > 18. && harm.is_none_or(|b| !b.contains(from.lerp(to, 0.5))) {
            p.strand(from, to, 7., 0x0b161c, 0.9);
            p.strand(from, to, 3.5, BONE, 0.95);
            p.glyph(Icon::Dot, to.x, to.y, 11., 11., 0x0b161c, 1.);
            p.glyph(Icon::Dot, to.x, to.y, 7., 7., BONE, 1.);
        }
        for (i, (n, v, new, since)) in mine.into_iter().enumerate() {
            let c = home + d + vec2(0., 43. * i as f32 - size.y * 0.5 + 21.5);
            // It jumps once when it changes under the cursor.
            let jump = if new { let k = (since / 0.3).min(1.); 0.35 * (k * std::f32::consts::PI).sin() * (1. - 0.5 * k) } else { 0. };
            let lens = std::mem::replace(&mut p.lens, (c, 1. + jump));
            sign(p, then, n, v.as_deref(), c, new);
            if p.inside(c.x, c.y, wide(v.as_deref()), 36.) { p.tip = Some(tale(then, n)) }
            p.lens = lens;
        }
    }
}
/// How much of it lies on others.
fn overlap(r: &Rect, all: &[Rect]) -> f32 {
    all.iter().map(|o| r.intersect(*o)).filter(|b| !b.is_empty()).map(|b| b.size().element_product()).sum()
}
/// The number on a sign, or the one word it needs. For whoever hits its own kind the number stands there.
fn short(f: &Fight, n: &Omen) -> String {
    match &n.does {
        Does::Hits { .. } => n.hits.first().filter(|h| h.1 > 0 && h.0 >= FOLK).map_or(String::new(), |h| h.1.to_string()),
        Does::Runs if f.goes(n.id) => "Gone".into(),
        _ => String::new(),
    }
}
/// How wide a sign with this on it is. With nothing it is only a number in the order.
fn wide(v: Option<&str>) -> f32 {
    v.map_or(34., |v| 72. + match v.len() { 0 => 0., 4 => 54., n => 8. + 15. * n as f32 })
}
/// What it does, painted: its deed, or why it does nothing.
fn deed(p: &mut Canvas, f: &Fight, n: &Sign, c: Vec2, s: f32) {
    let u = f.find(n.id);
    let is = |h: fn(&Figure) -> bool| u.is_some_and(h);
    let pic = match &n.does {
        Does::Hits { deed: Deed::Trick(t), .. } => icon::trick(*t),
        Does::Hits { .. } => return card::emblem(p, u.map_or(Way::Blow, |u| u.way), c.x, c.y, s * 1.15, 1.),
        Does::Falls => return p.glyph(Icon::Skull, c.x, c.y, s, s, GOLD, 1.),
        Does::Half => return half_heart(p, c.x, c.y + 1., s),
        Does::Skips if is(|u| u.wet) => "icons/undertow".into(),
        Does::Skips => icon::is("asleep"),
        Does::Runs => "icons/runs".into(),
        Does::Comes if is(|u| u.pinned) => icon::is("pinned"),
        Does::Comes => "icons/stride".into(),
    };
    p.pic(&pic, c.x, c.y, s * 0.94, s * 0.94, WHITE, 1.);
}
pub fn half_heart(p: &mut Canvas, x: f32, y: f32, s: f32) {
    p.pic("ui/heart", x, y, s, s * 0.87, 0x39424a, 1.);
    p.stamp("ui/heart", Some(Rect::new(0., 0., 64., 113.)), x - s * 0.25, y, s * 0.5, s * 0.87, 0., WHITE, 1.);
}
fn sign(p: &mut Canvas, f: &Fight, n: &Omen, v: Option<&str>, c: Vec2, new: bool) {
    let kin = kin(std::slice::from_ref(n)).next().is_some();
    if let Some(at) = plaque(p, n.order, v, c, if kin { BLOOD } else if new { GOLD } else { 0xa8604c }, if new { GOLD } else { WHITE }) { deed(p, f, n, at, 32.) }
}
/// A sign with its two numbers. Says where the picture between them goes.
fn plaque(p: &mut Canvas, order: u8, v: Option<&str>, c: Vec2, rim: u32, col: u32) -> Option<Vec2> {
    let w = wide(v);
    pill(p, c, w, 34., rim, 0x0b161c);
    let left = c.x - w * 0.5;
    p.glyph(Icon::Dot, left + 17., c.y, 35., 35., BONE, 1.);
    p.cap(left + 17., c.y - 1., 27., 0x1c0c08, order);
    let v = v?;
    if !v.is_empty() { p.cap(left + 72. + (w - 72. - 6.) * 0.5, c.y - 1., if v.len() > 2 { 21. } else { 27. }, col, v) }
    Some(vec2(left + 53., c.y))
}
/// A sign to explain, `k` times as large: the third to act charges for 8. Says where the middle of each of its three pieces is.
pub fn example(p: &mut Canvas, c: Vec2, k: f32) -> [Vec2; 3] {
    let lens = std::mem::replace(&mut p.lens, (c, k));
    let pic = plaque(p, 3, Some("8"), c, 0xa8604c, WHITE).unwrap_or(c);
    p.pic(&icon::trick(Trick::Charge), pic.x, pic.y, 30., 30., WHITE, 1.);
    p.lens = lens;
    let left = c.x - wide(Some("8")) * 0.5;
    [left + 17., left + 53., left + 80.].map(|x| vec2(c.x + (x - c.x) * k, c.y))
}
/// What your click takes from the one you aim at, whether they fall, and what else comes of it. `at` is the middle of its lower edge, as long as nothing in `boxes` is there. Says where it lies.
fn wound(p: &mut Canvas, f: &Fight, q: &Plan, a: &Actor, at: Vec2, boxes: &[Rect]) -> Option<Rect> {
    let (&(_, low, high), u) = (q.sight.harm.iter().find(|h| h.0 == a.id)?, f.find(a.id)?);
    let fall = q.sight.falls.iter().find(|h| h.0 == a.id).map(|h| h.1);
    let man = a.man();
    let (big, sure) = (34., fall == Some(true));
    let col = if man { CORAL } else { GOLD };
    // Dark on gold can't be taken for gold on dark.
    let c = if sure { 0x2a1204 } else { col };
    let mut lines: Vec<(f32, u32, String)> = vec![(big, c, if low == high { format!("{high}") } else { format!("{low} to {high}") })];
    match fall {
        Some(true) => lines.insert(0, (22., c, "Falls".into())),
        Some(false) => lines.push((18., col, "May fall".into())),
        None if man && u.hp > 0 && high >= u.hp => lines.push((18., CORAL, if low >= u.hp { "To the Edge" } else { "Maybe the Edge" }.into())),
        None => if let Some(what) = card::half(u) {
            let half = |n: i32| (u.hp - n) * 2 <= u.max || what == "Runs";
            if q.sight.halves.contains(&a.id) { lines.push((18., TEAL, format!("Then {}", card::low(what)))) } else if half(high) { lines.push((17., 0xb9d8d4, match what { "Changes" => "May change", "Runs or changes" => "May run or change", _ => "May run" }.into())) }
        },
    }
    let me = f.who_acts();
    if !sure && q.sight.critical >= 100 {
        lines.push((17., GOLD, format!("Critical, x{}", times(f, a.id))))
    }
    // What a push throws them into does as much as the blow.
    let mut after = q.then.told().iter().skip_while(|e| !matches!(e, Event::Shove(id, ..) if *id == a.id));
    if let Some(Event::Shove(_, path, crash, _)) = after.next() {
        let more: i32 = after.filter_map(|e| if let Event::Hurt { id, much, .. } = e && *id == a.id { Some(*much) } else { None }).sum();
        let into = |t: fn(&Fight, Hex) -> bool| path[1..].iter().any(|&h| t(f, h));
        let all = [(into(|f, h| f.board.tile(h) == Tile::Thorn), "Thorns"), (into(|f, h| f.fire[h.idx()] > 0), "Fire"), (*crash == Crash::Water, "Water"), (matches!(crash, Crash::Rock | Crash::Body(_)), "Knock")];
        let all: Vec<&str> = all.into_iter().filter(|n| n.0).map(|n| n.1).collect();
        if more > 0 && !all.is_empty() { lines.push((17., c, format!("{} {more}", all.join(", ")))) }
    }
    // The parts, quirks and natures that make it work say so.
    let mut fired: Vec<Perk> = vec![];
    for e in q.then.told() { if let Event::Fires(id, k) = e && Some(*id) == me && !fired.contains(k) { fired.push(*k) } }
    fired.truncate(3);
    let reasons: Vec<(Perk, &str)> = fired.into_iter().filter_map(|k| Some((k, match k { Perk::Part(w) => w.name(), Perk::Quirk(k) => k.name(), Perk::Nature(n) => n.name(), _ => return None }))).collect();
    let wide = reasons.iter().map(|r| r.1.len() as f32 * 8.6 + 50.).fold(0., f32::max);
    let w = wide.max(lines.iter().map(|l| l.0 * l.2.len() as f32 * 0.53).fold(0., f32::max) + 26. + if fall.is_some() { 26. } else { 0. });
    let h = lines.iter().map(|l| l.0 * 1.12).sum::<f32>() + 8. + 29. * reasons.len() as f32;
    let place = |d: Vec2| Rect::from_center_size(vec2((at.x + d.x).clamp(w * 0.5 + 8., 1592. - w * 0.5), (at.y + d.y - h).max(112.) + h * 0.5), vec2(w, h) + 8.);
    let r = (0..7 * 3).map(|i| place(vec2([0., 20., -20., 40., -40., 60., -60.][i % 7], [0., -16., -32.][i / 7]))).min_by(|a, b| {
        let cost = |r: &Rect| overlap(r, boxes) * 25. + r.center().distance_squared(place(Vec2::ZERO).center());
        cost(a).total_cmp(&cost(b))
    }).unwrap();
    let (x, top) = (r.center().x, r.min.y + 4.);
    p.rect(x, top + h * 0.5, w + 7., h + 7., 0x04090d, 0.9);
    p.rect(x, top + h * 0.5, w + 3., h + 3., col, 1.);
    p.rect(x, top + h * 0.5, w, h, if sure { col } else { 0x0b161c }, 1.);
    let mut y = top + 4.;
    for (i, (px, c, text)) in lines.iter().enumerate() {
        y += px * 1.12;
        let kills = fall.is_some() && i == if sure { 0 } else { 1 };
        if kills { p.glyph(Icon::Skull, x - text.len() as f32 * px * 0.27 - 6., y - px * 0.56, px * 1.15, px * 1.15, *c, 1.) }
        p.cap(x + if kills { px * 0.5 } else { 0. }, y - px * 0.6, *px, *c, text);
    }
    for (k, name) in reasons {
        let left = x - name.len() as f32 * 4.3;
        match k { Perk::Part(w) => part_pic(p, w, left - 8., y + 13., 32.), Perk::Quirk(k) => p.pic(&icon::quirk(k), left - 8., y + 13., 24., 24., WHITE, 1.), Perk::Nature(n) => p.pic(&icon::nature(n), left - 8., y + 13., 24., 24., WHITE, 1.), _ => {} }
        p.text(left + 11., y + 13., 16., if sure { 0x2a1204 } else { BONE }, 1., 1, -1, name);
        y += 29.;
    }
    Some(r)
}

/// Everybody whom your click moves, as ghosts where they end up, and what fires on the way.
pub(super) fn after(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, q: &Plan) {
    let Act::Do(to, _) = q.act;
    let me = f.who_acts();
    for u in &q.then.units {
        let (Some(was), Some(a)) = (f.find(u.id), s.actor(u.id)) else { continue };
        let from = if Some(u.id) == me { to } else { was.at };
        if !was.up || u.at == was.at || g.carried == Some(u.id) { continue }
        let (x, y) = (spot(from), spot(u.at));
        let col = if u.man() { TEAL } else { GOLD };
        if from != u.at {
            p.lie = Lie::Ground;
            p.pic("gen/hex", y.x, y.y, HEX.x * 0.96, HEX.y * 0.96, col, 0.2);
            p.pic("gen/ring", y.x, y.y, HEX.x, HEX.y, col, 1.);
            p.line(x, y, 6., col, 0.75);
            wedge(p, x.lerp(y, 0.6), 44., y - x, col, 1.);
        }
        p.lie = Lie::Foot(y);
        if u.up || f.board.tile(u.at).stands() {
            let ghost = Puppet { x: y.x, y: y.y + 24., fade: 0.62, light: Vec3::ONE, glow: (if Some(u.id) == me { BONE } else { col }, 0.9), ..puppet(a, g, p.art) };
            dressed(p, &ghost, &a.kind);
        }
    }
    // What the walk costs.
    if let Some((id, a)) = me.and_then(|id| Some((id, s.actor(id)?))).filter(|_| q.sight.toll > 0) {
        let c = spot(q.then.find(id).map_or(to, |u| u.at));
        p.lie = Lie::Foot(c);
        p.loud(c.x, c.y + 4. - tall(a, p.art) * crown(&a.kind), 34., CORAL, 1., format!("-{}", q.sight.toll));
    }
    p.lie = Lie::Ground;
}

#[cfg(test)]
mod tests {
    use super::*;
    use nights_rules::bot::*;
    /// Every field in which one of yours could act, in so many expeditions of the bot.
    fn fields(seeds: std::ops::Range<u64>, mut look: impl FnMut(&Fight)) {
        for seed in seeds {
            let (mut run, mut dice) = (Run::new(seed), Dice(seed));
            let _ = CAREFUL.expedition(&mut run, &mut dice, |r, _| if let Some(f) = r.fight().filter(|f| matches!(f.next(), Next::You(_))) { look(f) });
        }
    }
    /// The page as it is after half a second: every thread that isn't only a wish ends on whoever is hit first, and there is one for each deed.
    #[test]
    fn a_thread_ends_on_whoever_is_hit_first() {
        let (mut fights, mut kin, mut last, mut memory, mut now) = (0, 0, 99, Memory::default(), 0.);
        fields(0..70, |f| {
            fights += (f.round < last) as i32;
            last = f.round;
            // The next field comes while the threads of the last one still hang there.
            let all = omens(f);
            for _ in 0..40 { now += 1. / 60.; memory.follow(f, &all, now) }
            let hits: Vec<(u32, u32)> = all.iter().filter_map(|n| Some((n.id, n.hits.first()?.0))).collect();
            let who = |at: Vec2| hex_at(at).and_then(|h| f.on(h)).map(|u| u.id);
            let ends: Vec<(u32, u32)> = memory.threads.iter().filter(|t| t.says != Says::Wanted).map(|t| (who(t.from).unwrap(), who(t.to).unwrap())).collect();
            assert_eq!(ends, hits);
            kin += memory.threads.iter().filter(|t| t.says == Says::Kin).count();
        });
        assert!(fights >= 200 && kin > 100, "{fights} fights, {kin} threads to their own kind");
    }
    /// Yours stay and the beasts have their turn: nobody loses more than the number over them says, but for a critical hit, and whoever comes to 0 HP had the broken heart.
    #[test]
    fn nobody_loses_more_than_the_number_says() {
        // How often it was right and wrong for yours, for their own kind, and for the heart.
        let mut seen = [[0; 2]; 3];
        fields(0..40, |f| {
            let mut g = f.clone();
            let round = g.round;
            while g.round == round && let Next::You(id) = g.next() { let at = g.find(id).unwrap().at; g.act(Act::Do(at, None)).unwrap(); }
            let all = omens(f);
            let mut signs = all.iter().filter(|n| matches!(n.does, Does::Hits { .. } | Does::Comes | Does::Runs));
            let mut lost = std::collections::BTreeMap::new();
            while g.round == round && let Next::Other(id) = g.next() {
                let ev = g.step();
                let Some(n) = signs.next().filter(|n| n.id == id) else { return };
                let did = ev.iter().find_map(|e| if let Event::Cast(who, d, _) = e && *who == id { Some(*d) } else { None });
                // From here on it is another round than the one the signs told of.
                let other = ev.iter().any(|e| matches!(e, Event::Hurt { crit: true, id, .. } if *id >= FOLK) || matches!(e, Event::Breaks(_) | Event::Rises(_) | Event::Changes(..) | Event::Runs(_) | Event::Down(_)));
                if other || matches!(&n.does, Does::Hits { deed, .. } if did != Some(*deed)) { return }
                let turn = |e: &&Event| !matches!(e, Event::Turn(_) | Event::Round(_));
                for &(v, most) in n.hits.iter().filter(|h| h.1 > 0) {
                    let real: i32 = ev.iter().take_while(turn).filter_map(|e| if let Event::Hurt { id, much, .. } = e && *id == v { Some(*much) } else { None }).sum();
                    if real > 0 { seen[(v < FOLK) as usize][(real > most) as usize] += 1 }
                }
                for e in ev.iter().take_while(turn) { if let Event::Hurt { id, left: 0, .. } = e && f.find(*id).is_some_and(|u| u.hp > 0) && *id >= FOLK { lost.insert(*id, ()); } }
            }
            for id in lost.keys() { let sum: i32 = all.iter().flat_map(|n| &n.hits).filter(|h| h.0 == *id).map(|h| h.1).sum(); seen[2][(sum < f.find(*id).unwrap().hp) as usize] += 1 }
        });
        assert!(seen.iter().all(|[right, wrong]| *right > 50 && wrong * 50 < *right), "{seen:?}");
    }
    /// What a sign says to the mouse: whole sentences, and the ones a lesson leads to word for word.
    #[test]
    fn a_sign_speaks_in_whole_sentences() {
        let mut said = std::collections::BTreeSet::new();
        fields(0..12, |f| for n in omens(f) {
            let (who, v) = tale(f, &n);
            assert!(!who.is_empty() && v.ends_with('.') && !v.contains("..") && !v.contains("  ") && !v.contains(" the.") && v.len() < 330, "{who}: {v}");
            assert!(v.split(". ").all(|s| s.starts_with(|c: char| c.is_uppercase())), "{v}");
            if let Does::Hits { deed, .. } = n.does { said.insert(format!("{deed:?}")); }
        });
        assert!(said.len() >= 6, "{said:?}");
        let mut f = Lesson::Kin.steps().remove(0).board.unwrap();
        let says = |f: &Fight| { let all = omens(f); let n = all.iter().find(|n| f.find(n.id).unwrap().beast().unwrap().body == Body::Boar).unwrap(); tale(f, n) };
        assert_eq!(says(&f), ("The Boar".into(), "First to act. It reaches nobody, so it only comes closer.".into()));
        let Some((_, Some(to), _)) = Lesson::Kin.steps()[0].order else { panic!() };
        f = f.after(Act::Do(to, None), 0).unwrap();
        assert_eq!(says(&f), ("The Boar".into(), "First to act. Runs straight at Hazel and pushes. But the Toad stands in the way. The Toad loses up to 21 HP. Beasts hit each other three times as hard.".into()));
    }
    #[test]
    fn the_same_bite_twice_is_said_once() {
        let mut run = crate::home::ready(1);
        run.go();
        let f = run.fight().unwrap();
        let of = |man: bool| f.units.iter().find(|u| u.man() == man).unwrap();
        let (b, v) = (of(false), of(true));
        let bite = |on: u32| Omen { sign: Sign { id: b.id, order: 1, does: Does::Hits { on, hits: vec![v.id], deed: Deed::Bite, from: b.at, most: 5 }, pit: None }, hits: vec![(v.id, 5)] };
        assert_eq!(wish(f, &[bite(v.id), bite(v.id)], b.id), format!("Bites {} twice, up to 5 each.", name(f, v.id)));
        assert_eq!(wish(f, &[bite(b.id), bite(b.id)], b.id).lines().count(), 2);
    }
    /// Whenever a runner has its turn before anybody of yours, it is gone then exactly if its sign said so.
    #[test]
    fn a_runner_goes_when_its_sign_says_so() {
        let (mut gone, mut stayed) = (0, 0);
        for seed in 0..12 {
            let (mut run, mut dice) = (Run::new(seed), Dice(seed));
            let _ = CAREFUL.expedition(&mut run, &mut dice, |r, _| {
                let Some(f) = r.fight().filter(|f| matches!(f.next(), Next::You(_))) else { return };
                if f.hands().len() > 1 { return }
                let mut f = f.clone();
                let Ok(told) = f.act(Act::Do(f.find(f.who_acts().unwrap()).unwrap().at, None)) else { return };
                // What goes on right after nothing was done.
                let was = r.fight().unwrap();
                let turns: Vec<u32> = told.iter().filter_map(|e| if let Event::Turn(id) = e { Some(*id) } else { None }).collect();
                let Some(u) = turns.first().and_then(|&id| was.find(id)).filter(|u| u.runs.is_some()) else { return };
                let left = told.contains(&Event::Gone(u.id));
                assert_eq!(left, was.goes(u.id), "{u:?}");
                if left { gone += 1 } else { stayed += 1 }
            });
        }
        assert!(gone > 5 && stayed > 5, "{gone} went, {stayed} did not");
    }
}
