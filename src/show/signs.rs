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
    /// A mirror.
    pub const GLASS: u8 = 23;
    /// A cloud of dust, but violet: it makes you sleep.
    pub const HAZE: u8 = 24;
    /// A shield before somebody.
    pub const WARD: u8 = 25;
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
    /// What it counts, 0 for a word.
    pub sum: i32,
    pub at: Vec2,
    /// Where it leaves to: away from whoever struck.
    pub go: Vec2,
    /// A word goes along with its body, on this line over the head.
    pub line: usize,
    pub text: String,
    /// Where a number comes from, if it is more than the blow itself.
    pub why: String,
    pub icon: Option<String>,
    /// The body took only half of it.
    pub half: bool,
    pub col: u32,
    pub px: f32,
    pub age: f32,
    pub life: f32,
}
/// Something somebody wears or is, and that has just made a difference.
pub struct Pop {
    pub id: u32,
    pub perk: Perk,
    pub age: f32,
    /// Beside the others of its chain.
    pub x: f32,
}
impl Pop {
    pub const LIFE: f32 = 1.1;
    pub fn name(&self) -> String {
        match self.perk { Perk::Part(p) => p.name().into(), Perk::Quirk(q) => q.name().into(), Perk::Nature(n) => n.name().into(), Perk::Skill(s) => s.name().into(), Perk::Wild(w) => w.name().into(), Perk::Gift(g) => g.name().into() }
    }
}
/// The word of a great moment, and a line under it.
pub struct Word {
    pub id: u32,
    pub at: Vec2,
    pub text: String,
    pub line: &'static str,
    /// Struck out, it falls to the ground.
    pub falls: bool,
    pub col: u32,
    pub px: f32,
    pub age: f32,
    pub life: f32,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Shot {
    Arrow,
    /// The same, into the foot.
    Low,
    /// The same, out of the sky.
    Rain,
    Fire,
    /// An arrow with a rope, a hook on a chain, a tongue: they hold on to whom they hit.
    Rope,
    Hook,
    Tongue,
    Spit,
    Moon,
    Dust,
    Shard,
    Curse,
    /// A spark that runs from what has fired to what it does.
    Light,
}
impl Shot {
    /// Seconds for a way.
    pub fn pace(self, far: f32) -> f32 {
        match self {
            Shot::Tongue => 0.13,
            Shot::Rain => 0.2,
            Shot::Arrow | Shot::Low | Shot::Rope => 0.03 + far / 3400.,
            Shot::Fire | Shot::Hook | Shot::Shard | Shot::Moon => 0.03 + far / 2600.,
            _ => 0.05 + far / 1900.,
        }
    }
    /// The light it carries: how far, how bright.
    pub fn light(self) -> (f32, f32, u32) {
        match self {
            Shot::Moon | Shot::Curse => (300., 1.5, 0xb58cff),
            Shot::Dust => (300., 1.3, 0xe3b6ff),
            Shot::Fire => (380., 1.7, 0xff9a3a),
            Shot::Light => (300., 1.3, 0xffb04a),
            Shot::Shard => (300., 1.2, 0x9fd8ff),
            Shot::Tongue | Shot::Hook | Shot::Spit => (1., 0., 0),
            _ => (170., 0.5, 0xffe9b8),
        }
    }
}
pub struct Bolt {
    pub kind: Shot,
    pub from: Vec2,
    pub to: Vec2,
    pub age: f32,
    /// Seconds in the air, and until it is gone.
    pub fly: f32,
    pub life: f32,
    /// Who holds on to whom with it.
    pub whom: Option<(u32, u32)>,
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
    match cell { WHIRL => Some(0x7a5c30), SLASH | BITE => Some(0x8a2a1c), SHOCK | GROUND | PIERCE => Some(0x7c4a18), BLOOM => Some(0x584290), fx::VENOM => Some(0x3e5418), fx::HAZE => Some(0x584290), _ => None }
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
    if x.cell == fx::GLASS { return shot(p, 5, x.at, w * 1.2, x.angle, 1. - span(k, 0.6, 0.4)) }
    if x.cell == fx::WARD { return p.glyph(Icon::Shield, x.at.x, x.at.y, w, w * 1.15, 0x8ff0e4, 0.75 * (1. - span(k, 0.35, 0.65))) }
    if let Some(c) = burns(x.cell) { p.shine("gen/glow", x.at, w * 2.4, w * 2., 0., c, 1. - k) }
    let (cell, tint) = match x.cell { fx::VENOM => (DUST, 0x9fd648), fx::HAZE => (DUST, 0xc79cff), c => (c, WHITE) };
    p.piece(cell, x.at.x, x.at.y, w, w * x.flat, x.angle, tint, 1. - span(k, 0.45, 0.55));
}

/// One of ui/shots: arrow, burning arrow, hammer, hook, spit, mirror.
fn shot(p: &mut Canvas, i: usize, at: Vec2, w: f32, angle: f32, a: f32) {
    let corner = vec2((i % 3) as f32, (i / 3) as f32) * 256.;
    p.stamp("ui/shots", Some(Rect::from_corners(corner + 1., corner + 255.)), at.x, at.y, w, w, angle, WHITE, a);
}
/// Whatever flies does so about this high over the ground.
const AIR: Vec2 = vec2(0., 55.);
/// Shots, sparks, rings and numbers.
pub fn air_layer(p: &mut Canvas, s: &Show) {
    curtain(p, s);
    for a in s.units.iter().filter(|a| a.stands()) { ailing(p, a) }
    stakes(p, s);
    for x in s.puffs.iter().filter(|x| !x.under) { puff(p, x) }
    for b in s.bolts.iter().filter(|b| b.age >= 0.) { bolt(p, s, b) }
    for b in s.bits.iter().filter(|b| b.age >= 0.) {
        let k = b.age / b.life;
        p.lie = Lie::Foot(b.at + AIR);
        match b.cell {
            Some(c) => p.piece(c, b.at.x, b.at.y, b.size * 1.5, b.size * 1.5, b.angle, WHITE, 1. - span(k, 0.7, 0.3)),
            // A spark is as long as it is fast.
            None => {
                let (w, fast) = (b.size * (1. - k * 0.6), b.v.length());
                p.shine("gen/glow", b.at - b.v * 0.016, w * 2.6 + fast * 0.085, w * 2., b.v.to_angle(), b.col, 1. - k * k);
            }
        }
    }
    if let Some((id, held, t)) = s.coin && let Some(a) = s.actor(id) { lamp(p, a.at - vec2(0., 218.), held, t) }
    for x in &s.floats { float(p, s, x) }
    for x in s.pops.iter().filter(|x| x.age >= 0.) { if let Some(a) = s.actor(x.id) { pop(p, x, a) } }
    // Words are read on the page, however close the camera is.
    let (lens, off) = (std::mem::replace(&mut p.lens, (Vec2::ZERO, 1.)), std::mem::take(&mut p.off));
    p.lie = Lie::Page;
    for x in s.words.iter().filter(|x| x.age >= 0. && s.stamp.as_ref().is_none_or(|t| t.age > SEEN)) { word(p, s, x, lens) }
    if let Some(x) = &s.stamp { stamp(p, x) }
    (p.lens, p.off) = (lens, off);
}
/// What has happened, for whoever did it without knowing.
fn cause(r: Ruse, who: &Kind) -> String {
    match r {
        Ruse::Landslide => "A beast went down a pit.",
        Ruse::Goad => "The Boar ran into one of its own.",
        Ruse::Avalanche => "The quake hit one of its own.",
        Ruse::Backfire => "The blaze hit one of its own.",
        Ruse::Lullaby => "The dust put a beast to sleep.",
        Ruse::Domino => "One push, and they all had some of it.",
        Ruse::Pyre => "A beast landed in the fire.",
        Ruse::Undertow => "Hit while it was in the water.",
        Ruse::Sleepwalk => "It was asleep when it went in.",
        Ruse::SittingDuck => "Pinned, and hit again.",
        Ruse::Feint => return format!("It ran through thorns to get at {}.", crate::card::called(who, Role::Plain)),
        Ruse::Ambush => "Shot before it could do its trick.",
    }.into()
}
/// The name of a trick, its picture and the face of whoever did it, above the board, where nobody stands.
fn stamp(p: &mut Canvas, x: &Stamp) {
    let (px, side, name) = (104., 128., x.ruse.name());
    let icon = crate::icon::ruse(x.ruse);
    // Read from the disk while everything holds its breath.
    p.art.get(&icon);
    let t = x.age - HUSH;
    if t < 0. { return }
    // It goes as it came, at once and in one piece.
    let gone = span(x.age, SEEN, 0.25);
    let at = vec2(800., 158. - 420. * gone * gone);
    band(p, 178., 196., 0.95 * (1. - gone));
    // It comes down on the page like a stamp.
    p.lens = (at, 1. + 0.7 * (1. - (t / 0.1).min(1.)).powi(2) + 0.03 * (t / 0.7).min(1.));
    let k = (t / 0.45).min(1.);
    let out = p.art.letters.line(2, px, name).wide * 0.5 + 34. + side * 0.5;
    p.shine("gen/wave", at, 2. * out + 260. + 800. * k, 240. + 200. * k, 0., GOLD, 0.8 * (1. - k));
    p.whisper(at.x, at.y, px, GOLD, 1., name);
    p.whisper(at.x, at.y + 88., 27., BONE, 1., cause(x.ruse, &x.who));
    for (x, c) in [(at.x - out, GOLD), (at.x + out, TEAL)] { p.rect(x, at.y, side + 10., side + 10., 0x05090d, 1.); p.rect(x, at.y, side + 5., side + 5., c, 1.) }
    p.pic(&icon, at.x - out, at.y, side, side, WHITE, 1.);
    bust(p, &x.who, at.x + out, at.y, side, -1.);
    p.lens = (Vec2::ZERO, 1.);
}
/// What water, a pit or a fall does to a body that has been painted from piece `from` on.
pub fn settle(p: &mut Canvas, a: &Actor, f: &Puppet, from: usize) {
    if a.tilt > 0. {
        // Flat it is as long as it was high, so its feet make room.
        let (foot, way) = (vec2(f.x, f.y), a.face.signum());
        p.topple(from, foot, foot + vec2(0.36 * f.h * a.tilt * way, 0.), -1.45 * a.tilt * way);
    }
    if a.sunk < 0.02 { return }
    let pit = a.deep > 1.;
    let edge = a.at.y + if pit { 40. } else { 18. };
    p.trim(from, Rect::new(a.at.x - 600., a.at.y - 900., a.at.x + 600., edge));
    if pit { return }
    // Rings run out from where it stands in the water.
    for i in 0..2 {
        let k = (p.now * 0.7 + a.id as f32 * 0.3 + 0.5 * i as f32).fract();
        p.shine("gen/wave", vec2(a.at.x, edge - 4.), 90. + 70. * k, 30. + 24. * k, 0., 0xbfeaff, 0.5 * (1. - k) * (a.sunk / 0.4).min(1.));
    }
}
/// Stakes in the ground: three, crossed. They shoot up, too high at first.
fn stakes(p: &mut Canvas, s: &Show) {
    for &(h, t) in s.stakes.iter().filter(|x| x.1 < 1.) {
        let (c, w) = (spot(h), 104.);
        let k = 1. - (1. - (t / 0.2).min(1.)).powi(3);
        let up = k + 0.18 * (span(t, 0.12, 0.2) * std::f32::consts::PI).sin();
        let size = p.art.size("ui/stake");
        let high = w * size.y / size.x;
        p.lie = Lie::Foot(c);
        let from = p.sheet.pieces.len();
        p.pic("ui/stake", c.x, c.y + 24. + high * (0.5 - up), w, high, WHITE, 1. - span(t, 0.75, 0.25));
        p.trim(from, Rect::new(c.x - 200., c.y - 400., c.x + 200., c.y + 24.));
    }
}
/// Dark all round, and one in the light.
fn curtain(p: &mut Canvas, s: &Show) {
    if s.night < 0.01 { return }
    let (at, k) = far(s.light());
    p.lie = Lie::Page;
    p.stamp("gen/hole", None, at.x, at.y - 60. * k, 4200., 3400., 0., 0x02060a, 0.9 * s.night);
}
/// What is wrong with somebody, on the body itself.
fn ailing(p: &mut Canvas, a: &Actor) {
    let ([burning, sick, pinned], at) = (a.ails(), a.at + a.lunge - vec2(0., a.lift));
    let t = p.now + a.id as f32;
    p.lie = Lie::Foot(a.at);
    if burning {
        p.glow(at.x, at.y - 30., 200., 0xff8a3c, 0.35);
        p.embers(at, 4, t);
    }
    if sick {
        for i in 0..3 {
            let k = (t * 0.7 + i as f32 * 0.33).fract();
            let q = at + vec2((i as f32 - 1.) * 26. + (t * 3. + i as f32).sin() * 5., -30. - 70. * k);
            p.glyph(Icon::Dot, q.x, q.y, 13. * (1. - 0.5 * k), 13. * (1. - 0.5 * k), 0xa4e03c, (k * 6.).min(1.) * (1. - k));
        }
    }
    if pinned { shot(p, 0, at + vec2(6., 0.), 84., 1.95, 1.) }
    if a.asleep {
        for i in 0..3 {
            let k = (t * 0.45 + i as f32 * 0.33).fract();
            let q = at + vec2(a.face * 26. + 26. * k + (t * 2. + i as f32).sin() * 5., -a.tall() + 6. - 56. * k);
            p.whisper(q.x, q.y, 18. + 14. * k, 0xe0d0ff, (k * 5.).min(1.) * (1. - k), "z");
        }
    }
}
fn bolt(p: &mut Canvas, s: &Show, b: &Bolt) {
    let k = (b.age / b.fly).min(1.);
    let mut dir = (b.to - b.from).normalize_or_zero();
    let flat = matches!(b.kind, Shot::Rain | Shot::Tongue | Shot::Hook | Shot::Rope | Shot::Light);
    let mut at = b.from.lerp(b.to, k) - vec2(0., (k * std::f32::consts::PI).sin() * if flat { 0. } else if b.kind.pace(0.) < 0.04 { 14. } else { 34. });
    let mut hand = b.from;
    // What holds on goes where the body goes, and then back.
    if b.age > b.fly && let Some((by, on)) = b.whom.and_then(|w| Some((s.actor(w.0)?, s.actor(w.1)?))) {
        hand = by.at + by.lunge + vec2(by.face.signum() * 34., if by.man() { -76. } else { -48. });
        at = (on.at + on.lunge - vec2(0., 52. + on.lift)).lerp(hand, span(b.age, b.life - 0.1, 0.1));
        dir = (at - hand).normalize_or(dir);
    }
    p.lie = Lie::Foot(at + AIR);
    let trail = |p: &mut Canvas, c: u32, n: i32, big: f32| for i in 0..n {
        let q = at - dir * i as f32 * 15. * big;
        p.glow(q.x, q.y, (74. - i as f32 * 52. / n as f32) * big, c, 0.75 - 0.6 * i as f32 / n as f32);
    };
    let turn = dir.to_angle();
    match b.kind {
        Shot::Arrow | Shot::Low | Shot::Rain | Shot::Rope => {
            if b.kind == Shot::Rope { cord(p, hand, at - dir * 50., (5., 0x5a4326), (2.5, 0xd8b87a)) } else { p.line(at - dir * 150., at - dir * 50., 4., 0xfff0c8, 0.3) }
            shot(p, 0, at - dir * 44., 108., turn, 1.);
        }
        Shot::Fire => {
            trail(p, 0xff8a3c, 6, 1.5);
            shot(p, 1, at - dir * 50., 128., turn, 1.);
        }
        Shot::Hook => {
            cord(p, hand, at - dir * 60., (9., 0x2a1c14), (4.5, 0x9a6a48));
            shot(p, 3, at - dir * 30., 92., turn, 1.);
        }
        Shot::Spit => shot(p, 4, at - dir * 26., 92., turn, 1.),
        Shot::Moon | Shot::Dust | Shot::Light => {
            let c = match b.kind { Shot::Moon => 0xb58cff, Shot::Dust => 0xe3b6ff, _ => 0xffc46a };
            let big = match b.kind { Shot::Moon => 1.5, Shot::Light => 0.7, _ => 1. };
            trail(p, c, 5, big);
            if b.kind == Shot::Dust {
                for i in 0..4 { p.piece(fx::WING, at.x - dir.x * 22. * i as f32, at.y + (b.age * 30. + i as f32 * 2.).sin() * 10., 26., 26., b.age * 9. + i as f32, WHITE, 0.9 - 0.2 * i as f32) }
            }
            p.glow(at.x, at.y, 44. * big, 0xfff6ff, 1.);
            p.glyph(Icon::Dot, at.x, at.y, 17. * big, 17. * big, 0xfff6ff, 1.);
        }
        Shot::Shard => {
            trail(p, 0x9fd8ff, 4, 1.1);
            for i in 0..3 { p.piece(fx::ICE, at.x - dir.x * 24. * i as f32, at.y - dir.y * 24. * i as f32 + [0., -9., 8.][i], [58., 40., 34.][i], [58., 40., 34.][i], turn + 0.8 + i as f32, WHITE, 1.) }
        }
        Shot::Curse => {
            // It winds its way.
            for i in 0..6 {
                let q = at - dir * i as f32 * 17. + dir.perp() * (b.age * 34. - i as f32 * 0.9).sin() * 13.;
                p.glyph(Icon::Dot, q.x, q.y, 30. - 4. * i as f32, 30. - 4. * i as f32, 0x1c0a30, 0.95 - 0.12 * i as f32);
                p.glow(q.x, q.y, 62. - 7. * i as f32, 0x8a4cff, 0.6);
            }
        }
        Shot::Tongue => {
            cord(p, hand, at, (13., 0x4a1722), (0., 0));
            cord(p, hand, at, (9., 0xef7f8e), (0., 0));
            p.glyph(Icon::Dot, at.x, at.y, 24., 24., 0xf492a0, 1.);
        }
    }
}
/// A rope, a chain or a tongue, from one body to another: each end as deep in the picture as its body. Links of another colour if they have a width.
fn cord(p: &mut Canvas, a: Vec2, b: Vec2, (w, dark): (f32, u32), (thin, pale): (f32, u32)) {
    let end = |q: Vec2| { let (foot, k) = far(q + AIR); foot - AIR * k };
    let (a, b, lie) = (end(a), end(b), std::mem::replace(&mut p.lie, Lie::Page));
    p.line(a, b, w, dark, 1.);
    let n = if thin > 0. { (a.distance(b) / 15.) as i32 } else { 0 };
    for i in 0..n { p.line(a.lerp(b, (i as f32 + 0.2) / n as f32), a.lerp(b, (i as f32 + 0.75) / n as f32), thin, pale, 1.) }
    p.lie = lie;
}
/// The lamp over somebody on the Edge: it flickers, and then it burns or it doesn't.
fn lamp(p: &mut Canvas, at: Vec2, held: bool, t: f32) {
    let k = span(t, 0.6, 0.12);
    let low = 0.45 + 0.4 * (t * 31.).sin() * (t * 17.).cos();
    let lit = if held { low.lerp(1., k) } else { low * (1. - k) };
    let a = span(t, 0., 0.12) * (1. - span(t, 1.05, 0.25));
    p.lie = Lie::Foot(at + vec2(0., 218.));
    p.glow(at.x, at.y - 8., 190. + 160. * k * held as i32 as f32, 0xffb04a, 0.8 * lit * a);
    // Only the lantern, not its stand.
    let cut = Rect::new(0., 0., 223., 250.);
    p.stamp("props/lantern", Some(cut), at.x, at.y, 62., 69.5, 0., WHITE, a);
    p.stamp("props/lantern-lit", Some(cut), at.x, at.y, 62., 69.5, 0., WHITE, a * lit.clamp(0., 1.));
}
/// A part jumps out of the body, large, with its name. When the next one comes it makes room.
fn pop(p: &mut Canvas, x: &Pop, a: &Actor) {
    let k = 1. - (1. - (x.age / 0.16).min(1.)).powi(3);
    let over = 1. + 0.35 * (x.age / 0.2 * std::f32::consts::PI).sin().max(0.) * (x.age < 0.2) as i32 as f32;
    let fade = 1. - span(x.age, Pop::LIFE - 0.25, 0.25);
    let last = x.x.abs() < 1. || x.age < 0.2;
    let size = 92. * (0.3 + 0.7 * k) * over * if last { 1. } else { 0.8 };
    let at = a.at + vec2(x.x, -a.tall() * (0.45 + 0.55 * k) - 66. * k);
    p.lie = Lie::Foot(a.at);
    p.glow(at.x, at.y, size * 2.2, if a.man() { TEAL } else { CORAL }, 0.55 * fade);
    p.glow(at.x, at.y, size * 1.9, INK, 0.7 * fade);
    let icon = match x.perk {
        Perk::Part(w) => { p.stamp(&format!("parts/{}", file(w.0)), Some(Rect::new(w.1 as usize as f32 * 256. + 1., 1., w.1 as usize as f32 * 256. + 255., 255.)), at.x, at.y, size, size, 0., WHITE, fade); None }
        Perk::Quirk(q) => Some(crate::icon::quirk(q)),
        Perk::Nature(n) => Some(crate::icon::nature(n)),
        Perk::Skill(s) => Some(crate::icon::skill(s)),
        Perk::Wild(w) => Some(crate::icon::wild(w)),
        Perk::Gift(g) => Some(crate::icon::gift(g)),
    };
    if let Some(i) = icon {
        let s = size * 0.74;
        p.rect(at.x, at.y, s + 7., s + 7., 0x05090d, fade);
        p.rect(at.x, at.y, s + 4., s + 4., 0xb48d4c, fade);
        p.pic(&i, at.x, at.y, s, s, WHITE, fade);
    }
    if last { outlined(p, at + vec2(0., size * 0.5 + 12.), 25., if a.man() { 0xc8fff4 } else { 0xffd2c4 }, k * fade, 1, &x.name()) }
}
/// Behind everybody who stands: the marks of blows on the ground, and what your dead have left.
pub fn under(p: &mut Canvas, s: &Show) {
    p.lie = Lie::Page;
    p.rect(800., 450., 5000., 3000., INK, s.veil.max(0.35 * s.night));
    for &g in &s.graves {
        p.lie = Lie::Foot(g);
        p.pic("gen/glow", g.x, g.y + 22., 70., 24., 0x030608, 0.7);
        p.pic("props/lantern", g.x, g.y - 20., 46., 90., WHITE, 1.);
    }
    for x in s.puffs.iter().filter(|x| x.under) { puff(p, x) }
    p.lie = Lie::Ground;
}
fn float(p: &mut Canvas, s: &Show, x: &Float) {
    if x.age < 0. { return }
    let pop = 1. + 0.9 * (1. - (x.age / 0.13).min(1.)).powi(2);
    let k = 1. - (1. - (x.age / 0.5).min(1.)).powi(3);
    let body = s.actor(x.id).filter(|_| x.sum == 0);
    // Over the head is what a beast is up to, and over that whatever has just jumped out of it.
    let mut at = body.map_or(x.at + x.go * k, |a| a.at - vec2(0., a.tall() + a.lift + 46. + 42. * x.line as f32));
    p.lie = Lie::Foot(body.map_or(x.at + vec2(0., 80.), |a| a.at));
    let a = 1. - span(x.age, x.life - 0.3, 0.3);
    let px = (x.px * pop / 6.).round() * 6.;
    let wide = x.text.chars().count() as f32 * px * 0.27;
    if let Some(i) = &x.icon {
        let s = if x.text.is_empty() { 58. } else { 36. };
        // Picture and word stand together in the middle.
        let left = if x.text.is_empty() { 0. } else { wide + 8. };
        at.x += if x.text.is_empty() { 0. } else { 14. };
        p.rect(at.x - left - if left > 0. { s * 0.5 } else { 0. }, at.y, s + 5., s + 5., 0x05090d, 0.9 * a);
        p.pic(i, at.x - left - if left > 0. { s * 0.5 } else { 0. }, at.y, s, s, WHITE, a);
    }
    // It bounced off.
    if x.half { p.glyph(Icon::Shield, at.x - wide - 16., at.y, x.px * 0.8, x.px * 0.9, 0x8ff0e4, a) }
    outlined(p, at, px, x.col, a, 1, &x.text);
    outlined(p, at + vec2(0., x.px * 0.5 + 12.), 23., x.col, a, 1, &x.why);
}
/// Over the body it is about, but never off the page or under the row of turns.
fn word(p: &mut Canvas, s: &Show, x: &Word, (eye, zoom): (Vec2, f32)) {
    let a = s.actor(x.id);
    // It stands where the camera is going to, and does not swim with it.
    let (eye, zoom) = if s.held() { s.push.to } else { (eye, zoom) };
    let (foot, k) = far(x.at);
    let at = eye + (foot - vec2(0., (a.map_or(150., Actor::tall) + 62.) * k) - eye) * zoom;
    let wide = x.text.len() as f32 * x.px * 0.27;
    let grow = 1. + 0.5 * (1. - (x.age / 0.14).min(1.)).powi(2);
    let mut fade = span(x.age, 0., 0.08) * (1. - span(x.age, x.life - 0.35, 0.35));
    // Nobody's head is behind it.
    let low = x.px * 0.5 + if x.line.is_empty() { 0. } else { 34. };
    let half = wide.max(x.line.len() as f32 * 5.6) + 30.;
    let heads = s.units.iter().filter(|a| s.held() && a.stands()).filter_map(|a| {
        let (foot, k) = far(a.at);
        let foot = eye + (foot - eye) * zoom;
        let head = foot.y - a.tall() * k * zoom;
        ((foot.x - at.x).abs() < half && foot.y > at.y && head < at.y + low).then_some(head - low)
    });
    let y = heads.fold(at.y, f32::min).max(at.y - 130.);
    let mut at = vec2(at.x.clamp(wide + 40., 1560. - wide), y.clamp(170., 700.));
    if x.falls {
        at.y += 260. * (x.age - 0.25).max(0.).powi(2);
        fade *= 1. - span(x.age, 0.45, 0.4);
    }
    let px = (x.px * grow / 4.).round() * 4.;
    for _ in 0..2 { p.pic("gen/glow", at.x, at.y + 6., wide * 2.6 + 260., x.px * 3.4, INK, 0.85 * fade) }
    p.whisper(at.x, at.y, px, x.col, fade, &x.text);
    if x.falls { p.line(at + vec2(-wide - 10., 6.), at + vec2((wide * 2. + 20.) * span(x.age, 0.04, 0.12) - wide - 10., -2.), 6., x.col, fade) }
    if !x.line.is_empty() { p.murmur(at.x, at.y + x.px * 0.5 + 18., 25., BONE, fade, x.line) }
}
/// Letters that can be read on any ground.
pub fn outlined(p: &mut Canvas, at: Vec2, px: f32, c: u32, a: f32, font: usize, v: &str) {
    if v.is_empty() { return }
    let w = 2. + px * 0.03;
    for d in [vec2(-w, 0.), vec2(w, 0.), vec2(0., -w), vec2(0., w * 1.3)] { p.text(at.x + d.x, at.y + d.y, px, INK, 0.85 * a, font, 0, v) }
    p.text(at.x, at.y, px, c, a, font, 0, v);
}
