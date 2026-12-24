//! Depth meter: five players who want the same and think differently far.
//! H careless (often the second best action), G the best single action again and again, T the best whole turn, D two turns, P three.
//! `meter <runs> <bots> [heroes LBS]`, `meter look <runs>` studies the turns T meets, `meter show <L|B|S> <from night> <to night> <seeds> <gain>` prints turns where thinking pays.
//! THREADS and FROM (first seed) come from the environment.
#[path = "../tests/common/steward.rs"]
mod steward;
use nights_rules::*;
use std::{collections::{BTreeMap, HashSet}, sync::{Mutex, atomic::{AtomicU64, Ordering}}, time::Instant};

fn score(f: &Fight, fc: &Forecast) -> f32 {
    let a = &fc.after;
    let mut s = a.hero.hp as f32 * 3.;
    match a.over {
        Some(Outcome::Dead) => return -9000. - f.units.iter().map(|u| u.hp).sum::<i32>() as f32,
        Some(Outcome::Goal) => s += 400.,
        Some(Outcome::Failed) => s -= 60.,
        None => {}
    }
    s += a.units.iter().filter(|u| u.friend).map(|u| u.hp as f32 / u.max_hp as f32 * 14. + 10.).sum::<f32>();
    s -= 1.4 * a.units.iter().filter(|u| u.foe()).map(|u| u.hp as f32 / u.max_hp as f32 * 20. + 14.).sum::<f32>();
    if let Some(t) = a.next_site() && a.over.is_none() {
        let d = a.board.flood(t, false, |_| false, |_| false).steps(a.at).unwrap_or(20) as f32;
        let left = match a.board.goal {
            Goal::Seed | Goal::Cage => 14. * !a.carrying as i32 as f32,
            Goal::Lanterns | Goal::Stones => 9. * a.lit.iter().filter(|l| !**l).count() as f32,
            _ => 0.,
        };
        let d = if a.board.goal == Goal::Stones { (d - 1.).max(0.) * 0.5 } else { d };
        let left = left + if a.board.goal == Goal::Flight { d } else { 0. };
        s -= (d + left) * (1.2 + a.turn as f32 * 0.25);
    }
    s += a.hares.len() as f32 * 9. + a.looted as f32 * 12.;
    s += f.hero.xp as f32 * 1.5 + f.hero.learned.iter().map(|l| (l.rank as f32 + l.gift.is_some() as i32 as f32) * 4.).sum::<f32>() - a.drain as f32 * 2. - a.poison as f32 * 3.;
    s - fc.fire_loss as f32 * 1.5 + if f.over.is_some() && f.over != Some(Outcome::Dead) { 5. } else { 0. }
}
fn judge(f: &Fight) -> Act {
    let u = f.unit(f.kneeling[0]).unwrap();
    let j = std::env::var("JUDGE").map_or(0, |v| v.parse().unwrap());
    if j > 0 && u.hunter.body != Body::Hart { return if j == 1 { Act::Spare(0) } else { Act::Finish }; }
    let l = &f.hero.learned;
    let weak = (0..l.len()).min_by_key(|&i| l[i].rank).unwrap_or(0);
    let learn = f.lesson(&u.hunter).is_some_and(|k| l.len() < f.hero.slots() || l.iter().any(|o| o.skill == k.skill) || l[weak].rank < k.rank);
    if (learn || f.spared.is_empty()) && u.hunter.body != Body::Hart { Act::Spare(if learn { weak } else { KEEP }) } else { Act::Finish }
}
#[derive(Clone)]
struct Cand {
    v: f32,
    f: Fight,
    /// After the night, before the pack moves.
    then: Fight,
    acts: Vec<Act>,
}
fn cand(f: Fight, acts: Vec<Act>) -> Cand {
    let c = f.night_of(false);
    Cand { v: score(&f, &c), then: c.after, f, acts }
}
fn step(c: &Cand, m: Act) -> Option<Cand> {
    let mut n = c.f.clone();
    n.act(m).ok()?;
    let mut a = c.acts.clone();
    a.push(m);
    while !n.kneeling.is_empty() && n.over.is_none() {
        let j = judge(&n);
        n.act(j).unwrap();
        a.push(j);
    }
    Some(cand(n, a))
}
fn moves(c: &Cand) -> Vec<Act> {
    let g = &c.f;
    let mut m: Vec<Act> = if matches!(c.acts.last(), Some(Act::Walk(_))) { vec![] } else { g.reach().into_iter().map(|(h, _)| Act::Walk(h)).collect() };
    for i in (0..g.skills().len()).filter(|&i| g.ready(i)) {
        m.extend(g.targets(i).into_iter().map(|t| Act::Use(i, t)));
    }
    m
}
fn beast(mut c: Cand) -> Cand {
    if c.f.over.is_some() {
        return c;
    }
    for id in c.f.units.iter().filter(|u| u.friend).map(Unit::id).collect::<Vec<_>>() {
        let best = c.f.sends(id).into_iter().filter_map(|h| step(&c, Act::Send(id, h))).max_by(|a, b| a.v.total_cmp(&b.v));
        if let Some(b) = best.filter(|b| b.v > c.v) {
            c = b;
        }
    }
    c
}
type Key = (Hex, i32, i32, Vec<(Hex, i32, bool)>, Vec<i32>);
fn key(f: &Fight) -> Key {
    (f.at, f.ap, f.hero.hp, f.units.iter().map(|u| (u.at, u.hp * 3 + u.broken, u.dazed)).chain(f.hares.iter().map(|&h| (h, 1, false))).collect(), f.rest.clone())
}
/// Everything a turn can become, best first. `w` keeps that many lines alive at each step.
fn turns(f: &Fight, w: usize) -> Vec<Cand> {
    let mut start = cand(f.clone(), vec![]);
    // The beast makes room first.
    if let Some(u) = f.next_site().and_then(|s| f.unit_at(s)).filter(|u| u.friend) && let Some(&h) = f.sends(u.id()).iter().find(|&&h| h != u.at) && let Some(c) = step(&start, Act::Send(u.id(), h)) {
        start = c;
    }
    let mut all = vec![start.clone()];
    let mut beam = vec![start];
    let mut seen = HashSet::new();
    for _ in 0..6 {
        let mut next: Vec<Cand> = beam.iter().flat_map(|c| moves(c).into_iter().filter_map(|m| step(c, m)).collect::<Vec<_>>()).filter(|c| seen.insert(key(&c.f))).collect();
        next.sort_by(|a, b| b.v.total_cmp(&a.v));
        all.extend(next.iter().cloned());
        beam = next.into_iter().filter(|c| c.f.over.is_none() && c.f.ap > 0).take(w).collect();
        if beam.is_empty() {
            break;
        }
    }
    all.sort_by(|a, b| b.v.total_cmp(&a.v));
    all
}
fn greedy(f: &Fight, dice: Option<&mut Dice>) -> Cand {
    let mut c = cand(f.clone(), vec![]);
    let mut dice = dice;
    loop {
        let mut n: Vec<Cand> = moves(&c).into_iter().filter_map(|m| step(&c, m)).filter(|n| n.v > c.v + 0.01).collect();
        n.sort_by(|a, b| b.v.total_cmp(&a.v));
        let k = dice.as_mut().map_or(0, |d| [0, 0, 1, 2][d.pick(4)]);
        if k >= n.len() && n.len() > 0 && k > 0 {
            break;
        }
        let Some(b) = n.into_iter().nth(k) else { break };
        c = b;
        if c.f.over.is_some() {
            break;
        }
    }
    beast(c)
}
/// What was done and who bled: two turns that differ here are different ideas.
fn sig(f: &Fight, c: &Cand) -> (Vec<usize>, Vec<u32>) {
    let mut used: Vec<usize> = c.acts.iter().filter_map(|a| if let Act::Use(i, _) = a { Some(*i) } else { None }).collect();
    used.sort();
    let mut bled: Vec<u32> = f.units.iter().filter(|u| u.foe() && c.then.unit(u.id()).is_none_or(|n| n.hp < u.hp)).map(|u| u.id()).collect();
    bled.sort();
    (used, bled)
}
fn ideas(f: &Fight, w: usize, k: usize) -> Vec<Cand> {
    let mut seen = HashSet::new();
    let mut n: BTreeMap<(Vec<usize>, Vec<u32>), usize> = BTreeMap::new();
    // Two places to end the turn for every idea.
    let v: Vec<Cand> = turns(f, w).into_iter().filter(|c| {
        let s = sig(f, c);
        let e = n.entry(s.clone()).or_default();
        *e < 2 && seen.insert((s, c.f.at)) && { *e += 1; true }
    }).take(k).map(beast).collect();
    v
}
/// The value of the best play over `deep` turns.
fn ahead(f: &Fight, deep: usize, w: usize, ks: &[usize]) -> f32 {
    if deep <= 1 || f.over.is_some() || f.alone() {
        return turns(f, w)[0].v;
    }
    ideas(f, w, ks[0]).into_iter().map(|c| worth(&c, deep, w, ks)).fold(f32::MIN, f32::max)
}
fn worth(c: &Cand, deep: usize, w: usize, ks: &[usize]) -> f32 {
    if c.then.over.is_some() || deep <= 1 { c.v } else { ahead(&c.f.forecast().after, deep - 1, w, &ks[1..]) }
}
fn play_turn(f: &Fight, bot: char, dice: &mut Dice) -> Vec<Act> {
    if f.alone() && let Some(s) = f.next_site() && f.route(s).is_some() {
        return vec![Act::Walk(s), Act::End];
    }
    let pick = |deep: usize, w: usize, ks: &[usize]| ideas(f, 10, ks[0]).into_iter().map(|c| (worth(&c, deep, w, ks), c)).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1;
    let c = match bot {
        'G' => greedy(f, None),
        'H' => greedy(f, Some(dice)),
        'T' => beast(turns(f, 10).swap_remove(0)),
        'D' => pick(2, 4, &[8, 1]),
        _ => pick(3, 3, &[6, 3, 1]),
    };
    let mut a = c.acts;
    a.push(Act::End);
    a
}
#[derive(Default)]
struct Tally {
    runs: f32, wins: f32, falls: f32, valleys: f32, turns: f32, lost: f32, ok: f32, theirs: f32, yours: f32, backs: f32, finished: f32, spared: f32,
    deep: BTreeMap<i32, (f32, f32, f32)>,
    /// By scene, or by goal where there is none: valleys, HP, falls, goals, turns, and how many were over by turn 4, or later than turn 8.
    kinds: BTreeMap<String, [f32; 7]>,
    uses: BTreeMap<String, f32>,
    // look
    n: f32, trap1: f32, gain1: f32, trap2: f32, gain2: f32, ways: f32, tools: f32, plain: f32, safe: f32, early: BTreeMap<&'static str, (f32, f32)>,
    level: f32, gear: f32, amber: f32, built: f32, den: f32, trips: f32,
    eaten: f32, twins: f32, thr: f32, one: f32, walk: f32, first: f32,
    /// Turns a skill was on the bar and rested.
    had: BTreeMap<String, f32>,
}
fn play(class: Class, bot: char, seed: u64, t: &Mutex<Tally>, look: bool) {
    let pup = std::env::var_os("K_PUP").map(|_| ([Body::Moth, Body::Fox, Body::Toad][class as usize], None));
    let cold = std::env::var("COLD").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let nohare = std::env::var_os("NOHARE").is_some();
    let mut run = Run::set_out(class, seed, vec![], pup, cold);
    let mut dice = Dice(seed ^ 99);
    let mut l = Tally::default();
    loop {
        if steward::step(&mut run) { continue; }
        match run.stage.clone() {
            Stage::Fight(f) => {
                let hp = f.hero.hp;
                let depth = f.depth;
                while run.fight().unwrap().over.is_none() && run.fight().unwrap().turn < 40 {
                    if steward::gather(&mut run) { continue; }
                    steward::pockets(&mut run);
                    let f = run.fight().unwrap().clone();
                    if !f.kneeling.is_empty() {
                        run.act(judge(&f)).unwrap();
                        continue;
                    }
                    if look && !f.alone() && f.turn < 9 && dice.pick(4) == 0 {
                        study(&f, &mut l);
                    }
                    if !f.alone() {
                        for (i, k) in f.skills().iter().enumerate() {
                            if f.ready(i) { *l.had.entry(format!("{:?}", k.skill)).or_default() += 1.; }
                        }
                        if f.units.iter().any(|u| u.friend) { *l.had.entry("Beast".into()).or_default() += 1.; }
                    }
                    if !f.alone() && f.turn < 9 {
                        let safe = |g: &Fight| { let c = g.night_of(false); c.after.hero.hp >= f.hero.hp && c.fire_loss == 0 && (nohare || c.after.eaten <= f.eaten) };
                        if !safe(&f) {
                            l.thr += 1.;
                            let s = cand(f.clone(), vec![]);
                            let ok: Vec<Act> = moves(&s).into_iter().filter(|&m| step(&s, m).is_some_and(|c| safe(&c.f))).collect();
                            l.one += !ok.is_empty() as i32 as f32;
                            l.walk += ok.iter().any(|a| matches!(a, Act::Walk(_))) as i32 as f32;
                            l.first += ok.len() as f32;
                        }
                    }
                    for a in play_turn(&f, bot, &mut dice) {
                        if run.fight().unwrap().over.is_some() { break; }
                        if let Act::Use(i, _) = a {
                            *l.uses.entry(format!("{:?}", run.fight().unwrap().skills()[i].skill)).or_default() += 1.;
                        }
                        if let Act::Send(..) = a { *l.uses.entry("Beast".into()).or_default() += 1.; }
                        let Ok(ev) = run.act(a) else { break };
                        let n: i32 = ev.iter().map(|e| if let Event::Hurt(Who::Unit(_), n) = e { *n } else { 0 }).sum();
                        *if a == Act::End { &mut l.theirs } else { &mut l.yours } += n as f32;
                        l.backs += ev.iter().filter(|e| matches!(e, Event::Bare(_))).count() as f32;
                    }
                }
                if let Stage::Fight(f) = &mut run.stage && f.over.is_none() {
                    f.over = Some(Outcome::Failed);
                }
                let f = run.fight().unwrap();
                l.turns += f.turn as f32;
                l.valleys += 1.;
                l.lost += (hp - f.hero.hp) as f32;
                l.ok += (f.over == Some(Outcome::Goal)) as i32 as f32;
                let e = l.deep.entry(depth).or_default();
                *e = (e.0 + 1., e.1 + (hp - f.hero.hp) as f32, e.2 + (f.over == Some(Outcome::Dead)) as i32 as f32);
                let kind = match &f.play { Some(p) => format!("{:?}", p.scene), None if matches!(f.board.goal, Goal::Elder | Goal::Hart) => format!("{:?}", f.board.goal), _ if depth < 2 => "first".into(), _ => format!("plain {:?}", f.board.goal) };
                let e = l.kinds.entry(kind).or_default();
                for (e, x) in e.iter_mut().zip([1., (hp - f.hero.hp) as f32, (f.over == Some(Outcome::Dead)) as i32 as f32, (f.over == Some(Outcome::Goal)) as i32 as f32, f.turn as f32, (f.turn < 5) as i32 as f32, (f.turn > 8) as i32 as f32]) { *e += x }
                l.eaten += f.eaten as f32;
                let ps: Vec<_> = f.units.iter().filter(|u| !u.friend).map(|u| (u.hunter.body, u.hunter.gift, u.hunter.second)).collect();
                l.twins += (0..ps.len()).any(|i| ps[..i].contains(&ps[i])) as i32 as f32;
                run.leave();
            }
            Stage::Dusk(d) => {
                let all: Vec<_> = d.grown.iter().filter(|g| d.mothers.contains(&g.1.id)).flat_map(|g| run.fathers(g.1.id).into_iter().map(|f| (g.1.clone(), f))).collect();
                let pick = all.iter().max_by_key(|(a, b)| { let c = child(a, b, 0); (c.gift.is_some() as i32 + c.second.is_some() as i32) * 8 + c.attack() * 3 + c.max_hp() }).map(|(a, b)| (a.id, b.id));
                run.mate(pick);
                let worth = |h: &Hunter| h.attack() * 3 + h.max_hp() + 8 * h.gift.is_some() as i32 + 8 * h.second.is_some() as i32;
                if let Some(h) = run.offers().into_iter().max_by_key(worth) && run.beast.as_ref().is_none_or(|b| worth(&b.0) < worth(&h)) {
                    run.adopt(h.id, false);
                } else if let Some(h) = run.offers().last() && !run.home.full() {
                    run.adopt(h.id, true);
                }
                run.proceed()
            }
            Stage::Relic(r) => { let i = run.rng.pick(r.len()); run.choose_relic(i) }
            Stage::Boon(b) => {
                let have = |x: &Boon| run.hero.boons.iter().filter(|o| o.blood() == x.blood()).count();
                let i = (seed as usize + run.night as usize) % b.len();
                run.choose_boon((0..b.len()).max_by_key(|&k| (have(&b[k]), k == i)).unwrap())
            }
            Stage::Spoils(_) | Stage::Map(_) | Stage::Tale(_) | Stage::Meet(_) | Stage::Tinker(_) | Stage::Fire | Stage::Page(_) | Stage::Home => unreachable!(),
            Stage::End(won) => {
                let mut t = t.lock().unwrap();
                t.runs += 1.;
                t.wins += won as i32 as f32;
                t.falls += run.falls as f32;
                t.level += run.hero.level as f32;
                t.gear += run.hero.worn.iter().flatten().map(|i| i.worth()).sum::<i32>() as f32;
                t.amber += run.home.amber as f32;
                t.built += run.home.built.iter().sum::<u8>() as f32;
                t.den += run.home.den.len() as f32;
                t.trips += run.home.visits as f32;
                t.finished += run.finished as f32;
                t.spared += run.spared as f32;
                macro_rules! add { ($($f:ident)*) => { $(t.$f += l.$f;)* } }
                add!(eaten twins thr one walk first valleys turns lost ok theirs yours backs n trap1 gain1 trap2 gain2 ways tools plain safe);
                for (k, v) in l.kinds { for (e, x) in t.kinds.entry(k).or_default().iter_mut().zip(v) { *e += x } }
                for (k, v) in l.deep { let e = t.deep.entry(k).or_default(); *e = (e.0 + v.0, e.1 + v.1, e.2 + v.2); }
                for (k, v) in l.had { *t.had.entry(k).or_default() += v; }
                for (k, v) in l.uses { *t.uses.entry(k).or_default() += v; }
                for (k, v) in l.early { let e = t.early.entry(k).or_default(); *e = (e.0 + v.0, e.1 + v.1); }
                return;
            }
        }
    }
}
fn study(f: &Fight, l: &mut Tally) {
    let g = greedy(f, None);
    let all: Vec<(f32, Cand)> = ideas(f, 12, 20).into_iter().map(|c| (worth(&c, 2, 5, &[1, 1]), c)).collect();
    let top = all.iter().max_by(|a, b| a.1.v.total_cmp(&b.1.v)).unwrap();
    let far = all.iter().max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
    l.n += 1.;
    // The best-looking first action begins none of the good turns.
    let near: Vec<_> = all.iter().filter(|c| c.1.v > top.1.v - 3.).collect();
    let first = g.acts.first();
    l.trap1 += (!near.iter().any(|c| c.1.acts.first() == first) && g.v < top.1.v - 3.) as i32 as f32;
    let cap = |x: f32| (x / 3.).clamp(0., 15.);
    l.gain1 += cap(top.1.v - g.v);
    l.trap2 += (far.0 > top.0 + 3.) as i32 as f32;
    l.gain2 += cap(far.0 - top.0);
    let good: HashSet<_> = all.iter().filter(|c| c.0 > far.0 - 6.).map(|c| sig(f, &c.1)).collect();
    l.ways += good.len() as f32;
    let used = sig(f, &far.1).0;
    let kinds: HashSet<_> = used.iter().collect();
    l.tools += kinds.len() as f32;
    l.plain += used.iter().all(|&i| i == 0) as i32 as f32;
    l.safe += (far.1.then.hero.hp >= f.hero.hp) as i32 as f32;
    if f.depth == 1 {
        for (k, v) in [("trap1", (g.v < top.1.v - 3.) as i32 as f32), ("trap2", (far.0 > top.0 + 3.) as i32 as f32), ("ways", good.len() as f32), ("tools", kinds.len() as f32)] {
            let e = l.early.entry(k).or_default();
            *e = (e.0 + 1., e.1 + v);
        }
    }
}
fn draw(f: &Fight) {
    for y in 0..ROWS {
        let mut l = if y & 1 == 1 { "  ".to_string() } else { String::new() };
        for x in 0..COLS {
            let h = Hex(x, y);
            let mut c = match f.board.tile(h) { Tile::Ground => ".", Tile::Rock => "#", Tile::Water => "~", Tile::Thorn => "%", Tile::Ice => "=", Tile::Pit => "o" }.to_string();
            if f.board.sites.contains(&h) { c = "*".into(); }
            if f.hares.contains(&h) { c = "h".into(); }
            if h == f.board.gate && !matches!(f.board.goal, Goal::Alpha | Goal::Elder | Goal::Hart | Goal::Fire | Goal::Lanterns | Goal::Stones) { c = "G".into(); }
            if let Some(u) = f.unit_at(h) { let n = format!("{:?}", u.hunter.body); c = if u.friend { n[..1].to_lowercase() } else { n[..1].to_string() }; }
            if h == f.at { c = "@".into(); }
            let red = f.units.iter().any(|u| u.up() && f.marks(u).contains(&h));
            l += &if red { format!("[{c}] ") } else { format!(" {c}  ") };
        }
        println!("    {l}");
    }
}
fn tell(e: &Event, f: &Fight) -> Option<String> {
    let n = |w: &Who| match w { Who::Hero => "you".to_string(), Who::Fire => "fire".into(), Who::Unit(i) => f.unit(*i).map_or("?".into(), |u| format!("{:?}{}", u.hunter.body, if u.friend { "(yours)" } else { "" })) };
    Some(match e {
        Event::Hurt(w, x) => format!("{} -{x}", n(w)),
        Event::Bare(i) => format!("NO GUARD {}:", n(&Who::Unit(*i))),
        Event::Crack(i) => format!("{}'s guard breaks", n(&Who::Unit(*i))),
        Event::Shove(w, a, b, c) => format!("{} pushed {},{}>{},{} {c:?}", n(w), a.0, a.1, b.0, b.1),
        Event::Strike(w, ..) => format!("| {} strikes", n(w)),
        Event::Cast(w, s, ..) => format!("| {} {s:?}", n(w)),
        Event::Daze(i) => format!("{} stunned", n(&Who::Unit(*i))),
        Event::Kneel(i) => format!("{} KNEELS", n(&Who::Unit(*i))),
        Event::Leap(w, _, b) => format!("{} lands {},{}", n(w), b.0, b.1),
        Event::Walk(Who::Hero, p) => format!("you walk to {},{}", p.last()?.0, p.last()?.1),
        Event::Break(_) => "stone breaks".into(),
        Event::Lamp(..) => "lantern".into(),
        Event::Over(o) => format!("{o:?}"),
        _ => return None,
    })
}
/// Prints turns where thinking pays: `meter show <hero> <first night> <last night> <seeds> <least gain>`.
fn show(a: &[String]) {
    let class = match a[0].as_str() { "L" => Class::Lal, "B" => Class::Boran, _ => Class::Saye };
    let n = |i: usize| a[i].parse::<i32>().unwrap();
    for seed in 0..n(3) as u64 {
        let pup = std::env::var_os("K_PUP").map(|_| ([Body::Moth, Body::Fox, Body::Toad][class as usize], None));
        let mut run = Run::set_out(class, seed * 7919 + 13, vec![], pup, 0);
        let mut dice = Dice(1);
        while run.night <= n(2) {
            if steward::step(&mut run) { continue; }
            match run.stage.clone() {
                Stage::Fight(f) if f.over.is_some() || f.turn > 30 => { if f.over.is_none() { return; } run.leave() }
                Stage::Fight(f) if !f.kneeling.is_empty() => { run.act(judge(&f)).unwrap(); }
                Stage::Fight(f) => {
                    let acts = play_turn(&f, 'D', &mut dice);
                    if run.night >= n(1) && !f.alone() {
                        let g = greedy(&f, None);
                        let mut c = cand((*f).clone(), vec![]);
                        for &m in &acts { if m != Act::End && !matches!(m, Act::Finish | Act::Spare(_)) { if let Some(x) = step(&c, m) { c = x } } }
                        let kinds: HashSet<_> = sig(&f, &c).0.into_iter().collect();
                        let gain = worth(&c, 2, 5, &[4, 1]) - worth(&g, 2, 5, &[4, 1]);
                        if kinds.len() >= 2 && gain >= n(4) as f32 {
                            println!("==== {class:?} seed {seed} night {} {:?} turn {} ap {} hp {} gain {gain:.0}", run.night, f.board.goal, f.turn, f.ap, f.hero.hp);
                            draw(&f);
                            for u in f.units.iter().filter(|u| u.up()) {
                                println!("    {:?}{} L{} {:?}{:?} hp {}/{} at {},{} {} blow {:?} marks {:?} for {}", u.hunter.body, if u.friend { "(yours)" } else if u.crowned { "(ALPHA)" } else { "" }, u.hunter.level, u.hunter.gift, u.hunter.second, u.hp, u.max_hp, u.at.0, u.at.1, if u.broken > 0 { "BROKEN" } else if u.dazed { "STUNNED" } else { "" }, u.blow.map(|b| b.skill), f.marks(u).iter().map(|h| (h.0, h.1)).collect::<Vec<_>>(), u.blow.map_or(0, |b| f.force(u, b)));
                            }
                            println!("    skills {:?} rest {:?}", f.skills().iter().map(|k| (k.skill, k.rank, k.gift)).collect::<Vec<_>>(), f.rest);
                            let mut x = (*f).clone();
                            for &m in &acts {
                                let before = x.clone();
                                let Ok(ev) = x.act(m) else { break };
                                println!("  > {m:?}: {}", ev.iter().filter_map(|e| tell(e, &before)).collect::<Vec<_>>().join(", "));
                            }
                            let q = g.f.forecast();
                            println!("  (greedy {:?}: hero -{} pack {} / best: hero -{} pack {})", g.acts, f.hero.hp - q.after.hero.hp, q.after.units.iter().filter(|u| u.foe()).map(|u| u.hp).sum::<i32>(), f.hero.hp - x.hero.hp, x.units.iter().filter(|u| u.foe()).map(|u| u.hp).sum::<i32>());
                        }
                    }
                    for m in acts { if run.fight().unwrap().over.is_some() || run.act(m).is_err() { break; } }
                }
                Stage::Dusk(_) => { if let Some(h) = run.offers().into_iter().max_by_key(|h| h.level) && run.beast.is_none() { run.adopt(h.id, false); } run.proceed() }
                Stage::Relic(_) => run.choose_relic(0),
                Stage::Boon(b) => run.choose_boon(seed as usize % b.len()),
                _ => break,
            }
        }
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a[1] == "show" { return show(&a[2..]); }
    if a[1] == "scene" {
        for class in [Class::Lal, Class::Boran, Class::Saye] {
            let run = Run::first(class, 1);
            let f = run.fight().unwrap();
            println!("==== {class:?}: standing still costs {}", f.forecast().loss);
            draw(f);
            for u in &f.units { println!("    {:?} {}/{} at {:?} marks {:?}", u.hunter.body, u.hp, u.max_hp, u.at, f.marks(u)); }
            let g = greedy(f, None);
            println!("  greedy {:.0} then {:.0}: {:?} hp -{} pack {}", g.v, worth(&g, 2, 5, &[4, 1]), g.acts, f.hero.hp - g.then.hero.hp, g.then.units.iter().map(|u| u.hp).sum::<i32>());
            let mut all: Vec<_> = ideas(f, 14, 24).into_iter().map(|c| (worth(&c, 3, 5, &[1, 6, 1]), c)).collect();
            all.sort_by(|a, b| b.0.total_cmp(&a.0));
            for (k, (_, c)) in all.iter().take(4).enumerate() { println!("  -- after line {k}: {:?}", c.acts); draw(&c.f.forecast().after); }
            for (v, c) in all.iter().take(7) { println!("  {v:.0} (now {:.0}) {:?} hp -{} pack {:?}", c.v, c.acts, f.hero.hp - c.then.hero.hp, c.then.units.iter().map(|u| (u.hunter.body, u.hp, u.broken)).collect::<Vec<_>>()); }
        }
        return;
    }
    let look = a[1] == "look";
    let runs: u64 = a[1 + look as usize].parse().unwrap();
    let bots = if look { "T".into() } else { a.get(2).cloned().unwrap_or("GTD".into()) };
    let heroes = a.get(3).cloned().unwrap_or("LBS".into());
    let threads: usize = std::env::var("THREADS").ok().and_then(|v| v.parse().ok()).unwrap_or(6);
    let from: u64 = std::env::var("FROM").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    for bot in bots.chars() {
        let mut line = format!("{bot}:");
        let clock = Instant::now();
        let sum = Mutex::new(Tally::default());
        for h in heroes.chars() {
            let class = match h { 'L' => Class::Lal, 'B' => Class::Boran, _ => Class::Saye };
            let (t, seed) = (Mutex::new(Tally::default()), AtomicU64::new(0));
            std::thread::scope(|s| for _ in 0..threads {
                s.spawn(|| loop {
                    let i = seed.fetch_add(1, Ordering::Relaxed);
                    if i >= runs { break; }
                    play(class, bot, (i + from) * 7919 + 13, &t, look);
                });
            });
            let t = t.into_inner().unwrap();
            line += &format!(" {h} {:.0}%", t.wins / t.runs * 100.);
            let mut s = sum.lock().unwrap();
            macro_rules! add { ($($f:ident)*) => { $(s.$f += t.$f;)* } }
            add!(level gear amber built den trips eaten twins thr one walk first runs wins falls finished spared valleys turns lost ok theirs yours backs n trap1 gain1 trap2 gain2 ways tools plain safe);
            for (k, v) in t.kinds { for (e, x) in s.kinds.entry(k).or_default().iter_mut().zip(v) { *e += x } }
            for (k, v) in t.deep { let e = s.deep.entry(k).or_default(); *e = (e.0 + v.0, e.1 + v.1, e.2 + v.2); }
            for (k, v) in t.had { *s.had.entry(k).or_default() += v; }
            for (k, v) in t.uses { *s.uses.entry(k).or_default() += v; }
            for (k, v) in t.early { let e = s.early.entry(k).or_default(); *e = (e.0 + v.0, e.1 + v.1); }
        }
        let s = sum.into_inner().unwrap();
        println!("{line}  = {:.0}%  falls {:.1}  valleys {:.0}  goal {:.0}%  turns {:.1}  -HP/valley {:.1}  by friends {:.0}%  backs/valley {:.1}  fin/spared {:.0}/{:.0}  ({:.0}s)",
            s.wins / s.runs * 100., s.falls / s.runs, s.valleys / s.runs, s.ok / s.valleys * 100., s.turns / s.valleys, s.lost / s.valleys, s.theirs / (s.theirs + s.yours) * 100., s.backs / s.valleys, s.finished / s.runs, s.spared / s.runs, clock.elapsed().as_secs_f32());
        println!("   end: level {:.1}  gear worth {:.0}  amber {:.0}  houses {:.1}  den {:.1}  trips {:.1}", s.level / s.runs, s.gear / s.runs, s.amber / s.runs, s.built / s.runs, s.den / s.runs, s.trips / s.runs);
        print!("   by depth (-HP, falls%):");
        for (d, (n, hp, dead)) in &s.deep { print!(" {d}: -{:.0} {:.0}%", hp / n, dead / n * 100.); }
        print!("   by scene (share, -HP, falls%, goal%, turns, short%-long%):");
        for (k, [n, hp, dead, ok, turns, short, long]) in &s.kinds { print!(" {k}: {:.0}% -{:.0} {:.0}% {:.0}% {:.1} {:.0}-{:.0}", n / s.valleys * 100., hp / n, dead / n * 100., ok / n * 100., turns / n, short / n * 100., long / n * 100.); }
        let total: f32 = s.uses.values().sum();
        let ent: f32 = -s.uses.values().map(|v| v / total * (v / total).ln()).sum::<f32>();
        println!("\n   tools {:.1} effective, used when ready:{}", ent.exp(), s.uses.iter().map(|(k, v)| format!(" {k} {:.0}%", v / s.had.get(k).unwrap_or(&1.) * 100.)).collect::<String>());
        println!("   ONE one-action {:.0}% walk {:.0}% safe-firsts {:.1}  eaten/valley {:.2}  twins {:.0}%  threatened {:.0}% of turns", s.one / s.thr * 100., s.walk / s.thr * 100., s.first / s.thr, s.eaten / s.valleys, s.twins / s.valleys * 100., s.thr / s.turns * 100.);
        if look {
            println!("   LOOK n={} trap1 {:.0}% (+{:.1} HP)  trap2 {:.0}% (+{:.1} HP)  good ideas {:.1}  tools/turn {:.2}  attack-only {:.0}%  unhurt {:.0}%   first valleys: {}",
                s.n, s.trap1 / s.n * 100., s.gain1 / s.n, s.trap2 / s.n * 100., s.gain2 / s.n, s.ways / s.n, s.tools / s.n, s.plain / s.n * 100., s.safe / s.n * 100.,
                s.early.iter().map(|(k, (n, v))| format!("{k} {:.2} ", v / n)).collect::<String>());
        }
    }
}
