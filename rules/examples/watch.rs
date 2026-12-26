//! One fight as text: the field, what every beast will do, and what came of it. watch [seed=1] [layer=0] [planner] ["orders"]
//! Everything before that layer is played by a careful hand. Without orders the fight too. With orders it is yours: they are parted by `;`,
//! "Wren at 1,2" before round 1, then "Wren 2,1 Pin 5,2", "Bram stay Brace", "Hazel 0,3". A "?" shows what the last one would do and doesn't do it.
use nights_rules::{bot::*, *};

fn name(f: &Fight, id: u32) -> String {
    f.find(id).map_or(format!("#{id}"), |u| match &u.kind { Kind::Person(p) => p.name().into(), Kind::Beast(b) => format!("{}{}", b.body.name(), id) })
}
fn field(f: &Fight) {
    println!("      {}", (0..COLS).map(|x| format!("{x:>6}")).collect::<String>());
    for y in 0..ROWS {
        let row: String = (0..COLS).map(|x| {
            let h = Hex(x, y);
            let ground = match f.board.tile(h) { Tile::Ground => ".", Tile::Rock => "ROCK", Tile::Water => "water", Tile::Thorn => "thorn", Tile::Ice => "ice", Tile::Pit => "PIT" };
            format!("{:>6}", f.on(h).map_or(if f.fire[h.idx()] > 0 { "fire".into() } else { ground.into() }, |u| { let n = name(f, u.id); if u.man() { n.to_uppercase() } else { format!("{}{}", &n[..3], u.id) } }))
        }).collect();
        println!("   {y}  {}{row}", if y % 2 == 1 { "   " } else { "" });
    }
    let signs = f.signs();
    for u in f.units.iter().filter(|u| u.up) {
        let is: Vec<String> = [(u.asleep, "asleep"), (u.pinned, "pinned"), (u.wet, "in the water"), (u.burning, "burning"), (u.poison > 0, "poisoned"), (u.hexed > 0, "hexed"), (u.runs.is_some(), "runs"), (u.weak, "weak"), (u.watch, "watches"), (u.brace, "braced"), (u.broken, "broken"), (u.risen, "risen")].into_iter().filter(|x| x.0).map(|x| x.1.into()).collect();
        let more = match &u.kind {
            Kind::Person(p) => format!("fear {}  {}  {}", u.fear, p.skills.iter().zip(u.rest).filter_map(|(s, r)| s.map(|s| if r > 0 { format!("{} ({r})", s.name()) } else { s.name().into() })).collect::<Vec<_>>().join(", "), p.worn().map(|q| q.name()).collect::<Vec<_>>().join(", ")),
            Kind::Beast(b) => format!("{} {}{}  {}", ["young", "grown", "old"][b.stage()], b.kind(), b.gift.map_or(String::new(), |g| format!(" {}", g.name())), signs.iter().filter(|s| s.id == u.id).map(|s| format!("{}: {}", s.order, match &s.does {
                Does::Hits { hits, deed, most, .. } => format!("{} hits {}, {most} at most{}", if let Deed::Trick(t) = deed { t.name() } else { "bite" }, hits.iter().map(|&h| name(f, h)).collect::<Vec<_>>().join(" and "), s.pit.map_or(String::new(), |t| format!(", {} INTO THE PIT", name(f, t)))),
                other => format!("{other:?}").to_lowercase(),
            })).collect::<Vec<_>>().join("  ")),
        };
        println!("    {:12} {},{} {:2}/{:2} HP hits {}-{}  {more}  {}", name(f, u.id), u.at.0, u.at.1, u.hp, u.max, u.lo, u.hi, is.join(" "));
    }
}
/// What happened, a line each, without what everybody sees anyway.
fn told(f: &Fight, ev: &[Event]) {
    for e in ev {
        let n = |id: &u32| name(f, *id);
        let line = match e {
            Event::Turn(_) => continue,
            Event::Round(r) => format!("-- round {r}"),
            Event::Walk(id, p) => format!("{} walks to {},{}", n(id), p.last().unwrap().0, p.last().unwrap().1),
            Event::Leap(id, h) => format!("{} leaps to {},{}", n(id), h.0, h.1),
            Event::Cast(id, d, h) => format!("{}: {} at {},{}", n(id), match d { Deed::Bite => "bite", Deed::Trick(t) => t.name(), Deed::Skill(s) => s.name() }, h.0, h.1),
            Event::Hurt { id, much, left, crit, half, .. } => format!("{} loses {much}{}{}, {left} left", n(id), if *crit { " (critical)" } else { "" }, if *half { " (half)" } else { "" }),
            Event::Shove(id, p, c, _) => format!("{} is moved to {},{} {}", n(id), p.last().unwrap().0, p.last().unwrap().1, match c { Crash::Free => "", Crash::Rock => "against the rock", Crash::Body(_) => "into the next one", Crash::Water => "into the water", Crash::Pit => "INTO THE PIT" }),
            Event::Ruse(r, by) => format!("*** {} ({})", r.name(), n(by)),
            Event::Die(id) => format!("{} is dead", n(id)),
            Event::Down(id) => format!("{} is DOWN", n(id)),
            other => format!("{other:?}"),
        };
        println!("      {line}");
    }
}
fn say(f: &Fight, id: u32, a: Act) -> String {
    let (u, Act::Do(to, s)) = (f.find(id).unwrap(), a);
    format!("{} {}{}", name(f, id), if to == u.at { "stay".into() } else { format!("{},{}", to.0, to.1) }, s.map_or(String::new(), |(k, h)| format!(" {} {}", u.person().unwrap().skills[k].unwrap().name(), f.on(h).map_or(format!("{},{}", h.0, h.1), |u| name(f, u.id)))))
}
fn hex(w: &str) -> Hex {
    let (x, y) = w.split_once(',').expect("a hex is x,y");
    Hex(x.parse().unwrap(), y.parse().unwrap())
}
/// One order of a hand game. False when it was only a question.
fn by_hand(f: &mut Fight, order: &str) {
    let ask = order.ends_with('?');
    let w: Vec<&str> = order.trim_end_matches('?').split_whitespace().collect();
    let id = f.units.iter().find(|u| u.man() && name(f, u.id).eq_ignore_ascii_case(w[0])).unwrap_or_else(|| panic!("nobody is called {}", w[0])).id;
    if w[1] == "at" { assert!(f.place(id, hex(w[2])), "{order}: not there"); return }
    if f.next() == Next::Place { let ev = f.open(); told(f, &ev); }
    assert!(f.pick(id), "{order}: not their turn");
    let u = f.find(id).unwrap();
    let to = if w[1] == "stay" { u.at } else { hex(w[1]) };
    let use_ = w.get(2..).filter(|w| !w.is_empty()).map(|w| {
        let last = w.last().unwrap();
        let (skill, at) = if last.contains(',') { (w[..w.len() - 1].join(" "), hex(last)) } else { (w.join(" "), to) };
        (u.person().unwrap().skills.iter().position(|s| s.is_some_and(|s| s.name().eq_ignore_ascii_case(&skill))).unwrap_or_else(|| panic!("{order}: no such skill")), at)
    });
    let a = Act::Do(to, use_);
    println!("  > {}{}", say(f, id, a), if ask { " ?" } else { "" });
    if ask {
        let Some(g) = f.after(a, 2) else { println!("      can't: {:?}", f.clone().act(a)); return };
        told(&g, g.told());
        for s in g.signs() { println!("      then {} {}", name(f, s.id), match &s.does { Does::Hits { hits, deed, most, .. } => format!("{deed:?} on {}, {most} at most{}", hits.iter().map(|&h| name(f, h)).collect::<Vec<_>>().join(" and "), s.pit.map_or(String::new(), |t| format!(", {} INTO THE PIT", name(f, t)))), o => format!("{o:?}") }) }
        return;
    }
    let ev = f.act(a).unwrap_or_else(|e| panic!("{order}: {e}"));
    told(f, &ev);
    while let Next::Other(_) = f.next() { let ev = f.step(); told(f, &ev) }
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n: Vec<usize> = a.iter().filter_map(|v| v.parse().ok()).collect();
    let (seed, layer) = (n.first().copied().unwrap_or(1) as u64, n.get(1).copied().unwrap_or(0));
    let bot = if a.iter().any(|a| a == "planner") { PLANNER } else { CAREFUL };
    let hand = a.iter().find(|a| a.contains(' ') || a.is_empty());
    let (mut run, mut dice) = (Run::new(seed), Dice(seed ^ 0x5eed));
    // A copy as it was when the fight of that layer began.
    let mut begun: Option<Fight> = None;
    let mut shown = 0;
    bot.expedition(&mut run, &mut dice, |r, ev| {
        let Stage::Fight(f) = &r.stage else { return };
        if r.layer != layer || f.over.is_some() && ev.is_empty() { return }
        if begun.is_none() { begun = Some((**f).clone()) }
        if hand.is_some() { return }
        told(f, ev);
        if ev.is_empty() && let Next::You(_) = f.next() {
            if shown != f.round { shown = f.round; field(f) }
            let (id, a) = bot.order(f, &mut Dice(1));
            println!("  > {}", say(f, id, a));
        }
    });
    let (Some(mut f), Some(orders)) = (begun, hand) else { return };
    field(&f);
    let mut round = 0;
    for o in orders.split(';').map(str::trim).filter(|o| !o.is_empty()) {
        by_hand(&mut f, o);
        if f.over.is_none() && f.round != round && f.round > 0 { round = f.round; field(&f) }
    }
}
