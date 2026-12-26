use nights_rules::{bot::*, *};
// how often each part fires in a fight that its wearer is in, random choosers
fn main() {
    let n: u64 = std::env::args().nth(1).unwrap().parse().unwrap();
    let all: Vec<Vec<[u32; 4]>> = std::thread::scope(|sc| (0..16u64).map(|k| sc.spawn(move || {
        let mut c = vec![[0u32; 4]; 36];
        for i in (0..n).filter(|i| i % 16 == k) {
            let mut r = Run::new(77_000 + i);
            Bot { picks: Picks::Random, ..CAREFUL }.expedition(&mut r, &mut Dice(i ^ 0x5eed), |run, ev| {
                if ev.contains(&Event::Round(1)) { for p in run.alive() { for q in p.worn() { let f = fed(&run.people, p, q) as usize; c[q.number()][f] += 1 } } }
                for e in ev { if let Event::Fires(id, Perk::Part(q)) = e && let Some(p) = run.people.iter().find(|p| p.id == *id) { let f = fed(&run.people, p, *q) as usize; c[q.number()][2 + f] += 1 } }
            });
        }
        c
    })).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
    for q in Part::all() { let s: Vec<f32> = (0..4).map(|j| all.iter().map(|c| c[q.number()][j]).sum::<u32>() as f32).collect();
        println!("{:14} alone {:4.0} fights {:4.2} a fight   fed {:5.0} fights {:4.2} a fight   {}", q.name(), s[0], s[2] / s[0].max(1.), s[1], s[3] / s[1].max(1.), q.text()) }
}
