//! A whole descent: nights, breeding, Elders, tales and what you carry between valleys.
mod common;
#[path = "common/steward.rs"]
mod steward;
use common::*;
use nights_rules::*;

/// Ends the running fight the way the test wants it.
fn end(run: &mut Run, o: Outcome) {
    let Stage::Fight(f) = &mut run.stage else { panic!("no fight") };
    if f.over.is_none() {
        f.over = Some(o);
        f.last = f.units.iter().find(|u| u.foe()).map(Unit::id);
    }
    run.leave();
}
/// Lets the first hunter go, so that the child of the night is yours to keep.
fn mercy(run: &mut Run) {
    let id = run.fight().unwrap().units.iter().find(|u| u.foe()).unwrap().id();
    judge(run, &[id], &[]);
}
/// Beats these hunters and gives your word on each, the spared first.
fn judge(run: &mut Run, spare: &[u32], finish: &[u32]) {
    let Stage::Fight(f) = &mut run.stage else { panic!("no fight") };
    f.units.iter_mut().filter(|u| spare.contains(&u.id()) || finish.contains(&u.id())).for_each(|u| u.hp = 0);
    f.kneeling = [spare, finish].concat();
    spare.iter().for_each(|_| run.act(Act::Spare(KEEP)).map(|_| ()).unwrap());
    finish.iter().for_each(|_| run.act(Act::Finish).map(|_| ()).unwrap());
}
/// Takes the first of everything until this kind of stage comes.
fn go(run: &mut Run, there: fn(&Stage) -> bool) {
    while !there(&run.stage) {
        match run.stage.clone() {
            Stage::Relic(_) => run.choose_relic(0),
            Stage::Boon(_) => run.choose_boon(0),
            Stage::Dusk(_) => {
                run.mate(None);
                run.proceed()
            }
            Stage::Spoils(_) | Stage::Page(_) | Stage::Tinker(_) => run.proceed(),
            Stage::Meet(_) => run.choose_meet(None),
            Stage::Fire => run.choose_fire(2),
            Stage::Tale(t) => run.choose_tale(!t.open(run, 0) as usize),
            _ => panic!("went past it"),
        }
    }
}
fn camp(run: &mut Run) {
    go(run, |s| matches!(s, Stage::Map(_) | Stage::Home))
}
/// Into the next valley, by whatever way comes first.
fn on(run: &mut Run) {
    while run.fight().is_none() {
        camp(run);
        match &run.stage {
            Stage::Home => run.depart(0),
            Stage::Map(r) if !r.is_empty() => { let i = r[0].stop; run.go(i) }
            _ => { let i = run.trip.as_ref().unwrap().ahead()[0]; run.go(i) }
        }
    }
}
fn home(run: &mut Run) {
    loop {
        camp(run);
        if let Stage::Home = run.stage { return; }
        run.trip.as_mut().unwrap().at.get_or_insert(0);
        run.go_home();
    }
}
fn dusk(run: &mut Run) -> Dusk {
    go(run, |s| matches!(s, Stage::Dusk(_)));
    let Stage::Dusk(d) = &run.stage else { unreachable!() };
    (**d).clone()
}
fn foes(run: &Run) -> Vec<u32> {
    run.fight().unwrap().units.iter().filter(|u| u.foe()).map(Unit::id).collect()
}
/// On the way to the Elder of the first region.
fn eve(run: &mut Run) {
    end(run, Outcome::Goal);
    home(run);
    run.night = 8;
    run.sleep();
}
fn with_fox(seed: u64) -> Run {
    Run::set_out(Class::Lal, seed, vec![], Some((Body::Fox, None)), 0)
}

// ---- nights

