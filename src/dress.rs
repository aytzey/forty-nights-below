//! What a body wears: its sheet, the parts that hang on it, and how it moves from one painted pose to the next.
use crate::{kit::*, paint::*};
use nights_rules::*;

/// Columns of a pose sheet.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pose {
    Rest,
    Wind,
    Hit,
    Leap,
    Hurt,
    Down,
    /// Three moments of a walk; hunters have two and use the second again.
    Step,
    Pass,
    Stride,
    /// The moments between those: legs gathered, pushing off, head up and calling. A hero's are deep in the
    /// right step, high on the toes, deep in the left step.
    Tuck,
    Push,
    Call,
}
impl Pose {
    pub fn frame(self, hero: bool) -> u32 {
        if hero { self as u32 } else { [0, 1, 2, 2, 6, 3, 4, 5, 4, 7, 8, 9][self as usize] }
    }
    /// Blows and falls gather speed. Everything else shoots a little over the mark and settles.
    pub fn ease(self, k: f32) -> f32 {
        match self {
            Pose::Hit | Pose::Down => k * k,
            _ => 1. + 2.2 * (k - 1.).powi(3) + 1.2 * (k - 1.).powi(2),
        }
    }
    /// Seconds a body takes to get there.
    pub fn quick(self) -> f32 {
        match self {
            Pose::Hit => 0.05,
            Pose::Hurt => 0.06,
            Pose::Leap => 0.08,
            Pose::Wind => 0.1,
            Pose::Down => 0.24,
            Pose::Rest => 0.17,
            _ => 0.13,
        }
    }
}
/// The legs after so many hexes, two hexes to a full round: from one pose to the next, and how far.
pub fn gait(body: Option<Body>, hexes: f32) -> (Pose, Pose, f32) {
    use Pose::*;
    let round: &[Pose] = match body {
        None => &[Push, Step, Tuck, Pass, Push, Stride, Call, Pass],
        // Wings up, level, down and level again.
        Some(Body::Moth) => &[Push, Tuck, Pass, Tuck],
        Some(Body::Toad) => &[Tuck, Push, Step, Pass],
        // One leg after the other, close to the ground.
        Some(Body::Shell | Body::Newt) => &[Push, Tuck, Pass, Step],
        _ => &[Push, Step, Pass, Tuck],
    };
    let n = round.len();
    let k = hexes * n as f32 * 0.5;
    let i = k as usize;
    (if i == 0 { Rest } else { round[(i - 1) % n] }, round[i % n], k.fract())
}

