//! Every tile, trait, skill, tool, boon and relic does what its text says.
use nights_rules::*;

const AT: Hex = Hex(3, 2);
/// East of you, and one more.
const BY: Hex = Hex(4, 2);
const FAR: Hex = Hex(5, 2);
const LAST: u32 = 99;

/// An empty meadow with you in the middle. Somebody big and crowned sleeps in the corner, so that it isn't over.
fn field(class: Class) -> Fight {
    let run = Run::new(class, 1);
    let mut f = run.fight().unwrap().clone();
    f.board.tiles.fill(Tile::Ground);
    f.board.goal = Goal::Alpha;
    (f.at, f.night) = (AT, 99);
    f.units.clear();
    f.coming.clear();
    add(&mut f, LAST, Body::Boar, Hex(7, 4), 60);
    f.units[0].crowned = true;
    f.units[0].dazed = true;
    f
}
fn add(f: &mut Fight, id: u32, body: Body, at: Hex, hp: i32) {
    f.units.push(Unit { hp, max_hp: hp, ..Unit::new(Hunter::new(id, body, None), at, false) });
}
/// One toad of 20 HP: only venom does not hurt it, and nothing hurts it double.
fn toad(class: Class, at: Hex) -> Fight {
    let mut f = field(class);
    add(&mut f, 1, Body::Toad, at, 20);
    f
}
fn hp(f: &Fight) -> i32 {
    f.unit(1).map_or(0, |u| u.hp)
}
fn with(class: Class, at: Hex, s: Skill) -> Fight {
    let mut f = toad(class, at);
    f.hero.learned = vec![s];
    f
}
/// A plain bite of `body` at your side, already marked.
fn bitten(body: Body, coat: Option<Gift>) -> Fight {
    let mut f = field(Class::Boran);
    f.hero.worn[Slot::Coat as usize] = coat.map(|gift| Item { slot: Slot::Coat, gift });
    add(&mut f, 1, body, BY, 20);
    f.units[1].blow = Some(Blow { skill: None, dir: 3, far: 1, aim: None });
    f
}
fn worn(slot: Slot, gift: Gift) -> [Option<Item>; 3] {
    let mut w = [None; 3];
    w[slot as usize] = Some(Item { slot, gift });
    w
}

#[test]
fn tiles() {
    let push = |t: Tile, body: Body| {
        let mut f = field(Class::Lal);
        add(&mut f, 1, body, FAR, 20);
        f.board.tiles[Hex(6, 2).idx()] = t;
        f.act(Act::Use(0, FAR)).unwrap();
        f
    };
    // A shot takes 2 and pushes 1.
    let f = push(Tile::Ground, Body::Toad);
    assert_eq!((hp(&f), f.unit(1).unwrap().at), (18, Hex(6, 2)));
    let f = push(Tile::Water, Body::Toad);
    assert_eq!((hp(&f), f.unit(1).unwrap().dazed), (18 - WATER, true));
    assert_eq!(hp(&push(Tile::Thorn, Body::Toad)), 18 - THORN);
    assert_eq!((hp(&push(Tile::Rock, Body::Toad)), push(Tile::Rock, Body::Toad).unit(1).unwrap().at), (18 - SLAM, FAR));
    assert_eq!(push(Tile::Ice, Body::Toad).unit(1).unwrap().at, Hex(7, 2));
    assert!(push(Tile::Pit, Body::Toad).unit(1).is_none());
    // Whoever flies falls as well when it is pushed, and a crowned one of the big hunts hangs on to the edge.
    assert!(push(Tile::Pit, Body::Moth).unit(1).is_none());
    let mut f = toad(Class::Lal, FAR);
    f.board.goal = Goal::Elder;
    (f.units[1].crowned, f.units[1].reared) = (true, 2);
    f.board.tiles[Hex(6, 2).idx()] = Tile::Pit;
    f.act(Act::Use(0, FAR)).unwrap();
    assert_eq!((hp(&f), f.unit(1).unwrap().at), (18 - FALL, FAR));
    // Somebody in the way takes it, too.
    let mut f = toad(Class::Lal, FAR);
    add(&mut f, 2, Body::Toad, Hex(6, 2), 20);
    f.act(Act::Use(0, FAR)).unwrap();
    assert_eq!((hp(&f), f.unit(2).unwrap().hp), (18 - SLAM, 20 - SLAM));
    // You go around thorns and fire if you can, and pay if you can't.
    let mut f = field(Class::Boran);
    let max = f.hero.hp;
    f.board.tiles[BY.idx()] = Tile::Thorn;
    f.act(Act::Walk(BY)).unwrap();
    assert_eq!(f.hero.hp, max - THORN);
    let mut f = toad(Class::Boran, FAR);
    f.flames = vec![(FAR, 1), (AT, 1)];
    f.act(Act::End).unwrap();
    assert_eq!((hp(&f), f.hero.hp, f.flames.len()), (20 - FLAME, max - FLAME, 0));
}

