//! What happens around the fights: who goes, houses, marks, wounds, names, graves, what the wood learns, and the eight expeditions of a winter.
use nights_rules::{bot::*, *};

/// The first three of those who live here stand at the stairs.
fn send(run: &mut Run) {
    let who: Vec<u32> = run.alive().map(|p| p.id).take(PARTY).collect();
    for id in who { assert!(run.choose(id)) }
}
/// This expedition ends so, and it is the next evening.
fn over(run: &mut Run, fate: Fate) {
    if fate == Fate::Won { let e = run.elder; run.herd.retain(|b| b.id != e) }
    run.stage = Stage::End(fate);
    run.wake();
    assert!(matches!(run.stage, Stage::Night(_)));
    run.wake();
    assert!(matches!(run.stage, Stage::Home));
}
/// Into the first room, and out of it again after `set` has changed what happened there.
fn after(run: &mut Run, won: bool, set: impl FnOnce(&mut Fight)) {
    if run.party.is_empty() { send(run) }
    run.go();
    run.open();
    let Stage::Fight(f) = &mut run.stage else { panic!("no fight") };
    for u in f.units.iter_mut().filter(|u| u.man() != won) { u.up = false }
    f.over = Some(won);
    set(f);
    run.leave();
}
fn one(run: &Run, id: u32) -> Person {
    *run.person(id).unwrap()
}

