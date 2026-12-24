//! Who they are to you: lives, hearts, what is said, and that none of it is ever made up.
mod common;
#[path = "common/steward.rs"]
mod steward;
use common::*;
use nights_rules::*;
use std::collections::{BTreeMap, BTreeSet};

/// Everybody anywhere, as the save has them.
fn find(run: &Run, id: u32) -> Option<Hunter> {
    let board = run.fight().into_iter().flat_map(|f| f.units.iter().map(|u| &u.hunter).chain(&f.finished).chain(&f.spared));
    // Whoever lived through the last valley is a night older than the pack knows.
    let d = if let Stage::Dusk(d) = &run.stage { Some(&**d) } else { run.dusk.as_ref() };
    let dusk = d.into_iter().flat_map(|d| d.grown.iter().map(|g| &g.1).chain(&d.born).chain(&d.freed).chain(&d.stranger).chain(&d.finished)).cloned();
    dusk.chain(board.chain(run.alive()).cloned()).chain(run.tree.iter().rev().cloned()).find(|h| h.id == id)
}
fn walks(run: &Run, id: u32) -> bool {
    run.beast.iter().chain(&run.other).any(|b| b.0.id == id)
}
fn sleeps(run: &Run, id: u32) -> bool {
    run.home.den.iter().any(|k| k.h.id == id)
}
fn land(run: &Run) -> usize {
    match run.fight().map(|f| f.board.goal) { Some(Goal::Elder) => 4, Some(Goal::Hart) => 5, _ => run.trip.as_ref().unwrap().land }
}
/// Whether a deed that appeared between two looks at a winter really happened in between. Knows nothing of how it is written down.
fn true_of(old: &Run, new: &Run, ev: &[Event], id: u32, d: &Deed) -> bool {
    let unit = |run: &Run, id: u32| run.fight().and_then(|f| f.unit(id)).cloned();
    let over = old.fight().and_then(|f| f.over);
    let past = |f: fn(&Deed) -> bool| old.life(id).deeds.iter().rev().find(|d| f(&d.1)).cloned();
    let errand = || old.home.away.iter().find(|a| a.h.id == id).filter(|a| a.back <= new.night);
    let told = |word: &str| new.home.tidings.iter().any(|t| t.who.as_ref().is_some_and(|w| w.id == id) && t.text.contains(word));
    let related = |x: u32, rel: &str| kin(&find(new, id).unwrap(), &find(old, x).unwrap()) == Some(rel);
    let beside = |run: &Run| unit(run, id).is_some_and(|u| u.friend);
    // Somebody may wait at a stop of this trip whom the longer list has already forgotten.
    let waits = |t: Twist| old.echoes.iter().chain(old.trip.iter().flat_map(|t| t.stops.iter().filter_map(|s| s.echo.as_ref()))).any(|e| e.twist == t && e.who.as_ref().is_some_and(|w| w.id == id));
    let sets_out = matches!(old.stage, Stage::Map(_)) && old.trip.as_ref().is_some_and(|t| t.at.is_none()) && new.trip.as_ref().is_some_and(|t| t.at.is_some());
    let waits_new = |run: &Run, id: u32| run.echoes.iter().any(|e| e.twist == Twist::Friend && e.who.as_ref().is_some_and(|w| w.id == id));
    match d {
        Deed::With => old.night == 1 && walks(new, id),
        Deed::Back(n) => *n > 0 && old.night - n <= new.night,
        Deed::Scarf => old.night == 1 && beside(new) && find(new, id).unwrap().minas(),
        Deed::Met(p) => unit(new, id).is_some_and(|u| !u.friend) && land(new) == *p && old.life(id).deeds.is_empty(),
        Deed::Path(p) => matches!(&old.stage, Stage::Meet(m) if m.who.id == id) && old.trip.as_ref().unwrap().land == *p,
        Deed::Helped => matches!(&old.stage, Stage::Meet(m) if m.who.id == id) && new.echoes.iter().any(|e| e.twist == Twist::Friend && e.who.as_ref().unwrap().id == id),
        Deed::Born(a, b, _) => find(new, id).unwrap().parents == Some((*a, *b)) && old.life(id).deeds.is_empty() && !old.tree.iter().any(|h| h.id == id),
        Deed::Child(c, x) => { let p = find(new, *c).unwrap().parents.unwrap(); p == (id, *x) || p == (*x, id) }
        // The harm adds up over one valley, blow by blow, in the hunter's own count.
        Deed::Bit(n) => *n > 0 && unit(new, id).or(unit(old, id)).is_some_and(|u| u.hunter.glory == *n),
        Deed::Felled(p) => over == Some(Outcome::Dead) && old.fight().unwrap().last == Some(id) && land(old) == *p && old.falls + 1 == new.falls,
        Deed::Took(i) => over == Some(Outcome::Dead) && old.fight().unwrap().unit(id).is_none_or(|u| u.hunter.loot.is_none()) && new.echoes.iter().filter_map(|e| e.who.as_ref()).any(|h| h.id == id && h.loot.as_ref().is_some_and(|l| l.name.contains(i.as_str()))),
        Deed::Returned(i) => old.fight().unwrap().finished.iter().chain(&old.fight().unwrap().spared).any(|h| h.id == id && h.loot.as_ref().unwrap().name.contains(i.as_str())),
        Deed::Spared => ev.iter().any(|e| matches!(e, Event::Spared(i, _) if *i == id)) && old.fight().unwrap().kneeling.contains(&id),
        Deed::Taught(s) => ev.iter().any(|e| matches!(e, Event::Spared(i, Some(k)) if *i == id && k.skill == *s)) && new.fight().unwrap().hero.learned.iter().any(|l| l.skill == *s),
        Deed::Finished(p) => ev.iter().any(|e| matches!(e, Event::Finished(i, _) if *i == id)) && land(old) == *p,
        Deed::Grief(x, rel, there) => ev.iter().any(|e| matches!(e, Event::Finished(i, _) if i == x)) && related(*x, rel) && unit(new, id).is_some() == *there,
        Deed::Grace(x, rel) => ev.iter().any(|e| matches!(e, Event::Spared(i, _) if i == x)) && related(*x, rel) && unit(new, id).is_some(),
        Deed::Ate(grew) => ev.iter().any(|e| matches!(e, Event::Eat(i, _, g) if *i == id && g == grew)),
        Deed::Grown(n) => over.is_some() && find(new, id).unwrap().stage() == *n && find(old, id).unwrap().stage() < *n,
        Deed::Led(p) => new.fight().unwrap().board.goal == Goal::Alpha && unit(new, id).unwrap().crowned && land(new) == *p,
        Deed::Crowned => new.fight().unwrap().board.goal == Goal::Elder && unit(new, id).unwrap().crowned,
        Deed::Hunted(p) => waits(Twist::Avenger) && unit(new, id).is_some_and(|u| u.foe()) && land(new) == *p,
        Deed::Came(p) => waits(Twist::Friend) && beside(new) && land(new) == *p,
        Deed::Freed(p) => over == Some(Outcome::Goal) && beside(old) && old.fight().unwrap().board.goal == Goal::Cage && !walks(old, id) && land(old) == *p,
        Deed::Rescued(n, p) => over == Some(Outcome::Goal) && beside(old) && old.home.caught.iter().any(|c| c.0.id == id && c.1 == *p) && *n == (old.night - past(|d| matches!(d, Deed::Caged(_))).unwrap().0).max(1),
        Deed::Snare(p) => matches!(old.stage, Stage::Tale(Tale::Snare)) && walks(new, id) && old.trip.as_ref().unwrap().land == *p,
        Deed::Watched(s) => matches!(old.stage, Stage::Tale(Tale::Snare)) && new.hero.learned.iter().any(|l| l.skill == *s),
        // Written down on the stairs, not at every click in the Den.
        Deed::Walks => walks(new, id) && (!walks(old, id) || sets_out),
        Deed::Home => sleeps(new, id) && !sleeps(old, id),
        Deed::NoBed => old.home.full() && !sleeps(new, id) && new.echoes.iter().any(|e| e.who.as_ref().is_some_and(|w| w.id == id)),
        Deed::Won(g, p) => over == Some(Outcome::Goal) && beside(old) && old.fight().unwrap().board.goal == *g && land(old) == *p,
        Deed::Down => over == Some(Outcome::Goal) && beside(old) && land(old) == 5,
        Deed::Beside(x, p) => over == Some(Outcome::Goal) && beside(old) && unit(old, *x).is_some_and(|u| u.friend) && land(old) == *p,
        Deed::Fell(p) => ev.contains(&Event::Fell(id)) && beside(old) && unit(new, id).is_none() && land(old) == *p,
        Deed::Shield(by) => ev.contains(&Event::Shield(id, *by)) && beside(old) && old.bond(id) == HEARTS && unit(old, *by).is_some_and(|u| !u.friend) && new.fight().unwrap().hero.hp > 0,
        Deed::Dug(n, p) => errand().is_some_and(|a| a.errand.job == Job::Amber && a.errand.land == *p) && told(&n.to_string()),
        Deed::Found(i, p) => errand().is_some_and(|a| a.errand.job == Job::Gear && a.errand.land == *p) && new.home.stash.iter().any(|s| s.name.contains(i.as_str())),
        Deed::Brought(g, p) => errand().is_some_and(|a| a.errand.job == Job::Parts(*g) && a.errand.land == *p) && new.home.parts[*g as usize] > old.home.parts[*g as usize],
        Deed::Marked(p) => errand().is_some_and(|a| a.errand.job == Job::Scout && a.errand.land == *p) && told("marked"),
        Deed::Stalked => errand().is_some_and(|a| a.errand.job == Job::Stalk) && new.home.stalked,
        Deed::Stole(i) => errand().is_some_and(|a| a.errand.job == Job::Steal) && new.home.stash.iter().any(|s| s.name.contains(i.as_str())),
        Deed::Late(p) => errand().is_some_and(|a| a.errand.job == Job::Steal && a.errand.land == *p) && told("too late"),
        Deed::Mouth(t) => errand().is_some() && new.home.tidings.iter().any(|n| n.got == Some(Good::Tool(*t)) && n.who.as_ref().unwrap().id == id),
        Deed::Limped(p) => errand().is_some_and(|a| a.errand.land == *p) && new.home.den.iter().any(|k| k.h.id == id && k.tired > new.night),
        Deed::Caged(p) => errand().is_some() && new.home.caught.iter().any(|c| c.0.id == id && c.1 == *p),
        Deed::Left(n) => old.home.caught.iter().any(|c| c.0.id == id && c.2 <= new.night && *n == (c.2 - past(|d| matches!(d, Deed::Caged(_))).unwrap().0).max(1)) && new.home.caught.iter().all(|c| c.0.id != id),
        Deed::Strayed(p, fine) => errand().is_some_and(|a| a.errand.land == *p) && told("was gone again") == *fine && old.bond(id) == 0 && !sleeps(new, id) && new.pack.iter().any(|h| h.id == id),
        Deed::Shared(x, p) => [id, *x].iter().all(|i| new.home.away.iter().any(|a| a.h.id == *i && a.errand.land == *p)),
        Deed::Pet => new.lore.petted && !old.lore.petted && new.bond(id) == old.bond(id) + 1,
        Deed::Passed(x) if sets_out => sleeps(old, id) && walks(old, *x) && old.lore.walked.contains(&id) && !old.lore.walked.contains(x),
        Deed::Passed(x) => walks(old, id) && !walks(new, id) && walks(new, *x) && !walks(old, *x),
        Deed::Given(f) => sleeps(old, id) && !sleeps(new, id) && old.home.orders.iter().any(|o| o.folk == *f && matches!(o.want, Want::Kin(_))),
        Deed::LetGo => sleeps(old, id) && !sleeps(new, id) && new.echoes.iter().any(|e| e.twist == Twist::Friend && e.who.as_ref().is_some_and(|w| w.id == id)),
        Deed::Trained => matches!(old.stage, Stage::Fire) && old.beast.as_ref().unwrap().0.level + 1 == new.beast.as_ref().unwrap().0.level,
        Deed::Gifted(g) => matches!(old.stage, Stage::Tale(Tale::Truce)) && !old.beast.as_ref().unwrap().0.has(*g) && new.beast.as_ref().unwrap().0.has(*g),
        Deed::Stood => land(new) == 5 && unit(new, id).is_some_and(|u| u.foe()),
        Deed::Straw(came) => if *came { new.vow(Folk::Bly) == 2 && old.vow(Folk::Bly) == 0 && (sleeps(new, id) || waits_new(new, id)) } else { waits_new(new, id) },
        Deed::Hers(h) => find(new, id).unwrap().minas() && match *h {
            Hers::Dragged => over == Some(Outcome::Dead) && beside(old) && walks(old, id),
            Hers::Chest => !old.folk.chest.is_empty() && new.folk.chest.is_empty(),
            Hers::Page(i, with) => new.pages == i + 1 && if with { old.pages == i && walks(old, id) } else { old.trip.is_some() && new.trip.is_none() && sleeps(old, id) },
            Hers::Trace(p) => beside(new) && land(new) == p && !old.life(id).has(|d| *d == Deed::Hers(Hers::Trace(p))),
            Hers::Waited(n) => old.trip.is_some() && new.trip.is_none() && sleeps(old, id) && n > 1 && n < new.night,
            Hers::Vow(f) => old.vow(f) == 0 && new.vow(f) > 0,
            Hers::Last(with) => sets_out && old.trip.as_ref().unwrap().stops[0].goal == Goal::Hart && walks(old, id) == with,
            Hers::End(won, mercy, with) => matches!(new.stage, Stage::End(w) if w == won) && new.mercy == mercy && if with { beside(old) } else { sleeps(old, id) },
        },
    }
}
/// One thing somebody does in the village, for all of what the Den can do.
fn chore(run: &mut Run, d: &mut Dice) {
    let ids: Vec<u32> = run.mine().map(|h| h.id).collect();
    let any = |d: &mut Dice| ids.get(d.pick(ids.len().max(1))).copied().unwrap_or(0);
    match d.pick(16) {
        0 => { run.build(HOUSES[d.pick(4)]); }
        1 => { run.deliver(d.pick(3)); }
        2 => run.walk_with(Some(any(d))),
        3 => run.free(any(d)),
        4..=6 => run.dispatch(any(d), d.pick(3)),
        7 => run.sleep(),
        8 | 9 => { run.pet(any(d)); }
        10 => run.home.amber += 60,
        11 => run.unpack_chest(d.pick(3)),
        12 => run.send_cub(),
        13 => run.take_leftover(),
        14 => run.answer(FOLK[d.pick(4)], d.pick(2)),
        _ => run.depart(d.pick(3)),
    }
}
/// Plays a winter by chance and shows every step to `look`: before, after, and what happened.
fn winter(seed: u64, mut look: impl FnMut(&Run, &Run, &[Event])) -> Run {
    let mut dice = Dice(seed ^ 99);
    let with = (seed % 5 == 1).then_some((Body::Fox, Some(Gift::Wings)));
    let mut run = Run::set_out([Class::Lal, Class::Boran, Class::Saye][seed as usize % 3], seed, vec![], with, 0);
    // Three of four are sturdy enough to get through the winter by chance.
    if seed % 4 > 0 && let Stage::Fight(f) = &mut run.stage { (f.hero.hp, f.hero.max_hp) = (300, 300) }
    look(&Run { lore: Lore::default(), ..run.clone() }, &run, &[]);
    for _ in 0..5000 {
        let old = run.clone();
        let mut ev = vec![];
        match run.stage.clone() {
            Stage::Fight(f) if f.over.is_some() => run.leave(),
            Stage::Fight(f) => {
                let all = acts(&f);
                let a = all[dice.pick(all.len())];
                let told = (a == Act::End).then(|| f.forecast());
                ev = run.act(a).unwrap();
                if let Some(t) = told { foretold(&t, &ev, run.fight().unwrap(), "life") }
            }
            Stage::Relic(r) => run.choose_relic(dice.pick(r.len())),
            Stage::Boon(b) => run.choose_boon(dice.pick(b.len())),
            Stage::Dusk(d) if d.born.is_empty() && !d.grown.is_empty() => run.mate(d.mothers.first().filter(|_| dice.pick(2) == 0).map(|&a| (a, run.fathers(a)[0].id))),
            Stage::Dusk(_) => match run.offers().first() {
                Some(h) if dice.pick(4) > 0 && !walks(&run, h.id) && !sleeps(&run, h.id) && run.echoes.iter().all(|e| e.who.as_ref().is_none_or(|w| w.id != h.id)) => run.adopt(h.id, dice.pick(2) == 0),
                _ => run.proceed(),
            },
            Stage::Map(_) => { let a = run.trip.as_ref().unwrap().ahead(); run.go(a[dice.pick(a.len())]) }
            Stage::Spoils(_) | Stage::Page(_) | Stage::Tinker(_) => run.proceed(),
            Stage::Fire => run.choose_fire(if run.beast.is_some() { dice.pick(3) } else { 0 }),
            Stage::Meet(m) => { let i = dice.pick(m.ways.len() + 1); run.choose_meet((i < m.ways.len() && run.can_pay(&m.ways[i].0)).then_some(i)) }
            Stage::Home => chore(&mut run, &mut dice),
            Stage::Tale(t) => { let i = dice.pick(2); run.choose_tale(if t.open(&run, i) { i } else { 1 - i }) }
            Stage::End(_) => break,
        }
        look(&old, &run, &ev);
    }
    run
}