#[test]
fn nobody_left() {
    // With nobody left in the way, what you came for is yours.
    for goal in [Goal::Alpha, Goal::Lanterns, Goal::Cage, Goal::Stones] {
        let mut f = field(Class::Lal);
        f.units[0] = Unit { hp: 1, crowned: true, ..Unit::new(Hunter::new(1, Body::Newt, None), FAR, false) };
        f.board.goal = goal;
        f.board.sites = vec![Hex(0, 0), Hex(7, 0)];
        (f.lit, f.cub) = (vec![false; 2], Some(Hunter::new(5, Body::Fox, None)));
        f.act(Act::Use(0, FAR)).unwrap();
        assert_eq!((f.over, f.lit.iter().all(|l| *l)), (Some(Outcome::Goal), matches!(goal, Goal::Stones | Goal::Lanterns)));
        assert_eq!(f.units.len(), (goal == Goal::Cage) as usize);
    }
}

#[test]
fn the_wheel() {
    // What killed its mother can't hurt it, and every trait but venom has one way that hurts double.
    let mut way = Way::Shot;
    for _ in 0..5 {
        let h = Hunter::new(1, BODIES.into_iter().find(|b| b.gift() == way.gift()).unwrap(), None);
        assert_eq!(h.takes(way), 0);
        way = way.gift().weak().unwrap();
        assert_eq!(h.takes(way), 2);
    }
    assert_eq!(way, Way::Shot, "one wheel through all five");
    assert!(Gift::Venom.weak().is_none());
    for w in WAYS {
        assert!(GIFTS.into_iter().filter(|g| g.weak() == Some(w)).all(|g| g.flaw().contains(match w { Way::Kin => "other beasts", w => w.name() })), "{w:?}");
    }
    // A child is born with the answer to the death of the one whose place it takes.
    let dead = Hunter::new(1, Body::Toad, None);
    let alive: Vec<Hunter> = [Body::Boar, Body::Toad, Body::Newt].into_iter().zip(2..).map(|(b, id)| Hunter::new(id, b, None)).collect();
    let dusk = night(alive, vec![(dead, Way::Shot)], false, 4, &mut 10, &mut Dice(1));
    assert_eq!(dusk.born[0].cub.gift, Some(Gift::Swift));
    assert!(dusk.born[0].mother.is_some() && dusk.grown.iter().all(|g| g.1.age == g.0.age + 1));
}