/// Poses by the clock, for a scene: each starts at its second, in order, and takes so long to get into.
pub fn scene(f: &mut Puppet, hero: bool, t: f32, script: &[(f32, f32, Pose)]) {
    let i = script.iter().rposition(|s| s.0 <= t).unwrap_or(0);
    let (from, long, pose) = script[i];
    let k = ((t - from) / long).clamp(0., 1.);
    (f.now, f.was, f.mix) = (pose.frame(hero), script[i.saturating_sub(1)].2.frame(hero), pose.ease(k));
}
/// Knees that give after a landing, so many seconds ago.
pub fn thump(t: f32, much: f32) -> f32 {
    if t < 0. { 1. } else { 1. - much * (t * 17.).sin() * (-t * 7.).exp() }
}
/// Walks a figure of a page: legs after so many hexes.
pub fn walk(f: &mut Puppet, body: Option<Body>, hexes: f32) {
    let (was, now, mix) = gait(body, hexes);
    (f.was, f.now, f.mix) = (was.frame(body.is_none()), now.frame(body.is_none()), mix);
}
/// Growing up, `bloom` seconds before or after the new body breaks out. It gathers itself (a moth into its wings), lifts off the ground, swells with
/// three heartbeats and turns to light, opens as somebody else, lands and calls. `old` and `new` are sheet and height.
pub fn evolve(f: &mut Puppet, old: (String, f32), new: (String, f32), bloom: f32) {
    let k = |from: f32, len: f32| ((bloom - from) / len).clamp(0., 1.);
    let soft = |k: f32| k * k * (3. - 2. * k);
    if bloom < 0. {
        let beat = |at: f32| (-((bloom - at) / 0.055).powi(2)).exp();
        let swell = 0.07 * beat(-0.56) + 0.1 * beat(-0.34) + 0.13 * beat(-0.13) + 0.04 * soft(k(-0.7, 0.7));
        (f.sheet, f.h) = (old.0, old.1 + (new.1 - old.1).max(0.) * soft(k(-0.5, 0.5)) + old.1 * swell);
        f.x += (bloom * 260.).sin() * 2.6 * k(-0.7, 0.6);
    } else {
        (f.sheet, f.h) = (new.0, new.1 * (1. + 0.16 * (-bloom * 7.).exp()));
        f.squash *= thump(bloom - 0.27, 0.15);
    }
    let air = soft(k(-0.6, 0.45)) * (1. - k(0.08, 0.19).powi(2));
    f.y -= 34. * air;
    f.drag = vec2(0., -46. * soft(k(-0.6, 0.3)) * (1. - k(0., 0.12))) + vec2(0., 60. * k(0.08, 0.1) * (1. - k(0.27, 0.2)));
    scene(f, false, bloom, &[(-9., 0.1, Pose::Rest), (-0.9, 0.3, Pose::Wind), (-0.03, 0.15, Pose::Call), (0.78, 0.22, Pose::Rest)]);
    f.flash = (BONE, soft(k(-0.62, 0.42)) * (1. - k(0.05, 0.42)));
    f.glow = (BONE, (0.5 + 0.5 * k(-0.6, 0.5)) * (1. - k(0.5, 0.4)));
    f.grey = 0.;
}

/// The sheet somebody wears, and how tall its cell is drawn on the board.
pub fn wear(k: &Kind, art: &Art) -> (String, f32) {
    match k {
        Kind::Person(p) => (person_sheet(p.class, p.look, art), 208.),
        Kind::Beast(b) => {
            let body = file(b.body);
            let size = [172., 202., 232.][b.stage()] * if b.wild == Some(Wild::Giant) { 1.15 } else { 1. };
            let own = b.gift.map(|g| format!("units/{body}-{}", gift_icon(g)));
            let sheet = own.filter(|s| art.sheet(s)).unwrap_or_else(|| format!("units/{body}-{}", b.stage() + 1));
            // Two sheets were cut at another scale than the rest.
            let k = match sheet.as_str() { "units/fox-1" => 0.9, "units/shell-swift" => 1.15, _ => 1. };
            (sheet, size * k)
        }
    }
}
pub fn person_sheet(c: Class, look: u8, art: &Art) -> String {
    let name = ["lal", "boran", "saye"][c as usize];
    Some(format!("units/{name}{}", ["", "-b", "-c"][look as usize % 3])).filter(|s| art.sheet(s)).unwrap_or_else(|| format!("units/{name}"))
}
pub fn gift_icon(g: Gift) -> &'static str {
    ["swift", "shell", "wings", "tusks", "venom", "ember"][g as usize]
}
/// How high the head is, as a part of the cell.
pub fn crown(k: &Kind) -> f32 {
    match k { Kind::Person(_) => 0.9, Kind::Beast(b) => [0.66, 0.74, 0.84, 0.76, 0.68, 0.62][b.body as usize] }
}
/// Joints of a skeleton (limb.rs).
const HIP: usize = 0;
const CHEST: usize = 1;
const NECK: usize = 2;
const NOSE: usize = 3;
const TAIL: usize = 5;