#[test]
fn no_life_claims_what_never_happened() {
    let (mut kinds, mut texts) = (BTreeSet::new(), BTreeSet::new());
    let (mut entries, mut lies) = (0, BTreeMap::new());
    for seed in 0..160 {
        winter(seed, |old, new, ev| {
            for (&id, l) in &new.lore.lives {
                let had = old.life(id).deeds.len();
                assert!(l.deeds[..had] == old.life(id).deeds[..], "seed {seed}: the past of {id} has changed");
                for (night, d) in &l.deeds[had..] {
                    let kind = format!("{d:?}").split('(').next().unwrap().to_string();
                    if !(old.night.min(new.night)..=new.night).contains(night) || !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| true_of(old, new, ev, id, d))).unwrap_or(false) {
                        lies.entry(kind.clone()).or_insert(format!("seed {seed} night {night}: {} never happened: {d:?} from {:.60}", name(id), format!("{:?}", old.stage)));
                    }
                    if l.deeds[..had].iter().any(|d| matches!(d.1, Deed::Finished(_))) && !matches!(d, Deed::Returned(_)) {
                        lies.entry(format!("{kind} late")).or_insert(format!("seed {seed} night {night}: {} did {d:?} after its end", name(id)));
                    }
                    kinds.insert(kind);
                    texts.insert(tell(id, *night, d));
                    entries += 1;
                }
            }
            // Nobody is finished, spared or felled without a line about it.
            for e in ev {
                let new_deed = |id: u32, f: fn(&Deed) -> bool| new.life(id).deeds[old.life(id).deeds.len()..].iter().any(|d| f(&d.1));
                match e {
                    Event::Finished(id, _) => assert!(new_deed(*id, |d| matches!(d, Deed::Finished(_))) || *id == u32::MAX),
                    Event::Shield(id, _) => assert!(new_deed(*id, |d| matches!(d, Deed::Shield(_))) && !new_deed(*id, |d| matches!(d, Deed::Fell(_)))),
                    Event::Fell(id) => assert!(new_deed(*id, |d| matches!(d, Deed::Fell(_) | Deed::Shield(_)))),
                    _ => {}
                }
            }
        });
    }
    assert!(lies.is_empty(), "{:#?}", lies);
    println!("{entries} entries of {} kinds, {} different sentences", kinds.len(), texts.len());
    assert!(kinds.len() > 44, "only {} kinds of deeds: {kinds:?}", kinds.len());
}

