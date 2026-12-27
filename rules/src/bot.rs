//! Hands that play by themselves, so that thousands of expeditions can be counted. They see what a player sees: what an order does, and the signs as they would be after it. Never the dice.
use crate::*;

#[derive(Clone, Copy, Debug)]
pub struct Bot {
    /// So many orders in a hundred are not the best it sees.
    pub slips: i32,
    pub picks: Picks,
    pub style: Style,
    /// Thinks the orders of all three through before it gives the first. Otherwise it takes the best click there is now.
    pub plans: bool,
    /// Knows this one and does it whenever the round ends no more than so much worse than by its best clicks.
    pub hunts: Option<(Ruse, f32)>,
    /// Plays plainly: it knows none of the twelve but the one it hunts. It gives no order that is one of them, and doesn't see what beasts will do to each other or to themselves.
    pub plain: bool,
    /// So many ways to stand at the start it looks at. None: it takes the places as they are dealt.
    pub places: usize,
}
/// What it fights with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Mixed,
    /// Only the first skill of everybody.
    First,
}
/// How it chooses among parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picks {
    Good,
    Random,
    /// Takes nothing at all.
    None,
}
pub const CAREFUL: Bot = Bot { slips: 0, picks: Picks::Good, style: Style::Mixed, plans: false, hunts: None, plain: false, places: 6 };
pub const CLUMSY: Bot = Bot { slips: 40, places: 0, ..CAREFUL };
pub const PLANNER: Bot = Bot { plans: true, ..CAREFUL };
pub const PLAIN: Bot = Bot { plain: true, ..CAREFUL };

