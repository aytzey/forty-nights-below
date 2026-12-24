//! Scenes, and what an Elder does once.
mod common;
use common::*;
use nights_rules::*;

const LEFT: usize = 3;
const RIGHT: usize = 0;

/// An open field with a scene on it and hunters where the test wants them.
fn stage(scene: Option<Scene>, goal: Goal, foes: &[(Body, Hex)]) -> Fight {
    let sites = match goal { Goal::Seed => vec![Hex(8, 5)], Goal::Fire => vec![Hex(3, 3)], _ => vec![] };
    let board = Board { tiles: vec![Tile::Ground; CELLS], goal, start: Hex(0, 3), sites, gate: Hex(8, 3), shape: 0, place: 0 };
    let pack = foes.iter().enumerate().map(|(i, f)| hunter(i as u32 * 2, f.0, 1)).collect();
    let mut f = Fight::new(Hero::new(Class::Boran), 1, board, Cast { pack, scene, ..Default::default() }, &mut Dice(1));
    for u in &mut f.units { u.at = foes[u.id() as usize / 2].1 }
    f.hares.clear();
    f
}
fn play(f: &mut Fight) -> &mut Play {
    f.play.as_mut().unwrap()
}
fn row(y: i32) -> Vec<Hex> {
    (0..COLS).map(|x| Hex(x, y)).collect()
}
fn lost(f: &Fight, i: usize) -> i32 {
    f.units[i].max_hp - f.units[i].hp
}

