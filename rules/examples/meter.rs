//! Plays many expeditions with bots and prints what happened: meter [expeditions=1200] [seed=1] [band] [signs] [ruses] [kits] [folk] [worth] [trips] [k0=10 ...]
use nights_rules::{bot::*, *};
use std::collections::BTreeMap;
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
    let mut t = Log { start: run.people.clone(), ..Default::default() };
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
    (t.room, t.end) = (run.layer, run.people.clone());
    if t.won { t.left = run.people.iter().map(|p| if p.dead { 0. } else { p.hp as f32 / p.max_hp() as f32 }).sum::<f32>() / 3. }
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
/// People dealt like those who come later, and not the first three.
fn dealt(r: &mut Run) {
    let mut dice = Dice(r.dice.0 ^ 77);
    for p in &mut r.people { let (nature, flaw) = (p.nature, p.flaw); *p = Person { nature, flaw, ..Person::new(p.id, p.name, p.class, p.look, &mut dice) }; p.hp = p.max_hp() }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    for a in &args { if let Some((k, v)) = a.strip_prefix('k').and_then(|a| a.split_once('=')) && let (Ok(k), Ok(v)) = (k.parse::<usize>(), v.parse()) { knob::K[k].store(v, Relaxed) } }
    let nums: Vec<u64> = args.iter().filter_map(|v| v.parse().ok()).collect();
    let (n, seed) = (nums.first().copied().unwrap_or(1200), nums.get(1).copied().unwrap_or(1));
    let on = |w: &str| args.iter().any(|a| a == w);
    let clock = std::time::Instant::now();
    if on("band") {
        let set: fn(&mut Run) = if on("dealt") { dealt } else { |_| {} };
        for (name, bot, part) in [("careful", CAREFUL, 1), ("clumsy", CLUMSY, 1), ("planner", PLANNER, 1), ("first", Bot { style: Style::First, ..CAREFUL }, 1), ("random", Bot { picks: Picks::Random, ..CAREFUL }, 1), ("none", Bot { picks: Picks::None, ..CAREFUL }, 1)] { if on(name) { band(name, bot, n / part, seed, set, on("rooms")) } }
    }
    if on("signs") { signs(n, seed) }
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
                        let hit: Vec<u32> = ev[..end].iter().filter_map(|e| match e { Event::Hurt { id: t, by: Some(b), .. } if *b == id => Some(*t), Event::Asleep(t) => Some(*t), _ => None }).collect();
                        let deed = cast.map(|k| if let Event::Cast(_, d, _) = &ev[k] { *d } else { unreachable!() });
                        let own = matches!(&s.does, Does::Hits { hits, .. } if hits.iter().any(|&h| h < FOLK));
                        let right = match &s.does {
                            Does::Hits { hits, deed: d, .. } => deed == Some(*d) && if own { hits.iter().filter(|&&h| h < FOLK).all(|h| hit.contains(h) || matches!(d, Deed::Trick(Trick::Dust))) } else { hits.first().is_none_or(|h| hit.contains(h) || matches!(d, Deed::Trick(Trick::Dust))) },
                            Does::Comes | Does::Runs | Does::Skips => cast.is_none(),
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
    let _ = BTreeMap::<u32, u32>::new();
}
