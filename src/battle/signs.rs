//! What hangs on everybody: HP and what is wrong with them at the feet, what they are up to over the head, and what your click would change of it.
use super::*;

/// What a beast will do at its turn.
#[derive(Clone, Copy, PartialEq)]
enum Does {
    Runs,
    Sleeps,
    /// Reaches nobody.
    Comes,
    Hits(Intent),
}
fn does(f: &Fight, id: u32) -> Option<Does> {
    let u = f.find(id).filter(|u| u.up && !u.man())?;
    Some(match f.intent(id) {
        _ if u.asleep => Does::Sleeps,
        // The Elder of the first room still bites when it was halved before its turn.
        Some(n) => Does::Hits(n),
        None if u.runs.is_some() => Does::Runs,
        None => Does::Comes,
    })
}
/// The same in words. For one that runs also what the wood will learn from it: the question of the game is whom you let go.
pub fn wish(f: &Fight, id: u32) -> String {
    let name = |id: u32| f.find(id).map_or(String::new(), |u| card::called(&u.kind, u.role));
    let (Some(u), Some(d)) = (f.find(id), does(f, id)) else { return String::new() };
    match d {
        Does::Sleeps => "Asleep. It loses its next turn.".into(),
        Does::Runs => format!("{}\n{}", if u.role == Role::Leaves { "Gone next turn. It can't fall here." } else if u.pinned || u.wet { "Held. It can't run next turn." } else if f.goes(id) { "Gone at its next turn." } else { "Runs for the edge of the wood." }, lesson(u)),
        _ if f.dark => "Too dark to see what it wants.".into(),
        Does::Hits(n) => match n.deed {
            Deed::Trick(t) if n.most > 0 => format!("{} on {}, up to {}.", t.name(), name(n.on), n.most),
            Deed::Trick(t) => format!("{} on {}.", t.name(), name(n.on)),
            _ if u.runs.is_some() => format!("Goes for {}, up to {}. Then it leaves.", name(n.on), n.most),
            _ if u.wild(Wild::TwoHeaded) => format!("Bites {}, then maybe another, up to {} each.", name(n.on), each(n)),
            _ => format!("Goes for {}, up to {}.", name(n.on), n.most),
        },
        Does::Comes if u.wet => "In the water. It loses its next turn.".into(),
        Does::Comes if u.pinned => "Held. It reaches nobody.".into(),
        Does::Comes => "Reaches nobody. It comes closer.".into(),
    }
}
/// One of the two bites of two heads.
fn each(n: Intent) -> i32 {
    (n.most + 1) / 2
}
/// What a beast will have learnt from you if it gets away now.
pub fn lesson(u: &Figure) -> &'static str {
    let sore = Beast { hurt: u.hurt, ..*u.beast().expect("a beast") }.sore();
    match sore.map(Way::answer).filter(|&g| !u.gift(g)) {
        Some(g) => ["It will come back Swift.", "It will come back Shelled.", "It will come back Winged.", "It will come back Tusked.", "It will come back Venomous.", "It will come back Burning."][g as usize],
        None => "It learns nothing new.",
    }
}
/// Every beast that acts before one of yours does.
fn soon(f: &Fight) -> Vec<u32> {
    f.queue.iter().copied().skip(1).chain(f.order()).map(|q| q.id).take_while(|&id| f.find(id).is_some_and(|u| !u.man())).collect()
}
/// Everybody's HP at their feet, with what your click takes of it. Below it the fear of your people, beside it what is wrong with them.
/// Says where they are and how wide to each side.
pub(super) fn plates(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, plan: Option<&Plan>, look: Option<u32>) -> Vec<(Vec2, f32)> {
    let then = plan.map_or(f, |q| &q.then);
    let coming: Vec<Intent> = if f.dark || s.busy() { vec![] } else { then.units.iter().filter_map(|u| then.intent(u.id)).collect() };
    let threat = |id: u32| coming.iter().filter(|n| n.on == id).map(|n| n.most).sum::<i32>();
    let mut all: Vec<(&Actor, Vec2, f32, Vec<String>)> = s.units.iter().filter(|a| a.stands()).map(|a| {
        // The arrow and the mark can be seen on the body.
        let mut icons: Vec<String> = a.marks.iter().filter(|n| !n.ends_with("pinned") && !n.ends_with("marked") && (a.man() || !n.ends_with("asleep"))).cloned().collect();
        // Whoever will lose the last HP if everybody does what the signs say.
        if a.hp > 0 && threat(a.id) >= a.hp { icons.insert(0, "ui/heart-broken".into()) }
        let half = if a.heavy() { 58. } else { 40. };
        (a, far(a.at + vec2(apart(s, a), 47.)).0, half + 13. * icons.len() as f32, icons)
    }).collect();
    let faces: Vec<Vec2> = s.units.iter().filter(|a| a.stands()).map(|a| { let (at, k) = head(s, a, p.art); at + vec2(0., 20. * k) }).collect();
    let chests: Vec<(f32, Vec2)> = s.units.iter().filter(|a| a.stands()).map(|a| { let (at, k) = far(a.at + vec2(apart(s, a), 0.)); (a.at.y, at - vec2(0., tall(a, p.art) * 0.45 * k)) }).collect();
    // Those that touch each other move apart sideways, and none lies on a face or on the chest of somebody nearer, but they stay by their owner.
    let home: Vec<f32> = all.iter().map(|t| t.1.x).collect();
    for _ in 0..8 {
        for i in 0..all.len() {
            for j in 0..i {
                let (d, need) = (all[i].1 - all[j].1, all[i].2 + all[j].2 + 8.);
                if d.y.abs() > 26. || d.x.abs() >= need { continue }
                let by = (need - d.x.abs()) * 0.5 * if d.x < 0. { -1. } else { 1. };
                all[i].1.x += by;
                all[j].1.x -= by;
            }
            let near = all[i].0.at.y + 10.;
            for (what, wide, high) in faces.iter().map(|f| (*f, 20., 30.)).chain(chests.iter().filter(|c| c.0 > near).map(|c| (c.1, 40., 45.))) {
                let (d, need) = (all[i].1 - what, all[i].2 + wide);
                if d.y.abs() < high && d.x.abs() < need { all[i].1.x += (need - d.x.abs()) * 0.5 * if d.x < 0. { -1. } else { 1. } }
            }
        }
        for (t, h) in all.iter_mut().zip(&home) { let far = if t.0.heavy() { 74. } else { 46. }; t.1.x = t.1.x.clamp(h - far, h + far) }
    }
    all.sort_by_key(|t| look == Some(t.0.id));
    let places = all.iter().map(|t| (t.1, t.2)).collect();
    for (a, at, half, icons) in all {
        // What your click takes, or else what the others are going to.
        let (low, high) = plan.and_then(|q| q.sight.harm.iter().find(|h| h.0 == a.id)).map_or((0, threat(a.id)), |h| (h.1, h.2));
        // The first Elder can't fall: the last bit of its bar stays.
        let most = if a.role == Role::Leaves { a.hp - 1 } else { i32::MAX };
        let harm = (low.min(most), high.min(most));
        let w = (half - 13. * icons.len() as f32) * 2. - 4.;
        let x = at.x - 13. * icons.len() as f32;
        bar(p, g, a, f.find(a.id), vec2(x, at.y), w, harm, look == Some(a.id));
        // Whom you have met before has a name.
        if a.beast().is_some_and(|b| b.named() || a.role != Role::Plain) { p.loud(x, at.y + 19., 17., if a.heavy() { GOLD } else { 0xffd0c4 }, 1., card::called(&a.kind, a.role)) }
        for (i, n) in icons.iter().enumerate() {
            let q = vec2(x + w * 0.5 + 18. + 26. * i as f32, at.y + 1.);
            p.rect(q.x, q.y, 26., 26., 0x04090d, 0.95);
            p.pic(n, q.x, q.y, 23., 23., WHITE, 1.);
            if n.ends_with("poisoned") && let Some(u) = f.find(a.id) { p.loud(q.x + 7., q.y + 6., 17., BONE, 1., u.poison) }
        }
    }
    places
}
#[expect(clippy::too_many_arguments)]
fn bar(p: &mut Canvas, g: &Game, a: &Actor, u: Option<&Figure>, at: Vec2, w: f32, (low, high): (i32, i32), look: bool) {
    let (hp, max, h) = (a.hp.max(0), a.max_hp.max(1) as f32, if a.heavy() { 19. } else { 16. });
    let edge = a.man() && hp == 0;
    let beat = (g.now * 2.2).sin().max(0.).powi(3);
    let rim = if look { GOLD } else if edge { blend(0x9a2a1c, CORAL, beat) } else if a.man() { 0x57b5ab } else if a.heavy() { GOLD } else { 0xb84a36 };
    p.rect(at.x, at.y, w + 8., h + 8., 0x04090d, 0.95);
    p.rect(at.x, at.y, w + 4., h + 4., rim, 1.);
    p.rect(at.x, at.y, w, h, 0x131c22, 1.);
    let part = |p: &mut Canvas, from: f32, to: f32, c: u32, k: f32| {
        let (from, to) = ((from / max).clamp(0., 1.) * w, (to / max).clamp(0., 1.) * w);
        if to > from { p.rect(at.x - w * 0.5 + (from + to) * 0.5, at.y, to - from, h, c, k) }
    };
    let (now, lag) = (hp as f32, a.lag.max(0.));
    part(p, now, lag, 0xfff0c8, 1.);
    part(p, 0., now, if a.man() { 0x2f978c } else { 0xc0432e }, 1.);
    // What is certainly lost shines, what is perhaps lost glimmers.
    let blink = 0.5 + 0.5 * (g.now * 5.).sin();
    part(p, now - low as f32, now, 0xffe9b8, 0.75 + 0.25 * blink);
    part(p, now - high as f32, now - low as f32, 0xffe9b8, 0.25 + 0.15 * blink);
    p.stamp("gen/fade", None, at.x, at.y - h * 0.25, w, h * 0.5, 0., WHITE, 0.22);
    if u.is_some_and(|u| card::half(u).is_some()) { for y in [-0.5, 0.5] { p.rect(at.x, at.y + y * (h + 6.), 2., 5., BONE, 1.) } }
    if edge { p.loud(at.x, at.y - 1., 18., blend(CORAL, BONE, 0.4 + 0.6 * beat), 1., "Edge") } else { p.loud(at.x, at.y - 1., if a.heavy() { 23. } else { 20. }, WHITE, 1., hp) }
    let fear = a.fear;
    if !a.man() || fear == 0 { return }
    p.rect(at.x, at.y + h * 0.5 + 6.5, w + 8., 9., 0x04090d, 0.95);
    for i in 0..TERROR {
        let step = w / TERROR as f32;
        let c = if i >= fear { 0x2a3038 } else if fear >= 8 { blend(0xb48cff, 0xff7ad0, blink) } else { 0xb48cff };
        p.rect(at.x - w * 0.5 + step * (i as f32 + 0.5), at.y + h * 0.5 + 6., step - 1.6, 5., c, 1.);
    }
}
/// What everybody is up to, over their heads, and the threads to whom it is for. On top of it what your click does to them.
pub(super) fn signs(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, plan: Option<&Plan>, look: Option<u32>, play: bool, plates: &[(Vec2, f32)]) {
    let soon = soon(f);
    // With the cursor on something you could do, the signs already show what comes of it.
    let then = plan.map_or(f, |q| &q.then);
    let mut all: Vec<&Actor> = s.units.iter().filter(|a| a.stands() && !a.man()).collect();
    all.sort_by(|a, b| (look == Some(a.id)).cmp(&(look == Some(b.id))).then(a.at.y.total_cmp(&b.at.y)));
    let signs: Vec<(&Actor, Option<Does>, bool)> = all.into_iter().map(|a| {
        let now = does(f, a.id);
        let new = if plan.is_some() { does(then, a.id) } else { now };
        // Another target or another deed, not another place to do it from.
        let same = match (now, new) { (Some(Does::Hits(a)), Some(Does::Hits(b))) => (a.on, a.deed) == (b.on, b.deed), (a, b) => a == b };
        (a, new, !same)
    }).collect();
    for (a, does, _) in &signs {
        let Some(Does::Hits(n)) = does else { continue };
        if f.dark || !play { continue }
        let Some(to) = then.find(n.on) else { continue };
        let mine = g.look || look == Some(a.id) || look == Some(n.on);
        let k = if mine { 0.95 } else if look.is_some_and(|l| f.find(l).is_some()) { 0.15 } else if soon.contains(&a.id) { 0.75 } else { 0.45 };
        let from = then.find(a.id).map_or(a.at, |u| spot(u.at));
        thread(p, from, spot(to.at), k, g.now);
    }
    for (a, does, new) in signs {
        let (at, k) = head(s, a, p.art);
        let loud = soon.contains(&a.id) || look == Some(a.id);
        let c = vec2(at.x, (at.y - 20. * k).max(128.));
        // Beside a plate, not on it.
        let free = |x: f32| !plates.iter().any(|(at, half)| (at.y - c.y).abs() < 27. && (at.x - c.x - x).abs() < half + 34.);
        let c = c + vec2([0., 30., -30., 60., -60., 85., -85.].into_iter().find(|&x| free(x)).unwrap_or(0.), 0.);
        let c = if new { c - vec2(0., 3. * (g.now * 6.).sin().abs()) } else { c };
        if let Some(d) = does { sign(p, then, a, d, c, loud, new) }
    }
    let Some(q) = plan else { return };
    // Whom you aim at comes last, over all others.
    let aim = |a: &Actor| matches!(q.act, Act::Do(_, Some((_, h))) if h == a.hex);
    for first in [false, true] {
        for a in s.units.iter().filter(|a| a.stands() && Some(a.id) != f.who_acts() && aim(a) == first) {
            let (at, k) = head(s, a, p.art);
            wound(p, f, q, a, at - vec2(0., if a.man() { 8. } else { 40. } * k), first);
        }
    }
}
/// Dots that run from a beast to whom it goes for.
fn thread(p: &mut Canvas, from: Vec2, to: Vec2, a: f32, t: f32) {
    let d = to - from;
    if d.length() < 60. { return }
    let way = d.normalize();
    dots(p, (from + way * 50., 40.), (to - way * 52., 30.), CORAL, a, t);
    p.lie = Lie::Foot(to - way * 44.);
    wedge(p, to - way * 44. - vec2(0., 30.), 26., way, CORAL, a);
    p.lie = Lie::Page;
}
fn sign(p: &mut Canvas, f: &Fight, a: &Actor, d: Does, c: Vec2, loud: bool, new: bool) {
    let k = if loud { 1. } else { 0.82 };
    let rim = if new { GOLD } else if loud { CORAL } else { 0x7d5a55 };
    let s = 28. * k;
    let twice = |n: Intent| n.deed == Deed::Bite && a.beast().is_some_and(|b| b.wild == Some(Wild::TwoHeaded));
    let (pic, n) = match d {
        Does::Sleeps => (Some("icons/is-asleep".to_string()), None),
        Does::Runs => (Some("icons/runs".to_string()), None),
        _ if f.dark => return,
        Does::Comes => (Some("icons/stride".to_string()), None),
        Does::Hits(n) => (match n.deed { Deed::Trick(t) => Some(icon::trick(t)), _ => None }, Some(if twice(n) { format!("{} x2", each(n)) } else { n.most.to_string() }).filter(|_| n.most > 0)),
    };
    let w = s + n.as_ref().map_or(4., |n| (12. + 11. * n.len() as f32) * k);
    pill(p, c, w, s + 2., rim);
    let x = c.x - w * 0.5 + s * 0.5 + if n.is_some() { 0. } else { 2. };
    match pic {
        Some(i) => p.pic(&i, x, c.y, s * 0.9, s * 0.9, WHITE, 1.),
        None => card::emblem(p, f.find(a.id).map_or(Way::Blow, |u| u.way), x, c.y, s * 1.12, 1.),
    }
    if let Some(n) = n { p.cap(x + w * 0.5 + 1., c.y - 1., 23. * k, if new { GOLD } else if loud { WHITE } else { 0xd8c0b8 }, n) }
    if d == Does::Runs && f.goes(a.id) { p.loud(c.x, c.y - 27., 20., CORAL, 1., "Gone next turn") }
}
/// What your click takes from somebody, whether they fall, and what else comes of it. `at` is the middle of its lower edge.
fn wound(p: &mut Canvas, f: &Fight, q: &Plan, a: &Actor, at: Vec2, aim: bool) {
    let (Some(&(_, low, high)), Some(u)) = (q.sight.harm.iter().find(|h| h.0 == a.id), f.find(a.id)) else { return };
    let fall = q.sight.falls.iter().find(|h| h.0 == a.id).map(|h| h.1);
    let man = a.man();
    let (big, sure) = (if aim { 34. } else { 27. }, fall == Some(true));
    let col = if man { CORAL } else { GOLD };
    // Dark on gold can't be taken for gold on dark.
    let c = if sure { 0x2a1204 } else { col };
    let mut lines: Vec<(f32, u32, String)> = vec![(big, c, if low == high { format!("{high}") } else { format!("{low} to {high}") })];
    match fall {
        Some(true) => lines.insert(0, (22., c, if man { "Dies" } else { "Falls" }.into())),
        Some(false) => lines.push((18., col, if man { "May die" } else { "May fall" }.into())),
        None if man && u.hp > 0 && high >= u.hp => lines.push((18., CORAL, if low >= u.hp { "Then the Edge" } else { "Perhaps the Edge" }.into())),
        None => if let Some(what) = card::half(u) {
            let half = |n: i32| (u.hp - n) * 2 <= u.max || what == "Runs";
            if q.sight.halves.contains(&a.id) || a.role != Role::Plain && half(low) { lines.push((18., TEAL, format!("Then {}", card::low(what)))) } else if half(high) { lines.push((17., 0xb9d8d4, match what { "Leaves" => "May leave", "Changes" => "May change", "Runs or changes" => "May run or change", _ => "May run" }.into())) }
        },
    }
    if a.role == Role::Leaves && high >= u.hp { lines.push((17., MILK, "Can't fall here".into())) }
    let me = f.who_acts();
    if aim && !sure && q.sight.critical > 0 {
        let pals: Vec<&str> = f.units.iter().filter(|o| o.up && Some(o.id) != me && o.id != u.id && o.at.dist(u.at) == 1).filter_map(|o| Some(o.person()?.name())).collect();
        let thanks = match pals[..] { [] => String::new(), [one] => format!(", thanks to {one}"), _ => ", thanks to both".into() };
        lines.push(if q.sight.critical >= 100 { (17., GOLD, "Critical".into()) } else { (15., MILK, format!("{}% critical{thanks}", q.sight.critical)) })
    }
    // The parts, quirks and natures that make it work say so.
    let mut fired: Vec<Perk> = vec![];
    for e in q.then.told().iter().filter(|_| aim) { if let Event::Fires(id, k) = e && Some(*id) == me && !fired.contains(k) { fired.push(*k) } }
    fired.truncate(3);
    let reasons: Vec<(Perk, &str)> = fired.into_iter().filter_map(|k| Some((k, match k { Perk::Part(w) => w.name(), Perk::Quirk(k) => k.name(), Perk::Nature(n) => n.name(), _ => return None }))).collect();
    let wide = reasons.iter().map(|r| r.1.len() as f32 * 8.6 + 50.).fold(0., f32::max);
    let w = wide.max(lines.iter().map(|l| l.0 * l.2.len() as f32 * 0.53).fold(0., f32::max) + 26. + if fall.is_some() { 26. } else { 0. });
    let h = lines.iter().map(|l| l.0 * 1.12).sum::<f32>() + 8. + 29. * reasons.len() as f32;
    let x = at.x.clamp(w * 0.5 + 8., 1592. - w * 0.5);
    let top = (at.y - h).max(112.);
    p.rect(x, top + h * 0.5, w + 7., h + 7., 0x04090d, 0.9);
    if aim || sure { p.rect(x, top + h * 0.5, w + 3., h + 3., col, 1.) }
    p.rect(x, top + h * 0.5, w, h, if sure { col } else { 0x0b161c }, 1.);
    let mut y = top + 4.;
    for (i, (px, c, text)) in lines.iter().enumerate() {
        y += px * 1.12;
        let kills = fall.is_some() && i == if sure { 0 } else { 1 };
        if kills { p.glyph(Icon::Skull, x - text.len() as f32 * px * 0.27 - 6., y - px * 0.56, px * 1.15, px * 1.15, *c, 1.) }
        p.cap(x + if kills { px * 0.5 } else { 0. }, y - px * 0.6, *px, *c, text);
    }
    for (k, name) in reasons {
        let left = x - name.len() as f32 * 4.3;
        match k { Perk::Part(w) => part_pic(p, w, left - 8., y + 13., 32.), Perk::Quirk(k) => p.pic(&icon::quirk(k), left - 8., y + 13., 24., 24., WHITE, 1.), Perk::Nature(n) => p.pic(&icon::nature(n), left - 8., y + 13., 24., 24., WHITE, 1.), _ => {} }
        p.text(left + 11., y + 13., 16., if sure { 0x2a1204 } else { BONE }, 1., 1, -1, name);
        y += 29.;
    }
}

