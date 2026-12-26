//! Whole expeditions played by bots: they end, and what is shown before is what happens.
use nights_rules::{bot::*, *};

/// Plays `n` expeditions in one wood and looks at every moment in which an order is awaited.
fn moments(seed: u64, n: u32, mut look: impl FnMut(&Run, &Fight, Act)) -> Run {
    let mut run = Run::new(seed);
    let mut dice = Dice(seed ^ 0x5eed);
    let bot = Bot { slips: 30, ..CAREFUL };
    for _ in 0..n {
        let mut steps = 0;
        bot.expedition(&mut run, &mut dice, |r, _| {
            steps += 1;
            assert!(steps < 5000, "seed {seed} never ends");
            if let Some(f) = r.fight() && let Next::You(_) = f.next() {
                let (id, a) = bot.order(f, &mut Dice(seed + steps));
                let mut r = r.clone();
                let Stage::Fight(f) = &mut r.stage else { unreachable!() };
                f.pick(id);
                look(&r, r.fight().unwrap(), a)
            }
        });
        while !matches!(run.stage, Stage::Home | Stage::Spring(_)) { run.wake() }
    }
    run
}
#[test]
fn foresight_is_true() {
    let mut wrong = vec![];
    let mut all = 0;
    for seed in 0..20 {
        moments(seed, 2, |_, f, a| {
            let Some(s) = f.foresee(a) else { return };
            let Next::You(me) = f.next() else { return };
            let mut g = f.clone();
            let ev = g.act(a).unwrap();
            // Up to the next turn. A critical hit nobody promised spoils the guess, and so does somebody who falls on the Edge or rises.
            let mine: Vec<Event> = ev.into_iter().take_while(|e| !matches!(e, Event::Turn(_) | Event::Round(_))).collect();
            let Act::Do(_, aim) = a;
            let first = aim.filter(|_| s.critical == 100).and_then(|(_, h)| f.on(h)).map(|u| u.id);
            if mine.iter().any(|e| matches!(e, Event::Hurt { crit: true, id, .. } if Some(*id) != first)) || mine.iter().any(|e| matches!(e, Event::Coin(_, false) | Event::Rises(_))) { return }
            all += 1;
            for u in &f.units {
                let mut hp = u.hp;
                let mut lost = 0;
                for e in &mine {
                    match *e {
                        Event::Hurt { id, much, left, .. } if id == u.id => { lost += if hp > 0 { much.min(hp) } else { much }; hp = left }
                        Event::Heal(id, _, left) if id == u.id => hp = left,
                        Event::Changes(id, _) | Event::Up(id) if id == u.id => hp = 99,
                        _ => {}
                    }
                }
                let (lo, hi) = s.harm.iter().find(|h| h.0 == u.id).map_or((0, 0), |h| (h.1, h.2));
                if !(lo..=hi).contains(&lost) { wrong.push(format!("seed {seed}: {me} does {a:?}, {} loses {lost}, not {lo} to {hi}\n  {mine:?}", u.id)) }
                let dies = mine.iter().any(|e| matches!(e, Event::Die(id) | Event::Down(id) if *id == u.id));
                match s.falls.iter().find(|x| x.0 == u.id) {
                    Some(x) => if x.1 && !dies { wrong.push(format!("seed {seed}: {} should have fallen\n  {mine:?}", u.id)) },
                    None => if dies && u.hp > 0 { wrong.push(format!("seed {seed}: {} should not have fallen\n  {mine:?}", u.id)) },
                }
            }
        });
    }
    assert!(all > 500 && wrong.is_empty(), "{} of {all}\n{}", wrong.len(), wrong.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
}
/// Of the signs that say somebody will be hit, at least nine in ten come true: also those that say it is one of their own.
/// The rest are fear, critical hits and the coin, which nobody can know before.
/// Over 600 expeditions 92.4% of those about their own came true (2,220 signs). Here are about 450, so three errors below that is 88.
#[test]
fn signs_come_true() {
    let part = |k: u64| {
        let (mut all, mut own) = ((0, 0), (0, 0));
        for seed in (0..120).filter(|s| s % 6 == k) {
            moments(seed, 1, |_, f, a| {
                if f.hands().len() > 1 { return }
                let mut g = f.clone();
                g.act(a).unwrap();
                if !matches!(g.next(), Next::Other(_)) { return }
                let said = g.signs();
                let mut did = vec![];
                while g.round == f.round && let Next::Other(_) = g.next() { did.extend(g.step()) }
                for s in said {
                    let Does::Hits { hits, .. } = &s.does else { continue };
                    let true_ = did.iter().any(|e| matches!(e, Event::Hurt { id, by: Some(b), .. } if *b == s.id && *id == hits[0]) || matches!(e, Event::Asleep(id) if *id == hits[0]));
                    let kin = f.find(hits[0]).is_some_and(|u| !u.man());
                    let n = if kin { &mut own } else { &mut all };
                    *n = (n.0 + true_ as i32, n.1 + 1);
                }
            });
        }
        (all, own)
    };
    let parts: Vec<((i32, i32), (i32, i32))> = std::thread::scope(|s| (0..6).map(|k| s.spawn(move || part(k))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
    let sum = |of: fn(&((i32, i32), (i32, i32))) -> (i32, i32)| parts.iter().map(of).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    let (all, own) = (sum(|p| p.0), sum(|p| p.1));
    assert!(all.1 > 3000 && all.0 * 10 >= all.1 * 9 && own.1 > 300 && own.0 * 100 >= own.1 * 88, "{all:?} {own:?}");
}
#[test]
fn saving_changes_nothing() {
    for seed in 0..12 {
        let mut k = 0;
        moments(seed, 2, |r, _, a| {
            k += 1;
            if k % 9 != 0 { return }
            let mut one = r.clone();
            let mut two: Run = serde_json::from_str(&serde_json::to_string(r).unwrap()).unwrap();
            assert_eq!(one.act(a), two.act(a));
            let (mut x, mut y) = (Dice(1), Dice(1));
            for _ in 0..12 {
                match one.fight().map(|f| f.next()) {
                    Some(Next::Other(_)) => assert_eq!(one.step(), two.step()),
                    Some(Next::You(_)) => { let a = CAREFUL.order(one.fight().unwrap(), &mut x); assert_eq!(a, CAREFUL.order(two.fight().unwrap(), &mut y)); assert_eq!(one.act(a.1), two.act(a.1)) }
                    _ => break,
                }
            }
            one.leave();
            two.leave();
            assert_eq!(serde_json::to_string(&one).unwrap(), serde_json::to_string(&two).unwrap());
        });
    }
}
#[test]
fn slow_many_winters_end() {
    for seed in 100..116 {
        let run = moments(seed, 4, |_, _, _| {});
        assert!((4..=6).contains(&run.people.len()) && run.houses.len() <= 4 && run.graves.iter().all(|g| g.trip < run.trip), "seed {seed}");
        assert!(run.herd.len() >= 11 && run.herd.iter().any(|b| b.id == run.elder));
    }
}
/// The first expedition of a wood shows what the wood does: something changes at once, and whoever got away comes back.
#[test]
fn the_first_expedition_shows_it() {
    let (mut changes, mut second, mut back) = (0, 0, 0);
    for seed in 0..60 {
        let mut run = Run::new(seed);
        let (mut early, mut gone, mut met) = (false, vec![], false);
        CAREFUL.expedition(&mut run, &mut Dice(seed), |r, ev| {
            if let Some(f) = r.fight() && r.layer > CAMP { met |= f.units.iter().any(|u| gone.contains(&u.id)) }
            for e in ev { match e {
                Event::Changes(..) => early |= r.layer < CAMP,
                Event::Gone(id) if r.layer < CAMP => gone.push(*id),
                _ => {}
            } }
        });
        changes += early as u32;
        if run.layer < CAMP || gone.is_empty() { continue }
        second += 1;
        back += met as u32;
    }
    assert!(changes >= 45, "something changed before the camp in {changes} of 60");
    assert!(second >= 20 && back * 10 >= second * 6, "of {second} somebody came back in {back}");
}
/// Two lines of 34 letters are all that a card has.
#[test]
fn every_text_fits_its_card() {
    let all = SKILLS.iter().map(|s| s.text()).chain(TRICKS.iter().map(|t| t.text())).chain(Part::all().map(|p| p.text())).chain(QUIRKS.iter().map(|q| q.text())).chain(NATURES.iter().map(|n| n.text())).chain(WILDS.iter().map(|w| w.text())).chain(GIFTS.iter().map(|g| g.text())).chain(THINGS.iter().map(|t| t.text())).chain(HOUSES.iter().map(|h| h.text()));
    for t in all {
        let (mut lines, mut long) = (1, 0);
        for w in t.split(' ') {
            if long > 0 && long + 1 + w.len() > 34 { (lines, long) = (lines + 1, 0) }
            long += w.len() + (long > 0) as usize;
        }
        assert!(lines <= 2 && t.len() <= 60 && !t.contains('—'), "{t}");
    }
}
