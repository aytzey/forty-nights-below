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
            if let Some(f) = r.fight() && let Next::You(_) = f.next() { look(r, f, bot.order(f, &mut Dice(seed + steps))) }
        });
        while !matches!(run.stage, Stage::Party) { run.wake() }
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
            // Up to the next turn. A critical hit nobody promised spoils the guess, and so does a coin that makes somebody rise.
            let mine: Vec<Event> = ev.into_iter().take_while(|e| !matches!(e, Event::Turn(_) | Event::Round(_))).collect();
            let Act::Do(_, aim) = a else { return };
            let first = aim.filter(|_| s.critical == 100).and_then(|(_, h)| f.on(h)).map(|u| u.id);
            if mine.iter().any(|e| matches!(e, Event::Hurt { crit: true, id, .. } if Some(*id) != first)) || mine.iter().any(|e| *e == Event::Die(me) || matches!(e, Event::Rises(_))) { return }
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
                let dies = mine.contains(&Event::Die(u.id));
                match s.falls.iter().find(|x| x.0 == u.id) {
                    Some(x) => if x.1 && !dies { wrong.push(format!("seed {seed}: {} should have fallen\n  {mine:?}", u.id)) },
                    None => if dies && u.hp > 0 { wrong.push(format!("seed {seed}: {} should not have fallen\n  {mine:?}", u.id)) },
                }
            }
        });
    }
    assert!(all > 500 && wrong.is_empty(), "{} of {all}\n{}", wrong.len(), wrong.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
}
#[test]
fn beasts_do_what_their_sign_says() {
    let mut wrong = vec![];
    let mut all = 0;
    for seed in 0..20 {
        moments(seed, 2, |_, f, _| {
            // Somebody of yours does nothing. Whoever is next does what it wanted to do, unless something happened to it.
            let Next::You(me) = f.next() else { return };
            let mut g = f.clone();
            let at = f.find(me).unwrap().at;
            let ev = g.act(Act::Do(at, None)).unwrap();
            let Next::Other(b) = g.next() else { return };
            let Some(u) = f.find(b).filter(|u| !u.man()) else { return };
            if u.poison > 0 || u.burning || !ev.iter().all(|e| matches!(e, Event::Turn(_))) { return }
            let sign = f.intent(b);
            let ev = g.step();
            if ev.iter().any(|e| matches!(e, Event::Fires(_, Perk::Skill(Skill::Watch)))) { return }
            all += 1;
            let did = ev.iter().take_while(|e| !matches!(e, Event::Turn(_))).find_map(|e| if let Event::Cast(id, deed, h) = e && *id == b { Some((*deed, *h)) } else { None });
            let said = sign.map(|n| (n.deed, f.find(n.on).unwrap().at));
            if did != said { wrong.push(format!("seed {seed}: {:?} said {said:?} and did {did:?}\n  {ev:?}", u.beast().unwrap().kind())) }
        });
    }
    assert!(all > 100 && wrong.is_empty(), "{} of {all}\n{}", wrong.len(), wrong.iter().take(8).cloned().collect::<Vec<_>>().join("\n"));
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
                    Some(Next::You(_)) => { let a = CAREFUL.order(one.fight().unwrap(), &mut x); assert_eq!(a, CAREFUL.order(two.fight().unwrap(), &mut y)); assert_eq!(one.act(a), two.act(a)) }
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
    for seed in 100..180 {
        let run = moments(seed, 5, |_, _, _| {});
        assert_eq!(run.people.len(), 3);
        assert!(run.herd.len() >= 11 && run.herd.iter().any(|b| b.id == run.elder));
    }
}
/// The first expedition of a wood shows what the wood does: something changes at once, and whoever got away comes back.
#[test]
fn the_first_expedition_shows_it() {
    let (mut changes, mut second, mut elder, mut other) = (0, 0, 0, 0);
    for seed in 0..60 {
        let mut run = Run::new(seed);
        let first = run.elder;
        let (mut fights, mut last, mut early) = (0, usize::MAX, false);
        let (mut gone, mut met) = (vec![], vec![]);
        CAREFUL.expedition(&mut run, &mut Dice(seed), |r, ev| {
            if let Some(f) = r.fight() && last != r.layer {
                (last, fights) = (r.layer, fights + 1);
                if r.layer > CAMP { met.extend(f.units.iter().map(|u| u.id).filter(|id| gone.contains(id))) }
            }
            for e in ev { match e {
                Event::Changes(..) => early |= fights < 3,
                Event::Gone(id) if r.layer < CAMP => gone.push(*id),
                _ => {}
            } }
        });
        changes += early as u32;
        if run.layer < CAMP { continue }
        second += 1;
        elder += met.contains(&first) as u32;
        other += met.iter().any(|&id| id != first) as u32;
    }
    assert!(changes >= 56, "something changed in the first two fights of {changes} of 60");
    assert!(second > 50 && elder * 10 >= second * 8 && other * 10 >= second * 4, "of {second} the Elder came back in {elder}, somebody else in {other}");
}
/// Two lines of 34 letters are all that a card has.
#[test]
fn every_text_fits_its_card() {
    let all = SKILLS.iter().map(|s| s.text()).chain(TRICKS.iter().map(|t| t.text())).chain(Part::all().map(|p| p.text())).chain(QUIRKS.iter().map(|q| q.text())).chain(NATURES.iter().map(|n| n.text())).chain(WILDS.iter().map(|w| w.text())).chain(GIFTS.iter().map(|g| g.text()));
    for t in all {
        let (mut lines, mut long) = (1, 0);
        for w in t.split(' ') {
            if long > 0 && long + 1 + w.len() > 34 { (lines, long) = (lines + 1, 0) }
            long += w.len() + (long > 0) as usize;
        }
        assert!(lines <= 2 && t.len() <= 60 && !t.contains('—'), "{t}");
    }
}
/// A game stored in the middle of a fight by the first 15.0 opens: what is new since then needs a default.
#[test]
fn an_older_fight_still_opens() {
    let mut old = None;
    moments(1, 1, |r, _, _| { old.get_or_insert_with(|| serde_json::to_value(r).unwrap()); });
    let mut old = old.unwrap();
    for u in old["stage"]["Fight"]["units"].as_array_mut().unwrap() { for k in ["braced", "rush"] { u.as_object_mut().unwrap().remove(k).unwrap(); } }
    serde_json::from_value::<Run>(old).unwrap();
}
