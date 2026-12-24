//! One valley: blows, skills, goals, boons and relics.
mod common;
use common::*;
use nights_rules::*;

const LEFT: usize = 3;
const RIGHT: usize = 0;

/// An open field with hunters where the test wants them, and no hare yet.
fn field(class: Class, goal: Goal, foes: &[(Body, i32, Hex)]) -> Fight {
    let sites = match goal {
        Goal::Seed | Goal::Cage => vec![Hex(5, 5)],
        Goal::Stones => vec![Hex(4, 3), Hex(7, 0), Hex(7, 5)],
        Goal::Lanterns => vec![Hex(1, 3), Hex(2, 3), Hex(8, 5)],
        Goal::Fire => vec![Hex(3, 3)],
        _ => vec![],
    };
    let board = Board { tiles: vec![Tile::Ground; CELLS], goal, start: Hex(0, 3), sites, gate: Hex(8, 3), shape: 0, place: 0 };
    let pack = foes.iter().enumerate().map(|(i, f)| hunter(i as u32 * 2, f.0, f.1)).collect();
    let mut f = Fight::new(Hero::new(class), 1, board, Cast { pack, ..Default::default() }, &mut Dice(1));
    for (u, foe) in f.units.iter_mut().zip(foes) {
        u.at = foe.2;
    }
    f.hares.clear();
    f
}
fn blow(skill: Option<Skill>, dir: usize, far: i32) -> Option<Blow> {
    Some(Blow { skill, dir, far, aim: None })
}
fn lost(f: &Fight, i: usize) -> i32 {
    f.units[i].max_hp - f.units[i].hp
}
fn put(f: &mut Fight, h: Hex, t: Tile) {
    f.board.tiles[h.idx()] = t;
}
fn beast(id: u32, body: Body, at: Hex) -> Unit {
    Unit::new(hunter(id, body, 1), at, true)
}

// ---- blows

