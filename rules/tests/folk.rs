//! The people at home: the first evenings, their stories, and what they call out.
#[path = "common/steward.rs"]
mod steward;
use nights_rules::*;

/// Ends the first valley and goes home, however it went.
fn evening(seed: u64, class: Class, o: Outcome) -> Run {
    let mut run = Run::first(class, seed);
    let Stage::Fight(f) = &mut run.stage else { panic!() };
    f.over = Some(o);
    f.last = f.units.iter().find(|u| u.foe()).map(Unit::id);
    run.leave();
    back(&mut run);
    run
}
fn back(run: &mut Run) {
    for _ in 0..60 {
        match run.stage.clone() {
            Stage::Home => return,
            Stage::Map(_) if run.trip.as_ref().unwrap().at.is_some() => run.go_home(),
            Stage::Boon(_) => run.choose_boon(0),
            Stage::Relic(_) => run.choose_relic(0),
            Stage::Dusk(_) => run.proceed(),
            _ => assert!(steward::step(run)),
        }
    }
    panic!("never came home");
}

#[test]
fn minas_beast_is_hunted_in_the_first_valley_and_follows_you_home() {
    for seed in 0..60 {
        for class in [Class::Lal, Class::Boran, Class::Saye] {
            let run = Run::first(class, seed);
            let f = run.fight().unwrap();
            let cub = f.units.iter().find(|u| u.friend).expect("it is there");
            assert!(cub.hunter.minas() && cub.up() && f.board.tile(cub.at) == Tile::Ground);
            assert!(f.units.iter().any(|u| u.foe() && f.marks(u).contains(&cub.at)), "one of them is after it: {class:?} {seed}");
            assert!(f.units.iter().filter(|u| u.foe()).any(|u| f.marks(u).contains(&f.at)), "and the others are after you");
            for o in [Outcome::Goal, Outcome::Dead] {
                let run = evening(seed, class, o);
                let (b, _) = run.beast.as_ref().expect("it walks with you, won or lost");
                assert!(b.minas() && run.folk.chest.len() == 3 && run.home.visits == 1);
                assert_eq!(run.night, if o == Outcome::Dead { 3 } else { 2 }, "a first fall costs one night, and the way home another");
            }
        }
    }
    // With a beast of the Grove at your side it goes to the Den instead.
    let mut run = Run::set_out(Class::Lal, 3, vec![], Some((Body::Fox, None)), 0);
    let Stage::Fight(f) = &mut run.stage else { panic!() };
    assert_eq!(f.units.iter().filter(|u| u.friend).count(), 2);
    f.over = Some(Outcome::Goal);
    run.leave();
    back(&mut run);
    assert!(run.home.den.iter().any(|k| k.h.minas()) && run.other.is_none() && !run.beast.as_ref().unwrap().0.minas());
}
#[test]
fn the_first_evenings_lead_through_the_village_even_after_a_fall() {
    for seed in 0..120 {
        let mut run = evening(seed, [Class::Lal, Class::Boran, Class::Saye][seed as usize % 3], Outcome::Dead);
        let gear = run.folk.chest.clone();
        assert!(gear.iter().map(|i| i.slot).eq(SLOTS) && gear.iter().all(|i| i.lines.len() == 2 && i.name.starts_with("Mina's")));
        run.unpack_chest(1);
        assert!(run.hero.worn[1].as_ref() == Some(&gear[1]) && run.folk.chest.is_empty(), "you put it on at once");
        assert_eq!(run.wish(), Some((Folk::Bly, true)));
        run.send_cub();
        assert!(run.beast.is_none() && run.home.away.len() == 1);
        let (night, amber) = (run.night, run.home.amber);
        run.sleep();
        assert!(run.night == night + 1 && run.home.amber == amber + DIG && run.beast.as_ref().is_some_and(|b| b.0.minas()), "one night, and nothing can go wrong");
        assert!(run.home.amber >= BUILD[0] && run.wish() == Some((Folk::Orrin, true)), "enough for a roof, always");
        assert!(run.build(House::Forge));
        run.take_leftover();
        let g = run.leftover();
        assert_ne!(Some(g), run.minas().map(|h| h.body.gift()), "nobody gets the fur of a friend");
        assert!(run.fee() == 0 && run.forge(g) && run.fee() > 0 && run.wish().is_none());
        assert_eq!(run.folk.trust, [0, 1, 1, 1]);
        assert!(FOLK.iter().any(|&f| run.scene(f).is_some()), "now they have time for a story");
        // Whoever leaves a wish waiting hears the stories a little later.
        let mut lazy = evening(seed, Class::Lal, Outcome::Goal);
        assert!(lazy.scene(Folk::Edda).is_none());
        lazy.home.visits = 3;
        assert!(lazy.wish().is_some() && lazy.scene(Folk::Edda).is_some());
    }
}
#[test]
fn a_story_goes_on_as_far_as_they_trust_you_and_its_end_lasts() {
    for f in FOLK {
        for end in 0..2 {
            let mut run = evening(9, Class::Lal, Outcome::Goal);
            run.folk.wish = 0;
            for n in 0..4 {
                run.folk.trust[f as usize] = n.max(1) - 1;
                assert_eq!(run.scene(f).is_some(), n == 0, "not before they trust you {n}");
                run.folk.trust[f as usize] = n;
                let s = run.scene(f).unwrap();
                assert!(s.says.len() == 2 && s.ways.iter().all(|w| !w.1.text(f).is_empty()));
                run.answer(f, if n == 3 { end } else { 0 });
                assert_eq!(run.folk.trust[f as usize], (n + 1).min(3));
                assert!(FOLK.iter().all(|&o| run.scene(o).is_none()), "one story a night");
                run.folk.told = false;
            }
            assert!(run.vow(f) == end as u8 + 1 && run.scene(f).is_none());
            // The next winter begins where they stopped, and asks only for the end.
            let mut next = Run::new(Class::Boran, 4);
            next.folk.past = run.folk.past.clone();
            next.folk.wish = 0;
            next.stage = Stage::Home;
            assert!(next.scene(f).is_none() && next.vow(f) == 0);
            next.folk.trust[f as usize] = 3;
            assert!(matches!(next.scene(f).unwrap().ways[end].1, Gives::Vow(_)));
        }
    }
}
#[test]
fn every_vow_keeps_its_word() {
    let with = |f: Folk, i: usize| {
        let mut run = evening(12, Class::Lal, Outcome::Goal);
        (run.folk.wish, run.night, run.falls) = (0, 7, 2);
        run.folk.trust = [3; 4];
        run.folk.past.heard = [3; 4];
        let was = run.clone();
        run.answer(f, i);
        (was, run)
    };
    let dark = |mut r: Run| { r.depart(0); let Stage::Map(m) = r.stage.clone() else { panic!() }; r.go(m[0].stop); r.fight().unwrap().night };
    let (was, run) = with(Folk::Edda, 0);
    assert_eq!(dark(run), dark(was) + 1);
    let (was, run) = with(Folk::Edda, 1);
    assert_eq!((was.toll(Goal::Elder).0, run.toll(Goal::Elder).0), (3, 1));
    let shakes = |mut r: Run| {
        (r.night, r.elders, r.stage) = (39, 3, Stage::Home);
        r.home.trips = vec![Trip::single("The Heart", 3, Goal::Hart)];
        r.depart(0);
        r.go(0);
        let Stage::Fight(f) = &mut r.stage else { panic!() };
        f.units[0].hp = 1;
        f.units.truncate(1);
        (f.hero.hp, f.hero.max_hp) = (900, 900);
        (0..3).any(|_| { let _ = r.act(Act::End); r.fight().unwrap().units[0].reared == 1 })
    };
    let (was, run) = with(Folk::Orrin, 0);
    assert!(shakes(was) && !shakes(run), "nothing hurts it, so it keeps its crown still");
    let (_, mut run) = with(Folk::Orrin, 1);
    run.hero.tools = vec![Tool::Cake; POCKETS];
    let spare = run.home.tools.len();
    run.depart(0);
    run.turn_back();
    run.depart(0);
    let Stage::Map(m) = run.stage.clone() else { panic!() };
    run.go(m[0].stop);
    assert_eq!((run.hero.tools.iter().filter(|t| **t == Tool::Firepot).count(), run.hero.tools.len(), run.home.tools.len()), (1, POCKETS, spare + 1), "one pot a trip, and nothing is lost for it");
    let (was, run) = with(Folk::Tamsin, 0);
    assert_eq!((was.night - 3, run.home.trips.len()), (run.night, 3));
    let (_, mut run) = with(Folk::Tamsin, 1);
    run.home.amber = 0;
    assert!(run.buy(0) && !run.buy(0) && run.home.amber == 0, "one thing, not the shelf");
    run.sleep();
    assert!(!run.treat(), "she gives it to whoever comes home");
    let (_, mut run) = with(Folk::Bly, 0);
    run.depart(0);
    let Stage::Map(m) = run.stage.clone() else { panic!() };
    run.go(m[0].stop);
    let id = run.beast.as_ref().unwrap().0.id;
    let Stage::Fight(f) = &mut run.stage else { panic!() };
    f.limping = vec![id];
    f.over = Some(Outcome::Goal);
    run.leave();
    assert!(!run.beast.as_ref().unwrap().1, "it never limps");
    let (was, run) = with(Folk::Bly, 1);
    let new = &run.home.den.last().unwrap().h;
    assert!(run.home.den.len() == was.home.den.len() + 1 && new.stage() > 0 && new.gift.is_some() && new.second.is_some());
    // Even with every bed taken, and it is the same one she hid.
    for i in 0..2 {
        let mut run = evening(12, Class::Lal, Outcome::Goal);
        (run.folk.wish, run.folk.trust, run.folk.past.heard) = (0, [3; 4], [2; 4]);
        fill(&mut run);
        run.answer(Folk::Bly, i);
        let hidden = run.folk.straw.clone().unwrap().0;
        assert_eq!(run.echoes.iter().any(|e| e.who.as_ref().is_some_and(|w| w.id == hidden.id)), i == 1, "sent away, it helps you once");
        run.folk.told = false;
        assert_eq!(run.scene(Folk::Bly).unwrap().says[0].starts_with("It came back"), i == 1);
        run.answer(Folk::Bly, 1);
        assert!(run.home.den.iter().any(|k| k.h.id == hidden.id) && run.home.den.len() == run.home.beds() + 1);
        assert!(run.echoes.iter().all(|e| e.who.as_ref().is_none_or(|w| w.id != hidden.id)), "it doesn't wait below as well");
    }
}
fn fill(run: &mut Run) {
    let young = run.pack[0].clone();
    while !run.home.full() { run.home.den.push(Kin { h: Hunter { id: 900 + run.home.den.len() as u32, ..young.clone() }, tired: 0 }) }
}
#[test]
fn minas_things_stay_yours_and_her_beast_always_finds_a_bed() {
    for seed in 0..30 {
        let mut run = evening(seed, Class::Lal, Outcome::Goal);
        run.unpack_chest(seed as usize % 3);
        let hers = run.hero.worn.iter().flatten().next().unwrap().clone();
        assert!(run.home.orders.iter().all(|o| !matches!(o.want, Want::Kin(_))), "nobody asks for your only beast");
        // Worn, or taken off and in the sack: a fall doesn't cost it.
        run.depart(0);
        let Stage::Map(m) = run.stage.clone() else { panic!() };
        let Some(r) = m.first() else { continue };
        run.go(r.stop);
        if seed % 2 == 0 { let i = run.hero.strip(hers.slot as usize); run.sack.items.extend(i); }
        let Stage::Fight(f) = &mut run.stage else { panic!() };
        (f.over, f.last) = (Some(Outcome::Dead), f.units.iter().find(|u| u.foe()).map(Unit::id));
        run.leave();
        back(&mut run);
        assert!(run.hero.worn.iter().flatten().chain(&run.home.stash).any(|i| *i == hers), "{seed}");
        assert_eq!(run.night, 4, "one night for the way, one for the fall, one for the way home");
        fill(&mut run);
        let cub = run.beast.take().unwrap().0;
        assert!(run.house(cub) && run.minas().is_some());
    }
}
#[test]
fn people_know_you_from_somebody_else() {
    for (hero, won, you) in [(Class::Lal, false, true), (Class::Boran, false, false), (Class::Lal, true, true), (Class::Saye, true, false)] {
        let mut run = evening(4, Class::Lal, Outcome::Goal);
        (run.folk.wish, run.folk.past.last) = (0, Some(Last { hero, night: 40, won, mercy: false, hart: true, beast: None }));
        let mut all = std::collections::BTreeSet::new();
        for _ in 0..60 {
            run.night = 3;
            run.sleep();
            FOLK.iter().for_each(|&f| run.hear(f));
            all.extend(run.home.talk.iter().filter(|t| t.contains("last winter") || t.contains("Last winter")).cloned());
        }
        assert!(all.len() > 2 && all.iter().all(|t| !you || !t.contains("Lal")), "{all:?}");
        assert!(you || all.iter().any(|t| t.contains(hero.name())), "{all:?}");
    }
}
#[test]
fn nobody_repeats_themselves_and_every_line_is_filled_in() {
    let mut said: std::collections::BTreeSet<u32> = Default::default();
    let mut past = Past::default();
    for seed in 0..40 {
        // Every kind of last winter.
        if let Some(l) = &mut past.last && seed % 4 < 2 { (l.won, l.mercy, l.hart) = (true, seed % 4 == 0, true) }
        let mut run = Run::new([Class::Lal, Class::Boran, Class::Saye][seed as usize % 3], seed);
        run.folk.past = past.clone();
        let mut dice = Dice(seed);
        for _ in 0..if seed % 3 == 0 { 60 } else { 400 } {
            if matches!(run.stage, Stage::Home) {
                assert!(run.home.talk.len() == 4 && run.home.talk.iter().all(|l| !l.is_empty() && !l.contains(['{', '}']) && !l.contains("  ") && !l.contains(" .")), "{:?}", run.home.talk);
                FOLK.iter().for_each(|&f| run.hear(f));
                said.extend(&run.folk.marks);
                // Somebody who builds, sleeps in and hoards.
                run.home.amber += 60;
                if dice.pick(2) == 0 { run.build(HOUSES[dice.pick(4)]); }
                if dice.pick(4) == 0 {
                    // A full Den, and one of them in a cage.
                    let young = run.pack[0].clone();
                    while run.home.den.len() < run.home.beds() { run.home.den.push(Kin { h: Hunter { id: 900 + dice.pick(9000) as u32, ..young.clone() }, tired: 0 }) }
                    if dice.pick(2) == 0 && let Some(k) = run.home.den.pop() { run.home.caught.push((k.h, 0, run.night + 3)) }
                    run.sleep();
                    continue;
                }
                if dice.pick(3) == 0 { run.sleep(); continue; }
            }
            if let Stage::Tale(t) = run.stage.clone() {
                let i = dice.pick(2);
                run.choose_tale(if t.open(&run, i) { i } else { 1 - i });
                continue;
            }
            if steward::step(&mut run) { continue; }
            match run.stage.clone() {
                Stage::Fight(f) => {
                    let Stage::Fight(m) = &mut run.stage else { unreachable!() };
                    let foes: Vec<u32> = f.units.iter().filter(|u| u.foe()).map(Unit::id).collect();
                    let n = dice.pick(3).min(foes.len());
                    m.kneeling = foes[..n].to_vec();
                    m.units.iter_mut().filter(|u| foes[..n].contains(&u.id())).for_each(|u| u.hp = 0);
                    for _ in 0..n { let _ = run.act(if dice.pick(2) == 0 { Act::Spare(KEEP) } else { Act::Finish }); }
                    let Stage::Fight(m) = &mut run.stage else { unreachable!() };
                    m.last = Some(foes[0]).filter(|_| n == 0);
                    m.limping = f.units.iter().filter(|u| u.friend && dice.pick(4) == 0).map(Unit::id).collect();
                    if dice.pick(9) == 0 { run.sack.items = (0..9).map(|_| Item::make(&mut dice, 1, 1, None, None)).collect(); }
                    let Stage::Fight(m) = &mut run.stage else { unreachable!() };
                    m.over = Some([Outcome::Goal, Outcome::Goal, Outcome::Goal, Outcome::Failed, Outcome::Dead][dice.pick(5)]).map(|o| if n > 0 && o == Outcome::Dead { Outcome::Goal } else { o });
                    run.leave();
                }
                Stage::Boon(_) => run.choose_boon(0),
                Stage::Relic(_) => run.choose_relic(0),
                Stage::Dusk(_) => {
                    if let Some(h) = run.offers().first() && dice.pick(2) == 0 { run.adopt(h.id, dice.pick(2) == 0) }
                    run.proceed()
                }
                Stage::End(_) => break,
                _ => panic!(),
            }
        }
        if !matches!(run.stage, Stage::End(_)) { run.remember() }
        past = run.folk.past;
    }
    let silent: Vec<&str> = LINES.iter().filter(|l| !said.contains(&line_mark(l.3))).map(|l| l.3).collect();
    assert!(LINES.len() >= 120 && silent.is_empty(), "{} lines nobody ever says: {silent:#?}", silent.len());
    let mut marks: Vec<u32> = LINES.iter().map(|l| line_mark(l.3)).collect();
    marks.sort();
    marks.dedup();
    assert_eq!(marks.len(), LINES.len(), "every line has its own mark");
    // Board and bubbles have no room for speeches.
    for l in LINES { assert!(l.3.len() < 90, "{}", l.3); }
}
#[test]
fn a_line_comes_back_only_when_all_that_fit_are_used() {
    let mut run = evening(5, Class::Saye, Outcome::Goal);
    let mut last: Vec<Vec<u32>> = vec![vec![]; 4];
    (run.night, run.elders, run.folk.wish) = (1, 0, 0);
    for _ in 0..200 {
        run.night = 1;
        run.sleep();
        for f in FOLK {
            run.hear(f);
            let m = run.folk.marks[f as usize];
            let l = &mut last[f as usize];
            if l.contains(&m) {
                // It starts over: everything else that fits has been said by now.
                assert!(l.len() > 5, "{f:?} after {}", l.len());
                l.clear();
            }
            l.push(m);
        }
    }
}
#[test]
fn a_winter_from_before_the_people_still_opens() {
    let run = evening(7, Class::Lal, Outcome::Goal);
    let mut v = serde_json::to_value(&run).unwrap();
    v.as_object_mut().unwrap().remove("folk");
    v["home"].as_object_mut().unwrap().remove("treat");
    let old: Run = serde_json::from_value(v).unwrap();
    assert!(old.sound() && old.wish().is_none());
}
