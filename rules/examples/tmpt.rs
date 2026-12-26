#[path = "../tests/common/bot.rs"]
#[allow(dead_code)]
mod bot;
use bot::*;
use nights_rules::*;
fn main() {
    let n: u64 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(96);
    for (name, b, r) in [("human", Bot::Human, false), ("think", Bot::Think, false), ("rush", Bot::Rush, false), ("coward", Bot::Coward, false)] {
        if !std::env::args().skip(2).any(|a| a == name) { continue }
        let t = many(n as _, b, Rules { rash: r, ..Default::default() }, HUNTS, None);
        let won = |t: &[&Trip]| 100 * t.iter().filter(|t| t.won).count() / t.len().max(1);
        print!("{name:6} won {:3}% (", won(&t.iter().collect::<Vec<_>>()));
        for c in CLASSES { print!("{c:?} {} ", won(&t.iter().filter(|t| t.run.hero.class == c).collect::<Vec<_>>())); }
        print!(") dead");
        for h in [5, 10, 15, 20] { let ns: Vec<_> = t.iter().flat_map(|t| &t.notes).filter(|n| n.hunt == h).collect(); print!(" {}", 100 * ns.iter().filter(|n| n.outcome == Some(Outcome::Dead)).count() / ns.len().max(1)); }
        for (k, f) in [("elder", (|n: &Note| n.hunt % 5 == 0 && n.hunt < 20) as fn(&Note) -> bool), ("hart", |n| n.hunt == 20)] {
            let ns: Vec<&Note> = t.iter().flat_map(|t| &t.notes).filter(|n| f(n)).collect();
            let sum = |w: &str| ns.iter().flat_map(|n| &n.toll).filter(|x| x.0.contains(w)).map(|x| x.1).sum::<i32>() as f32;
            let all = sum("").max(1.);
            print!(" | {k} lost {:.1} dark {:.0}% boss {:.0}% turns {:.1}", all / ns.len().max(1) as f32, 100. * sum("dark") / all, 100. * sum("crowned") / all, ns.iter().map(|n| n.turns).sum::<i32>() as f32 / ns.len().max(1) as f32);
        }
        println!();
    }
}
