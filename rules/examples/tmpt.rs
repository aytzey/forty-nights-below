#[path = "../tests/common/bot.rs"]
#[allow(dead_code)]
mod bot;
use bot::*;
use nights_rules::*;
use std::collections::BTreeMap;
fn main() {
    for (name, b) in [("human", Bot::Human), ("think", Bot::Think)] {
        let t = many(96, b, Rules { rash: true, ..Default::default() }, HUNTS, None);
        for (k, f) in [("middle", (|n: &Note| n.hunt % 5 != 0) as fn(&Note) -> bool), ("elder", |n| n.hunt % 5 == 0 && n.hunt < 20), ("hart", |n| n.hunt == 20)] {
            let ns: Vec<&Note> = t.iter().flat_map(|t| &t.notes).filter(|n| f(n)).collect();
            let mut m: BTreeMap<String, i32> = BTreeMap::new();
            for n in &ns { for (w, h) in &n.toll { let w = if BODIES.iter().chain([&Body::Hart]).any(|b| w.starts_with(b.name())) { if w.contains("crowned") {"crowned beast"} else {"beast"} } else { w.as_str() }; *m.entry(w.into()).or_default() += h; } }
            let all: i32 = m.values().sum();
            let mut v: Vec<_> = m.into_iter().collect(); v.sort_by_key(|k| -k.1);
            let late = ns.iter().filter(|n| n.turns > 6).count() * 100 / ns.len();
            println!("{name} {k}: lost {:.1} a hunt, turns {:.1}, past the dark {late}%: {}", all as f32 / ns.len() as f32, ns.iter().map(|n| n.turns).sum::<i32>() as f32 / ns.len() as f32, v.iter().map(|(w, h)| format!("{w} {}%", h * 100 / all)).collect::<Vec<_>>().join(", "));
        }
    }
}