/// Where a part sits: between which two joints and how far, then forward and up from there, its size (all in lengths of a trunk),
/// how far it is turned, and whether the body hides its root.
type Pin = (usize, usize, f32, f32, f32, f32, f32, bool);
fn pin(b: Body, g: Gift) -> Pin {
    match (b, g) {
        // A moth hangs in the air: its tail hangs too, and its mane has to show between the wings.
        (Body::Moth, Gift::Swift) => (HIP, CHEST, 0., -0.5, -0.5, 1.7, -0.6, true),
        (Body::Moth, Gift::Ember) => (CHEST, NECK, 0.4, -0.75, 0.62, 2.4, 0.1, true),
        (_, Gift::Swift) => (TAIL, HIP, 0., -0.42, 0.3, 1.6, 0., true),
        (_, Gift::Shell) => (HIP, CHEST, 0.5, 0., 0.36, 1.75, 0., false),
        (_, Gift::Wings) => (HIP, CHEST, 0.7, -0.5, 0.95, 2.1, 0.3, false),
        (_, Gift::Tusks) => (NOSE, NECK, 0.3, 0.12, -0.05, 1., 0., false),
        (_, Gift::Venom) => (CHEST, NECK, 0.2, -0.2, 0.22, 1.2, 0., false),
        (_, Gift::Ember) => (CHEST, NECK, 0.4, -0.62, 0.62, 2.2, 0.1, true),
    }
}
/// Length of a trunk, as a part of the cell.
fn trunk(b: Body) -> f32 {
    [0.283, 0.313, 0.234, 0.342, 0.303, 0.313][b as usize]
}
fn hang(p: &Canvas, f: &Puppet, b: Body, g: Gift) -> Option<(Puppet, bool)> {
    let (from, to, share, along, up, size, turn, behind) = pin(b, g);
    let [hip, chest, from, to] = p.joints(f, [HIP, CHEST, from, to])?;
    let (side, l) = (if f.face < 0. { -1. } else { 1. }, trunk(b) * f.h);
    // Everything is worked out for somebody who looks right, then mirrored.
    let way = if b == Body::Moth { Vec2::X } else { ((chest - hip) * vec2(side, 1.)).normalize_or(Vec2::X) };
    let at = from.lerp(to, share) + (way * along + vec2(way.y, -way.x) * up) * l * vec2(side, 1.);
    // Wings beat, tails swing, flames flicker.
    let live = match g { Gift::Wings => 0.06 * (f.t * 6.5).sin(), Gift::Swift => 0.08 * (f.t * 1.9).sin(), Gift::Ember => 0.05 * (f.t * 5.3).sin(), _ => 0. } * (f.t != 0.) as i32 as f32;
    Some((Puppet { sheet: "ui/parts".into(), now: g as u32, was: g as u32, mix: 1., x: at.x, y: at.y, h: size * l, lean: side * (way.to_angle() + turn + live), squash: 1., sway: 0., breath: 0., feet: Vec2::ZERO, drag: Vec2::ZERO, ..f.clone() }, behind))
}
/// Draws somebody with everything on the body. `f` is the figure `wear` gives for `k`; the same everywhere, on the board and off it.
pub fn dressed(p: &mut Canvas, f: &Puppet, k: &Kind) {
    let Kind::Beast(b) = k else { return p.puppet(f) };
    let part = b.gift.filter(|&g| !f.sheet.ends_with(gift_icon(g))).and_then(|g| hang(p, f, b.body, g));
    if let Some(x) = part.as_ref().filter(|x| x.1) { p.puppet(&x.0) }
    p.puppet(f);
    if let Some(x) = part.as_ref().filter(|x| !x.1) { p.puppet(&x.0) }
}
/// The name of a body among the paintings.
pub fn file(b: Body) -> &'static str {
    ["fox", "shell", "moth", "boar", "toad", "newt"][b as usize]
}
/// The picture of one part, as it lies on the ground.
pub fn part_pic(p: &mut Canvas, w: Part, x: f32, y: f32, s: f32) {
    let left = w.1 as usize as f32 * 256.;
    p.stamp(&format!("parts/{}", file(w.0)), Some(Rect::new(left + 1., 1., left + 255., 255.)), x, y, s, s, 0., WHITE, 1.);
}
/// Head and shoulders in a square of size `s`, for the row of turns and small lists. `face` is 1 for somebody who looks right.
pub fn bust(p: &mut Canvas, k: &Kind, x: f32, y: f32, s: f32, face: f32) {
    let (sheet, h) = wear(k, p.art);
    p.slab(x, y, s, s);
    dressed(p, &Puppet { sheet, x, y: y + s * 0.45, h: h * s / 158., face, ..default() }, k);
}
