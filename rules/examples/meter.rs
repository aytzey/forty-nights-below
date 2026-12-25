//! Measures the balance: cargo run --release -p nights-rules --example meter -- [winters] [think|rush|blind|shy|shot|strike|slam|fire|kin|venom|still]…
#[path = "../tests/common/bot.rs"]
mod bot;
use bot::*;
use nights_rules::*;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let n = args.first().and_then(|a| a.parse().ok()).unwrap_or(24);
    for name in args.iter().skip(1) {
        let (bot, still) = match name.as_str() {
            "rush" => (Bot::Rush, false), "blind" => (Bot::Blind, false), "shy" => (Bot::Shy, false), "still" => (Bot::Think, true), "human" => (Bot::Human, false), "hstill" => (Bot::Human, true),
            "shot" => (Bot::Likes(Way::Shot), false), "strike" => (Bot::Likes(Way::Strike), false), "slam" => (Bot::Likes(Way::Slam), false),
            "fire" => (Bot::Likes(Way::Fire), false), "kin" => (Bot::Likes(Way::Kin), false), "venom" => (Bot::Likes(Way::Venom), false),
            _ => (Bot::Think, false),
        };
        let t0 = std::time::Instant::now();
        let all = many(n, bot, Rules { still }, HUNTS, None);
        let notes: Vec<&Note> = all.iter().flat_map(|t| &t.notes).collect();
        let avg = |f: &dyn Fn(&Note) -> f32| notes.iter().map(|n| f(n)).sum::<f32>() / notes.len().max(1) as f32;
        println!("== {name}: {}/{} won  ({:.0} s)", all.iter().filter(|t| t.won).count(), all.len(), t0.elapsed().as_secs_f32());
        for c in CLASSES {
            let mine: Vec<&Trip> = all.iter().filter(|t| t.run.hero.class == c).collect();
            println!("   {c:?}: won {}/{}  ended at hunt {:.1}  falls {:.1}  level {:.1}", mine.iter().filter(|t| t.won).count(), mine.len(), mine.iter().map(|t| t.run.hunt as f32).sum::<f32>() / mine.len() as f32,
                mine.iter().map(|t| t.run.falls as f32).sum::<f32>() / mine.len() as f32, mine.iter().map(|t| t.run.hero.level as f32).sum::<f32>() / mine.len() as f32);
        }
        println!("   turns {:.1}  foes {:.1}  kills {:.1}  lost {:.1}  burst>=2 {:.0}%  burst>=3 {:.0}%  open turns {:.0}%", avg(&|n| n.turns as f32), avg(&|n| n.foes as f32), avg(&|n| n.kills.len() as f32), avg(&|n| n.lost as f32),
            100. * avg(&|n| (n.burst > 1) as i32 as f32), 100. * avg(&|n| (n.burst > 2) as i32 as f32), 100. * notes.iter().map(|n| n.ties).sum::<i32>() as f32 / notes.iter().map(|n| n.threat.len() as i32).sum::<i32>() as f32);
        let mut ways = [0; 6];
        notes.iter().flat_map(|n| &n.kills).for_each(|k| ways[k.0 as usize] += 1);
        println!("   kills by way: {}", WAYS.iter().map(|w| format!("{w:?} {}", ways[*w as usize])).collect::<Vec<_>>().join("  "));
        for (g, name) in GOALS.iter().chain(&[Goal::Elder, Goal::Hart]).map(|g| (*g, format!("{g:?}"))) {
            let of: Vec<&&Note> = notes.iter().filter(|n| n.goal == Some(g)).collect();
            if of.is_empty() { continue }
            let c = |o| 100 * of.iter().filter(|n| n.outcome == Some(o)).count() / of.len();
            println!("   {name:9} n={:3}  goal {:3}%  failed {:3}%  dead {:3}%  turns {:.1}  lost {:.1}", of.len(), c(Outcome::Goal), c(Outcome::Failed), c(Outcome::Dead), of.iter().map(|n| n.turns as f32).sum::<f32>() / of.len() as f32, of.iter().map(|n| n.lost as f32).sum::<f32>() / of.len() as f32);
        }
        for h in [2, 5, 8, 11, 14, 17, 20] {
            let of: Vec<&&Note> = notes.iter().filter(|n| n.hunt == h).collect();
            if of.is_empty() { continue }
            let mut g = [0; 7];
            of.iter().flat_map(|n| &n.pack).for_each(|h| g[h.gift.map_or(6, |g| g as usize)] += 1);
            println!("   hunt {h:2}: n={:3} dead {:3}%  hp {:.1}->{:.1}  stages {:.1}  gifts {}", of.len(), 100 * of.iter().filter(|n| n.outcome == Some(Outcome::Dead)).count() / of.len(), of.iter().map(|n| n.hp.0 as f32).sum::<f32>() / of.len() as f32,
                of.iter().map(|n| n.hp.1 as f32).sum::<f32>() / of.len() as f32, of.iter().flat_map(|n| &n.pack).map(|h| h.stage() as f32).sum::<f32>() / of.iter().map(|n| n.foes).sum::<usize>() as f32,
                GIFTS.iter().map(|g| format!("{g:?}")).chain(["none".into()]).zip(g).map(|(n, c)| format!("{n} {c}")).collect::<Vec<_>>().join(" "));
        }
    }
}