#[test]
fn a_hammer_drives_hunters_into_things() {
    let base = |t: Tile| {
        let mut f = field(Class::Boran, Goal::Seed, &[(Body::Shell, 1, Hex(5, 3)), (Body::Toad, 1, Hex(8, 0))]);
        f.at = Hex(4, 3);
        put(&mut f, Hex(7, 3), t);
        f.act(Act::Use(0, Hex(5, 3))).unwrap();
        (f.units[0].at, lost(&f, 0), f.units[0].dazed, f.units[0].open())
    };
    let hit = Skill::Hammer.damage(1);
    assert_eq!(base(Tile::Ground), (Hex(7, 3), hit, false, false));
    assert_eq!(base(Tile::Rock), (Hex(6, 3), hit + SLAM, false, true));
    assert_eq!(base(Tile::Water), (Hex(7, 3), hit + WATER, true, true));
    assert_eq!(base(Tile::Thorn), (Hex(7, 3), hit + THORN, false, false));
}
#[test]
fn an_arrow_pushes_and_stops_at_rock() {
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Boar, 1, Hex(5, 3))]);
    f.act(Act::Use(0, Hex(5, 3))).unwrap();
    assert_eq!((f.units[0].at, lost(&f, 0)), (Hex(6, 3), Skill::Shoot.damage(1)));
    f.at = Hex(2, 3);
    put(&mut f, Hex(4, 3), Tile::Rock);
    assert!(f.targets(0).is_empty());
    assert!(f.act(Act::Use(0, Hex(6, 3))).is_err());
    assert_eq!(f.ap, 2, "a refused action costs nothing");
}
/// The heart of a fight: a marked blow hits whoever stands there, and it follows its hunter.
#[test]
fn a_marked_blow_hits_whoever_is_there() {
    // Fox, you, toad in a row; the fox snaps at you and at the hex behind you.
    let mut f = field(Class::Boran, Goal::Seed, &[(Body::Fox, 1, Hex(5, 3)), (Body::Toad, 1, Hex(3, 3))]);
    f.at = Hex(4, 3);
    f.units[0].blow = blow(None, LEFT, 1);
    assert_eq!(f.marks(&f.units[0]), [Hex(4, 3), Hex(3, 3)]);
    let toad = f.units[1].hp;
    let bite = f.units[0].hunter.attack();
    // Standing still, both are hit.
    let stay = f.forecast();
    assert_eq!((stay.loss, stay.after.units[1].hp), (bite, toad - bite));
    // Stepping out leaves it to the toad. Leaving their side costs one more.
    let away = f.reach().into_iter().find(|r| r.0.dist(f.at) == 1 && !f.marks(&f.units[0]).contains(&r.0)).unwrap();
    assert_eq!(away.1, 2);
    let step = f.after(Act::Walk(away.0)).unwrap().forecast();
    assert_eq!((step.loss, step.after.units[1].hp), (0, toad - bite));
    // Thrown over your shoulder, the fox lands on nothing here: the toad is in the way.
    assert!(f.targets(1).is_empty());
    f.units[1].at = Hex(1, 3);
    f.act(Act::Use(1, Hex(5, 3))).unwrap();
    assert_eq!((f.units[0].at, f.marks(&f.units[0])), (Hex(3, 3), vec![Hex(2, 3), Hex(1, 3)]), "its blow came along");
    assert_eq!((f.forecast().loss, f.forecast().after.units[1].hp), (0, toad - bite));
}
#[test]
fn trading_places_puts_a_hunter_where_the_blows_land() {
    let mut f = field(Class::Saye, Goal::Seed, &[(Body::Boar, 4, Hex(8, 3)), (Body::Shell, 1, Hex(4, 0))]);
    f.at = Hex(5, 3);
    f.units[0].blow = blow(Some(Skill::Charge), LEFT, 3);
    f.act(Act::Use(1, Hex(4, 0))).unwrap();
    let shell = f.units[1].clone();
    assert_eq!((f.at, shell.at, shell.dazed), (Hex(4, 0), Hex(5, 3), false));
    let night = f.forecast();
    assert_eq!((night.loss, night.after.units[1].hp), (0, shell.hp - f.force(&f.units[0], f.units[0].blow.unwrap())));
}
#[test]
fn grown_hunters_strike_in_their_own_way() {
    // A charge runs until it meets somebody and pushes; with nobody there it ends stunned.
    let mut f = field(Class::Boran, Goal::Seed, &[(Body::Boar, 4, Hex(8, 3)), (Body::Shell, 1, Hex(8, 5))]);
    f.at = Hex(5, 3);
    f.units[0].blow = blow(Some(Skill::Charge), LEFT, 3);
    assert_eq!(f.marks(&f.units[0]), [Hex(7, 3), Hex(6, 3), Hex(5, 3)]);
    let hit = f.forecast();
    assert!(hit.after.at == Hex(3, 3) && hit.loss > 0);
    f.at = Hex(0, 0);
    let miss = f.forecast().after;
    assert!(miss.units[0].at == Hex(3, 3) && miss.units[0].dazed && miss.units[0].blow.is_none());
    // Stunned costs exactly one blow: it wakes and marks again the night after.
    assert!(!miss.forecast().after.units[0].dazed);
    // A tongue drags the first body in its line, whoever that is.
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Toad, 4, Hex(8, 3)), (Body::Moth, 1, Hex(6, 3))]);
    f.at = Hex(5, 3);
    f.units[0].blow = blow(Some(Skill::Tongue), LEFT, 3);
    let night = f.forecast();
    assert!(night.loss == 0 && lost(&night.after, 1) > 0, "the moth shields you");
    // A quake shakes all six hexes around it, friends too.
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Shell, 4, Hex(5, 3)), (Body::Toad, 1, Hex(6, 3))]);
    f.at = Hex(4, 3);
    f.units[0].blow = blow(Some(Skill::Quake), RIGHT, 1);
    assert_eq!(f.marks(&f.units[0]).len(), 6);
    assert!(f.forecast().loss > 0 && lost(&f.forecast().after, 1) > 0);
    // A pounce flies over whatever is between.
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Fox, 4, Hex(8, 3)), (Body::Toad, 1, Hex(7, 3))]);
    f.at = Hex(5, 3);
    f.units[0].blow = blow(Some(Skill::Pounce), LEFT, 3);
    let night = f.forecast();
    assert!(night.loss > 0 && lost(&night.after, 1) == 0);
    // A blaze leaves its line burning.
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Newt, 4, Hex(8, 3))]);
    f.units[0].blow = blow(Some(Skill::Blaze), LEFT, 3);
    assert!((5..8).all(|x| f.forecast().after.burning(Hex(x, 3))));
    // Dust costs you action points and a hunter its blow.
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Moth, 4, Hex(5, 3)), (Body::Shell, 1, Hex(3, 3))]);
    f.units[0].blow = Some(Blow { skill: Some(Skill::Dust), dir: LEFT, far: 5, aim: Some(Who::Hero) });
    assert!(f.forecast().after.units[1].dazed);
    f.units[1].at = Hex(8, 5);
    assert_eq!(f.forecast().after.ap, f.hero.ap - 1);
}
/// A moth marks somebody, not a place.
#[test]
fn a_moth_follows_you_until_something_hides_you() {
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Moth, 1, Hex(7, 3)), (Body::Toad, 1, Hex(8, 0))]);
    f.at = Hex(3, 3);
    f.units[0].blow = Some(Blow { skill: None, dir: LEFT, far: 4, aim: Some(Who::Hero) });
    let loss = f.forecast().loss;
    assert_eq!(loss, f.units[0].hunter.attack());
    assert_eq!(f.after(Act::Walk(Hex(4, 2))).unwrap().forecast().loss, loss, "it follows");
    assert_eq!(f.after(Act::Walk(Hex(2, 3))).unwrap().forecast().loss, 0, "too far");
    let mut rock = f.clone();
    put(&mut rock, Hex(5, 3), Tile::Rock);
    assert_eq!(rock.forecast().loss, 0, "a rock hides you");
    f.units[1].at = Hex(5, 3);
    let night = f.forecast();
    assert_eq!((night.loss, lost(&night.after, 1)), (0, loss), "the first body takes it");
}
#[test]
fn dust_takes_one_blow_and_never_more() {
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Boar, 1, Hex(3, 3))]);
    f.hero.learned = vec![Known::plain(Skill::Dust, 1)];
    f.at = Hex(4, 3);
    f.units[0].blow = blow(None, RIGHT, 1);
    f.act(Act::Use(2, Hex(3, 3))).unwrap();
    assert!(f.units[0].blow.is_none() && f.units[0].open() && !f.held(f.at));
    let night = f.forecast();
    assert!(night.loss == 0 && !night.after.units[0].dazed && night.after.units[0].blow.is_some());
}
#[test]
fn an_open_hunter_closes_after_your_next_turn() {
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Toad, 1, Hex(8, 0))]);
    f.units[0].broken = 2;
    f.act(Act::End).unwrap();
    assert!(f.units[0].open());
    f.act(Act::End).unwrap();
    assert!(!f.units[0].open());
}
#[test]
fn a_blow_by_its_own_kind_opens_a_hunter_or_counts_double_and_closes_it() {
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Fox, 1, Hex(5, 3)), (Body::Toad, 9, Hex(4, 3))]);
    f.units[0].blow = blow(None, LEFT, 1);
    let bite = f.units[0].hunter.attack();
    let once = f.forecast().after;
    assert_eq!((lost(&once, 1), once.units[1].open()), (bite, true));
    f.units[1].broken = 1;
    let twice = f.forecast();
    assert_eq!((lost(&twice.after, 1), twice.after.units[1].open()), (2 * bite, false));
    assert!(twice.events.contains(&Event::Bare(2)) && !twice.events.contains(&Event::Crack(2)));
}
#[test]
fn ice_carries_you_on_and_a_pit_ends_it() {
    let push = |f: &mut Fight| {
        f.at = Hex(3, 3);
        f.act(Act::Use(0, Hex(4, 3))).unwrap();
    };
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Boar, 1, Hex(4, 3))]);
    (5..8).for_each(|x| put(&mut f, Hex(x, 3), Tile::Ice));
    push(&mut f);
    assert_eq!((f.units[0].at, f.kneeling.len()), (Hex(8, 3), 0), "an arrow sends it across the whole sheet");
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Boar, 1, Hex(4, 3)), (Body::Boar, 4, Hex(1, 3))]);
    put(&mut f, Hex(5, 3), Tile::Pit);
    push(&mut f);
    assert_eq!((f.kneeling.as_slice(), f.units[0].at), (&[0][..], Hex(4, 3)), "beaten at the edge, whatever it had left");
    // You only lose your grip for a moment.
    f.act(Act::Finish).unwrap();
    f.at = Hex(4, 3);
    f.units[0].blow = blow(Some(Skill::Charge), RIGHT, 3);
    let night = f.forecast();
    assert_eq!((night.after.at, night.loss), (Hex(4, 3), f.force(&f.units[0], f.units[0].blow.unwrap()) + FALL));
    // The crowned one is too big to be lost.
    let mut f = field(Class::Lal, Goal::Alpha, &[(Body::Boar, 9, Hex(4, 3))]);
    put(&mut f, Hex(5, 3), Tile::Pit);
    push(&mut f);
    assert_eq!((lost(&f, 0), f.kneeling.len()), (Skill::Shoot.damage(1) + FALL, 0));
}
#[test]
fn fire_and_springs_hit_whoever_stays() {
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Boar, 1, Hex(5, 3)), (Body::Toad, 1, Hex(8, 5))]);
    f.hero.learned = vec![Known::plain(Skill::Blaze, 1)];
    f.at = Hex(4, 3);
    f.act(Act::Use(2, Hex(6, 3))).unwrap();
    assert_eq!(f.flames.len(), 3);
    let hp = f.units[0].hp;
    f.units[0].blow = blow(None, LEFT, 1);
    assert_eq!(f.forecast().after.units[0].hp, hp - FLAME);
    // A spring under its feet takes its blow as well.
    f.flames.clear();
    f.spouts = vec![Hex(5, 3)];
    let night = f.forecast();
    assert_eq!((night.loss, night.after.units[0].hp), (0, hp - WATER));
    // Shoved into the flames counts once more.
    f.spouts.clear();
    f.flames = vec![(Hex(6, 3), 2)];
    f.act(Act::Use(0, Hex(5, 3))).unwrap();
    assert_eq!(f.units[0].hp, hp - Skill::Shoot.damage(1) - FLAME);
}
#[test]
fn the_ground_hurts_hunters_more_the_deeper_you_are() {
    let slam = |depth| {
        let mut f = field(Class::Lal, Goal::Seed, &[(Body::Shell, 9, Hex(5, 3))]);
        f.depth = depth;
        put(&mut f, Hex(6, 3), Tile::Rock);
        f.act(Act::Use(0, Hex(5, 3))).unwrap();
        lost(&f, 0) - Skill::Shoot.damage(1)
    };
    assert_eq!([1, 3, 5, 7].map(slam), [SLAM, SLAM * 3 / 2, SLAM * 2, SLAM * 5 / 2]);
}

