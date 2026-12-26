//! What a blow throws up: its mark, sparks, numbers, broken emblems, the wave of a great deed and the eyes in the dark wood.
use super::{*, fx::*, scene::{EYES, Tide, VALLEY, deed}};
use crate::night::emblem;

/// The light of an effect that gives any. It is dim: a blow darkens the floor and colours what is left.
pub fn burns(cell: u8) -> Option<u32> {
    match cell { WHIRL => Some(0x7a5c30), SLASH | BITE => Some(0x8a2a1c), SHOCK | GROUND | PIERCE => Some(0x7c4a18), BLOOM => Some(0x584290), VENOM => Some(0x3e5418), _ => None }
}
pub fn puff(p: &mut Canvas, x: &Puff) {
    if x.age < 0. {
        return;
    }
    let k = x.age / x.life;
    p.lie = if matches!(x.cell, CRACK | GROUND) { Lie::Ground } else { Lie::Foot(x.at + if x.under { Vec2::ZERO } else { AIR }) };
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

/// Whatever flies does so about this high over the ground.
const AIR: Vec2 = vec2(0., 55.);
/// Shots, sparks, rings and numbers.
pub fn air_layer(p: &mut Canvas, s: &Show) {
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
            Shot::Moon | Shot::Dust | Shot::Light => {
                let c = match b.kind { Shot::Moon => 0xb58cff, Shot::Dust => 0xe3b6ff, _ => 0xffc46a };
                let big = if b.kind == Shot::Light { 2.4 } else { 1. };
                for i in 0..5 {
                    let q = at - dir * i as f32 * 15. * big;
                    p.glow(q.x, q.y, (74. - i as f32 * 12.) * big, c, 0.75 - i as f32 * 0.14);
                }
                p.glow(at.x, at.y, 44. * big, 0xfff6ff, 1.);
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
    for w in &s.wards { ward(p, s, w) }
    for &(at, t) in &s.hearts {
        lie(p, at);
        let k = 1. + 0.8 * (1. - span(t, 0., 0.16)) + 0.12 * (t * 9.).sin().max(0.);
        p.pic("ui/heart", at.x, at.y - 150. - 50. * ease(t / 1.4), 58. * k, 51. * k, WHITE, span(t, 0., 0.08) * (1. - span(t, 0.9, 0.5)));
    }
    noted(p, s);
    for x in &s.floats { float(p, x) }
    if let Some((n, at, t)) = s.streak {
        // One word for all of them, clear of the signs.
        lie(p, at);
        let c = p.place(at.x, at.y - 290.).max(vec2(0., 170.));
        let lens = std::mem::replace(&mut p.lens, (Vec2::ZERO, 1.));
        p.lie = Lie::Page;
        let k = 1. + 0.7 * (1. - (t / 0.14).min(1.)).powi(2);
        let (px, a) = (((52. + 13. * n as f32) * k / 6.).round() * 6., 1. - span(t, 0.9, 0.4));
        let word = ["Two!", "Three!", "Four!", "Five!", "Six!"][n - 2];
        p.glow(c.x, c.y, px * 5., 0xffa23c, 0.45 * a);
        outlined(p, c, px, GOLD, a, 2, word);
        p.lens = lens;
    }
    if let Some((word, line, t)) = s.word {
        // The camera may still be close. Words across the valley don't move with it.
        let lens = std::mem::replace(&mut p.lens, (Vec2::ZERO, 1.));
        let a = span(t, 0.35, 0.3) * (1. - span(t, WORD - 0.5, 0.5));
        p.lie = Lie::Page;
        for _ in 0..2 { p.pic("gen/glow", 800., 172., 6000., 460., INK, 0.9 * a) }
        p.whisper(800., 156. + 10. * (1. - span(t, 0.35, 0.4)), 52., GOLD, a, word);
        p.whisper(800., 206., 22., BONE, a * span(t, 0.7, 0.3), line);
        p.lens = lens;
    }
}
/// Behind everybody who stands: the dark around a great moment, what runs over the ground, and the marks of blows.
pub fn under(p: &mut Canvas, s: &Show) {
    p.lie = Lie::Page;
    p.rect(800., 450., 5000., 3000., INK, s.veil);
    if let Some(t) = &s.tide { eyes(p, t) }
    p.lie = Lie::Ground;
    // A thin fill and a strong edge, so that the ground stays ground.
    let glow = |p: &mut Canvas, h: Hex, a: f32| for (name, k) in [("gen/hex", 0.3), ("gen/soft", 1.)] { p.pic(name, spot(h).x, spot(h).y, HEX.x, HEX.y, 0xff4a2c, k * a) };
    // An Elder has reared: where it will strike lights up out of the dark, hex by hex.
    for (i, &h) in s.stage.lights.iter().enumerate() {
        let t = s.stage.lit(i);
        if t > 0. && t < 0.6 { glow(p, h, 1. - t / 0.6) }
    }
    if let Some(g) = &s.stage.great {
        let (r, (_, c)) = (g.front(), deed(g.body));
        // What it is about to hit burns brighter the higher it rises.
        for &h in g.hexes.iter().filter(|&&h| g.way_to(h) > r) { glow(p, h, 0.35 + 0.65 * g.risen().powi(2)) }
        let k = r / VALLEY;
        if (0. ..1.25).contains(&k) {
            let a = 1. - span(k, 0.75, 0.5);
            p.shine("gen/glow", g.at, 520., 340., 0., c, 0.7 * (1. - k).max(0.));
            for (at, wide, c, a) in [(r - 34., 150., c, 0.5 * a), (r, 64., c, 0.95 * a), (r + 6., 20., 0xfffbe8, a)] { ring(p, g.at, at, wide, c, a) }
        }
    }
    for x in s.puffs.iter().filter(|x| x.under) { puff(p, x) }
    p.lie = Lie::Ground;
}
/// A front of light that runs over the ground, so far from `at` and so wide. It is laid in short pieces, because the valley bends it.
fn ring(p: &mut Canvas, at: Vec2, r: f32, wide: f32, c: u32, a: f32) {
    if r < 20. { return }
    p.lie = Lie::Page;
    const N: usize = 60;
    let spot = |i: usize| far(at + Vec2::from_angle(i as f32 / N as f32 * std::f32::consts::TAU) * vec2(r, r / 1.5));
    for i in 0..N {
        let ((u, k), (v, _)) = (spot(i), spot(i + 1));
        let mid = (u + v) * 0.5;
        if (-100. ..1700.).contains(&mid.x) && (330. ..960.).contains(&mid.y) { p.shine("gen/glow", mid, u.distance(v) * 2.6 + wide * 0.5, wide * k, (v - u).to_angle(), c, a) }
    }
    p.lie = Lie::Ground;
}
/// Eyes in the wood behind the board. They open one after the other, come nearer, and go out when their owner jumps.
fn eyes(p: &mut Canvas, t: &Tide) {
    for (i, &at) in t.eyes.iter().enumerate().skip(t.out) {
        let k = span(t.age, 0.02 + 0.28 * i as f32 / t.eyes.len() as f32, 0.12);
        let near = 1. + 0.75 * (t.age / EYES).min(1.4);
        // Once they blink.
        let open = k * if (t.age - 0.42 - 0.02 * i as f32).abs() < 0.03 { 0.15 } else { 1. };
        p.pic("gen/glow", at.x, at.y, 260. * near, 170. * near, INK, 0.85 * k);
        p.shine("gen/glow", at, 150. * near, 90. * near, 0., 0xff8a3c, 0.55 * k);
        for x in [-17., 17.] {
            let x = at.x + x * near;
            p.glyph(Icon::Dot, x, at.y, 21. * near, 15. * near * open, 0xffc04a, k);
            p.glyph(Icon::Dot, x, at.y, 5. * near, 14. * near * open, 0x140a06, k);
        }
    }
}
/// One number or one sign that leaves a body.
fn float(p: &mut Canvas, x: &Float) {
    let pop = 1. + 0.9 * (1. - (x.age / 0.13).min(1.)).powi(2);
    let k = 1. - (1. - (x.age / 0.5).min(1.)).powi(3);
    let mut at = x.at + x.go * k;
    // Never out of the picture, wherever the camera is.
    let ((v, near), (eye, zoom)) = (far(at), p.lens);
    let seen = eye.x + (v.x - eye.x) * zoom;
    at.x += (seen.clamp(64., 1536.) - seen) / (zoom * near);
    p.lie = Lie::Foot(x.at + vec2(0., 80.));
    let a = 1. - span(x.age, 0.68, 0.3);
    if let Some(sign) = x.sign {
        // A sign alone is as large as a number, beside one it is small.
        let (c, w) = if x.text.is_empty() { (at, 58. * pop) } else { (at + vec2((x.go.x.signum() * 0.62 * x.px).min(0.) - 0.62 * x.px, 0.), 38.) };
        p.pic("gen/glow", c.x, c.y, w * 2.4, w * 2.4, INK, 0.75 * a);
        match sign {
            Sign::Shield => { p.glyph(Icon::Shield, c.x, c.y, w * 1.16, w * 1.16, 0x0b3036, a); p.glyph(Icon::Shield, c.x, c.y, w, w, 0x9ff0e4, a) }
            Sign::Venom => p.piece(fx::DROP, c.x, c.y, w * 1.5, w * 1.5, 0., 0xb6ff50, a),
            Sign::Flame => p.pic("ui/gem", c.x, c.y, w, w, WHITE, a),
            Sign::Broken => p.pic("ui/heart-broken", c.x, c.y, w, w, WHITE, a),
        }
    }
    if x.text.is_empty() { return }
    // Few sizes, so that few letters have to be drawn anew.
    let px = (x.px * pop / 6.).round() * 6.;
    outlined(p, at, px, x.col, a, 1, &x.text);
    if x.twice {
        let a = a * (1. - span(x.age, 0.45, 0.15));
        outlined(p, at - vec2(0., x.px * 0.78), 30., 0xfff0c0, a, 1, "x2");
    }
}
/// Letters that can be read on any ground.
fn outlined(p: &mut Canvas, at: Vec2, px: f32, c: u32, a: f32, font: usize, v: &str) {
    let w = 2. + px * 0.03;
    for d in [vec2(-w, 0.), vec2(w, 0.), vec2(0., -w), vec2(0., w * 1.3)] { p.text(at.x + d.x, at.y + d.y, px, INK, 0.85 * a, font, 0, v) }
    p.text(at.x, at.y, px, c, a, font, 0, v);
}
/// A blow that did nothing. The emblem of its way flies at the beast and breaks on it.
fn ward(p: &mut Canvas, s: &Show, w: &Ward) {
    let Some(a) = s.units.iter().find(|u| u.id() == w.id) else { return };
    let dir = (a.at - w.from).normalize_or(Vec2::X);
    let chest = a.at + a.lunge - vec2(0., 84.);
    p.lie = Lie::Foot(a.at);
    let t = w.age;
    if w.why == Why::Spared {
        // Not yet. It is as if you had struck a bell.
        let k = 1. - (1. - (t / 0.5).min(1.)).powi(3);
        p.shine("gen/wave", chest, 170. + 190. * k, 170. + 190. * k, 0., GOLD, 0.9 * (1. - span(t, 0.1, 0.45)));
        let c = chest - vec2(0., 118. + 16. * k);
        let (on, shake) = (span(t, 0., 0.06) * (1. - span(t, 0.75, 0.3)), (t * 55.).sin() * 0.16 * (1. - t * 2.).max(0.));
        p.pic("gen/glow", c.x, c.y, 190., 190., INK, 0.6 * on);
        return p.stamp("props/crown", None, c.x, c.y, 96. * (1.3 - 0.3 * k), 64. * (1.3 - 0.3 * k), shake, WHITE, on);
    }
    let big = if w.why == Why::Learned { 1. } else { 0.66 };
    let size = 132. * big;
    // In, and then in two.
    const HITS: f32 = 0.09;
    let broken = t - HITS;
    p.glow(chest.x, chest.y, 260. * big, TEAL, 0.5 * span(t, 0.03, 0.06) * (1. - span(t, 0.4, 0.4)));
    if broken < 0. {
        let c = chest - dir * 150. * (1. - t / HITS);
        return emblem(p, w.way, c.x, c.y, size * 1.25, 0.9);
    }
    let fade = 1. - span(broken, 0.6, 0.35);
    let cell = vec2(128. + 256. * (w.way as usize % 3) as f32, 128. + 256. * (w.way as usize / 3) as f32);
    let burst = 1. - (1. - (broken / 0.16).min(1.)).powi(2);
    for side in [-1., 1.] {
        // Each half turns over and falls.
        let c = chest + vec2(side * (size * 0.25 + 84. * big * burst + 60. * broken), -34. * burst + 250. * broken * broken);
        let turn = side * (0.2 * burst + 0.75 * broken);
        if w.way == Way::Venom {
            p.piece(fx::DROP, c.x, c.y, size * 0.7, size * 0.7, turn, 0xb6ff50, fade);
        } else {
            let half = Rect::from_center_size(cell + vec2(side * 63.5, 0.), vec2(127., 255.));
            p.stamp("ui/ways", Some(half), c.x, c.y, size * 0.5, size, turn, WHITE, fade);
        }
    }
    let crack = 1. - span(broken, 0.05, 0.16);
    if crack > 0. { p.shine("gen/glow", chest, 26., size * 2.1, 0.2, 0xe8fffb, crack) }
}
/// Drawn right over a beast: the part of its body that has learned your way lights up.
pub fn learned(p: &mut Canvas, s: &Show, a: &Actor, fig: &Puppet) {
    let Some(w) = s.wards.iter().find(|w| w.id == a.id() && w.why == Why::Learned && w.age < 0.95) else { return };
    let Some(h) = &a.hunter else { return };
    let Some(part) = crate::battle::part_of(p, fig, h.body, w.way.gift()) else { return };
    let (t, beat) = (w.age, |at: f32| (1. - ((w.age - at) / 0.22).abs()).max(0.));
    let grow = 1. + 0.28 * beat(0.16) + 0.14 * beat(0.52);
    p.shine("gen/glow", vec2(part.x, part.y), part.h * 2., part.h * 2., 0., TEAL, 0.8 * (1. - span(t, 0.5, 0.4)));
    p.puppet(&Puppet { h: part.h * grow, fade: span(t, 0.04, 0.05) * (1. - span(t, 0.65, 0.3)), flash: (WHITE, 0.85 * beat(0.12).max(beat(0.5) * 0.7)), glow: (0x9ff0e4, 1.), light: Vec3::ONE, burn: 0., ..part });
}
/// The flame that every kill gives back, on its way from the dead to the others on your bar.
pub fn prizes(p: &mut Canvas, f: &Fight, s: &Show) {
    let Some(first) = crate::battle::bar(f).into_iter().next() else { return };
    let to = vec2(first.1 - first.2 * 0.5 - 36., 850.);
    for &(at, t) in s.prizes.iter().filter(|x| x.1 > 0.) {
        let from = far(at).0 - vec2(0., 60.);
        // It leaps up, thinks, and dives.
        let (up, k) = (1. - (1. - (t / 0.3).min(1.)).powi(3), span(t, 0.28, PRIZE - 0.28));
        let k = k * k * (3. - 2. * k);
        let path = |k: f32| (from - vec2(0., 70. * up)).lerp(to, k * k) + vec2(0., -60. * (k * std::f32::consts::PI).sin());
        for i in (0..6).rev() { p.shine("gen/glow", path((k - 0.035 * i as f32).max(0.)), 84. - 11. * i as f32, 84. - 11. * i as f32, 0., 0xff9a3c, (0.75 - 0.11 * i as f32) * up) }
        let c = path(k);
        let w = 37. * (0.4 + 0.6 * up) * (1.5 - 0.5 * k);
        p.pic("ui/gem", c.x, c.y, w, w, WHITE, up);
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
            emblem(p, way, on.x, on.y, size, span(t, 0.08, 0.06) * (1. - small));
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