#[test]
fn the_wind_moves_everybody_one_hex() {
    let mut f = stage(Some(Scene::Wind), Goal::Seed, &[(Body::Toad, Hex(6, 1)), (Body::Shell, Hex(7, 1))]);
    f.at = Hex(3, 3);
    play(&mut f).dir = RIGHT;
    let night = f.forecast();
    let Some(gust) = night.events.iter().position(|e| *e == Event::Gust(RIGHT)) else { panic!("no gust") };
    let blown: Vec<_> = night.events[gust..].iter().filter_map(|e| match e { Event::Shove(w, a, b, _) if a != b => Some((*w, *a, *b)), _ => None }).collect();
    // The one in front goes first, so nobody runs into anybody.
    assert_eq!(blown, [(Who::Unit(2), Hex(7, 1), Hex(8, 1)), (Who::Unit(0), Hex(6, 1), Hex(7, 1)), (Who::Hero, Hex(3, 3), Hex(4, 3))]);
    // It is a push like any other: water, thorns and rocks do what they always do.
    f.board.tiles[Hex(4, 3).idx()] = Tile::Rock;
    f.board.tiles[Hex(7, 1).idx()] = Tile::Water;
    f.units[1].at = Hex(8, 5);
    let night = f.forecast();
    assert_eq!((night.after.at, lost(&night.after, 0)), (Hex(3, 3), WATER));
    let dir = night.after.play.unwrap().dir;
    assert!([5, 0, 1].contains(&dir), "it turns by one side at most");
}
#[test]
fn the_herd_clears_the_row_it_marked() {
    let mut f = stage(Some(Scene::Herd), Goal::Seed, &[(Body::Toad, Hex(3, 1)), (Body::Toad, Hex(6, 4))]);
    f.units.iter_mut().for_each(|u| u.hp = 20);
    f.at = Hex(1, 1);
    (play(&mut f).dir, play(&mut f).hexes) = (RIGHT, row(1));
    let hero = f.hero.hp;
    let night = f.forecast();
    assert_eq!((night.loss, night.after.hero.hp), (TRAMPLE, hero - TRAMPLE));
    assert_eq!((night.after.units[0].hp, night.after.units[1].hp), (20 - TRAMPLE, 20));
    assert!(night.events.contains(&Event::Shove(Who::Unit(0), Hex(3, 1), Hex(8, 1), Crash::None)), "it carries them to the end");
    // The next row has somebody on it.
    let next = night.after.play.as_ref().unwrap().hexes[0].1;
    assert!([1, 4].contains(&next) || night.after.units.iter().any(|u| u.at.1 == next));
}
#[test]
fn cracked_ground_falls_with_whoever_stands_on_it() {
    let mut f = stage(Some(Scene::Edge), Goal::Alpha, &[(Body::Boar, Hex(4, 2)), (Body::Moth, Hex(8, 5)), (Body::Boar, Hex(8, 0))]);
    assert!(f.cracked().is_empty(), "the first turn is free");
    f.act(Act::End).unwrap();
    assert_eq!(f.cracked().len(), 26);
    for (u, h) in f.units.iter_mut().zip([Hex(4, 2), Hex(8, 5), Hex(8, 0)]) { (u.at, u.blow, u.dazed) = (h, None, true) }
    f.at = Hex(0, 0);
    let before = f.hero.hp;
    f.act(Act::End).unwrap();
    assert!(f.board.tile(Hex(8, 0)) == Tile::Pit && f.board.tile(Hex(1, 1)) == Tile::Ground);
    assert!(f.kneeling == [4], "the boar is beaten, the moth flies");
    assert!(f.at.dist(Hex(0, 0)) < 3 && f.board.tile(f.at).stands() && before - f.hero.hp >= FALL);
    // The next ring goes right after, and it stops at ten hexes.
    assert!(f.cracked().len() == 18 && !f.spent());
    for _ in 0..6 {
        f.hero.hp = 90;
        while f.act(Act::Finish).is_ok() {}
        let _ = f.act(Act::End);
    }
    assert_eq!(Hex::all().filter(|h| f.board.tile(*h) == Tile::Ground).count(), 10);
}
#[test]
fn the_sleeper_hits_everybody_near_once() {
    let mut f = stage(Some(Scene::Sleeper), Goal::Seed, &[(Body::Toad, Hex(5, 2)), (Body::Toad, Hex(8, 0))]);
    play(&mut f).hexes = vec![Hex(4, 2)];
    f.units.iter_mut().for_each(|u| (u.hp, u.dazed) = (20, true));
    f.at = Hex(2, 2);
    let quiet = f.forecast();
    assert!(quiet.loss == 0 && lost(&quiet.after, 0) == f.units[0].max_hp - 20, "it sleeps until somebody hits it");
    assert!(f.taken(Hex(4, 2)), "nobody walks through it");
    f.at = Hex(3, 2);
    f.act(Act::Use(0, Hex(4, 2))).unwrap();
    assert!(f.play.as_ref().unwrap().awake && f.threatened().contains(&Hex(5, 2)) && f.threatened().contains(&f.at));
    let near = f.forecast();
    assert_eq!((near.loss, near.after.units[0].hp, near.after.units[1].hp), (ROAR, 20 - ROAR, 20));
    // Two steps back and it is only their trouble.
    f.at = Hex(1, 2);
    let far = f.forecast();
    assert_eq!((far.loss, far.after.units[0].hp, far.after.play.unwrap().awake), (0, 20 - ROAR, false));
}
#[test]
fn two_packs_hunt_each_other() {
    let mut f = stage(Some(Scene::Packs), Goal::Seed, &[(Body::Fox, Hex(6, 1)), (Body::Fox, Hex(7, 1)), (Body::Fox, Hex(6, 5)), (Body::Fox, Hex(7, 5))]);
    let sides = f.units.iter().filter(|u| u.side == 1).count();
    assert_eq!(sides, 2);
    // Left alone they come to blows.
    (f.at, f.hero.hp) = (Hex(0, 0), 90);
    for (i, u) in f.units.iter_mut().enumerate() { (u.side, u.at) = (i as u8 % 2, Hex(5 + i as i32 % 2, 3 + i as i32 / 2)) }
    let hp: i32 = f.units.iter().map(|u| u.hp).sum();
    for _ in 0..2 { f.act(Act::End).unwrap(); }
    assert!(f.units.iter().map(|u| u.hp).sum::<i32>() < hp);
}
#[test]
fn a_body_on_the_burrow_keeps_it_shut() {
    let mut f = stage(Some(Scene::Burrow), Goal::Fire, &[(Body::Toad, Hex(8, 0)), (Body::Toad, Hex(7, 0)), (Body::Shell, Hex(6, 0)), (Body::Toad, Hex(8, 1))]);
    // A third of them is up here, and at least one. The strongest comes last.
    assert_eq!((f.units.len(), f.coming().len()), (2, 2));
    assert!(f.coming()[1].body == Body::Shell);
    let holes = f.play.as_ref().unwrap().hexes.clone();
    let (hole, next) = (holes[0], f.coming()[0].id);
    assert!(holes.len() == 3 && holes.iter().all(|h| holes.iter().all(|o| h == o || h.dist(*o) > 2)));
    let open = f.forecast();
    assert!(open.events.contains(&Event::Emerge(next, hole)) && open.after.coming().len() == 1);
    assert_eq!(open.after.play.unwrap().hexes, [holes[1], holes[2], hole], "the next one comes out of the next hole");
    f.at = hole;
    let shut = f.forecast();
    assert!(shut.events.contains(&Event::Stuck(hole)) && shut.after.coming().len() == 2);
    // With somebody still down there you have not beaten them all.
    f.units.retain(|u| u.friend);
    assert!(!f.alone());
    // Not even the springs of the grotto mind that nobody is up here.
    f.board.place = 1;
    f.at = Hex(0, 0);
    assert_eq!(f.forecast().after.units.len(), 1);
}
#[test]
fn a_duel_ends_after_three_turns_either_way() {
    let mut dice = Dice(4);
    let board = Board::staged(Some(Scene::Duel), Goal::Alpha, [SHAPES; 2], 0, &mut dice);
    assert_eq!(Hex::all().filter(|h| board.tile(*h).stands()).count(), 19);
    let pack = vec![hunter(0, Body::Toad, 4), hunter(2, Body::Fox, 1), hunter(4, Body::Fox, 1)];
    let mut f = Fight::new(Hero::new(Class::Boran), 3, board, Cast { pack, beast: Some((hunter(9, Body::Boar, 1), true)), scene: Some(Scene::Duel), ..Default::default() }, &mut dice);
    assert_eq!((f.units.len(), f.night, f.play.as_ref().unwrap().waiting.len()), (1, DUEL, 2));
    f.hero.hp = 90;
    f.act(Act::End).unwrap();
    f.act(Act::End).unwrap();
    assert!(f.over.is_none());
    let last = f.forecast();
    assert!(last.events.contains(&Event::Parted) && last.after.over == Some(Outcome::Failed));
}

