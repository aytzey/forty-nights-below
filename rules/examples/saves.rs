//! Writes a save of every kind of page a careful hand comes to: saves <folder> [seed=7] [expeditions=2]
use nights_rules::{bot::*, *};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (dir, seed, n) = (&a[0], a.get(1).map_or(7, |v| v.parse().unwrap()), a.get(2).map_or(2, |v| v.parse().unwrap()));
    std::fs::create_dir_all(dir).unwrap();
    let mut run = Run::new(seed);
    let mut dice = Dice(seed ^ 0x5eed);
    let mut last = String::new();
    let keep = |r: &Run, last: &mut String| {
        let name = match &r.stage {
            // Every round of a fight, when it is your turn.
            Stage::Fight(f) => if let Next::You(_) | Next::Place = f.next() { format!("{}-fight-r{}", r.layer, f.round) } else { return },
            Stage::Home => "0-home".into(),
            Stage::Path => format!("{}-path", r.layer),
            Stage::Spoils { take, .. } => format!("{}-spoils-{take}", r.layer),
            Stage::Strange(t) => format!("{}-{}", r.layer, t.name().to_lowercase().replace(' ', "-")),
            Stage::Camp => "2-camp".into(),
            Stage::Night(_) => format!("{}-night", r.layer),
            Stage::End(f) => format!("5-end-{f:?}").to_lowercase(),
            Stage::Spring(_) => "6-spring".into(),
        };
        let name = format!("{}-{name}", r.trip);
        if *last == name { return }
        std::fs::write(format!("{dir}/{name}.json"), format!("{{\"version\":17,\"learnt\":{},\"run\":{}}}", u64::MAX >> 1, serde_json::to_string(r).unwrap())).unwrap();
        *last = name;
    };
    for _ in 0..n {
        keep(&run, &mut last);
        let _ = CAREFUL.expedition(&mut run, &mut dice, |r, _| keep(r, &mut last));
        keep(&run, &mut last);
        run.wake();
        keep(&run, &mut last);
        run.wake();
    }
}