// ---- hares

#[test]
fn a_hare_is_a_wall_and_nothing_you_do_harms_it() {
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Boar, 1, Hex(5, 3))]);
    f.hares = vec![Hex(6, 3)];
    f.act(Act::Use(0, Hex(5, 3))).unwrap();
    assert_eq!((lost(&f, 0), f.units[0].open(), f.hares.len()), (Skill::Shoot.damage(1) + SLAM, true, 1));
    assert!(f.route(Hex(6, 3)).is_none());
}
#[test]
fn a_hunter_goes_for_the_nearer_hare_and_the_crowned_one_does_not() {
    for (goal, crowned) in [(Goal::Seed, false), (Goal::Alpha, true)] {
        let mut f = field(Class::Lal, goal, &[(Body::Boar, 1, Hex(7, 3))]);
        f.at = Hex(3, 3);
        f.hares = vec![Hex(8, 1)];
        let after = f.forecast().after;
        assert_eq!(after.marks(&after.units[0]).contains(&Hex(8, 1)), !crowned);
    }
}
#[test]
fn your_beast_grows_on_a_hare_too() {
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Toad, 1, Hex(8, 0))]);
    f.units.push(Unit { hp: 1, ..beast(50, Body::Fox, Hex(2, 3)) });
    f.hares = vec![Hex(4, 3)];
    f.act(Act::Send(50, Hex(3, 3))).unwrap();
    f.act(Act::End).unwrap();
    let fox = f.unit(50).unwrap();
    assert_eq!((fox.hunter.stage(), fox.hunter.level, fox.hp, f.eaten), (1, 1, fox.max_hp, 1));
}

// ---- judging