#[test]
fn a_fall_costs_nights_and_the_best_of_the_sack() {
    let mut run = Run::new(Class::Lal, 5);
    let (cheap, dear) = (Item::make(&mut Dice(1), 1, 1, None, None), Item::make(&mut Dice(2), 4, 3, None, None));
    run.sack = Sack { amber: 30, items: vec![cheap, dear.clone()], parts: [1; 6] };
    run.falls = 1;
    let night = run.night;
    end(&mut run, Outcome::Dead);
    assert_eq!((run.night, run.falls, run.hero.hp), (night + 3, 2, run.hero.max_hp / 2));
    let rival = run.rival.expect("whoever felled you is remembered");
    let thief = |run: &Run| run.pack.iter().find(|h| h.id == rival).and_then(|h| h.loot.clone());
    camp(&mut run);
    assert!(matches!(run.stage, Stage::Home) && run.hero.hp == run.hero.max_hp && run.home.amber == 10 && run.home.stash.is_empty());
    assert_eq!(thief(&run).as_deref(), Some(&dear));
    assert!(run.home.trips.iter().flat_map(|t| &t.stops).any(|s| s.echo.as_ref().is_some_and(|e| e.who.as_ref().is_some_and(|w| w.id == rival))), "you can see where it waits");
    // Whoever beats it has the piece back, with one line more.
    let e = run.echoes.iter().find(|e| e.who.as_ref().is_some_and(|w| w.id == rival)).unwrap().clone();
    run.trip = Some(Trip::single("There", 0, Goal::Alpha));
    let mut road = Road { goal: Goal::Alpha, hard: false, strangers: vec![], board: Board::make(Goal::Alpha, [9; 2], 0, &mut Dice(3)), nights: 1, stop: 0, echo: Some(e) };
    road.strangers = run.pack.iter().filter(|h| h.id != rival).take(1).cloned().map(|h| Hunter { id: 900, ..h }).collect();
    assert_eq!(run.met(&road)[0].id, rival, "it leads the pack");
    run.stage = Stage::Map(vec![road]);
    run.go(0);
    judge(&mut run, &[], &[rival]);
    end(&mut run, Outcome::Goal);
    let Stage::Spoils(s) = run.stage.clone() else { panic!() };
    assert!(s.items[0].lines.len() == dear.lines.len() + 1 && s.items[0].name.ends_with(&dear.name) && run.sack.items.contains(&s.items[0]));
    assert!(run.echoes.iter().all(|e| e.who.as_ref().is_none_or(|w| w.id != rival)));
}
#[test]
fn an_elder_waits_on_every_tenth_night_and_the_hart_on_the_last() {
    for seed in 0..40 {
        let mut run = Run::new(Class::Boran, seed);
        let mut met = vec![];
        let mut fights = 0;
        loop {
            fights += 1;
            let f = run.fight().unwrap();
            if matches!(f.board.goal, Goal::Elder | Goal::Hart) {
                met.push((f.board.goal, run.night));
                assert!(f.units[0].hunter.second.is_some());
            }
            end(&mut run, if seed % 3 == 0 { Outcome::Dead } else { Outcome::Goal });
            if matches!(run.stage, Stage::End(_)) {
                break;
            }
            camp(&mut run);
            if seed % 4 == 0 && matches!(run.stage, Stage::Home) { run.sleep() }
            if seed % 4 == 1 { home(&mut run) }
            on(&mut run);
            assert!(run.sound());
        }
        assert_eq!(met, [(Goal::Elder, 10), (Goal::Elder, 20), (Goal::Elder, 30), (Goal::Hart, 40)], "seed {seed}");
        assert!((8..36).contains(&fights), "{fights}");
    }
}
#[test]
fn a_fall_before_an_elder_is_paid_in_its_levels() {
    let mut run = Run::new(Class::Lal, 5);
    (run.night, run.falls) = (9, 1);
    end(&mut run, Outcome::Dead);
    assert_eq!((run.night, run.grudge), (9, 2));
    camp(&mut run);
    run.depart(0);
    let Stage::Map(r) = &run.stage else { panic!() };
    let old = run.met(&r[0])[0].clone();
    run.go(0);
    assert_eq!(old.level, run.tier() + 4, "2 above the night, 2 for the fall");
    assert_eq!(run.fight().unwrap().units[0].hunter, old);
    end(&mut run, Outcome::Goal);
    assert_eq!(run.grudge, 0);
}
#[test]
fn a_fall_costs_more_on_cold_nights_and_double_with_the_thread() {
    let mut run = Run::new(Class::Lal, 5);
    assert_eq!((run.toll(Goal::Seed), run.toll(Goal::Elder)), ((1, 0), (3, 0)), "the first one is cheap");
    run.falls = 1;
    assert_eq!((run.toll(Goal::Seed), run.toll(Goal::Elder)), ((3, 0), (3, 0)));
    run.cold = 2;
    assert_eq!(run.toll(Goal::Seed), (5, 0));
    run.hero.wear(Relic::Thread);
    assert_eq!(run.toll(Goal::Seed), (8, 1), "nights that are not there become levels");
}
#[test]
fn colder_nights_keep_their_word() {
    let fight = |cold: usize| {
        let mut run = Run::set_out(Class::Lal, 5, vec![], None, cold);
        eve(&mut run);
        (run.hero.hp, run.hero.max_hp) = (10, 60);
        let mut away = run.clone();
        away.stage = Stage::Home;
        away.night = 2;
        away.sleep();
        let rest = away.hero.hp;
        on(&mut run);
        let f = run.fight().unwrap();
        (f.units[1].hunter.level, rest, f.night, f.units[0].max_hp)
    };
    let (warm, one, three, four, five) = (fight(0), fight(1), fight(3), fight(4), fight(5));
    assert_eq!((warm.0 + 1, warm.1, warm.2), (one.0, 60, NIGHT));
    assert_eq!((three.1, three.2, four.2), (40, NIGHT, NIGHT - 1));
    assert_eq!((one.3, five.3), (four.3, four.3 * 4 / 3));
}
#[test]
fn a_fire_heals_half_and_home_heals_all() {
    let mut run = with_fox(3);
    end(&mut run, Outcome::Goal);
    home(&mut run);
    run.depart(0);
    run.beast.as_mut().unwrap().1 = true;
    run.hero.hp = 1;
    run.stage = Stage::Fire;
    run.choose_fire(0);
    assert_eq!((run.hero.hp, run.beast.as_ref().unwrap().1), (1 + run.hero.max_hp / 2, false));
    home(&mut run);
    assert_eq!(run.hero.hp, run.hero.max_hp);
    run.night = 9;
    run.sleep();
    assert_eq!(run.night, 9, "nobody sleeps past an Elder");
}
#[test]
fn a_map_shows_who_you_meet_and_every_stop_can_be_reached() {
    for seed in 0..60 {
        let mut run = Run::new(Class::Saye, seed);
        for step in 0..14 {
            end(&mut run, Outcome::Goal);
            if matches!(run.stage, Stage::End(_)) { break; }
            camp(&mut run);
            if let Stage::Home = run.stage {
                for t in &run.home.trips {
                    assert!(t.stops[0].goal != Goal::Hart || t.land == 3);
                    let all: Vec<usize> = (0..t.stops.len()).collect();
                    assert_eq!(t.open(), all, "seed {seed}");
                    assert!(t.stops.iter().filter(|s| s.next.is_empty()).count() == 1 && t.steps() as i32 <= (run.eve() - 1 - run.night).max(1));
                    assert!((0..t.steps()).all(|n| t.stops.iter().any(|s| s.step == n && s.kind.fight())), "a valley at every step");
                }
                let i = step % run.home.trips.len();
                run.depart(i);
            }
            while run.fight().is_none() {
                camp(&mut run);
                if let Stage::Home = run.stage { run.depart(0) }
                let Stage::Map(r) = run.stage.clone() else { panic!() };
                let Some(road) = r.last() else { let i = run.trip.as_ref().unwrap().ahead()[0]; run.go(i); continue };
                let mut met = run.met(road);
                run.go(road.stop);
                let f = run.fight().unwrap();
                let mut foes: Vec<_> = f.units.iter().filter(|u| u.foe()).map(|u| u.hunter.clone()).chain(f.play.iter().flat_map(|p| p.waiting.clone())).collect();
                // Out of a burrow the leader comes last.
                if f.plays(Scene::Burrow) { [&mut met, &mut foes].into_iter().for_each(|v| v.sort_by_key(|h| h.id)) }
                assert_eq!(met, foes, "seed {seed}");
                let few = road.echo.as_ref().is_some_and(|e| matches!(e.twist, Twist::Fewer | Twist::Friend));
                assert!(met.len() == if road.goal == Goal::Hart { 5 } else { room(run.depth()) + 2 * f.plays(Scene::Packs) as usize + SWARM * f.plays(Scene::Burrow) as usize } || few, "seed {seed}: {} at {:?}", met.len(), road.echo);
            }
        }
    }
}
#[test]
fn about_one_valley_in_three_has_a_scene() {
    let (mut with, mut all) = (0, 0);
    for seed in 0..40 {
        let mut run = Run::new(Class::Lal, seed);
        assert!(run.fight().unwrap().play.is_none(), "the first valley is plain");
        let mut seen: Vec<Scene> = vec![];
        for n in 0..16 {
            end(&mut run, Outcome::Goal);
            if matches!(run.stage, Stage::End(_)) { break; }
            on(&mut run);
            let f = run.fight().unwrap();
            if matches!(f.board.goal, Goal::Elder | Goal::Hart) { assert!(f.play.is_none()); continue; }
            let scene = f.play.as_ref().map(|p| p.scene);
            assert!(scene.is_none_or(|s| s.fits(f.board.goal)), "result: seed {seed}: {scene:?} on {:?}", f.board.goal);
            assert!(scene.is_none_or(|s| !run.scenes[1..].contains(&Some(s))), "result: seed {seed}: {scene:?} again after {:?}", run.scenes);
            (with, all) = (with + scene.is_some() as i32, all + 1);
            if let Some(s) = scene.filter(|s| !seen.contains(s)) { seen.push(s) }
            // Somebody you know may take its place once.
            assert!(n < 2 || !seen.is_empty() || run.scenes.len() < 3 || f.play.is_some() || run.trip.as_ref().unwrap().stops.iter().any(|s| s.echo.as_ref().is_some_and(|e| e.who.is_some())), "seed {seed}: no scene by valley {}", n + 2);
        }
        // Whatever way you take, you have seen a few of them by the end.
        assert!(seen.len() > 1, "seed {seed}: {seen:?}");
    }
    assert!((0.28..0.44).contains(&(with as f32 / all as f32)), "result: {with} of {all}");
}
#[test]
fn a_goal_pays_more_in_a_lair_and_a_point_for_the_hare() {
    let paid = |hares: usize, relic: Option<Relic>| {
        let mut run = Run::new(Class::Lal, 5);
        run.hard = true;
        let Stage::Fight(f) = &mut run.stage else { panic!() };
        f.hares.truncate(hares);
        f.hero.hp = 10;
        relic.into_iter().for_each(|r| f.hero.wear(r));
        end(&mut run, Outcome::Goal);
        (run.hero.xp, run.hero.hp)
    };
    assert_eq!((paid(1, None), paid(0, None)), ((GOAL_XP + LAIR_XP + 1, 14), (GOAL_XP + LAIR_XP, 14)));
    assert_eq!(paid(0, Some(Relic::Acorn)).1, 10, "the Acorn takes the healing");
}

