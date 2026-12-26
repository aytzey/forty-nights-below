//! What is written over the board and under it: who acts when, health, your skills, and the card of whoever you look at.
use super::*;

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
        bust(p, &u.kind, x, 48., 66., if u.man() { 1. } else { -1. });
    }
    p.left(24., 40., 22., BONE, format!("Round {}", s.round));
    if f.dark { p.left(24., 70., 18., 0xc7a4ff, "Dark") }
    // Your skills.
    p.glyph(Icon::ShadeBottom, 800., 850., 5000., 220., INK, 0.9);
    let look = over.and_then(|h| f.on(h));
    let Some(u) = g.me() else { if let Some(u) = look { card::card(p, &u.kind, Some((f, u)), if spot(u.at).x > 800. { 190. } else { 1410. }) } return };
    let q = u.person().unwrap();
    p.title_left(40., 838., 30., BONE, q.name());
    p.left(40., 868., 18., GRAY, format!("{}, {} of {} HP, {} fear", q.class.name(), u.hp.max(0), u.max, u.fear));
    for (i, &k) in q.skills.iter().enumerate() {
        let x = 560. + 130. * i as f32;
        let ready = u.rest[i] == 0 && play && !f.again;
        let on = g.slot == i;
        p.badge(&icon::skill(k).replace("icons/", ""), x, 830., if on { 92. } else { 78. }, if ready { WHITE } else { 0x777777 });
        if on { p.pic("gen/ring", x, 830., 110., 110., GOLD, 0.9) }
        p.center(x, 886., 17., if on { GOLD } else { MILK }, if u.rest[i] > 0 { format!("{} ({})", k.name(), u.rest[i]) } else { k.name().into() });
        if p.hit(x, 838., 120., 110., if ready { Cmd::Aim(i) } else { Cmd::No("Not ready yet.") }) { p.tip = Some((k.name().into(), k.text().into())) }
    }
    if play {
        p.button(1290., 836., 190., 62., if g.stand.is_some() || f.again { "Walk only" } else { "Do nothing" }, Cmd::Order(Act::Do(g.stand.unwrap_or(u.at), None)), false);
        p.button(1490., 836., 150., 62., "Wait", Cmd::Order(Act::Wait), false);
    }
    if let Some(u) = look { card::card(p, &u.kind, Some((f, u)), if spot(u.at).x > 800. { 190. } else { 1410. }) };
}
