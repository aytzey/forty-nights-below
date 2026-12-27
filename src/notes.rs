//! Everything explains itself once, when it turns up for the first time: one slip a turn, the most important first. It goes with your next order and never comes back.
//! They lie over the page and take no click.
use crate::{battle::{TITLE, head, soil}, card::{called, low, states}, field::{far, spot, wedge}, game::*, kit::*, paint::*};
use nights_rules::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Note {
    Place, Strike, Sign, Half, Sew, Learn, Edge,
    /// A page by its place in `PAGES`, a state by its place in `card::states`, a tile by its number, fire as 0.
    Page(u8), Body(Body), Trick(Trick), Soil(u8), State(u8), Gift(Gift), Wild(Wild),
}
use Note::{Edge, Half, Learn, Page as Leaf, Place, Sew, Sign, State, Strike};
const PAGES: [(&str, &str); 5] = [
    ("The village", "Click the three who go down tonight, then Go down. Lay the mouse on somebody to read everything about them. When the Elder falls, you can mend a ruin here."),
    ("Which way", "You can only go through one door. What waits behind it stands on it. The beasts behind the other one grow."),
    ("Something strange", "Only one of you can touch it. What it would do to each of them stands under their name, and that is certain. You can also leave it."),
    ("The night", "Now the wood has its turn. The beasts that got away learn from what hurt them most, and all of them get older. Click to go on."),
    ("The end of an expedition", "Your people keep their parts and skills. Whoever stays at home next time heals a wound. The wood stays the same."),
];
/// Seconds one has to be up before it counts as read.
const READ: f32 = 1.2;
impl Note {
    /// Its bit, in `Save::learnt` for the first eight and in `Save::known` for the others. Saved: never move one. 3 was once a slip of its own.
    fn bit(self) -> u32 {
        match self {
            Place => 0, Strike => 1, Sign => 2, Half => 4, Sew => 5, Learn => 6, Edge => 7,
            Leaf(n) => 8 + n as u32, Note::Body(b) => 16 + b as u32, Note::Trick(t) => 22 + t as u32, Note::Soil(n) => 28 + n as u32,
            State(n) => 34 + n as u32, Note::Gift(g) => 46 + g as u32, Note::Wild(w) => 52 + w as u32,
        }
    }
    pub fn known(self, s: &Save) -> bool {
        (if self.bit() < 8 { s.learnt } else { s.known }) >> self.bit() & 1 == 1
    }
    fn mark(self, s: &mut Save) {
        *if self.bit() < 8 { &mut s.learnt } else { &mut s.known } |= 1 << self.bit();
    }
    /// What it is called and what it says. `f` and `who`: the fight, and whoever it hangs on.
    fn says(self, on: Option<(&Fight, &Figure)>) -> (String, String) {
        let (a, b) = match self {
            Place => ("Before it begins", "Drag your three where you want them. The threads show who goes for whom."),
            Strike => ("Your turn", "Click one of yours, then a beast. Click the ground first to choose where to stand."),
            Sign => ("What it is about to do", "The number says when, the picture what, and the last number how hard. A trick hits whatever stands in its way, its own kind too."),
            Half => ("Half its HP", "Now a beast runs, or something wild grows on it. If it gets away, it learns from what hurt it most."),
            Sew => ("A part", "Click a part, then somebody to wear it. It stays on for good."),
            Learn => ("The fire", "One of the three learns one skill here, for good. Then the wood has its night."),
            Edge => return ("On the Edge".into(), format!("0 HP isn't the end. They still act, but every hit now brings them down {}.", often(DEATH))),
            Leaf(n) => PAGES[n as usize],
            Note::Body(b) => return (format!("The {}", b.name()), format!("{}. {}.", b.wants(), b.gift().text())),
            Note::Trick(t) => { let b = TRICKS.iter().position(|o| *o == t).map(|i| BODIES[i]).unwrap_or(Body::Fox); return (format!("The {} and its {}", b.name(), t.name()), format!("Grown ones can do this. {}. {}.", t.text(), b.against())) }
            Note::Soil(n) => return soil(TILES[n as usize], (n == 0) as u8).map(|(a, b)| (a.into(), b)).unwrap_or_default(),
            State(n) => {
                let Some((f, u)) = on else { return default() };
                return states(f, u).into_iter().find(|s| s.0 == n).map(|(_, (_, name, text))| (format!("{}: {}", called(&u.kind, u.role), low(name)), format!("{text}."))).unwrap_or_default()
            }
            Note::Gift(g) => return (format!("It has learnt: {}", g.name()), format!("It learnt this from {}. {}.", WAYS.iter().find(|w| w.answer() == g).map_or(String::new(), |w| low(w.name())), g.text())),
            Note::Wild(w) => return (w.name().into(), format!("This has grown on it at half its HP. {}.", w.text())),
        };
        (a.into(), b.into())
    }
}
/// Fire has no tile of its own, so it has the place of the bare ground.
const TILES: [Tile; 6] = [Tile::Ground, Tile::Thorn, Tile::Water, Tile::Pit, Tile::Ice, Tile::Rock];

