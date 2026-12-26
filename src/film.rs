//! Film strips for whoever works on the figures: NIGHTS_FILM="8; fox-2 idle; fox-2 4 5; lal 0 1" lays moments side by side.
//! The first number says how many to a row. Two poses show the way from one to the other; idle, walk, fight and bust speak for themselves; all is every pose, burn and fade are ways to go, evolve becomes the next word.
//! What somebody wears follows a plus: lal-b+f.mb.. has a fox's head, a moth's back and a boar's arm; boar-2+w0g5s1e is two-headed, has the last gift,
//! was hurt by the second way and leads the wood. Several names in a row stand side by side. `left` at the end turns them round.
use crate::{dress::*, kit::*, paint::*};
use nights_rules::*;

/// Who a word of a film means.
fn whom(word: &str) -> Option<Kind> {
    let (who, wears) = word.split_once('+')?;
    let mut name = who.split('-');
    let first = name.next()?;
    if let Some(body) = BODIES.iter().copied().find(|&b| file(b) == first) {
        let stage: i32 = name.next()?.parse().ok()?;
        let of = |c: char| Some(wears.split(c).nth(1)?.chars().next()?.to_digit(10)? as usize);
        let mut b = Beast { age: [0, GROWN, OLD][stage as usize - 1], wild: of('w').map(|i| WILDS[i]), gift: of('g').map(|i| GIFTS[i]), elder: wears.contains('e'), away: 1, ..Beast::new(1, body) };
        if let Some(i) = of('s') { b.hurt[i] = 1 }
        return Some(Kind::Beast(b));
    }
    let class = CLASSES[["lal", "boran", "saye"].iter().position(|&n| n == first)?];
    let look = name.next().map_or(0, |l| l.as_bytes()[0] - b'a');
    let mut q = Person::new(FOLK, 0, class, look, &mut Dice(1));
    for (i, c) in wears.chars().take(6).enumerate() { q.parts[i] = BODIES.iter().copied().find(|&b| file(b).starts_with(c)) }
    Some(Kind::Person(q))
}

pub fn roll(art: &mut Art, script: &str, hands: &Input) -> Sheet {
    let size = Vec2::from(hands.size).max(Vec2::ONE);
    let scale = (size.x / 1600.).min(size.y / 900.);
    let mut p = Canvas::new(art, Vec2::ZERO, size / scale, scale);
    p.rect(800., 450., 1600., 900., 0x60786f, 1.);
    let mut rows = script.split(';').map(str::trim).filter(|r| !r.is_empty());
    let n: usize = rows.next().and_then(|r| r.parse().ok()).unwrap_or(8);
    let wide = 1600. / n as f32;
    let h = wide * 0.86;
    for (j, row) in rows.enumerate() {
        let mut w: Vec<&str> = row.split_whitespace().collect();
        // Several of them stand side by side.
        let many: Vec<&str> = w.iter().copied().take_while(|v| v.contains('+')).collect();
        w.drain(1..many.len().max(1));
        let y = (j + 1) as f32 * h * 0.98;
        for i in 0..if many.len() > 1 { many.len() } else { n } {
            if many.len() > 1 { w[0] = many[i] }
            let k = i as f32 / (n - 1) as f32;
            let mut kind = whom(w[0]);
            let (sheet, tall) = kind.as_ref().map_or((format!("units/{}", w[0]), 1.), |k| { let (s, h) = wear(k, p.art); (s, h / if matches!(k, Kind::Person(_)) { 208. } else { 232. }) });
            let h = h * tall;
            let mut f = Puppet { sheet, face: if w.last() == Some(&"left") { -1. } else { 1. }, x: (i as f32 + 0.5) * wide, y, h, ..default() };
            match (w[1].parse(), w.get(2).and_then(|v| v.parse().ok())) {
                (Ok(a), Some(b)) => (f.was, f.now, f.mix) = (a, b, k),
                (Ok(a), None) => (f.now, f.t, f.was) = (a, 1. + k * 3.3, a),
                // The moments where paint has to bend most.
                _ if w[1] == "fight" => (f.was, f.now, f.mix) = [(0, 1, 0.4), (0, 1, 0.55), (1, 2, 0.4), (1, 2, 0.55), (0, 6, 0.4), (0, 6, 0.55), (6, 3, 0.4), (6, 3, 0.55), (0, 9, 0.55)][i % 9],
                _ if w[1] == "burn" => f.burn = k,
                _ if w[1] == "fade" => f.fade = 1. - k,
                _ if w[1] == "all" => (f.was, f.now, f.t) = (i as u32, i as u32, 1. + k * 3.3),
                _ if w[1] == "walk" => {
                    use nights_rules::Body::*;
                    let body = [("fox", Fox), ("shell", Shell), ("moth", Moth), ("boar", Boar), ("toad", Toad), ("newt", Newt)].into_iter().find(|b| w[0].starts_with(b.0)).map(|b| b.1);
                    crate::dress::walk(&mut f, body, k * 1.99)
                }
                _ => (f.t, f.breath) = (1. + k * 3.3, ((1. + k * 3.3) * 2.3).sin() * 0.034),
            }
            if let ("evolve", Some(old), Some(new)) = (w[1], kind, w.get(2).and_then(|v| whom(v))) {
                kind = Some(*evolve_kind(&mut f, &old, &new, k * 2.2 - 1., p.art));
                f.h *= wide * 0.0037;
            }
            if w[1] != "bust" { p.shade(&f, y - h * 0.02, 0.5) }
            match &kind {
                Some(k) if w[1] == "bust" => bust(&mut p, k, f.x, y - wide * 0.4, wide * 0.72, f.face),
                Some(k) => dressed(&mut p, &f, k),
                None => p.puppet(&f),
            }
        }
    }
    p.sheet
}