// ---- breeding

#[test]
fn the_child_of_the_night_has_the_parents_you_choose() {
    let mut run = with_fox(4);
    let ids = foes(&run);
    judge(&mut run, &ids[1..], &[]);
    end(&mut run, Outcome::Goal);
    let d = dusk(&mut run);
    assert_eq!(d.mothers, ids[1..]);
    let (mother, wild) = (ids[2], d.stranger.clone().unwrap());
    let men: Vec<u32> = run.fathers(mother).iter().map(|h| h.id).collect();
    let mine = run.beast.as_ref().unwrap().0.id;
    let cub = run.other.as_ref().unwrap().0.id;
    assert!(men.len() == 5 && [ids[0], ids[1], mine, cub, wild.id].iter().all(|i| men.contains(i)), "all alive, your beasts and a stranger");
    assert!(d.grown.iter().all(|g| g.1.body != wild.body) && !run.tree.contains(&wild));
    run.mate(Some((mother, wild.id)));
    let d = dusk(&mut run);
    let she = &d.grown.iter().find(|g| g.1.id == mother).unwrap().1;
    assert_eq!((d.born.len(), &d.born[0]), (1, &child(she, &wild, d.born[0].id)));
    assert_eq!((d.born[0].body, d.born[0].gift, d.born[0].parents), (she.body, Some(wild.body.gift()), Some((mother, wild.id))));
    assert!(run.pack[0] == d.born[0] && run.pack.iter().all(|h| h.id != wild.id) && run.tree.contains(&wild));
    run.mate(Some((ids[1], mine)));
    assert_eq!(dusk(&mut run).born, d.born, "one child a night");
}
#[test]
fn close_family_never_has_a_child_together() {
    let mut run = with_fox(4);
    let ids = foes(&run);
    let mine = run.beast.as_ref().unwrap().0.id;
    run.beast.as_mut().unwrap().0.parents = Some((ids[2], 999));
    judge(&mut run, &ids[1..], &[]);
    end(&mut run, Outcome::Goal);
    dusk(&mut run);
    let with = |a: u32| run.fathers(a).iter().any(|h| h.id == mine);
    assert!(!with(ids[2]) && with(ids[1]), "your beast is a child of the one and a stranger to the other");
}
#[test]
fn only_the_spared_are_first_parents() {
    let mut run = Run::new(Class::Lal, 4);
    let ids = foes(&run);
    judge(&mut run, &ids[1..2], &[]);
    end(&mut run, Outcome::Goal);
    dusk(&mut run);
    run.mate(Some((ids[2], ids[0])));
    assert_eq!(dusk(&mut run).born[0].parents, Some((ids[1], ids[0])));
}
#[test]
fn without_mercy_the_two_that_hurt_you_most_breed() {
    let mut run = with_fox(4);
    let ids = foes(&run);
    let Stage::Fight(f) = &mut run.stage else { panic!() };
    (f.units[1].hunter.glory, f.units[2].hunter.glory) = (9, 5);
    end(&mut run, Outcome::Goal);
    dusk(&mut run);
    run.mate(None);
    let d = dusk(&mut run);
    assert_eq!((d.born[0].parents, run.rival), (Some((ids[1], ids[2])), Some(ids[1])));
}
#[test]
fn an_empty_valley_fills_with_new_bodies() {
    let mut run = Run::new(Class::Lal, 4);
    let ids = foes(&run);
    judge(&mut run, &[], &ids);
    end(&mut run, Outcome::Goal);
    assert!(run.fathers(ids[0]).is_empty());
    camp(&mut run);
    assert!(run.pack.is_empty());
    run.depart(0);
    let Stage::Map(r) = &run.stage else { panic!() };
    let mut kinds: Vec<_> = r[0].strangers.iter().map(|h| h.body as u8).collect();
    kinds.sort();
    kinds.dedup();
    assert_eq!(kinds.len(), room(run.depth()));
}
#[test]
fn a_child_never_carries_its_own_body_or_a_gift_twice() {
    let gifts = || [None].into_iter().chain(GIFTS.map(Some));
    for (a, b) in BODIES.iter().flat_map(|&a| BODIES.map(|b| (a, b))) {
        for (g, k) in gifts().flat_map(|g| gifts().map(move |k| (g, k))).filter(|&(g, _)| g != Some(a.gift())) {
            let c = child(&Hunter { gift: g, ..hunter(1, a, 3) }, &Hunter { gift: k, ..hunter(2, b, 5) }, 9);
            assert!(c.body == a && c.level == 3 && !c.has(a.gift()) && (c.gift != c.second || c.gift.is_none()), "{a:?} {g:?} x {b:?} {k:?}");
            assert!(a == b || c.has(b.gift()));
        }
    }
}
#[test]
fn survivors_rise_to_the_level_of_the_night_and_no_body_takes_over() {
    for seed in 0..60 {
        let mut run = Run::new(Class::Lal, seed);
        while run.elders < 3 {
            end(&mut run, Outcome::Goal);
            let (d, tier) = (dusk(&mut run), run.tier());
            assert!(d.grown.iter().all(|(a, b)| b.level == a.level.max(tier) && b.known && b.glory == 0));
            run.mate(None);
            let half = room(run.depth()).div_ceil(2);
            assert!(BODIES.iter().all(|b| run.pack.iter().filter(|h| h.body == *b).count() <= half) && run.pack.len() <= room(run.depth()));
            run.proceed();
            on(&mut run);
        }
    }
}
#[test]
fn honey_sends_the_spared_back_a_level_higher() {
    let mut run = Run::new(Class::Lal, 4);
    let ids = foes(&run);
    let Stage::Fight(f) = &mut run.stage else { panic!() };
    f.hero.wear(Relic::Honey);
    judge(&mut run, &ids[1..2], &[]);
    end(&mut run, Outcome::Goal);
    let d = dusk(&mut run);
    assert!(d.grown.iter().all(|(a, b)| b.level == a.level + (a.id == ids[1]) as i32));
}

