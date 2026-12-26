//! Hands that play by themselves, so that thousands of expeditions can be counted. They see what a player sees: signs, odds and damage, never the dice.
use crate::*;

#[derive(Clone, Copy, Debug)]
pub struct Bot {
    /// So many turns in a hundred are not the best it sees.
    pub slips: i32,
    pub picks: Picks,
    pub style: Style,
    /// Thinks of what the next friend could make of it.
    pub ahead: bool,
}
/// What it fights with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Mixed,
    /// Only the first skill of everybody.
    First,
    /// Only from two hexes away and more, whoever can.
    Far,
}
/// How it chooses among parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picks {
    Good,
    Random,
    /// Takes nothing at all.
    None,
}
pub const CAREFUL: Bot = Bot { slips: 0, picks: Picks::Good, style: Style::Mixed, ahead: false };
pub const CLUMSY: Bot = Bot { slips: 40, ..CAREFUL };

/// How good a field looks for the people on it.
fn worth(f: &Fight, signs: bool) -> f32 {
    let mut sum = 0.;
    let mut coming = [0f32; 8];
    let acts = |id: u32| f.queue.iter().any(|s| s.id == id);
    if signs {
        for b in f.units.iter().filter(|u| u.up && !u.man()) {
            if let Some(n) = f.intent(b.id) && let Some(m) = f.units.iter().position(|u| u.id == n.on).filter(|&m| m < 8) {
                // Whoever has acted already comes again only next round.
                let much = if n.most == 0 { 3. } else { n.most as f32 * 0.8 } * if acts(b.id) { 1. } else { 0.6 };
                let shield = f.units[m].guard.filter(|_| b.way == Way::Blow).and_then(|g| f.units.iter().position(|u| u.id == g && u.hp > 0 && u.at.dist(f.units[m].at) == 1)).filter(|&g| g < 8 && g != m);
                match shield { Some(g) => coming[g] += much * 0.5, None => coming[m] += much }
            }
        }
    }
    let ours = |b: Body, p: Place| f.units.iter().any(|u| u.up && u.has(b, p)) as i32 as f32;
    let (triples, burns, jumps, bleeds) = (ours(Body::Moth, Place::Tail), ours(Body::Newt, Place::Eyes), ours(Body::Newt, Place::Arm), ours(Body::Toad, Place::Eyes));
    for (m, u) in f.units.iter().enumerate() {
        if u.man() {
            if !u.up { sum -= 45.; continue }
            let hp = u.hp as f32;
            sum += 12. + 14. * (hp / u.max as f32).max(0.).sqrt() + 0.25 * hp - if hp <= 0. { 10. } else { 0. };
            sum -= u.fear as f32 * 0.5 + if u.broken { 6. } else { 0. };
            let mut c = if m < 8 { coming[m] } else { 0. } + BURN as f32 * u.burning as i32 as f32 + u.poison as f32 * 1.5;
            if u.brace || f.behind_plate(u.at).is_some() { c *= 0.7 }
            if u.mirror { c = c * 0.5 - 3. }
            sum += 1.5 * u.brace as i32 as f32;
            sum -= c * if hp <= 0. { 2.2 } else if c >= hp { 1.3 } else { 0.55 };
            // What only the signs can show has to be thought of at all.
            if !signs { sum += 2. * (u.watch || u.guard.is_some()) as i32 as f32 }
            sum += 0.8 * u.watch as i32 as f32 - 3. * (u.asleep || u.wet) as i32 as f32;
            sum -= 0.12 * u.rest.iter().sum::<i32>() as f32;
            // Nobody hides in a corner.
            let near = f.units.iter().filter(|o| o.up && !o.man()).map(|o| o.at.dist(u.at)).min().unwrap_or(0);
            sum -= 0.15 * (near - u.reach).max(0) as f32;
        } else if u.up {
            let hp = (u.hp as f32 - u.poison as f32 * 1.4 - BURN as f32 * 1.6 * u.burning as i32 as f32).max(0.2);
            let bite = (u.lo + u.hi) as f32 * 0.5 * if u.wild(Wild::TwoHeaded) { 1.8 } else { 1. } * if u.role == Role::Boss { 1.7 } else { 1. };
            let k = if u.runs.is_some() { 0.45 } else { 1. };
            sum -= k * (6. + bite * 1.5 + hp * 0.8);
            sum += (u.asleep || u.wet) as i32 as f32 * bite * 1.1 + u.pinned as i32 as f32 * if u.reach > 1 { 0.3 } else { bite * 0.4 };
            // What friends will make of it.
            let on = |x: bool| x as i32 as f32;
            let more = u.marked as f32 * 3.5 + u.hexed as f32 * 2. + on(u.asleep || u.pinned) * triples * 7. + on(u.burning) * (burns * 4. + jumps * 3.) + on(u.poison > 0) * bleeds * 4.;
            sum += (more * 0.6).min(hp * 0.7) * k + on(u.weak) * bite * 0.35;
        } else if u.away && u.role == Role::Plain {
            sum -= 6.;
        }
    }
    if f.over == Some(true) { sum += 10. }
    if f.more { sum += 5. }
    sum
}
impl Bot {
    /// Everything this one could do now, few hexes for each target: the safest.
    fn acts(&self, f: &Fight, id: u32) -> Vec<Act> {
        let map = f.reach(id);
        let u = *f.find(id).unwrap();
        let i = f.units.iter().position(|o| o.id == id).unwrap();
        let mut spots: Vec<Hex> = Hex::all().filter(|h| map[h.idx()].is_some()).collect();
        let mut all: Vec<Act> = spots.iter().map(|&h| Act::Do(h, None)).collect();
        if f.again { return all }
        let bites = |h: Hex| f.units.iter().filter(|o| o.up && !o.man() && !o.asleep && !o.wet && o.runs.is_none() && o.at.dist(h) <= if o.pinned { 0 } else { o.steps } + o.reach).count();
        spots.sort_by_cached_key(|&h| (map[h.idx()].unwrap().0, bites(h), map[h.idx()].unwrap().1, h));
        let skills = u.person().unwrap().skills;
        for (slot, s) in skills.into_iter().enumerate() {
            let far = |s: Skill| s.reach().1 >= 3 && s.reach().1 > 0;
            if match self.style { Style::Mixed => false, Style::First => slot > 0, Style::Far => if skills.iter().any(|&s| far(s)) { !far(s) } else { slot > 0 } } { continue }
            if s.aim() == Aim::Me { all.extend(spots.iter().filter(|&&h| f.can(i, slot, h, h)).map(|&h| Act::Do(h, Some((slot, h))))); continue }
            for at in Hex::all().filter(|&h| s.aim() == Aim::Line || f.on(h).is_some()) {
                all.extend(spots.iter().filter(|&&h| f.can(i, slot, h, at)).take(if s.reach().1 <= 1 { 6 } else { 5 }).map(|&h| Act::Do(h, Some((slot, at)))));
            }
        }
        all
    }
    /// The best things to do now, the best first, and how good each looks.
    pub fn plans(&self, f: &Fight) -> Vec<(f32, Act)> {
        let Next::You(id) = f.next() else { return vec![] };
        let sort = |all: &mut Vec<(f32, Act)>| all.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut all: Vec<(f32, Act)> = self.acts(f, id).into_iter().filter_map(|a| Some((worth(&f.after(a, 1)?, false), a))).collect();
        sort(&mut all);
        all.truncate(14);
        for t in &mut all { t.0 = (0..2).filter_map(|k| f.after(t.1, k * 3)).map(|g| worth(&g, true)).sum::<f32>() * 0.5 }
        sort(&mut all);
        if self.ahead && let Some(next) = f.queue[1..].iter().find(|s| f.find(s.id).is_some_and(|u| u.man() && u.up && !u.asleep && !u.wet && !u.broken)).map(|s| s.id) {
            all.truncate(6);
            for t in &mut all {
                let Some(mut g) = f.after(t.1, 1) else { continue };
                g.queue.retain(|s| s.id != next);
                g.queue.insert(0, Slot { id: next, second: false });
                if g.over.is_some() || g.next() != Next::You(next) { t.0 += worth(&g, true); continue }
                let mut then: Vec<(f32, Act)> = self.acts(&g, next).into_iter().filter_map(|a| Some((worth(&g.after(a, 1)?, false), a))).collect();
                sort(&mut then);
                t.0 += then.iter().take(4).filter_map(|x| g.after(x.1, 1)).map(|h| worth(&h, true)).fold(f32::MIN, f32::max);
            }
            sort(&mut all);
        }
        all
    }
    /// What it does with this turn.
    pub fn order(&self, f: &Fight, dice: &mut Dice) -> Act {
        let all = self.plans(f);
        let k = if (dice.pick(100) as i32) < self.slips { 1 + dice.pick(6) } else { 0 };
        all.get(k.min(all.len().saturating_sub(1))).map_or(Act::Wait, |t| t.1)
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
                    let people = &run.people;
                    let mut all: Vec<(f32, usize, u32)> = parts.iter().enumerate().flat_map(|(i, &q)| people.iter().filter(|p| !p.dead).map(move |p| (Bot::likes(people, p, q), i, p.id))).collect();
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
/// Whether anything among these people does what this part waits for.
pub fn fed(people: &[Person], who: &Person, part: Part) -> bool {
    part.wants().is_some_and(|t| goes(people, who, part).iter().any(|g| match g.1 { Perk::Skill(s) => s.makes().contains(&t), Perk::Part(q) => q.makes() == Some(t), _ => false }))
}
/// How much more a part is worth when something feeds what it waits for, in the order of `TIES`.
pub const FED: [f32; 8] = [0.7, 5.0, 5.5, 1.6, 3.1, 0.0, 0.8, 0.0];
/// What each part alone has been worth on an archer, a warden and a witch, in the order of `Part::number`. Measured by `meter`.
pub const PARTS: [[f32; 36]; 3] = [
    [4.5, 4.4, 3.5, 4.7, 3.2, 4.2, 2.3, 3.8, 3.1, 2.4, 3.4, 2.8, 2.1, 2.2, 2.9, 3.0, 4.2, -0.9, 3.0, 2.6, 1.8, -0.5, 2.7, -0.4, 2.0, -1.1, 3.4, -0.8, -2.1, 0.3, 2.6, 0.7, 1.3, 1.3, 1.4, 3.6],
    [6.6, 6.1, 5.4, 6.0, 4.4, 5.3, 3.7, 5.2, 3.7, 3.5, 3.6, 3.5, 4.5, 4.2, 5.8, 6.2, 3.9, -0.6, 2.5, 3.9, 2.9, 1.0, 3.2, 2.2, 2.2, -0.2, 4.1, 1.8, -1.1, 1.1, 3.2, 2.3, 3.9, 2.6, 3.3, 5.7],
    [4.3, 2.5, 2.7, 2.9, 2.4, 2.6, 2.2, 3.4, 2.9, 2.3, 3.0, 2.1, 1.3, 2.7, 3.0, 1.6, 1.7, -3.6, 2.5, 2.2, 1.2, -0.7, 2.6, -1.0, 2.5, -1.7, 2.2, -2.1, -1.7, -1.7, 1.6, 0.5, -0.0, 0.6, 1.2, 2.1],
];
