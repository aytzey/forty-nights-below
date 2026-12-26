//! What drifts over the board. Whatever a blow throws up is in show/signs.rs.
use super::*;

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
            "hollow" => p.piece(fx::LEAF, x, 40. + k * 760., 24. + 10. * a, (24. + 10. * a) * (0.35 + 0.65 * (g.now * 2.2 + a * 20.).sin().abs()), g.now * (0.8 + a) + a * 6., 0xd8c8a8, 0.85 * show),
            "frost" => p.glyph(Icon::Dot, x, 40. + k * 760., 4. + 4. * a, 4. + 4. * a, air, 0.7 * show),
            "heart" | "brink" => p.glow(x, 800. - k * 760., 10. + 9. * a, air, 0.8 * show),
            _ => p.glow(x, 60. + k * 720., 9. + 8. * a, air, 0.6 * show),
        }
    }
}