// ---- your beast

#[test]
fn a_young_one_walks_with_you_and_its_blood_takes_root() {
    let mut run = Run::new(Class::Lal, 9);
    let mut last: Option<u32> = None;
    for _ in 0..8 {
        mercy(&mut run);
        end(&mut run, Outcome::Goal);
        dusk(&mut run);
        run.mate(None);
        let young = run.offers()[0].clone();
        run.adopt(young.id, false);
        assert!(run.pack.iter().all(|h| h.id != young.id) && run.grove.contains(&young.blood()));
        let known = |l: u32| run.home.den.iter().any(|k| k.h.id == l) || run.echoes.iter().any(|e| e.who.as_ref().is_some_and(|w| w.id == l));
        assert!(last.is_none_or(known), "the one before goes home, or waits below when there is no bed");
        assert!(run.pack.len() <= room(run.depth()));
        run.proceed();
        on(&mut run);
        let f = run.fight().unwrap();
        assert!(f.units.iter().any(|u| u.friend && u.id() == young.id) != f.plays(Scene::Duel), "a duel is between two");
        last = Some(young.id);
    }
}
#[test]
fn where_nobody_was_spared_the_child_runs_with_the_pack() {
    let mut run = Run::new(Class::Lal, 9);
    end(&mut run, Outcome::Goal);
    dusk(&mut run);
    run.mate(None);
    let Stage::Dusk(d) = &run.stage else { panic!() };
    let id = d.born.last().expect("somebody is always born").id;
    assert!(run.offers().is_empty());
    run.adopt(id, true);
    assert!(run.home.den.is_empty() && run.pack.iter().any(|h| h.id == id));
}
#[test]
fn a_freed_cub_can_walk_with_you() {
    let mut run = Run::new(Class::Lal, 9);
    let Stage::Fight(f) = &mut run.stage else { panic!() };
    f.units.push(Unit::new(hunter(77, Body::Moth, 1), f.at, true));
    end(&mut run, Outcome::Goal);
    dusk(&mut run);
    assert_eq!(run.offers()[0].id, 77);
    run.adopt(77, false);
    assert_eq!(run.beast.as_ref().unwrap().0.id, 77);
}
#[test]
fn a_beast_keeps_the_age_it_ate_through_goals_and_falls() {
    let mut run = with_fox(4);
    let Stage::Fight(f) = &mut run.stage else { panic!() };
    f.units.iter_mut().find(|u| u.friend).unwrap().hunter.fed = 1;
    for o in [Outcome::Goal, Outcome::Dead, Outcome::Failed] {
        end(&mut run, o);
        on(&mut run);
        let f = run.fight().unwrap();
        assert_eq!(f.units.iter().find(|u| u.friend).unwrap().hunter.stage(), 1, "{o:?}");
    }
}
#[test]
fn the_horn_keeps_two_beasts() {
    let mut run = with_fox(4);
    let Stage::Fight(f) = &mut run.stage else { panic!() };
    f.hero.wear(Relic::Horn);
    let fox = run.beast.as_ref().unwrap().0.id;
    let mut mine = vec![fox];
    for _ in 0..3 {
        mercy(&mut run);
        end(&mut run, Outcome::Goal);
        dusk(&mut run);
        run.mate(None);
        let young = run.offers()[0].id;
        run.adopt(young, false);
        assert!(mine.iter().all(|&m| run.beast.iter().chain(&run.other).any(|b| b.0.id == m) || run.home.den.iter().any(|k| k.h.id == m) || run.echoes.iter().any(|e| e.who.as_ref().is_some_and(|w| w.id == m))), "nobody is lost");
        mine = run.beast.iter().chain(&run.other).map(|b| b.0.id).collect();
        assert!(mine.len() == 2 && mine.contains(&young));
        run.proceed();
        on(&mut run);
        let f = run.fight().unwrap();
        assert!(mine.iter().all(|&m| f.unit(m).is_some_and(|u| u.friend)));
    }
}

