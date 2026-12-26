//! What flies, bursts, falls and drifts over the board.
use super::*;

/// The light of an effect that gives any. It is dim: a blow darkens the floor and colours what is left.
pub(super) fn burns(cell: u8) -> Option<u32> {
    match cell { WHIRL => Some(0x7a5c30), SLASH | BITE => Some(0x8a2a1c), SHOCK | GROUND | PIERCE => Some(0x7c4a18), BLOOM => Some(0x584290), VENOM => Some(0x3e5418), _ => None }
}
pub(super) fn puff(p: &mut Canvas, x: &Puff) {
    if x.age < 0. {
        return;
    }
    let k = x.age / x.life;
    if !x.under { p.lie = Lie::Foot(x.at + AIR) }
    if (SLASH..=GROUND).contains(&x.cell) {
        // There at once, a little too large, then it tears away.
        let w = x.size.1 * 1.22 * if k < 0.2 { 0.72 + 0.4 * (k / 0.2).sqrt() } else { 1.12 - 0.12 * span(k, 0.2, 0.3) + 0.1 * span(k, 0.5, 0.5) };
        let i = (x.cell - SLASH) as f32;
        let corner = vec2(i % 3., (i / 3.).floor()) * 512.;
        if let Some(c) = burns(x.cell) { p.glow(x.at.x, x.at.y, w * 1.5, c, 1. - k) }
        return p.stamp("ui/fx-big", Some(Rect::from_corners(corner + 1., corner + 511.)), x.at.x, x.at.y, w, w * x.flat, x.angle, WHITE, 1. - span(k, 0.55, 0.45));
    }
    let w = x.size.0 + (x.size.1 - x.size.0) * (1. - (1. - k) * (1. - k));
    if let Some(c) = burns(x.cell) { p.shine("gen/glow", x.at, w * 2.4, w * 2., 0., c, 1. - k) }
    let (cell, tint) = if x.cell == VENOM { (DUST, 0x9fd648) } else { (x.cell, WHITE) };
    p.piece(cell, x.at.x, x.at.y, w, w * x.flat, x.angle, tint, 1. - span(k, 0.45, 0.55));
}
/// A steady number from 0 to 1 for one thing among many.
pub(super) fn toss(i: i32) -> f32 {
    ((i as f32 * 12.9898).sin() * 43758.547).fract().abs()
}
/// Leaves, snow, sparks: one slow loop each, carried by the same wind.
pub(super) fn weather(p: &mut Canvas, g: &Game, ground: &str, air: u32, dark: f32) {
    // Fireflies come out when it is dark and warm.
    if matches!(ground, "hollow" | "heart" | "grotto") && dark > 0.2 && !crate::paint::plain() {
        for i in 0..14 {
            let (a, b) = (toss(i + 30), toss(i + 110));
            let t = g.now * (0.25 + 0.2 * a) + a * 40.;
            let at = vec2(90. + b * 1420. + (t * 1.7).sin() * 70. + (t * 0.6).cos() * 40., 190. + a * 520. + (t * 2.3).cos() * 34.);
            let on = ((g.now * (0.9 + b) + a * 20.).sin() * 1.6).clamp(0., 1.) * (dark - 0.2);
            p.shine("gen/glow", at, 15., 15., 0., 0xe8ff7a, on);
            p.shine("gen/glow", at, 70., 60., 0., 0xc8ff5a, 0.16 * on);
        }
    }
    // A few flakes pass right before the eye.
    for i in 0..if ground == "frost" { 7 } else { 0 } {
        let (a, b) = (toss(i + 200), toss(i + 260));
        let k = (g.now * (0.16 + 0.07 * b) + a).fract();
        p.glow(b * 1900. - 250. + k * 420. + (g.now * 0.8 + a * 9.).sin() * 50., -60. + k * 1020., 44. + 40. * a, 0xdfeaff, 0.3);
    }
    let n = if ground == "frost" { 46 } else { 16 };
    for i in 0..n {
        let (a, b) = (toss(i), toss(i + 70));
        let fall = match ground { "frost" => 0.09, "hollow" => 0.055, _ => 0.03 } * (0.7 + 0.6 * b);
        let k = (g.now * fall + a).fract();
        let gust = wind(b * 1600., g.now);
        let x = b * 1900. - 200. + k * 260. + (g.now * (0.6 + a) + a * 9.).sin() * 34. + gust * 260.;
        let show = (k * 9.).min(1.) * ((1. - k) * 6.).min(1.);
        match ground {
            "hollow" => p.piece(LEAF, x, 40. + k * 760., 24. + 10. * a, (24. + 10. * a) * (0.35 + 0.65 * (g.now * 2.2 + a * 20.).sin().abs()), g.now * (0.8 + a) + a * 6., 0xd8c8a8, 0.85 * show),
            "frost" => p.glyph(Icon::Dot, x, 40. + k * 760., 4. + 4. * a, 4. + 4. * a, air, 0.7 * show),
            "heart" | "brink" => p.glow(x, 800. - k * 760., 10. + 9. * a, air, 0.8 * show),
            _ => p.glow(x, 60. + k * 720., 9. + 8. * a, air, 0.6 * show),
        }
    }
}

