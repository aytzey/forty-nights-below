//! Plays many expeditions with bots and prints what happened: meter [expeditions=1200] [seed=1] [bots] [trips] [lineups] [folk] [parts] [worth]
use nights_rules::{bot::*, *};

/// What one expedition was like.
#[derive(Default, Clone)]
struct Log {
    won: bool,
    /// The layer it ended in, and the HP of the party at each door.
    room: usize,
    doors: Vec<(usize, f32)>,
    left: f32,
    fights: u32, rounds: u32, turns: u32, killed: u32, fled: u32, changed: u32, edge: u32, dead: u32, breaks: u32, rises: u32, crits: u32,
    /// Turns of yours in which three things or more fired, the most that fired in one and the most HP one took.
    chains: u32, fires: u32, blow: i32,
    /// Who went, who came home.
    start: Vec<Person>, end: Vec<Person>,
    picks: Vec<Pick>,
}
/// One time that parts lay on the ground.
#[derive(Clone)]
struct Pick { room: usize, offered: Vec<Part>, got: Option<(Part, Person)>, fed: bool }

fn play(bot: Bot, run: &mut Run, dice: &mut Dice) -> Log {
    let mut t = Log { start: run.people.clone(), ..Default::default() };
    let (mut last, mut people) = (usize::MAX, run.people.clone());
    let (mut fires, mut blow, mut mine) = (0, 0, false);
    t.won = bot.expedition(run, dice, |r, ev| {
        if r.fight().is_some() && last != r.layer {
            last = r.layer;
            t.fights += 1;
            t.doors.push((r.layer, r.people.iter().map(|p| if p.dead { 0. } else { p.hp as f32 / p.max_hp() as f32 }).sum::<f32>() / 3.));
        }
        for (old, new) in people.iter().zip(&r.people) {
            if let Some(q) = new.worn().find(|q| !old.has(*q)) && let Some(p) = t.picks.last_mut().filter(|p| p.got.is_none() && p.offered.contains(&q)) { (p.got, p.fed) = (Some((q, *old)), fed(&people, old, q)) }
        }
        people = r.people.clone();
        if let Stage::Spoils { parts, .. } = &r.stage && ev.is_empty() && t.picks.last().is_none_or(|p| p.got.is_some() || p.offered != *parts || p.room != r.layer) { t.picks.push(Pick { room: r.layer, offered: parts.clone(), got: None, fed: false }) }
        for e in ev { match e {
            Event::Round(_) => t.rounds += 1,
            Event::Turn(id) => {
                if mine { (t.chains, t.fires, t.blow) = (t.chains + (fires >= 3) as u32, t.fires.max(fires), t.blow.max(blow)) }
                (fires, blow, mine) = (0, 0, *id > FOLK);
                t.turns += mine as u32;
            }
            Event::Fires(id, _) if *id > FOLK => fires += 1,
            Event::Hurt { id, much, left, crit, .. } => { t.crits += *crit as u32; if *id < FOLK { blow += much - if *left == 0 { much / 3 } else { 0 } } }
            Event::Die(id) if *id > FOLK => t.dead += 1,
            Event::Die(_) => t.killed += 1,
            Event::Gone(_) => t.fled += 1,
            Event::Changes(..) => t.changed += 1,
            Event::Edge(_) => t.edge += 1,
            Event::Breaks(_) => t.breaks += 1,
            Event::Rises(_) => t.rises += 1,
            _ => {}
        } }
    });
    (t.room, t.end) = (run.layer, run.people.clone());
    if t.won { t.left = run.people.iter().map(|p| if p.dead { 0. } else { p.hp as f32 / p.max_hp() as f32 }).sum::<f32>() / 3. }
    t
}
/// Many woods at once. `set` changes each before the first expedition, and `trips` of them follow each other.
fn many(bot: Bot, n: u64, seed: u64, trips: usize, set: impl Fn(&mut Run) + Sync) -> Vec<Vec<Log>> {
    let wide = std::thread::available_parallelism().map_or(4, |n| n.get()) as u64;
    let set = &set;
    std::thread::scope(|s| (0..wide).map(|k| s.spawn(move || (0..n).filter(|i| i % wide == k).map(|i| {
        let seed = seed * 1_000_003 + i;
        let (mut run, mut dice) = (Run::new(seed), Dice(seed ^ 0x5eed));
        set(&mut run);
        (0..trips).map(|_| {
            let log = play(bot, &mut run, &mut dice);
            while !matches!(run.stage, Stage::Party) { run.wake() }
            log
        }).collect::<Vec<_>>()
    }).collect::<Vec<_>>())).collect::<Vec<_>>().into_iter().flat_map(|h| h.join().unwrap()).collect())
}
fn won<'a>(all: impl IntoIterator<Item = &'a Log>) -> (f32, usize) {
    let (mut w, mut n) = (0, 0);
    for l in all { w += l.won as usize; n += 1 }
    (100. * w as f32 / n.max(1) as f32, n)
}
fn firsts(bot: Bot, n: u64, seed: u64, set: impl Fn(&mut Run) + Sync) -> Vec<Log> {
    many(bot, n, seed, 1, set).into_iter().map(|mut v| v.remove(0)).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let nums: Vec<u64> = args.iter().filter_map(|v| v.parse().ok()).collect();
    let (n, seed) = (nums.first().copied().unwrap_or(1200), nums.get(1).copied().unwrap_or(1));
    let on = |w: &str| args.iter().any(|a| a == w) || args.iter().all(|a| a.parse::<u64>().is_ok()) && w == "bots";
    let clock = std::time::Instant::now();
    if on("bots") { bots(n, seed) }
    if on("trips") { trips(n, seed) }
    if on("lineups") { lineups(n, seed) }
    if on("folk") { folk(n, seed) }
    if on("parts") { parts(n, seed) }
    if on("worth") { worth(n, seed) }
    let sets: Vec<&String> = args.iter().filter(|a| a.contains('=')).collect();
    if !sets.is_empty() { fixed(n, seed, &sets) }
    println!("({:.0} s)", clock.elapsed().as_secs_f32());
}
/// The same people with these parts from the start and no others: "Archer=Newt Crest+Newt Eyes,Witch=Toad Eyes".
fn fixed(n: u64, seed: u64, sets: &[&String]) {
    let bot = Bot { picks: Picks::None, ..CAREFUL };
    let base = won(&firsts(bot, n, seed, |_| {})).0;
    println!("{base:4.1}%  nothing");
    for set in sets {
        let w = won(&firsts(bot, n, seed, |r| {
            for one in set.split(',') {
                let (class, parts) = one.split_once('=').unwrap();
                let p = r.people.iter_mut().find(|p| p.class.name() == class).expect("a class");
                for name in parts.split('+') { let q = Part::all().find(|q| q.name() == name).expect(name); p.parts[q.1 as usize] = Some(q.0) }
            }
        })).0;
        println!("{w:4.1}%  {:+5.1}  {set}", w - base);
    }
}
fn bots(n: u64, seed: u64) {
    println!("{:9} {:>5}  {:>6} {:>6} {:>5}  {:>6} {:>4} {:>7}  {:>4} {:>4} {:>6} {:>5}  {:>5} {:>6} {:>7}  lost in room, HP at the door", "", "won", "fights", "rounds", "turns", "killed", "fled", "changed", "edge", "dead", "breaks", "rises", "parts", "chains", "strong");
    for (name, bot) in [("careful", CAREFUL), ("ahead", Bot { ahead: true, ..CAREFUL }), ("clumsy", CLUMSY), ("first", Bot { style: Style::First, ..CAREFUL }), ("far", Bot { style: Style::Far, ..CAREFUL }), ("random", Bot { picks: Picks::Random, ..CAREFUL }), ("none", Bot { picks: Picks::None, ..CAREFUL })] {
        let all = firsts(bot, n, seed, |_| {});
        let per = |f: &dyn Fn(&Log) -> u32| all.iter().map(f).sum::<u32>() as f32 / all.len() as f32;
        let hp: Vec<i32> = (0..7).map(|k| { let v: Vec<f32> = all.iter().flat_map(|l| &l.doors).filter(|d| d.0 == k).map(|d| d.1).collect(); (100. * v.iter().sum::<f32>() / v.len().max(1) as f32) as i32 }).collect();
        println!("{name:9} {:4.1}%  {:6.1} {:6.1} {:5.0}  {:6.1} {:4.1} {:7.1}  {:4.1} {:4.2} {:6.2} {:5.2}  {:5.1} {:6.2} {:6.1}%  {:?} {hp:?}",
            won(&all).0, per(&|l| l.fights), per(&|l| l.rounds) / per(&|l| l.fights), per(&|l| l.turns), per(&|l| l.killed), per(&|l| l.fled), per(&|l| l.changed), per(&|l| l.edge), per(&|l| l.dead), per(&|l| l.breaks), per(&|l| l.rises),
            per(&|l| l.end.iter().map(|p| p.worn().count() as u32).sum()), per(&|l| l.chains), 100. * per(&|l| (l.blow >= 30) as u32),
            (0..7).map(|k| all.iter().filter(|l| !l.won && l.room == k).count()).collect::<Vec<_>>());
    }
}
/// Expeditions one after the other in the same wood.
fn trips(n: u64, seed: u64) {
    for (name, bot) in [("careful", CAREFUL), ("clumsy", CLUMSY)] {
        let all = many(bot, n, seed, 5, |_| {});
        for k in 0..5 {
            let after = |w: bool| won(all.iter().filter(|v| k > 0 && v[k - 1].won == w).map(|v| &v[k])).0;
            println!("{name:9} expedition {}: won {:4.1}%   after a won one {:4.1}%, after a lost one {:4.1}%   parts at the start {:.1}", k + 1, won(all.iter().map(|v| &v[k])).0, after(true), after(false),
                all.iter().map(|v| v[k].start.iter().map(|p| p.worn().count()).sum::<usize>()).sum::<usize>() as f32 / n as f32);
        }
    }
}
/// Every three of the classes.
fn lineups(n: u64, seed: u64) {
    let mut sum = [[0f32; 2]; 3];
    for a in 0..3 { for b in a..3 { for c in b..3 {
        let all = firsts(CAREFUL, n, seed, |r| {
            let mut dice = Dice(r.dice.0 ^ 77);
            for (p, k) in r.people.iter_mut().zip([a, b, c]) { let (nature, good, flaw) = (p.nature, p.good, p.flaw); *p = Person::new(p.id, p.name, CLASSES[k], p.look, &mut dice); (p.nature, p.good, p.flaw) = (nature, good, flaw); p.hp = p.max_hp() }
        });
        let w = won(&all).0;
        for k in [a, b, c] { sum[k][0] += w; sum[k][1] += 1. }
        println!("{:24} won {w:4.1}%", [a, b, c].map(|k| CLASSES[k].name()).join(" "));
    } } }
    for k in 0..3 { println!("{:8} in a party: {:4.1}% on the average", CLASSES[k].name(), sum[k][0] / sum[k][1]) }
    let all = firsts(CAREFUL, n, seed, |_| {});
    for c in CLASSES {
        let dead = |l: &&Log| l.end.iter().any(|p| p.class == *c && p.dead);
        println!("{:8} dies in {:4.1}% of all, and in {:4.1}% of the won ones", c.name(), 100. * all.iter().filter(dead).count() as f32 / all.len() as f32, 100. * all.iter().filter(|l| l.won).filter(dead).count() as f32 / all.iter().filter(|l| l.won).count() as f32);
    }
}
/// What somebody was born with: how much more often a party wins that has it.
fn folk(n: u64, seed: u64) {
    let all = firsts(CAREFUL, n, seed, |_| {});
    let row = |name: &str, f: &dyn Fn(&Person) -> bool| {
        let (a, k) = won(all.iter().filter(|l| l.start.iter().any(f)));
        (a - won(all.iter().filter(|l| !l.start.iter().any(f))).0, name.to_string(), k)
    };
    for mut t in [SKILLS.iter().map(|&s| row(s.name(), &|p| p.skills.contains(&s))).collect::<Vec<_>>(), NATURES.iter().map(|&s| row(s.name(), &|p| p.nature == s)).collect(), QUIRKS.iter().map(|&s| row(s.name(), &|p| p.is(s))).collect()] {
        t.retain(|x| x.2 < all.len());
        t.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("{}", t.iter().map(|x| format!("{} {:+.1}", x.1, x.0)).collect::<Vec<_>>().join(", "));
    }
}
/// How often each part is taken by a good chooser, and how a party does that has it.
fn parts(n: u64, seed: u64) {
    let all = firsts(CAREFUL, n, seed, |_| {});
    println!("{:15} {:>7} {:>6}   won with it at the last door, without it, and how much more that is than for the others", "", "offered", "taken");
    let mut rows = vec![];
    for q in Part::all() {
        let offered = all.iter().flat_map(|l| &l.picks).filter(|p| p.offered.contains(&q)).count();
        let taken = all.iter().flat_map(|l| &l.picks).filter(|p| p.got.is_some_and(|g| g.0 == q)).count();
        let has = |l: &&Log| l.picks.iter().any(|p| p.room < 6 && p.got.is_some_and(|g| g.0 == q));
        // Only those that got as far as the last room: whoever dies early has few parts.
        let far = || all.iter().filter(|l| l.room >= 6);
        let (a, b) = (won(far().filter(has)).0, won(far().filter(|l| !has(l))).0);
        let share = 100. * taken as f32 / offered.max(1) as f32;
        rows.push((q, offered, share, a, b));
    }
    let mean = rows.iter().map(|r| r.3 - r.4).sum::<f32>() / 36.;
    for (q, offered, share, a, b) in rows { println!("{:15} {offered:7} {share:5.0}%   {a:4.1}% {b:4.1}% {:+5.1}  {}{}", q.name(), a - b - mean, if !(10. ..=60.).contains(&share) { "TAKEN " } else { "" }, if (a - b - mean).abs() > 8. { "WORTH" } else { "" }) }
}
/// What a part is worth on each class. Hands that take any part and sew it onto anybody are an honest trial: every part they took is weighed against all others they took in the same room.
fn worth(n: u64, seed: u64) {
    let all = firsts(Bot { picks: Picks::Random, ..CAREFUL }, n, seed, |_| {});
    let good = |l: &Log| if l.won { 0.75 + 0.25 * l.left } else { 0. };
    let mut mean = [(0f32, 0f32); 8];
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
