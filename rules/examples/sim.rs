//! Plays whole descents with bots that each believe in something. cargo run --release --example sim [runs] [only]
//! `sim dump <seed> <dir>` writes a save for every stage of one descent instead, to look at in the game.
#[path = "../tests/common/steward.rs"]
mod steward;
use nights_rules::*;
use std::{collections::BTreeMap, sync::Mutex, time::Instant};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Way {
    /// Goal only, never attacks.
    Rush,
    /// Fights and runs like Think, but never looks at the red hexes.
    Blind,
    /// Kills everyone first, finishes them all.
    Butcher,
    /// Fights well but spares everyone it beats.
    Mercy,
    /// Wants what Think wants, but takes one step at a time and often settles for the second best.
    Hasty,
    /// Looks at the forecast, learns two skills early, finishes the rest.
    Think,
}
fn score(f: &Fight, w: Way) -> f32 {
    let mut fc = f.forecast();
    if w == Way::Blind && f.over.is_none() {
        (fc.after, fc.loss, fc.fire_loss) = (f.clone(), 0, 0);
    }
    let a = &fc.after;
    let mut s = a.hero.hp as f32 * 3. + a.block as f32;
    match a.over {
        Some(Outcome::Dead) => return -9000. - f.units.iter().map(|u| u.hp).sum::<i32>() as f32,
        Some(Outcome::Goal) => s += if w == Way::Butcher && a.units.iter().any(|u| u.foe()) { 0. } else { 400. },
        Some(Outcome::Failed) => s -= 60.,
        None => {}
    }
    s += a.units.iter().filter(|u| u.friend).map(|u| u.hp as f32 / u.max_hp as f32 * 14. + 10.).sum::<f32>();
    let foes: f32 = a.units.iter().filter(|u| u.foe()).map(|u| (u.hp - u.rot * 2).max(1) as f32 / u.max_hp as f32 * 20. + 14. - 4. * u.dazed as i32 as f32).sum();
    s -= foes * match w { Way::Rush => 0., Way::Butcher | Way::Mercy => 2., Way::Think | Way::Blind | Way::Hasty => 1.4 };
    if let Some(t) = a.next_site() && a.over.is_none() {
        let d = a.board.flood(t, false, |_| false, |_| false).steps(a.at).unwrap_or(20) as f32;
        let left = match a.board.goal {
            Goal::Seed | Goal::Cage => 14. * !a.carrying as i32 as f32,
            Goal::Lanterns | Goal::Stones => 9. * a.lit.iter().filter(|l| !**l).count() as f32,
            _ => 0.,
        };
        // A stone wants you beside it, and red hexes over it.
        let d = if a.board.goal == Goal::Stones { (d - 1.).max(0.) * 0.5 } else { d };
        let left = left + if a.board.goal == Goal::Flight { d } else { 0. };
        s -= (d + left) * match w { Way::Rush => 6., Way::Butcher | Way::Mercy => 0.4, Way::Think | Way::Blind | Way::Hasty => 1.2 + a.turn as f32 * 0.25 };
    }
    s += a.looted as f32 * 12. + f.hero.xp as f32 * 1.5 + f.hero.learned.iter().map(|l| (1. + l.gifts() as f32) * 4.).sum::<f32>() - a.drain as f32 * 2. - a.poison as f32 * 3.;
    s - fc.fire_loss as f32 * 1.5
}
fn judge(f: &Fight, w: Way) -> Act {
    let u = f.unit(f.kneeling[0]).unwrap();
    let l = &f.hero.learned;
    let weak = (0..l.len()).min_by_key(|&i| l[i].gifts()).unwrap_or(0);
    let learn = f.lesson(&u.hunter).is_some_and(|k| l.len() < f.hero.slots() || l.iter().any(|o| o.skill == k.skill) || l[weak].gifts() < k.gifts());
    if let Some(t) = AIM.get() && u.hunter.body != Body::Hart {
        let best = f.units.iter().map(|u| &u.hunter).chain(&f.spared).map(|h| near(h, t)).max().unwrap_or(0);
        let source = t.1.contains(&u.hunter.body.gift());
        return if near(&u.hunter, t) > 0 && near(&u.hunter, t) >= best || source { Act::Spare(if learn { weak } else { KEEP }) } else { Act::Finish };
    }
    match w {
        // SPARE=1 lets the careless one spare everybody, FINISH=1 nobody.
        _ if std::env::var_os("SPARE").is_some() => Act::Spare(weak),
        _ if std::env::var_os("FINISH").is_some() => Act::Finish,
        Way::Mercy => Act::Spare(weak),
        // KEEP=1: one spared in every valley, so the next child is yours to choose.
        _ if std::env::var_os("KEEP").is_some() && f.spared.is_empty() && u.hunter.body != Body::Hart => Act::Spare(if learn { weak } else { KEEP }),
        _ if std::env::var_os("KEEP").is_some() => Act::Finish,
        Way::Think | Way::Blind | Way::Hasty if learn && u.hunter.body != Body::Hart => Act::Spare(weak),
        _ => Act::Finish,
    }
}
fn aim(seed: u64) -> (Body, [Gift; 2]) {
    let mut d = Dice(seed ^ 77);
    let body = BODIES[d.pick(5)];
    let mut g: Vec<Gift> = GIFTS[..5].iter().copied().filter(|&g| g != body.gift()).collect();
    d.shuffle(&mut g);
    (body, [g[0], g[1]])
}
fn near(h: &Hunter, t: (Body, [Gift; 2])) -> i32 {
    if h.body != t.0 { 0 } else { 1 + t.1.iter().filter(|&&g| h.has(g)).count() as i32 }
}
thread_local!(static AIM: std::cell::Cell<Option<(Body, [Gift; 2])>> = const { std::cell::Cell::new(None) });
fn turn(f: &Fight, w: Way, uses: &mut BTreeMap<String, u32>) -> Vec<Act> {
    // First of all the beast gets off the hexes the goal needs.
    let mut g = f.clone();
    let mut first = vec![];
    if let Some(u) = f.next_site().and_then(|s| f.unit_at(s)).filter(|u| u.friend)
        && let Some(&h) = f.sends(u.id()).iter().find(|&&h| h != u.at)
        && g.act(Act::Send(u.id(), h)).is_ok()
    {
        first.push(Act::Send(u.id(), h));
    }
    let f = &g;
    let mut best = (score(f, w), first.clone());
    let mut beam = vec![(best.0, f.clone(), first.clone())];
    let mut dice = Dice(f.turn as u64 * 977 + f.hero.hp as u64 * 31 + f.at.idx() as u64);
    for _ in 0..5 {
        let mut next = vec![];
        for (_, g, acts) in &beam {
            let mut moves: Vec<Act> = g.reach().into_iter().map(|(h, _)| Act::Walk(h)).collect();
            if matches!(acts.last(), Some(Act::Walk(_))) {
                moves.clear();
            }
            {
                for i in (0..g.skills().len()).filter(|&i| g.ready(i) && (w != Way::Rush || i == 1)) {
                    moves.extend(g.targets(i).into_iter().map(|t| Act::Use(i, t)));
                }
            }
            for m in moves {
                let mut n = g.clone();
                if n.act(m).is_err() {
                    continue;
                }
                let mut a = acts.clone();
                a.push(m);
                while !n.kneeling.is_empty() && n.over.is_none() {
                    let j = judge(&n, w);
                    n.act(j).unwrap();
                    a.push(j);
                }
                let v = if n.over == Some(Outcome::Dead) { -99999. } else if n.over.is_some() { score(&n, w) + 5. } else { score(&n, w) };
                next.push((v, n, a));
            }
        }
        next.sort_by(|a, b| b.0.total_cmp(&a.0));
        if w == Way::Hasty {
            let n = [0, 0, 1, 2][dice.pick(4)];
            next.drain(..n.min(next.len()));
            next.truncate(1);
        }
        next.truncate(4);
        let Some(top) = next.first() else { break };
        if top.0 > best.0 + 0.01 {
            best = (top.0, top.2.clone());
        }
        beam = next.into_iter().filter(|n| n.1.over.is_none()).collect();
    }
    // The beast goes last, wherever that helps most.
    let mut g = f.clone();
    for &a in &best.1[first.len()..] {
        g.act(a).unwrap();
    }
    if w != Way::Rush && g.over.is_none() && g.kneeling.is_empty() {
        for id in g.units.iter().filter(|u| u.friend).map(Unit::id).collect::<Vec<_>>() {
            let mut top = (score(&g, w), None);
            for h in g.sends(id) {
                if let Some(n) = g.after(Act::Send(id, h)) {
                    let v = score(&n, w);
                    if v > top.0 {
                        top = (v, Some((h, n)));
                    }
                }
            }
            if let Some((h, n)) = top.1 {
                best.1.push(Act::Send(id, h));
                *uses.entry("Beast".into()).or_default() += 1;
                g = n;
            }
        }
    }
    for a in &best.1 {
        if let Act::Use(i, _) = a {
            *uses.entry(format!("{:?}", f.hero.skills().get(*i).map(|s| s.skill))).or_default() += 1;
        }
    }
    // An empty board holds no puzzle: go where the goal is.
    if f.alone() && let Some(s) = f.next_site() && f.route(s).is_some() {
        return first.into_iter().chain([Act::Walk(s), Act::End]).collect();
    }
    best.1.push(Act::End);
    best.1
}
#[derive(Default)]
struct Tally {
    runs: u32,
    wins: u32,
    depth: i32,
    turns: i32,
    fights: i32,
    died: BTreeMap<i32, u32>,
    goals: BTreeMap<String, (u32, i32, i32, u32)>,
    /// The same by depth.
    deep: BTreeMap<i32, (u32, i32, i32, u32)>,
    uses: BTreeMap<String, u32>,
    taken: BTreeMap<String, (u32, u32)>,
    kinds: BTreeMap<String, u32>,
    finished: i32,
    spared: i32,
    /// HP hunters lost to each other, and to you.
    theirs: i32,
    yours: i32,
    /// Goals won by emptying the board.
    cleared: u32,
    falls: i32,
    level: i32,
    bloods: usize,
}
static BIG: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
fn play(class: Class, w: Way, seed: u64, t: &Mutex<Tally>, dump: Option<&str>) {
    // COLD=3 plays colder nights, WITH=1 sets out with a beast from the Grove.
    let var = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
    let with = (var("WITH") > 0).then(|| (BODIES[seed as usize % 6], Some(GIFTS[(seed as usize + 1) % 6])));
    let with = std::env::var("WITHG").ok().and_then(|v| v.parse::<usize>().ok()).map(|k| (if k == 4 { Body::Fox } else { Body::Toad }, GIFTS.get(k).copied())).or(with);
    let mut run = Run::set_out(class, seed, with.into_iter().collect(), with, var("COLD"));
    if dump.is_some() {
        run.open();
    }
    let mut uses = BTreeMap::new();
    let mut goals = vec![];
    let mut kinds: Vec<String> = vec![];
    let (mut turns, mut fights, mut theirs, mut yours, mut cleared) = (0, 0, 0, 0, 0);
    let mut hit = false;
    AIM.set(std::env::var_os("AIM").map(|_| aim(seed)));
    let mut n = 0;
    let mut save = |run: &Run, what: &str| {
        if let Some(dir) = dump {
            n += 1;
            // What there is to see: the goal, a meal to come, somebody off balance.
            let more = run.fight().map_or(String::new(), |f| {
                let eats = f.forecast().events.iter().any(|e| matches!(e, Event::Eat(_, _, true)));
                format!("-{:?}{}{}{}", f.board.goal, f.play.as_ref().map_or(String::new(), |p| format!("-{:?}", p.scene)), if eats { "-meal" } else { "" }, if f.units.iter().any(Unit::open) { "-open" } else { "" })
            });
            let json = serde_json::json!({ "version": 13, "taught": run.valleys > 0, "grove": run.grove, "run": run });
            std::fs::write(format!("{dir}/{n:03}-n{}-{what}{more}.json", run.night), json.to_string()).unwrap();
        }
    };
    loop {
        let what = match &run.stage {
            Stage::Fight(_) => "fight", Stage::Boon(_) => "boon", Stage::Dusk(_) => "dusk", Stage::Map(_) => "map", Stage::End(_) => "end", Stage::Tale(_) => "tale", Stage::Relic(_) => "relic",
            Stage::Spoils(_) => "spoils", Stage::Meet(_) => "meet", Stage::Tinker(_) => "tinker", Stage::Fire => "fire", Stage::Page(_) => "page", Stage::Home => "home",
        };
        // SCENE=Wind puts that scene on every valley, SCENE=each the one that goes with the seed: 0 Wind, 1 Herd, 2 Edge, 3 Sleeper, 4 Packs, 5 Burrow, 6 Duel.
        if let (Stage::Map(_), Ok(s)) = (&run.stage, std::env::var("SCENE")) && let Some(s) = SCENES.into_iter().find(|x| format!("{x:?}") == s || s == "each" && *x as u64 == seed % 7) {
            run.force(s);
        }
        save(&run, what);
        if steward::step(&mut run) { continue; }
        match run.stage.clone() {
            Stage::Relic(_) => run.choose_relic(0),
            Stage::Fight(f) => {
                let hp = f.hero.hp;
                if std::env::var_os("TRACE").is_some() {
                    let foes: Vec<_> = f.units.iter().filter(|u| u.foe()).map(|u| serde_json::json!({"id": u.id(), "body": u.hunter.body, "gift": u.hunter.gift, "second": u.hunter.second, "level": u.hunter.level, "known": u.hunter.known, "parents": u.hunter.parents})).collect();
                    println!("{}", serde_json::json!({"seed": seed, "class": class, "night": run.night, "valley": run.valleys, "goal": f.board.goal, "foes": foes, "elder": run.heir().map(|h| h.id), "relics": run.hero.relics, "boons": run.hero.boons, "learned": run.hero.learned, "xp": run.hero.xp, "level": run.hero.level, "maxhp": run.hero.max_hp, "beast": run.beast.as_ref().map(|b| &b.0)}));
                }
                kinds.extend(f.units.iter().map(|u| format!("{:?}", u.hunter.body)));
                let goal = format!("{:?}", f.board.goal);
                while run.fight().unwrap().over.is_none() && run.fight().unwrap().turn < 40 {
                    if steward::gather(&mut run) { continue; }
                    steward::pockets(&mut run);
                    let f = run.fight().unwrap().clone();
                    if !f.kneeling.is_empty() {
                        save(&run, "kneel");
                        run.act(judge(&f, w)).unwrap();
                        continue;
                    }
                    save(&run, "turn");
                    let mut down = 0;
                    let before = turns;
                    let _ = before;
                    for a in turn(&f, w, &mut uses) {
                        if run.fight().unwrap().over.is_some() {
                            break;
                        }
                        if !run.fight().unwrap().kneeling.is_empty() {
                            save(&run, "kneel");
                        }
                        let Ok(ev) = run.act(a) else { break };
                        let n: i32 = ev.iter().map(|e| if let Event::Hurt(Who::Unit(_), n) = e { *n } else { 0 }).sum();
                        *if a == Act::End { &mut theirs } else { &mut yours } += n;
                        down += ev.iter().filter(|e| matches!(e, Event::Kneel(_))).count();
                        while run.fight().unwrap().over.is_none() && !run.fight().unwrap().kneeling.is_empty() && a == Act::End {
                            let j = judge(run.fight().unwrap(), w);
                            run.act(j).unwrap();
                        }
                    }
                    if down > 2 { BIG.fetch_add(1, std::sync::atomic::Ordering::Relaxed); }
                }
                let f = run.fight().unwrap();
                assert!(f.over.is_some(), "seed {seed}: stuck at {:?} in {:?}, {} left, sites {:?} lit {:?} gate {:?}\n{}", f.at, f.board.goal, f.units.len(), f.board.sites, f.lit, f.board.gate,
                    f.board.tiles.chunks(COLS as usize).map(|r| r.iter().map(|t| match t { Tile::Ground => '.', Tile::Rock => '#', Tile::Water => '~', Tile::Thorn => '%', Tile::Ice => '=', Tile::Pit => 'o' }).collect::<String>()).collect::<Vec<_>>().join("\n"));
                turns += f.turn;
                fights += 1;
                cleared += (f.over == Some(Outcome::Goal) && f.alone() && !matches!(f.board.goal, Goal::Alpha | Goal::Elder | Goal::Hart)) as u32;
                goals.push((goal, f.depth, f.turn, hp - f.hero.hp, (f.over == Some(Outcome::Goal)) as u32));
                run.leave();
                if !run.hoard.is_empty() {
                    let i = run.rng.pick(run.hoard.len());
                    let r = std::env::var("RELIC").ok().and_then(|n| RELICS.into_iter().find(|r| format!("{r:?}") == n)).filter(|r| !run.hero.has(*r)).unwrap_or(run.hoard[i]);
                    run.hero.wear(r);
                    run.hoard.clear();
                }
            }
            Stage::Dusk(d) => {
                // Somebody who steers makes the most gifted child; the others leave it to the pack.
                let pick = if w == Way::Rush || std::env::var_os("LOOSE").is_some() { None } else {
                    let all: Vec<_> = d.grown.iter().filter(|g| d.mothers.contains(&g.1.id)).flat_map(|g| run.fathers(g.1.id).into_iter().map(|f| (g.1.clone(), f))).collect();
                    all.iter().max_by_key(|(a, b)| { let c = child(a, b, 0); (c.gift.is_some() as i32 + c.second.is_some() as i32) * 8 + c.attack() * 3 + c.max_hp() }).map(|(a, b)| (a.id, b.id))
                };
                let pick = if std::env::var_os("AIM").is_some() {
                    let t = aim(seed);
                    d.grown.iter().filter(|g| d.mothers.contains(&g.1.id)).flat_map(|g| run.fathers(g.1.id).into_iter().map(|f| (g.1.clone(), f))).max_by_key(|(a, b)| near(&child(a, b, 0), t)).map(|(a, b)| (a.id, b.id))
                } else { pick };
                run.mate(pick);
                if let Stage::Dusk(d) = &run.stage && std::env::var_os("AIM").is_some() && !hit && d.born.iter().any(|c| near(c, aim(seed)) == 3) {
                    hit = true;
                    println!("AIM {:?} {} {}", class, run.valleys, run.night);
                }
                let worth = |h: &Hunter| h.attack() * 3 + h.max_hp() + 8 * h.gift.is_some() as i32 + 8 * h.second.is_some() as i32;
                if w != Way::Rush && std::env::var_os("ALONE").is_none() && let Some(h) = run.offers().into_iter().max_by_key(worth) && run.beast.as_ref().is_none_or(|b| worth(&b.0) < worth(&h)) {
                    run.adopt(h.id, false);
                } else if let Some(h) = run.offers().last() && !run.home.full() {
                    run.adopt(h.id, true);
                }
                run.proceed()
            }
            Stage::Boon(b) => {
                // A person sticks to a blood once they have it; FREE=1 takes anything.
                let have = |x: &Boon| run.hero.boons.iter().filter(|o| o.blood() == x.blood()).count();
                let i = (seed as usize + run.night as usize) % b.len();
                let i = if std::env::var_os("FREE").is_some() { i } else { (0..b.len()).max_by_key(|&k| (have(&b[k]), k == i)).unwrap() };
                let i = std::env::var("BOON").ok().and_then(|n| b.iter().position(|b| format!("{b:?}") == n)).unwrap_or(i);
                run.choose_boon(i)
            }
            Stage::Spoils(_) | Stage::Map(_) | Stage::Tale(_) | Stage::Meet(_) | Stage::Tinker(_) | Stage::Fire | Stage::Page(_) | Stage::Home => unreachable!("the steward sees to it"),
            Stage::End(won) => {
                let mut t = t.lock().unwrap();
                t.runs += 1;
                t.wins += won as u32;
                t.depth += run.valleys;
                t.falls += run.falls;
                t.level += run.hero.level;
                t.bloods += run.grove.len();
                t.turns += turns;
                t.fights += fights;
                t.finished += run.finished;
                t.spared += run.spared;
                t.theirs += theirs;
                t.yours += yours;
                t.cleared += cleared;
                if !won {
                    *t.died.entry(run.falls).or_default() += 1;
                }
                for (g, d, n, hp, ok) in goals {
                    let t = &mut *t;
                    for e in [t.goals.entry(g).or_default(), t.deep.entry(d).or_default()] {
                        *e = (e.0 + 1, e.1 + n, e.2 + hp, e.3 + ok);
                    }
                }
                uses.into_iter().for_each(|(k, n)| *t.uses.entry(k).or_default() += n);
                kinds.into_iter().for_each(|k| *t.kinds.entry(k).or_default() += 1);
                let had = run.hero.relics.iter().map(|r| format!("{r:?}")).chain(run.hero.boons.iter().map(|b| format!("+{b:?}")));
                for k in had.chain(run.hero.learned.iter().map(|l| format!("*{:?}{}", l.skill, l.gifts()))) {
                    let e = t.taken.entry(k).or_default();
                    *e = (e.0 + 1, e.1 + won as u32);
                }
                return;
            }
        }
    }
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let [_, a, seed, dir] = &args[..]
        && a == "dump"
    {
        let seed: u64 = seed.parse().unwrap();
        return play([Class::Lal, Class::Boran, Class::Saye][seed as usize % 3], Way::Think, seed, &Mutex::default(), Some(dir));
    }
    let runs: u64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(24);
    let only = std::env::args().nth(2).unwrap_or_default();
    for w in [Way::Rush, Way::Blind, Way::Butcher, Way::Mercy, Way::Hasty, Way::Think] {
        for class in [Class::Lal, Class::Boran, Class::Saye] {
            if !format!("{w:?}{class:?}").contains(&only) {
                continue;
            }
            let (t, clock) = (Mutex::new(Tally::default()), Instant::now());
            let seed = std::sync::atomic::AtomicU64::new(0);
            std::thread::scope(|s| {
                for _ in 0..6 {
                    s.spawn(|| loop {
                        let i = seed.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if i >= runs {
                            break;
                        }
                        play(class, w, i * 7919 + 13, &t, None);
                    });
                }
            });
            let t = t.into_inner().unwrap();
            let n = t.runs as f32;
            println!(
                "big turns {:.1} {w:?} {class:?}: won {:.0}%  falls {:.1}  valleys {:.1}  level {:.1}  bloods {:.1}  turns/valley {:.1}  finished {:.1} spared {:.1}  hurt by friends {:.0}%  cleared {:.0}%  ({:.0}s)\n   lost after falls {:?}",
                BIG.swap(0, std::sync::atomic::Ordering::Relaxed) as f32 / n, t.wins as f32 / n * 100., t.falls as f32 / n, t.depth as f32 / n, t.level as f32 / n, t.bloods as f32 / n, t.turns as f32 / t.fights as f32, t.finished as f32 / n, t.spared as f32 / n,
                t.theirs as f32 / (t.theirs + t.yours).max(1) as f32 * 100., t.cleared as f32 / t.fights as f32 * 100.,
                clock.elapsed().as_secs_f32(), t.died
            );
            if matches!(w, Way::Think | Way::Hasty) {
                for (g, (k, turns, hp, ok)) in &t.goals {
                    print!("   {g}: {k}x {:.1} turns, -{:.0} HP, {:.0}% ok;", *turns as f32 / *k as f32, *hp as f32 / *k as f32, *ok as f32 / *k as f32 * 100.);
                }
                println!();
                for (d, (k, turns, hp, ok)) in &t.deep {
                    print!("   {d}: {:.1}t -{:.0} {:.0}%;", *turns as f32 / *k as f32, *hp as f32 / *k as f32, *ok as f32 / *k as f32 * 100.);
                }
                println!("\n   uses {:?}\n   met {:?}", t.uses, t.kinds);
                let v: Vec<_> = t.taken.iter().map(|(k, (a, b))| format!("{k} {b}/{a}")).collect();
                println!("   had {}", v.join("  "));
            }
        }
    }
}
