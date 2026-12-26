//! Everything there is to know about somebody, on one card. The same on the board and on every page.
use crate::{kit::*, paint::*};
use nights_rules::*;

/// `here`: how it stands in a fight. `x` is the middle of the card, 340 wide, from y 120 down.
pub fn card(p: &mut Canvas, k: &Kind, here: Option<(&Fight, &Figure)>, x: f32) {
    let fresh = match k { Kind::Person(q) => Figure::of_person(q, Hex(0, 0)), Kind::Beast(b) => Figure::of_beast(b, Role::Plain, Hex(0, 0)) };
    let u = here.map_or(&fresh, |h| h.1);
    let mut all: Vec<(String, String)> = vec![];
    match k {
        Kind::Beast(b) => {
            all.push((if b.named() { b.name() } else { b.kind() }, format!("{} HP, {} to {} damage, {} steps", u.hp, u.lo, u.hi, u.steps)));
            all.push((String::new(), b.body.wants().into()));
            if let Some(w) = b.wild { all.push((w.name().into(), w.text().into())) }
            for g in [Some(b.body.gift()), b.gift].into_iter().flatten() { all.push((g.name().into(), g.text().into())) }
            let t = b.body.trick();
            if b.stage() == 2 { all.push((t.name().into(), t.text().into())) }
            if let Some((f, n)) = here.and_then(|h| Some((h.0, h.0.intent(u.id).filter(|_| !h.0.dark)?))) { all.push(("Next".into(), format!("Goes for {}", f.find(n.on).and_then(|v| v.person()).map_or("nobody", |p| p.name())))) }
        }
        Kind::Person(q) => {
            all.push((q.name().into(), format!("{} HP, {} fear", u.hp.max(0), u.fear)));
            all.push((q.nature.name().into(), q.nature.text().into()));
            for k in [q.good, q.flaw] { all.push((k.name().into(), k.text().into())) }
            for w in q.worn() { all.push((w.name().into(), w.text().into())) }
        }
    }
    let lines: Vec<(String, Vec<String>)> = all.into_iter().map(|(h, t)| (h, wrap(&t, 34))).collect();
    let high = lines.iter().map(|l| 30. + 21. * l.1.len() as f32).sum::<f32>() + 24.;
    p.slab(x, 120. + high * 0.5, 340., high);
    let mut y = 146.;
    for (h, t) in lines {
        p.left(x - 150., y, 21., GOLD, h);
        for l in &t { y += 21.; p.left(x - 150., y, 17., MILK, l) }
        y += 30.;
    }
}