/// Everybody whom your click moves, as ghosts where they end up, and what fires on the way.
pub(super) fn after(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, q: &Plan) {
    let Act::Do(to, _) = q.act else { return };
    let me = f.who_acts();
    for u in &q.then.units {
        let (Some(was), Some(a)) = (f.find(u.id), s.actor(u.id)) else { continue };
        let from = if Some(u.id) == me { to } else { was.at };
        if !was.up || u.at == was.at { continue }
        let (x, y) = (spot(from), spot(u.at));
        let col = if u.man() { TEAL } else { GOLD };
        if from != u.at {
            p.lie = Lie::Ground;
            p.pic("gen/hex", y.x, y.y, HEX.x * 0.96, HEX.y * 0.96, col, 0.2);
            p.pic("gen/ring", y.x, y.y, HEX.x, HEX.y, col, 1.);
            p.line(x, y, 6., col, 0.75);
            wedge(p, x.lerp(y, 0.6), 44., y - x, col, 1.);
        }
        p.lie = Lie::Foot(y);
        if u.up || f.board.tile(u.at).stands() {
            let ghost = Puppet { x: y.x, y: y.y + 24., fade: 0.62, light: Vec3::ONE, glow: (if Some(u.id) == me { BONE } else { col }, 0.9), ..puppet(a, g, p.art) };
            dressed(p, &ghost, &a.kind);
        }
    }
    // What the walk costs.
    if let Some((id, a)) = me.and_then(|id| Some((id, s.actor(id)?))).filter(|_| q.sight.toll > 0) {
        let c = spot(q.then.find(id).map_or(to, |u| u.at));
        p.lie = Lie::Foot(c);
        p.loud(c.x, c.y + 4. - tall(a, p.art) * crown(&a.kind), 34., CORAL, 1., format!("-{}", q.sight.toll));
    }
    p.lie = Lie::Ground;
}

