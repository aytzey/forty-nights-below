//! Hands that play by themselves, so that thousands of expeditions can be counted. They see what a player sees: signs, odds and damage, never the dice.
use crate::*;

#[derive(Clone, Copy, Debug)]
pub struct Bot {
    /// So many turns in a hundred are not the best it sees.
    pub slips: i32,
    pub picks: Picks,
}
/// How it chooses among parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picks {
    Good,
    Random,
    /// Takes nothing at all.
    None,
}
pub const CAREFUL: Bot = Bot { slips: 0, picks: Picks::Good };
pub const CLUMSY: Bot = Bot { slips: 40, picks: Picks::Good };

/// How good a field looks for the people on it.
fn worth(f: &Fight, signs: bool) -> f32 {
    let mut sum = 0.;
    let mut coming = [0f32; 8];
    let acts = |id: u32| f.queue.iter().any(|s| s.id == id);
    if signs {
        for b in f.units.iter().filter(|u| u.up && !u.man()) {
            if let Some(n) = f.intent(b.id) && let Some(m) = f.units.iter().position(|u| u.id == n.on).filter(|&m| m < 8) {
                // Whoever has acted already comes again only next round.
                coming[m] += if n.most == 0 { 3. } else { n.most as f32 * 0.8 } * if acts(b.id) { 1. } else { 0.6 };
            }
        }
    }
    for (m, u) in f.units.iter().enumerate() {
        if u.man() {
            if !u.up { sum -= 45.; continue }
            let hp = u.hp as f32;
            sum += 12. + 14. * (hp / u.max as f32).max(0.).sqrt() + 0.25 * hp - if hp <= 0. { 10. } else { 0. };
            sum -= u.fear as f32 * 0.5 + if u.broken { 6. } else { 0. };
            let mut c = if m < 8 { coming[m] } else { 0. } + BURN as f32 * u.burning as i32 as f32 + u.poison as f32 * 1.5;
            if u.brace { c *= 0.5 }
            if u.mirror { c -= 4. }
            sum -= c * if hp <= 0. { 2.2 } else if c >= hp { 1.3 } else { 0.55 };
            sum += 1.2 * u.watch as i32 as f32 - 3. * u.asleep as i32 as f32;
            sum -= 0.12 * u.rest.iter().sum::<i32>() as f32;
            // Nobody hides in a corner.
            let near = f.units.iter().filter(|o| o.up && !o.man()).map(|o| o.at.dist(u.at)).min().unwrap_or(0);
            sum -= 0.15 * (near - u.reach).max(0) as f32;
        } else if u.up {
            let hp = (u.hp as f32 - u.poison as f32 * 1.4 - BURN as f32 * u.burning as i32 as f32).max(0.2);
            let bite = (u.lo + u.hi) as f32 * 0.5 * if u.wild(Wild::TwoHeaded) { 1.8 } else { 1. } * if u.role == Role::Boss { 1.7 } else { 1. };
            let k = if u.runs.is_some() { 0.45 } else { 1. };
            sum -= k * (6. + bite * 1.5 + hp * 0.8);
            sum += u.asleep as i32 as f32 * bite * 0.9 + u.pinned as i32 as f32 * if u.reach > 1 { 0.3 } else { bite * 0.4 };
            sum += (u.marked as f32 * 1.2 + u.hexed as f32 * 0.9).min(4.) * k;
        } else if u.away && u.role == Role::Plain {
            sum -= 6.;
        }
    }
    if f.over == Some(true) { sum += 10. }
    sum
}
impl Bot {
    /// What it does with this turn.
    pub fn order(&self, f: &Fight, dice: &mut Dice) -> Act {
        let Next::You(id) = f.next() else { return Act::Wait };
        let map = f.reach(id);
        let u = *f.find(id).unwrap();
        let i = f.units.iter().position(|o| o.id == id).unwrap();
        let spots: Vec<Hex> = Hex::all().filter(|h| map[h.idx()].is_some()).collect();
        let foes: Vec<&Figure> = f.units.iter().filter(|o| o.up && !o.man()).collect();
        let bites = |h: Hex| foes.iter().filter(|o| !o.asleep && o.runs.is_none() && o.at.dist(h) <= if o.pinned { 0 } else { o.steps } + o.reach).count();
        let safe = |h: &Hex| (map[h.idx()].unwrap().0, bites(*h), map[h.idx()].unwrap().1, *h);
        let mut all: Vec<Act> = spots.iter().map(|&h| Act::Do(h, None)).collect();
        for slot in 0..4 {
            if f.again { break }
            let Some(s) = u.person().map(|p| p.skills[slot]) else { continue };
            for at in Hex::all() {
                let mut from: Vec<Hex> = spots.iter().copied().filter(|&h| f.can(i, slot, h, if s.aim() == Aim::Me { h } else { at })).collect();
                from.sort_by_key(safe);
                if s.aim() == Aim::Me {
                    // Once, not for every hex.
                    if at != u.at { continue }
                    all.extend(from.into_iter().map(|h| Act::Do(h, Some((slot, h)))));
                } else {
                    from.truncate(if s.reach().1 <= 1 { 6 } else { 5 });
                    all.extend(from.into_iter().map(|h| Act::Do(h, Some((slot, at)))));
                }
            }
        }
        let mut tried: Vec<(f32, Act)> = all.into_iter().filter_map(|a| f.guess(a).map(|(x, y)| ((worth(&x, false) + worth(&y, false)) * 0.5, a))).collect();
        tried.sort_by(|a, b| b.0.total_cmp(&a.0));
        tried.truncate(14);
        for t in &mut tried {
            if let Some((x, y)) = f.guess(t.1) { t.0 = (worth(&x, true) + worth(&y, true)) * 0.5 }
        }
        tried.sort_by(|a, b| b.0.total_cmp(&a.0));
        let k = if (dice.pick(100) as i32) < self.slips { 1 + dice.pick(6) } else { 0 };
        tried.get(k.min(tried.len().saturating_sub(1))).map_or(Act::Do(u.at, None), |t| t.1)
    }
    /// How much a part is worth on somebody.
    pub fn likes(p: &Person, part: Part) -> f32 {
        let own = p.parts[part.1 as usize].map_or(0., |b| PARTS[p.class as usize][Part(b, part.1).number()] + 1.);
        PARTS[p.class as usize][part.number()] - own
    }
    /// Plays everything up to the end of this expedition. False when it was lost.
    pub fn expedition(&self, run: &mut Run, dice: &mut Dice, mut see: impl FnMut(&Run, &[Event])) -> bool {
        loop {
            see(run, &[]);
            match &run.stage {
                Stage::Party => { let ev = run.go(); see(run, &ev) }
                Stage::Path => {
                    // The weaker pack, or no pack at all when hurt.
                    let hp: f32 = run.alive().map(|p| p.hp as f32 / p.max_hp() as f32).sum::<f32>() / 3.;
                    let hard = |r: &Room| match r {
                        Room::Beasts(_) => run.pack(r).iter().map(|b| 1. + 0.5 * b.stage() as f32 + 0.5 * b.wild.is_some() as i32 as f32).sum::<f32>(),
                        _ => if hp > 0.7 { 9. } else { 0. },
                    };
                    let all: Vec<f32> = run.doors().iter().map(hard).collect();
                    let k = (0..all.len()).min_by(|&a, &b| all[a].total_cmp(&all[b])).unwrap();
                    let ev = run.enter(k);
                    see(run, &ev);
                }
                Stage::Fight(f) => {
                    let ev = match f.next() {
                        Next::Over(_) => { run.leave(); vec![] }
                        Next::Other(_) => run.step(),
                        Next::You(_) => { let a = self.order(f, dice); run.act(a).expect("a bot only gives orders that can be given") }
                    };
                    see(run, &ev);
                }
                Stage::Spoils { parts, .. } => {
                    let mut all: Vec<(f32, usize, u32)> = parts.iter().enumerate().flat_map(|(i, &q)| run.alive().map(move |p| (Bot::likes(p, q), i, p.id))).collect();
                    match self.picks {
                        Picks::None => { run.pass(); continue }
                        Picks::Random => dice.shuffle(&mut all),
                        Picks::Good => all.sort_by(|a, b| b.0.total_cmp(&a.0)),
                    }
                    if all.is_empty() || self.picks == Picks::Good && all[0].0 <= 0. { run.pass() } else { let (_, i, p) = all[0]; run.sew(i, p); }
                    see(run, &[]);
                }
                Stage::Strange(_) => {
                    let who = run.alive().map(|p| p.id).filter(|&id| run.deal(id).is_some()).nth(0);
                    match who { Some(id) => { run.touch(id); } None => run.pass() }
                }
                Stage::Camp => {
                    let lost: i32 = run.alive().map(|p| p.max_hp() - p.hp).sum();
                    let fear = run.alive().map(|p| p.fear).max().unwrap_or(0);
                    run.rest(if lost > 24 { Rest::Sleep } else if fear > 6 { Rest::Talk } else { Rest::Light });
                }
                Stage::Night(_) => run.wake(),
                Stage::End(f) => return *f == Fate::Won,
            }
        }
    }
}
/// What each part has been worth on an archer, a warden and a witch, in the order of `Part::number`. Measured by `meter`.
pub const PARTS: [[f32; 36]; 3] = [[1.; 36]; 3];
