//! The night after a hunt: how each of them died, and who is born knowing it. Then whoever got away grows up.
use crate::{battle::*, game::*, pages::{figure, ground_shadow, told}, paint::*, show::*};
use crate::kit::*;
use nights_rules::*;

/// One moment of the night.
pub enum Beat<'a> {
    /// Everybody who died one way, and the children in their places.
    Learn(Way, Vec<&'a Birth>, usize),
    /// Whoever lived, before and after.
    Grow(Vec<&'a (Hunter, Hunter)>),
    /// Somebody new comes over the ridge.
    Come(Vec<&'a Birth>),
    /// Everybody who hunts you next, and what you bring home.
    Pack,
}
/// Seconds a moment takes, and when the change in it happens.
const LONG: f32 = 4.2;
const TURN: f32 = 1.5;
/// As many as fit side by side.
const ROW: usize = 5;

pub fn beats(d: &Dusk) -> Vec<Beat<'_>> {
    let mut all: Vec<Beat> = WAYS.into_iter().filter_map(|w| {
        let born: Vec<&Birth> = d.born.iter().filter(|b| b.why.as_ref().is_some_and(|y| y.1 == w)).collect();
        let dead = d.dead.iter().filter(|x| x.1 == w).count();
        (!born.is_empty()).then_some(Beat::Learn(w, born, dead))
    }).collect();
    // What happened most is told first.
    all.sort_by_key(|b| if let Beat::Learn(_, _, n) = b { std::cmp::Reverse(*n) } else { std::cmp::Reverse(0) });
    let mut grown: Vec<_> = d.grown.iter().collect();
    // Whoever changes before your eyes stands in front.
    grown.sort_by_key(|g| (g.0.stage() == g.1.stage() && g.0.gift == g.1.gift, std::cmp::Reverse(g.1.age)));
    if !grown.is_empty() { all.push(Beat::Grow(grown)) }
    let come: Vec<&Birth> = d.born.iter().filter(|b| b.why.is_none()).collect();
    if !come.is_empty() { all.push(Beat::Come(come)) }
    all.push(Beat::Pack);
    all
}
/// Where a click leads: to the next moment, or home.
pub fn next(d: &Dusk, t: f32) -> Option<f32> {
    let (i, n) = ((t / LONG) as usize, beats(d).len());
    (i + 1 < n).then_some((i + 1) as f32 * LONG)
}
/// Sounds of the night and when they are due.
pub fn cues(d: &Dusk) -> Vec<(f32, Cue)> {
    beats(d).iter().enumerate().flat_map(|(i, b)| {
        let at = i as f32 * LONG;
        match b {
            Beat::Learn(..) => vec![(at + TURN - 0.9, ("evolve", 0.8, 1. + 0.06 * i as f32)), (at + TURN + 0.5, ("yelp", 0.6, 1.1))],
            Beat::Grow(_) => vec![(at + TURN - 0.9, ("evolve", 1., 0.86))],
            Beat::Come(_) => vec![(at + 0.3, ("step", 0.7, 1.))],
            Beat::Pack => vec![(at + 0.1, ("long-bell", 0.5, 1.))],
        }
    }).collect()
}
/// The way somebody died, as a round picture.
pub fn emblem(p: &mut Canvas, w: Way, x: f32, y: f32, s: f32, a: f32) {
    let k = w as usize;
    if w == Way::Venom { return p.pic("icons/venom", x, y, s * 0.8, s * 0.8, WHITE, a) }
    let c = vec2(128. + 256. * (k % 3) as f32, 128. + 256. * (k / 3) as f32);
    p.stamp("ui/ways", Some(Rect::from_center_size(c, Vec2::splat(255.))), x, y, s, s, 0., WHITE, a);
}
fn place(i: usize, n: usize, gap: f32) -> f32 {
    800. + (i as f32 - (n - 1) as f32 * 0.5) * gap
}

pub fn draw(p: &mut Canvas, g: &Game, d: &Dusk) {
    let Some(run) = g.run() else { return };
    let all = beats(d);
    let i = ((g.t / LONG) as usize).min(all.len() - 1);
    let t = g.t - i as f32 * LONG;
    p.lens = (vec2(800., 430.), 1. + 0.03 * ease((t / LONG).min(1.)));
    p.backdrop("fields/wood", 0., WHITE);
    p.lens.1 = 1.;
    for i in 0..30 {
        let k = (g.now * (0.02 + 0.015 * (i % 3) as f32) + i as f32 * 0.618).fract();
        p.glow((i as f32 * 127.) % 1600. + (g.now * 0.4 + i as f32).sin() * 40., 860. - k * 700., 9. + (i % 4) as f32 * 4., 0x9fe8ff, 0.7 * (k * 3.14).sin());
    }
    p.vignette(0.5);
    match &all[i] {
        Beat::Learn(w, born, dead) => learn(p, g, *w, born, *dead, t),
        Beat::Grow(them) => grow(p, g, them, t),
        Beat::Come(born) => come(p, g, born, t),
        Beat::Pack => pack(p, g, run, d, t),
    }
    if i + 1 < all.len() {
        p.hot = Some(Cmd::Next);
        for k in 0..all.len() { p.glyph(Icon::Dot, place(k, all.len(), 22.), 872., 9., 9., if k == i { GOLD } else { 0x5b6871 }, 1.) }
    }
}
fn head(p: &mut Canvas, t: f32, big: &str, small: &str, c: u32) {
    p.glyph(Icon::Dot, 800., 116., 1500., 330., INK, 0.55);
    p.whisper(800., 88., 48., BONE, span(t, 0.1, 0.4), big);
    p.whisper(800., 142., 25., c, span(t, TURN, 0.4), small);
}
/// The dead fade, the way they died hangs over them, and their children get up with the answer.
fn learn(p: &mut Canvas, g: &Game, w: Way, born: &[&Birth], dead: usize, t: f32) {
    let gift = w.gift();
    let told = w.told().trim_start_matches("was ");
    head(p, t, &if dead == 1 { format!("{} was {told}", born[0].why.as_ref().unwrap().0.name) } else { format!("{dead} were {told}") },
        &format!("{} born with {}. {}", if born.len() == 1 { "A child is" } else { "Their children are" }, gift.name(), gift.text()), GOLD);
    let n = born.len().min(ROW);
    let gap = (980. / n as f32).min(330.);
    let bloom = t - TURN;
    let a = span(t, 0.15, 0.35) * (1. - span(bloom, 0.5, 0.5));
    emblem(p, w, 800., 262., 150. * (1. + 0.4 * (1. - span(t, 0.15, 0.2))), a);
    p.badge(gift_icon(gift), 800., 262., 104. * span(bloom, 0.6, 0.25), WHITE);
    for (i, b) in born.iter().take(ROW).enumerate() {
        let x = place(i, n, gap);
        let y = 690. + (i % 2) as f32 * 26.;
        let (old, small) = wear(&b.why.as_ref().unwrap().0, p.art);
        let gone = span(bloom, -0.7, 0.6);
        if gone < 1. {
            // The one that died: a pale shape that sinks into the light.
            let mut f = figure(old, x, y + 8., small * 1.7, 1., g.now);
            (f.fade, f.grey, f.now) = (0.75 * span(t, 0., 0.3) * (1. - gone), 0.85, Pose::Down.frame(false));
            p.puppet(&f);
            p.whisper(x, y + 34., 20., 0xb4c0c8, 1. - gone, &b.why.as_ref().unwrap().0.name);
        }
        let k = span(bloom, -0.12, 0.7);
        p.glow(x, y - 70., 520. * k, 0xfff0cf, 0.6 * (1. - 0.6 * k));
        if bloom > -0.12 && k < 1. { p.piece(fx::WHIRL, x, y - 40., 200. + 360. * k, 150. + 220. * k, g.now * 0.8, WHITE, 1. - span(bloom, 0.3, 0.4)) }
        if bloom > 0. {
            let (sheet, size) = wear(&b.cub, p.art);
            let up = span(bloom, 0., 0.4);
            ground_shadow(p, x, y, size, up);
            let mut f = figure(sheet, x, y + 8., size * 1.75 * (0.5 + 0.5 * up), 1., g.now);
            (f.flash, f.glow, f.squash) = ((BONE, 1. - span(bloom, 0.1, 0.4)), (GOLD, 0.8), thump(bloom, 0.16));
            scene(&mut f, false, bloom, &[(-9., 0.1, Pose::Down), (0.25, 0.2, Pose::Rest), (0.95 + 0.12 * i as f32, 0.14, Pose::Call), (1.4 + 0.12 * i as f32, 0.2, Pose::Rest)]);
            p.puppet(&f);
            p.whisper(x, y + 34., 24., BONE, up, &b.cub.name);
            if let Some(m) = &b.mother { p.whisper(x, y + 60., 17., MILK, up, format!("child of {}", m.name)) }
        }
    }
    if born.len() > ROW { p.whisper(800., 800., 20., MILK, span(bloom, 0.5, 0.3), format!("and {} more", born.len() - ROW)) }
}
/// Whoever got away is older tomorrow.
fn grow(p: &mut Canvas, g: &Game, them: &[&(Hunter, Hunter)], t: f32) {
    let names = |k: usize| them.iter().take(k).map(|g| g.0.name.clone()).collect::<Vec<_>>().join(" and ");
    let big = if them.len() < 3 { format!("You left {} alive", names(2)) } else { format!("You left {} alive", them.len()) };
    head(p, t, &big, "What you leave alone grows up, and has children.", CORAL);
    let n = them.len().min(ROW);
    let gap = (1060. / n as f32).min(340.);
    let bloom = t - TURN;
    for (i, (was, now)) in them.iter().take(ROW).map(|g| (&g.0, &g.1)).enumerate().rev() {
        let x = place(i, n, gap);
        let y = 700. + (i % 2) as f32 * 26.;
        let ([old, big], a) = ([was, now].map(|h| wear(h, p.art)).map(|(s, h)| (s, h * 1.75)), span(t, 0., 0.4));
        let changes = was.stage() != now.stage() || was.gift != now.gift;
        let mut f = figure(big.0.clone(), x, y + 8., big.1, 1., g.now);
        let k = span(bloom, -0.12, 0.7);
        if changes {
            p.glow(x, y - 70., 560. * k, 0xffb090, 0.5 * (1. - 0.6 * k));
            if bloom > -0.12 && k < 1. { p.piece(fx::WHIRL, x, y - 40., 220. + 420. * k, 170. + 250. * k, g.now * 0.8, WHITE, 1. - span(bloom, 0.3, 0.4)) }
            evolve(&mut f, old, big, bloom);
        }
        ground_shadow(p, x, y, f.h * 0.6, a);
        f.fade = a;
        if changes && bloom > 0.6 { f.glow = (CORAL, 0.8) }
        p.puppet(&f);
        p.whisper(x, y + 34., 24., BONE, a, &now.name);
        let line = match () {
            _ if bloom < 0. => title(was),
            _ if was.gift != now.gift => format!("{}. It spits farther now", title(now)),
            _ => title(now),
        };
        p.whisper(x, y + 60., 17., if changes && bloom > 0. { CORAL } else { MILK }, a, line);
    }
    if them.len() > ROW { p.whisper(800., 800., 20., MILK, a_(bloom), format!("and {} more", them.len() - ROW)) }
}
fn a_(bloom: f32) -> f32 { span(bloom, 0.5, 0.3) }
fn come(p: &mut Canvas, g: &Game, born: &[&Birth], t: f32) {
    head(p, t, if born.len() == 1 { "Somebody comes over the ridge" } else { "Strangers come over the ridge" }, "The wood has room for more of them.", MILK);
    let n = born.len().min(ROW);
    for (i, b) in born.iter().take(ROW).enumerate() {
        let (sheet, size) = wear(&b.cub, p.art);
        let k = span(t, 0.2 + 0.15 * i as f32, 1.);
        let (x, y) = (place(i, n, (980. / n as f32).min(300.)) + 420. * (1. - k), 690. + (i % 2) as f32 * 26.);
        ground_shadow(p, x, y, size, k);
        let mut f = figure(sheet, x, y + 8., size * 1.75, -1., g.now);
        if k < 1. { walk(&mut f, Some(b.cub.body), 2.99 * k) }
        f.fade = k;
        p.puppet(&f);
        p.whisper(x, y + 34., 24., BONE, k, &b.cub.name);
        p.whisper(x, y + 60., 17., MILK, k, title(&b.cub));
    }
}
/// What the night comes to: who hunts you next, and what is in your sack.
fn pack(p: &mut Canvas, g: &Game, run: &Run, d: &Dusk, t: f32) {
    p.glyph(Icon::Dot, 800., 116., 1500., 330., INK, 0.55);
    let s = &run.spoils;
    let (big, c) = match s.outcome {
        _ if d.fell => (format!("You fell. {} more and it's over", ["Twice", "Once"][(run.falls - 1).clamp(0, 1) as usize]), CORAL),
        Some(Outcome::Goal) => ("The hunt went well".to_string(), GOLD),
        _ => ("You came home early".to_string(), MILK),
    };
    p.whisper(800., 84., 46., c, span(t, 0., 0.3), big);
    crowd(p, g, &run.wood, vec2(800., 640.), 1180., 1.15, t);
    p.whisper(800., 742., 21., MILK, span(t, 0.4, 0.3), format!("{} of them hunt you next", run.wood.len()));
    // The sack.
    let mut row: Vec<(String, String)> = vec![];
    if s.xp > 0 { row.push(("props/star".into(), format!("{} XP", s.xp))) }
    if s.amber > 0 { row.push(("goods/amber".into(), s.amber.to_string())) }
    for (i, n) in s.parts.into_iter().enumerate().filter(|x| x.1 > 0) { row.push((format!("goods/part-{i}"), n.to_string())) }
    let prize = match &s.prize { Some(Prize::Good(x)) => Some((crate::village::good_pic(x), x.name())), Some(Prize::Heart(n)) => Some(("ui/heart".into(), format!("+{n} max HP"))), _ => None };
    row.extend(prize);
    let wide = |r: &(String, String)| 64. + r.1.len() as f32 * 11.;
    let mut x = 800. - row.iter().map(wide).sum::<f32>() * 0.5;
    for (i, r) in row.iter().enumerate() {
        let a = span(t, 0.5 + 0.12 * i as f32, 0.2);
        if r.0 == "props/star" { p.glow(x + 24., 152., 60., GOLD, a); p.glyph(Icon::Dot, x + 24., 152., 18., 18., GOLD, a) } else { p.pic(&r.0, x + 24., 152., 46., 46., WHITE, a) }
        p.whisper_left(x + 52., 152., 21., BONE, a, &r.1);
        x += wide(r);
    }
    for (i, h) in s.kin.iter().enumerate() { p.whisper(800., 200. + 28. * i as f32, 21., TEAL, span(t, 0.8, 0.3), format!("{} is yours now", h.name)) }
    p.button(800., 834., 300., 76., "Go home", Cmd::Next, true);
}
/// Everybody of a pack side by side, each with what it can do under its feet.
pub fn crowd(p: &mut Canvas, g: &Game, pack: &[Hunter], mid: Vec2, wide: f32, k: f32, t: f32) {
    let mut all: Vec<&Hunter> = pack.iter().collect();
    all.sort_by_key(|h| (h.age, h.id));
    let n = all.len();
    let gap = (190. * k).min(wide / n.max(1) as f32);
    for (i, h) in all.into_iter().enumerate() {
        let (x, y) = (mid.x + (i as f32 - (n - 1) as f32 * 0.5) * gap, mid.y + (i % 2) as f32 * 14. * k);
        let a = span(t, 0.05 * i as f32, 0.35);
        let (sheet, size) = wear(h, p.art);
        ground_shadow(p, x, y, size * k * 0.62, a);
        let mut f = figure(sheet, x + (1. - a) * 70., y + 6. * k, size * k, -1., g.now);
        f.fade = a;
        if a < 1. { walk(&mut f, Some(h.body), 0.99 * a) }
        if h.felled { f.glow = (CORAL, 0.8) }
        let over = p.inside(x, y - size * k * 0.4, gap * 0.9, size * k + 60.);
        if over { f.glow = (GOLD, 0.8) }
        p.puppet(&f);
        let gifts: Vec<Gift> = h.gifts().skip(1).collect();
        for (j, &q) in gifts.iter().enumerate() { p.badge(gift_icon(q), x + (j as f32 - (gifts.len() - 1) as f32 * 0.5) * 30., y + 32., 28. * a, WHITE) }
        if over { p.tip = Some((h.name.clone(), told(h))) }
    }
}