#[cfg(test)]
mod tests {
    use nights_rules::{bot::*, *};
    /// Whenever a runner has its turn before anybody of yours, it is gone then exactly if its sign said so.
    #[test]
    fn a_runner_goes_when_its_sign_says_so() {
        let (mut gone, mut stayed) = (0, 0);
        for seed in 0..12 {
            let (mut run, mut dice) = (Run::new(seed), Dice(seed));
            let _ = CAREFUL.expedition(&mut run, &mut dice, |r, _| {
                let Some(f) = r.fight().filter(|f| matches!(f.next(), Next::You(_))) else { return };
                let mut f = f.clone();
                let Ok(told) = f.act(Act::Do(f.find(f.who_acts().unwrap()).unwrap().at, None)) else { return };
                // What goes on right after nothing was done.
                let was = r.fight().unwrap();
                let turns: Vec<u32> = told.iter().filter_map(|e| if let Event::Turn(id) = e { Some(*id) } else { None }).collect();
                let Some(u) = turns.first().and_then(|&id| was.find(id)).filter(|u| u.runs.is_some()) else { return };
                let left = told.contains(&Event::Gone(u.id));
                assert_eq!(left, was.goes(u.id), "{u:?}");
                if left { gone += 1 } else { stayed += 1 }
            });
        }
        assert!(gone > 5 && stayed > 5, "{gone} went, {stayed} did not");
    }
}