#[test]
fn a_siege_lasts_ten_turns() {
    let mut f = stage(Some(Scene::Burrow), Goal::Fire, &[(Body::Toad, Hex(8, 0)), (Body::Toad, Hex(7, 0))]);
    assert_eq!((f.vigil(), f.night), (SIEGE, SIEGE));
    for t in 1..=SIEGE {
        assert!(f.over.is_none(), "over on turn {t}");
        f.units.iter_mut().for_each(|u| u.dazed = true);
        (f.hero.hp, f.fire) = (90, 90);
        f.act(Act::End).unwrap();
    }
    assert!(f.over == Some(Outcome::Goal));
    // Without a burrow it is six.
    let f = stage(None, Goal::Fire, &[(Body::Toad, Hex(8, 0))]);
    assert_eq!((f.vigil(), f.night), (NIGHT, NIGHT));
}
#[test]
fn only_the_other_pack_counts_as_the_other_pack() {
    for (friend, side, n) in [(false, 1, 1), (false, 0, 0), (true, 0, 0)] {
        let mut f = stage(Some(Scene::Packs), Goal::Seed, &[(Body::Boar, Hex(3, 1)), (Body::Fox, Hex(4, 1)), (Body::Fox, Hex(8, 0))]);
        for u in &mut f.units { (u.side, u.blow) = (0, None) }
        let u = &mut f.units[0];
        (u.friend, u.side, u.blow) = (friend, side, Some(Blow { skill: None, dir: RIGHT, far: 1, aim: None }));
        f.units[1].hp = 1;
        f.act(Act::End).unwrap();
        assert!(f.kneeling == [2] && f.tally[2] == n, "friend {friend}, side {side}: {:?}", f.tally);
    }
}
#[test]
fn your_beast_makes_room_when_nobody_is_left() {
    let mut f = stage(None, Goal::Seed, &[(Body::Toad, Hex(5, 5)), (Body::Fox, Hex(8, 3))]);
    (f.units[1].friend, f.carrying, f.at) = (true, true, Hex(7, 3));
    assert!(f.route(f.board.gate).is_none(), "not while you fight");
    f.units.remove(0);
    let ev = f.act(Act::Walk(f.board.gate)).unwrap();
    assert!(f.over == Some(Outcome::Goal) && f.units[0].at == Hex(7, 3));
    assert!(ev.contains(&Event::Walk(Who::Unit(2), vec![Hex(8, 3), Hex(7, 3)])));
}

