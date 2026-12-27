//! Thousands of turns of bots, played through a show with a clock that always ticks the same.
use super::{*, moments::READ};
use std::collections::BTreeSet;

const TICK: f32 = 1. / 60.;

/// What there is to see of somebody.
fn body(k: &Kind) -> String {
    match k { Kind::Person(p) => format!("{:?}", p.parts), Kind::Beast(b) => format!("{:?} {:?} {:?}", b.body, b.wild, b.gift) }
}
/// What the picture says that the rules don't. Before `sync` puts it right.
fn lies(s: &Show, f: &Fight) -> Vec<String> {
    let mut all = vec![];
    for u in &f.units {
        let a = s.units.iter().find(|a| a.id == u.id && a.stands());
        match (u.up, a) {
            (true, None) => all.push(format!("{} stands", u.id)),
            (false, Some(_)) => all.push(format!("{} is gone", u.id)),
            (true, Some(a)) => {
                let seen = (a.hex, a.at, a.hp, a.max_hp, body(&a.kind), a.asleep, a.runs, a.bloom.is_some_and(|b| b.0 < 0.));
                let true_ = (u.at, spot(u.at), u.hp, u.max, body(&u.kind), u.asleep, u.runs.is_some(), false);
                if seen != true_ { all.push(format!("{}: {seen:?} but {true_:?}", u.id)) }
            }
            _ => {}
        }
    }
    let burns: BTreeSet<Hex> = Hex::all().filter(|h| f.fire[h.idx()] > 0).collect();
    // A flame that goes out by itself does so when the round is over, without a word.
    if !burns.iter().all(|h| s.flames.contains(h)) { all.push(format!("fire on {burns:?}, seen on {:?}", s.flames)) }
    if s.tiles != f.board.tiles { all.push("another ground".into()) }
    all
}
/// Plays everything out. How long it took.
fn settle(s: &mut Show, f: &Fight, events: &[Event]) -> f32 {
    s.play(events.to_vec());
    let mut t = 0.;
    loop {
        let done = s.step(TICK * s.tempo(), f);
        t += TICK;
        if done || !s.busy() { break }
        assert!(t < 4. + 1.6 * events.len() as f32, "still busy after {t} s: {events:?}");
    }
    t
}
fn typical(mut v: Vec<f32>) -> (f32, f32, usize) {
    v.sort_by(f32::total_cmp);
    if v.is_empty() { return default() }
    (v[v.len() / 2], v[v.len() * 9 / 10], v.len())
}

#[test]
fn the_picture_ends_where_the_rules_do() {
    let mut heard = BTreeSet::new();
    let (mut theirs, mut mine) = (vec![], vec![]);
    // From your last order until you may act again: seconds, how many of theirs, and whether something great was in it.
    let mut rounds: Vec<(f32, usize, bool)> = vec![];
    let mut dice = Dice(99);
    for n in 0..160 {
        let bot = if n % 2 == 0 { bot::CAREFUL } else { bot::CLUMSY };
        let (mut show, mut waits): (Option<Show>, _) = (None, false);
        bot.expedition(&mut Run::new(n), &mut dice, |run, events| {
            let Stage::Fight(f) = &run.stage else { return show = None };
            if show.is_none() || events.contains(&Event::Round(1)) { show = Some(Show::new(f)) }
            let s = show.as_mut().unwrap();
            if events.is_empty() { return }
            let t = settle(s, f, events);
            let wrong = lies(s, f);
            assert!(wrong.is_empty(), "run {n}: {wrong:?}\nafter {events:?}");
            s.sync(f);
            assert!(s.zoom < 1.04 && s.queue.is_empty());
            heard.extend(std::mem::take(&mut s.sounds).into_iter().map(|c| { assert!(c.1 > 0. && c.1 <= 1. && c.2 > 0.2 && c.2 < 3., "{c:?}"); c.0 }));
            // One turn with one blow in it, and nothing great.
            let great = |e: &Event| matches!(e, Event::Sight(_) | Event::Ruse(..) | Event::Changes(..) | Event::Edge(_) | Event::Coin(..) | Event::Die(_) | Event::Down(_) | Event::Up(_) | Event::Breaks(_) | Event::Rises(_) | Event::Gone(_) | Event::Over(_) | Event::Round(1) | Event::Fires(..) | Event::Hurt { crit: true, .. });
            if waits && let Some(r) = rounds.last_mut() {
                *r = (r.0 + t, r.1 + events.iter().filter(|e| matches!(e, Event::Cast(id, _, _) if *id < FOLK)).count(), r.2 || events.iter().any(great));
            }
            let others = matches!(f.next(), Next::Other(_));
            if others && !waits { rounds.push(default()) }
            waits = others;
            if events.iter().any(great) || !events.iter().any(|e| matches!(e, Event::Hurt { by: Some(_), .. })) { return }
            let beasts = events.iter().filter(|e| matches!(e, Event::Turn(id) if f.find(*id).is_some_and(|u| !u.man()))).count();
            match events.iter().find_map(|e| if let Event::Cast(id, ..) = e { f.find(*id) } else { None }) {
                Some(u) if u.man() && beasts == 0 && !events.iter().any(|e| matches!(e, Event::Walk(..) | Event::Runs(_) | Event::Skips(_) | Event::Hurt { by: None, .. })) => mine.push(t),
                Some(u) if !u.man() => theirs.push(t / events.iter().filter(|e| matches!(e, Event::Cast(..))).count() as f32),
                _ => {}
            }
        });
    }
    let (theirs, mine) = (typical(theirs), typical(mine));
    println!("a beast's turn, usual and long: {theirs:?}, yours: {mine:?}");
    for (what, great) in [("plain", false), ("great", true)] {
        let all = |n: usize| rounds.iter().filter(move |r| r.1 == n && r.2 == great).map(|r| r.0);
        for n in 1..7 { println!("{n} blows, {what}: {:?}, at most {:.1}", typical(all(n).collect()), all(n).fold(0., f32::max)) }
    }
    assert!(theirs.2 > 100 && mine.2 > 15, "{} and {}", theirs.2, mine.2);
    assert!((0.7..1.4).contains(&theirs.0) && theirs.1 < 1.9, "{theirs:?}");
    assert!(mine.0 < 0.6 && mine.1 < 0.8, "{mine:?}");
    // Five of them and nothing great: five seconds. With everything that can happen nine, but for a few.
    let long: Vec<f32> = rounds.iter().filter(|r| r.1 < 6 && r.0 > if r.2 { 9. } else { 5. }).map(|r| r.0).collect();
    assert!(long.len() * 50 < rounds.len() && long.iter().all(|&t| t < 12.), "{} of {}: {long:?}", long.len(), rounds.len());
    let files: Vec<String> = std::fs::read_dir(crate::assets().join("audio")).unwrap().map(|f| f.unwrap().path().file_stem().unwrap().to_string_lossy().into_owned()).collect();
    assert!(heard.len() > 40, "{heard:?}");
    let lost: Vec<_> = heard.iter().filter(|n| !files.iter().any(|f| f == *n)).collect();
    assert!(lost.is_empty(), "no file for {lost:?}");
}

