//! Throwaway questions.
#[path = "../tests/common/bot.rs"]
#[allow(dead_code)]
mod bot;
use bot::*;
use nights_rules::*;
use std::collections::BTreeMap;
fn main() {
    let c = std::sync::Mutex::new(BTreeMap::<String, i32>::new());
    std::thread::scope(|s| for i in 0..24u64 { let c = &c; s.spawn(move || {
        let mut m = BTreeMap::<String, i32>::new();
        let mut last: Option<Fight> = None;
        watched(CLASSES[i as usize % 3], 500 + i + i / 3, Bot::Human, Rules::default(), HUNTS, &mut |r| {
            let Some(f) = r.fight() else { last = None; return };
            let class = f.hero.class;
            *m.entry(format!("{class:?} turns")).or_default() += 1;
            last = Some(f.clone());
        });
        let _ = last;
        let mut c = c.lock().unwrap();
        for (k, v) in m { *c.entry(k).or_default() += v }
    }); });
    for (k, v) in c.into_inner().unwrap() { println!("{k:40} {v}") }
}
