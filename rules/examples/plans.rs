//! How many good plans does a turn have? Every first step is played out as well as it can be, and plans count as two when somebody else dies or something else gets done.
#[path = "../tests/common/bot.rs"]
#[allow(dead_code)]
mod bot;
use bot::*;
use nights_rules::*;

fn main() {
    let n: usize = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(6);
    let seen = std::sync::Mutex::new(vec![]);
    std::thread::scope(|s| for i in 0..n {
        let seen = &seen;
        s.spawn(move || {
            let mut k = i;
            watched(CLASSES[i % 3], 2000 + i as u64, Bot::Think, Rules { rash: true, ..Default::default() }, HUNTS, &mut |run| {
                let Some(f) = run.fight().filter(|f| f.over.is_none()) else { return };
                k += 1;
                if k % 5 == 0 { let c = choices(f); seen.lock().unwrap().push((f.turn, c)) }
            });
        });
    });
    let all = seen.into_inner().unwrap();
    for (name, from, to) in [("turn 1", 1, 1), ("turns 2-3", 2, 3), ("turns 4-6", 4, 6), ("later", 7, 99), ("all", 1, 99)] {
        let of: Vec<_> = all.iter().filter(|k| (from..=to).contains(&k.0)).collect();
        let n = of.len().max(1);
        println!("{name:10} n={n:4}  one plan {:2}%  two {:2}%  three or more {:2}%", 100 * of.iter().filter(|k| k.1 < 2).count() / n, 100 * of.iter().filter(|k| k.1 == 2).count() / n, 100 * of.iter().filter(|k| k.1 > 2).count() / n);
    }
}