#[test]
fn the_alpha_is_judged_with_everyone_else() {
    let mut f = field(Class::Saye, Goal::Alpha, &[(Body::Fox, 1, Hex(3, 3)), (Body::Moth, 1, Hex(4, 3)), (Body::Toad, 1, Hex(8, 5))]);
    assert!(f.units[0].crowned && f.first == Some(0));
    (f.units[0].hp, f.units[1].hp) = (1, 1);
    f.act(Act::Use(0, Hex(3, 3))).unwrap();
    assert_eq!((f.kneeling.len(), f.forecast().loss), (2, 0));
    f.act(Act::Finish).unwrap();
    assert_eq!(f.over, None, "the moth still waits for your word");
    f.act(Act::Finish).unwrap();
    assert_eq!((f.over, f.finished.len()), (Some(Outcome::Goal), 2));
}
#[test]
fn a_beaten_hunter_waits_for_your_word() {
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Moth, 1, Hex(4, 3)), (Body::Toad, 1, Hex(8, 5))]);
    f.units[0].hp = 1;
    f.act(Act::Use(0, Hex(4, 3))).unwrap();
    assert_eq!(f.kneeling, [0]);
    assert!(f.act(Act::End).is_err() && f.act(Act::Walk(Hex(1, 3))).is_err());
    let kill = f.after(Act::Finish).unwrap();
    assert_eq!((kill.hero.xp, kill.finished.len(), kill.hero.learned.len()), (5, 1, 0));
    // Even a hunter too young to use its skill teaches it.
    f.act(Act::Spare(0)).unwrap();
    assert_eq!((f.hero.xp, f.spared.len(), f.hero.learned[0]), (0, 1, Known::plain(Skill::Dust, 1)));
    assert!(f.unit(0).is_none());
}
#[test]
fn finishing_pays_by_age_twice_for_family_and_more_for_revenge() {
    let xp = |level, fed, known, felled| Hunter { fed, known, felled, ..hunter(1, Body::Fox, level) }.xp();
    assert_eq!([1, GROWN, ELDER].map(|l| xp(l, 0, false, 0)), [5, 6, 7]);
    assert_eq!((xp(1, 1, false, 0), xp(1, 0, true, 0), xp(1, 0, true, 8)), (6, 10, 14));
}
/// Kneeling hunters, spared in turn.
#[test]
fn a_spared_hunter_teaches_what_it_knows() {
    let spare = |f: &mut Fight, body: Body, gift: Option<Gift>, slot: usize| {
        let id = 90 + f.spared.len() as u32;
        f.units.push(Unit { hp: 0, ..Unit::new(Hunter { gift, ..hunter(id, body, 1) }, Hex(0, 0), false) });
        f.kneeling.push(id);
        f.act(Act::Spare(slot)).unwrap();
        f.hero.learned.iter().map(|k| (k.skill, k.gift)).collect::<Vec<_>>()
    };
    let mut f = field(Class::Lal, Goal::Seed, &[]);
    f.hero.hp -= 9;
    assert_eq!(spare(&mut f, Body::Fox, Some(Gift::Venom), 0), [(Skill::Pounce, Some(Gift::Venom))]);
    // A plain one has nothing new: it heals instead, and the gift stays.
    assert_eq!(spare(&mut f, Body::Fox, None, 0), [(Skill::Pounce, Some(Gift::Venom))]);
    assert_eq!(f.hero.hp, f.hero.max_hp - 9 + MERCY);
    assert_eq!(spare(&mut f, Body::Fox, Some(Gift::Ember), 0), [(Skill::Pounce, Some(Gift::Ember))], "another gift is a lesson");
    assert_eq!(spare(&mut f, Body::Boar, None, KEEP), [(Skill::Pounce, Some(Gift::Ember))], "and any can be turned down");
    assert_eq!(f.hero.hp, f.hero.max_hp - 9 + 2 * MERCY);
    assert_eq!(spare(&mut f, Body::Moth, None, 1), [(Skill::Dust, None)], "there is one place before the first Elder");
    f.hero.wide = true;
    f.rest[3] = 2;
    spare(&mut f, Body::Shell, None, 0);
    assert_eq!(spare(&mut f, Body::Newt, None, 1), [(Skill::Dust, None), (Skill::Blaze, None)], "a third takes the place you choose");
    assert_eq!(f.rest[3], 0, "and is ready");
}
#[test]
fn a_skill_keeps_the_gifts_of_whoever_taught_it() {
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Boar, 1, Hex(5, 3)), (Body::Shell, 1, Hex(8, 3))]);
    (f.units[0].hunter.gift, f.units[0].hp) = (Some(Gift::Venom), 1);
    f.at = Hex(2, 3);
    f.act(Act::Use(0, Hex(5, 3))).unwrap();
    f.act(Act::Spare(0)).unwrap();
    assert_eq!(f.hero.learned, [Known { gift: Some(Gift::Venom), ..Known::plain(Skill::Charge, 1) }]);
    f.units[0].at = Hex(5, 3);
    f.ap = 4;
    f.act(Act::Use(2, Hex(5, 3))).unwrap();
    assert_eq!(f.units[0].poison, 2);
    assert_eq!(f.forecast().after.units[0].hp, f.units[0].hp - 2);
}
#[test]
fn every_gift_does_what_it_says_on_a_skill() {
    let with = |gift: Option<Gift>| {
        let mut f = field(Class::Lal, Goal::Seed, &[(Body::Shell, 9, Hex(2, 3)), (Body::Toad, 1, Hex(8, 5))]);
        f.hero.learned = vec![Known { gift, ..Known::plain(Skill::Quake, 1) }];
        let far = f.skills()[2].range();
        f.act(Act::Use(2, f.at)).unwrap();
        (f.ap, f.block, far, lost(&f, 0), f.units[0].at, f.units[0].poison, f.flames.len())
    };
    assert_eq!(with(None), (2, 0, 2, 3, Hex(3, 3), 0, 0));
    assert_eq!(with(Some(Gift::Swift)), (3, 0, 2, 3, Hex(3, 3), 0, 0));
    assert_eq!(with(Some(Gift::Shell)), (2, 3, 2, 3, Hex(3, 3), 0, 0));
    assert_eq!(with(Some(Gift::Wings)), (2, 0, 3, 3, Hex(3, 3), 0, 0));
    assert_eq!(with(Some(Gift::Tusks)), (2, 0, 2, 5, Hex(4, 3), 0, 0));
    assert_eq!(with(Some(Gift::Venom)), (2, 0, 2, 3, Hex(3, 3), 2, 0));
    assert_eq!(with(Some(Gift::Ember)), (2, 0, 2, 3, Hex(3, 3), 0, 1));
}

// ---- walking and goals

