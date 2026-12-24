//! Somebody's life on the page: the book about it, its hearts and its scar, what it says, and the stones in the Grove.
use crate::{battle::{gift_icon, title}, game::*, pages::*, paint::*, show::*};
use bevy::prelude::*;
use nights_rules::*;

/// Ink on old paper.
const DARK: u32 = 0x3a2212;
const BROWN: u32 = 0x7a5533;
const RUST: u32 = 0xa33a22;

/// The hearts somebody has for you, `s` high.
pub fn hearts(p: &mut Canvas, x: f32, y: f32, s: f32, n: u8) {
    for i in 0..HEARTS {
        let x = x + (i as f32 - (HEARTS - 1) as f32 * 0.5) * s * 1.22;
        p.pic(if i < n { "ui/heart" } else { "ui/heart-off" }, x, y, s * 1.13, s, WHITE, if i < n { 1. } else { 0.9 });
    }
}
/// What its hearts mean for you.
pub fn heart_tip(run: &Run, id: u32) -> (String, String) {
    let n = run.bond(id);
    let more = "Come home from a trip together, or pet it, and it grows a heart.";
    (["No heart for you", "One heart", "Two hearts", "Three hearts"][n as usize].into(), match n {
        0 => format!("Sent on an errand, it won't come home.\n{more}"),
        3 => "Once a trip it throws itself in front of the blow that would end you.".into(),
        _ => format!("At three it would take a blow for you.\n{more}"),
    })
}
/// Where the flank is in every pose, up from the feet, in heights of the figure.
const FLANK: [[f32; 7]; 6] = [
    [0.36, 0.28, 0.34, 0.28, 0.27, 0.35, 0.34],
    [0.34, 0.41, 0.32, 0.23, 0.29, 0.35, 0.38],
    [0.47, 0.40, 0.48, 0.25, 0.47, 0.43, 0.39],
    [0.36, 0.30, 0.38, 0.26, 0.30, 0.37, 0.41],
    [0.31, 0.28, 0.29, 0.21, 0.24, 0.28, 0.35],
    [0.31, 0.25, 0.31, 0.16, 0.25, 0.33, 0.38],
];
/// The scar of a blow it took for you, on top of its figure.
pub fn scar(p: &mut Canvas, run: &Run, h: &Hunter, f: &Puppet) {
    let Some(up) = FLANK.get(h.body as usize).filter(|_| run.life(h.id).scar() && f.burn == 0.) else { return };
    let s = f.h * 0.23;
    p.stamp("ui/scar", None, f.x + f.face * f.h * 0.04, f.y - f.h * up[f.now as usize % 7] * f.squash, s, s * 1.04, f.lean, WHITE, f.fade);
}
/// A beast with everything it carries on its skin.
pub fn beast(p: &mut Canvas, run: &Run, h: &Hunter, f: Puppet) {
    p.puppet(&f);
    scar(p, run, h, &f);
}