/// A slip: what it is about, where that is on the page if anywhere, and what it says.
pub struct Slip {
    pub note: Note,
    at: Option<Vec2>,
    /// Its name and its words.
    pub says: (String, String),
}
/// What there is to learn here and now.
pub fn now(g: &Game, art: &Art) -> Option<Slip> {
    let run = g.run().filter(|_| g.page == Page::Run && g.menu.is_none() && g.refusal.is_none() && g.lesson.is_none() && g.waits().is_none() && !g.taught)?;
    let button = |c: fn(&Cmd) -> bool| g.spots.iter().find(|s| c(&s.1)).map(|s| vec2(s.0.center().x, s.0.min.y));
    let new = |n: Note| !n.known(&g.save);
    let page = |n: Note, at: Option<Vec2>| new(n).then(|| Slip { note: n, at, says: n.says(None) });
    match &run.stage {
        Stage::Fight(f) => {
            // Whoever has the mouse on somebody reads their card.
            let busy = g.over.is_some_and(|h| f.on(h).is_some()) || !g.idle() && (!g.placing() || g.t < TITLE || g.carried.is_some());
            if busy { None } else { fight(g, f, art) }
        }
        // With a part in your hand its name and what it does stand there.
        Stage::Spoils { .. } if g.t > 1. && g.held.is_none() => button(|c| matches!(c, Cmd::Take(_))).and_then(|at| page(Sew, Some(at))),
        Stage::Camp if g.t > 1. => button(|c| matches!(c, Cmd::Learn(..))).and_then(|at| page(Learn, Some(at - vec2(0., 36.)))),
        // The card of whoever is under the mouse needs the same corner.
        Stage::Home if !matches!(g.hot, Some(Cmd::Choose(_) | Cmd::No(_))) => page(Leaf(0), None),
        Stage::Path => page(Leaf(1), None),
        Stage::Strange(_) => page(Leaf(2), None),
        Stage::Night(_) => page(Leaf(3), None),
        Stage::End(_) => page(Leaf(4), None),
        _ => None,
    }
}
/// First what to do, then what is about to go wrong, then who and what is there.
fn fight(g: &Game, f: &Fight, art: &Art) -> Option<Slip> {
    let (s, new) = (g.show.as_ref()?, |n: Note| !n.known(&g.save));
    // Above the sign of a beast, or right over the head of one of yours.
    let over = |u: &Figure| s.actor(u.id).map(|a| { let (at, k) = head(s, a, art); at - vec2(0., if u.man() { 6. } else { 42. } * k) });
    let on = |n: Note, u: &Figure| Some(Slip { note: n, at: Some(over(u)?), says: n.says(Some((f, u))) });
    let beasts = || f.units.iter().filter(|u| u.up && !u.man());
    let yours = || f.units.iter().filter(|u| u.up && u.man());
    let hits = |u: &&Figure| g.signs.iter().any(|n| n.id == u.id && matches!(n.does, Does::Hits { .. }));
    if g.placing() {
        if new(Place) { return yours().rfind(|u| !u.is(Quirk::Sleepwalker)).and_then(|u| on(Place, u)) }
    } else {
        let (me, aims) = (g.me()?, g.aims(0));
        if new(Strike) && let Some(u) = beasts().filter(|u| aims.contains(&u.at)).min_by_key(|u| (u.at.dist(me.at), -u.at.1)) { return on(Strike, u) }
        if new(Edge) && let Some(u) = yours().find(|u| u.hp <= 0) { return on(Edge, u) }
        if new(Half) && let Some(u) = beasts().find(|u| u.asked || u.runs.is_some()) { return on(Half, u) }
        if new(Sign) && let Some(u) = beasts().find(hits) { return on(Sign, u) }
    }
    for u in yours().chain(beasts()) { for (n, _) in states(f, u) { if new(State(n)) { return on(State(n), u) } } }
    let trick = |u: &Figure| g.signs.iter().find_map(|n| match n.does { Does::Hits { deed: Deed::Trick(t), .. } if n.id == u.id && new(Note::Trick(t)) => Some(Note::Trick(t)), _ => None });
    for u in beasts() { if let Some(n) = trick(u) { return on(n, u) } }
    for (u, b) in beasts().filter_map(|u| Some((u, u.beast()?))) {
        if let Some(n) = b.wild.map(Note::Wild).filter(|n| new(*n)) { return on(n, u) }
        if let Some(n) = b.gift.filter(|g| *g != b.body.gift()).map(Note::Gift).filter(|n| new(*n)) { return on(n, u) }
    }
    if let Some(u) = beasts().find(|u| u.beast().is_some_and(|b| new(Note::Body(b.body)))) { return on(Note::Body(u.beast()?.body), u) }
    let (h, n) = Hex::all().filter_map(|h| Some((h, if f.fire[h.idx()] > 0 { 0 } else { TILES[1..].iter().position(|t| *t == f.board.tile(h))? as u8 + 1 }))).find(|x| f.on(x.0).is_none() && new(Note::Soil(x.1)))?;
    Some(Slip { note: Note::Soil(n), at: Some(far(spot(h)).0 - vec2(0., 20.)), says: Note::Soil(n).says(None) })
}
/// What you do shows what you know. A slip that only tells you something is read when you go on.
pub fn learn(g: &mut Game, c: Cmd) {
    if g.lesson.is_some() { return }
    let did = match c { Cmd::Order(Act::Do(_, Some(_))) => Some(Strike), Cmd::Begin | Cmd::Place(..) => Some(Place), Cmd::Learn(..) => Some(Learn), Cmd::Sew(_) => Some(Sew), _ => None };
    let on = matches!(c, Cmd::Pick(_) | Cmd::Order(_) | Cmd::Done | Cmd::Place(..) | Cmd::Begin | Cmd::Next | Cmd::Door(_) | Cmd::Touch(_) | Cmd::Pass);
    let read = g.noted.filter(|n| on && n.1 > READ && n.0 != Strike).map(|n| n.0);
    for n in [did, read].into_iter().flatten().filter(|n| !n.known(&g.save)).collect::<Vec<_>>() {
        // One a turn is enough, but whoever only looks at another of theirs goes on reading.
        g.taught |= !matches!(c, Cmd::Pick(_));
        n.mark(&mut g.save);
    }
}
/// Whoever has played this lesson has seen these.
pub fn drilled(s: &mut Save, l: Lesson) {
    let all: &[Note] = match l {
        Lesson::Turn => &[Strike],
        Lesson::Signs => &[Sign],
        Lesson::Ground => &[Note::Soil(1)],
        Lesson::Kin => &[Note::Trick(Trick::Charge)],
        // Asleep, in the water, pinned.
        Lesson::Thrice => &[State(1), State(2), State(4)],
        Lesson::Half => &[Half],
        Lesson::Edge => &[Edge],
    };
    for n in all { n.mark(s) }
}
/// A slip beside what it is about, where it hides nobody. `t` seconds old. One about the whole page lies in its corner.
pub fn draw(p: &mut Canvas, g: &Game, slip: &Slip, t: f32) {
    let (title, text) = &slip.says;
    let lines = even(text, 40);
    let w = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0).max(title.chars().count()) as f32 * 10. + 44.;
    let h = 26. * lines.len() as f32 + 50.;
    let size = vec2(w, h);
    let c = match slip.at {
        // Over the line under the title, however long that is.
        None => vec2(12., 4.) + size * 0.5,
        Some(at) => {
            let mut bodies: Vec<Rect> = g.show.iter().flat_map(|s| s.units.iter().filter(|a| a.stands()).map(|a| {
                let ((top, k), foot) = (head(s, a, p.art), far(a.at).0);
                Rect { min: vec2(top.x - 56. * k, top.y - 50. * k), max: vec2(top.x + 56. * k, foot.y + 64.) }
            })).collect();
            // Whoever comes back is announced here.
            bodies.push(Rect::new(520., 120., 1080., 240.));
            let (low, high) = if g.show.is_some() { (112., 780.) } else { (14., 880.) };
            let cost = |c: Vec2| {
                let r = Rect::from_center_size(c, size + 12.);
                let gap = (at - c).abs() - size * 0.5;
                // Never on what it is about, and rather above it than beside it.
                bodies.iter().map(|b| r.intersect(*b)).filter(|b| !b.is_empty()).map(|b| b.size().element_product()).sum::<f32>()
                    + if gap.max_element() < 24. { 9999. } else { 0. } + gap.max(Vec2::ZERO).length() + 0.2 * (at.x - c.x).abs() + if c.y > at.y { 60. } else { 0. }
            };
            let fit = |v: Vec2| vec2(v.x.clamp(w * 0.5 + 12., 1588. - w * 0.5), v.y.clamp(low + h * 0.5, high - h * 0.5));
            let all = (0..17 * 13).map(|i| fit(at + vec2((i % 17) as f32 * 70. - 560., (i / 17) as f32 * 50. - 300. - h * 0.5)));
            all.min_by(|a, b| cost(*a).total_cmp(&cost(*b))).unwrap()
        }
    };
    let a = ease(t / 0.3);
    p.pic("gen/glow", c.x, c.y, w * 1.5, h * 2.2, INK, 0.6 * a);
    if a > 0.5 { p.slab(c.x, c.y, w, h) }
    if let Some(at) = slip.at {
        // From its nearest edge to what it is about.
        let way = (at - at.clamp(c - size * 0.5, c + size * 0.5)).normalize_or(Vec2::Y);
        wedge(p, at - way * (18. - 5. * (p.now * 3.4).sin()), 34., way, GOLD, a);
    }
    p.text(c.x, c.y - h * 0.5 + 22., 20., GOLD, a, 1, 0, title);
    for (i, l) in lines.iter().enumerate() { p.text(c.x, c.y - h * 0.5 + 50. + 26. * i as f32, 19., BONE, a, 0, 0, l) }
}

#[cfg(test)]
#[test]
fn every_slip_has_a_bit_of_its_own_and_something_to_say() {
    let mut all = vec![Place, Strike, Sign, Half, Sew, Learn, Edge];
    all.extend((0..PAGES.len() as u8).map(Leaf));
    all.extend(BODIES.iter().map(|b| Note::Body(*b)));
    all.extend(TRICKS.iter().map(|t| Note::Trick(*t)));
    all.extend((0..TILES.len() as u8).map(Note::Soil));
    all.extend(GIFTS.iter().map(|g| Note::Gift(*g)));
    all.extend(WILDS.iter().map(|w| Note::Wild(*w)));
    for n in &all {
        let (name, text) = n.says(None);
        assert!(!name.is_empty() && text.ends_with('.') && !text.contains("..") && even(&text, 40).len() <= 5, "{n:?}: {name}, {text}");
    }
    // The states say what the card says, and need somebody who has one.
    all.extend((0..12).map(State));
    let bits: std::collections::BTreeSet<u32> = all.iter().map(|n| n.bit()).collect();
    assert!(bits.len() == all.len() && bits.last() < Some(&64));
}
