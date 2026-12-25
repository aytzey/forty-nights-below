//! What flies, bursts, falls and drifts over the board.
use super::*;

/// The light of an effect that gives any.
pub(super) fn burns(cell: u8) -> Option<u32> {
    match cell { fx::STAR => Some(0xffdca0), fx::MOON => Some(0xb58cff), fx::WHIRL => Some(0xffd890), _ => None }
}
pub(super) fn puff(p: &mut Canvas, x: &Puff) {
    if x.age < 0. {
        return;
    }
    let k = x.age / x.life;
    let w = x.size.0 + (x.size.1 - x.size.0) * (1. - (1. - k) * (1. - k));
    if !x.under { p.lie = Lie::Foot(x.at + AIR) }
    if let Some(c) = burns(x.cell) { p.shine("gen/glow", x.at, w * 2.4, w * 2., 0., c, 0.6 * (1. - k)) }
    p.piece(x.cell, x.at.x, x.at.y, w, w * x.flat, x.angle, WHITE, 1. - span(k, 0.45, 0.55));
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
    for x in &s.floats {
        let pop = 1. + 0.7 * (1. - (x.age / 0.12).min(1.)).powi(2);
        let y = x.at.y - 46. * ease(x.age / 0.9);
        lie(p, x.at);
        p.loud(x.at.x, y, x.px * pop, x.col, 1. - span(x.age, 0.75, 0.4), &x.text);
    }
}