/// What is said fits who says it, once a turn at most, and never twice in a winter.
#[test]
fn nobody_says_the_same_thing_twice() {
    let (mut words, mut used, mut wins) = (0, BTreeSet::new(), 0);
    for seed in 0..160 {
        let (mut said, mut turns, mut tonight) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
        let end = winter(seed, |old, new, _| {
            let was = |w: &Word| old.lore.word.as_ref() == Some(w) || old.lore.pleas.contains(w);
            for w in new.lore.word.iter().chain(&new.lore.pleas).filter(|w| !was(w)) {
                let f = new.fight().unwrap();
                let u = f.unit(w.who).unwrap_or_else(|| panic!("seed {seed}: {w:?} from nobody"));
                assert!(said.insert(w.text.clone()) && used.insert((seed, w.line)), "seed {seed}: again {w:?}");
                assert!(new.lore.pleas.contains(w) == !u.up(), "seed {seed}: {w:?}");
                assert!(!w.text.contains(['{', '}']) && w.text.len() < 58, "{w:?}");
                if u.up() { assert!(turns.insert((new.valleys, f.turn)), "seed {seed}: two bubbles in one turn, {w:?}") }
                words += 1;
            }
            for l in new.lore.evening.iter().filter(|_| new.lore.evening != old.lore.evening) {
                assert!(tonight.insert(l.clone()), "seed {seed}: Bly says it again: {l}");
            }
        });
        wins += matches!(end.stage, Stage::End(true)) as i32;
    }
    let lines: BTreeSet<usize> = used.iter().map(|u| u.1).collect();
    println!("{words} words in 160 winters ({wins} won), {} of {} lines used", lines.len(), SAYINGS.len());
    for (i, s) in SAYINGS.iter().enumerate().filter(|(i, _)| !lines.contains(i)) { println!("never said: {i} {:?} {}", s.0, s.3) }
    assert!(lines.len() > 110, "only {} lines are ever said", lines.len());
}

