//! The number tables of docs/DESIGN.md, straight from the rules.
use nights_rules::*;

fn table(head: &str, rows: impl IntoIterator<Item = Vec<String>>) -> String {
    let line = |c: Vec<String>| format!("| {} |\n", c.join(" | "));
    let head: Vec<String> = head.split('/').map(String::from).collect();
    line(head.clone()) + &line(vec!["---".into(); head.len()]) + &rows.into_iter().map(line).collect::<String>()
}
fn or(n: i32, none: &str) -> String {
    if n == 0 { none.into() } else { n.to_string() }
}
pub fn tables() -> Vec<String> {
    let known = CLASSES.into_iter().flat_map(|c| c.kit().map(|s| (c.name().to_string(), s)));
    let learned = BODIES.into_iter().map(|b| (b.name().to_string(), b.skill()));
    vec![
        table("killed by/child has/can't be hurt by/hurt double by/what it does/worn on a skill/worn as a coat", WAYS.map(|w| {
            let g = w.gift();
            vec![w.name().into(), g.name().into(), w.name().into(), g.weak().map_or("nothing, it bursts", |w| w.name()).into(), g.text().split(". ").filter(|t| !t.contains("can't hurt it")).collect::<Vec<_>>().join(". ").trim_end_matches('.').into(), g.graft().into(), g.worn().into()]
        })),
        table("beast/HP/bite/steps/reach/own trait/skill when grown", BODIES.into_iter().chain([Body::Hart]).map(|b| {
            let h = Hunter::new(0, b, None);
            vec![b.name().into(), h.max_hp().to_string(), h.bite().to_string(), h.speed().to_string(), h.range().to_string(), h.gifts().next().map_or("none of its own", Gift::name).into(), b.skill().name().into()]
        })),
        table("skill/from/AP/rests/range/damage/way/text", known.chain(learned).map(|(who, s)| {
            let way = if s.damage() == 0 { "" } else { Known::plain(s).way().name() };
            vec![s.name().into(), who, s.cost().to_string(), or(s.rest(), "no"), s.range().to_string(), or(s.damage(), "none"), way.into(), s.text().into()]
        })),
        table("boon/text", BOONS.map(|b| vec![b.name().into(), b.text().into()])),
        table("relic/gives/takes", RELICS.map(|r| vec![r.name().into(), r.text().0.into(), r.text().1.into()])),
        table("tool/price/text", TOOLS.map(|t| vec![t.name().into(), t.worth().to_string(), t.text().into()])),
        table("goal/text", [Goal::Alpha, Goal::Lanterns, Goal::Stones, Goal::Cage, Goal::Elder, Goal::Hart].map(|g| vec![g.name().into(), g.text().into()])),
    ]
}
