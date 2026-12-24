//! Everything a bot does outside a fight: spoils, the map, the village. Shared by the tests and the meters.
#![allow(dead_code)]
use nights_rules::*;

/// Wears whatever is worth more than what is worn, or completes a pair.
fn dress(run: &mut Run) {
    for slot in SLOTS {
        let rate = |i: &Item, run: &Run| {
            let twin = run.hero.worn.iter().enumerate().any(|(s, w)| s != slot as usize && w.as_ref().is_some_and(|w| w.blood == i.blood));
            i.worth() + 12 * twin as i32
        };
        let best = run.packed().iter().enumerate().filter(|i| i.1.slot == slot).max_by_key(|i| rate(i.1, run)).map(|(i, x)| (i, rate(x, run)));
        if let Some((i, n)) = best && run.hero.worn[slot as usize].as_ref().is_none_or(|w| rate(w, run) < n) {
            run.wear(i);
        }
    }
}
/// Uses pockets the way somebody in trouble would. Goes before every turn of yours.
pub fn pockets(run: &mut Run) {
    let Some(f) = run.fight() else { return };
    if f.over.is_some() || f.alone() || !f.kneeling.is_empty() { return; }
    let loss = f.forecast().loss;
    let at = |t: Tool| f.hero.tools.iter().position(|o| *o == t);
    let act = match () {
        _ if f.hero.hp * 2 < f.hero.max_hp && at(Tool::Cake).is_some() => Some(Act::Tool(at(Tool::Cake).unwrap(), f.at)),
        _ if loss > 5 && at(Tool::Salt).is_some() => Some(Act::Tool(at(Tool::Salt).unwrap(), f.at)),
        _ if f.turn == f.night && at(Tool::Oil).is_some() => Some(Act::Tool(at(Tool::Oil).unwrap(), f.at)),
        _ => [Tool::Smoke, Tool::Firepot].into_iter().filter_map(at).flat_map(|i| f.throws(i).into_iter().map(move |h| (i, h))).filter_map(|(i, h)| {
            let mut n = f.clone();
            n.act(Act::Tool(i, h)).ok()?;
            Some((n.forecast().loss, Act::Tool(i, h)))
        }).min_by_key(|k| k.0).filter(|k| k.0 + 4 < loss).map(|k| k.1),
    };
    if let Some(a) = act { run.act(a).unwrap(); }
}
/// Picks up what is left once nobody stands. True when it did something.
pub fn gather(run: &mut Run) -> bool {
    let Some(f) = run.fight() else { return false };
    if !f.alone() || f.over.is_some() || !f.kneeling.is_empty() { return false; }
    match f.chests.iter().copied().find(|&h| f.reach().iter().any(|r| r.0 == h)) {
        Some(h) => run.act(Act::Walk(h)).is_ok(),
        None => false,
    }
}
/// One step outside a fight. False when the stage needs somebody who can choose: a fight, a boon, a relic, the night or the end.
pub fn step(run: &mut Run) -> bool {
    match run.stage.clone() {
        Stage::Spoils(_) | Stage::Page(_) => {
            dress(run);
            run.proceed();
        }
        Stage::Map(roads) => {
            let t = run.trip.as_ref().unwrap();
            let low = run.hero.hp * 100 < run.hero.max_hp * 40;
            if low && t.at.is_some() { run.go_home(); return true; }
            let ahead = t.ahead();
            let good = |i: &usize| {
                let s = &t.stops[*i];
                let echo = roads.iter().find(|r| r.stop == *i).and_then(|r| r.echo.as_ref()).map_or(0, |e| if e.twist.kind() { 2 } else { -1 });
                echo + match s.kind { Kind::Fire => if run.hero.hp * 3 < run.hero.max_hp * 2 { 5 } else { 0 }, Kind::Lair => 1, Kind::Valley => 2, _ => 3 } + ((run.seed as usize + *i) % 3) as i32
            };
            let i = ahead.into_iter().max_by_key(good).unwrap();
            run.go(i);
        }
        Stage::Meet(m) => {
            let i = (0..m.ways.len()).find(|&i| run.can_pay(&m.ways[i].0) && !matches!(m.ways[i].0, Cost::Hp(n) if run.hero.hp < 3 * n));
            run.choose_meet(i);
        }
        Stage::Tinker(w) => {
            if let Some(i) = w.iter().position(|w| matches!(w.good, Good::Tool(_)) && w.price < run.purse()).filter(|_| run.hero.tools.len() < POCKETS) { run.buy(i); }
            run.proceed();
        }
        Stage::Fire => run.choose_fire(if run.hero.hp * 4 < run.hero.max_hp * 3 { 0 } else if run.beast.is_some() { 1 } else { 2 }),
        Stage::Tale(t) => run.choose_tale((!t.open(run, run.seed as usize % 2) as usize + run.seed as usize) % 2),
        Stage::Home => home(run),
        _ => return false,
    }
    true
}
/// The first evenings, and whatever people have to tell. `seed` decides what you answer.
fn folk(run: &mut Run) {
    let seed = run.seed as usize;
    if run.folk.wish == 1 { run.unpack_chest(seed % 3); }
    if run.folk.wish == 2 && !run.folk.dig {
        run.send_cub();
        run.sleep();
    }
    if run.folk.wish == 3 { run.build(House::Forge); }
    if run.folk.wish == 4 { run.take_leftover(); }
    if let Some(f) = (0..4).map(|i| FOLK[(seed + i) % 4]).find(|&f| run.scene(f).is_some()) {
        run.answer(f, (seed / 4 + run.folk.past.heard[f as usize] as usize) % 5 / 3);
    }
}
fn home(run: &mut Run) {
    folk(run);
    dress(run);
    for i in (0..run.home.orders.len()).rev() { run.deliver(i); }
    // Nothing to do but sell what nobody wears, all but parts for the forge.
    while run.home.stash.len() > 1 { run.sell(0); }
    for h in [House::Den, House::Forge, House::Market, House::Tower] {
        if run.home.level(h) < 1 + run.elders as usize { run.build(h); }
    }
    for g in GIFTS {
        if run.forge(g) {
            let best = (0..3).max_by_key(|&i| { let f = &run.home.forged[i]; f.worth() - run.hero.worn[f.slot as usize].as_ref().map_or(0, |w| w.worth()) }).unwrap();
            run.choose_forged(best);
        }
    }
    if run.treat() && let Some(i) = (0..run.home.wares.len()).max_by_key(|&i| run.home.wares[i].price) { run.buy(i); }
    // The best piece you can pay for that beats what you wear.
    let up = |run: &Run, w: &Ware| match &w.good { Good::Item(i) => i.worth() - run.hero.worn[i.slot as usize].as_ref().map_or(0, |o| o.worth()), _ => 0 };
    if let Some(i) = (0..run.home.wares.len()).filter(|&i| run.home.wares[i].price <= run.home.amber && up(run, &run.home.wares[i]) > 8).max_by_key(|&i| up(run, &run.home.wares[i])) { run.buy(i); }
    while run.hero.tools.len() < POCKETS && let Some(i) = run.home.wares.iter().position(|w| matches!(w.good, Good::Tool(_)) && w.price <= run.home.amber) { run.buy(i); }
    while run.hero.tools.len() < POCKETS && let Some(t) = run.home.tools.pop() { run.hero.tools.push(t); }
    dress(run);
    // The best one walks along, the others go to work.
    let rate = |h: &Hunter| h.attack() * 3 + h.max_hp() + 8 * h.gift.is_some() as i32 + 8 * h.second.is_some() as i32;
    let best = run.home.den.iter().filter(|k| k.tired <= run.night).max_by_key(|k| rate(&k.h)).map(|k| (k.h.id, rate(&k.h)));
    if let Some((id, n)) = best && run.beast.as_ref().is_none_or(|b| rate(&b.0) < n) { run.walk_with(Some(id)); }
    // Somebody without a heart for you gets one, or whoever will stand beside you.
    let lonely = run.home.den.iter().map(|k| k.h.id).find(|&id| run.strays(id)).or(run.beast.as_ref().map(|b| b.0.id));
    if let Some(id) = lonely { run.pet(id); }
    while let Some((id, e)) = run.home.den.iter().filter(|k| k.tired <= run.night && !run.strays(k.h.id)).flat_map(|k| (0..run.home.errands.len()).map(move |e| (k.h.id, e))).max_by_key(|&(id, e)| {
        run.chance(&run.home.den.iter().find(|k| k.h.id == id).unwrap().h, &run.home.errands[e])
    }) { run.dispatch(id, e); }
    let i = run.seed as usize % run.home.trips.len();
    run.depart(i);
}