/// The first room as it opens, one of yours and one of the pack.
fn scene() -> (Run, u32, u32) {
    let mut run = crate::home::ready(7);
    run.go();
    let Stage::Fight(f) = &run.stage else { panic!() };
    let of = |man: bool| f.units.iter().find(|u| u.man() == man && u.role == Role::Plain).unwrap().id;
    let (me, foe) = (of(true), of(false));
    (run, me, foe)
}
/// Seconds until everything is told, with a click after each of these.
fn told(s: &mut Show, f: &Fight, clicks: &[f32]) -> f32 {
    let mut n = 0;
    while s.busy() {
        n += 1;
        s.update(TICK, f);
        if clicks.iter().any(|c| (c / TICK) as i32 == n) { s.skip() }
        assert!(n < 999);
    }
    n as f32 * TICK
}
#[test]
fn a_trick_has_its_name_behind_what_it_did_and_only_once() {
    let (run, me, foe) = scene();
    let Stage::Fight(f) = &run.stage else { panic!() };
    let names = |all: &[Event]| super::told(all.to_vec()).iter().position(|e| matches!(e, Event::Ruse(..))).unwrap();
    let (walk, hurt) = (Event::Walk(foe, vec![Hex(5, 1), Hex(4, 1)]), Event::Hurt { id: foe, by: None, much: 12, left: 3, crit: false, half: false, way: Some(Way::Push) });
    assert_eq!(names(&[Event::Cast(foe, Deed::Bite, Hex(4, 1)), Event::Ruse(Ruse::Goad, me), hurt.clone(), Event::Turn(me), hurt.clone()]), 2);
    assert_eq!(names(&[Event::Ruse(Ruse::Feint, me), walk.clone(), hurt.clone(), Event::Cast(foe, Deed::Bite, Hex(4, 1))]), 2);
    assert_eq!(names(&[Event::Ruse(Ruse::Goad, me), hurt, walk]), 1);
    let mut s = Show::new(f);
    let mut time = |clicks: &[f32]| { s.play(vec![Event::Ruse(Ruse::Goad, me)]); told(&mut s, f, clicks) };
    let (first, second) = (time(&[]), time(&[]));
    assert!((1.1..1.3).contains(&first) && second < 0.2, "{first} {second}");
    let mut s = Show::new(f);
    s.play(vec![Event::Ruse(Ruse::Goad, me)]);
    assert!(told(&mut s, f, &[0.1]) < 0.4);
}
#[test]
fn a_click_for_the_blow_leaves_the_change_its_time() {
    let (run, me, foe) = scene();
    let Stage::Fight(f) = &run.stage else { panic!() };
    let time = |clicks: &[f32]| {
        let mut s = Show::new(f);
        s.play(vec![Event::Hurt { id: foe, by: Some(me), much: 3, left: 4, crit: false, half: false, way: Some(Way::Blow) }, Event::Changes(foe, Wild::Glass)]);
        told(&mut s, f, clicks)
    };
    let (alone, early, twice) = (time(&[]), time(&[0.1]), time(&[0.1, 0.6]));
    assert!(alone < 3.1 && alone - early < 0.3, "{alone} {early}");
    assert!(twice < 1.5, "{twice}");
}
#[test]
fn what_happens_to_yours_is_read_before_the_next_turn() {
    let (run, me, foe) = scene();
    let Stage::Fight(f) = &run.stage else { panic!() };
    let mut s = Show::new(f);
    s.play(vec![Event::Turn(foe), Event::Hurt { id: me, by: Some(foe), much: 2, left: 9, crit: false, half: false, way: Some(Way::Blow) }, Event::Turn(me)]);
    let mut seen = 0.;
    while s.turn != Some(me) || s.queue.len() == 3 { s.step(TICK, f); seen += (s.turn == Some(foe) && !s.floats.is_empty()) as i32 as f32 * TICK }
    assert!((READ..READ + 0.1).contains(&seen), "{seen}");
}
/// A quake hurts neighbours at once: "-12" beside "-12" would read as one number.
#[test]
fn numbers_of_neighbours_stay_apart() {
    let (run, ..) = scene();
    let Stage::Fight(f) = &run.stage else { panic!() };
    let mut s = Show::new(f);
    let who: Vec<u32> = s.units.iter().map(|a| a.id).collect();
    for (i, id) in who.iter().enumerate() { let a = s.units.iter_mut().find(|a| a.id == *id).unwrap(); a.at = spot(Hex(3 + i as i32 % 3, 1 + i as i32 / 3)) }
    for (i, &id) in who.iter().enumerate() { s.count(id, -12 * (1 + i as i32 % 3), ["", "thorns", "its own kind x3"][i % 3].into(), WHITE, false, false) }
    let at: Vec<Vec2> = s.floats.iter().map(|x| x.at + x.go).collect();
    for i in 0..at.len() { for j in 0..i { let d = (at[i] - at[j]).abs(); assert!(d.x > 50. || d.y > 30., "{:?} and {:?}", s.floats[i].text, s.floats[j].text) } }
}
/// Every number that is more than a plain blow says where it comes from, and a sum says how much of it.
#[test]
fn a_number_says_why() {
    let (run, me, foe) = scene();
    let Stage::Fight(f) = &run.stage else { panic!() };
    let other = f.units.iter().rfind(|u| !u.man()).unwrap().id;
    let hit = |id: u32, by: Option<u32>, much: i32, crit: bool, way: Way| Event::Hurt { id, by, much, left: 20, crit, half: false, way: Some(way) };
    let say = |asleep: bool, events: Vec<Event>| {
        let mut s = Show::new(f);
        s.of(foe).unwrap().asleep = asleep;
        s.play(events);
        let mut last = (0, String::new());
        while s.busy() { s.step(TICK, f); if let Some(x) = s.floats.iter().find(|x| x.id == foe && x.sum < 0) { last = (x.sum, x.why.clone()) } }
        last
    };
    let hammer = || Event::Cast(me, Deed::Skill(Skill::Hammer), Hex(4, 1));
    assert_eq!(say(false, vec![hammer(), hit(foe, Some(me), 4, false, Way::Blow)]), (-4, String::new()));
    assert_eq!(say(false, vec![hit(foe, None, 12, false, Way::Push)]), (-12, "thorns".into()));
    assert_eq!(say(false, vec![hit(foe, None, 12, false, Way::Fire)]), (-12, "burning".into()));
    assert_eq!(say(true, vec![hammer(), hit(foe, Some(me), 15, true, Way::Blow)]), (-15, "asleep x3".into()));
    assert_eq!(say(false, vec![hammer(), hit(foe, Some(me), 15, true, Way::Blow)]), (-15, "lucky hit x3".into()));
    assert_eq!(say(false, vec![Event::Cast(other, Deed::Bite, Hex(4, 1)), hit(foe, Some(other), 9, true, Way::Kin)]), (-9, "its own kind x3".into()));
    let push = |to: Hex, crash: Crash| vec![hammer(), hit(foe, Some(me), 4, false, Way::Blow), Event::Shove(foe, vec![Hex(4, 1), to], crash, false), hit(foe, Some(me), 12, false, Way::Push)];
    assert_eq!(say(false, push(Hex(5, 1), Crash::Rock)), (-16, "12 rock".into()));
    assert_eq!(say(false, push(Hex(COLS - 1, 1), Crash::Rock)).1, "12 the border");
    assert_eq!(say(false, push(Hex(5, 1), Crash::Body(other))).1, "12 knocked together");
}
