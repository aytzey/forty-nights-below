//! Film strips for whoever works on the figures: NIGHTS_FILM="8; fox-2 idle; fox-2 4 5; lal 0 1" lays moments side by side.
//! The first number says how many to a row. Two poses show the way from one to the other; idle, walk and fight speak for themselves.
//! NIGHTS_SLOW=0.1 plays the whole game that slowly.
use crate::paint::*;
use bevy::prelude::*;

pub fn slow(mut time: ResMut<Time<Virtual>>) {
    if let Some(k) = std::env::var("NIGHTS_SLOW").ok().and_then(|k| k.parse().ok()) {
        time.set_relative_speed(k);
    }
}
pub fn roll(mut art: ResMut<Art>, mut painter: Painter, win: Single<&Window>) {
    let Ok(script) = std::env::var("NIGHTS_FILM") else { return };
    let size = win.resolution.size();
    let scale = (size.x / 1600.).min(size.y / 900.);
    let mut p = Canvas::new(&mut art, Vec2::ZERO, size / scale, scale);
    p.rect(800., 450., 1600., 900., 0x60786f, 1.);
    let mut rows = script.split(';').map(str::trim).filter(|r| !r.is_empty());
    let n: usize = rows.next().and_then(|r| r.parse().ok()).unwrap_or(8);
    let wide = 1600. / n as f32;
    let h = wide * 0.86;
    for (j, row) in rows.enumerate() {
        let w: Vec<&str> = row.split_whitespace().collect();
        let y = (j + 1) as f32 * h * 0.98;
        for i in 0..n {
            let k = i as f32 / (n - 1) as f32;
            let mut f = Puppet { sheet: format!("{}/{}", if w[0].ends_with("-figure") { "folk" } else { "units" }, w[0]), x: (i as f32 + 0.5) * wide, y, h, ..default() };
            match (w[1].parse(), w.get(2).and_then(|v| v.parse().ok())) {
                (Ok(a), Some(b)) => (f.was, f.now, f.mix) = (a, b, k),
                (Ok(a), None) => (f.now, f.t, f.was) = (a, 1. + k * 3.3, a),
                // The moments where paint has to bend most.
                _ if w[1] == "fight" => (f.was, f.now, f.mix) = [(0, 1, 0.4), (0, 1, 0.55), (1, 2, 0.4), (1, 2, 0.55), (0, 6, 0.4), (0, 6, 0.55), (6, 3, 0.4), (6, 3, 0.55), (0, 9, 0.55)][i % 9],
                _ if w[1] == "walk" && w[0].ends_with("-figure") => crate::show::stroll(&mut f, k * 2.4),
                _ if w[1] == "tread" => (f.tread, f.t) = (0.3 + k, 1. + k),
                _ if w[1] == "walk" => {
                    use nights_rules::Body::*;
                    let body = [("fox", Fox), ("shell", Shell), ("moth", Moth), ("boar", Boar), ("toad", Toad), ("newt", Newt), ("hart", Hart)].into_iter().find(|b| w[0].starts_with(b.0)).map(|b| b.1);
                    crate::show::walk(&mut f, body, k * 1.99)
                }
                _ => (f.t, f.breath) = (1. + k * 3.3, ((1. + k * 3.3) * 2.3).sin() * 0.034),
            }
            p.shade(&f, y - h * 0.02, 0.5);
            p.puppet(&f);
        }
    }
    painter.draw(p);
}