#[test]
fn you_walk_around_brambles_when_you_can_pay_for_it() {
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Fox, 1, Hex(8, 0))]);
    put(&mut f, Hex(1, 3), Tile::Thorn);
    assert_eq!(f.route(Hex(2, 3)).unwrap().0, 3);
    f.ap = 2;
    assert_eq!(f.route(Hex(2, 3)).unwrap(), (2, vec![Hex(0, 3), Hex(1, 3), Hex(2, 3)]));
}
#[test]
fn an_empty_board_is_quiet_but_not_won() {
    let mut f = field(Class::Lal, Goal::Lanterns, &[(Body::Fox, 1, Hex(8, 0))]);
    f.turn = NIGHT + 3;
    assert!(f.forecast().loss > 0, "the dark hurts while a hunter stands");
    f.units.clear();
    f.act(Act::End).unwrap();
    assert_eq!((f.hero.hp, f.over), (f.hero.max_hp, None));
    for to in [Hex(2, 3), Hex(8, 5)] {
        f.act(Act::Walk(to)).unwrap();
    }
    assert_eq!((f.ap, f.over), (f.hero.ap, Some(Outcome::Goal)), "the way there is free");
}
#[test]
fn seed_lanterns_and_fire_can_be_won_without_a_kill() {
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Shell, 1, Hex(0, 0))]);
    f.at = Hex(4, 5);
    f.act(Act::Walk(Hex(5, 5))).unwrap();
    assert!(f.carrying && f.over.is_none());
    f.at = Hex(7, 3);
    f.act(Act::Walk(Hex(8, 3))).unwrap();
    assert_eq!(f.over, Some(Outcome::Goal));

    let mut f = field(Class::Lal, Goal::Lanterns, &[(Body::Shell, 1, Hex(8, 0))]);
    f.act(Act::Walk(Hex(2, 3))).unwrap();
    assert_eq!(f.lit, [true, true, false], "lanterns on the way are lit in passing");
    f.at = Hex(7, 5);
    f.act(Act::Walk(Hex(8, 5))).unwrap();
    assert_eq!(f.over, Some(Outcome::Goal));

    let mut f = field(Class::Boran, Goal::Fire, &[(Body::Shell, 1, Hex(8, 0))]);
    for _ in 0..NIGHT {
        assert_eq!(f.over, None);
        f.act(Act::End).unwrap();
    }
    assert_eq!(f.over, Some(Outcome::Goal));
}
#[test]
fn you_always_keep_two_action_points() {
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Shell, 1, Hex(8, 0))]);
    (f.drain, f.carrying) = (6, true);
    f.act(Act::End).unwrap();
    assert_eq!((f.ap, f.drain), (2, 0));
}
#[test]
fn stones_break_under_their_own_blows_only() {
    let mut f = field(Class::Boran, Goal::Stones, &[(Body::Fox, 1, Hex(6, 3))]);
    f.at = Hex(5, 3);
    f.units[0].blow = blow(None, LEFT, 1);
    assert_eq!(f.marks(&f.units[0]), [Hex(5, 3), Hex(4, 3)]);
    assert!(f.taken(Hex(4, 3)) && f.targets(0) == [Hex(6, 3)]);
    assert_eq!(f.forecast().after.lit, [true, false, false]);
    f.lit = vec![false, true, true];
    f.act(Act::End).unwrap();
    assert_eq!(f.over, Some(Outcome::Goal));
}
#[test]
fn the_dark_runs_after_you_in_a_flight() {
    let mut f = field(Class::Lal, Goal::Flight, &[(Body::Toad, 1, Hex(8, 0))]);
    // The toad sits in a hole, so only the dark is after you.
    [Hex(7, 0), Hex(7, 1), Hex(8, 1)].into_iter().for_each(|h| put(&mut f, h, Tile::Rock));
    assert_eq!((f.swallowed(), f.forecast().loss), ((0, 1), SWALLOW));
    f.act(Act::Walk(Hex(4, 3))).unwrap();
    for _ in 0..2 {
        assert_eq!(f.forecast().loss, 0);
        f.act(Act::End).unwrap();
    }
    assert_eq!((f.swallowed(), f.forecast().loss), ((3, 5), SWALLOW));
    f.at = Hex(7, 3);
    f.act(Act::Walk(Hex(8, 3))).unwrap();
    assert_eq!(f.over, Some(Outcome::Goal));
}
#[test]
fn a_freed_cub_fights_beside_you() {
    let mut f = field(Class::Lal, Goal::Cage, &[(Body::Toad, 1, Hex(8, 0))]);
    f.cub = Some(hunter(70, Body::Moth, 1));
    f.at = Hex(4, 5);
    f.act(Act::Walk(Hex(5, 5))).unwrap();
    assert!(f.unit(70).is_some_and(|u| u.friend && u.at.dist(f.at) == 1) && f.carrying && f.over.is_none());
    f.at = Hex(7, 3);
    f.act(Act::Walk(Hex(8, 3))).unwrap();
    assert_eq!(f.over, Some(Outcome::Goal));
}

// ---- your beast

#[test]
fn your_beast_strikes_on_the_same_night_and_never_at_you() {
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Boar, 1, Hex(5, 3))]);
    f.units.push(beast(50, Body::Fox, Hex(2, 3)));
    f.at = Hex(3, 2);
    assert!(f.act(Act::Send(0, Hex(5, 2))).is_err(), "a hunter doesn't listen to you");
    // Between you and the hunter it has nothing it may hit on your side.
    let mut near = f.clone();
    (near.at, near.units[0].at) = (Hex(5, 3), Hex(8, 0));
    near.act(Act::Send(50, Hex(4, 3))).unwrap();
    assert!(near.unit(50).unwrap().blow.is_none());
    f.act(Act::Send(50, Hex(4, 3))).unwrap();
    assert!(f.act(Act::Send(50, Hex(2, 3))).is_err() && f.ap == 3, "once a turn, for 1 AP");
    assert_eq!(f.marks(f.unit(50).unwrap()), [Hex(5, 3), Hex(6, 3)]);
    assert!(lost(&f.forecast().after, 0) > 0);
}
#[test]
fn your_beast_limps_home_instead_of_kneeling() {
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Boar, 1, Hex(5, 3))]);
    f.units.push(Unit { hp: 1, ..beast(50, Body::Fox, Hex(4, 3)) });
    f.units[0].blow = blow(None, LEFT, 1);
    f.act(Act::End).unwrap();
    assert!(f.unit(50).is_none() && f.limping == [50] && f.kneeling.is_empty());
}
#[test]
fn your_beast_makes_way_for_you() {
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Fox, 1, Hex(8, 0))]);
    f.units.push(beast(50, Body::Boar, Hex(1, 3)));
    for h in Hex(0, 3).near().filter(|&h| h != Hex(1, 3)) {
        put(&mut f, h, Tile::Rock);
    }
    assert!(f.route(Hex(1, 3)).is_none() && f.route(Hex(2, 3)).is_some_and(|r| r.0 == 2));
    f.act(Act::Walk(Hex(2, 3))).unwrap();
    assert_eq!((f.at, f.ap), (Hex(2, 3), 2));
}
#[test]
fn your_beast_runs_out_of_the_dark() {
    let mut f = field(Class::Lal, Goal::Flight, &[(Body::Fox, 1, Hex(8, 0))]);
    f.units.push(beast(50, Body::Boar, Hex(0, 3)));
    f.at = Hex(3, 0);
    f.turn = 2;
    let to = f.sends(50);
    let dark = f.swallowed().1;
    assert!(to.len() > 1 && to.iter().all(|h| h.0 >= dark || *h == Hex(0, 3)));
}

// ---- boons that build.rs leaves out

