//! Does it pay to change your ways? Five hunts of one habit, then five more of the same or of the one that hurts the answer.
#[path = "../tests/common/bot.rs"]
#[allow(dead_code)]
mod bot;
use bot::*;
use nights_rules::*;

fn main() {
    let n = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(48);
    let mut sum = [[0.; 5]; 2];
    let all = [(Class::Lal, Way::Kin), (Class::Lal, Way::Shot), (Class::Lal, Way::Slam), (Class::Boran, Way::Strike), (Class::Boran, Way::Slam), (Class::Saye, Way::Fire), (Class::Saye, Way::Slam)];
    for (c, w) in all {
        for (k, b) in [Bot::Likes(w), Bot::Turns(w)].into_iter().enumerate() {
            let trips = many(n, b, Rules::default(), 10, Some(c));
            let notes: Vec<&Note> = trips.iter().flat_map(|t| &t.notes).filter(|x| x.hunt > 5).collect();
            let of = |f: &dyn Fn(&Note) -> f32| notes.iter().map(|x| f(x)).sum::<f32>() / notes.len() as f32;
            let now = if k == 0 { w } else { w.gift().weak().unwrap() };
            let row = [of(&|x| x.lost as f32), of(&|x| x.turns as f32), 100. * of(&|x| (x.outcome == Some(Outcome::Dead)) as i32 as f32), 100. * of(&|x| (x.outcome == Some(Outcome::Failed)) as i32 as f32),
                100. * of(&|x| x.kills.iter().filter(|q| q.0 == now).count() as f32) / of(&|x| x.kills.len() as f32)];
            for (s, r) in sum[k].iter_mut().zip(row) { *s += r / 7. }
            println!("{c:?} {w:?} then {now:?}: lost {:.1}  turns {:.1}  dead {:.0}%  turned back {:.0}%  by its way {:.0}%", row[0], row[1], row[2], row[3], row[4]);
        }
    }
    for (name, s) in ["stays", "turns"].iter().zip(sum) { println!("{name}: lost {:.2}  turns {:.2}  dead {:.1}%  turned back {:.1}%  by its way {:.0}%", s[0], s[1], s[2], s[3], s[4]) }
}
