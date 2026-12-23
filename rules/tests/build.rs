//! What the new rules promise, in one place. cargo test --release --offline
use nights_rules::*;
fn h(id: u32, body: Body, gift: Option<Gift>) -> Hunter {
    Hunter { id, name: name(id), body, gift, second: None, level: 5, parents: None, known: false, felled: 0, glory: 0, fed: 0, loot: None }
}
fn field(class: Class, boons: &[Boon], foes: &[(Body, Hex)]) -> Fight {
    let board = Board { tiles: vec![Tile::Ground; CELLS], goal: Goal::Flight, start: Hex(3, 3), sites: vec![], gate: Hex(8, 3), shape: 0, place: 0 };
    let mut hero = Hero::new(class);
    boons.iter().for_each(|&b| hero.take(b));
    let pack = foes.iter().enumerate().map(|(i, f)| h(i as u32, f.0, None)).collect();
    let mut f = Fight::new(hero, 1, board, Cast { pack, ..Default::default() }, &mut Dice(1));
    for (u, foe) in f.units.iter_mut().zip(foes) { u.at = foe.1; }
    f
}
fn hp(f: &Fight, id: u32) -> i32 { let u = f.unit(id).unwrap(); u.max_hp - u.hp }
#[test]
fn a_line_keeps_one_gift_and_adds_one() {
    let fox = h(1, Body::Fox, None);
    let one = child(&fox, &h(2, Body::Boar, None), 9);
    assert_eq!((one.body, one.gift, one.second), (Body::Fox, Some(Gift::Tusks), None));
    let two = child(&one, &h(3, Body::Newt, None), 10);
    assert_eq!((two.gift, two.second), (Some(Gift::Ember), Some(Gift::Tusks)));
    // A third generation forgets the oldest gift.
    let three = child(&two, &h(4, Body::Toad, None), 11);
    assert_eq!((three.gift, three.second), (Some(Gift::Venom), Some(Gift::Ember)));
}
#[test]
fn domino_and_avalanche_run_down_a_row() {
    let row = [(Body::Fox, Hex(4, 3)), (Body::Boar, Hex(5, 3)), (Body::Toad, Hex(6, 3))];
    let hurt = |b: &[Boon]| { let mut f = field(Class::Boran, b, &row); f.act(Act::Use(0, Hex(4, 3))).unwrap(); (0..3).map(|i| f.units.iter().find(|u| u.id() == i).map_or(99, |u| u.max_hp - u.hp)).collect::<Vec<_>>() };
    assert_eq!(hurt(&[]), [8, 4, 0]);
    assert_eq!(hurt(&[Boon::Avalanche, Boon::Domino]), [12, 16, 8]);
}
#[test]
fn a_goaded_hunter_strikes_where_it_lands() {
    let mut f = field(Class::Lal, &[Boon::Goad], &[(Body::Boar, Hex(5, 3)), (Body::Toad, Hex(8, 3))]);
    f.units[0].blow = Some(Blow { skill: None, dir: 0, far: 1, aim: None });
    f.act(Act::Use(0, Hex(5, 3))).unwrap();
    assert!(hp(&f, 1) > 0 && f.unit(0).unwrap().blow.is_none());
}
#[test]
fn a_crash_pays_for_itself_with_daze_and_sleepwalk() {
    let mut f = field(Class::Boran, &[Boon::Daze, Boon::Nightmare, Boon::Sleepwalk], &[(Body::Shell, Hex(4, 3)), (Body::Toad, Hex(5, 3))]);
    f.act(Act::Use(0, Hex(4, 3))).unwrap();
    assert!(f.units.iter().all(|u| u.dazed) && f.ap == 4, "2 AP spent, 2 stunned, 2 AP back");
}
#[test]
fn a_trail_burns_behind_you_and_not_you() {
    let mut f = field(Class::Lal, &[Boon::Cinder], &[(Body::Toad, Hex(8, 0))]);
    f.act(Act::Walk(Hex(3, 5))).unwrap();
    assert!(f.burning(Hex(3, 3)) && f.flames.len() == 2 && f.hero.hp == f.hero.max_hp);
}
#[test]
fn rot_stacks_and_stays() {
    let mut f = field(Class::Lal, &[Boon::Rot], &[(Body::Shell, Hex(6, 3))]);
    for _ in 0..2 { let at = f.units[0].at; f.act(Act::Use(0, at)).unwrap(); }
    assert_eq!(f.units[0].rot, 4);
}
#[test]
fn your_attack_wears_what_your_beast_wears() {
    let mut f = field(Class::Saye, &[], &[(Body::Shell, Hex(6, 3))]);
    f.units.push(Unit::new(h(7, Body::Fox, Some(Gift::Venom)), Hex(2, 3), true));
    f.act(Act::Use(0, Hex(6, 3))).unwrap();
    assert_eq!(f.units[0].poison, 2);
    f.units.pop();
    assert!(f.skills()[0].gift.is_none());
}
/// What eats, grows: on the spot, by an age.
#[test]
fn a_hunter_that_eats_a_hare_grows_and_you_can_stand_in_the_way() {
    let mut f = field(Class::Lal, &[], &[(Body::Fox, Hex(5, 3))]);
    f.hares = vec![Hex(3, 3)];
    f.at = Hex(0, 0);
    (f.units[0].hunter.level, f.units[0].hp) = (1, 3);
    f.units[0].blow = Some(Blow { skill: None, dir: 3, far: 1, aim: None });
    let night = f.forecast();
    let u = &night.after.units[0];
    assert!(night.events.contains(&Event::Eat(0, Hex(3, 3), true)));
    assert_eq!((u.hunter.stage(), night.after.eaten, u.hp), (1, 1, u.max_hp));
    // The next one comes out only when the turn is over, so you always get one to think about it.
    assert!(night.after.hares.len() == 1 && night.after.units.iter().all(|u| !night.after.marks(u).contains(&night.after.hares[0])));
    f.at = Hex(4, 3);
    assert_eq!(f.forecast().after.eaten, 1, "a bite reaches 2 hexes, so standing in between is not enough");
    f.units[0].blow = Some(Blow { skill: Some(Skill::Charge), dir: 3, far: 1, aim: None });
    assert_eq!(f.forecast().after.eaten, 0, "a line stops at you");
}
/// Slammed, stunned or hit by its own kind: the next hit counts double, once.
#[test]
fn an_open_hunter_takes_double_once() {
    let mut f = field(Class::Boran, &[], &[(Body::Shell, Hex(4, 3)), (Body::Toad, Hex(8, 0))]);
    f.board.tiles[Hex(5, 3).idx()] = Tile::Rock;
    f.act(Act::Use(0, Hex(4, 3))).unwrap();
    let one = hp(&f, 0);
    f.act(Act::Use(0, Hex(4, 3))).unwrap();
    assert_eq!((one, hp(&f, 0) - one), (4 + 4, 8 + 4));
}
/// The first valley of every hero: nobody stands on anybody, standing still hurts, and a way out exists.
#[test]
fn the_first_valley_pins_you_fairly() {
    for class in [Class::Lal, Class::Boran, Class::Saye] {
        let run = Run::first(class, 7);
        let f = run.fight().unwrap();
        for h in &f.hares {
            assert!(f.board.tile(*h) == Tile::Ground && f.units.iter().all(|u| u.at != *h) && f.at != *h, "{class:?} {h:?}");
        }
        assert!(f.forecast().loss > 0, "{class:?} may stand still");
        // Stepping aside is enough to make them hit each other, and you go unhurt.
        let ways = f.reach().into_iter().filter(|w| {
            let n = f.after(Act::Walk(w.0)).unwrap().forecast();
            n.loss == 0 && n.events.iter().any(|e| matches!(e, Event::Crack(_)))
        });
        assert!(ways.count() > 3, "{class:?} finds no laugh");
    }
}
