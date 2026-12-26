//! Measures the balance, a few lines for every bot: cargo run --release -p nights-rules --example meter -- [winters] [Lal|Boran|Saye] [long] [human|think|rash|hstill|shy|habit|turner|rooted|rush|blind|naive|shot|strike|slam|fire|kin|venom|shot2 …]
#[path = "../tests/common/bot.rs"]
#[allow(dead_code)]
mod bot;
use bot::*;
use nights_rules::*;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let n: usize = args.first().and_then(|a| a.parse().ok()).unwrap_or(48);
    let only = CLASSES.into_iter().find(|c| args.iter().any(|a| a == c.name()));
    let long = args.iter().any(|a| a == "long");
    for name in args.iter().skip(1).filter(|a| *a != "long" && !CLASSES.iter().any(|c| c.name() == **a)) {
        let way = |s: &str| WAYS.into_iter().find(|w| w.name().to_lowercase() == s);
        let bot = match name.as_str() {
            "think" | "rash" => Bot::Think, "human" | "hstill" => Bot::Human, "shy" | "rashshy" => Bot::Shy, "rush" => Bot::Rush, "blind" => Bot::Blind, "naive" => Bot::Naive, "rooted" => Bot::Rooted, "habit" => Bot::Habit, "turner" => Bot::Turner,
            s => way(s).map(Bot::Likes).or_else(|| way(s.strip_suffix('2')?).map(Bot::Turns)).unwrap_or_else(|| panic!("who is {s}?")),
        };
        let t0 = std::time::Instant::now();
        let all = many(n, bot, Rules { still: name == "hstill", rash: name.starts_with("rash"), ..Default::default() }, HUNTS, only.or((bot == Bot::Shy).then_some(Class::Lal)));
        line(name, &all, t0.elapsed().as_secs_f32());
        if long {
            // Does one fall bring the next?
            let dead = |n: &Note| n.outcome == Some(Outcome::Dead);
            let after = |fell: bool| { let m: Vec<bool> = all.iter().flat_map(|t| t.notes.windows(2)).filter(|w| dead(&w[0]) == fell && w[1].hunt % 5 != 0).map(|w| dead(&w[1])).collect(); pc(m.iter().filter(|d| **d).count(), m.len()) };
            println!("        ordinary hunts end in a fall {}% after a fall, {}% otherwise", after(true), after(false));
            for scene in [None].into_iter().chain(SCENES.map(Some)) {
                let of: Vec<&Note> = all.iter().flat_map(|t| &t.notes).filter(|n| n.scene == scene && n.hunt > 3 && n.hunt % 5 != 0).collect();
                let avg = |f: &dyn Fn(&Note) -> usize| of.iter().map(|n| f(n)).sum::<usize>() as f32 / of.len().max(1) as f32;
                println!("        scene {scene:?}: {:.1} HP lost, {:.1} turns, {:.1} kills, {:.1} of them by each other, {}% fall", avg(&|n| n.lost as usize), avg(&|n| n.turns as usize), avg(&|n| n.kills.len()), avg(&|n| n.kills.iter().filter(|k| k.0 == Way::Kin).count()), pc(of.iter().filter(|n| dead(n)).count(), of.len()));
            }
            CLASSES.into_iter().for_each(|c| deep(c, &all));
        }
    }
}
fn pc(a: usize, b: usize) -> usize {
    100 * a / b.max(1)
}
fn line(name: &str, all: &[Trip], secs: f32) {
    let notes: Vec<&Note> = all.iter().flat_map(|t| &t.notes).collect();
    let of = |c: Class| all.iter().filter(move |t| t.run.hero.class == c);
    let falls = |on: &[i32], c: Option<Class>| { let m: Vec<_> = all.iter().filter(|t| c.is_none_or(|c| t.run.hero.class == c)).flat_map(|t| &t.notes).filter(|n| on.contains(&n.hunt)).collect(); pc(m.iter().filter(|n| n.outcome == Some(Outcome::Dead)).count(), m.len()) };
    let mid = [6, 7, 8, 9, 11, 12, 13, 14, 16, 17, 18, 19];
    let avg = |f: &dyn Fn(&Note) -> f32| notes.iter().map(|n| f(n)).sum::<f32>() / notes.len().max(1) as f32;
    let curve = |c| format!("2-4 {:2} mid {:2} E {:2} {:2} {:2} H {:2}", falls(&[2, 3, 4], c), falls(&mid, c), falls(&[5], c), falls(&[10], c), falls(&[15], c), falls(&[20], c));
    let mut t = [0; 5];
    notes.iter().flat_map(|n| &n.toll).for_each(|(k, v)| t[match k.as_str() { "the dark" => 0, "your own step" => 1, "a burst" => 2, "poison" | "the scene" => 3, _ => 4 }] += v);
    let s: i32 = t.iter().sum::<i32>().max(1);
    println!("{name:7} won {:3}% {:?}  falls: {}  lost {:.1} turns {:.1} kills {:.1}  HP to dark {} step {} burst {} poison/scene {} beasts {}  old {}%  level {:.1}  ({secs:.0} s)", pc(all.iter().filter(|t| t.won).count(), all.len()), CLASSES.map(|c| pc(of(c).filter(|t| t.won).count(), of(c).count())), curve(None),
        avg(&|n| n.lost as f32), avg(&|n| n.turns as f32), avg(&|n| n.kills.len() as f32), 100 * t[0] / s, 100 * t[1] / s, 100 * t[2] / s, 100 * t[3] / s, 100 * t[4] / s,
        pc(notes.iter().filter(|n| n.hunt > 5).flat_map(|n| &n.pack).filter(|h| h.stage() == 2).count(), notes.iter().filter(|n| n.hunt > 5).map(|n| n.pack.len()).sum()), all.iter().map(|t| t.run.hero.level as f32).sum::<f32>() / all.len() as f32);
    for c in CLASSES { if of(c).count() > 0 && of(c).count() < all.len() { println!("        {:6} {}", c.name(), curve(Some(c))) } }
}
/// What one hero met and did.
fn deep(c: Class, all: &[Trip]) {
    let ns: Vec<&Note> = all.iter().filter(|t| t.run.hero.class == c).flat_map(|t| &t.notes).collect();
    if ns.is_empty() { return }
    let share = |of: &[&Hunter], f: &dyn Fn(&Hunter) -> bool| pc(of.iter().filter(|h| f(h)).count(), of.len());
    let mut w = [0; 6];
    ns.iter().flat_map(|n| &n.kills).for_each(|k| w[k.0 as usize] += 1);
    println!("   {:6} kills by {}", c.name(), WAYS.map(|k| format!("{} {}", k.name(), pc(w[k as usize], w.iter().sum()))).join(" "));
    let way = Known::plain(c.kit()[0]).way();
    for on in [2..=4, 6..=9, 11..=19] {
        let p: Vec<&Hunter> = ns.iter().filter(|n| on.contains(&n.hunt)).flat_map(|n| &n.pack).collect();
        println!("          hunts {on:?}: {}  your attack: nothing {}% double {}%  fast {}%", GIFTS.map(|g| format!("{} {:2}", g.name(), share(&p, &|h| h.gift == Some(g) || h.second == Some(g)))).join(" "), share(&p, &|h| h.takes(way) == 0), share(&p, &|h| h.takes(way) == 2), share(&p, &fast));
    }
    for h in [2, 5, 10, 15, 20] {
        let of: Vec<_> = ns.iter().filter(|n| n.hunt == h).collect();
        let a = |f: &dyn Fn(&Note) -> f32| of.iter().map(|n| f(n)).sum::<f32>() / of.len().max(1) as f32;
        println!("          hunt {h:2}: hp {:.1} -> {:.1}  oldest {:.1}  turns {:.1}  kills {:.1}", a(&|n| n.hp.0 as f32), a(&|n| n.hp.1 as f32), a(&|n| n.pack.iter().map(|h| h.age).max().unwrap_or(0) as f32), a(&|n| n.turns as f32), a(&|n| n.kills.len() as f32));
    }
    for (what, on) in [("all", 1..=20), ("Elder 1", 5..=5), ("Elder 3", 15..=15), ("the Hart", 20..=20)] {
        let mut toll = std::collections::BTreeMap::<&str, i32>::new();
        ns.iter().filter(|n| on.contains(&n.hunt)).flat_map(|n| &n.toll).for_each(|(k, v)| *toll.entry(k).or_default() += v);
        let sum = toll.values().sum::<i32>().max(1);
        let mut toll: Vec<_> = toll.into_iter().map(|(k, v)| (100 * v / sum, k)).collect();
        toll.sort_by_key(|k| -k.0);
        println!("          {what}: lost HP to {:?}", &toll[..toll.len().min(9)]);
    }
    for g in GOALS.into_iter().chain([Goal::Elder, Goal::Hart]) {
        let of: Vec<_> = ns.iter().filter(|n| n.goal == Some(g)).collect();
        print!("          {g:?} {}% {:.1} turns", pc(of.iter().filter(|n| n.outcome == Some(Outcome::Dead)).count(), of.len()), of.iter().map(|n| n.turns as f32).sum::<f32>() / of.len().max(1) as f32);
    }
    println!();
}
