//! Eight short signs. Each comes up when its thing happens for the first time, goes when you have done it, and never comes back.
//! "How to play" shows them all again. They lie over the page and take no click.
use crate::{battle::{TITLE, head}, field::wedge, game::*, kit::*, paint::*};
use nights_rules::*;

/// In the order you meet them. Each is a bit of `Save::learnt`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Note { Strike, Stand, Sign, Half, Sew, Lantern, Camp, Edge }
use Note::*;
pub const NOTES: [(Note, &str, &str); 8] = [
    (Strike, "hammer", "Click a beast. Whoever's turn it is walks there and strikes."),
    (Stand, "stride", "Click the ground to choose where to stand, then click a beast."),
    (Sign, "watch", "The sign over a beast says whom it goes for, and how hard."),
    (Half, "runs", "Half dead, a beast runs, or something grows on it. If it gets away, it learns what hurt it."),
    (Sew, "thread", "Click a part, then somebody to wear it. It stays on for good."),
    (Lantern, "light", "Every room burns one flame. Without any you fight in the dark."),
    (Camp, "rest", "Choose one. While you sleep, the wood learns."),
    (Edge, "scene-edge", "0 HP is the Edge. From here on every hit can kill."),
];
/// Seconds one has to be up before it counts as read.
const READ: f32 = 1.2;
impl Note {
    fn bit(self) -> u64 { 1 << self as u64 }
}

/// What there is to learn here and now, and the place on the page it is about.
pub fn now(g: &Game, art: &Art) -> Option<(Note, Vec2)> {
    let run = g.run().filter(|_| g.page == Page::Run && g.menu.is_none() && g.refusal.is_none() && g.waits().is_none() && !g.taught)?;
    let button = |c: fn(&Cmd) -> bool| g.spots.iter().find(|s| c(&s.1)).map(|s| vec2(s.0.center().x, s.0.min.y));
    let all = match &run.stage {
        Stage::Fight(f) if g.idle() && g.t > TITLE => fight(g, f, art).to_vec(),
        Stage::Spoils { .. } if g.t > 1. => vec![(Sew, button(if g.held.is_some() { |c| matches!(c, Cmd::Sew(_)) } else { |c| matches!(c, Cmd::Take(_)) }))],
        Stage::Path if g.t > 1. && run.doors().len() == 2 => vec![(Lantern, Some(vec2(742., 90.)))],
        Stage::Camp if g.t > 1. => vec![(Camp, button(|c| *c == Cmd::Rest(Rest::Talk)))],
        _ => return None,
    };
    all.into_iter().find_map(|(n, at)| Some((n, at.filter(|_| g.save.learnt & n.bit() == 0)?)))
}
fn fight(g: &Game, f: &Fight, art: &Art) -> [(Note, Option<Vec2>); 5] {
    let (Some(s), Some(me)) = (&g.show, g.me()) else { return [(Strike, None); 5] };
    // Whoever has the mouse on somebody reads something else.
    if g.over.is_some_and(|h| f.on(h).is_some()) { return [(Strike, None); 5] }
    let over = |u: Option<&Figure>, high: f32| u.and_then(|u| s.actor(u.id)).map(|a| { let (at, k) = head(s, a, art); at - vec2(0., high * k) });
    let beasts = || f.units.iter().filter(|u| u.up && !u.man());
    let aims = g.aims(0);
    let near = beasts().filter(|u| aims.contains(&u.at)).min_by_key(|u| (u.at.dist(me.at), -u.at.1));
    let ground = || {
        let map = f.reach(me.id);
        let room = |h: &Hex| f.units.iter().filter(|u| u.up).map(|u| u.at.dist(*h)).min();
        Hex::all().filter(|h| f.on(*h).is_none() && map[h.idx()].is_some_and(|w| w.0 == 0)).max_by_key(|h| (room(h).map(|n| n.min(2)), h.1, -h.0)).map(|h| crate::field::far(crate::field::spot(h)).0)
    };
    [
        (Strike, over(near, 42.)),
        (Edge, over(f.units.iter().find(|u| u.up && u.man() && u.hp <= 0), 6.)),
        (Half, over(beasts().find(|u| u.asked || u.runs.is_some()), 42.)),
        (Stand, ground().filter(|_| g.stand.is_none())),
        (Sign, over(beasts().find(|u| !f.dark && !u.asleep && u.runs.is_none() && f.intent(u.id).is_some()), 42.)),
    ]
}
/// What you do shows what you know. A sign that only tells you something is read when you go on.
pub fn learn(g: &mut Game, c: Cmd) {
    let did = match c { Cmd::Order(Act::Do(_, Some(_))) => Strike.bit(), Cmd::Stand(_) => Stand.bit(), Cmd::Sew(_) => Sew.bit(), _ => 0 };
    let on = matches!(c, Cmd::Order(_) | Cmd::Door(_) | Cmd::Rest(_) | Cmd::Pass);
    let read = g.noted.filter(|n| on && n.1 > READ && n.0 != Strike).map_or(0, |n| n.0.bit());
    // One a turn is enough.
    g.taught |= (did | read) & !g.save.learnt != 0;
    g.save.learnt |= did | read;
}
/// A slip over what it is about, or beside it where the top of the page is in the way. `t` seconds old.
pub fn draw(p: &mut Canvas, n: Note, who: &str, at: Vec2, t: f32) {
    // A sentence a line, as far as they fit.
    let lines: Vec<String> = NOTES[n as usize].2.replace("Whoever's turn it is", who).split_inclusive(". ").flat_map(|s| even(s, 36)).collect();
    let (w, h) = (lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as f32 * 10.2 + 44., 26. * lines.len() as f32 + 22.);
    let a = ease(t / 0.3);
    let beat = 5. * (p.now * 3.4).sin();
    let above = at.y - h - 40. > 112.;
    let way = if above { vec2(0., 1.) } else if at.x > 700. { vec2(1., 0.) } else { vec2(-1., 0.) };
    let c = if above { vec2(at.x.clamp(w * 0.5 + 12., 1588. - w * 0.5), at.y - 40. - h * 0.5) } else { at - way * (40. + w * 0.5) };
    p.pic("gen/glow", c.x, c.y, w * 1.5, h * 2.4, INK, 0.6 * a);
    if a > 0.5 { p.slab(c.x, c.y, w, h) }
    wedge(p, at - way * (18. - beat), 34., way, GOLD, a);
    for (i, l) in lines.iter().enumerate() { p.text(c.x, c.y + 26. * (i as f32 - (lines.len() - 1) as f32 * 0.5), 20., BONE, a, 0, 0, l) }
}
/// The whole list, for "How to play".
pub fn all(p: &mut Canvas) {
    let mut rows = NOTES.map(|n| (n.1, n.2)).to_vec();
    rows.insert(4, ("lore", "Arrows, blows, pushes, fire, poison: the wood finds an answer to each."));
    rows.insert(3, ("mark", "Critical hits do double. A friend beside the target makes them likelier."));
    for (i, (icon, text)) in rows.into_iter().enumerate() {
        let y = 202. + 49. * i as f32;
        p.badge(icon, 366., y, 40., WHITE);
        p.left(406., y, 21., MILK, text);
    }
    p.center(800., 694., 18., GRAY, "1 to 4 choose a skill. E waits. Tab shows what all of them want. Right click takes it back.");
}