/// You with these boons beside a strong boar that is about to bite.
fn bitten(boons: &[Boon]) -> Fight {
    let mut f = field(Class::Boran, Goal::Seed, &[(Body::Boar, 6, Hex(5, 3)), (Body::Toad, 1, Hex(8, 0))]);
    f.at = Hex(4, 3);
    f.units[0].blow = blow(None, LEFT, 1);
    boons.iter().for_each(|&b| f.hero.take(b));
    f
}
#[test]
fn stride_gives_one_step_after_your_attack() {
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Shell, 9, Hex(5, 3))]);
    f.hero.take(Boon::Stride);
    f.ap = 6;
    assert_eq!(f.route(Hex(1, 3)).unwrap().0, 1);
    f.act(Act::Use(0, Hex(5, 3))).unwrap();
    assert_eq!((f.route(Hex(1, 3)).unwrap().0, f.route(Hex(2, 3)).unwrap().0), (0, 1));
    f.act(Act::Walk(Hex(1, 3))).unwrap();
    f.act(Act::Use(0, Hex(6, 3))).unwrap();
    assert_eq!((f.ap, f.route(Hex(2, 3)).unwrap().0), (2, 1), "once a turn");
}
#[test]
fn feint_stuns_the_first_hunter_that_hits_nobody() {
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Fox, 1, Hex(5, 0)), (Body::Fox, 1, Hex(5, 5))]);
    (0..2).for_each(|i| f.units[i].blow = blow(None, RIGHT, 1));
    let dazed = |f: &Fight| f.forecast().after.units.iter().map(|u| u.dazed).collect::<Vec<_>>();
    assert_eq!(dazed(&f), [false, false]);
    f.hero.take(Boon::Feint);
    assert_eq!(dazed(&f), [true, false]);
}
#[test]
fn second_wind_and_pyre_answer_a_kneeling_hunter() {
    let mut f = bitten(&[Boon::SecondWind, Boon::Pyre]);
    f.units[0].hp = 1;
    f.rest[1] = 2;
    f.act(Act::Use(0, Hex(5, 3))).unwrap();
    assert_eq!((f.ap, f.rest[1]), (4, 0));
    assert!(Hex(5, 3).near().all(|h| f.burning(h)) && !f.burning(Hex(5, 3)));
}
#[test]
fn bulwark_blocks_for_whoever_stands_still_and_thorn_hide_strikes_back() {
    let bite = bitten(&[]).forecast().loss;
    let mut f = bitten(&[Boon::Bulwark]);
    assert_eq!((f.forecast().loss, lost(&f.forecast().after, 0)), (bite - 6, 0));
    f.hero.take(Boon::ThornHide);
    assert_eq!(lost(&f.forecast().after, 0), 6);
    f.walked = true;
    assert_eq!((f.forecast().loss, lost(&f.forecast().after, 0)), (bite, 0));
}
#[test]
fn landslide_spends_your_block() {
    let mut f = bitten(&[Boon::Landslide]);
    f.block = 6;
    f.act(Act::Use(0, Hex(5, 3))).unwrap();
    assert_eq!((lost(&f, 0), f.block), (Skill::Hammer.damage(1) + 6, 0));
}
#[test]
fn nightmare_counts_an_open_hunter_three_times() {
    let hit = |boons: &[Boon]| {
        let mut f = bitten(boons);
        f.units[0].broken = 1;
        f.act(Act::Use(0, Hex(5, 3))).unwrap();
        lost(&f, 0)
    };
    assert_eq!((hit(&[]), hit(&[Boon::Nightmare])), (8, 12));
}
#[test]
fn plague_jumps_from_whoever_kneels() {
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Boar, 1, Hex(3, 3)), (Body::Shell, 1, Hex(5, 3)), (Body::Toad, 1, Hex(6, 3))]);
    [Boon::Rot, Boon::Plague].into_iter().for_each(|b| f.hero.take(b));
    (f.units[0].hp, f.units[0].rot) = (1, 4);
    f.act(Act::Use(0, Hex(3, 3))).unwrap();
    assert_eq!([f.units[1].rot, f.units[2].rot], [4, 0], "within 2 hexes");
}
#[test]
fn fever_turns_a_poisoned_hunter_on_its_own() {
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Boar, 1, Hex(5, 3)), (Body::Toad, 1, Hex(7, 3))]);
    f.units[0].poison = 2;
    let turns = |f: &Fight| f.forecast().events.iter().any(|e| matches!(e, Event::Mark(0, m) if m.contains(&Hex(7, 3))));
    assert!(!turns(&f));
    f.hero.take(Boon::Fever);
    assert!(turns(&f));
}
#[test]
fn wildfire_leaps_to_hunters_beside_a_flame() {
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Shell, 1, Hex(5, 3))]);
    f.flames = vec![(Hex(6, 3), 2)];
    assert_eq!(lost(&f.forecast().after, 0), 0);
    f.hero.take(Boon::Wildfire);
    assert_eq!(lost(&f.forecast().after, 0), FLAME);
}

// ---- relics: what each gives and takes

