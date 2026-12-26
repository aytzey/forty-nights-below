//! What is written over the board and under it: who acts when, health, your skills, and the card of whoever you look at.
use super::*;

pub fn skill_icon(s: Skill) -> String {
    format!("icons/{}", s.name().to_lowercase().replace(' ', "-"))
}
/// The bar over everybody's head, and what they are about to do.
pub(super) fn heads(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, play: bool) {
    for a in s.units.iter().filter(|a| a.stands()) {
        let (at, k) = far(a.at);
        let y = at.y - tall(a, p.art) * crown(&a.kind) * k * 0.9 - 16.;
        p.bar(at.x, y, 92., 12., a.hp.max(0) as f32 / a.max_hp as f32, a.lag.max(0.) / a.max_hp as f32, if a.man() { TEAL } else { CORAL });
        p.center(at.x, y - 1., 15., BONE, a.hp.max(0));
        let Some(u) = f.find(a.id).filter(|_| play) else { continue };
        let marks = [(u.asleep, "asleep"), (u.pinned, "pinned"), (u.poison > 0, "poisoned"), (u.burning, "burning"), (u.marked > 0, "marked"), (u.hexed > 0, "hexed")];
        for (i, (_, n)) in marks.iter().filter(|m| m.0).enumerate() { p.pic(&format!("icons/is-{n}"), at.x - 36. + 24. * i as f32, y - 20., 22., 22., WHITE, 1.) }
        if u.runs.is_some() { p.pic("icons/runs", at.x, y - 44., 34., 34., WHITE, 1.) }
        else if let Some(n) = f.intent(u.id).filter(|_| !f.dark) {
            let to = f.find(n.on).map_or("", |v| v.person().map_or("", |p| p.name()));
            p.center(at.x, y - 26., 18., 0xffb0a0, if n.most > 0 { format!("{} {to}", n.most) } else { to.into() });
        }
        if let Some(x) = g.plan.as_ref().and_then(|q| q.sight.harm.iter().find(|h| h.0 == u.id)) {
            let falls = g.plan.as_ref().and_then(|q| q.sight.falls.iter().find(|h| h.0 == u.id));
            p.loud(at.x, y - 58., 34., GOLD, 1., if x.1 == x.2 { format!("-{}", x.1) } else { format!("-{} to {}", x.1, x.2) });
            if let Some(sure) = falls { p.loud(at.x, y - 92., 24., CORAL, 1., if sure.1 { "Falls" } else { "May fall" }) }
        }
    }
}
pub(super) fn hud(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, play: bool, over: Option<Hex>) {
    // Who acts, from left to right.
    let queue: Vec<Slot> = if s.busy() { f.queue.clone() } else { f.queue.iter().copied().chain(f.order(f.round + 1)).take(10).collect() };
    for (i, q) in queue.iter().enumerate() {
        let x = 800. + (i as f32 - (queue.len() - 1) as f32 * 0.5) * 74.;
        let Some(u) = f.find(q.id) else { continue };
        p.slab(x, 48., 66., 66.);
        let (sheet, h) = wear(&u.kind, p.art);
        p.puppet(&Puppet { sheet, x, y: 78., h: h * 0.42, face: if u.man() { 1. } else { -1. }, ..default() });
    }
    p.left(24., 40., 22., BONE, format!("Round {}", s.round));
    if f.dark { p.left(24., 70., 18., 0xc7a4ff, "Dark") }
    // Your skills.
    p.glyph(Icon::ShadeBottom, 800., 850., 5000., 220., INK, 0.9);
    let look = over.and_then(|h| f.on(h));
    let Some(u) = g.me() else { return card(p, f, look) };
    let q = u.person().unwrap();
    p.title_left(40., 838., 30., BONE, q.name());
    p.left(40., 868., 18., GRAY, format!("{}, {} of {} HP, {} fear", q.class.name(), u.hp.max(0), u.max, u.fear));
    for (i, &k) in q.skills.iter().enumerate() {
        let x = 560. + 130. * i as f32;
        let ready = u.rest[i] == 0 && play && !f.again;
        let on = g.slot == i;
        p.badge(&skill_icon(k).replace("icons/", ""), x, 830., if on { 92. } else { 78. }, if ready { WHITE } else { 0x777777 });
        if on { p.pic("gen/ring", x, 830., 110., 110., GOLD, 0.9) }
        p.center(x, 886., 17., if on { GOLD } else { MILK }, if u.rest[i] > 0 { format!("{} ({})", k.name(), u.rest[i]) } else { k.name().into() });
        if p.hit(x, 838., 120., 110., if ready { Cmd::Aim(i) } else { Cmd::No("Not ready yet.") }) { p.tip = Some((k.name().into(), k.text().into())) }
    }
    if play {
        p.button(1290., 836., 190., 62., if g.stand.is_some() || f.again { "Walk only" } else { "Do nothing" }, Cmd::Order(Act::Do(g.stand.unwrap_or(u.at), None)), false);
        p.button(1490., 836., 150., 62., "Wait", Cmd::Order(Act::Wait), false);
    }
    card(p, f, look);
}
/// Everything there is to know about one of them.
fn card(p: &mut Canvas, f: &Fight, u: Option<&Figure>) {
    let Some(u) = u else { return };
    let x = if spot(u.at).x > 800. { 190. } else { 1410. };
    let mut all: Vec<(String, String)> = vec![];
    match &u.kind {
        Kind::Beast(b) => {
            all.push((if b.named() { b.name() } else { b.kind() }, format!("{} HP, {} to {} damage, {} steps", u.hp, u.lo, u.hi, u.steps)));
            all.push((String::new(), b.body.wants().into()));
            if let Some(w) = b.wild { all.push((w.name().into(), w.text().into())) }
            for g in [Some(b.body.gift()), b.gift].into_iter().flatten() { all.push((g.name().into(), g.text().into())) }
            let t = b.body.trick();
            if b.stage() == 2 { all.push((t.name().into(), t.text().into())) }
            if let Some(n) = f.intent(u.id).filter(|_| !f.dark) { all.push(("Next".into(), format!("Goes for {}", f.find(n.on).and_then(|v| v.person()).map_or("nobody", |p| p.name())))) }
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