// ---- Elders

#[test]
fn the_first_one_you_spare_becomes_the_elder() {
    let mut run = Run::new(Class::Lal, 5);
    let ids = foes(&run);
    judge(&mut run, &ids[1..], &[]);
    assert!(run.grove.len() == 2, "its blood takes root at once");
    let Stage::Fight(f) = &mut run.stage else { panic!() };
    f.spared[0].fed = 1;
    eve(&mut run);
    assert_eq!(run.heir().unwrap().id, ids[1]);
    // Wherever it has been since.
    run.pack.retain(|h| h.id != ids[1]);
    on(&mut run);
    let f = run.fight().unwrap();
    let old = &f.units[0];
    assert!(old.id() == ids[1] && old.crowned && old.hunter.fed == 1 && f.units.iter().filter(|u| u.foe()).count() == room(run.depth()));
    assert!(old.hunter.gift.is_some() && old.hunter.second.is_some() && old.hunter.level == run.tier() + 2);
    // Spared once more, it will stand beside the Hart.
    judge(&mut run, &ids[1..2], &[]);
    end(&mut run, Outcome::Goal);
    assert!(!run.line.contains(&ids[2]), "a new region, a new line");
    camp(&mut run);
    (run.night, run.elders) = (39, 3);
    let met = run.met(&Road { goal: Goal::Hart, hard: false, strangers: vec![], board: Board::make(Goal::Hart, [9; 2], 3, &mut Dice(1)), nights: 1, stop: 0, echo: None });
    assert_eq!((met[0].body, met[1].id, met.len()), (Body::Hart, ids[1], 5));
}
#[test]
fn a_finished_heir_leaves_its_place_to_the_next() {
    let mut run = Run::new(Class::Lal, 5);
    let ids = foes(&run);
    judge(&mut run, &ids[1..], &[]);
    end(&mut run, Outcome::Goal);
    on(&mut run);
    if foes(&run).contains(&ids[1]) {
        judge(&mut run, &[], &ids[1..2]);
    }
    end(&mut run, Outcome::Goal);
    assert_eq!(run.heir().map(|h| h.id), Some(ids[2]));
}
#[test]
fn an_elder_leaves_a_choice_of_three_relics() {
    let mut run = Run::new(Class::Lal, 5);
    eve(&mut run);
    on(&mut run);
    let Stage::Fight(f) = &mut run.stage else { panic!() };
    f.hero.wear(Relic::Honey);
    (f.hero.xp, f.hero.level) = (0, 1);
    f.hares.clear();
    end(&mut run, Outcome::Goal);
    // First what it held, then the relic, a boon, the family, a page and the way home.
    assert!(matches!(run.stage, Stage::Spoils(_)));
    run.proceed();
    let Stage::Relic(r) = run.stage.clone() else { panic!("no relic") };
    assert!(r.len() == 3 && r[0] != r[1] && r[1] != r[2] && r[0] != r[2] && !r.contains(&Relic::Honey));
    run.choose_relic(3);
    assert!(matches!(run.stage, Stage::Relic(_)), "there is no fourth");
    run.choose_relic(1);
    assert!(run.hero.relics == [Relic::Honey, r[1]] && run.news.contains(&News::Got(r[1])) && run.hero.slots() >= 2);
    let mut seen = vec![];
    while !matches!(run.stage, Stage::Home) {
        seen.push(matches!(run.stage, Stage::Boon(_)));
        assert!(!matches!(run.stage, Stage::Relic(_)));
        if seen[seen.len() - 1] { run.choose_boon(0) } else { run.proceed() }
    }
    assert_eq!((seen, run.pages), (vec![true, false, false], 1), "6 XP are one level");
}
#[test]
fn an_elder_that_fells_you_leaves_nothing_and_still_lies_behind_you() {
    let mut run = Run::new(Class::Lal, 5);
    eve(&mut run);
    on(&mut run);
    end(&mut run, Outcome::Dead);
    assert_eq!((run.elders, run.night, run.grudge), (1, 13, 0));
    assert!(!matches!(run.stage, Stage::Relic(_)) && run.hero.relics.is_empty());
}

// ---- boons and tales

