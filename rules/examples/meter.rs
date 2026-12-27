//! Plays many expeditions with bots and prints what happened: meter [expeditions=1200] [seed=1] and any of
//! `band` with careful, clumsy, planner, first, random, none (and rooms, dealt, stake); `signs`; `possible`, `lost`, `best` for the ruses; `folk`, `marks`, `trios`, `four`, `worth`; `houses`, `winter` with careful, clumsy, planner.
use nights_rules::{bot::*, *};
use std::sync::atomic::Ordering::Relaxed;

/// What one expedition was like.
#[derive(Default, Clone)]
struct Log {
    won: bool,
    /// The layer it ended in.
    room: usize,
    /// Of every fight: its layer, rounds, orders of yours, killed, gone, lost, and what was done with a name in it.
    fights: Vec<(usize, i32, u32, u32, u32, bool, Vec<Ruse>)>,
    left: f32,
    start: Vec<Person>, end: Vec<Person>,
    picks: Vec<Pick>,
}
/// One time that parts lay on the ground.
#[derive(Clone)]
struct Pick { room: usize, offered: Vec<Part>, got: Option<(Part, Person)>, fed: bool }

fn play(bot: Bot, run: &mut Run, dice: &mut Dice) -> Log {
    let mut t = Log::default();
    let mut people = run.people.clone();
    let mut orders = 0;
    t.won = bot.expedition(run, dice, |r, ev| {
        if let Stage::Fight(f) = &r.stage {
            if !ev.is_empty() || f.over.is_none() { if let Next::You(_) = f.next() && ev.is_empty() { orders += 1 } }
            if f.over.is_some() && ev.is_empty() {
                let of = |g: fn(&&Figure) -> bool| f.units.iter().filter(|u| !u.man()).filter(g).count() as u32;
                t.fights.push((r.layer, f.round, orders, of(|u| !u.up && !u.away), of(|u| u.away), f.over == Some(false), RUSES.iter().copied().filter(|&n| f.ruses.iter().any(|x| x.0 == n)).collect()));
                orders = 0;
            }
        }
        for (old, new) in people.iter().zip(&r.people) {
            if let Some(q) = new.worn().find(|q| !old.has(*q)) && let Some(p) = t.picks.last_mut().filter(|p| p.got.is_none() && p.offered.contains(&q)) { (p.got, p.fed) = (Some((q, *old)), fed(&people, old, q)) }
        }
        people = r.people.clone();
        if let Stage::Spoils { parts, .. } = &r.stage && ev.is_empty() && t.picks.last().is_none_or(|p| p.got.is_some() || p.offered != *parts || p.room != r.layer) { t.picks.push(Pick { room: r.layer, offered: parts.clone(), got: None, fed: false }) }
    });
    (t.room, t.start, t.end) = (run.layer, run.began.clone(), run.trio().copied().collect());
    if t.won { t.left = t.end.iter().map(|p| if p.dead { 0. } else { p.hp as f32 / p.max_hp() as f32 }).sum::<f32>() / 3. }
    t
}
/// The same for many numbers at once, in their order.
fn par<T: Send>(n: u64, g: impl Fn(u64) -> T + Sync) -> Vec<T> {
    let (g, next) = (&g, &std::sync::atomic::AtomicU64::new(0));
    let wide = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut all: Vec<(u64, T)> = std::thread::scope(|s| (0..wide).map(|_| s.spawn(move || {
        let mut out = vec![];
        loop { let i = next.fetch_add(1, Relaxed); if i >= n { return out } out.push((i, g(i))) }
    })).collect::<Vec<_>>().into_iter().flat_map(|h| h.join().unwrap()).collect());
    all.sort_by_key(|x| x.0);
    all.into_iter().map(|x| x.1).collect()
}
/// First expeditions. `set` changes each before it begins.
fn firsts(bot: Bot, n: u64, seed: u64, set: impl Fn(&mut Run) + Sync) -> Vec<Log> {
    par(n, |i| {
        let seed = seed * 1_000_003 + i;
        let mut run = Run::new(seed);
        set(&mut run);
        play(bot, &mut run, &mut Dice(seed ^ 0x5eed))
    })
}
fn won<'a>(all: impl IntoIterator<Item = &'a Log>) -> (f32, usize) {
    let (mut w, mut n) = (0, 0);
    for l in all { w += l.won as usize; n += 1 }
    (100. * w as f32 / n.max(1) as f32, n)
}
/// Three people, one of each class, dealt like those who come later.
fn dealt(r: &mut Run) {
    r.people.retain(|p| p.name < 3);
    let mut dice = Dice(r.dice.0 ^ 77);
    for p in &mut r.people { let (nature, flaw) = (p.nature, p.flaw); *p = Person { nature, flaw, ..Person::new(p.id, p.name, p.class, p.look, &mut dice) }; p.hp = p.max_hp() }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let nums: Vec<u64> = args.iter().filter_map(|v| v.parse().ok()).collect();
    let (n, seed) = (nums.first().copied().unwrap_or(1200), nums.get(1).copied().unwrap_or(1));
    let on = |w: &str| args.iter().any(|a| a == w);
    let clock = std::time::Instant::now();
    if on("band") {
        let set: fn(&mut Run) = if on("dealt") { dealt } else if on("stake") { |r| r.houses = vec![House::Forge] } else { |_| {} };
        for (name, bot, part) in [("careful", CAREFUL, 1), ("clumsy", CLUMSY, 1), ("planner", PLANNER, 1), ("plain", PLAIN, 1), ("first", Bot { style: Style::First, ..CAREFUL }, 1), ("random", Bot { picks: Picks::Random, ..CAREFUL }, 1), ("none", Bot { picks: Picks::None, ..CAREFUL }, 1)] { if on(name) { band(name, bot, n / part, seed, set, on("rooms")) } }
    }
    if on("signs") { signs(n, seed) }
    if on("possible") { possible(n, seed) }
    if on("lost") { lost(n, seed) }
    if on("best") { best(n, seed) }
    if on("folk") { folk(n, seed) }
    if on("marks") { marks(n, seed) }
    if on("trios") { trios(n, seed) }
    if on("worth") { worth(n, seed) }
    if on("four") { four(n, seed) }
    if on("houses") { houses(n, seed) }
    if on("winter") { for (name, bot) in [("careful", CAREFUL), ("clumsy", CLUMSY), ("planner", PLANNER)] { if on(name) { winter(name, bot, n, seed) } } }
    println!("({:.0} s)", clock.elapsed().as_secs_f32());
}
fn band(name: &str, bot: Bot, n: u64, seed: u64, set: fn(&mut Run), rooms: bool) {
    let clock = std::time::Instant::now();
    let all = firsts(bot, n, seed, set);
    let w = won(&all).0;
    let fights: Vec<_> = all.iter().flat_map(|l| &l.fights).collect();
    let k = fights.len() as f32;
    let sum = |g: &dyn Fn(&(usize, i32, u32, u32, u32, bool, Vec<Ruse>)) -> f32| fights.iter().map(|f| g(f)).sum::<f32>();
    println!("{name:8} won {w:4.1} ±{:.1}%  fights {:.1}, rounds {:.1}, orders {:.1} a fight, {:.0} an expedition, {:.1} a kill, gone {:.2} a fight, parts {:.1}, dead {:.2}  ({:.0} s, n {n})", (w * (100. - w) / n as f32).sqrt(), k / n as f32, sum(&|f| f.1 as f32) / k,
        sum(&|f| f.2 as f32) / k, sum(&|f| f.2 as f32) / n as f32, sum(&|f| f.2 as f32) / sum(&|f| f.3 as f32), sum(&|f| f.4 as f32) / k, all.iter().map(|l| l.end.iter().map(|p| p.worn().count()).sum::<usize>()).sum::<usize>() as f32 / n as f32, all.iter().map(|l| l.end.iter().filter(|p| p.dead).count()).sum::<usize>() as f32 / n as f32, clock.elapsed().as_secs_f32());
    println!("         {}", RUSES.iter().map(|r| format!("{} {:.0}", r.name(), 100. * fights.iter().filter(|f| f.6.contains(r)).count() as f32 / k)).collect::<Vec<_>>().join(", "));
    if !rooms { return }
    for r in 0..LAYERS {
        let v: Vec<_> = fights.iter().filter(|f| f.0 == r).collect();
        if v.is_empty() { continue }
        let m = |g: &dyn Fn(&(usize, i32, u32, u32, u32, bool, Vec<Ruse>)) -> f32| v.iter().map(|f| g(f)).sum::<f32>() / v.len() as f32;
        println!("    room {r}: rounds {:.1} ({:.0}% within 3 to 6), orders {:.1}, killed {:.1}, gone {:.1}, lost {:.1}%", m(&|f| f.1 as f32), 100. * m(&|f| (3..=6).contains(&f.1) as i32 as f32), m(&|f| f.2 as f32), m(&|f| f.3 as f32), m(&|f| f.4 as f32), 100. * m(&|f| f.5 as i32 as f32));
    }
}
/// Whether what every sign says when the last of yours has acted is what then happens.
fn signs(n: u64, seed: u64) {
    let rows = par(n, |i| {
        let seed = seed * 1_000_003 + i;
        let mut run = Run::new(seed);
        // All signs, those that came true; with a target; on its own kind.
        let mut c = [0u32; 6];
        let mut said: Vec<Sign> = vec![];
        let mut last: Option<Fight> = None;
        CAREFUL.expedition(&mut run, &mut Dice(seed ^ 0x5eed), |r, ev| {
            let Stage::Fight(f) = &r.stage else { last = None; return };
            if !ev.is_empty() && let Some(was) = last.take() && let Next::Other(id) = was.next() {
                if said.is_empty() { said = was.signs() }
                if !said.is_empty() {
                    // Who begins its turn without having one is not asked again: it is told in the events of whoever came before.
                    while !said.is_empty() && said[0].id != id { said.remove(0); }
                    if !said.is_empty() {
                        let s = said.remove(0);
                        let cast = ev.iter().position(|e| matches!(e, Event::Cast(x, ..) if *x == id));
                        let end = ev.iter().position(|e| matches!(e, Event::Turn(_) | Event::Round(_))).unwrap_or(ev.len());
                        let hit: Vec<u32> = ev[..end].iter().filter_map(|e| match e { Event::Hurt { id: t, by: Some(b), .. } if *b == id => Some(*t), Event::Asleep(t) | Event::Shove(t, ..) => Some(*t), _ => None }).collect();
                        let deed = cast.map(|k| if let Event::Cast(_, d, _) = &ev[k] { *d } else { unreachable!() });
                        let own = matches!(&s.does, Does::Hits { hits, .. } if hits.iter().any(|&h| h < FOLK));
                        let right = match &s.does {
                            Does::Hits { hits, deed: d, .. } => deed == Some(*d) && if own { hits.iter().filter(|&&h| h < FOLK).all(|h| hit.contains(h) || matches!(d, Deed::Trick(Trick::Dust))) } else { hits.first().is_none_or(|h| hit.contains(h) || matches!(d, Deed::Trick(Trick::Dust))) },
                            Does::Comes | Does::Runs | Does::Skips | Does::Falls => cast.is_none(),
                            Does::Half => true,
                        };
                        let aims = matches!(s.does, Does::Hits { .. });
                        c[0] += 1; c[1] += right as u32; c[2] += aims as u32; c[3] += (aims && right) as u32; c[4] += own as u32; c[5] += (own && right) as u32;
                    }
                }
            }
            if let Next::You(_) = f.next() { said.clear() }
            last = Some((**f).clone());
        });
        c
    });
    let t = rows.iter().fold([0u32; 6], |mut a, c| { for i in 0..6 { a[i] += c[i] } a });
    println!("signs {}: true {:.1}%.  That hit somebody {}: true {:.1}%.  On its own kind {} ({:.0}%): true {:.1}%", t[0], 100. * t[1] as f32 / t[0] as f32, t[2], 100. * t[3] as f32 / t[2] as f32, t[4], 100. * t[4] as f32 / t[2] as f32, 100. * t[5] as f32 / t[4].max(1) as f32);
}