/// The book about one of them, open at its page.
pub fn book(p: &mut Canvas, g: &Game, id: u32) {
    let Some((run, h)) = g.run().and_then(|r| Some((r, r.known(id)?))) else { return };
    p.cover(1.);
    p.backdrop("fields/life", 0., WHITE);
    let life = run.life(id);
    let gone = life.has(|d| matches!(d, Deed::Finished(_)));

    // Who it is.
    p.title(470., 104., 42., DARK, &h.name);
    p.center(470., 144., 19., BROWN, format!("{}, {}", title(h), temper(h).name().to_lowercase()));
    if p.inside(470., 130., 320., 70.) { p.tip = Some((temper(h).name().into(), temper(h).text().into())) }
    let skin: Vec<Gift> = h.gift.into_iter().chain(h.second).collect();
    let mut x = 470. - skin.len() as f32 * 22.;
    hearts(p, x, 186., 28., life.bond);
    if p.inside(x, 186., 120., 40.) { p.tip = Some(heart_tip(run, id)) }
    x += 86.;
    for gift in skin {
        p.badge(gift_icon(gift), x, 186., 34., WHITE);
        if p.inside(x, 186., 38., 38.) { p.tip = Some((gift.name().into(), gift.text().into())) }
        x += 44.;
    }
    let (sheet, size) = wear(h, p.art);
    let size = size * 1.62;
    p.glyph(Icon::Dot, 470., 520., size * 0.72, size * 0.13, DARK, 0.35);
    let mut f = figure(sheet, 470., 530., size, 1., g.now);
    if gone { (f.grey, f.fade) = (1., 0.55) }
    beast(p, run, h, f);
    p.center(470., 566., 20., if gone { RUST } else { DARK }, run.now(id));

    // Its family. A click turns to their page.
    let parents: Vec<u32> = h.parents.iter().flat_map(|q| [q.0, q.1]).collect();
    let mut young: Vec<u32> = life.deeds.iter().filter_map(|d| if let Deed::Child(c, _) = d.1 { Some(c) } else { None }).collect();
    young.reverse();
    young.truncate(if parents.is_empty() { 5 } else { 3 });
    let room = |n: usize| n as f32 * 116.;
    let mid = if parents.is_empty() || young.is_empty() { 0. } else { 34. };
    let mut x = 470. - (room(parents.len()) + room(young.len()) + mid) * 0.5 + 58.;
    for (label, ids) in [("Parents", &parents), ("Children", &young)] {
        if ids.is_empty() { continue }
        p.center(x + (ids.len() - 1) as f32 * 58., 610., 15., BROWN, if ids.len() == 1 && label == "Children" { "Child" } else { label });
        for &id in ids {
            let Some(o) = run.known(id) else { continue };
            let over = p.hit(x, 672., 108., 112., Cmd::Open(Menu::Life(id)));
            p.rect(x, 660., 104., 82., BROWN, 1.);
            p.rect(x, 660., 100., 78., if over { 0x2d5a5c } else { 0x17343c }, 1.);
            let dead = run.life(id).has(|d| matches!(d, Deed::Finished(_)));
            p.pic(&portrait_of(o.blood()), x, 660., 94., 74., if dead { 0x9aa0a8 } else { WHITE }, 1.);
            p.center(x, 714., 16., if over { RUST } else { DARK }, &o.name);
            x += 116.;
        }
        x += mid;
    }

    // What it lived through, as much of it as the page holds.
    let mut lines: Vec<(i32, Vec<String>)> = vec![];
    for n in (1..15).rev() {
        lines = run.story(id, n).into_iter().map(|(night, t)| (night, wrap(&t, 52))).collect();
        if lines.iter().map(|l| l.1.len() as f32 * 25. + 14.).sum::<f32>() < 640. { break }
    }
    if lines.is_empty() { p.center(1140., 380., 20., BROWN, "Nothing is written here yet.") }
    // A short life gets more air.
    let (rows, n) = (lines.iter().map(|l| l.1.len()).sum::<usize>() as f32, lines.len() as f32);
    let air = ((640. - rows * 25.) / n.max(1.)).clamp(14., 24.);
    let (mut y, mut last) = (118., 0);
    for (night, l) in lines {
        if night != last { p.left(858., y, 15., RUST, format!("Night {night}")) }
        last = night;
        for (i, t) in l.iter().enumerate() { p.left(940., y + i as f32 * 25., 19., DARK, t) }
        y += l.len() as f32 * 25. + air;
    }

    p.button(800., 846., 220., 64., "Close", Cmd::Close, true);
    if matches!(run.stage, Stage::Home) && run.home.den.iter().any(|k| k.h.id == id) {
        let over = p.button(1340., 846., 210., 58., "Let it go", Cmd::Free(id), false);
        if over { p.tip = Some(("Let it go".into(), "Its bed is free again. It will fight at your side once more.".into())) }
    }
}