#[test]
fn boons_come_from_the_blood_of_whoever_you_met() {
    for seed in 0..80 {
        let mut run = Run::new(Class::Boran, seed);
        let ids = foes(&run);
        judge(&mut run, &ids[1..2], &[]);
        let blood = run.fight().unwrap().spared[0].body.gift();
        let Stage::Fight(f) = &mut run.stage else { panic!() };
        f.hero.xp = 200;
        end(&mut run, Outcome::Goal);
        let mut first = true;
        run.proceed();
        while let Stage::Boon(b) = run.stage.clone() {
            assert!(!first || b[0].blood() == blood, "the spared one offers first");
            first = false;
            assert!(b.len() == 3 && b.iter().any(|x| x.blood() != b[0].blood()), "{b:?}");
            for (i, x) in b.iter().enumerate() {
                assert!(!b[..i].contains(x) && !run.hero.boon(*x));
                assert!(x.door() || run.hero.boons.iter().any(|o| o.door() && o.blood() == x.blood()), "{x:?} has no door");
            }
            let (level, hp, might) = (run.hero.level, run.hero.max_hp, run.hero.might);
            run.choose_boon(seed as usize % 3);
            assert_eq!((run.hero.level, run.hero.max_hp, run.hero.might), (level + 1, hp + 4, might + 1));
        }
        assert!(run.hero.boons.len() > 5);
    }
}
#[test]
fn relics_shut_out_the_boons_they_would_kill() {
    let mut run = Run::new(Class::Boran, 1);
    [Relic::Thorns, Relic::Horn].into_iter().for_each(|r| run.hero.wear(r));
    let Stage::Fight(f) = &mut run.stage else { panic!() };
    (f.hero, f.hero.xp) = (run.hero.clone(), 400);
    end(&mut run, Outcome::Goal);
    run.proceed();
    while let Stage::Boon(b) = run.stage.clone() {
        assert!(b.iter().all(|b| b.blood() != Gift::Shell));
        run.choose_boon(0);
    }
}
#[test]
fn every_tale_ends_both_ways() {
    for (t, i) in TALES.into_iter().flat_map(|t| [(t, 0), (t, 1)]) {
        let mut run = with_fox(3);
        end(&mut run, Outcome::Goal);
        home(&mut run);
        run.depart(0);
        run.hero.learned = vec![Known::plain(Skill::Quake, 1)];
        (run.night, run.hero.wide, run.hero.hp) = (6, true, 5);
        run.beast.as_mut().unwrap().1 = true;
        assert!(t.fits(&run) && t.open(&run, i), "{t:?} {i}");
        let was = run.clone();
        run.stage = Stage::Tale(t);
        run.choose_tale(2);
        assert!(matches!(run.stage, Stage::Tale(_)), "there are two ways");
        run.choose_tale(i);
        assert!(!matches!(run.stage, Stage::Tale(_)) && run.sound(), "{t:?} {i}");
        let (h, o) = (&run.hero, &was.hero);
        assert!(h.hp > 0 && h.hp <= h.max_hp && run.night < run.eve());
        let (fox, pet) = (was.beast.clone().unwrap().0, run.beast.clone().unwrap().0);
        assert!(match (t, i) {
            (Tale::Well, 0) => h.hp == h.max_hp,
            (Tale::Well, _) => h.xp == o.xp + 6,
            (Tale::Snare, 0) => pet.id != fox.id && pet.gift.is_some() && run.home.den.iter().any(|k| k.h.id == fox.id) && run.grove.contains(&pet.blood()),
            (Tale::Snare, _) => h.learned.iter().any(|k| k.gift.is_some()) && run.pack == was.pack,
            (Tale::Truce, 0) => run.pack.len() + 1 == was.pack.len() && was.pack.iter().all(|p| run.pack.iter().any(|r| r.level >= p.level)),
            (Tale::Truce, _) => pet.gift.is_some() && run.pack == was.pack,
            (Tale::Cloak, 0) => (h.might, h.max_hp) == (o.might + 2, o.max_hp - 8),
            (Tale::Cloak, _) => (h.max_hp, h.hp) == (o.max_hp + 8, o.hp + 8),
            (Tale::Mirror, 0) => run.night == 3,
            (Tale::Mirror, _) => h.learned[0].gifts() == 1,
            (Tale::Root, 0) => (h.xp, run.night) == (o.xp + 9, 9),
            (Tale::Root, _) => h.hp == o.hp + h.max_hp / 2 && !run.beast.as_ref().unwrap().1,
        }, "{t:?} {i}");
        assert!(h.relics.is_empty(), "no tale pays a relic");
    }
}
#[test]
fn a_meeting_costs_and_gives_what_it_says() {
    let mut kinds = std::collections::HashSet::new();
    for seed in 0..400 {
        let mut run = with_fox(seed);
        end(&mut run, Outcome::Goal);
        home(&mut run);
        run.depart(0);
        (run.sack.amber, run.sack.parts, run.hero.tools) = (99, [3; 6], vec![Tool::Salt]);
        // The way there, and somebody beside it.
        let i = run.trip.as_ref().unwrap().ahead()[0];
        run.trip.as_mut().unwrap().stops[i].kind = Kind::Tale;
        run.stage = Stage::Map(vec![]);
        run.tales.clear();
        let night = run.night;
        run.go(i);
        assert!(run.night == night + 1);
        let Stage::Meet(m) = run.stage.clone() else { panic!() };
        assert!(m.ways.len() == 2 && m.ways[0].1 != m.ways[1].1 && !m.text.contains('{'));
        kinds.insert((std::mem::discriminant(&m.ways[0].0), std::mem::discriminant(&m.ways[0].1)));
        let (was, w) = (run.clone(), seed as usize % 3);
        run.choose_meet((w < 2).then_some(w));
        assert!(!matches!(run.stage, Stage::Meet(_)) && run.sound());
        if w == 2 { assert_eq!((run.sack.amber, run.hero.xp), (99, was.hero.xp)); continue; }
        let paid = if let Cost::Amber(n) = m.ways[w].0 { n } else { 0 };
        let got = if let Gain::Amber(n) = m.ways[w].1 { n } else { 0 };
        assert_eq!(run.sack.amber, 99 - paid + got);
        if m.ways[w].1 == Gain::Kin { assert!(run.home.den.iter().any(|k| k.h.id == m.who.id) && run.grove.contains(&m.who.blood())) }
    }
    assert!(kinds.len() > 25, "only {} kinds of deals", kinds.len());
}