/// The heart of it: what you did to it last is what its child knows, and its mother's answer comes on top.
#[test]
fn the_wood_learns_your_hand() {
    // Your arrow throws it against a rock, and the rock finishes it: it was still your arrow.
    let mut f = field(Class::Lal);
    add(&mut f, 1, Body::Toad, FAR, 3);
    f.board.tiles[Hex(6, 2).idx()] = Tile::Rock;
    f.act(Act::Use(0, FAR)).unwrap();
    assert_eq!(f.dead[0].1, Way::Shot);
    // The same with a bite of its own kind a turn later. But whoever you never touched learns from its kin.
    for (shot, way) in [(true, Way::Shot), (false, Way::Kin)] {
        let mut f = field(Class::Lal);
        add(&mut f, 1, Body::Toad, FAR, if shot { 4 } else { 2 });
        add(&mut f, 2, Body::Boar, Hex(7, 2), 20);
        if shot { f.act(Act::Use(0, FAR)).unwrap(); }
        f.units[2].blow = Some(Blow { skill: None, dir: 3, far: 1, aim: None });
        f.act(Act::End).unwrap();
        assert_eq!(f.dead[0].1, way);
    }
    // What can't hurt it can't move it.
    let mut f = field(Class::Lal);
    add(&mut f, 1, Body::Fox, FAR, 20);
    f.act(Act::Use(0, FAR)).unwrap();
    assert_eq!((hp(&f), f.unit(1).unwrap().at), (20, FAR));
    // A mother hands on what she had learned.
    let wood = vec![Hunter { age: 2, ..Hunter::new(2, Body::Boar, Some(Gift::Wings)) }, Hunter::new(3, Body::Newt, None)];
    let dusk = night(wood, vec![(Hunter::new(1, Body::Toad, None), Way::Shot)], false, 3, &mut 10, &mut Dice(1));
    assert_eq!((dusk.born[0].cub.gift, dusk.born[0].cub.second), (Some(Gift::Swift), Some(Gift::Wings)));
}

/// Every great one shows what only it can do before it can fall.
#[test]
fn elders_rear_first() {
    let mut f = field(Class::Lal);
    f.board.goal = Goal::Elder;
    f.units.clear();
    add(&mut f, 1, Body::Toad, FAR, 9);
    (f.units[0].crowned, f.units[0].dazed, f.ap) = (true, true, 20);
    let shoot = |f: &mut Fight| { let at = f.unit(1).unwrap().at; f.act(Act::Use(0, at)).unwrap() };
    let mut all = vec![];
    for _ in 0..4 { if f.targets(0).is_empty() { break } all.extend(shoot(&mut f)); }
    assert_eq!((hp(&f), f.unit(1).unwrap().reared), (4, 1));
    assert_eq!(all.iter().filter(|e| matches!(e, Event::Rear(..))).count(), 1);
    f.act(Act::End).unwrap();
    assert_eq!(f.unit(1).unwrap().reared, 2);
}

/// The Hart does its deed every other turn, and right beside it you are safe.
#[test]
fn the_hart_comes_again() {
    let mut f = field(Class::Boran);
    f.board.goal = Goal::Hart;
    f.units.clear();
    f.units.push(Unit { crowned: true, max_hp: 80, ..Unit::new(Hunter::new(1, Body::Hart, Some(Gift::Swift)), BY, false) });
    f.units[0].hp = 40;
    let mut deeds = vec![];
    for turn in 0..6 {
        let h = f.unit(1).unwrap().at;
        f.at = h.near().find(|&n| !f.taken(n)).unwrap();
        f.hero.hp = f.hero.max_hp;
        let (safe, was) = (f.unit(1).unwrap().rages(), f.hero.hp);
        let ev = f.act(Act::End).unwrap();
        if ev.iter().any(|e| matches!(e, Event::Great(..))) { deeds.push(turn); assert!(safe && f.hero.hp == was) }
    }
    assert!(deeds.len() > 1 && deeds.windows(2).all(|w| w[1] - w[0] == 2), "{deeds:?}");
}