/// Who lies beside whom in the Den: family and friends together, rivals apart, whoever has no heart for you last.
/// Gives each one its place, 0 for the first, about 1 more for each neighbour.
pub fn row(run: &Run, ids: &[u32]) -> Vec<(u32, f32, Option<Tie>)> {
    let mut rest = ids.to_vec();
    let mut out: Vec<(u32, f32, Option<Tie>)> = vec![];
    while !rest.is_empty() {
        let last = out.last().copied();
        let tie = |id: u32| last.and_then(|l| run.tie(l.0, id));
        let i = (0..rest.len()).min_by_key(|&i| (run.bond(rest[i]) == 0, match tie(rest[i]) { Some(Tie::Rival) => 2, None => 1, _ => 0 })).unwrap();
        let id = rest.remove(i);
        let t = tie(id);
        let far = match t { Some(Tie::Rival) => 1.22, None => 1., _ => 0.84 };
        out.push((id, last.map_or(0., |l| l.1 + far), t));
    }
    out
}
/// The hand over a head, and what comes of it. `t` is seconds since.
pub fn petting(p: &mut Canvas, x: f32, top: f32, t: f32) {
    if t > 2. { return }
    let a = span(t, 0., 0.15) * (1. - span(t, 1.3, 0.3));
    let k = (t * 7.).sin();
    p.stamp("ui/hand", None, x - 34. + k * 20., top + 12. - k.abs() * 5., 118., 48., 0.12 * k, WHITE, a);
    for i in 0..4 {
        let t = t - 0.35 - i as f32 * 0.2;
        if t > 0. {
            let s = 26. - i as f32 * 3.;
            p.pic("ui/heart", x + [-30., 26., -8., 44.][i] + (t * 4. + i as f32).sin() * 9., top - 12. - t * 74., s * 1.13, s, WHITE, 1. - span(t, 0.6, 0.6));
        }
    }
}

/// The middle of a bubble of this size and the side it hangs on: off everything in `red`, and off `busy` where it can.
fn free(head: Vec2, size: Vec2, red: &[Rect], busy: &[Rect]) -> Option<(Vec2, f32)> {
    let hits = |r: Rect, v: &[Rect]| v.iter().filter(|o| !o.intersect(r).is_empty()).count();
    let mut best: Option<(f32, Vec2, f32)> = None;
    for side in [size.x * 0.36, size.x * 0.5 + 40., size.x * 0.5 + 96., size.x * 0.5 + 150.] {
        for step in -4..8 {
            for s in [1., -1.] {
                let c = head + vec2(s * side, -size.y * 0.5 - 14. - step as f32 * 26.);
                let r = Rect::from_center_size(c, size);
                let out = r.min.x < 14. || r.max.x > 1586. || r.min.y < 62. || r.max.y > 735.;
                if out || hits(r, red) > 0 { continue }
                // Close by, clear of the others, and turned to the middle of the page.
                let cost = c.distance(head) + 60. * hits(r, busy) as f32 + if (800. - head.x) * s < 0. { 20. } else { 0. };
                if best.is_none_or(|b| cost < b.0) { best = Some((cost, c, s)) }
            }
        }
    }
    best.map(|b| (b.1, b.2))
}
/// What somebody says. `head` is over the head of the speaker. Where a bubble would hide what will be hit, there is none.
pub fn bubble(p: &mut Canvas, head: Vec2, text: &str, a: f32, red: &[Rect], busy: &[Rect]) {
    let lines = wrap(text, 24);
    let long = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as f32;
    let (w, h) = (long * 9.2 + 76., lines.len() as f32 * 22. + 46.);
    let Some((c, s)) = free(head, vec2(w, h), red, busy) else { return };
    // Too far off for the tail to reach: a few crumbs of paper lead to it.
    let tail = c + vec2(-s * w * 0.17, h * 0.72);
    if tail.distance(head) > 44. {
        for i in 1..4 {
            let q = tail.lerp(head + vec2(0., 12.), i as f32 / 4.);
            p.glyph(Icon::Dot, q.x, q.y, 15. - 2. * i as f32, 13. - 2. * i as f32, DARK, a);
            p.glyph(Icon::Dot, q.x, q.y, 11. - 2. * i as f32, 9. - 2. * i as f32, 0xf2e6c8, a);
        }
    }
    let k = 0.85 + 0.15 * ease(a);
    // The tail hangs from the lower side of the picture and points back at the speaker.
    p.paper(c.x, c.y + h * 0.1, w * k, h * 1.24 * k, s < 0., a);
    for (i, l) in lines.iter().enumerate() {
        let y = c.y - (lines.len() - 1) as f32 * 11. + i as f32 * 22.;
        p.written(c.x, y, 19., DARK, a, l);
    }
}

