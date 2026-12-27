//! Whole expeditions through the pages, as somebody at the mouse would play them.
use crate::{battle::head, field::{far, spot}, game::*, hand::Hand, notes::{self, Note}, kit::*, paint::Art, sound};
use nights_rules::*;
use std::{collections::BTreeSet, path::PathBuf};

/// A game of its own, with ears, and nobody to look at it.
struct Table {
    dir: PathBuf,
    g: Game,
    art: Art,
    ear: sound::Ear,
    /// Wide paintings that a page needed and nobody had begun to read while the page before was up.
    late: Vec<String>,
}
impl Drop for Table {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}
impl Table {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("nights-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut art = Art::new();
        // Paintings by name and size only: nobody listens to the threads that read them, so they stop.
        art.ready = std::sync::mpsc::channel().1;
        Self { g: Game::open(dir.join("nights-18.json")), dir, art, ear: sound::Ear::new(), late: vec![] }
    }
    /// The same, on the first page of an expedition.
    fn sent(name: &str, seed: u64) -> Self {
        let mut t = Self::new(name);
        t.g.save.run = Some(crate::home::ready(seed));
        t.g.save.learnt |= TAUGHT;
        t.g.command(Cmd::Home);
        t.g.command(Cmd::Resume);
        t
    }
    fn look(&mut self, h: &Input) {
        self.art.letters.tidy();
        let known = self.art.count();
        let s = frame(&mut self.g, &mut self.art, h);
        let (art, page) = (&self.art, self.page());
        self.late.extend(s.pieces.iter().filter(|p| p.image >= known).map(|p| art.name(p.image)).filter(|n| n.starts_with("fields/") || n.contains("-plate")).map(|n| format!("{n} on {page}")));
        assert!(s.corners.iter().all(|c| c.at.iter().all(|v| v.is_finite())), "something is drawn nowhere on {}", self.page());
        sound::play(&mut self.g, &mut self.ear, h.dt);
        (self.art.made, self.art.gone) = (vec![], vec![]);
        self.art.letters.patches.clear();
        assert!(self.art.lost.is_empty() && self.ear.lost.is_empty(), "no painting {:?}, no sound {:?} on {}", self.art.lost, self.ear.lost, self.page());
    }
    fn wait(&mut self, seconds: f32) {
        for _ in 0..(seconds / 0.08).ceil() as usize { self.look(&hands()) }
    }
    /// Until the board asks for an order. Says how many looks that took.
    fn rest(&mut self) -> usize {
        for n in 0..4000 {
            if self.g.idle() && self.g.veil == 0. { return n }
            self.look(&hands());
        }
        panic!("the board never comes to rest");
    }
    fn board(&mut self) -> &mut Fight {
        let Some(Stage::Fight(f)) = self.g.save.run.as_mut().map(|r| &mut r.stage) else { panic!("no fight") };
        f
    }
    /// A free hex that whoever's turn it is can walk to, and where it is on the page.
    fn way(&mut self) -> (Hex, [f32; 2]) {
        for h in Hex::all() {
            let at = far(spot(h)).0.into();
            self.look(&point(at));
            if self.g.hot == Some(Cmd::Stand(h)) && self.g.fight().unwrap().on(h).is_none() { return (h, at) }
        }
        panic!("nowhere to go");
    }
    /// Where on the page this can be clicked.
    fn spot(&self, c: Cmd) -> [f32; 2] {
        self.g.spots.iter().find(|s| s.1 == c).unwrap_or_else(|| panic!("no {c:?} on {}", self.page())).0.center().into()
    }
    fn page(&self) -> &'static str {
        match self.g.run().filter(|_| self.g.page == Page::Run).map(|r| &r.stage) {
            None => "title",
            Some(Stage::Home) => "home",
            Some(Stage::Path) => "path",
            Some(Stage::Fight(_)) => "fight",
            Some(Stage::Spoils { .. }) => "spoils",
            Some(Stage::Strange(_)) => "strange",
            Some(Stage::Camp) => "camp",
            Some(Stage::Night(_)) => "night",
            Some(Stage::End(_)) => "end",
            Some(Stage::Spring(_)) => "spring",
        }
    }
    fn state(&self) -> String {
        serde_json::to_string(&self.g.run()).unwrap()
    }
    /// What is written where it can't be read: beside the page, over the edge of its card, or on other words.
    fn smudges(&self) -> Vec<String> {
        let (words, mut bad) = (&self.g.words, vec![]);
        // Over a board numbers pass each other all the time.
        let still = self.page() != "fight";
        for (i, (r, w)) in words.iter().enumerate().filter(|w| !w.1.1.trim().is_empty()) {
            if r.min.x < 4. || r.max.x > 1596. || r.min.y < 2. || r.max.y > 898. { bad.push(format!("{w:?} leaves the page")) }
            // The smallest card it lies on. A card that came later lies over the word. The low ones are signs on the board, and a slip may lie over those.
            let card = self.g.cards.iter().filter(|c| c.1.height() > 45. && c.0 <= i && c.1.contains(r.center())).map(|c| c.1).min_by(|a, b| a.size().element_product().total_cmp(&b.size().element_product()));
            if card.is_some_and(|c| r.min.x < c.min.x + 6. || r.max.x > c.max.x - 6.) { bad.push(format!("{w:?} is wider than its card")) }
            for (o, v) in &words[i + 1..] {
                let both = r.intersect(*o);
                if still && w != v && !both.is_empty() && both.width() > 6. && both.height() > 5. { bad.push(format!("{w:?} lies on {v:?}")) }
            }
        }
        bad
    }
}
fn hands() -> Input {
    Input { dt: 0.08, size: [1600., 900.], mouse: [-9999.; 2], focused: true, ..Default::default() }
}
fn point(mouse: [f32; 2]) -> Input {
    Input { mouse, ..hands() }
}
fn click(mouse: [f32; 2]) -> Input {
    Input { left_hit: true, ..point(mouse) }
}
fn press(k: KeyCode) -> Input {
    Input { hit: 1 << k as u32, ..hands() }
}