/// Whatever flies does so about this high over the ground.
const AIR: Vec2 = vec2(0., 55.);
/// Shots, sparks, rings and numbers.
pub(super) fn air_layer(p: &mut Canvas, s: &Show) {
    for x in s.puffs.iter().filter(|x| !x.under) {
        puff(p, x);
    }
    let lie = |p: &mut Canvas, at: Vec2| p.lie = Lie::Foot(at + AIR);
    for b in s.bolts.iter().filter(|b| b.age >= 0.) {
        let k = b.age / b.life;
        let at = b.from.lerp(b.to, k) - vec2(0., (k * std::f32::consts::PI).sin() * if b.kind == Shot::Arrow { 16. } else { 34. });
        let dir = (b.to - b.from).normalize_or_zero();
        lie(p, at);
        match b.kind {
            Shot::Arrow => {
                p.line(at - dir * 74., at - dir * 20., 3., 0xfff0c8, 0.35);
                p.line(at - dir * 38., at, 4., 0x6b4524, 1.);
                p.arrow(at.x, at.y, 22., dir.to_angle(), 0xffe9b8, 1.);
            }
            Shot::Moon | Shot::Dust => {
                let c = if b.kind == Shot::Moon { 0xb58cff } else { 0xe3b6ff };
                for i in 0..5 {
                    let q = at - dir * i as f32 * 15.;
                    p.glow(q.x, q.y, 74. - i as f32 * 12., c, 0.75 - i as f32 * 0.14);
                }
                p.glyph(Icon::Dot, at.x, at.y, 17., 17., 0xfff6ff, 1.);
            }
            Shot::Tongue => {
                let tip = b.from.lerp(b.to, (k * std::f32::consts::PI).sin());
                p.line(b.from, tip, 13., 0x4a1722, 1.);
                p.line(b.from, tip, 9., 0xef7f8e, 1.);
                p.glyph(Icon::Dot, tip.x, tip.y, 22., 22., 0xf492a0, 1.);
            }
        }
    }
    for b in &s.bits {
        let k = b.age / b.life;
        lie(p, b.at);
        match b.cell {
            Some(c) => p.piece(c, b.at.x, b.at.y, b.size * 1.5, b.size * 1.5, b.angle, WHITE, 1. - span(k, 0.7, 0.3)),
            // A spark is as long as it is fast.
            None => {
                let (w, fast) = (b.size * (1. - k * 0.6), b.v.length());
                p.shine("gen/glow", b.at - b.v * 0.016, w * 2.6 + fast * 0.085, w * 2., b.v.to_angle(), b.col, 1. - k * k);
            }
        }
    }
    // It can't be hurt that way: a shield, and what it holds off.
    for &(id, way, t) in &s.wards {
        let Some(u) = s.units.iter().find(|u| u.id() == id) else { continue };
        // A great one before its deed holds everything off, in gold.
        let (at, proud) = (u.at, u.hunter.as_ref().is_some_and(|h| h.takes(way) != 0));
        let (c0, c1) = if proud { (0x4a3208, 0xffd873) } else { (0x0f3a40, TEAL) };
        lie(p, at);
        let (a, k) = (1. - span(t, 0.55, 0.35), 1. + 0.5 * (1. - span(t, 0., 0.12)));
        let c = at + vec2((t * 60.).sin() * 7. * (1. - t * 4.).max(0.), -76.);
        p.glow(c.x, c.y, 210., c1, 0.5 * a);
        p.glyph(Icon::Shield, c.x, c.y, 130. * k, 130. * k, c0, a);
        p.glyph(Icon::Shield, c.x, c.y, 116. * k, 116. * k, c1, a);
        if !proud { crate::night::emblem(p, way, c.x, c.y - 5., 58. * k, a) }
    }
    for &(at, t) in &s.hearts {
        lie(p, at);
        let k = 1. + 0.8 * (1. - span(t, 0., 0.16)) + 0.12 * (t * 9.).sin().max(0.);
        p.pic("ui/heart", at.x, at.y - 150. - 50. * ease(t / 1.4), 58. * k, 51. * k, WHITE, span(t, 0., 0.08) * (1. - span(t, 0.9, 0.5)));
    }
    noted(p, s);
    for x in &s.floats {
        let pop = 1. + 0.8 * (1. - (x.age / 0.14).min(1.)).powi(2);
        let y = x.at.y - 40. * ease(x.age / 0.9);
        lie(p, x.at);
        // Few sizes, so that few letters have to be drawn anew.
        let px = (x.px * pop / 6.).round() * 6.;
        let a = 1. - span(x.age, 0.75, 0.4);
        for (dx, dy) in [(-3., 0.), (3., 0.), (0., -3.), (0., 4.)] { p.text(x.at.x + dx, y + dy, px, INK, 0.8 * a, 1, 0, &x.text) }
        p.text(x.at.x, y, px, x.col, a, 1, 0, &x.text);
    }
    if let Some((n, at, t)) = s.streak {
        // One word for all of them, clear of the signs.
        lie(p, at);
        // When all is over the words about it have the upper third.
        let c = p.place(at.x, at.y - 290.).max(vec2(0., if s.over.is_some() { 400. } else { 170. }));
        let lens = std::mem::replace(&mut p.lens, (Vec2::ZERO, 1.));
        p.lie = Lie::Page;
        let k = 1. + 0.7 * (1. - (t / 0.14).min(1.)).powi(2);
        let (px, a) = (((52. + 13. * n as f32) * k / 6.).round() * 6., 1. - span(t, 0.9, 0.4));
        let word = ["Two!", "Three!", "Four!", "Five!", "Six!"][n - 2];
        p.glow(c.x, c.y, px * 5., 0xffa23c, 0.45 * a);
        for (dx, dy) in [(-4., 0.), (4., 0.), (0., -4.), (0., 5.)] { p.text(c.x + dx, c.y + dy, px, INK, 0.8 * a, 2, 0, word) }
        p.text(c.x, c.y, px, GOLD, a, 2, 0, word);
        p.lens = lens;
    }
    if let Some((word, t)) = s.word {
        // The camera may still be close. Words across the valley don't move with it.
        let lens = std::mem::replace(&mut p.lens, (Vec2::ZERO, 1.));
        let a = span(t, 0.35, 0.3) * (1. - span(t, WORD - 0.5, 0.5));
        p.lie = Lie::Page;
        p.pic("gen/glow", 800., 226., 1500., 210., INK, 0.75 * a);
        p.whisper(800., 214. + 10. * (1. - span(t, 0.35, 0.4)), 52., GOLD, a, word);
        p.whisper(800., 262., 22., BONE, a * span(t, 0.7, 0.3), "Hunt on, or go home whenever you like.");
        p.lens = lens;
    }
}
/// What a way of dying looks like from far away.
fn hue(w: Way) -> u32 {
    [0x5ce0cf, 0xff5a4a, 0xf2ae3e, 0xff7a2a, 0xcf86f0, 0xb9e45a][w as usize]
}
/// Every death rises as the sign of how it happened, shrinks to a light and flies to the wood. There somebody has seen it.
fn noted(p: &mut Canvas, s: &Show) {
    // Clear of the lanterns on every ground.
    const EYES: [Vec2; 8] = [vec2(232., 268.), vec2(42., 284.), vec2(224., 196.), vec2(36., 208.), vec2(302., 238.), vec2(286., 168.), vec2(48., 130.), vec2(264., 118.)];
    let mut seen = [0; 2];
    for (i, &(at, way, t)) in s.deaths.iter().enumerate() {
        let right = if at == Vec2::ZERO { i % 2 } else { (at.x > 800.) as usize };
        let eye = EYES[seen[right] % EYES.len()];
        seen[right] += 1;
        let wood = if right == 1 { vec2(1600. - eye.x, eye.y) } else { eye };
        let c = hue(way);
        if t > 1.7 {
            // From now on it watches you.
            let open = span(t, 1.8, 0.25) * if (s.since + i as f32 * 1.3) % 5.3 < 0.13 { 0.1 } else { 1. };
            p.lie = Lie::Page;
            p.pic("gen/glow", wood.x, wood.y, 130., 90., INK, 0.7 * span(t, 1.7, 0.3));
            p.glow(wood.x, wood.y, 90., c, 0.35 + 0.5 * (1. - span(t, 2., 1.2)));
            for x in [-11., 11.] {
                p.glyph(Icon::Dot, wood.x + x, wood.y, 12., 10. * open, c, 1.);
                let to = (s.hero.at.x - wood.x).signum() * 2.;
                p.glyph(Icon::Dot, wood.x + x + to, wood.y + 0.5, 3.5, 7.5 * open, 0x05090d, 0.9);
            }
        }
        if t > 1.85 { continue }
        let (foot, k) = far(at);
        let from = foot - vec2(0., 150. * k);
        let (small, fly) = (span(t, 0.75, 0.2), ((t - 0.9) / 0.85).clamp(0., 1.));
        let fly = fly * fly * (3. - 2. * fly);
        p.lie = Lie::Page;
        let on = from.lerp(wood, fly) - vec2(0., (fly * std::f32::consts::PI).sin() * 110.);
        if small < 1. {
            let size = 104. * (1. + 0.9 * (1. - span(t, 0.1, 0.12))) * (1. - 0.85 * small);
            p.glow(on.x, on.y, 260., c, 0.6 * span(t, 0.1, 0.1) * (1. - small));
            crate::night::emblem(p, way, on.x, on.y, size, span(t, 0.08, 0.06) * (1. - small));
        }
        if small > 0. {
            let out = 1. - span(t, 1.7, 0.15);
            for j in 0..7 {
                // A short tail behind the light.
                let b = (fly - j as f32 * 0.022).max(0.);
                let q = from.lerp(wood, b) - vec2(0., (b * std::f32::consts::PI).sin() * 110.);
                p.shine("gen/glow", q, 46. - 5. * j as f32, 46. - 5. * j as f32, 0., c, small * out * (0.8 - 0.1 * j as f32));
            }
            p.glyph(Icon::Dot, on.x, on.y, 11., 11., 0xfff8e8, small * out);
        }
    }
    // Both sheets have to be there before the first blow falls.
    for n in ["ui/fx-big", "ui/ways"] { p.art.get(n); }
}
