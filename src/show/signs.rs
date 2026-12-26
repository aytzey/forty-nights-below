//! What a blow throws up: its mark, sparks, rings and numbers.
use super::{*, fx::*};

/// Pieces of ui/fx, a sheet of 4 by 4, and from 16 on of ui/fx-big, 3 by 2.
pub mod fx {
    pub const FUR: u8 = 0;
    pub const SHELL: u8 = 1;
    pub const BARK: u8 = 2;
    pub const WING: u8 = 3;
    pub const LEAF: u8 = 4;
    pub const EMBER: u8 = 5;
    pub const ICE: u8 = 6;
    pub const DROP: u8 = 7;
    pub const CROWN: u8 = 10;
    pub const DUST: u8 = 11;
    pub const MOON: u8 = 12;
    pub const SMOKE: u8 = 13;
    pub const CRACK: u8 = 14;
    pub const WHIRL: u8 = 15;
    pub const SLASH: u8 = 16;
    pub const BITE: u8 = 17;
    pub const SHOCK: u8 = 18;
    pub const PIERCE: u8 = 19;
    pub const BLOOM: u8 = 20;
    pub const GROUND: u8 = 21;
    /// A cloud of dust, but green.
    pub const VENOM: u8 = 22;
}
/// One painted piece that grows and fades where it is.
pub struct Puff {
    pub cell: u8,
    pub at: Vec2,
    pub size: (f32, f32),
    /// Height over width.
    pub flat: f32,
    pub angle: f32,
    pub age: f32,
    pub life: f32,
    /// Lies on the ground, under everybody.
    pub under: bool,
}
/// What leaves a body when something is done to it: a number, a word, or a small picture with either.
pub struct Float {
    pub id: u32,
    pub at: Vec2,
    /// Where it leaves to: away from whoever struck.
    pub go: Vec2,
    pub text: String,
    pub icon: Option<String>,
    pub col: u32,
    pub px: f32,
    pub age: f32,
    pub life: f32,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Shot {
    Arrow,
    Moon,
    Dust,
    Tongue,
    Light,
}
pub struct Bolt {
    pub kind: Shot,
    pub from: Vec2,
    pub to: Vec2,
    pub age: f32,
    pub life: f32,
}
pub struct Bit {
    pub at: Vec2,
    pub v: Vec2,
    pub col: u32,
    pub size: f32,
    pub age: f32,
    pub life: f32,
    pub fall: f32,
    /// A painted piece instead of a dot. It tumbles and lies down at `floor`.
    pub cell: Option<u8>,
    pub angle: f32,
    pub spin: f32,
    pub floor: f32,
}
pub struct Ring {
    pub at: Vec2,
    pub col: u32,
    pub size: f32,
    pub age: f32,
}

/// The light of an effect that gives any. It is dim: a blow darkens the floor and colours what is left.
pub fn burns(cell: u8) -> Option<u32> {
    match cell { WHIRL => Some(0x7a5c30), SLASH | BITE => Some(0x8a2a1c), SHOCK | GROUND | PIERCE => Some(0x7c4a18), BLOOM => Some(0x584290), fx::VENOM => Some(0x3e5418), _ => None }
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
    let (cell, tint) = if x.cell == fx::VENOM { (DUST, 0x9fd648) } else { (x.cell, WHITE) };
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
    for x in &s.floats { float(p, x) }
}
/// Behind everybody who stands: the marks of blows on the ground.
pub fn under(p: &mut Canvas, s: &Show) {
    p.lie = Lie::Page;
    p.rect(800., 450., 5000., 3000., INK, s.veil);
    for x in s.puffs.iter().filter(|x| x.under) { puff(p, x) }
    p.lie = Lie::Ground;
}
fn float(p: &mut Canvas, x: &Float) {
    if x.age < 0. { return }
    let pop = 1. + 0.9 * (1. - (x.age / 0.13).min(1.)).powi(2);
    let k = 1. - (1. - (x.age / 0.5).min(1.)).powi(3);
    let at = x.at + x.go * k;
    p.lie = Lie::Foot(x.at + vec2(0., 80.));
    let a = 1. - span(x.age, x.life - 0.3, 0.3);
    let px = (x.px * pop / 6.).round() * 6.;
    if let Some(i) = &x.icon {
        let c = at - vec2(x.text.len() as f32 * x.px * 0.26 + 14., 0.);
        p.pic(i, c.x, c.y, 40., 40., WHITE, a);
    }
    outlined(p, at, px, x.col, a, 1, &x.text);
}
/// Letters that can be read on any ground.
pub fn outlined(p: &mut Canvas, at: Vec2, px: f32, c: u32, a: f32, font: usize, v: &str) {
    let w = 2. + px * 0.03;
    for d in [vec2(-w, 0.), vec2(w, 0.), vec2(0., -w), vec2(0., w * 1.3)] { p.text(at.x + d.x, at.y + d.y, px, INK, 0.85 * a, font, 0, v) }
    p.text(at.x, at.y, px, c, a, font, 0, v);
}