#[test]
fn traits_on_a_beast() {
    let bite = |b: Body| { let mut f = bitten(b, None); let was = f.hero.hp; f.act(Act::End).unwrap(); (was - f.hero.hp, f) };
    // Swift: two steps aside and it still gets you.
    let mut f = field(Class::Boran);
    add(&mut f, 1, Body::Fox, BY, 20);
    f.units[1].blow = Some(Blow { skill: None, dir: 3, far: 1, aim: Some(Who::Hero) });
    let was = f.hero.hp;
    f.act(Act::Walk(Hex(1, 2))).unwrap();
    f.act(Act::End).unwrap();
    assert_eq!(f.hero.hp, was - 2);
    // Any other blow stays where it was marked.
    let mut f = bitten(Body::Newt, None);
    f.act(Act::Walk(Hex(3, 3))).unwrap();
    f.act(Act::End).unwrap();
    assert_eq!(f.hero.hp, was);
    // Shell: nothing moves it.
    let mut f = field(Class::Boran);
    add(&mut f, 1, Body::Shell, BY, 20);
    f.act(Act::Use(0, BY)).unwrap();
    assert_eq!((hp(&f), f.unit(1).unwrap().at), (17, BY));
    // Tusks throw you, venom poisons, embers burn the ground.
    assert_eq!(bite(Body::Boar).1.at, Hex(2, 2));
    let (n, f) = bite(Body::Toad);
    assert_eq!((n, f.poison), (3, SICK));
    assert!(bite(Body::Newt).1.burning(AT));
    // A venomous one bursts.
    let mut f = bitten(Body::Toad, None);
    f.units[1].hp = 1;
    f.act(Act::Use(0, BY)).unwrap();
    assert_eq!(f.hero.hp, was - BURST);
    // Wings cross water.
    let mut f = field(Class::Lal);
    (0..ROWS).for_each(|y| f.board.tiles[Hex(5, y).idx()] = Tile::Water);
    f.units.push(Unit::new(Hunter { age: 1, ..Hunter::new(1, Body::Newt, Some(Gift::Wings)) }, Hex(7, 0), false));
    assert!((0..4).any(|_| { f.act(Act::End).unwrap(); f.unit(1).is_some_and(|u| u.at.0 < 5) }));
}

#[test]
fn skills() {
    let at = |f: &Fight| f.unit(1).map(|u| u.at);
    // Shoot: not at whoever is beside you.
    assert!(toad(Class::Lal, BY).act(Act::Use(0, BY)).is_err());
    // Tumble: over somebody, and the knife hits him. Over nobody it hits nobody.
    let mut f = toad(Class::Lal, BY);
    f.act(Act::Use(1, FAR)).unwrap();
    assert_eq!((hp(&f), f.at), (18, FAR));
    let mut f = toad(Class::Lal, BY);
    f.act(Act::Use(1, Hex(1, 2))).unwrap();
    assert_eq!((hp(&f), f.at), (20, Hex(1, 2)));
    // Hammer: until something stops it.
    let mut f = toad(Class::Boran, BY);
    f.act(Act::Use(0, BY)).unwrap();
    assert_eq!((hp(&f), at(&f), f.ap), (20 - 3 - SLAM, Some(Hex(7, 2)), 2));
    // Heave: over your shoulder.
    let mut f = toad(Class::Boran, BY);
    let mut full = f.clone();
    f.act(Act::Use(1, BY)).unwrap();
    assert_eq!((hp(&f), at(&f)), (20 - SLAM, Some(Hex(2, 2))));
    // With somebody behind you it lands beside that.
    add(&mut full, 2, Body::Toad, Hex(2, 2), 20);
    full.act(Act::Use(1, BY)).unwrap();
    assert_eq!((at(&full).unwrap().dist(AT), at(&full).unwrap().dist(BY)), (1, 2));
    // Moonfire: the ones beside it, too.
    let mut f = toad(Class::Saye, FAR);
    add(&mut f, 2, Body::Toad, Hex(5, 1), 20);
    f.act(Act::Use(0, FAR)).unwrap();
    assert_eq!((hp(&f), at(&f), f.unit(2).unwrap().hp), (18, Some(Hex(6, 2)), 19));
    assert_ne!(f.unit(2).unwrap().at, Hex(5, 1));
    // Switch.
    let mut f = toad(Class::Saye, FAR);
    f.act(Act::Use(1, FAR)).unwrap();
    assert_eq!((hp(&f), at(&f), f.at), (20 - SLAM, Some(AT), FAR));
    // Pounce: over it, and strike.
    let mut f = with(Class::Lal, BY, Skill::Pounce);
    f.act(Act::Use(2, BY)).unwrap();
    assert_eq!((hp(&f), f.at), (17, FAR));
    // Quake: everyone within 2.
    let mut f = with(Class::Lal, BY, Skill::Quake);
    add(&mut f, 2, Body::Toad, Hex(1, 2), 20);
    f.act(Act::Use(2, AT)).unwrap();
    assert_eq!((hp(&f), at(&f), f.unit(2).unwrap().hp), (18, Some(FAR), 18));
    // Dust: stunned, and its blow is gone.
    let mut f = bitten(Body::Toad, None);
    f.hero.learned = vec![Skill::Dust];
    f.act(Act::Use(2, BY)).unwrap();
    assert!(f.forecast().loss == 0 && f.unit(1).unwrap().dazed);
    // Charge: up to it, and 2 hexes on.
    let mut f = with(Class::Lal, FAR, Skill::Charge);
    f.act(Act::Use(2, FAR)).unwrap();
    assert_eq!((hp(&f), at(&f), f.at), (17, Some(Hex(7, 2)), BY));
    // Tongue: to your side, without its blow.
    let mut f = with(Class::Lal, Hex(6, 2), Skill::Tongue);
    f.act(Act::Use(2, Hex(6, 2))).unwrap();
    assert_eq!((hp(&f), at(&f).unwrap().dist(AT), f.unit(1).unwrap().dazed), (17, 1, true));
    // Blaze: three hexes, two turns.
    let mut f = with(Class::Lal, FAR, Skill::Blaze);
    f.act(Act::Use(2, FAR)).unwrap();
    assert_eq!((hp(&f), f.flames.len(), f.flames[0].1), (18, 3, 2));
    // Every skill says how long it rests.
    for (c, s) in [(Class::Lal, 1), (Class::Boran, 1), (Class::Saye, 1)] {
        let mut f = toad(c, BY);
        let h = f.targets(s)[0];
        f.act(Act::Use(s, h)).unwrap();
        assert_eq!(f.rest[s], f.skills()[s].skill.rest());
    }
}