// ---- the village

fn villager(seed: u64) -> Run {
    let mut run = with_fox(seed);
    end(&mut run, Outcome::Goal);
    home(&mut run);
    run.home.amber = 999;
    run.home.den.clear();
    run
}
#[test]
fn an_errand_brings_something_or_a_cage() {
    let (mut fine, mut caught, mut hoped) = (0, 0, 0);
    for seed in 0..300 {
        let mut run = villager(seed);
        run.house(hunter(500, BODIES[seed as usize % 6], 3));
        let e = run.home.errands[0].clone();
        hoped += run.chance(&hunter(500, BODIES[seed as usize % 6], 3), &e);
        let was = run.home.clone();
        run.dispatch(500, 0);
        assert!(run.home.den.is_empty() && run.home.errands.len() == 2 && run.home.full() == (run.home.beds() == 1));
        for _ in 0..=e.nights { if !run.home.away.is_empty() { run.sleep() } }
        assert!(run.home.away.is_empty() && run.home.tidings.iter().any(|t| t.who.as_ref().is_some_and(|w| w.id == 500)));
        if run.home.caught.iter().any(|c| c.0.id == 500) {
            caught += 1;
            assert!(run.home.trips.iter().any(|t| matches!(&t.prize, Prize::Kin(h) if h.id == 500) && t.stops.last().unwrap().goal == Goal::Cage), "you can go and get it");
        } else if run.home.den.iter().any(|k| k.h.id == 500) {
            fine += 1;
            let more = run.home.amber > was.amber || run.home.stash.len() > was.stash.len() || run.home.parts != was.parts || run.home.stalked || run.echoes.len() > 0 || !run.home.tools.is_empty();
            assert!(more || !run.home.tidings.iter().any(|t| t.good && t.got.is_some()));
        }
    }
    assert!(fine > 150 && caught > 10, "{fine} came back, {caught} were caught, {} expected", hoped / 100);
}
#[test]
fn prices_fall_with_every_piece_you_sell() {
    let mut run = villager(7);
    let piece = Item::make(&mut Dice(4), 3, 2, Some(Slot::Coat), Some(Gift::Shell));
    run.home.stash = vec![piece.clone(); 4];
    let mut paid = vec![];
    for _ in 0..4 {
        let was = run.home.amber;
        run.sell(0);
        paid.push(run.home.amber - was);
    }
    assert!(paid.is_sorted_by(|a, b| a >= b) && paid[0] > paid[3], "{paid:?}");
    // Nobody gets rich by carrying things from the shelf to the counter.
    for i in 0..run.home.wares.len() {
        let mut run = run.clone();
        let was = run.home.amber;
        assert!(run.buy(i));
        if !run.home.stash.is_empty() { run.sell(0); }
        assert!(run.home.amber <= was);
    }
}
#[test]
fn a_slip_at_the_counter_can_be_undone() {
    let mut run = villager(7);
    let piece = Item::make(&mut Dice(4), 3, 2, Some(Slot::Coat), Some(Gift::Shell));
    run.home.stash = vec![piece.clone()];
    let was = run.home.amber;
    run.sell(0);
    assert!(run.home.stash.is_empty() && run.home.amber > was);
    assert!(run.buy(0) && run.home.stash == [piece] && run.home.amber == was);
}
#[test]
fn the_forge_the_chest_and_the_houses() {
    let mut run = villager(8);
    assert!(!run.forge(Gift::Swift), "there is no forge yet");
    assert!(run.build(House::Forge) && run.home.level(House::Forge) == 1);
    run.home.parts = [2; 6];
    assert!(run.forge(Gift::Swift) && !run.forge(Gift::Shell), "one after the other");
    assert!(run.home.forged.iter().all(|i| i.blood == Gift::Swift) && run.home.parts[0] == 0);
    let glove = run.home.forged[0].clone();
    run.choose_forged(0);
    assert_eq!(run.home.stash, [glove.clone()]);
    run.wear(0);
    assert!(run.home.stash.is_empty() && run.hero.worn[0].as_ref() == Some(&glove));
    run.home.amber = 0;
    assert!(!run.build(House::Tower) && !run.buy(0), "nothing is free");
    run.home.stash = vec![glove; STASH];
    run.home.amber = 999;
    let i = run.home.wares.iter().position(|w| matches!(w.good, Good::Item(_))).unwrap();
    assert!(!run.buy(i), "the chest is full");
}

// ---- everything at once

