//! What every card, relic, piece and tool is worth: winters that start with it against winters that don't. cargo run --release -p nights-rules --example worth -- [winters] [think|human] [boon+skill+relic+item+tool] [names …]
#[path = "../tests/common/bot.rs"]
#[allow(dead_code)]
mod bot;
use bot::*;
use nights_rules::*;

fn name(x: Extra) -> String {
    match x { Extra::Item(i) => i.name(), Extra::Boon(b) => b.name().into(), Extra::Skill(s) => s.name().into(), Extra::Relic(r) => r.name().into(), Extra::Tool(t) => t.name().into() }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let n = args.first().and_then(|a| a.parse().ok()).unwrap_or(48);
    let bot = if args.get(1).is_some_and(|a| a == "think") { Bot::Think } else { Bot::Human };
    let kind = args.get(2).map_or("", |s| s.as_str());
    let mut all: Vec<Option<Extra>> = vec![None];
    if kind.contains("boon") { all.extend(BOONS.map(|b| Some(Extra::Boon(b)))) }
    if kind.contains("skill") { all.extend(BODIES.map(|b| Some(Extra::Skill(b.skill())))) }
    if kind.contains("relic") { all.extend(RELICS.map(|r| Some(Extra::Relic(r)))) }
    if kind.contains("item") { all.extend(Item::all().map(|i| Some(Extra::Item(i)))) }
    if kind.contains("tool") { all.extend(TOOLS.map(|t| Some(Extra::Tool(t)))) }
    // Or only those named.
    if args.len() > 3 { all.retain(|x| x.is_none_or(|x| args[3..].iter().any(|a| name(x).to_lowercase().contains(&a.to_lowercase())))) }
    let mut rows = vec![];
    for x in all {
        let t = many(n, bot, Rules { extra: x, ..Default::default() }, HUNTS, None);
        let notes: Vec<&Note> = t.iter().flat_map(|t| &t.notes).collect();
        let k = notes.len() as f32;
        let used = match x {
            Some(Extra::Skill(s)) => notes.iter().map(|n| n.used[s as usize]).sum::<i32>() as f32 / notes.iter().filter(|n| n.known[s as usize]).count().max(1) as f32,
            Some(Extra::Tool(s)) => notes.iter().flat_map(|n| &n.tools).filter(|t| **t == s).count() as f32 / k,
            _ => 0.,
        };
        let per = CLASSES.map(|c| { let m: Vec<_> = t.iter().filter(|t| t.run.hero.class == c).collect(); 100 * m.iter().filter(|t| t.won).count() / m.len().max(1) });
        rows.push((notes.iter().map(|n| n.lost as f32).sum::<f32>() / k, x, 100 * t.iter().filter(|t| t.won).count() / n, per, t.iter().map(|t| t.run.falls as f32).sum::<f32>() / n as f32, used));
    }
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (lost, x, won, per, falls, used) in rows {
        let name = x.map_or("== nothing".into(), name);
        println!("{name:16} won {won:3}%  {per:?}  falls {falls:.1}  lost per hunt {lost:.2}  used per hunt {used:.1}");
    }
}