/// The stones of every winter, the youngest in front. Three have just been set when a winter is over.
pub fn stones(p: &mut Canvas, g: &Game) {
    p.backdrop("fields/stones", 0., WHITE);
    p.vignette(0.55);
    let all = &g.save.stones;
    let fresh = g.run().is_some_and(|r| matches!(r.stage, Stage::End(_)));
    p.whisper(800., 58., 46., BONE, 1., if fresh { "Three to remember" } else { "The stones" });
    p.whisper(800., 104., 19., MILK, 1., if fresh { "Every winter leaves three stones in the Grove." } else { "Three lives of every winter." });
    let here: Vec<&Stone> = all.iter().rev().skip(g.leaf * GROUND.len()).take(GROUND.len()).collect();
    // Back to front.
    for (i, s) in here.iter().enumerate().rev() {
        let (x, foot, size) = GROUND[i];
        let a = if fresh && i < 3 && g.leaf == 0 { span(g.t, 0.5 + (2 - i) as f32 * 0.7, 0.5) } else { 1. };
        stone(p, s, x, foot - size * 0.49 - (1. - a) * 26., size, a, i < 3);
    }
    if all.is_empty() { p.whisper(800., 560., 24., MILK, 1., "No stone yet. Live through a winter first.") }
    p.button(800., 850., 240., 66., if fresh { "Go home" } else { "Back" }, if fresh { Cmd::Home } else { Cmd::Grove }, true);
    if all.len() > GROUND.len() { p.button(1440., 850., 230., 58., "Other winters", Cmd::Leaf, false); }
}
/// Where the stones stand: the youngest three in front, two winters behind them. Middle, foot and size.
pub const GROUND: [(f32, f32, f32); 9] = [(1196., 806., 300.), (800., 806., 300.), (404., 806., 300.), (1470., 716., 184.), (998., 590., 142.), (1360., 566., 128.), (240., 572., 128.), (602., 590., 142.), (130., 716., 184.)];
fn stone(p: &mut Canvas, s: &Stone, x: f32, y: f32, size: f32, a: f32, front: bool) {
    let light = if front { WHITE } else { blend(0x8d9db8, WHITE, (size - 120.) / 90.) };
    p.pic("props/stone", x, y, size, size * 0.985, light, a);
    p.pic(&portrait_of(s.blood), x, y - size * 0.17, size * 0.44, size * 0.35, light, a);
    if s.scar { p.stamp("ui/scar", None, x + size * 0.05, y - size * 0.15, size * 0.12, size * 0.125, 0., light, a) }
    if front && a > 0.5 { p.title(x, y + size * 0.085, size * 0.1, 0x14222c, &s.name) }
    if !front { p.written(x, y + size * 0.09, size * 0.11, 0x14222c, a, &s.name) }
    if front {
        for (i, l) in wrap(&s.line, 22).iter().take(3).enumerate() { p.written(x, y + size * 0.18 + i as f32 * 21., 17., 0x22333f, a, l) }
    } else if p.inside(x, y, size * 0.9, size) {
        p.tip = Some((s.name.clone(), s.line.clone()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_bubble_never_hides_a_red_hex() {
        let (mut d, mut shown) = (Dice(3), 0);
        for _ in 0..400 {
            let red: Vec<Rect> = (0..d.pick(16)).map(|_| Rect::from_center_size(spot(Hex(d.pick(9) as i32, d.pick(6) as i32)), HEX * 0.8)).collect();
            let head = spot(Hex(d.pick(9) as i32, d.pick(6) as i32)) - vec2(0., 110.);
            let size = vec2(200. + d.pick(120) as f32, 90.);
            if let Some((c, _)) = free(head, size, &red, &[]) {
                shown += 1;
                assert!(red.iter().all(|r| r.intersect(Rect::from_center_size(c, size)).is_empty()));
            }
        }
        assert!(shown > 300, "most of them find a place: {shown}");
    }
    #[test]
    fn family_lies_side_by_side_and_the_cold_one_last() {
        let mut run = Run::new(Class::Lal, 5);
        let ids: Vec<u32> = run.pack.iter().map(|h| h.id).collect();
        for h in run.tree.iter_mut().filter(|h| h.id == ids[0]) { h.parents = Some((ids[2], 900)) }
        for &id in &ids { run.lore.lives.entry(id).or_default().bond = (id != ids[1]) as u8 }
        let row = row(&run, &ids);
        assert_eq!(row.iter().map(|r| r.0).collect::<Vec<_>>(), [ids[0], ids[2], ids[1]]);
        assert!(row[1].1 < 1. && row[1].2 == Some(Tie::Kin));
    }
}