#[test]
fn traits_on_a_skill() {
    let hit = |g: Gift| { let mut f = toad(Class::Boran, BY); f.hero.worn = worn(Slot::Hand, g); f.act(Act::Use(0, BY)).unwrap(); f };
    assert_eq!(hit(Gift::Swift).ap, 3);
    assert_eq!(hit(Gift::Shell).block, 2);
    assert_eq!(hp(&hit(Gift::Tusks)), 20 - 4 - SLAM);
    assert!(hit(Gift::Ember).burning(Hex(7, 2)));
    let mut f = field(Class::Boran);
    add(&mut f, 1, Body::Newt, BY, 20);
    f.hero.worn = worn(Slot::Hand, Gift::Venom);
    f.act(Act::Use(0, BY)).unwrap();
    assert_eq!(f.unit(1).unwrap().poison, SICK);
    let mut f = toad(Class::Boran, FAR);
    f.hero.worn = worn(Slot::Hand, Gift::Wings);
    assert!(f.act(Act::Use(0, FAR)).is_ok());
    // On your other skills it is the charm, and on your attack also whoever walks with you.
    let mut f = toad(Class::Boran, BY);
    f.hero.worn = worn(Slot::Charm, Gift::Shell);
    assert!(!f.skills()[0].has(Gift::Shell) && f.skills()[1].has(Gift::Shell));
    f.units.push(Unit::new(Hunter::new(7, Body::Newt, None), Hex(0, 0), true));
    assert!(f.skills()[0].has(Gift::Ember));
}

