//! Plays by hand in a terminal, one call at a time: cargo run --release -p nights-rules --example hand -- <save.json> [new,Lal,7] [w,3,2] [u,0,4,1] [s,<id>,3,3] [t,0,4,1] [e] [l] [go,1] [card,0] [forge,Swift,Hand] [buy,2] [next] …
use nights_rules::*;

fn show(r: &Run) {
    let hp = r.fight().map_or(r.hero.hp, |f| f.hero.hp);
    println!("hunt {}  {:?} level {} xp {}/{}  HP {}/{}  falls {}  lessons {:?}", r.hunt, r.hero.class, r.hero.level, r.hero.xp, r.hero.need(), hp, r.hero.max_hp, r.falls, r.lessons);
    println!("boons {:?} relics {:?} worn {:?}", r.hero.boons, r.hero.relics, r.hero.worn.iter().flatten().map(Item::name).collect::<Vec<_>>());
    match &r.stage {
        Stage::Fight(f) => board(f),
        Stage::Dusk(d) => {
            d.grown.iter().for_each(|(a, b)| println!("  grew {:8} {:?} age {} -> {} {:?}", b.name, b.body, a.age, b.age, b.gifts().collect::<Vec<_>>()));
            d.born.iter().for_each(|b| println!("  born {:8} {:?} {:?} because {:?}", b.cub.name, b.cub.body, b.cub.gifts().collect::<Vec<_>>(), b.why.as_ref().map(|w| (&w.0.name, w.1))));
            println!("  spoils xp {} amber {} parts {:?} prize {:?}", r.spoils.xp, r.spoils.amber, r.spoils.parts, r.spoils.prize);
        }
        Stage::Cards(c) => println!("cards {c:?}"),
        Stage::Relic(c) => println!("relics {c:?}"),
        Stage::Home => {
            println!("home: amber {} parts {:?} bag {:?} den {:?}", r.camp.amber, r.camp.parts, r.camp.bag, r.camp.den.iter().map(|h| (&h.name, h.body, h.gift)).collect::<Vec<_>>());
            r.camp.shelf.iter().enumerate().for_each(|(i, g)| if let Some(g) = g { println!("  shelf {i}: {} for {}", g.name(), g.worth()) });
            for (i, x) in r.roads.iter().enumerate() { println!("  road {i}: {:?} {:?} prize {:?}", x.goal, x.scene, x.prize) }
        }
        s => println!("{s:?}"),
    }
}
/// Capitals are bodies, small letters the hexes their blows hit.
fn board(f: &Fight) {
    println!("turn {}/{} AP {} block {} poison {} {:?} {:?} scene {:?}", f.turn, f.night, f.ap, f.block, f.poison, f.board.goal, f.quest, f.play.as_ref().map(|p| (p.scene, p.dir, &p.hexes)));
    println!("tools {:?} lit {:?} coming {}", f.hero.tools, f.lit, f.coming.len());
    let key = |i: usize| (b'A' + i as u8) as char;
    println!("      {}", (0..COLS).map(|x| format!("{x:<6}")).collect::<String>());
    for y in 0..ROWS {
        print!("{y}  {}", if y % 2 == 1 { "   " } else { "" });
        for x in 0..COLS {
            let h = Hex(x, y);
            let mut s = if h == f.at { "@".into() } else if let Some(i) = f.units.iter().position(|u| u.at == h && u.up()) { key(i).to_string() } else { "".to_string() };
            s += match f.board.tile(h) { Tile::Ground => ".", Tile::Rock => "#", Tile::Water => "~", Tile::Thorn => "%", Tile::Ice => "=", Tile::Pit => "O" };
            if f.burning(h) { s += "^" }
            if f.spouts.contains(&h) { s += "!" }
            if f.threatened().contains(&h) { s += ">" }
            if f.tracks.contains(&h) { s += "?" }
            if f.board.sites.iter().zip(&f.lit).any(|(&o, l)| o == h && !l) { s += "$" }
            for (i, u) in f.units.iter().enumerate() { if f.marks(u).contains(&h) { s.push(key(i).to_ascii_lowercase()) } }
            print!("{s:<6}");
        }
        println!();
    }
    for (i, u) in f.units.iter().enumerate() {
        println!("  {} {:3} {:8} {:?} {}/{} age {} {:?}{}{}{} blow {:?} for {}", key(i), u.id(), u.hunter.name, u.hunter.body, u.hp, u.max_hp, u.hunter.age, u.hunter.gifts().collect::<Vec<_>>(), if u.friend { " YOURS" } else { "" }, if u.crowned { " CROWN" } else { "" }, if u.dazed { " stunned" } else { "" }, u.blow.map(|b| b.skill), u.blow.map_or(0, |b| f.force(u, b)));
    }
    for (i, k) in f.skills().iter().enumerate() { println!("  skill {i} {:?} {:?} costs {} rest {} at {:?}", k.skill, k.gifts.iter().flatten().collect::<Vec<_>>(), f.cost(i), f.rest[i], f.targets(i).iter().map(|h| (h.0, h.1)).collect::<Vec<_>>()) }
    let n = f.forecast();
    println!("  if the turn ends now: {:?}", n.events.iter().filter(|e| matches!(e, Event::Hurt(..) | Event::Die(..) | Event::Drain(_) | Event::Dark(_))).collect::<Vec<_>>());
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // A save of the game will do as well.
    let mut run: Option<Run> = std::fs::read_to_string(&args[0]).ok().map(|s| {
        let v: serde_json::Value = serde_json::from_str(&s).unwrap();
        serde_json::from_value(v.get("run").cloned().unwrap_or(v)).unwrap()
    });
    for a in &args[1..] {
        let p: Vec<&str> = a.split(',').collect();
        let n = |i: usize| p.get(i).and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
        if p[0] == "new" {
            run = Some(Run::new(*CLASSES.iter().find(|c| c.name() == p[1]).unwrap(), n(2) as u64));
            continue;
        }
        let r = run.as_mut().unwrap();
        let act = match p[0] {
            "w" => Some(Act::Walk(Hex(n(1), n(2)))),
            "u" => Some(Act::Use(n(1) as usize, if p.len() > 2 { Hex(n(2), n(3)) } else { r.fight().unwrap().at })),
            "s" => Some(Act::Send(n(1) as u32, Hex(n(2), n(3)))),
            "t" => Some(Act::Tool(n(1) as usize, if p.len() > 2 { Hex(n(2), n(3)) } else { r.fight().unwrap().at })),
            "e" => Some(Act::End),
            "l" => Some(Act::Leave),
            _ => None,
        };
        match p[0] {
            _ if act.is_some() => println!("{a}: {:?}", r.act(act.unwrap()).map(|e| e.into_iter().filter(|e| !matches!(e, Event::Mark(..) | Event::Walk(Who::Unit(_), _))).collect::<Vec<_>>())),
            "next" => { if r.fight().is_some() { r.leave() } else { r.proceed() } }
            "go" => r.go(n(1) as usize),
            "card" => r.choose_card(n(1) as usize, n(2) as usize),
            "relic" => r.choose_relic(n(1) as usize),
            "buy" => { r.buy(n(1) as usize); }
            "forge" => { for i in Item::all().filter(|i| i.gift.name() == p[1] && i.slot.name() == p[2]) { r.forge(i); } }
            "along" => { r.take_along(n(1) as u32); }
            _ => println!("{a}: what?"),
        }
    }
    let r = run.unwrap();
    show(&r);
    std::fs::write(&args[0], serde_json::to_string(&r).unwrap()).unwrap();
}
