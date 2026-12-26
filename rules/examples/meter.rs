//! Plays many expeditions with bots and prints what happened. meter [expeditions=1200] [seed=1]
use nights_rules::{bot::*, *};

#[derive(Default, Clone)]
struct Tally { runs: u32, won: u32, rounds: u32, turns: u32, fights: u32, dead: u32, killed: u32, fled: u32, changed: u32, edge: u32, breaks: u32, rises: u32, depth: [u32; 8], hp: [f32; 8], here: [u32; 8], parts: u32 }

fn play(bot: Bot, seed: u64) -> Tally {
    let mut t = Tally { runs: 1, ..Default::default() };
    let mut run = Run::new(seed);
    let mut dice = Dice(seed ^ 0x5eed);
    let mut last = usize::MAX;
    let won = bot.expedition(&mut run, &mut dice, |r, ev| {
        if let Some(f) = r.fight() {
            if last != r.layer { last = r.layer; t.fights += 1; t.here[r.layer] += 1; t.hp[r.layer] += r.people.iter().map(|p| if p.dead { 0. } else { p.hp as f32 / p.max_hp() as f32 }).sum::<f32>() / 3. }
            let _ = f;
        }
        for e in ev { match e {
            Event::Round(_) => t.rounds += 1,
            Event::Turn(id) if *id > FOLK => t.turns += 1,
            Event::Die(id) if *id > FOLK => t.dead += 1,
            Event::Die(_) => t.killed += 1,
            Event::Gone(_) => t.fled += 1,
            Event::Changes(..) => t.changed += 1,
            Event::Edge(_) => t.edge += 1,
            Event::Breaks(_) => t.breaks += 1,
            Event::Rises(_) => t.rises += 1,
            _ => {}
        } }
    });
    t.won = won as u32;
    if !won { t.depth[run.layer.min(7)] += 1 }
    t.parts = run.people.iter().map(|p| p.worn().count() as u32).sum();
    t
}
fn many(bot: Bot, n: u64, seed: u64) -> Tally {
    let wide = std::thread::available_parallelism().map_or(4, |n| n.get()) as u64;
    let all: Vec<Tally> = std::thread::scope(|s| (0..wide).map(|k| s.spawn(move || (0..n).filter(|i| i % wide == k).map(|i| play(bot, seed * 1_000_003 + i)).collect::<Vec<_>>())).collect::<Vec<_>>().into_iter().flat_map(|h| h.join().unwrap()).collect());
    all.into_iter().fold(Tally::default(), |mut a, b| {
        macro_rules! add { ($($f:ident)+) => { $(a.$f += b.$f;)+ } }
        add!(runs won rounds turns fights dead killed fled changed edge breaks rises parts);
        for i in 0..8 { a.depth[i] += b.depth[i]; a.hp[i] += b.hp[i]; a.here[i] += b.here[i] }
        a
    })
}
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect();
    let (n, seed) = (a.first().copied().unwrap_or(1200), a.get(1).copied().unwrap_or(1));
    for (name, bot) in [("careful", CAREFUL), ("clumsy", CLUMSY), ("random parts", Bot { picks: Picks::Random, ..CAREFUL }), ("no parts", Bot { picks: Picks::None, ..CAREFUL })] {
        let clock = std::time::Instant::now();
        let t = many(bot, n, seed);
        let per = |v: u32| v as f32 / t.runs as f32;
        println!("{name:13} won {:4.1}%  fights {:.1}  rounds {:.1}  turns {:.0}  killed {:.1}  fled {:.1}  changed {:.1}  edge {:.1}  dead {:.2}  breaks {:.2}  rises {:.2}  parts {:.1}  ({:.0} s)",
            100. * per(t.won), per(t.fights), t.rounds as f32 / t.fights as f32, per(t.turns), per(t.killed), per(t.fled), per(t.changed), per(t.edge), per(t.dead), per(t.breaks), per(t.rises), per(t.parts), clock.elapsed().as_secs_f32());
        println!("              lost in room {:?}  HP at the door {:?}", &t.depth[..7], (0..7).map(|i| (100. * t.hp[i] / t.here[i].max(1) as f32) as i32).collect::<Vec<_>>());
    }
}