#[test]
fn coats() {
    let end = |b: Body, g: Gift| { let mut f = bitten(b, Some(g)); let was = f.hero.hp; f.act(Act::End).unwrap(); (was - f.hero.hp, f) };
    let mut f = bitten(Body::Toad, Some(Gift::Swift));
    f.act(Act::End).unwrap();
    f.act(Act::Walk(f.reach().iter().find(|k| k.0.dist(f.at) == 2).unwrap().0)).unwrap();
    assert_eq!(f.ap, 3);
    // A boar bites for 3 and throws: the shell takes 2 of it, and you stay.
    let (n, f) = end(Body::Boar, Gift::Shell);
    assert_eq!((n, f.at), (1, AT));
    let mut f = field(Class::Boran);
    f.hero.worn = worn(Slot::Coat, Gift::Wings);
    f.board.tiles[BY.idx()] = Tile::Water;
    f.act(Act::Walk(FAR)).unwrap();
    assert_eq!(f.ap, 1);
    assert_eq!(hp(&end(Body::Toad, Gift::Tusks).1), 20 - SPINES);
    assert_eq!(end(Body::Newt, Gift::Venom).1.unit(1).unwrap().poison, SICK);
    let mut f = field(Class::Boran);
    f.hero.worn = worn(Slot::Coat, Gift::Ember);
    let was = f.hero.hp;
    f.flames = vec![(BY, 2)];
    f.act(Act::Walk(BY)).unwrap();
    assert!(f.burning(AT) && f.hero.hp == was);
}

#[test]
fn tools() {
    let mut f = toad(Class::Boran, BY);
    f.hero.tools = vec![Tool::Cake; 2];
    f.hero.hp -= 5;
    let hp0 = f.hero.hp;
    f.act(Act::Tool(0, AT)).unwrap();
    assert_eq!((f.hero.hp, f.ap), (hp0 + 5, 3));
    // Nobody eats one for nothing.
    assert!(f.act(Act::Tool(0, AT)).is_err() && f.hero.tools.len() == 1);
    f.hero.tools = vec![Tool::Firepot, Tool::Snare];
    f.act(Act::Tool(0, FAR)).unwrap();
    assert_eq!((f.flames.len(), hp(&f)), (7, 20 - FLAME));
    assert!(f.act(Act::Tool(0, BY)).is_err());
    f.units[1].hp = SNARE;
    f.act(Act::Tool(0, BY)).unwrap();
    assert_eq!((f.tamed.len(), f.unit(1).is_none(), f.dead.len()), (1, true, 0));
}

