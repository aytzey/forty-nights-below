//! Writes a save for every kind of page, to look at: cargo run --release -p nights-rules --example stage -- <folder>
#[path = "../tests/common/bot.rs"]
#[allow(dead_code)]
mod bot;
use bot::*;
use nights_rules::*;
use std::collections::HashMap;

/// What there is to see in this moment, if anything.
fn names(r: &Run) -> Vec<String> {
    let mut v = vec![];
    let land = ["hollow", "grotto", "frost", "brink", "heart"][r.land()];
    match &r.stage {
        Stage::Fight(f) if f.over.is_none() => {
            let class = format!("{:?}", r.hero.class).to_lowercase();
            let goal = format!("{:?}", f.board.goal).to_lowercase();
            if f.turn == 1 { v.extend([format!("fight-{land}"), format!("goal-{goal}"), format!("first-{class}")]) }
            if f.turn == 3 { v.extend([format!("turn3-{land}"), format!("turn3-{class}")]) }
            if f.turn == 1 && let Some(p) = &f.play { v.push(format!("scene-{:?}", p.scene).to_lowercase()) }
            if f.quest == Quest::Won { v.push("done".into()) }
            if f.turn > f.night { v.push("late".into()) }
            if goal == "elder" && f.units.iter().any(|u| u.reared > 0) { v.push(format!("elder-rears-{land}")) }
            if goal == "hart" && f.units.iter().any(|u| u.reared > 0) { v.push("hart-rears".into()) }
            if f.hero.hp < 4 { v.push("nearly-dead".into()) }
        }
        Stage::Dusk(d) => {
            let ways = d.dead.iter().map(|x| x.1 as usize).collect::<std::collections::HashSet<_>>().len();
            v.push(match d.dead.len() { 0 => "dusk-none", 1..3 => "dusk-few", 3..7 if ways > 2 => "dusk-mixed", 3..7 => "dusk", _ => "dusk-many" }.into());
            if d.fell { v.push("dusk-fell".into()) }
            if !r.spoils.kin.is_empty() { v.push("dusk-kin".into()) }
            if r.hunt == 2 { v.push("dusk-first".into()) }
        }
        Stage::Cards(c) => v.push(if c.iter().any(|c| matches!(c, Card::Skill(_))) && r.hero.learned.len() >= r.hero.slots() { "cards-full" } else { "cards" }.into()),
        Stage::Relic(_) => v.push("relic".into()),
        Stage::Page(i) => v.push(format!("page-{i}")),
        Stage::Home => {
            v.push(format!("home-{}", r.hunt));
            if GIFTS.iter().any(|&g| r.camp.parts[g as usize] >= PIECE) { v.push("home-forge".into()) }
            if r.camp.den.len() >= 2 { v.push("home-den".into()) }
        }
        Stage::Mercy => v.push("mercy".into()),
        Stage::End(won) => v.push(format!("end-{}", if *won { "won" } else { "lost" })),
        _ => {}
    }
    v
}
fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("a folder"));
    std::fs::create_dir_all(&dir).unwrap();
    let mut kept: HashMap<String, usize> = HashMap::new();
    let all = std::sync::Mutex::new(vec![]);
    std::thread::scope(|s| {
        for i in 0..9u64 {
            let all = &all;
            s.spawn(move || {
                let mut mine = vec![];
                watched(CLASSES[i as usize % 3], 40 + i, if i < 6 { Bot::Think } else { Bot::Human }, Rules::default(), HUNTS, &mut |r| {
                    for n in names(r) { if !mine.iter().any(|m: &(String, String)| m.0 == n) { mine.push((n, serde_json::to_string(r).unwrap())) } }
                });
                all.lock().unwrap().push((i, mine));
            });
        }
    });
    let mut all = all.into_inner().unwrap();
    all.sort_by_key(|a| a.0);
    for (_, mine) in all { for (name, run) in mine {
        if *kept.entry(name.clone()).and_modify(|n| *n += 1).or_insert(1) > 1 { continue }
        let save = format!(r#"{{"version":14,"begun":true,"pages":0,"learnt":18446744073709551615,"run":{run}}}"#);
        std::fs::write(dir.join(format!("{name}.json")), save).unwrap();
    } }
    println!("{} saves", kept.len());
}