/// A run at home with these beasts in the Den, each with so many hearts.
fn den(hearts: &[(u32, u8)]) -> Run {
    let mut run = Run::new(Class::Lal, 5);
    if let Stage::Fight(f) = &mut run.stage { f.over = Some(Outcome::Goal) }
    run.leave();
    while !matches!(run.stage, Stage::Home) { assert!(steward::step(&mut run) || { match run.stage { Stage::Boon(_) => run.choose_boon(0), _ => run.proceed() }; true }) }
    run.home.built[0] = 3;
    run.home.den.clear();
    for &(id, n) in hearts {
        run.house(hunter(id, BODIES[id as usize % 6], 4));
        run.lore.lives.get_mut(&id).unwrap().bond = n;
    }
    run
}
#[test]
fn hearts_grow_by_what_you_do_together() {
    let mut run = den(&[(500, 1), (501, 2), (502, 3)]);
    assert!(run.pet(500) && !run.pet(501) && run.bond(500) == 2, "one of them, once a night");
    run.sleep();
    assert!(run.pet(501) && !run.pet(500) && run.bond(501) == 3, "the next night you have time for somebody again");
    run.lore.lives.get_mut(&501).unwrap().bond = 2;
    run.walk_with(Some(501));
    // A trip home together is worth a heart, and you have time for somebody again.
    let trip = |run: &mut Run, o: Outcome, down: bool| {
        run.home.trips = vec![Trip::single("There", 0, Goal::Fire)];
        run.depart(0);
        run.go(0);
        let Stage::Fight(f) = &mut run.stage else { panic!() };
        if down { f.units.retain(|u| !u.friend); f.limping.push(501) }
        f.last = f.units.iter().find(|u| u.foe()).map(Unit::id);
        f.over = Some(o);
        run.leave();
        while !matches!(run.stage, Stage::Home) { match run.stage { Stage::Boon(_) => run.choose_boon(0), _ => run.proceed() } }
    };
    trip(&mut run, Outcome::Goal, false);
    assert!(run.bond(501) == 3 && run.pet(500) && run.bond(500) == 3 && !run.pet(502));
    run.lore.lives.get_mut(&501).unwrap().bond = 1;
    trip(&mut run, Outcome::Goal, true);
    assert_eq!(run.bond(501), 1, "not when it had to be left lying");
    trip(&mut run, Outcome::Dead, false);
    assert_eq!(run.bond(501), 1, "and not when you both lost");
}
#[test]
fn a_beast_without_a_heart_for_you_never_comes_home() {
    for seed in 0..60 {
        let mut run = den(&[(500, 0)]);
        run.rng = Dice(seed);
        assert!(run.strays(500));
        run.dispatch(500, 0);
        (0..6).for_each(|_| run.home.away.iter_mut().for_each(|a| a.back = run.night));
        run.sleep();
        assert!(run.home.den.iter().all(|k| k.h.id != 500) && run.home.away.is_empty(), "seed {seed}");
        let gone = run.pack.iter().any(|h| h.id == 500);
        assert!(gone != run.home.caught.iter().any(|c| c.0.id == 500) && run.pack.len() <= room(run.depth()), "seed {seed}: it is with them now, or in a cage");
        assert!(!gone || run.now(500) == "Hunts with the pack.");
    }
}
#[test]
fn three_hearts_take_the_blow_that_would_end_you() {
    // One boar in front of a hero with 5 HP, and a beast of yours in the corner.
    let set = |bond: bool, foes: i32| {
        let mut f = Fight::new(Hero::new(Class::Lal), 1, Board::make(Goal::Seed, [9; 2], 0, &mut Dice(3)), Cast { pack: vec![hunter(1, Body::Boar, 4)], beast: Some((hunter(9, Body::Fox, 4), false)), ..Default::default() }, &mut Dice(1));
        f.board.tiles.iter_mut().for_each(|t| *t = Tile::Ground);
        f.chests.clear();
        f.at = Hex(4, 2);
        f.hero.hp = 5;
        f.block = 0;
        let bite = |id: u32, at: Hex| Unit { blow: Some(Blow { skill: None, dir: at.closest(Hex(4, 2)), far: 1, aim: None }), ..Unit::new(hunter(id, Body::Boar, 4), at, false) };
        let near: Vec<Hex> = Hex(4, 2).near().collect();
        let mine = f.units.iter().find(|u| u.friend).cloned().unwrap();
        f.units = (0..foes).map(|i| bite(20 + i as u32, near[i as usize])).chain([Unit { at: Hex(0, 5), ..mine }]).collect();
        f.brave = if bond { vec![9] } else { vec![] };
        f
    };
    assert_eq!(set(false, 1).forecast().after.over, Some(Outcome::Dead));
    for foes in 1..4 {
        let mut f = set(true, foes);
        let told = f.forecast();
        assert!(told.after.over.is_none() && told.after.hero.hp == 1 && told.events.contains(&Event::Shield(9, 20)), "{foes}: {:?}", told.events);
        let ev = f.act(Act::End).unwrap();
        foretold(&told, &ev, &f, "shield");
        assert!(f.unit(9).is_none() && f.limping == [9] && f.brave.is_empty() && !f.shielded && f.poison == 0);
        // Once. The next night is yours alone.
        assert!(!f.forecast().events.iter().any(|e| matches!(e, Event::Shield(..))));
    }
    // Only a blow. Nobody can stand in front of the dark.
    let mut f = set(true, 1);
    f.units[0].blow = None;
    f.poison = 1;
    f.hero.hp = 2;
    assert_eq!(f.forecast().after.over, Some(Outcome::Dead));
}
#[test]
fn a_life_reads_well_and_three_are_carved_in_stone() {
    let (mut stones, mut lines) = (0, BTreeSet::new());
    for seed in 0..40 {
        let run = winter(seed, |_, _, _| {});
        for (&id, l) in &run.lore.lives {
            let story = run.story(id, 9);
            assert!(story.is_empty() == l.deeds.is_empty() && story.len() <= 9 && story.windows(2).all(|w| (w[0].0 <= w[1].0 || w[1].1.contains("came back. It never")) && w[0] != w[1]));
            for (_, t) in &story { assert!(t.len() < 76 && t.ends_with('.') && !t.contains("  "), "{t}") }
            assert!(run.now(id).ends_with('.') && l.bond <= HEARTS);
        }
        let s = run.stones(&[]);
        assert!(s.len() <= 3 && s.iter().all(|s| s.line.len() < 60));
        lines.extend(s.iter().map(|s| s.line.clone()));
        stones += s.len();
    }
    println!("{stones} stones: {lines:#?}");
    assert!(stones > 100);
}
#[test]
fn there_are_enough_ways_to_tell_it() {
    let g = Goal::Seed;
    let all = [Deed::With, Deed::Met(0), Deed::Path(0), Deed::Helped, Deed::Born(1, 2, true), Deed::Born(1, 2, false), Deed::Bit(3), Deed::Felled(0), Deed::Took("x".into()), Deed::Returned("x".into()), Deed::Spared, Deed::Finished(0),
        Deed::Grief(1, "sister".into(), true), Deed::Grief(1, "sister".into(), false), Deed::Ate(true), Deed::Ate(false), Deed::Hunted(0), Deed::Came(0), Deed::Freed(0), Deed::Walks, Deed::Home, Deed::NoBed, Deed::Won(g, 0), Deed::Won(Goal::Fire, 0),
        Deed::Won(Goal::Stones, 0), Deed::Won(Goal::Alpha, 0), Deed::Fell(0), Deed::Shield(3), Deed::Dug(3, 0), Deed::Limped(0), Deed::Caged(0), Deed::Left(9), Deed::Rescued(3, 0), Deed::Strayed(0, true), Deed::Strayed(0, false), Deed::Pet, Deed::LetGo];
    let n: usize = all.iter().map(|d| d.ways(4).len()).sum();
    assert!(n >= 60 && SAYINGS.len() >= 70, "{n} ways, {} lines", SAYINGS.len());
    let texts: BTreeSet<&str> = SAYINGS.iter().map(|s| s.3).collect();
    assert_eq!(texts.len(), SAYINGS.len(), "a line stands there twice");
    // Short enough to read in passing.
    for s in SAYINGS { assert!(s.3.split(['.', '?']).all(|t| t.split_whitespace().count() <= 10), "{}", s.3) }
}