fn worn(r: Relic) -> Fight {
    let mut f = bitten(&[]);
    f.hero.wear(r);
    f
}
#[test]
fn thorn_coat_answers_every_hit_and_never_blocks() {
    let mut f = worn(Relic::Thorns);
    let night = f.forecast();
    assert_eq!(lost(&night.after, 0), night.loss);
    f.hero.take(Boon::Bulwark);
    assert_eq!(f.forecast().loss, night.loss);
    f.hero.learned = vec![Known { gift: Some(Gift::Shell), ..Known::plain(Skill::Dust, 1) }];
    f.act(Act::Use(2, Hex(5, 3))).unwrap();
    assert_eq!(f.block, 0);
}
#[test]
fn stag_tooth_holds_one_more_skill_and_all_rest_longer() {
    let (mut f, plain) = (worn(Relic::Tooth), Hero::new(Class::Boran));
    assert_eq!((plain.slots(), f.hero.slots()), (1, 2));
    f.hero.wide = true;
    assert_eq!(f.hero.slots(), 3);
    let quake = Known::plain(Skill::Quake, 1);
    assert_eq!((plain.rest(quake), f.hero.rest(quake), f.hero.rest(Known::plain(Skill::Hammer, 1))), (3, 4, 0));
}
#[test]
fn iron_acorn_softens_every_hit_and_nobody_moves_you() {
    assert_eq!(worn(Relic::Acorn).forecast().loss, bitten(&[]).forecast().loss - 3);
    for skill in [Skill::Charge, Skill::Tongue] {
        let mut f = worn(Relic::Acorn);
        f.units[0] = Unit { blow: blow(Some(skill), LEFT, 3), ..Unit::new(hunter(0, if skill == Skill::Charge { Body::Boar } else { Body::Toad }, 4), Hex(7, 3), false) };
        let night = f.forecast();
        assert!(night.after.at == f.at && night.loss > 0, "{skill:?}");
        f.hero.relics.clear();
        assert_ne!(f.forecast().after.at, f.at);
    }
}
#[test]
fn silver_thread_lifts_you_once_a_valley() {
    let mut f = worn(Relic::Thread);
    f.hero.hp = f.hero.max_hp / 3 + 1;
    f.units[0].hunter.level = 14;
    let night = f.forecast();
    assert!(night.after.hero.hp == f.hero.max_hp / 3 && night.after.over.is_none() && night.events.contains(&Event::Relic(Relic::Thread)));
    // Below a third it lifts you up and takes nothing.
    f.hero.hp = 3;
    let night = f.forecast();
    assert!(night.after.hero.hp == f.hero.max_hp / 3 && !night.events.iter().any(|e| matches!(e, Event::Hurt(_, n) if *n < 0)));
    f.used = vec![Relic::Thread];
    assert_eq!(f.forecast().after.over, Some(Outcome::Dead));
}
/// Tusks push you along the blow. The same blow must not catch you again there.
#[test]
fn one_blow_hits_one_body_once() {
    let mut f = field(Class::Boran, Goal::Seed, &[(Body::Fox, 1, Hex(5, 3))]);
    f.at = Hex(4, 3);
    f.units[0].blow = blow(None, LEFT, 1);
    let plain = f.forecast().loss;
    f.units[0].hunter.gift = Some(Gift::Tusks);
    f.units[0].blow = blow(None, LEFT, 1);
    let night = f.forecast();
    assert_eq!((night.events.iter().filter(|e| matches!(e, Event::Hurt(Who::Hero, _))).count(), night.loss >= plain), (1, true));
}
#[test]
fn honey_jar_pays_for_mercy() {
    let mut f = worn(Relic::Honey);
    f.units[0].hp = 1;
    f.act(Act::Use(0, Hex(5, 3))).unwrap();
    f.act(Act::Spare(0)).unwrap();
    assert_eq!((f.hero.xp, f.hero.learned.len()), (6, 1));
}
#[test]
fn star_mirror_doubles_your_damage_and_halves_your_hp() {
    let mut f = worn(Relic::Mirror);
    assert_eq!((f.hero.max_hp, f.hero.hp), (24, 24));
    f.act(Act::Use(0, Hex(5, 3))).unwrap();
    assert_eq!(lost(&f, 0), 2 * Skill::Hammer.damage(1));
}
#[test]
fn hunting_horn_silences_your_own_attack() {
    let mut f = worn(Relic::Horn);
    assert!(!f.ready(0) && f.act(Act::Use(0, Hex(5, 3))).is_err() && f.ap == 4);
    assert!(f.ready(1));
}
#[test]
fn moon_dial_gives_a_point_and_brings_the_dark_sooner() {
    let mut hero = Hero::new(Class::Lal);
    hero.wear(Relic::Dial);
    let f = Fight::new(hero, 1, Board::first(&mut Dice(1)), Cast { pack: vec![hunter(0, Body::Fox, 1)], ..Default::default() }, &mut Dice(1));
    assert_eq!((f.ap, f.night), (5, NIGHT - 2));
    assert_eq!(f.after(Act::End).unwrap().ap, 5);
}

// ---- the promise of the forecast

/// Any hero, any pack, any ground.
fn arena(dice: &mut Dice) -> Fight {
    let depth = 1 + dice.pick(8) as i32;
    let scene = SCENES.get(dice.pick(12)).copied();
    let goals: Vec<Goal> = GOALS.into_iter().chain([Goal::Elder, Goal::Hart]).filter(|&g| scene.is_none_or(|s| s.fits(g))).collect();
    let goal = goals[dice.pick(goals.len())];
    let gift = |dice: &mut Dice| GIFTS.get(dice.pick(9)).copied();
    let mut any = |id: u32, body: Body| {
        let (a, b) = (gift(dice), gift(dice));
        Hunter { gift: a.filter(|&g| g != body.gift()), second: b.filter(|&g| g != body.gift() && a.is_some() && a != b), fed: (dice.pick(6) == 0) as u8, ..hunter(id, body, 1 + dice.pick(17) as i32) }
    };
    let mut pack: Vec<_> = (0..room(depth) as u32).map(|i| any(i, BODIES[(i as usize * 5 + depth as usize) % 6])).collect();
    if goal == Goal::Hart {
        pack[0].body = Body::Hart;
    }
    let (one, two, cub, friend) = (any(50, Body::Fox), any(51, Body::Toad), any(52, Body::Boar), any(53, Body::Newt));
    let guest = (dice.pick(4) == 0).then_some(friend);
    let learned: Vec<_> = (0..3).map(|i| Known { skill: BODIES[(depth as usize + 2 * i) % 6].skill(), rank: 1, gift: gift(dice), second: None, lent: None, reach: 0 }).collect();
    let mut hero = Hero::new([Class::Lal, Class::Boran, Class::Saye][dice.pick(3)]);
    (hero.max_hp, hero.level) = (120, depth);
    BOONS.into_iter().filter(|_| dice.pick(3) == 0).for_each(|b| hero.take(b));
    RELICS.into_iter().filter(|_| dice.pick(4) == 0).for_each(|r| hero.wear(r));
    (hero.hp, hero.learned) = (hero.max_hp, learned);
    for s in SLOTS {
        if dice.pick(2) == 0 { continue; }
        let (power, lines) = (1 + dice.pick(5) as i32, 1 + dice.pick(4));
        hero.dress(Item::make(dice, power, lines, Some(s), None));
    }
    hero.tools = (0..dice.pick(4)).map(|_| TOOLS[dice.pick(6)]).collect();
    let twist = [Twist::Early, Twist::Late, Twist::Flood, Twist::Thorns, Twist::Embers, Twist::Warren, Twist::Hoard].get(dice.pick(14)).copied();
    let cast = Cast { pack, beast: (dice.pick(2) == 0).then_some((one, false)), other: (dice.pick(3) == 0).then_some((two, true)), cub: Some(cub), guest, ready: true, scene };
    let board = Board::staged(scene, goal, [SHAPES; 2], region(depth), dice);
    let mut f = Fight::new(hero, depth, board, cast, dice);
    f.cold(dice.pick(6));
    f.furnish(dice.pick(4), twist);
    if dice.pick(2) == 0 && let Some(u) = f.units.iter_mut().find(|u| u.crowned) { u.hp = u.max_hp / 2 }
    f
}
#[test]
fn the_forecast_is_exactly_what_the_night_brings() {
    let mut nights = 0;
    for seed in 0..1500 {
        let mut dice = Dice(seed);
        let mut f = arena(&mut dice);
        for _ in 0..150 {
            if f.over.is_some() {
                break;
            }
            let all = acts(&f);
            let a = all[dice.pick(all.len())];
            let told = (a == Act::End).then(|| f.forecast());
            let (hp, was) = (f.hero.hp, f.clone());
            let ev = f.act(a).unwrap_or_else(|e| panic!("seed {seed}: {a:?} {e}"));
            if let Some(t) = told {
                nights += 1;
                foretold(&t, &ev, &f, &format!("seed {seed}"));
                assert!(t.loss == hp - f.hero.hp && t.loss == was.night_of(false).loss, "seed {seed}");
            }
            holds(&f, &format!("seed {seed} after {a:?}"));
        }
    }
    assert!(nights > 3000, "{nights}");
}