/// Whether somebody among them can do their part of it. What the beasts do themselves needs nobody.
fn fit(r: Ruse, f: &Fight) -> bool {
    use Skill::*;
    let has = |all: &[Skill]| f.units.iter().filter_map(|u| u.person()).any(|p| p.skills.iter().flatten().any(|s| all.contains(s)));
    let moves = has(&[Hammer, Heave, Stomp, Drag, RopeArrow, Switch]);
    match r {
        Ruse::Landslide | Ruse::Undertow => moves,
        Ruse::Domino => has(&[Hammer, Heave, Stomp]),
        Ruse::Pyre => moves && has(&[Blaze]),
        Ruse::Sleepwalk => moves && has(&[Dust]),
        Ruse::SittingDuck => has(&[Pin, Switch]),
        Ruse::Ambush => has(&[Watch]),
        _ => true,
    }
}
/// Plays one fight to its end. How good the end is: nothing if lost, else half for winning and half for the HP that are left.
fn fight(bot: Bot, f: &Fight, seed: u64, stop: Option<Ruse>) -> (Fight, f32) {
    let (mut f, mut dice) = (f.clone(), Dice(seed));
    f.reseed(seed ^ 0xd1ce);
    loop {
        match f.next() {
            Next::Over(won) => {
                let (n, hp) = f.units.iter().filter(|u| u.man()).fold((0., 0.), |a, u| (a.0 + 1., a.1 + if u.up { u.hp as f32 / u.max as f32 } else { 0. }));
                return (f, if won { 0.5 + 0.5 * hp / n } else { 0. });
            }
            Next::Place => { bot.settle(&mut f, &mut dice); f.open(); }
            Next::Other(_) => { f.step(); }
            Next::You(_) => { let (id, a) = bot.order(&f, &mut dice); f.pick(id); f.act(a).unwrap(); }
        }
        if stop.is_some_and(|r| f.ruses.iter().any(|x| x.0 == r)) { return (f, 0.) }
    }
}
/// One fight out of an expedition of a careful hand, from this layer on, as it was before anybody was placed. Every other one with people who can do other things.
fn some_fight(seed: u64, from: usize) -> Option<Fight> {
    let mut run = Run::new(seed);
    if seed % 2 == 0 { dealt(&mut run) }
    let mut all: Vec<Fight> = vec![];
    CAREFUL.expedition(&mut run, &mut Dice(seed ^ 0x5eed), |r, _| if let Stage::Fight(f) = &r.stage && f.next() == Next::Place && r.layer >= from { all.push((**f).clone()) });
    if all.is_empty() { return None }
    Some(all.swap_remove(Dice(seed ^ 3).pick(all.len())))
}
/// One that knows this ruse and no other, and may lose so much for it.
fn hunter(r: Ruse, much: f32) -> Bot { Bot { hunts: Some((r, much)), ..PLAIN } }
/// In how many of a hundred fights somebody who goes for it does it, and how often it happens to a hand that thinks a round ahead and doesn't know the name.
fn possible(n: u64, seed: u64) {
    let rows = par(n, |i| some_fight(seed * 1_000_003 + i, 0).map(|f| {
        let did = |f: &Fight, r: Ruse| f.ruses.iter().any(|x| x.0 == r);
        let plain = fight(CAREFUL, &f, i, None).0;
        let plan = fight(PLANNER, &f, i, None).0;
        RUSES.iter().map(|&r| fit(r, &f).then(|| { let g = fight(hunter(r, 8.), &f, i, Some(r)).0; (did(&g, r) && g.round <= 2, did(&g, r), did(&plan, r), did(&plain, r)) })).collect::<Vec<_>>()
    })).into_iter().flatten().collect::<Vec<_>>();
    println!("{} fights.      with the right people: done within 2 rounds, done at all; used by the planner, by the best click", rows.len());
    for (k, r) in RUSES.iter().enumerate() {
        let v: Vec<_> = rows.iter().filter_map(|x| x[k]).collect();
        let m = |g: &dyn Fn(&(bool, bool, bool, bool)) -> bool| 100. * v.iter().filter(|x| g(x)).count() as f32 / v.len().max(1) as f32;
        println!("{:12} {:4} fights   {:5.1}% {:5.1}%   {:5.1}% {:5.1}%", r.name(), v.len(), m(&|x| x.0), m(&|x| x.1), m(&|x| x.2), m(&|x| x.3));
    }
}
/// The same fight, with stronger beasts if need be, until plain play has lost it twice.
fn lost_one(f: &Fight) -> Option<Fight> {
    let mut f = f.clone();
    for _ in 0..12 {
        if (0..2).all(|k| fight(PLAIN, &f, k + 50, None).1 == 0.) { return Some(f) }
        for u in f.units.iter_mut().filter(|u| !u.man()) { (u.hp, u.max) = (u.hp + 6, u.max + 6) }
    }
    None
}
/// Fights that plain play has lost twice, played again with other dice: by the same hand, by a careful one, by a planner, and, where it can be done, by one that knows one trick.
fn lost(n: u64, seed: u64) {
    const TRIES: u64 = 4;
    let rows = par(n, |i| some_fight(seed * 1_000_003 + i, 1).and_then(|f| lost_one(&f)).map(|f| {
        let wins = |b: Bot| (0..TRIES).filter(|k| fight(b, &f, k + 10, None).1 > 0.).count() as f32 / TRIES as f32;
        (wins(PLAIN), wins(CAREFUL), wins(PLANNER), RUSES.iter().map(|&r| (fit(r, &f) && fight(hunter(r, 8.), &f, i + 99, Some(r)).0.ruses.iter().any(|x| x.0 == r)).then(|| wins(hunter(r, 0.)))).collect::<Vec<_>>())
    })).into_iter().flatten().collect::<Vec<_>>();
    let mean = |v: &[f32]| 100. * v.iter().sum::<f32>() / v.len().max(1) as f32;
    let base = |v: &dyn Fn(&(f32, f32, f32, Vec<Option<f32>>)) -> f32| mean(&rows.iter().map(v).collect::<Vec<_>>());
    println!("{} fights lost twice by plain play. Again: {:.1}% won, by the best click {:.1}%, by the planner {:.1}%", rows.len(), base(&|x| x.0), base(&|x| x.1), base(&|x| x.2));
    for (k, r) in RUSES.iter().enumerate() {
        let v: Vec<_> = rows.iter().filter_map(|x| x.3[k].map(|y| (y, x.0))).collect();
        let d: Vec<f32> = v.iter().map(|x| x.0 - x.1).collect();
        let (m, k2) = (mean(&d), d.len().max(1) as f32);
        let sd = (d.iter().map(|x| (100. * x - m).powi(2)).sum::<f32>() / k2).sqrt() / k2.sqrt();
        println!("{:12} {:4} where it can be done: plain play wins {:5.1}%, with it {:5.1}%: {m:+5.1} ±{sd:.1}", r.name(), v.len(), mean(&v.iter().map(|x| x.1).collect::<Vec<_>>()), mean(&v.iter().map(|x| x.0).collect::<Vec<_>>()));
    }
}
/// Who does best in a fight, among those who know one trick each and one who knows none.
fn best(n: u64, seed: u64) {
    let rows = par(n, |i| some_fight(seed * 1_000_003 + i, 0).map(|f| {
        let score = |b: Bot| (0..3).map(|k| fight(b, &f, k + 10, None).1).sum::<f32>();
        let mut all = vec![score(PLAIN)];
        all.extend(RUSES.iter().map(|&r| if fit(r, &f) { score(hunter(r, 0.)) } else { 0. }));
        all
    })).into_iter().flatten().collect::<Vec<_>>();
    let mut top = [0f32; 13];
    for x in &rows { let m = x.iter().copied().fold(0., f32::max); let t: Vec<usize> = (0..13).filter(|&k| x[k] >= m - 0.001).collect(); for k in &t { top[*k] += 1. / t.len() as f32 } }
    println!("{} fights, the best end: no trick {:.0}%, {}", rows.len(), 100. * top[0] / rows.len() as f32, RUSES.iter().zip(&top[1..]).map(|(r, t)| format!("{} {:.0}", r.name(), 100. * t / rows.len() as f32)).collect::<Vec<_>>().join(", "));
    println!("   mean score {}", (0..13).map(|k| format!("{:.2}", rows.iter().map(|x| x[k]).sum::<f32>() / 3. / rows.len() as f32)).collect::<Vec<_>>().join(" "));
}
/// What somebody was born with or can do: how much more often a party wins that has it.
fn folk(n: u64, seed: u64) {
    let all = firsts(CAREFUL, n, seed, |r| { dealt(r); let mut d = Dice(r.dice.0 ^ 5); for p in &mut r.people { if d.pick(3) == 0 { p.mark = Some(QUIRKS[d.pick(6)]) } } });
    println!("{:.1}% won", won(&all).0);
    let row = |name: &str, f: &dyn Fn(&Person) -> bool| {
        let (a, k) = won(all.iter().filter(|l| l.start.iter().any(f)));
        let (b, m) = won(all.iter().filter(|l| !l.start.iter().any(f)));
        (a - b, name.to_string(), 50. * (1. / k.max(1) as f32 + 1. / m.max(1) as f32).sqrt())
    };
    for mut t in [SKILLS.iter().map(|&s| row(s.name(), &|p| p.skills.contains(&Some(s)))).collect::<Vec<_>>(), NATURES.iter().map(|&s| row(s.name(), &|p| p.nature == s)).collect(), QUIRKS.iter().map(|&s| row(s.name(), &|p| p.is(s))).collect()] {
        t.retain(|x| x.0.is_finite() && x.2 < 20.);
        t.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("  {}", t.iter().map(|x| format!("{} {:+.1} ±{:.1}", x.1, x.0, x.2)).collect::<Vec<_>>().join(", "));
    }
}
/// Each mark on Bram, who hammers, heaves and stomps, against the same three without one.
fn marks(n: u64, seed: u64) {
    let with = |m: Option<Quirk>| won(&firsts(CAREFUL, n, seed, |r| { r.people.retain(|p| p.name < 3); r.people[1].mark = m })).0;
    let plain = with(None);
    println!("  Bram without a mark {plain:.1}%, {} (±{:.1})", QUIRKS[..6].iter().map(|&q| format!("{} {:+.1}", q.name(), with(Some(q)) - plain)).collect::<Vec<_>>().join(", "), 70. / (n as f32).sqrt());
}
/// Every three of the classes, with skills dealt at random.
fn trios(n: u64, seed: u64) {
    for a in 0..3 { for b in a..3 { for c in b..3 {
        let all = firsts(CAREFUL, n, seed, |r| {
            r.people.truncate(3);
            let mut dice = Dice(r.dice.0 ^ 77);
            for (p, k) in r.people.iter_mut().zip([a, b, c]) { let (nature, flaw) = (p.nature, p.flaw); *p = Person { nature, flaw, ..Person::new(p.id, p.name, CLASSES[k], p.look, &mut dice) }; p.hp = p.max_hp() }
        });
        println!("  {:24} won {:4.1}%", [a, b, c].map(|k| CLASSES[k].name()).join(" "), won(&all).0);
    } } }
}
/// The four of the first evening, one of them left at home.
fn four(n: u64, seed: u64) {
    for out in 0..4 {
        let all = firsts(CAREFUL, n, seed, |r| r.people.retain(|p| p.name != out));
        println!("  {:24} won {:4.1}%", PEOPLE[..4].iter().enumerate().filter(|w| w.0 != out as usize).map(|w| *w.1).collect::<Vec<_>>().join(" "), won(&all).0);
    }
}
/// Whole winters: every expedition, and the last page. `home` changes every evening before the hand looks at it.
fn winters(bot: Bot, n: u64, seed: u64, home: impl Fn(&mut Run, &mut Dice) + Sync) -> Vec<(Vec<(Log, Run)>, Run)> {
    par(n, |i| {
        let seed = seed * 1_000_003 + i;
        let (mut run, mut dice) = (Run::new(seed), Dice(seed ^ 0x5eed));
        let mut all = vec![];
        while !matches!(run.stage, Stage::Spring(_)) {
            home(&mut run, &mut dice);
            let was = run.clone();
            all.push((play(bot, &mut run, &mut dice), was));
            while !matches!(run.stage, Stage::Home | Stage::Spring(_)) { run.wake() }
        }
        (all, run)
    })
}
fn mean(all: impl Iterator<Item = f32>) -> f32 {
    let (s, n) = all.fold((0., 0.), |a, x| (a.0 + x, a.1 + 1.));
    s / f32::max(n, 1.)
}
fn winter(name: &str, bot: Bot, n: u64, seed: u64) {
    let all = winters(bot, n, seed, |_, _| {});
    let end = |f: &dyn Fn(&Run) -> f32| mean(all.iter().map(|w| f(&w.1)));
    let spring = 100. * end(&|r| matches!(r.stage, Stage::Spring(true)) as i32 as f32);
    println!("{name}: {n} winters, {spring:.1} ±{:.1}% won. Elders fallen {:.1}, graves {:.1}, houses standing at the end {:.1}, tricks found {:.1}, beasts left {:.1}", (spring * (100. - spring) / n as f32).sqrt(), end(&|r| r.fallen.len() as f32), end(&|r| r.graves.len() as f32), end(&|r| r.houses.len() as f32), end(&|r| r.ruses.len() as f32), end(&|r| r.herd.len() as f32));
    println!("  houses standing: {}", (0..=4).map(|k| format!("{k}: {:.0}%", 100. * end(&|r| (r.houses.len() == k) as i32 as f32))).collect::<Vec<_>>().join(", "));
    for k in 0..TRIPS as usize {
        let of = |f: &dyn Fn(&Log, &Run) -> f32| mean(all.iter().map(|w| f(&w.0[k].0, &w.0[k].1)));
        let ways = |r: &Run| GIFTS.iter().map(|&g| r.herd.iter().filter(|b| b.gift == Some(g)).count()).max().unwrap() as f32 / r.herd.len() as f32;
        let fights: Vec<_> = all.iter().flat_map(|w| &w.0[k].0.fights).collect();
        println!("  {}: won {:4.1}%, before the den {:4.1}%, rounds {:.1}, orders {:.0}, gone {:.2}   home: {:.1} people, {:.1} parts on each, wounded {:.2}, marked {:.1}, second names {:.1}, houses {:.1}, most common answer {:.0}% of the wood", k + 1,
            100. * of(&|l, _| l.won as i32 as f32), 100. * of(&|l, _| (l.room < LAYERS - 1) as i32 as f32), mean(fights.iter().map(|f| f.1 as f32)), of(&|l, _| l.fights.iter().map(|f| f.2 as f32).sum()), of(&|l, _| l.fights.iter().map(|f| f.4 as f32).sum()), of(&|_, r| r.people.len() as f32),
            of(&|_, r| mean(r.people.iter().map(|p| p.worn().count() as f32))), of(&|_, r| r.people.iter().filter(|p| p.wound.is_some()).count() as f32), of(&|_, r| r.people.iter().filter(|p| p.mark.is_some()).count() as f32), of(&|_, r| r.people.iter().filter(|p| p.second().is_some()).count() as f32), of(&|_, r| r.houses.len() as f32), 100. * of(&|_, r| ways(r)));
    }
}
/// What each house is worth: winters in which it stands all the time, against winters without any. A Tower is worth something only to a hand that looks:
/// one that tries out room one and the doors with every three, against one that tries the same three on rooms it made up.
fn houses(n: u64, seed: u64) {
    let keep = |r: &mut Run, h: Option<House>| {
        let Some(h) = h else { (r.houses, r.mend) = (vec![], 0); return };
        if !r.stands(h) { r.mend = 1; r.mend(h); }
        // Twice, so that one is left when a lost expedition takes one.
        (r.houses, r.mend) = (vec![h, h], 0);
    };
    let tries = |r: &mut Run, dice: &mut Dice, sees: bool| {
        let mut known = r.clone();
        if !sees {
            let other = Run::new(dice.draw());
            let mut ids: Vec<u32> = r.herd.iter().filter(|b| b.id != r.elder).map(|b| b.id).collect();
            dice.shuffle(&mut ids);
            known.rooms = other.rooms;
            for (d, pack) in known.rooms.iter_mut().flatten().filter(|d| d.board.is_some()).zip(ids.chunks(PACK)) { d.room = Room::Beasts(pack.to_vec()) }
        }
        let who: Vec<u32> = r.people.iter().map(|p| p.id).collect();
        let hand = Bot { places: 0, ..CAREFUL };
        let mut best = (-1., vec![]);
        for bits in (0u32..1 << who.len()).filter(|b| b.count_ones() == 3) {
            let party: Vec<u32> = (0..who.len()).filter(|k| bits >> k & 1 == 1).map(|k| who[k]).collect();
            let hp = mean((0..2).map(|_| {
                let mut g = known.clone();
                (g.party, g.dice) = (party.clone(), Dice(dice.draw()));
                while g.layer < CAMP && hand.goes_on(&mut g, dice, |_, _| {}).is_none() {}
                g.trio().map(|p| if p.dead { 0. } else { p.hp as f32 / p.max_hp() as f32 }).sum::<f32>() - 0.3 * g.fled as f32
            }));
            if hp > best.0 { best = (hp, party) }
        }
        r.party = best.1;
    };
    let line = |name: &str, all: Vec<(Vec<(Log, Run)>, Run)>| {
        let w = |k: usize| won(all.iter().map(|w| &w.0[k].0)).0;
        println!("  {name:16} {:4.1}% of all expeditions, by expedition {}", (0..8).map(w).sum::<f32>() / 8., (0..8).map(|k| format!("{:.0}", w(k))).collect::<Vec<_>>().join(" "));
    };
    line("no house", winters(CAREFUL, n, seed, |r, _| keep(r, None)));
    for h in [House::Den, House::Market, House::Forge] { line(h.name(), winters(CAREFUL, n, seed, |r, _| keep(r, Some(h)))) }
    line("tries, blind", winters(CAREFUL, n, seed, |r, d| { keep(r, None); tries(r, d, false) }));
    line("Den, tries", winters(CAREFUL, n, seed, |r, d| { keep(r, Some(House::Den)); tries(r, d, false) }));
    line("Tower, tries", winters(CAREFUL, n, seed, |r, d| { keep(r, Some(House::Tower)); tries(r, d, true) }));
}
/// What a part is worth on each class. Hands that take any part and sew it onto anybody are an honest trial: every part they took is weighed against all others they took in the same room.
fn worth(n: u64, seed: u64) {
    let all = firsts(Bot { picks: Picks::Random, ..CAREFUL }, n, seed, |_| {});
    let good = |l: &Log| if l.won { 0.75 + 0.25 * l.left } else { 0. };
    let mut mean = [(0f32, 0f32); LAYERS];
    for l in &all { for p in l.picks.iter().filter(|p| p.got.is_some()) { mean[p.room].0 += good(l); mean[p.room].1 += 1. } }
    let mut sum = [[(0f32, 0f32); 36]; 3];
    let mut fed = [[(0f32, 0f32); 2]; 36];
    for l in &all { for p in &l.picks { if let Some((q, who)) = p.got { for s in [&mut sum[who.class as usize][q.number()], &mut fed[q.number()][p.fed as usize]] { s.0 += good(l) - mean[p.room].0 / mean[p.room].1; s.1 += 1. } } } }
    println!("{:15} {:>7} {:>7} {:>7}   {:>7} {:>7}   (points of winning, about {:.1} either way)", "", "Archer", "Warden", "Witch", "alone", "fed", 100. * 0.42 / sum[0][0].1.max(1.).sqrt());
    let of = |x: (f32, f32)| if x.1 < 60. { "      -".into() } else { format!("{:+7.1}", 100. * x.0 / x.1) };
    for q in Part::all() { println!("{:15} {}   {}   {}", q.name(), [0, 1, 2].map(|c| of(sum[c][q.number()])).join(" "), fed[q.number()].map(of).join(" "), q.text()) }
    // How much more the parts of one kind are worth when they are fed: the difference in each, weighed by what is known about it.
    let more: Vec<f32> = TIES.iter().map(|t| {
        let (sum, all) = Part::all().filter(|q| q.wants() == Some(*t)).map(|q| fed[q.number()]).filter(|f| f[0].1 > 0. && f[1].1 > 0.).map(|[(a, n), (b, m)]| { let w = n * m / (n + m); ((b / m - a / n) * w, w) }).fold((0., 0.), |a, x| (a.0 + x.0, a.1 + x.1));
        if all > 0. { 100. * sum / all } else { 0. }
    }).collect();
    println!("pub const FED: [f32; {}] = [{}];", TIES.len(), more.iter().map(|m| format!("{m:.1}")).collect::<Vec<_>>().join(", "));
    println!("pub const PARTS: [[f32; 36]; 3] = [");
    for c in 0..3 { println!("    [{}],", Part::all().map(|p| (p.number(), p)).map(|(q, p)| format!("{:.1}", 100. * sum[c][q].0 / sum[c][q].1.max(1.) - p.wants().map_or(0., |t| more[t as usize] * fed[q][1].1 / (fed[q][0].1 + fed[q][1].1).max(1.)))).collect::<Vec<_>>().join(", ")) }
    println!("];");
}