/// How good a field looks for the people on it, as it is.
fn worth(f: &Fight) -> f32 {
    let mut sum = 0.;
    let ours = |b: Body, p: Place| f.units.iter().any(|u| u.up && u.has(b, p)) as i32 as f32;
    let (burns, jumps, bleeds) = (ours(Body::Newt, Place::Eyes), ours(Body::Newt, Place::Arm), ours(Body::Toad, Place::Eyes));
    let on = |x: bool| x as i32 as f32;
    for u in &f.units {
        if u.man() {
            if !u.up { sum -= 45.; continue }
            let hp = u.hp as f32;
            sum += 12. + 14. * (hp / u.max as f32).max(0.).sqrt() + 0.25 * hp - if hp <= 0. { 10. } else { 0. };
            sum -= u.fear as f32 * 0.5 + if u.broken { 6. } else { 0. };
            sum -= (SCRAPE as f32 * on(u.burning) + u.poison as f32 * 1.5) * if hp <= 3. { 1.5 } else { 0.55 };
            sum += 1.5 * on(u.brace) - 5. * on(u.asleep || u.wet);
            sum -= 0.12 * u.rest.iter().sum::<i32>() as f32;
            // Nobody hides in a corner.
            let near = f.units.iter().filter(|o| o.up && !o.man()).map(|o| o.at.dist(u.at)).min().unwrap_or(0);
            sum -= 0.15 * (near - u.reach).max(0) as f32;
        } else if u.up {
            let hp = (u.hp as f32 - u.poison as f32 * 1.4 - SLAM as f32 * on(u.burning)).max(0.2);
            let bite = (u.lo + u.hi) as f32 * 0.5 * if u.wild(Wild::TwoHeaded) { 1.8 } else { 1. } * if u.role == Role::Boss { 1.7 } else { 1. };
            // Two in three of those that are torn will run.
            let k = if u.runs.is_some() { 0.45 } else if u.torn() { 0.75 } else { 1. };
            sum -= k * (6. + bite * 1.5 + hp * 0.8);
            let more = u.hexed as f32 * 2. + on(u.burning) * (burns * 4. + jumps * 3.) + on(u.poison > 0) * bleeds * 4.;
            sum += (more * 0.6).min(hp * 0.7) * k + on(u.weak) * bite * 0.35;
            // Critical, whoever hits it next.
            sum += (on(u.held()) * 5.).min(hp * 0.8) * k + on(u.asleep || u.wet) * bite;
        } else if u.away && u.role == Role::Plain {
            sum -= 6.;
        }
    }
    if f.over == Some(true) { sum += 10. }
    if f.more { sum += 5. }
    sum
}
/// What an order is about, wherever it is given from.
fn idea(a: Act) -> (usize, Hex) {
    let Act::Do(_, s) = a;
    s.unwrap_or((9, Hex(0, 0)))
}
/// A round that has been thought through up to here.
struct Line {
    first: (u32, Act),
    f: Fight,
    v: f32,
    done: bool,
}
impl Bot {
    /// How good it looks when they have had their turn, as their signs say. And that field.
    fn look(&self, f: &Fight) -> (f32, Fight) {
        let (_, mut g) = f.forecast();
        let known = |r: &(Ruse, u32)| self.hunts.is_some_and(|h| h.0 == r.0);
        if self.plain && !g.ruses[f.ruses.len()..].iter().any(known) {
            for u in g.units.iter_mut().filter(|u| !u.man()) { if let Some(was) = f.find(u.id) { *u = *was } }
        }
        // On the Edge a hit is the last one time in four.
        let coins = g.told().iter().filter(|e| matches!(e, Event::Coin(..))).count() as f32;
        // Whoever of yours still has a turn can make use of what is held now.
        let left = f.hands().len() as f32;
        let use_of: f32 = f.units.iter().filter(|u| u.up && !u.man() && u.held()).map(|u| (u.hp as f32 * 0.8).min(5. * left.min(if u.asleep { 1. } else { 2. }))).sum();
        (worth(&g) - 11. * coins + if left > 0. { use_of } else { 0. }, g)
    }
    /// Everything this one could do now, `few` hexes for each target: the safest.
    fn acts(&self, f: &Fight, id: u32, few: usize) -> Vec<Act> {
        let map = f.reach(id);
        let u = *f.find(id).unwrap();
        let i = f.units.iter().position(|o| o.id == id).unwrap();
        let mut spots: Vec<Hex> = Hex::all().filter(|h| map[h.idx()].is_some()).collect();
        let mut all: Vec<Act> = spots.iter().map(|&h| Act::Do(h, None)).collect();
        if f.again { return all }
        let bites = |h: Hex| f.units.iter().filter(|o| o.up && !o.man() && !o.asleep && !o.wet && o.runs.is_none() && o.at.dist(h) <= if o.pinned { 0 } else { o.steps } + o.reach).count();
        spots.sort_by_cached_key(|&h| (map[h.idx()].unwrap().0, bites(h), map[h.idx()].unwrap().1, h));
        for (slot, s) in u.person().unwrap().skills.into_iter().enumerate() {
            let Some(s) = s else { continue };
            if self.style == Style::First && slot > 0 { continue }
            if s.aim() == Aim::Me { all.extend(spots.iter().filter(|&&h| f.can(i, slot, h, h)).map(|&h| Act::Do(h, Some((slot, h))))); continue }
            for at in Hex::all().filter(|&h| s.aim() == Aim::Line || f.on(h).is_some()) {
                all.extend(spots.iter().filter(|&&h| f.can(i, slot, h, at)).take(few).map(|&h| Act::Do(h, Some((slot, at)))));
            }
        }
        all
    }
    /// The orders of whoever can act that look best at first sight, `wide` of each, two hexes for each idea at most and the walks apart. And the field after each.
    fn ideas(&self, f: &Fight, wide: usize, few: usize) -> Vec<(u32, Act, Fight)> {
        let mut out = vec![];
        for id in f.hands() {
            let mut g = f.clone();
            g.pick(id);
            let had = f.ruses.len();
            let mut all: Vec<(f32, Act, Fight)> = self.acts(&g, id, few).into_iter().filter_map(|a| {
                let h = g.after(a, 2)?;
                if self.plain && h.ruses.len() > had && !h.ruses[had..].iter().any(|x| self.hunts.is_some_and(|(r, _)| r == x.0)) { return None }
                let new = self.hunts.is_some_and(|(r, _)| h.ruses[had..].iter().any(|x| x.0 == r));
                Some((worth(&h) + if new { 30. } else { 0. }, a, h))
            }).collect();
            all.sort_by(|a, b| b.0.total_cmp(&a.0));
            let mut seen: Vec<(usize, Hex)> = vec![];
            let (mut n, mut walks) = (0, 0);
            all.retain(|(_, a, _)| {
                let i = idea(*a);
                if i.0 == 9 { walks += 1; return walks <= wide }
                if n >= wide || seen.iter().filter(|x| **x == i).count() >= 3 { return false }
                seen.push(i);
                n += 1;
                true
            });
            out.extend(all.into_iter().map(|(_, a, h)| (id, a, h)));
        }
        out
    }
    /// The best things to do now, whoever does them, the best first, and how good each looks.
    pub fn clicks(&self, f: &Fight) -> Vec<(f32, u32, Act)> {
        self.glance(f, 14, 6)
    }
    fn glance(&self, f: &Fight, wide: usize, few: usize) -> Vec<(f32, u32, Act)> {
        let mut all: Vec<(f32, u32, Act)> = self.ideas(f, wide, few).into_iter().map(|(id, a, g)| (self.look(&g).0, id, a)).collect();
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        all
    }
    /// The best round there is for all who can still act: how good it looks, and the first order of it.
    fn round(&self, f: &Fight) -> Option<(f32, u32, Act)> {
        let had = f.ruses.len();
        let mut open: Vec<Line> = vec![];
        let mut done: Vec<Line> = vec![];
        let hands = f.hands().len();
        let judge = |h: Fight, first: (u32, Act)| {
            let (v, g) = self.look(&h);
            let new = self.hunts.is_some_and(|(r, _)| g.ruses[had..].iter().any(|x| x.0 == r));
            Line { first, done: h.hands().is_empty(), f: h, v: v + if new { 30. } else { 0. } }
        };
        for depth in 0..hands.max(1) {
            let mut next: Vec<Line> = vec![];
            if depth == 0 {
                next.extend(self.ideas(f, 14, 6).into_iter().map(|(id, a, h)| judge(h, (id, a))));
            } else {
                for l in &open { next.extend(self.ideas(&l.f, 6, 4).into_iter().map(|(_, _, h)| judge(h, l.first))) }
            }
            next.sort_by(|a, b| b.v.total_cmp(&a.v));
            // The best few after every first order, so that a plan which begins with a poor one lives.
            let mut firsts: Vec<(u32, Act)> = vec![];
            open = vec![];
            for l in next {
                if l.done { done.push(l); continue }
                if open.len() >= 24 || firsts.iter().filter(|x| **x == l.first).count() >= 4 { continue }
                firsts.push(l.first);
                open.push(l);
            }
        }
        done.extend(open);
        // The best few are played on: the next round as the best click would play it.
        if self.plans {
            done.sort_by(|a, b| b.v.total_cmp(&a.v));
            done.truncate(6);
            for l in &mut done { l.v += self.quick(&self.look(&l.f).1) }
        }
        done.into_iter().max_by(|a, b| a.v.total_cmp(&b.v)).map(|l| (l.v, l.first.0, l.first.1))
    }
    /// What it does now, and who does it.
    pub fn order(&self, f: &Fight, dice: &mut Dice) -> (u32, Act) {
        let stay = || { let id = f.hands()[0]; (id, Act::Do(f.find(id).unwrap().at, None)) };
        if self.plans { return self.round(f).map_or_else(stay, |x| (x.1, x.2)) }
        let all = self.clicks(f);
        if let Some((_, much)) = self.hunts && let Some((v, id, a)) = self.round(f) {
            // The rest of the round by best clicks, to compare it with.
            let (mut g, plain) = (f.clone(), Bot { hunts: None, ..*self });
            while !g.hands().is_empty() && let Some(&(_, id, a)) = plain.clicks(&g).first() { g.pick(id); g = g.after(a, 2).unwrap() }
            if v - 30. >= plain.look(&g).0 - much { return (id, a) }
        }
        let k = if (dice.pick(100) as i32) < self.slips { 1 + dice.pick(6) } else { 0 };
        all.get(k.min(all.len().saturating_sub(1))).map_or_else(stay, |t| (t.1, t.2))
    }
    /// How good the coming round ends for the best click, at a glance.
    fn quick(&self, f: &Fight) -> f32 {
        let (mut f, plain) = (f.clone(), Bot { hunts: None, ..*self });
        f.quiet();
        while !f.hands().is_empty() && let Some(&(_, id, a)) = plain.glance(&f, 5, 2).first() { f.pick(id); f = f.after(a, 2).unwrap() }
        plain.look(&f).0
    }
    /// Where the three stand at the start: the best of some ways, each judged by a careful first round.
    pub fn settle(&self, f: &mut Fight, dice: &mut Dice) {
        let men: Vec<u32> = f.units.iter().filter(|u| u.man()).map(|u| u.id).collect();
        let spots: Vec<Hex> = Hex::all().filter(|h| h.0 < YOURS && f.board.tile(*h) == Tile::Ground).collect();
        let mut best: Option<(f32, Fight)> = None;
        for k in 0..self.places {
            let mut g = f.clone();
            if k > 0 { let mut at = spots.clone(); dice.shuffle(&mut at); for (&id, h) in men.iter().zip(at) { g.place(id, h); } }
            // Thorns where they are of use, if there are any to set.
            if k > 0 && g.stakes > 0 { let all: Vec<Hex> = Hex::all().filter(|h| (1..THEIRS).contains(&h.0) && g.free(*h)).collect(); g.stake(all[dice.pick(all.len())]); }
            let mut v = self.quick(&g);
            // Whoever knows a trick stands where it can be done at once.
            if self.hunts.is_some() { let mut h = g.clone(); h.quiet(); if let Some(x) = self.round(&h) { v = v.max(x.0 - 27.) } }
            if best.as_ref().is_none_or(|b| v > b.0) { best = Some((v, g)) }
        }
        if let Some((_, g)) = best { *f = g }
    }
    /// How much a part is worth on somebody among these people: what all their parts are worth with it, less what they are worth now.
    pub fn likes(people: &[Person], p: &Person, part: Part) -> f32 {
        let all = |people: &[Person]| -> f32 {
            people.iter().filter(|p| !p.dead).flat_map(|p| p.worn().map(move |q| (p, q))).map(|(p, q)| {
                PARTS[p.class as usize][q.number()] + if fed(people, p, q) { FED[q.wants().unwrap() as usize] } else { 0. }
            }).sum()
        };
        let mut then = people.to_vec();
        if let Some(o) = then.iter_mut().find(|o| o.id == p.id) { o.parts[part.1 as usize] = Some(part.0) }
        all(&then) - all(people)
    }
    /// The part it takes out of these, and who gets it.
    fn part(&self, people: &[Person], parts: &[Part], dice: &mut Dice) -> Option<(usize, u32)> {
        let mut all: Vec<(f32, usize, u32)> = parts.iter().enumerate().flat_map(|(i, &q)| people.iter().map(move |p| (Bot::likes(people, p, q), i, p.id))).collect();
        match self.picks {
            Picks::None => return None,
            Picks::Random => dice.shuffle(&mut all),
            Picks::Good => { all.sort_by(|a, b| b.0.total_cmp(&a.0)); all.retain(|a| a.0 > 0.) }
        }
        all.first().map(|a| (a.1, a.2))
    }
    /// An evening at home: the ruins in their order, and of each class whoever has most HP and parts, the wounded only if nobody else is there. A clumsy hand takes any three.
    pub fn home(&self, run: &mut Run, dice: &mut Dice) {
        for &h in HOUSES { run.mend(h); }
        let mut all: Vec<Person> = run.alive().copied().collect();
        if self.slips > 0 { dice.shuffle(&mut all) } else {
            all.sort_by_key(|p| (p.wound.is_some(), -p.max_hp() - 4 * p.worn().count() as i32));
            // By HP alone it would leave every archer at home as soon as there are six.
            let mut many = [0; 3];
            let mut nth: Vec<(bool, u8, Person)> = all.iter().map(|p| { many[p.class as usize] += 1; (p.wound.is_some(), many[p.class as usize], *p) }).collect();
            nth.sort_by_key(|x| (x.0, x.1));
            all = nth.into_iter().map(|x| x.2).collect();
        }
        for p in all { if !run.party.contains(&p.id) { run.choose(p.id); } }
        let trio: Vec<Person> = run.trio().copied().collect();
        if let Some((i, p)) = self.part(&trio, &run.shelf, dice) { run.buy(i, p); }
    }
    /// Plays everything up to the end of this expedition. False when it was lost.
    pub fn expedition(&self, run: &mut Run, dice: &mut Dice, mut see: impl FnMut(&Run, &[Event])) -> bool {
        loop { if let Some(won) = self.goes_on(run, dice, &mut see) { return won } }
    }
    /// One page or one turn of it. At the end: whether it was won.
    pub fn goes_on(&self, run: &mut Run, dice: &mut Dice, mut see: impl FnMut(&Run, &[Event])) -> Option<bool> {
        see(run, &[]);
        match &run.stage {
            Stage::Home => { self.home(run, dice); let ev = run.go(); see(run, &ev) }
            Stage::Path => {
                // The weaker pack, or no pack at all when hurt.
                let hp: f32 = run.trio().map(|p| p.hp as f32 / p.max_hp() as f32).sum::<f32>() / 3.;
                let hard = |r: &Room| match r {
                    Room::Beasts(_) => run.pack(r).iter().map(|b| 1. + 0.5 * b.stage() as f32 + 0.5 * b.wild.is_some() as i32 as f32).sum::<f32>(),
                    _ => if hp > 0.7 { 9. } else { 0. },
                };
                let all: Vec<f32> = run.doors().iter().map(|d| hard(&d.room)).collect();
                let k = (0..all.len()).min_by(|&a, &b| all[a].total_cmp(&all[b])).unwrap();
                let ev = run.enter(k);
                see(run, &ev);
            }
            Stage::Fight(_) => {
                let Stage::Fight(f) = &mut run.stage else { unreachable!() };
                let ev = match f.next() {
                    Next::Over(_) => { run.leave(); vec![] }
                    Next::Other(_) => f.step(),
                    Next::Place => { self.settle(f, dice); f.open() }
                    Next::You(_) => { let (id, a) = self.order(f, dice); f.pick(id); f.act(a).expect("a bot only gives orders that can be given") }
                };
                see(run, &ev);
            }
            Stage::Spoils { parts, .. } => {
                let trio: Vec<Person> = run.trio().copied().collect();
                match self.part(&trio, parts, dice) { Some((i, p)) => { run.sew(i, p); } None => run.pass() }
                see(run, &[]);
            }
            Stage::Strange(_) => {
                let who = run.trio().map(|p| p.id).filter(|&id| run.deal(id).is_some()).nth(0);
                match who { Some(id) => { run.touch(id); } None => run.pass() }
            }
            Stage::Camp => { let (id, two) = run.offers[dice.pick(run.offers.len())]; run.learn(id, two[dice.pick(2)]); }
            Stage::Night(_) => run.wake(),
            Stage::End(f) => return Some(*f == Fate::Won),
            Stage::Spring(won) => return Some(*won),
        }
        None
    }
}
/// Whether anything among these people does what this part waits for.
pub fn fed(people: &[Person], who: &Person, part: Part) -> bool {
    part.wants().is_some_and(|t| goes(people, who, part).iter().any(|g| match g.1 { Perk::Skill(s) => s.makes().contains(&t), Perk::Part(q) => q.makes() == Some(t), _ => false }))
}
/// How much more a part is worth when something feeds what it waits for, in the order of `TIES`.
pub const FED: [f32; 8] = [0.0, 2.6, 0.0, 0.0, 1.6, 0.0, 0.0, 3.0];
/// What each part alone has been worth on an archer, a warden and a witch, in the order of `Part::number`. Measured by `meter`.
pub const PARTS: [[f32; 36]; 3] = [
    [4.8, 6.5, 3.2, 4.5, 2.7, 10.1, 1.5, 5.9, 6.0, 2.1, 2.1, 3.1, 3.1, 9.5, 3.9, 6.5, 3.6, 6.4, 5.2, 7.2, 3.5, 1.6, 5.6, 1.6, 4.2, 2.8, 5.5, 3.1, 0.7, 1.9, 12.1, 4.5, 2.9, 7.7, 7.4, 4.1],
    [4.6, 7.0, 2.7, 2.7, 1.8, 8.9, 2.1, 7.1, 6.3, 3.8, 1.7, 4.1, 3.2, 9.6, 4.9, 5.4, 3.5, 7.4, 3.6, 7.7, 3.4, 2.7, 3.6, 2.3, 3.2, 2.5, 6.7, 2.3, 1.2, 2.5, 11.2, 4.0, 3.3, 8.5, 9.7, 3.2],
    [4.4, 7.3, 3.8, 2.7, 2.4, 10.1, 0.5, 6.1, 6.2, 3.1, 0.5, 2.6, 2.7, 9.2, 3.9, 6.2, 2.8, 7.1, 5.4, 7.1, 2.7, 1.2, 5.5, 1.1, 2.8, 1.6, 8.1, 2.1, 1.0, 2.9, 11.7, 4.7, 2.1, 8.4, 8.4, 4.2],
];
