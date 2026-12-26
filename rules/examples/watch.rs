//! One expedition of a careful hand as text, turn by turn: the field, what every beast wants, the best plans and what came of the first. watch [seed=1] [room, all if left out]
use nights_rules::{bot::*, *};

fn name(f: &Fight, id: u32) -> String {
    f.find(id).map_or(format!("#{id}"), |u| match &u.kind { Kind::Person(p) => p.name().into(), Kind::Beast(b) => format!("{}{}", b.body.name(), id) })
}
fn field(f: &Fight) {
    for y in 0..ROWS {
        let row: Vec<String> = (0..COLS).map(|x| {
            let h = Hex(x, y);
            let ground = match f.board.tile(h) { Tile::Ground => ".", Tile::Rock => "#", Tile::Water => "~", Tile::Thorn => "^", Tile::Ice => "*", Tile::Pit => "o" };
            format!("{:>5}", f.on(h).map_or(if f.fire[h.idx()] > 0 { "fire".into() } else { ground.into() }, |u| { let n = name(f, u.id); if u.man() { n[..3].to_uppercase() } else { format!("{}{}", &n[..2], u.id) } }))
        }).collect();
        println!("  {}{}", if y % 2 == 1 { "  " } else { "" }, row.join(""));
    }
    for u in f.units.iter().filter(|u| u.up) {
        let is: Vec<&str> = [(u.asleep, "asleep"), (u.pinned, "pinned"), (u.burning, "burning"), (u.poison > 0, "poisoned"), (u.marked > 0, "marked"), (u.hexed > 0, "hexed"), (u.runs.is_some(), "runs"), (u.weak, "weak"), (u.watch, "watches"), (u.brace, "braced"), (u.mirror, "mirror"), (u.broken, "broken"), (u.risen, "risen")].into_iter().filter(|x| x.0).map(|x| x.1).collect();
        let more = match &u.kind {
            Kind::Person(p) => format!("fear {} {} rest {:?}  {}", u.fear, p.skills.map(|s| s.name()).join("/"), u.rest, p.worn().map(|q| q.name()).collect::<Vec<_>>().join(", ")),
            Kind::Beast(b) => format!("{} {}  {}", ["young", "grown", "old"][b.stage()], b.kind(), f.intent(u.id).map_or("-".into(), |n| format!("wants {}: {:?}, {} at most", name(f, n.on), n.deed, n.most))),
        };
        println!("    {:12} {:2}/{:2} HP {}-{}  {more}  {}", name(f, u.id), u.hp, u.max, u.lo, u.hi, is.join(" "));
    }
}
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect();
    let (seed, only) = (a.first().copied().unwrap_or(1), a.get(1).map(|r| *r as usize));
    let mut run = Run::new(seed);
    let mut last = String::new();
    let won = CAREFUL.expedition(&mut run, &mut Dice(seed ^ 0x5eed), |r, ev| {
        if only.is_some_and(|o| o != r.layer) { return }
        for e in ev { println!("      {e:?}") }
        match &r.stage {
            Stage::Fight(_) if ev.is_empty() => {}
            Stage::Fight(f) => {
                let Next::You(id) = f.next() else { return };
                println!("\nroom {} round {}{}: {}, then {}", r.layer, f.round, if f.dark { " (dark)" } else { "" }, name(f, id), f.queue[1..].iter().map(|s| name(f, s.id)).collect::<Vec<_>>().join(", "));
                field(f);
                let all = CAREFUL.plans(f);
                for (w, a) in all.iter().take(5) {
                    let Act::Do(to, s) = a else { continue };
                    println!("    {w:7.1}  {}{}", if *to == f.find(id).unwrap().at { "stay".into() } else { format!("to {},{}", to.0, to.1) }, s.map_or(String::new(), |(k, h)| format!(", {} on {}", f.find(id).unwrap().person().unwrap().skills[k].name(), f.on(h).map_or(format!("{},{}", h.0, h.1), |u| name(f, u.id)))));
                }
            }
            s => { let now = format!("{s:?}"); if now != last { println!("\n==== layer {} {}", r.layer, now.chars().take(400).collect::<String>()); last = now } }
        }
    });
    println!("{}", if won { "WON" } else { "LOST" });
}