#[test]
fn three_of_four_go() {
    for seed in 0..20 {
        let mut run = Run::new(seed);
        assert_eq!(run.people.iter().map(|p| p.name()).collect::<Vec<_>>(), ["Wren", "Ansel", "Bram", "Hazel"]);
        assert_eq!(run.people[1].skills, [Some(Skill::Shoot), Some(Skill::Watch), Some(Skill::RopeArrow), None]);
        for (k, p) in run.people.iter().enumerate() { for q in &run.people[k + 1..] { assert!(p.nature != q.nature && p.flaw != q.flaw && (p.class, p.look) != (q.class, q.look)) } }
        let id: Vec<u32> = run.people.iter().map(|p| p.id).collect();
        assert!(run.go().is_empty() && matches!(run.stage, Stage::Home), "nobody stands at the stairs");
        assert!(run.choose(id[0]) && run.choose(id[1]) && run.choose(id[2]) && !run.choose(id[3]) && !run.choose(7));
        assert!(run.choose(id[1]) && !run.ready() && run.choose(id[3]) && run.ready());
        run.go();
        let f = run.fight().unwrap();
        assert_eq!(f.units.iter().filter(|u| u.man()).map(|u| u.id).collect::<Vec<_>>(), [id[0], id[2], id[3]]);
        assert!(!run.choose(id[0]) && run.began.len() == 3);
    }
}
#[test]
fn houses_rise_and_fall() {
    let mut run = Run::new(3);
    assert!(!run.mend(House::Den), "no Elder has fallen");
    over(&mut run, Fate::Won);
    assert_eq!((run.mend, run.people.len(), run.came), (1, 4, None));
    // The Den: somebody comes the same evening, and one more each evening after.
    assert!(run.mend(House::Den) && !run.mend(House::Forge));
    assert!(run.people.len() == 5 && run.came.is_some());
    assert!(run.people.iter().all(|p| nights_rules::suits(p.name, p.class, p.look)), "a name that does not go with the face");
    over(&mut run, Fate::Back);
    assert_eq!((run.houses.clone(), run.people.len(), run.mend, run.fell), (vec![House::Den], 6, 0, None));
    over(&mut run, Fate::Won);
    assert!(!run.mend(House::Den) && run.mend(House::Market) && run.people.len() == 6);
    // One part of three.
    assert_eq!(run.shelf.len(), SHELF);
    let (part, id) = (run.shelf[1], run.people[4].id);
    assert!(!run.buy(3, id) && run.buy(1, id) && !run.buy(0, id));
    assert!(one(&run, id).has(part));
    // The last one falls first, and nobody has to leave for it.
    over(&mut run, Fate::Lost);
    assert!(run.fell == Some(House::Market) && run.shelf.is_empty() && run.houses == [House::Den]);
    over(&mut run, Fate::Lost);
    assert!(run.fell == Some(House::Den) && run.houses.is_empty() && run.people.len() == 6 && run.came.is_none());
    over(&mut run, Fate::Lost);
    assert_eq!(run.fell, None);
    // A ruin nobody has mended yet waits.
    run.trip = 2;
    over(&mut run, Fate::Won);
    over(&mut run, Fate::Won);
    assert!(run.view().is_empty() && run.mend(House::Forge) && run.mend(House::Tower) && !run.mend(House::Den));
    // The Tower shows room one and both doors, the Forge gives one hex of thorns.
    assert_eq!(run.view().iter().map(|l| l.len()).collect::<Vec<_>>(), [1, 2]);
    send(&mut run);
    run.go();
    assert_eq!(run.fight().unwrap().stakes, 1);
}
/// At the first door home: five nights are gone, nothing is mended and nothing falls.
#[test]
fn turning_back_costs_the_nights() {
    let mut run = Run::new(5);
    over(&mut run, Fate::Won);
    run.mend(House::Forge);
    assert_eq!((run.trip, run.night()), (2, 6));
    after(&mut run, true, |_| {});
    run.pass();
    assert!(matches!(run.stage, Stage::Path));
    run.turn_back();
    run.wake();
    run.wake();
    assert_eq!((run.trip, run.night(), run.houses.clone(), run.mend, run.ended, run.party.len()), (3, 11, vec![House::Forge], 0, Some(Fate::Back), 0));
    assert!(run.graves.is_empty());
}
#[test]
fn somebody_new_fills_the_gap() {
    for seed in 0..30 {
        let mut run = Run::new(seed);
        for k in 0..6 {
            run.people.remove(seed as usize % 3);
            let many = |c: Class| run.people.iter().filter(|p| p.class == c).count();
            let few = CLASSES.iter().map(|&c| many(c)).min().unwrap();
            let next: Vec<Class> = CLASSES.iter().copied().filter(|&c| many(c) == few).collect();
            over(&mut run, Fate::Back);
            let p = one(&run, run.came.unwrap());
            assert!(next.contains(&p.class) && run.people.len() == 4 && p.worn().count() == (k + 1).min(NEW) && p.skills[3].is_none());
            assert!(run.people.iter().all(|q| q.id == p.id || q.name != p.name && (q.class, q.look) != (p.class, p.look) && q.nature != p.nature && q.flaw != p.flaw));
        }
    }
}
/// One of the three stays behind. The others are wounded until they stay home once.
#[test]
fn a_wound_heals_at_home() {
    let mut run = Run::new(8);
    send(&mut run);
    let who = run.party.clone();
    after(&mut run, false, |f| {
        f.last = Some(who[1]);
        f.units.iter_mut().find(|u| u.id == who[0]).unwrap().hit = Some(Way::Fire);
    });
    assert!(matches!(run.stage, Stage::End(Fate::Lost)) && run.graves.len() == 1 && run.graves[0].who.id == who[1] && run.trio().count() == 3);
    run.wake();
    run.wake();
    assert!(run.people.iter().all(|p| p.id != who[1]) && run.person(who[1]).is_some() && run.people.len() == 4);
    let well = |p: &Person| Person { wound: None, ..*p }.max_hp();
    let p = one(&run, who[0]);
    assert_eq!((p.wound, p.hp, p.mark, p.trips), (Some(Way::Fire), well(&p) - 4, Some(Quirk::OtherHalf), 1));
    // Goes again: it stays. The other one stays home: it is gone.
    let third = run.people.iter().find(|p| !who.contains(&p.id) && run.came != Some(p.id)).unwrap().id;
    for id in [who[0], third, run.came.unwrap()] { assert!(run.choose(id)) }
    after(&mut run, true, |_| {});
    run.stage = Stage::End(Fate::Back);
    run.wake();
    let (a, b) = (one(&run, who[0]), one(&run, who[2]));
    assert_eq!((a.wound, a.hp, b.wound, b.hp), (Some(Way::Fire), well(&a) - 4, None, well(&b)));
}
/// In a fight that was won nobody dies: a quarter of their HP, and a wound.
#[test]
fn down_is_not_dead() {
    let mut run = Run::new(8);
    after(&mut run, true, |f| for u in f.units.iter_mut().filter(|u| u.man()).take(2) { (u.up, u.hp) = (false, 0) });
    let trio: Vec<Person> = run.trio().copied().collect();
    for p in &trio[..2] { assert_eq!((p.hp, p.wound, p.dead), ((Person { wound: None, ..*p }.max_hp() + 3) / 4, Some(Way::Blow), false)) }
    assert!(trio[2].wound.is_none() && run.graves.is_empty());
}
#[test]
fn marks_come_from_what_happened() {
    use Quirk::*;
    let mark = |won: bool, had: Option<Quirk>, set: &dyn Fn(&mut Figure, u32)| {
        let mut run = Run::new(8);
        send(&mut run);
        let id = run.party[0];
        run.people.iter_mut().find(|p| p.id == id).unwrap().mark = had;
        after(&mut run, won, |f| {
            f.last = f.units.iter().rfind(|u| u.man()).map(|u| u.id);
            let b = f.units.iter().position(|u| !u.man()).unwrap();
            f.units[b].away = true;
            let foe = f.units[b].id;
            set(f.units.iter_mut().find(|u| u.id == id).unwrap(), foe)
        });
        one(&run, id).mark
    };
    let (big, poach) = (1 << BigHands as u8, 1 << Poacher as u8);
    assert_eq!(mark(true, None, &|_, _| {}), None);
    assert_eq!(mark(true, None, &|u, _| u.earned = poach), Some(Poacher));
    assert_eq!(mark(true, None, &|u, _| u.earned = big | poach), Some(BigHands));
    assert_eq!(mark(true, None, &|u, _| (u.hp, u.earned) = (0, big)), Some(LuckyCoin));
    assert_eq!(mark(true, None, &|u, _| (u.hp, u.risen) = (0, true)), Some(Hums));
    assert_eq!(mark(true, None, &|u, b| (u.up, u.hp, u.risen, u.hurt_by) = (false, 0, true, Some(b))), Some(Grudge));
    assert_eq!(mark(true, None, &|u, b| (u.hurt_by, u.earned) = (Some(b), poach)), Some(Poacher), "it didn't bring them down");
    // A friend who stayed behind weighs more than what else happened, and the first mark stays.
    assert_eq!(mark(false, None, &|u, b| (u.risen, u.hurt_by) = (true, Some(b))), Some(OtherHalf));
    assert_eq!(mark(false, Some(Poacher), &|_, _| {}), Some(Poacher));
}
#[test]
fn a_second_name_is_earned_twice() {
    let mut run = Run::new(1);
    let p = &mut run.people[2];
    assert_eq!((p.name(), p.called()), ("Bram", "Bram".to_string()));
    for (r, called) in [(Ruse::Undertow, "Bram"), (Ruse::Undertow, "Bram Undertow"), (Ruse::Goad, "Bram Undertow"), (Ruse::Goad, "Bram Undertow"), (Ruse::Goad, "Bram Goad"), (Ruse::Undertow, "Bram Goad"), (Ruse::SittingDuck, "Bram Goad")] {
        p.did(r);
        assert_eq!(p.called(), called);
    }
    // Once a fight, however often in it. And the winter remembers who was first.
    let mut run = Run::new(1);
    send(&mut run);
    let who = run.party.clone();
    after(&mut run, true, |f| f.ruses = vec![(Ruse::Domino, who[1]), (Ruse::Domino, who[1]), (Ruse::Pyre, who[2]), (Ruse::Domino, who[0])]);
    assert_eq!(run.ruses, [(Ruse::Domino, 1, who[1]), (Ruse::Pyre, 1, who[2])]);
    assert!(one(&run, who[1]).second().is_none() && one(&run, who[1]).ruses[Ruse::Domino as usize] == 1);
    over(&mut run, Fate::Back);
    for id in [who[0], who[1], who[2]] { run.choose(id); }
    after(&mut run, true, |f| f.ruses = vec![(Ruse::Domino, who[0])]);
    assert_eq!(run.ruses[0], (Ruse::Domino, 2, who[1]));
    assert_eq!(one(&run, who[0]).second(), Some(Ruse::Domino));
}
#[test]
fn a_grave_says_two_things() {
    let lines = |set: &dyn Fn(&mut Person), elder: bool| {
        let mut run = Run::new(8);
        send(&mut run);
        let id = run.party[2];
        set(run.people.iter_mut().find(|p| p.id == id).unwrap());
        run.trip = 4;
        after(&mut run, false, |f| {
            f.last = Some(id);
            if elder { let b = f.units.iter_mut().find(|u| !u.man()).unwrap(); b.hp = b.max / 5; }
        });
        let g = run.graves[0].clone();
        assert_eq!((g.who.id, g.trip, &g.lines[0][..]), (id, 4, "Held the stairs until Wren and Ansel were up."));
        g.lines[1].clone()
    };
    let twice = |p: &mut Person| { p.trips = 1; p.did(Ruse::Sleepwalk); p.did(Ruse::Sleepwalk); p.mark = Some(Quirk::LuckyCoin) };
    assert_eq!(lines(&|_| {}, false), "Went down once.");
    assert_eq!(lines(&|p| p.trips = 3, false), "Came home 3 times.");
    assert_eq!(lines(&twice, false), "Nobody does the Sleepwalk like this again.");
    assert_eq!(lines(&|p| (p.trips, p.mark) = (1, Some(Quirk::LuckyCoin)), false), "The coin was still in the pocket.");
    assert_eq!(lines(&|p| p.trips = 1, false), "Left the boots by the door.");
    // An Elder that was nearly down comes before all that. It has to be there: here some beast of the first room leads.
    let mut run = Run::new(8);
    send(&mut run);
    let Room::Beasts(pack) = run.rooms[0][0].room.clone() else { panic!() };
    run.elder = pack[0];
    let id = run.party[0];
    after(&mut run, false, |f| { f.last = Some(id); let b = f.units.iter_mut().find(|u| u.id == pack[0]).unwrap(); b.hp = b.max / 5 });
    assert_eq!(run.graves[0].lines[1], format!("{} limped away from this one.", name(pack[0])));
}
/// The den stays as long as its Elder. Whoever leads next has one of its own, in any land, and has learnt from the last expedition too.
#[test]
fn a_den_belongs_to_its_elder() {
    let mut lands = std::collections::BTreeSet::new();
    for seed in 0..40 {
        let mut run = Run::new(seed);
        let (den, elder) = (run.den.clone(), run.elder);
        assert_eq!(den.place, 3);
        over(&mut run, Fate::Lost);
        over(&mut run, Fate::Back);
        assert!(run.den == den && run.elder == elder);
        run.harm[Way::Arrow as usize] = 50;
        over(&mut run, Fate::Won);
        assert!(run.den != den && run.elder != elder);
        let e = run.beast(run.elder).unwrap();
        assert!(e.elder && e.has(Gift::Swift) && run.herd.iter().filter(|b| b.elder).count() == 1);
        lands.insert(run.den.place);
    }
    assert_eq!(lands.len(), 4);
}
#[test]
fn the_wood_is_said_in_one_sentence() {
    let mut run = Run::new(2);
    assert_eq!(run.say(), "The wood knows nothing about you yet.");
    for b in &mut run.herd { b.gift = None }
    let mut rest = run.herd.iter_mut().filter(|b| b.body != Body::Moth);
    for b in rest.by_ref().take(4) { b.gift = Some(Gift::Wings) }
    for b in rest.take(3) { b.gift = Some(Gift::Swift) }
    // Three moths fly anyway.
    assert_eq!(run.say(), "7 of 18 fly now. You pushed most.");
    // Few are left in spring.
    run.herd.retain(|b| b.body == Body::Fox || b.gift == Some(Gift::Wings));
    for b in &mut run.herd { b.gift = None }
    run.herd[0].gift = Some(Gift::Wings);
    assert_eq!(run.say(), format!("1 of {} flies now. You pushed most.", run.herd.len()));
}
/// A whole winter by a careful hand: what a door shows is what is there, whoever got away waits in the den and nowhere else, and after eight expeditions it is spring.
/// Whatever page it is stored on, it opens the same.
#[test]
fn slow_a_winter_from_the_first_evening_to_spring() {
    for seed in 0..4 {
        let (mut run, mut dice) = (Run::new(seed), Dice(seed));
        let (mut ends, mut waits, mut pages): (u32, Vec<u32>, std::collections::BTreeSet<String>) = (0, vec![], Default::default());
        while !matches!(run.stage, Stage::Spring(_)) {
            CAREFUL.goes_on(&mut run, &mut dice, |r, ev| {
                if !ev.is_empty() { return }
                let ids = |all: Vec<Beast>| all.iter().map(|b| b.id).collect::<Vec<_>>();
                let page = format!("{:?}", r.stage).split(['(', ' ']).next().unwrap().to_string();
                if pages.insert(format!("{page}{}", r.trip)) {
                    let text = serde_json::to_string(r).unwrap();
                    let mut same: Run = serde_json::from_str(&text).unwrap();
                    assert_eq!(text, serde_json::to_string(&same).unwrap());
                    let mut r = r.clone();
                    for run in [&mut r, &mut same] { CAREFUL.goes_on(run, &mut Dice(9), |_, _| {}); }
                    assert_eq!(serde_json::to_string(&r).unwrap(), serde_json::to_string(&same).unwrap(), "{page}");
                }
                match &r.stage {
                    Stage::Home => { waits.clear(); assert_eq!(ids(r.waiting()), [r.elder]); assert_eq!(r.alive().count(), r.people.len()) }
                    Stage::Path => {
                        let now = ids(r.waiting());
                        assert!(now.starts_with(&waits) && now[0] == r.elder && now[1..].iter().all(|id| r.gone.contains(id)), "nobody who waits goes again");
                        assert!(now.len() == (1 + r.gone.len()).min(if r.trip == TRIPS { 5 } else { 4 }));
                        for d in r.doors() {
                            assert_eq!(d.board.is_some(), matches!(d.room, Room::Beasts(_)));
                            if r.layer < LAYERS - 1 { assert!(r.pack(&d.room).iter().all(|b| !now.contains(&b.id))) }
                            else { assert!(ids(r.pack(&d.room)).starts_with(&now) && r.pack(&d.room).len() == if r.trip == TRIPS { 5 } else { 4 } && d.board.as_ref() == Some(&r.den)) }
                        }
                        waits = now;
                    }
                    Stage::Fight(f) if f.next() == Next::Place => {
                        assert_eq!(Some(&f.board), r.rooms[r.layer][*r.taken.last().unwrap()].board.as_ref());
                    }
                    _ => {}
                }
            });
            if let Stage::End(fate) = run.stage {
                ends += 1;
                assert_eq!((run.trip, run.night()), (ends, 1 + 5 * (ends - 1)));
                let (had, dead) = (run.houses.len(), run.graves.len());
                assert_eq!(run.trio().filter(|p| p.dead).count(), (fate == Fate::Lost) as usize);
                run.wake();
                assert_eq!(run.graves.len(), dead);
                assert_eq!(run.houses.len(), if fate == Fate::Lost { had.saturating_sub(1) } else { had });
                if ends == TRIPS { assert!(matches!(run.stage, Stage::Spring(won) if won == (fate == Fate::Won))) } else { assert!(run.people.len() >= 4) }
            }
        }
        assert!(ends == TRIPS && run.trip == TRIPS && !run.ruses.is_empty() && run.ruses.iter().all(|r| run.person(r.2).is_some()));
        run.wake();
        assert!(matches!(run.stage, Stage::Spring(_)), "it stays spring");
    }
}
/// On the last expedition one more stands in the den, and those who aren't of this expedition are the ones that got away most often.
#[test]
fn the_last_den_is_full_of_old_acquaintances() {
    let mut run = Run::new(6);
    for _ in 1..TRIPS { over(&mut run, Fate::Back) }
    assert_eq!(run.night(), 36);
    for (k, b) in run.herd.iter_mut().filter(|b| !b.elder).skip(3).take(5).enumerate() { b.away = 9 - k as u8 }
    let old: Vec<u32> = { let mut all: Vec<&Beast> = run.herd.iter().filter(|b| !b.elder).collect(); all.sort_by_key(|b| std::cmp::Reverse(b.away)); all.iter().take(4).map(|b| b.id).collect() };
    send(&mut run);
    run.go();
    run.stage = Stage::Path;
    run.layer = 1;
    let k = run.rooms[1].iter().position(|d| matches!(d.room, Room::Strange(_) | Room::Chest)).unwrap();
    run.enter(k);
    run.pass();
    let (id, two) = run.offers[0];
    assert!(run.learn(id, two[0]));
    let Room::Beasts(den) = &run.rooms[LAYERS - 1][0].room else { panic!() };
    assert_eq!(den, &[vec![run.elder], old].concat());
}
/// A careful hand with six at home sends one of each class, and the wounded only when it must.
#[test]
fn a_careful_hand_sends_a_mixed_three() {
    let mut run = Run::new(3);
    over(&mut run, Fate::Won);
    run.mend(House::Den);
    over(&mut run, Fate::Back);
    assert_eq!(run.people.len(), 6);
    let sent = |mut run: Run| { CAREFUL.home(&mut run, &mut Dice(1)); run.trio().copied().collect::<Vec<_>>() };
    assert_eq!(sent(run.clone()).iter().map(|p| p.class).collect::<Vec<_>>(), CLASSES);
    // Both witches are wounded: then somebody else goes twice.
    for p in run.people.iter_mut().filter(|p| p.class == Class::Witch) { p.wound = Some(Way::Fire) }
    assert!(sent(run).iter().all(|p| p.wound.is_none()));
}