// ---- gear, tools and chests

fn wearing(lines: &[(Line, i32)], foes: &[(Body, i32, Hex)]) -> Fight {
    let mut f = field(Class::Lal, Goal::Seed, foes);
    f.hero.worn[0] = Some(Item { name: "It".into(), slot: Slot::Hand, blood: Gift::Swift, power: 1, lines: lines.to_vec(), past: String::new() });
    f
}
#[test]
fn what_you_wear_does_what_it_says() {
    let hit = |lines: &[(Line, i32)]| {
        let mut f = wearing(lines, &[(Body::Boar, 4, Hex(3, 3)), (Body::Toad, 4, Hex(8, 0))]);
        f.fresh = true;
        f.act(Act::Use(0, Hex(3, 3))).unwrap();
        lost(&f, 0)
    };
    let bare = hit(&[]);
    assert_eq!(hit(&[(Line::Might, 2)]), bare + 2);
    assert_eq!(hit(&[(Line::Bane(Body::Boar), 3)]), bare + 3);
    assert_eq!(hit(&[(Line::Bane(Body::Fox), 3)]), bare);
    assert_eq!(hit(&[(Line::Opener, 6), (Line::Might, 1)]), bare + 7);
    let struck = |lines: &[(Line, i32)]| {
        let mut f = wearing(lines, &[(Body::Boar, 9, Hex(1, 3))]);
        f.units[0].blow = blow(None, 3, 1);
        f.act(Act::End).unwrap();
        f.hero.max_hp - f.hero.hp
    };
    let open = struck(&[]);
    assert!(open > 6, "{open}");
    assert_eq!(struck(&[(Line::Skin, 1), (Line::Ward(Body::Boar), 2)]), open - 3);
    assert_eq!(struck(&[(Line::Ward(Body::Fox), 5)]), open);
}
#[test]
fn two_of_one_blood_lend_it_to_your_own_attack_and_three_to_every_skill() {
    let mut hero = Hero::new(Class::Boran);
    hero.learned = vec![Known::plain(Skill::Quake, 1)];
    let piece = |s: Slot| Item::make(&mut Dice(s as u64), 1, 1, Some(s), Some(Gift::Ember));
    let lent = |h: &Hero| Fight::new(h.clone(), 1, Board::make(Goal::Seed, [9; 2], 0, &mut Dice(1)), Cast { pack: vec![hunter(0, Body::Fox, 1)], ..Default::default() }, &mut Dice(1)).skills().iter().map(|k| k.lent.is_some()).collect::<Vec<_>>();
    hero.dress(piece(Slot::Hand));
    assert!(lent(&hero).iter().all(|l| !l));
    hero.dress(piece(Slot::Coat));
    assert!(lent(&hero)[0] && !lent(&hero).last().unwrap());
    hero.dress(piece(Slot::Charm));
    assert!(lent(&hero).iter().all(|l| *l));
    let hp = hero.max_hp;
    let old = hero.strip(Slot::Coat as usize).unwrap();
    assert_eq!(hp - hero.max_hp, old.sum(Line::Health));
}
#[test]
fn every_tool_works_once_and_costs_no_time() {
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Boar, 4, Hex(3, 3)), (Body::Toad, 4, Hex(8, 0))]);
    f.hero.tools = vec![Tool::Cake, Tool::Salt, Tool::Smoke, Tool::Firepot, Tool::Bait, Tool::Oil];
    f.hero.hp = 5;
    let (ap, night) = (f.ap, f.night);
    f.act(Act::Tool(0, f.at)).unwrap();
    assert_eq!((f.hero.hp, f.ap), (5 + f.hero.max_hp / 3, ap));
    f.act(Act::Tool(0, f.at)).unwrap();
    assert_eq!(f.ap, ap + 2);
    assert!(f.act(Act::Tool(0, Hex(8, 0))).is_err(), "too far");
    f.act(Act::Tool(0, Hex(3, 3))).unwrap();
    assert!(f.units[0].open() && f.units[0].blow.is_none());
    f.act(Act::Tool(0, Hex(3, 3))).unwrap();
    assert!(f.burning(Hex(3, 3)) && f.burning(Hex(4, 3)));
    f.act(Act::Tool(0, Hex(1, 1))).unwrap();
    assert!(f.hares.contains(&Hex(1, 1)));
    f.act(Act::Tool(0, f.at)).unwrap();
    assert!(f.night == night + 2 && f.hero.tools.is_empty() && f.act(Act::Tool(0, f.at)).is_err());
}
#[test]
fn a_chest_opens_when_you_step_on_it() {
    let mut f = field(Class::Lal, Goal::Seed, &[(Body::Toad, 1, Hex(8, 0))]);
    f.chests = vec![Hex(1, 3)];
    let ev = f.act(Act::Walk(Hex(1, 3))).unwrap();
    assert!(ev.iter().any(|e| matches!(e, Event::Loot(_))) && f.looted == 1 && f.chests.is_empty());
}
