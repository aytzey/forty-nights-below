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
        let done = s.step(TICK, f);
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
    let mut dice = Dice(99);
    for n in 0..40 {
        let bot = if n % 2 == 0 { bot::CAREFUL } else { bot::CLUMSY };
        let mut show: Option<Show> = None;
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
            let great = |e: &Event| matches!(e, Event::Sight(_) | Event::Changes(..) | Event::Edge(_) | Event::Coin(..) | Event::Die(_) | Event::Up(_) | Event::Breaks(_) | Event::Rises(_) | Event::Gone(_) | Event::Over(_) | Event::Round(1) | Event::Fires(..) | Event::Hurt { crit: true, .. });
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
    assert!(theirs.2 > 100 && mine.2 > 15, "{} and {}", theirs.2, mine.2);
    assert!((0.7..1.6).contains(&theirs.0) && theirs.1 < 2.4, "{theirs:?}");
    assert!(mine.0 < 0.8 && mine.1 < 1.2, "{mine:?}");
    let files: Vec<String> = std::fs::read_dir(crate::assets().join("audio")).unwrap().map(|f| f.unwrap().path().file_stem().unwrap().to_string_lossy().into_owned()).collect();
    assert!(heard.len() > 40, "{heard:?}");
    let lost: Vec<_> = heard.iter().filter(|n| !files.iter().any(|f| f == *n)).collect();
    assert!(lost.is_empty(), "no file for {lost:?}");
}

/// The first room as it opens, one of yours and one of the pack.
fn scene() -> (Run, u32, u32) {
    let mut run = Run::new(7);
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