/// Any one thing you can do in the village or at the Tinker's cart, wise or not.
fn errand(run: &mut Run, d: &mut Dice) {
    let ids: Vec<u32> = run.home.den.iter().map(|k| k.h.id).collect();
    let any = |d: &mut Dice| ids.get(d.pick(ids.len().max(1))).copied().unwrap_or(0);
    match d.pick(16) {
        0 => { run.buy(d.pick(8)); }
        1 => run.sell(d.pick(6)),
        2 => run.sell_part(GIFTS[d.pick(6)]),
        3 => run.wear(d.pick(6)),
        4 => run.unwear(d.pick(3)),
        5 => { run.build(HOUSES[d.pick(4)]); }
        6 => { run.forge(GIFTS[d.pick(6)]); }
        7 => run.choose_forged(d.pick(3)),
        8 => { run.deliver(d.pick(3)); }
        9 => run.walk_with(Some(any(d))),
        10 => run.walk_with(None),
        11 => run.free(any(d)),
        12 | 13 => run.dispatch(any(d), d.pick(3)),
        14 => run.sleep(),
        _ => run.home.amber += 20,
    }
}
#[test]
fn any_descent_keeps_the_rules() {
    let mut over = 0;
    for seed in 0..300u64 {
        let mut dice = Dice(seed);
        let with = (seed % 4 == 1).then_some((Body::Fox, Some(Gift::Wings)));
        let mut run = Run::set_out([Class::Lal, Class::Boran, Class::Saye][seed as usize % 3], seed, vec![], with, seed as usize % 2 * 5);
        // Half of them are sturdy enough to win valleys by chance and see all the boons.
        if seed % 4 > 1 && let Stage::Fight(f) = &mut run.stage {
            (f.hero.hp, f.hero.max_hp) = (400, 400);
        }
        for step in 0..4000 {
            let why = format!("seed {seed} step {step} night {}", run.night);
            match run.stage.clone() {
                Stage::Fight(f) if f.over.is_some() => run.leave(),
                Stage::Fight(f) => {
                    let all = acts(&f);
                    let a = all[dice.pick(all.len())];
                    let told = (a == Act::End).then(|| f.forecast());
                    let ev = run.act(a).unwrap_or_else(|e| panic!("{why}: {a:?} {e}"));
                    let f = run.fight().unwrap();
                    if let Some(t) = told {
                        foretold(&t, &ev, f, &why);
                    }
                    holds(f, &why);
                    assert!(run.sound(), "{why}");
                    continue;
                }
                Stage::Relic(r) => run.choose_relic(dice.pick(r.len())),
                Stage::Boon(b) => run.choose_boon(dice.pick(b.len())),
                Stage::Dusk(d) => {
                    let pair = d.mothers.first().map(|_| {
                        let a = d.mothers[dice.pick(d.mothers.len())];
                        let all = run.fathers(a);
                        (a, all[dice.pick(all.len())].id)
                    });
                    run.mate(pair);
                    let young = run.offers();
                    if !young.is_empty() && dice.pick(2) == 0 {
                        run.adopt(young[dice.pick(young.len())].id, dice.pick(2) == 0);
                    }
                    assert!(run.pack.len() <= room(run.depth()), "{why}: a pack of {}", run.pack.len());
                    run.proceed();
                }
                Stage::Map(_) => {
                    let ahead = run.trip.as_ref().unwrap().ahead();
                    if dice.pick(5) == 0 { run.go_home() }
                    run.go(ahead[dice.pick(ahead.len())]);
                }
                Stage::Spoils(_) | Stage::Page(_) => run.proceed(),
                Stage::Fire => { let i = dice.pick(3); run.choose_fire(if i == 1 && run.beast.is_none() { 0 } else { i }) }
                Stage::Meet(m) => { let i = dice.pick(m.ways.len() + 1); run.choose_meet((i < m.ways.len() && run.can_pay(&m.ways[i].0)).then_some(i)) }
                Stage::Tinker(_) => { errand(&mut run, &mut dice); if dice.pick(3) == 0 { run.proceed() } }
                Stage::Home => { errand(&mut run, &mut dice); if dice.pick(8) == 0 { run.depart(dice.pick(3)) } }
                Stage::Tale(t) => {
                    let ways: Vec<_> = (0..2).filter(|&i| t.open(&run, i)).collect();
                    assert!(!ways.is_empty(), "{why}: {t:?} has no way out");
                    run.choose_tale(ways[dice.pick(ways.len())]);
                }
                Stage::End(_) => {
                    over += 1;
                    break;
                }
            }
            // A descent goes on from its save as if nothing had happened.
            let saved = serde_json::to_string(&run).unwrap();
            run = serde_json::from_str(&saved).unwrap();
            assert_eq!(serde_json::to_string(&run).unwrap(), saved, "{why}");
            assert!(run.sound() && run.hero.hp <= run.hero.max_hp && (run.hero.hp > 0 || matches!(run.stage, Stage::End(_))), "{why}: {} of {} HP, {} Elders", run.hero.hp, run.hero.max_hp, run.elders);
            let h = &run.home;
            assert!(h.amber >= 0 && run.sack.amber >= 0 && h.stash.len() <= STASH && h.den.len() + h.away.len() <= h.beds() && h.parts.iter().chain(&run.sack.parts).all(|&n| n >= 0) && run.hero.tools.len() <= POCKETS && run.echoes.len() <= 5, "{why}: {h:?}");
            let mine = h.den.iter().map(|k| &k.h).chain(h.away.iter().map(|a| &a.h)).chain(h.caught.iter().map(|c| &c.0));
            let mut ids: Vec<u32> = run.pack.iter().chain(run.beast.iter().chain(&run.other).map(|b| &b.0)).chain(mine).map(|h| h.id).collect();
            ids.sort();
            assert!(ids.windows(2).all(|w| w[0] != w[1]), "{why}: somebody is in two places");
        }
    }
    assert!(over > 280, "only {over} descents came to an end");
}

/// However long the descent and however bare the Grove, a new level never leaves you in front of an empty page.
#[test]
fn a_level_always_has_a_way_on() {
    let mut run = Run::new(Class::Boran, 3);
    run.hero.wear(Relic::Thorns);
    end(&mut run, Outcome::Goal);
    for _ in 0..25 {
        run.hero.xp = run.hero.need();
        run.proceed();
        if let Stage::Boon(b) = &run.stage {
            assert!(!b.is_empty());
            run.choose_boon(0);
        }
    }
    assert!(run.hero.level > 20 && matches!(run.stage, Stage::Dusk(_) | Stage::Home | Stage::Page(_)), "{:?}", run.hero.level);
}

/// Whoever finishes everybody can still look at the night of the Elder.
#[test]
fn an_elder_without_a_pack_can_be_looked_at() {
    let mut run = Run::new(Class::Lal, 3);
    run.pack.clear();
    run.line.clear();
    let road = Road { goal: Goal::Elder, hard: false, strangers: vec![], board: Board::first(&mut Dice(1)), nights: 1, stop: 0, echo: None };
    assert!(run.met(&road).is_empty());
}