/// Careful hands play a few expeditions in one wood, one after the other, with nothing but the mouse. Every page is stored, read again and looked at.
#[test]
fn whole_expeditions_by_clicking_what_is_on_the_page() {
    expeditions(0..2, 2);
}
#[test]
fn slow_many_expeditions_by_clicking() {
    expeditions(3..11, 4);
}
fn expeditions(seeds: std::ops::Range<u64>, trips: u32) {
    let seen: BTreeSet<&str> = std::thread::scope(|s| {
        let all: Vec<_> = seeds.map(|seed| s.spawn(move || {
            let mut t = Table::sent(&format!("whole-{seed}"), seed);
            let (mut hand, mut seen, mut last) = (Hand::new(seed), BTreeSet::new(), String::new());
            let mut h = hands();
            for n in 0.. {
                assert!(n < 60_000, "stuck on {}", t.page());
                if t.g.t > 0.5 { hand.play(&t.g, &mut h); }
                // Every other table holds the button down while the others act.
                h.left = seed % 2 == 1 && !t.g.idle();
                assert_eq!(h.hit, 0, "that was a key");
                let stood = |t: &Table| t.g.fight().filter(|_| t.g.placing()).map(|f| f.units.iter().map(|u| u.at).collect::<Vec<_>>());
                let was = stood(&t);
                t.look(&h);
                if was.is_some() && stood(&t).is_some_and(|now| Some(now) != was) { seen.insert("somebody was placed"); }
                // The first page of all had nothing before it.
                if n == 0 { t.late.clear() }
                if t.g.run().unwrap().trip > trips { break }
                let here = format!("{}-{}-{}", t.page(), t.g.run().unwrap().trip, t.g.run().unwrap().layer);
                let calm = t.page() != "fight" || t.g.idle();
                if here == last || !calm || t.g.veil > 0. { continue }
                last = here;
                seen.insert(t.page());
                assert!(t.late.is_empty(), "seed {seed}: {:?}", t.late);
                // Out to the title and in again, from the disk.
                let (page, state) = (t.page(), t.state());
                // The night plays its five moments first.
                t.wait(if page == "night" { 25. } else { 5. });
                assert!(!t.g.words.is_empty(), "nothing to read on {page}");
                assert!(t.smudges().is_empty(), "{page}, seed {seed}: {:#?}", t.smudges());
                assert!(t.state() == state, "{page} goes on by itself");
                t.g = Game::open(t.dir.join("nights-18.json"));
                hand.drop();
                assert!(t.state() == state, "{page} is not what was stored");
                t.wait(1.);
                let at = t.spot(Cmd::Resume);
                t.look(&point(at));
                t.look(&click(at));
                t.wait(1.);
                assert!(t.page() == page && t.state() == state, "{page} opens again as {}", t.page());
                for i in 0..12 { t.look(&Input { mouse: [(i * 397 % 1600) as f32, (i * 211 % 900) as f32], ..hands() }) }
            }
            seen
        })).collect();
        all.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    assert_eq!(seen.len(), 9, "something was never seen: {seen:?}");
}
/// The first evening of somebody who reads everything: the title, three pictures, the stairs, and every sign once.
#[test]
fn the_first_evening() {
    let mut t = Table::new("first");
    t.wait(1.);
    t.look(&press(KeyCode::Enter));
    for i in 0..3 {
        assert_eq!(t.g.page, Page::Story(i));
        t.wait(2.);
        assert!(t.g.words.len() > 2 && t.smudges().is_empty(), "{:?}", t.smudges());
        t.look(&press(KeyCode::Space));
    }
    // Then the lessons, and whoever has had enough of them goes on.
    assert!(t.g.lesson.is_some());
    t.wait(1.);
    t.look(&click(t.spot(Cmd::Skip)));
    assert!(t.g.lesson.is_none() && t.page() == "home");
    t.g.save.run = Some(Run::new(3));
    let (mut hand, mut h, mut told) = (Hand::new(2), hands(), vec![]);
    let (mut looks, mut quiet) = (0, 0);
    while t.g.run().unwrap().trip < 2 {
        looks += 1;
        // Whoever has just put somebody down looks up before they go on.
        quiet = if t.g.noted.is_none() { quiet + 1 } else { 0 };
        assert!(looks < 40000, "stuck on {} with {:?} after {told:?}", t.page(), t.g.noted);
        if t.g.t > 2.8 && (t.g.carried.is_some() || t.g.noted.map_or(quiet > 3, |n| n.1 > 1.5)) { hand.play(&t.g, &mut h); } else { h = hands() }
        t.look(&h);
        // A slip in a fight hides nobody's face, and nobody has their HP under it.
        if let Some(s) = t.g.show.as_ref().filter(|s| !s.busy()) && let Some(slip) = notes::now(&t.g, &t.art) && let Some((name, _)) = t.g.words.iter().find(|w| w.1 == slip.says.0) && let Some(card) = t.g.cards.iter().map(|c| c.1).find(|c| c.contains(name.center())) {
            for a in s.units.iter().filter(|a| a.stands()) {
                let face = head(s, a, &t.art).0 + vec2(0., 14.);
                assert!(!card.contains(face) && !card.contains(far(a.at).0 + vec2(0., 40.)), "{:?} hides somebody", slip.says);
            }
        }
        let Some((n, _)) = t.g.noted.filter(|n| told.last() != Some(&n.0)) else { continue };
        assert!(!told.contains(&n), "{n:?} twice: {told:?}");
        told.push(n);
    }
    let all = |n: &[Note]| n.iter().all(|n| told.contains(n));
    assert!(told[0] == Note::Page(0) && all(&[Note::Place, Note::Strike, Note::Sign, Note::Half, Note::Sew, Note::Learn, Note::Edge, Note::Page(1), Note::Page(3), Note::Page(4)]) && told.len() > 25, "{} {told:?}", told.len());
    // Whoever knows the story goes straight to the stairs.
    t.g.command(Cmd::Home);
    t.g.command(Cmd::New);
    t.g.command(Cmd::New);
    assert_eq!(t.page(), "home");
}
/// The seven lessons, by nothing but clicks on what the pointer lies on. Whatever is in the save stays as it is.
#[test]
fn every_lesson_ends_by_clicking_what_it_points_at() {
    let mut t = Table::new("lessons");
    t.g.command(Cmd::New);
    t.g.command(Cmd::Skip);
    let state = |t: &Table| serde_json::to_string(&t.g.save.run).unwrap();
    let (was, mut hand, mut h, mut seen, mut text) = (state(&t), Hand::new(1), hands(), BTreeSet::new(), BTreeSet::new());
    for n in 0.. {
        assert!(n < 9000, "stuck in {seen:?}");
        let Some(l) = &t.g.lesson else { break };
        seen.insert(l.n);
        // The name of a trick leaves over the top of the page.
        let rests = t.g.veil == 0. && (t.g.idle() || l.waits()) && t.g.show.as_ref().is_none_or(|s| s.stamp.is_none());
        if rests && l.want(&t.g).is_none() { assert!(t.g.show.as_ref().unwrap().busy(), "nothing to click in lesson {}", l.n) }
        if rests { text.extend(t.smudges()) }
        hand.play(&t.g, &mut h);
        t.look(&h);
        assert!(t.g.refusal.is_none(), "{:?}", t.g.refusal);
    }
    assert!(text.is_empty(), "{text:#?}");
    assert_eq!((seen.len(), t.page(), state(&t)), (LESSONS.len(), "home", was));
    // They come by themselves only once.
    t.g.command(Cmd::Home);
    t.g.command(Cmd::Resume);
    assert!(t.g.lesson.is_none() && t.g.save.learnt & TAUGHT != 0);
}
/// Doing nothing is never what a lesson asked for. She says so, and the board is as it was.
#[test]
fn a_wrong_move_sets_the_board_up_again() {
    let board = |t: &Table| serde_json::to_string(t.g.fight().unwrap()).unwrap();
    for (n, l) in LESSONS.iter().enumerate() {
        let mut t = Table::new(&format!("wrong-{n}"));
        t.g.command(Cmd::Teach(n));
        for s in l.steps() {
            t.rest();
            if s.order.is_some() {
                let was = board(&t);
                t.g.command(Cmd::Done);
                assert!(board(&t) != was);
                t.rest();
                assert!(board(&t) == was, "{l:?}: the board is another one");
                assert!(t.g.words.iter().any(|w| w.1.contains(s.no)), "{l:?}: nobody says {:?}", s.no);
            }
            let k = t.g.words.iter().map(|w| w.1.clone()).collect::<Vec<_>>();
            let (mut hand, mut h) = (Hand::new(1), hands());
            while !t.g.lesson.as_ref().unwrap().waits() { hand.play(&t.g, &mut h); t.look(&h); assert!(t.g.t < 60., "{l:?}: {k:?}") }
            t.g.command(Cmd::Next);
        }
        // Back to where it was asked for, by way of the others.
        assert_eq!(t.g.lesson.as_ref().map(|l| l.n), (n + 1 < LESSONS.len()).then_some(n + 1));
        if t.g.lesson.is_some() { t.g.command(Cmd::Skip) }
        assert_eq!((t.page(), t.g.save.run.is_none()), ("title", true));
    }
}
/// Hands without a head: they click anywhere and press anything.
#[test]
fn random_hands_never_break_it() {
    monkeys(1..4, 3000);
}
#[test]
fn slow_random_hands_for_long() {
    monkeys(4..12, 30_000);
}
fn monkeys(seeds: std::ops::Range<u64>, frames: usize) {
    std::thread::scope(|s| for seed in seeds {
        s.spawn(move || {
            let mut t = Table::new(&format!("monkey-{seed}"));
            let (mut dice, mut at, mut trip) = (Dice(seed), [0.; 2], 0);
            for _ in 0..frames {
                if dice.pick(3) == 0 { at = [dice.pick(1600) as f32, dice.pick(900) as f32] }
                let mut h = Input { mouse: at, ..hands() };
                match dice.pick(30) {
                    0..11 => h.left_hit = true,
                    11 => h.right_hit = true,
                    12 => h.look = true,
                    13 | 14 => h.hit = 1 << dice.pick(19),
                    15..19 => h.hit = 1 << KeyCode::Space as u32,
                    19 => h.left = true,
                    _ => {}
                }
                t.look(&h);
                t.g.quit = false;
                trip = trip.max(t.g.run().map_or(0, |r| r.trip));
            }
            assert!(!t.g.unsaved && trip as usize > frames / 15_000, "only {trip} expeditions");
        });
    });
}

/// The first fight, before it begins.
fn before(name: &str, seed: u64) -> Table {
    let mut t = Table::sent(name, seed);
    t.g.command(Cmd::Next);
    for _ in 0..200 {
        t.look(&hands());
        // Keys wait until there was something to see.
        if t.g.placing() && t.g.t > 1.5 { return t }
    }
    panic!("nobody asks who stands where");
}
/// Yours are dragged, or clicked and clicked again. The signs show what comes of it before they are let go.
#[test]
fn yours_stand_where_you_put_them() {
    let on = |h: Hex| -> [f32; 2] { far(spot(h)).0.into() };
    let mut t = before("place", 1);
    let men: Vec<u32> = t.board().units.iter().filter(|u| u.man()).map(|u| u.id).collect();
    for (id, h) in men.iter().zip([Hex(0, 0), Hex(1, 2), Hex(0, 3)]) {
        let u = t.board().units.iter_mut().find(|u| u.id == *id).unwrap();
        u.at = h;
        if let Kind::Person(p) = &mut u.kind { p.flaw = Quirk::TooTall }
    }
    t.board().board.tiles.fill(Tile::Ground);
    t.board().board.tiles[Hex(2, 0).idx()] = Tile::Rock;
    t.wait(1.);
    let all = |t: &Table| men.iter().map(|&id| t.g.fight().unwrap().find(id).unwrap().at).collect::<Vec<_>>();
    // Down on their chest, over there in steps, and up again.
    let drag = |t: &mut Table, from: Hex, to: [f32; 2]| {
        let from = [on(from)[0], on(from)[1] - 60.];
        t.look(&point(from));
        for k in [0., 0.3, 0.7, 1., 1.] { t.look(&Input { left: true, left_hit: k == 0., ..point([from[0] + (to[0] - from[0]) * k, from[1] + (to[1] - from[1]) * k]) }) }
        t.look(&point(to));
    };
    drag(&mut t, Hex(0, 0), on(Hex(2, 1)));
    assert_eq!(all(&t), [Hex(2, 1), Hex(1, 2), Hex(0, 3)]);
    // On a friend: they change places.
    drag(&mut t, Hex(0, 3), on(Hex(1, 2)));
    assert_eq!((all(&t), t.g.carried), (vec![Hex(2, 1), Hex(0, 3), Hex(1, 2)], None));
    // Beside the board nobody meant anything by it. A rock and the far side were meant, and are answered.
    for (to, blames) in [([800., 60.], false), (on(Hex(2, 0)), true), (on(Hex(4, 3)), true)] {
        t.g.refusal = None;
        drag(&mut t, Hex(2, 1), to);
        assert_eq!((all(&t), t.g.carried, t.g.refusal.is_some()), (vec![Hex(2, 1), Hex(0, 3), Hex(1, 2)], None, blames), "let go at {to:?}");
    }
    // Two clicks do the same, and between them everybody can see what would come of it.
    t.look(&point(on(Hex(2, 1))));
    t.look(&click(on(Hex(2, 1))));
    let mut then = t.g.fight().unwrap().clone();
    then.place(men[0], Hex(0, 1));
    for _ in 0..3 { t.look(&point(on(Hex(0, 1)))) }
    assert_eq!((t.g.carried, t.g.plan.as_ref().map(|p| &p.signs)), (Some(men[0]), Some(&crate::battle::omens(&then))));
    t.look(&Input { right_hit: true, ..point(on(Hex(0, 1))) });
    assert_eq!((t.g.carried, all(&t)[0]), (None, Hex(2, 1)), "a right click takes it back");
    for h in [Hex(2, 1), Hex(0, 1)] { t.look(&point(on(h))); t.look(&click(on(h))) }
    assert_eq!(all(&t)[0], Hex(0, 1));
    // Who sleepwalks can't be moved, and nobody can take their place.
    let Kind::Person(p) = &mut t.board().units.iter_mut().find(|u| u.id == men[1]).unwrap().kind else { unreachable!() };
    p.flaw = Quirk::Sleepwalker;
    for (from, to) in [(Hex(0, 3), Hex(0, 0)), (Hex(1, 2), Hex(0, 3))] {
        t.g.refusal = None;
        drag(&mut t, from, on(to));
        assert!(t.g.refusal.is_some() && all(&t) == [Hex(0, 1), Hex(0, 3), Hex(1, 2)], "{from:?} to {to:?}");
    }
    t.look(&press(KeyCode::Space));
    assert!(!t.g.placing() && t.g.fight().unwrap().round == 1);
}
/// What the page lights is what the rules allow.
#[test]
fn every_lit_hex_can_be_stood_on() {
    for seed in 0..30 {
        let t = before("lit", seed);
        let f = t.g.fight().unwrap();
        for u in f.units.iter().filter(|u| u.man() && !u.is(Quirk::Sleepwalker)) {
            for h in Hex::all() { assert_eq!(f.clone().place(u.id, h), t.g.may(h), "{h:?}, seed {seed}") }
        }
    }
}

/// Whoever is clicked and can still act is picked, whatever was in mind before. A skill for friends has to be chosen first, and asks: that click may have been meant to pick them.
#[test]
fn a_click_on_a_friend_never_costs_a_turn() {
    let on = |h: Hex| -> [f32; 2] { far(spot(h)).0.into() };
    let mut t = before("pick", 1);
    t.look(&press(KeyCode::Space));
    t.rest();
    let men = t.g.fight().unwrap().hands();
    let f = t.board();
    f.board.tiles.fill(Tile::Ground);
    for (id, h) in men.iter().zip([Hex(0, 1), Hex(1, 2), Hex(0, 3)]) {
        let u = f.units.iter_mut().find(|u| u.id == *id).unwrap();
        u.at = h;
        if let Kind::Person(p) = &mut u.kind && p.class == Class::Witch { p.skills[2] = Some(Skill::Switch) }
    }
    // The rules were changed behind its back.
    t.g.show = t.g.fight().map(crate::show::Show::new);
    let (mut dice, mut asked) = (Dice(4), 0);
    let sum = |t: &Table| { let f = t.g.fight().unwrap(); (f.round, f.hands().len(), men.iter().map(|&id| f.find(id).unwrap().at).collect::<Vec<_>>()) };
    let was = sum(&t);
    for n in 0..60 {
        let me = t.g.me().unwrap().id;
        let to = men[(men.iter().position(|&id| id == me).unwrap() + 1 + n % 2) % 3];
        if n % 3 > 0 { t.look(&press([KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3][dice.pick(3)])) }
        if n % 4 > 1 { let at = t.way().1; t.look(&click(at)); assert!(t.g.stand.is_some()) }
        let at = on(t.g.fight().unwrap().find(to).unwrap().at);
        t.look(&point(at));
        t.look(&click(at));
        if t.g.me().unwrap().id != to {
            assert!(t.g.refusal.is_some(), "nothing happened and nobody said why");
            asked += 1;
            let at = t.spot(Cmd::Pick(to));
            t.look(&point(at));
            t.look(&click(at));
        }
        assert_eq!((t.g.me().unwrap().id, t.g.stand, t.g.slot, sum(&t)), (to, None, 0, was.clone()), "click {n}");
        t.wait(0.4);
    }
    assert!(asked > 2, "Switch was never chosen");
    // Whoever means it clicks again.
    let witch = t.g.fight().unwrap().units.iter().find(|u| u.person().is_some_and(|p| p.class == Class::Witch)).unwrap().id;
    let friend = *men.iter().find(|&&id| id != witch).unwrap();
    if t.g.me().unwrap().id != witch { let at = t.spot(Cmd::Pick(witch)); t.look(&point(at)); t.look(&click(at)) }
    t.look(&press(KeyCode::Digit3));
    let at = on(t.g.fight().unwrap().find(friend).unwrap().at);
    for _ in 0..2 { t.look(&point(at)); t.look(&click(at)); t.wait(0.1); for _ in 0..5 { t.look(&point(at)) } }
    assert!(!t.g.fight().unwrap().hands().contains(&witch), "nobody traded places");
}
/// Lets go of the button and presses it again so many seconds later, in the frames of a fast machine.
fn double(t: &mut Table, at: [f32; 2], apart: f32) {
    let quick = Input { dt: 1. / 60., ..point(at) };
    for _ in 0..3 { t.look(&quick) }
    for _ in 0..2 {
        t.look(&Input { left: true, left_hit: true, ..quick });
        for i in 0..(apart * 60.) as usize { t.look(&Input { left: i < 4, ..quick }) }
    }
}
#[test]
fn a_double_click_is_one_click() {
    for apart in [0.12, 0.25, 0.36] {
        let mut t = before(&format!("double-{apart}"), 1);
        let at = t.spot(Cmd::Begin);
        double(&mut t, at, apart);
        t.wait(1.);
        t.rest();
        assert_eq!(t.g.fight().unwrap().hands().len(), 3, "Begin, {apart} s");
        let me = t.g.me().unwrap().id;
        for to in t.g.fight().unwrap().hands().into_iter().filter(|&id| id != me) {
            let at = t.spot(Cmd::Pick(to));
            double(&mut t, at, apart);
            assert_eq!(t.g.me().unwrap().id, to, "a face, {apart} s");
            t.wait(0.5);
        }
        // The last of theirs sleeps, so the next round is there at once.
        let mut n = 0;
        for u in t.board().units.iter_mut().filter(|u| !u.man()) { (u.up, u.asleep) = (n == 0, true); n += 1 }
        t.g.show = t.g.fight().map(crate::show::Show::new);
        t.rest();
        let (at, was) = (t.spot(Cmd::Done), t.g.fight().unwrap().round);
        double(&mut t, at, apart);
        t.wait(0.4);
        t.rest();
        assert_eq!(t.g.fight().unwrap().round, was + 1, "Done, {apart} s");
    }
}
/// When everything that is left only runs, one click ends the fight.
#[test]
fn runners_are_let_go_by_a_click() {
    let mut t = before("release", 1);
    t.g.command(Cmd::Begin);
    t.rest();
    for u in t.board().units.iter_mut().filter(|u| !u.man()) { u.runs = Some(1) }
    t.look(&hands());
    let at = t.spot(Cmd::Release);
    t.look(&click(at));
    t.wait(8.);
    assert_eq!(t.page(), "spoils");
}
/// Whoever clicks to hurry the beasts clicks once or twice too often, and Stay lies there.
#[test]
fn a_click_that_hurries_the_others_spends_no_turn() {
    for more in 0..3 {
        let mut t = before(&format!("hurry-{more}"), 1);
        t.look(&press(KeyCode::Space));
        t.rest();
        let (at, mut left) = (t.spot(Cmd::Order(Act::Do(t.g.me().unwrap().at, None))), more);
        t.g.command(Cmd::Done);
        for n in 0.. {
            assert!(n < 9000);
            let hit = n % 18 == 0;
            t.look(&Input { dt: 1. / 60., left_hit: hit, ..point(at) });
            if hit && t.g.idle() { if left == 0 { break } left -= 1 }
        }
        t.wait(0.4);
        assert_eq!(t.g.fight().unwrap().hands().len(), 3, "{more} clicks too many");
    }
}
/// The one with fox paws has killed and may walk once more. Space ends that, and not the turns of the others.
#[test]
fn a_space_ends_one_walk_and_not_the_round() {
    let mut t = before("paws", 1);
    t.look(&press(KeyCode::Space));
    t.rest();
    let me = t.g.me().unwrap().id;
    let f = t.board();
    f.board.tiles.fill(Tile::Ground);
    let u = f.units.iter_mut().find(|u| u.id == me).unwrap();
    u.at = Hex(1, 2);
    if let Kind::Person(p) = &mut u.kind { p.parts[nights_rules::Place::Leg as usize] = Some(Body::Fox) }
    let b = f.units.iter_mut().find(|u| !u.man()).unwrap();
    (b.at, b.hp) = (Hex(4, 2), 1);
    t.g.show = t.g.fight().map(crate::show::Show::new);
    t.g.command(Cmd::Order(Act::Do(Hex(1, 2), Some((0, Hex(4, 2))))));
    t.rest();
    assert!(t.g.fight().unwrap().again);
    t.wait(1.);
    t.look(&press(KeyCode::Space));
    t.rest();
    let f = t.g.fight().unwrap();
    assert_eq!((f.round, f.hands().len(), f.again), (1, 2, false));
}
/// "Click one of yours, then a beast": also when it is the one who acts already, and also with a double click.
#[test]
fn whoever_clicks_the_one_who_acts_still_reaches_everybody() {
    let (mut all, body) = (0, |h: Hex| { let at: [f32; 2] = far(spot(h)).0.into(); [at[0], at[1] - 60.] });
    for seed in 1..9 {
        let mut t = before(&format!("slip-{seed}"), seed);
        t.look(&press(KeyCode::Space));
        t.rest();
        let at = body(t.g.me().unwrap().at);
        t.look(&point(at));
        t.look(&click(at));
        assert!(t.g.stand.is_some());
        for h in t.g.fight().unwrap().aims(0) { assert!(matches!(t.g.click(h, None), Cmd::Order(_)), "seed {seed}, {h:?}: {:?}", t.g.click(h, None)); all += 1 }
    }
    assert!(all > 5);
}
/// The second press of a key that led here begins nothing: you have not seen who stands where.
#[test]
fn a_key_pressed_twice_leaves_you_the_placing() {
    for gap in [0.2, 0.5, 1.] {
        let mut t = Table::sent(&format!("twice-{gap}"), 1);
        t.wait(2.);
        for _ in 0..2 { t.look(&press(KeyCode::Space)); t.wait(gap) }
        t.wait(1.);
        assert!(t.g.placing(), "{gap} s apart");
    }
}
/// One question answered is not the other one.
#[test]
fn every_question_is_asked_for_itself() {
    let mut t = before("asked", 1);
    t.look(&press(KeyCode::Space));
    t.rest();
    let me = t.g.me().unwrap().id;
    let f = t.board();
    f.gentle = false;
    f.board.tiles.fill(Tile::Ground);
    f.board.tiles[Hex(2, 2).idx()] = Tile::Thorn;
    for (n, u) in f.units.iter_mut().enumerate() {
        u.at = if u.id == me { Hex(1, 2) } else if u.man() { Hex(0, n as i32 % 3 + 1) } else { Hex(7, n as i32 % 5) };
        if u.id == me { u.hp = 0; if let Kind::Person(p) = &mut u.kind { p.skills[1] = Some(Skill::Switch) } }
    }
    let friend = f.units.iter().find(|u| u.man() && u.id != me && u.at.dist(Hex(1, 2)) == 1).unwrap().at;
    t.g.show = t.g.fight().map(crate::show::Show::new);
    t.rest();
    let walk = Cmd::Order(Act::Do(Hex(2, 2), None));
    for c in [Cmd::Order(Act::Do(Hex(1, 2), Some((1, friend)))), Cmd::Drop, walk] { t.g.command(c) }
    assert!(t.g.refusal.is_some() && t.g.fight().unwrap().find(me).unwrap().at == Hex(1, 2));
    // Twice means it.
    t.g.command(walk);
    assert!(t.g.fight().unwrap().find(me).is_none_or(|u| u.at != Hex(1, 2) || !u.up));
}
/// From the first Space to the last blow without touching the mouse.
#[test]
fn a_whole_fight_by_keys_alone() {
    let mut t = before("fingers", 2);
    let keys = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4];
    t.look(&press(KeyCode::Enter));
    let (mut blows, mut idle) = (0, 0);
    for n in 0.. {
        assert!(n < 9000, "it never ends");
        if t.page() != "fight" { break }
        if !t.g.idle() { idle = 0; t.look(&hands()); continue }
        let me = t.g.me().unwrap().id;
        let acted = |t: &Table| !t.g.idle() || t.g.me().is_none_or(|u| u.id != me);
        // The last skill that has a beast in reach.
        for (d, &k) in keys.iter().enumerate().rev() {
            for _ in 0..4 {
                if acted(&t) || t.g.slot == d && t.g.keyed.is_some_and(|h| t.g.fight().unwrap().on(h).is_none_or(|u| !u.man())) { break }
                t.look(&press(k));
                t.look(&hands());
            }
            if !acted(&t) && t.g.slot == d && t.g.keyed.is_some() { t.look(&press(KeyCode::Space)); }
            if acted(&t) { blows += 1; break }
        }
        if acted(&t) { continue }
        // Nobody in reach: somebody else, and when all have been asked the round ends. That takes two presses while two could act.
        if t.g.keyed.is_some() { t.look(&press(KeyCode::Escape)) }
        idle += 1;
        if idle <= 3 { t.look(&press(KeyCode::Tab)); continue }
        let (round, left) = (t.g.fight().unwrap().round, t.g.fight().unwrap().hands().len());
        t.wait(0.6);
        for k in 0..2.min(left) { assert!(t.g.fight().unwrap().round == round && t.g.idle(), "press {k} of {left}"); t.look(&press(KeyCode::Space)) }
        assert!(!t.g.idle(), "{left} could act");
    }
    assert!(blows > 8, "only {blows} orders");
}

/// The first fight, right after somebody has struck, when the next turn is yours again.
fn between(name: &str) -> Table {
    let (mut t, mut hand, mut h) = (Table::sent(name, 1), Hand::new(1), hands());
    for _ in 0..9000 {
        let did = hand.play(&t.g, &mut h) && matches!(t.g.hot, Some(Cmd::Order(Act::Do(_, Some((0, _))))));
        t.look(&h);
        if did && t.g.show.is_some() && t.g.me().is_some() && !t.g.idle() { return t }
    }
    panic!("never two of yours in a row");
}
/// A click that comes a moment before the board is ready counts as soon as it is, unless it is old or the mouse has left.
#[test]
fn an_early_click_counts() {
    let mut t = between("ready");
    let n = t.rest();
    let (h, at) = t.way();
    for (before, away, counts) in [(3, false, true), (n, false, false), (3, true, false)] {
        let mut t = between("early");
        for i in 0..n + 3 {
            let at = if away && i + before > n { [at[0] + 40., at[1]] } else { at };
            t.look(&if i + before == n { click(at) } else { point(at) });
        }
        assert!(t.g.idle());
        assert_eq!(t.g.stand == Some(h), counts, "{before} frames before, mouse away: {away}");
    }
}
/// Space hurries the others, so many a Space comes too late. It must not cost a turn.
#[test]
fn no_key_spends_a_turn_you_have_not_begun() {
    let mut t = between("keys");
    t.rest();
    let me = |t: &Table| (t.g.me().map(|u| (u.id, u.at)), t.g.idle());
    let was = me(&t);
    for k in [KeyCode::Space, KeyCode::Enter] { t.look(&press(k)) }
    assert_eq!(me(&t), was);
    // Escape takes one step back at a time: the hex, the menu, and out of it.
    let (h, at) = t.way();
    t.look(&click(at));
    assert_eq!(t.g.stand, Some(h));
    for menu in [None, Some(Menu::Pause), None] {
        t.look(&press(KeyCode::Escape));
        assert_eq!((t.g.stand, t.g.menu), (None, menu));
    }
    t.look(&click(at));
    t.look(&press(KeyCode::Space));
    assert!(me(&t) != was, "with a hex chosen Space goes there");
}
/// A skill that can't be used says why, and one without a target is used by pressing its key twice.
#[test]
fn a_click_that_does_nothing_says_why() {
    let mut t = between("why");
    t.rest();
    let me = t.g.me().unwrap().id;
    let f = t.board();
    f.board.tiles.fill(Tile::Ground);
    let friend = f.units.iter().find(|u| u.man() && u.id != me).unwrap().id;
    let beast = f.units.iter().find(|u| !u.man()).unwrap().id;
    // Three are left, whoever acts can't walk, and the friend is done.
    f.queue.retain(|s| s.id != friend);
    for u in f.units.iter_mut() { (u.up, u.at) = ([me, friend, beast].contains(&u.id), Hex(7, 4 * u.man() as i32)) }
    let put = |t: &mut Table, id: u32, at: Hex| t.board().units.iter_mut().find(|u| u.id == id).unwrap().at = at;
    put(&mut t, me, Hex(1, 2));
    let u = t.board().units.iter_mut().find(|u| u.id == me).unwrap();
    u.pinned = true;
    let Kind::Person(p) = &mut u.kind else { unreachable!() };
    p.skills = [Some(Skill::Shoot), Some(Skill::Brace), Some(Skill::Blaze), None];
    u.rest = [0; 4];
    let rock = Hex(2, 2);
    for (slot, who, at, why) in [(0, friend, Hex(3, 2), "That one is through for this round."), (0, beast, Hex(2, 2), "Too near for that."), (0, beast, Hex(7, 2), "Out of reach."), (1, beast, Hex(3, 2), "That needs no target. Click the skill again.")] {
        put(&mut t, who, at);
        t.g.slot = slot;
        assert_eq!(t.g.click(at, None), Cmd::No(why));
        put(&mut t, who, Hex(7, 4 * (who == friend) as i32));
    }
    t.board().board.tiles[rock.idx()] = Tile::Rock;
    put(&mut t, beast, Hex(3, 2));
    t.g.slot = 0;
    assert_eq!(t.g.click(Hex(3, 2), None), Cmd::No("Something is in the way."));
    for n in 0..2 {
        assert_eq!(t.g.me().map(|u| u.id), Some(me), "after {n}");
        t.look(&press(KeyCode::Digit2));
    }
    assert!(!t.g.idle(), "the second press is the order");
}
/// A walk through fire that takes the last HP asks once.
#[test]
fn a_deadly_walk_asks_first() {
    let mut t = between("doom");
    t.rest();
    let (id, f) = (t.g.me().unwrap().id, t.board());
    f.gentle = false;
    f.units.iter_mut().find(|u| u.id == id).unwrap().hp = 1;
    f.fire.iter_mut().for_each(|n| *n = 2);
    let (h, _) = t.way();
    let walk = Cmd::Order(Act::Do(h, None));
    t.g.command(walk);
    assert!(t.g.idle() && t.g.refusal.is_some(), "nobody was asked");
    t.g.command(walk);
    assert!(!t.g.idle(), "whoever means it can");
}
#[test]
fn an_expedition_survives_the_disk_and_nothing_is_written_over() {
    let mut t = Table::sent("disk", 5);
    let path = t.dir.join("nights-18.json");
    let kept = |n: i32| path.with_extension(format!("unread-{n}.json"));
    t.g.command(Cmd::Sound);
    let good = std::fs::read(&path).unwrap();
    // The power went out while it was written: half a file, or none.
    for (n, half) in [&good[..good.len() / 2], b"", b"null", b"{\"version\":99}"].into_iter().enumerate() {
        std::fs::write(&path, half).unwrap();
        assert!(Game::open(path.clone()).run().is_none());
        assert_eq!(std::fs::read(kept(n as i32 + 1)).unwrap(), half);
    }
    // Only the expedition makes no sense: it is kept aside, and your settings stay.
    let mut v: serde_json::Value = serde_json::from_slice(&good).unwrap();
    v["run"]["stage"] = "Nowhere".into();
    let bad = serde_json::to_vec(&v).unwrap();
    std::fs::write(&path, &bad).unwrap();
    let g = Game::open(path.clone());
    assert_eq!((g.run().is_none(), g.save.sound, std::fs::read(kept(5)).unwrap()), (true, false, bad));
    // It is said once, on the first page.
    assert!(g.save.lost && !Game::open(path).save.lost);
}
#[test]
fn older_versions_hand_on_their_settings_and_stay_as_they_are() {
    let mut t = Table::new("older");
    let old: [(&str, &[u8]); 2] = [("nights-14.json", br#"{"version":14,"sound":true}"#), ("nights-15.json", br#"{"version":15,"sound":false,"still":true,"wins":2,"run":{"night":4}}"#)];
    for (n, text) in old { std::fs::write(t.dir.join(n), text).unwrap() }
    t.g = Game::open(t.dir.join("nights-18.json"));
    assert_eq!((t.g.save.sound, t.g.save.music, t.g.save.still, t.g.save.learnt, t.g.run().is_none()), (false, true, true, 0, true));
    t.g.command(Cmd::Music);
    for (n, text) in old { assert_eq!(std::fs::read(t.dir.join(n)).unwrap(), text) }
}

/// On a board at rest no sign covers another, and none covers a number that was there before.
#[test]
fn every_number_on_a_full_board_can_be_read() {
    let (mut t, mut boards) = (Table::new("full"), vec![]);
    for seed in 0..24 {
        let (mut run, mut dice) = (Run::new(seed), Dice(seed));
        let _ = bot::CAREFUL.expedition(&mut run, &mut dice, |r, _| {
            if r.fight().is_some_and(|f| matches!(f.next(), Next::You(_)) && f.signs().len() > 3) { boards.push(r.clone()) }
        });
    }
    for run in boards.into_iter().step_by(9) {
        let at = run.fight().map(|f| format!("expedition {}, room {}, round {}", run.trip, run.layer, f.round));
        t.g.command(Cmd::Home);
        t.g.save.run = Some(run);
        t.g.command(Cmd::Resume);
        t.rest();
        t.look(&hands());
        let signs: Vec<&(usize, Rect)> = t.g.cards.iter().filter(|c| c.1.height() < 45. && c.1.min.y > 100. && c.1.max.y < 790.).collect();
        assert!(signs.len() > 3, "{at:?}: {signs:?}");
        for (i, &&(before, r)) in signs.iter().enumerate() {
            let lies = |o: &Rect| { let both = r.intersect(*o); both.width() > 3. && both.height() > 3. };
            assert!(!signs[i + 1..].iter().any(|o| lies(&o.1)), "{at:?}: a sign lies on a sign");
            let hidden: Vec<_> = t.g.words[..before].iter().filter(|w| w.1.contains(char::is_numeric) && lies(&w.0)).collect();
            assert!(hidden.is_empty(), "{at:?}: a sign lies on {hidden:?}");
        }
    }
}
