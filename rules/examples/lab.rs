//! Throwaway questions.
#[path = "../tests/common/bot.rs"]
#[allow(dead_code)]
mod bot;
use bot::*;
use nights_rules::*;
use std::collections::BTreeMap;
fn main() {
    let c = std::sync::Mutex::new(BTreeMap::<String, i32>::new());
    std::thread::scope(|s| for i in 0..12u64 { let c = &c; s.spawn(move || {
        let mut m = BTreeMap::<String, i32>::new();
        watched(CLASSES[i as usize % 3], 500 + i, Bot::Human, Rules::default(), HUNTS, &mut |r| {
            let Some(f) = r.fight() else { return };
            if f.over.is_some() { return }
            let class = f.hero.class;
            *m.entry(format!("{class:?} turns")).or_default() += 1;
            for u in f.units.iter().filter(|u| u.foe()) {
                *m.entry("foes".into()).or_default() += 1;
                *m.entry(format!("foes shell {} flies {}", u.hunter.has(Gift::Shell), u.hunter.flies())).or_default() += 1;
                *m.entry(format!("body {:?}", u.hunter.body)).or_default() += 1;
                if u.at.near().any(|h| !matches!(f.board.tile(h), Tile::Ground | Tile::Rock)) { *m.entry("foes beside own ground".into()).or_default() += 1; }
            }
            // One walk, then the attack.
            let mut seen = std::collections::BTreeSet::new();
            for g in f.reach().into_iter().filter_map(|(h, _)| f.after(Act::Walk(h))).chain([f.clone()]) {
                for i in 0..2 { if !g.ready(i) { continue } for h in g.targets(i) {
                    let mut g = g.clone();
                    let Ok(ev) = g.act(Act::Use(i, h)) else { continue };
                    let n = f.unit_at(h).map_or(0, |u| u.id());
                    for e in ev { match e { Event::Shove(Who::Unit(_), _, to, k) => { seen.insert((i, format!("{k:?}{}", if g.board.tile(to) == Tile::Thorn { " thorn" } else { "" }), n)); } _ => {} } }
                } }
            }
            let kinds: std::collections::BTreeSet<_> = seen.iter().map(|s| (s.0, s.1.clone())).collect();
            for (i, k) in kinds { *m.entry(format!("{class:?} skill {i} can {k}")).or_default() += 1; }
        });
        let mut c = c.lock().unwrap();
        for (k, v) in m { *c.entry(k).or_default() += v }
    }); });
    for (k, v) in c.into_inner().unwrap() { println!("{k:40} {v}") }
}
