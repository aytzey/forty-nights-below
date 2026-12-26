//! Measures the balance: cargo run --release -p nights-rules --example meter -- [winters] [think|rush|blind|shy|shot|strike|slam|fire|kin|venom|still]…
#[path = "../tests/common/bot.rs"]
#[allow(dead_code)]
mod bot;
use bot::*;
use nights_rules::*;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let n = args.first().and_then(|a| a.parse().ok()).unwrap_or(24);
    let only = CLASSES.into_iter().find(|c| args.iter().any(|a| a == c.name()));
    for name in args.iter().skip(1).filter(|a| !CLASSES.iter().any(|c| c.name() == **a)) {
        let (bot, still) = match name.as_str() {
            "rash" => (Bot::Think, false), "rush" => (Bot::Rush, false), "blind" => (Bot::Blind, false), "shy" => (Bot::Shy, false), "still" => (Bot::Think, true), "human" => (Bot::Human, false), "hstill" => (Bot::Human, true),
            "shot" => (Bot::Likes(Way::Shot), false), "strike" => (Bot::Likes(Way::Strike), false), "slam" => (Bot::Likes(Way::Slam), false),
            "fire" => (Bot::Likes(Way::Fire), false), "kin" => (Bot::Likes(Way::Kin), false), "venom" => (Bot::Likes(Way::Venom), false),
            "coward" => (Bot::Coward, false), "rooted" => (Bot::Rooted, false),
            "shot2" => (Bot::Turns(Way::Shot), false), "strike2" => (Bot::Turns(Way::Strike), false), "slam2" => (Bot::Turns(Way::Slam), false), "fire2" => (Bot::Turns(Way::Fire), false), "kin2" => (Bot::Turns(Way::Kin), false),
            _ => (Bot::Think, false),
        };
        let t0 = std::time::Instant::now();
        let all = many(n, bot, Rules { still, rash: name == "rash", ..Default::default() }, HUNTS, only);
        let notes: Vec<&Note> = all.iter().flat_map(|t| &t.notes).collect();
        let avg = |f: &dyn Fn(&Note) -> f32| notes.iter().map(|n| f(n)).sum::<f32>() / notes.len().max(1) as f32;
        let per = |f: &dyn Fn(&Note) -> i32| notes.iter().map(|n| f(n)).sum::<i32>() as f32 / notes.iter().map(|n| n.threat.len() as i32).sum::<i32>().max(1) as f32;
        println!("== {name}: {}/{} won  ({:.0} s)", all.iter().filter(|t| t.won).count(), all.len(), t0.elapsed().as_secs_f32());
        for c in CLASSES {
            let mine: Vec<&Trip> = all.iter().filter(|t| t.run.hero.class == c).collect();
            if mine.is_empty() { continue }
            let ns: Vec<&Note> = mine.iter().flat_map(|t| &t.notes).collect();
            let g = ns.iter().map(|n| n.ground[..5].iter().sum::<i32>()).sum::<i32>() as f32 / ns.len() as f32;
            let mut w = [0; 6];
            ns.iter().flat_map(|n| &n.kills).for_each(|k| w[k.0 as usize] += 1);
            println!("   {c:?} kills by way {:?}", WAYS.map(|k| format!("{k:?} {}", 100 * w[k as usize] / w.iter().sum::<i32>().max(1))));
            let pet = [Body::Fox, Body::Newt, Body::Toad].map(|b| { let m: Vec<_> = mine.iter().filter(|t| t.run.tree.iter().find(|h| h.minas()).is_some_and(|h| h.body == b)).collect(); format!("{b:?} {}/{}", m.iter().filter(|t| t.won).count(), m.len()) });
            println!("   {c:?} harm by own attack, other skills, tools, beast, each other, ground, poison {:?}", (0..7).map(|i| 100 * ns.iter().map(|n| n.harm[i]).sum::<i32>() / ns.iter().flat_map(|n| n.harm).sum::<i32>().max(1)).collect::<Vec<_>>());
            let mut toll = std::collections::BTreeMap::<&str, i32>::new();
            ns.iter().flat_map(|n| &n.toll).for_each(|(k, v)| *toll.entry(k).or_default() += v);
            let sum = toll.values().sum::<i32>().max(1);
            let mut toll: Vec<_> = toll.into_iter().map(|(k, v)| (100 * v / sum, k)).collect();
            toll.sort_by_key(|k| -k.0);
            println!("   {c:?} lost HP to {:?}", &toll[..toll.len().min(14)]);
            let el: Vec<&&Note> = ns.iter().filter(|n| n.goal == Some(Goal::Elder)).collect();
            println!("   {c:?} turns {:.1}  lost {:.1}  kills {:.1}   Elders: dead {}%  turns {:.1}  lost {:.1}   Hart: dead {}%", ns.iter().map(|n| n.turns as f32).sum::<f32>() / ns.len() as f32, ns.iter().map(|n| n.lost as f32).sum::<f32>() / ns.len() as f32, ns.iter().map(|n| n.kills.len() as f32).sum::<f32>() / ns.len() as f32,
                100 * el.iter().filter(|n| n.outcome == Some(Outcome::Dead)).count() / el.len().max(1), el.iter().map(|n| n.turns as f32).sum::<f32>() / el.len() as f32, el.iter().map(|n| n.lost as f32).sum::<f32>() / el.len() as f32,
                100 * ns.iter().filter(|n| n.goal == Some(Goal::Hart) && n.outcome == Some(Outcome::Dead)).count() / ns.iter().filter(|n| n.goal == Some(Goal::Hart)).count().max(1));
            println!("   {c:?} by Mina's beast {pet:?}");
            println!("   {c:?}: crashes {g:.1}  won {}/{}  ended at hunt {:.1}  falls {:.1}  level {:.1}", mine.iter().filter(|t| t.won).count(), mine.len(), mine.iter().map(|t| t.run.hunt as f32).sum::<f32>() / mine.len() as f32,
                mine.iter().map(|t| t.run.falls as f32).sum::<f32>() / mine.len() as f32, mine.iter().map(|t| t.run.hero.level as f32).sum::<f32>() / mine.len() as f32);
        }
        println!("   turns {:.1}  foes {:.1}  kills {:.1}  lost {:.1}  burst>=2 {:.0}%  burst>=3 {:.0}%  two plans {:.0}%  nobody died {:.0}%  nothing hurt {:.0}%", avg(&|n| n.turns as f32), avg(&|n| n.foes as f32), avg(&|n| n.kills.len() as f32), avg(&|n| n.lost as f32),
            100. * avg(&|n| (n.burst > 1) as i32 as f32), 100. * avg(&|n| (n.burst > 2) as i32 as f32), 100. * per(&|n| n.ties), 100. * per(&|n| n.quiet), 100. * per(&|n| n.idle));
        println!("   per hunt: wall {:.1}  body {:.1}  water {:.2}  pit {:.2}  thorn {:.2}  fire kills {:.1}   amber at the end {:.0}", avg(&|n| n.ground[0] as f32), avg(&|n| n.ground[1] as f32), avg(&|n| n.ground[2] as f32), avg(&|n| n.ground[3] as f32), avg(&|n| n.ground[4] as f32), avg(&|n| n.ground[5] as f32), all.iter().map(|t| t.run.camp.amber as f32).sum::<f32>() / all.len() as f32);
        for (k, land) in ["hollow", "grotto", "frost", "brink", "heart"].into_iter().enumerate() {
            let of: Vec<&&Note> = notes.iter().filter(|n| (n.hunt - 1) / 5 == k as i32 && n.hunt < 20 || k == 4 && n.hunt == 20).collect();
            if of.is_empty() { continue }
            let a = |i: usize| of.iter().map(|n| n.ground[i] as f32).sum::<f32>() / of.len() as f32;
            println!("   {land:8} per hunt: wall {:.2}  body {:.2}  water {:.2}  pit {:.2}  thorn {:.2}  fire kills {:.2}  turns {:.1}  lost {:.1}", a(0), a(1), a(2), a(3), a(4), a(5), of.iter().map(|n| n.turns as f32).sum::<f32>() / of.len() as f32, of.iter().map(|n| n.lost as f32).sum::<f32>() / of.len() as f32);
        }
        let mut ways = [0; 6];
        notes.iter().flat_map(|n| &n.kills).for_each(|k| ways[k.0 as usize] += 1);
        println!("   kills by way: {}", WAYS.iter().map(|w| format!("{w:?} {}", ways[*w as usize])).collect::<Vec<_>>().join("  "));
        for (g, name) in GOALS.iter().chain(&[Goal::Elder, Goal::Hart]).map(|g| (*g, format!("{g:?}"))) {
            let of: Vec<&&Note> = notes.iter().filter(|n| n.goal == Some(g)).collect();
            if of.is_empty() { continue }
            let c = |o| 100 * of.iter().filter(|n| n.outcome == Some(o)).count() / of.len();
            println!("   {name:9} n={:3}  goal {:3}%  failed {:3}%  dead {:3}%  turns {:.1}  lost {:.1}", of.len(), c(Outcome::Goal), c(Outcome::Failed), c(Outcome::Dead), of.iter().map(|n| n.turns as f32).sum::<f32>() / of.len() as f32, of.iter().map(|n| n.lost as f32).sum::<f32>() / of.len() as f32);
        }
        for (name, on) in [("middle", [6, 7, 8, 9, 11, 12, 13, 14, 16, 17, 18, 19].as_slice()), ("elder 1", &[5]), ("elder 2", &[10]), ("elder 3", &[15])] {
            let of: Vec<&&Note> = notes.iter().filter(|n| on.contains(&n.hunt)).collect();
            if of.is_empty() { continue }
            let c = |o| 100. * of.iter().filter(|n| n.outcome == Some(o)).count() as f32 / of.len() as f32;
            println!("   {name:8} n={:3}  dead {:.0}%  turned back {:.0}%  lost {:.1}", of.len(), c(Outcome::Dead), c(Outcome::Failed), of.iter().map(|n| n.lost as f32).sum::<f32>() / of.len() as f32);
        }
        for h in [2, 5, 8, 11, 14, 17, 20] {
            let of: Vec<&&Note> = notes.iter().filter(|n| n.hunt == h).collect();
            if of.is_empty() { continue }
            let mut g = [0; 7];
            of.iter().flat_map(|n| &n.pack).for_each(|h| g[h.gift.map_or(6, |g| g as usize)] += 1);
            let who: Vec<usize> = BODIES.iter().map(|b| of.iter().flat_map(|n| &n.pack).filter(|h| h.body == *b).count()).collect();
            println!("   hunt {h:2}: bodies fox, shell, moth, boar, toad, newt {:?} of {}   killed {:?}", who, who.iter().sum::<usize>(), BODIES.map(|b| of.iter().flat_map(|n| &n.kills).filter(|k| k.1 == b).count()));
            println!("   hunt {h:2}: n={:3} dead {:3}%  hp {:.1}->{:.1}  oldest {:.1}  kinds {:.1}  stages {:.1}  gifts {}", of.len(), 100 * of.iter().filter(|n| n.outcome == Some(Outcome::Dead)).count() / of.len(), of.iter().map(|n| n.hp.0 as f32).sum::<f32>() / of.len() as f32,
                of.iter().map(|n| n.hp.1 as f32).sum::<f32>() / of.len() as f32, of.iter().filter_map(|n| n.pack.iter().map(|h| h.age).max()).sum::<i32>() as f32 / of.len() as f32, of.iter().map(|n| BODIES.iter().filter(|b| n.pack.iter().any(|h| h.body == **b)).count()).sum::<usize>() as f32 / of.len() as f32, of.iter().flat_map(|n| &n.pack).map(|h| h.stage() as f32).sum::<f32>() / of.iter().map(|n| n.foes).sum::<usize>() as f32,
                GIFTS.iter().map(|g| format!("{g:?}")).chain(["none".into()]).zip(g).map(|(n, c)| format!("{n} {c}")).collect::<Vec<_>>().join(" "));
        }
    }
}
