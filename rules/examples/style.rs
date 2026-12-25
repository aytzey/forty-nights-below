//! Does the pack tell how somebody fights? cargo run --release -p nights-rules --example style -- [winters]
#[path = "../tests/common/bot.rs"]
#[allow(dead_code)]
mod bot;
use bot::*;
use nights_rules::*;

fn main() {
    let n = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(18);
    let mut all: Vec<(Bot, Vec<Trip>)> = WAYS.iter().map(|&w| Bot::Likes(w)).chain([Bot::Shy, Bot::Think]).map(|b| (b, many(n, b, Rules::default(), 10, match b { Bot::Likes(w) => master(w), Bot::Shy => Some(Class::Lal), _ => None }))).collect();
    for (b, trips) in &mut all {
        print!("{:16}", format!("{b:?}"));
        for h in [3, 6, 10] {
            let packs: Vec<&Vec<Hunter>> = trips.iter().flat_map(|t| &t.notes).filter(|x| x.hunt == h).map(|x| &x.pack).collect();
            let all: Vec<&Hunter> = packs.iter().flat_map(|p| p.iter()).collect();
            let share = |f: &dyn Fn(&Hunter) -> bool| 100 * all.iter().filter(|x| f(x)).count() / all.len().max(1);
            let hit = match b { Bot::Likes(w) => 100 * packs.iter().filter(|p| {
                let c = |g: Gift| p.iter().filter(|x| x.gifts().any(|o| o == g)).count();
                GIFTS.iter().max_by_key(|&&g| (c(g), g == w.gift())).is_some_and(|&g| g == w.gift())
            }).count() / packs.len().max(1), _ => 0 };
            print!("  h{h}: fast {:2}% told {hit:3}% {}", share(&fast), GIFTS.iter().map(|&g| format!("{}{:2}", &format!("{g:?}")[..2], share(&|x| x.gift == Some(g)))).collect::<Vec<_>>().join(" "));
        }
        let kills: Vec<Way> = trips.iter().flat_map(|t| &t.notes).flat_map(|x| x.kills.iter().map(|k| k.0)).collect();
        let t: Vec<&(i32, i32, i32, i32, i32)> = trips.iter().flat_map(|t| &t.notes).flat_map(|x| &x.threat).filter(|t| t.0 > 1 && t.0 < 4).collect();
        let r = |a: i32, b: i32| 100 * a / b.max(1);
        let fk = trips.iter().flat_map(|t| &t.notes).flat_map(|x| x.kills.iter()).filter(|k| k.1 == Body::Fox || k.2 == Some(Gift::Swift)).count(); let fs = trips.iter().flat_map(|t| &t.notes).flat_map(|x| x.pack.iter()).filter(|h| fast(h)).count(); let ss = trips.iter().flat_map(|t| &t.notes).map(|x| x.pack.len()).sum::<usize>() - fs;
        print!("\n{:16}  killed: fast {}%  slow {}%", "", 100 * fk / fs.max(1), 100 * (kills.len() - fk) / ss.max(1));
        println!("\n{:16}  own way {:2}% of kills   marked in turns 2-3: fast {:2}%  slow {:2}%", "", match b { Bot::Likes(w) => 100 * kills.iter().filter(|k| *k == w).count() / kills.len(), _ => 0 }, r(t.iter().map(|t| t.1).sum(), t.iter().map(|t| t.2).sum()), r(t.iter().map(|t| t.3).sum(), t.iter().map(|t| t.4).sum()));
    }
}