/// An Elder of this body with a hair more than half its blood, and one of its own on the far side.
fn elder(body: Body, at: Hex) -> Fight {
    let goal = if body == Body::Hart { Goal::Hart } else { Goal::Elder };
    let mut f = stage(None, goal, &[(body, at), (Body::Toad, Hex(8, 0))]);
    let u = &mut f.units[0];
    (u.crowned, u.max_hp, u.hp, u.blow) = (true, 60, 31, None);
    f.units[1].dazed = true;
    (f.hero.max_hp, f.hero.hp) = (200, 200);
    f
}
/// The night it rears, and the turn after.
fn reared(f: &mut Fight) -> Vec<Hex> {
    f.units[0].hp = 30;
    let night = f.forecast();
    let marks = night.events.iter().find_map(|e| match e { Event::Rear(0, m) => Some(m.clone()), _ => None }).expect("it rears");
    assert!(!night.events.iter().any(|e| matches!(e, Event::Great(..))), "you see it a turn ahead");
    f.act(Act::End).unwrap();
    assert!(f.units[0].rages());
    // The moth sees less when somebody has stepped in between since.
    assert!(f.marks(&f.units[0]) == marks || f.units[0].hunter.body == Body::Moth);
    marks
}
#[test]
fn an_elder_rears_once_at_half_its_blood() {
    for body in BODIES.into_iter().chain([Body::Hart]) {
        let mut f = elder(body, Hex(5, 3));
        assert!(!f.forecast().events.iter().any(|e| matches!(e, Event::Rear(..))), "{body:?} waits for it");
        reared(&mut f);
        // Stunning it only puts it off.
        let mut late = f.clone();
        (late.units[0].dazed, late.units[0].blow) = (true, None);
        let night = late.forecast();
        assert!(!night.events.iter().any(|e| matches!(e, Event::Great(..))) && night.after.units[0].reared < 2, "{body:?}");
        let ev = f.act(Act::End).unwrap();
        assert!(ev.iter().any(|e| matches!(e, Event::Great(0, _))), "{body:?}");
        for _ in 0..4 {
            f.hero.hp = 200;
            while f.act(Act::Finish).is_ok() {}
            if f.over.is_some() { break; }
            let ev = f.act(Act::End).unwrap();
            assert!(!ev.iter().any(|e| matches!(e, Event::Rear(..) | Event::Great(..))), "{body:?} does it once");
        }
    }
    // Everybody else stays as they were.
    let mut f = stage(None, Goal::Alpha, &[(Body::Boar, Hex(5, 3))]);
    f.units[0].hp = 1;
    assert!(!f.forecast().events.iter().any(|e| matches!(e, Event::Rear(..))));
}
#[test]
fn every_elder_does_its_own_thing() {
    // The fox calls two young, and a body on the mark keeps one of them away.
    let mut f = elder(Body::Fox, Hex(5, 3));
    let marks = reared(&mut f);
    assert_eq!(f.forecast().after.units.len(), f.units.len() + 2);
    f.at = marks[0];
    assert_eq!(f.forecast().after.units.len(), f.units.len() + 1);
    // Shell and toad change the ground, and never lock you in.
    for (body, tile) in [(Body::Shell, Tile::Rock), (Body::Toad, Tile::Water)] {
        let mut f = elder(body, Hex(5, 3));
        reared(&mut f);
        f.at = Hex(0, 0);
        let after = f.forecast().after;
        let new = Hex::all().filter(|h| after.board.tile(*h) == tile).count();
        assert!(new >= 3, "{body:?} {new}");
        let map = after.board.flood(after.at, false, |_| false, |_| false);
        assert!(Hex::all().all(|h| !after.board.tile(h).stands() || map.steps(h).is_some()));
    }
    // The moth puts whoever it sees to sleep; a rock in between hides you.
    let mut f = elder(Body::Moth, Hex(5, 3));
    reared(&mut f);
    f.at = f.units[0].at.step(LEFT).step(LEFT);
    assert!(f.forecast().events.contains(&Event::Drain(2)));
    let between = f.units[0].at.step(LEFT);
    f.board.tiles[between.idx()] = Tile::Rock;
    assert!(!f.forecast().events.contains(&Event::Drain(2)));
    // The boar goes all six ways and throws you two hexes.
    let mut f = elder(Body::Boar, Hex(5, 3));
    reared(&mut f);
    let (u, was) = (f.units[0].at, f.hero.hp);
    f.at = u.step(LEFT).step(LEFT);
    let night = f.forecast();
    assert!(night.after.hero.hp < was && night.events.iter().any(|e| matches!(e, Event::Shove(Who::Hero, ..))));
    // The newt leaves a ring that doesn't go out.
    let mut f = elder(Body::Newt, Hex(4, 3));
    let ring = reared(&mut f);
    f.at = Hex(0, 0);
    let after = f.forecast().after;
    let far = |h: &&Hex| h.dist(f.units[0].at) == 2;
    assert!(ring.iter().filter(far).all(|h| after.burning(*h)) && !ring.iter().filter(|h| !far(h)).any(|h| after.burning(*h)));
    // Right beside these three is no hiding place, and nothing comes up there.
    for body in [Body::Shell, Body::Toad, Body::Newt] {
        let mut f = elder(body, Hex(5, 3));
        reared(&mut f);
        f.at = f.units[0].at.step(LEFT);
        let night = f.forecast();
        assert!(night.loss > 0 && night.after.board.tile(f.at) == Tile::Ground && !night.after.burning(f.at), "{body:?}");
    }
    // Near the Hart you are safe, and nowhere else.
    let mut f = elder(Body::Hart, Hex(4, 3));
    reared(&mut f);
    let hart = f.units[0].at;
    f.at = hart.step(LEFT);
    assert!(!f.marks(&f.units[0]).contains(&f.at));
    f.at = Hex(0, 0);
    assert!(f.forecast().loss > 0);
}