#[test]
fn boons() {
    let have = |b: Boon, class: Class, at: Hex| { let mut f = toad(class, at); f.hero.boons = vec![b]; f };
    let mut f = have(Boon::Stride, Class::Boran, BY);
    f.act(Act::Use(0, BY)).unwrap();
    f.act(Act::Walk(FAR)).unwrap();
    assert_eq!(f.ap, 2);
    let mut f = have(Boon::SecondWind, Class::Lal, FAR);
    f.rest[1] = 3;
    f.units[1].hp = 1;
    f.act(Act::Use(0, FAR)).unwrap();
    assert_eq!(f.rest[1], 0);
    let mut f = bitten(Body::Toad, None);
    f.hero.boons = vec![Boon::Bulwark];
    assert_eq!(f.forecast().loss, 3);
    f.act(Act::Walk(Hex(3, 3))).unwrap();
    assert_eq!(f.block, 2);
    f.act(Act::Walk(AT)).unwrap();
    assert_eq!((f.forecast().loss, f.forecast().after.block), (0, 0));
    let mut f = have(Boon::Landslide, Class::Boran, BY);
    f.act(Act::Use(1, BY)).unwrap();
    assert_eq!(hp(&f), 20 - SLAM - 2);
    let mut f = have(Boon::Daze, Class::Boran, BY);
    f.act(Act::Use(1, BY)).unwrap();
    assert!(f.unit(1).unwrap().dazed);
    // Nobody holds an Elder still.
    let mut f = have(Boon::Daze, Class::Boran, BY);
    (f.board.goal, f.units[1].crowned) = (Goal::Elder, true);
    f.act(Act::Use(1, BY)).unwrap();
    assert!(!f.unit(1).unwrap().dazed);
    let mut f = have(Boon::Sleepwalk, Class::Boran, BY);
    f.units[1].dazed = true;
    f.act(Act::Use(1, BY)).unwrap();
    assert_eq!(hp(&f), 20 - 2 * SLAM);
    let mut f = have(Boon::Domino, Class::Boran, BY);
    add(&mut f, 2, Body::Toad, FAR, 20);
    f.act(Act::Use(0, BY)).unwrap();
    assert_eq!(f.unit(2).unwrap().at, Hex(7, 2));
    let mut f = have(Boon::Domino, Class::Saye, FAR);
    f.act(Act::Use(0, FAR)).unwrap();
    assert_eq!(f.unit(1).unwrap().at, Hex(7, 2));
    let mut f = have(Boon::Goad, Class::Boran, FAR);
    add(&mut f, 2, Body::Newt, Hex(6, 2), 20);
    f.units[2].blow = Some(Blow { skill: None, dir: 3, far: 1, aim: None });
    assert_eq!(hp(&f.forecast().after), 20 - 2 * 3);
    let mut f = field(Class::Lal);
    f.hero.boons = vec![Boon::Rot];
    add(&mut f, 1, Body::Newt, FAR, 20);
    f.act(Act::Use(0, FAR)).unwrap();
    assert_eq!(f.unit(1).unwrap().poison, SICK);
    let mut f = field(Class::Lal);
    f.hero.boons = vec![Boon::Plague, Boon::Pyre];
    add(&mut f, 1, Body::Newt, FAR, 1);
    add(&mut f, 2, Body::Newt, Hex(6, 2), 20);
    f.act(Act::Use(0, FAR)).unwrap();
    assert!(f.unit(2).unwrap().poison == SICK && f.burning(FAR) && f.burning(Hex(6, 2)));
    let mut f = have(Boon::Pyre, Class::Lal, FAR);
    (f.units[1].hunter.body, f.units[1].hp) = (Body::Boar, 1);
    add(&mut f, 2, Body::Toad, Hex(6, 2), 20);
    f.act(Act::Use(0, FAR)).unwrap();
    assert_eq!(f.unit(2).unwrap().hp, 20 - FLAME);
    let mut f = have(Boon::Wildfire, Class::Lal, FAR);
    f.flames = vec![(BY, 2)];
    assert_eq!(hp(&f.forecast().after), 20 - FLAME);
}

#[test]
fn relics() {
    let have = |r: Relic, class: Class| { let mut h = Hero::new(class); h.wear(r); h };
    let mut f = bitten(Body::Toad, None);
    f.hero.relics = vec![Relic::Acorn];
    assert_eq!(f.forecast().loss, 1);
    let mut run = Run::new(Class::Boran, 1);
    run.hero.hp = 5;
    assert!(run.rest() > 0);
    run.hero.relics = vec![Relic::Acorn];
    assert_eq!(run.rest(), 0);
    let mut f = bitten(Body::Toad, None);
    f.hero = have(Relic::Thread, Class::Boran);
    assert_eq!(f.hero.max_hp, Class::Boran.hp() - 2);
    f.hero.hp = 1;
    f.act(Act::End).unwrap();
    assert_eq!((f.over, f.hero.hp), (None, f.hero.max_hp));
    let mut f = toad(Class::Lal, FAR);
    f.hero = have(Relic::Mirror, Class::Lal);
    f.act(Act::Use(0, FAR)).unwrap();
    assert_eq!((hp(&f), f.hero.max_hp), (16, Class::Lal.hp() / 2));
    run.hero.relics = vec![Relic::Horn];
    assert_eq!(run.leads(), 2);
    // Sending them is free.
    let mut f = toad(Class::Boran, FAR);
    f.units.push(Unit::new(Hunter::new(7, Body::Newt, None), Hex(0, 0), true));
    let to = f.sends(7)[0];
    f.act(Act::Send(7, to)).unwrap();
    f.hero.relics = vec![Relic::Horn];
    assert_eq!((f.ap, f.call()), (2, 0));
    assert_eq!(have(Relic::Dial, Class::Lal).ap, 4);
}
