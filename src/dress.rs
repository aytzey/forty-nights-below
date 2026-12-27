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
    let (was, now, mix) = clock(t, script);
    (f.now, f.was, f.mix) = (now.frame(hero), was.frame(hero), mix);
}
fn clock(t: f32, script: &[(f32, f32, Pose)]) -> (Pose, Pose, f32) {
    let i = script.iter().rposition(|s| s.0 <= t).unwrap_or(0);
    let (from, long, pose) = script[i];
    (script[i.saturating_sub(1)].2, pose, pose.ease(((t - from) / long).clamp(0., 1.)))
}
/// Knees that give after a landing, so many seconds ago.
pub fn thump(t: f32, much: f32) -> f32 {
    if t < 0. { 1. } else { 1. - much * (t * 17.).sin() * (-t * 7.).exp() }
}
/// Walks a figure of a page: legs after so many hexes.
pub fn walk(f: &mut Puppet, body: Option<Body>, hexes: f32) {
    let (was, now, mix) = gait(body, hexes);
    (f.was, f.now, f.mix) = (was.frame(body.is_none()), now.frame(body.is_none()), mix);
    f.gait = Some(hexes);
}
/// Growing up, `bloom` seconds before or after the new body breaks out: how much it swells (three heartbeats) and how high it is off the ground.
pub fn surge(bloom: f32) -> (f32, f32) {
    let (k, soft) = (|from: f32, len: f32| ((bloom - from) / len).clamp(0., 1.), |k: f32| k * k * (3. - 2. * k));
    let beat = |at: f32| (-((bloom - at) / 0.055).powi(2)).exp();
    let swell = if bloom < 0. { 0.07 * beat(-0.56) + 0.1 * beat(-0.34) + 0.13 * beat(-0.13) + 0.04 * soft(k(-0.7, 0.7)) } else { 0.16 * (-bloom * 7.).exp() };
    (swell, 34. * soft(k(-0.6, 0.45)) * (1. - k(0.08, 0.19).powi(2)))
}
/// What it does meanwhile. It gathers itself (a moth into its wings), opens as somebody else, lands and calls.
pub fn surging(bloom: f32) -> (Pose, Pose, f32) {
    clock(bloom, &[(-9., 0.1, Pose::Rest), (-0.9, 0.3, Pose::Wind), (-0.03, 0.15, Pose::Call), (1.15, 0.22, Pose::Rest)])
}
/// All of it on a painted body, which turns to light on the way. `old` and `new` are sheet and height.
pub fn evolve(f: &mut Puppet, old: (String, f32), new: (String, f32), bloom: f32) {
    let k = |from: f32, len: f32| ((bloom - from) / len).clamp(0., 1.);
    let soft = |k: f32| k * k * (3. - 2. * k);
    let (swell, air) = surge(bloom);
    if bloom < 0. {
        (f.sheet, f.h) = (old.0, old.1 * (1. + swell) + (new.1 - old.1).max(0.) * soft(k(-0.5, 0.5)));
        f.x += (bloom * 260.).sin() * 2.6 * k(-0.7, 0.6);
    } else {
        (f.sheet, f.h) = (new.0, new.1 * (1. + swell));
        f.squash *= thump(bloom - 0.27, 0.15);
    }
    f.y -= air;
    f.drag = vec2(0., -46. * soft(k(-0.6, 0.3)) * (1. - k(0., 0.12))) + vec2(0., 60. * k(0.08, 0.1) * (1. - k(0.27, 0.2)));
    let ((was, now, mix), hero) = (surging(bloom), human(&f.sheet));
    (f.now, f.was, f.mix) = (now.frame(hero), was.frame(hero), mix);
    f.flash = (BONE, soft(k(-0.62, 0.42)) * (1. - k(0.05, 0.22)));
    f.glow = (BONE, (0.5 + 0.5 * k(-0.6, 0.5)) * (1. - k(0.5, 0.4)));
    f.grey = 0.;
}

/// The same for anybody who becomes somebody else: grows up, learns, or gets something wild. Says whom to draw:
/// `let k = evolve_kind(&mut f, &old, &new, bloom, p.art); dressed(p, &f, k);`
pub fn evolve_kind<'a>(f: &mut Puppet, old: &'a Kind, new: &'a Kind, bloom: f32, art: &Art) -> &'a Kind {
    evolve(f, wear(old, art), wear(new, art), bloom);
    if bloom < 0. { old } else { new }
}

/// How much larger a Giant is.
pub const HUGE: f32 = 1.3;
/// The sheet somebody wears, and how tall its cell is drawn on the board.
pub fn wear(k: &Kind, art: &Art) -> (String, f32) {
    match k {
        Kind::Person(p) => (person_sheet(p.class, p.look, art), 208.),
        Kind::Beast(b) => {
            let body = file(b.body);
            let size = [172., 202., 232.][b.stage()] * if b.wild == Some(Wild::Giant) { HUGE } else { 1. };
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
const LEGS: [(usize, usize); 2] = [(8, 9), (10, 11)];
const ARM: (usize, usize) = (12, 13);
use crate::limb::{CHIN, EYE};

/// A cell of a painting that hangs on a body. `hold` is the spot of the cell that lies at `at`, `size` its height on the page and `wide` how much
/// wider than high it is, less than nothing for its mirror image. `turn` is meant for somebody who looks right.
#[expect(clippy::too_many_arguments)]
fn stick(f: &Puppet, sheet: &str, cell: u32, at: Vec2, hold: Vec2, size: f32, wide: f32, turn: f32) -> Puppet {
    let side = if f.face < 0. { -1. } else { 1. };
    let away = Vec2::from_angle(turn).rotate((Vec2::splat(0.5) - hold) * vec2(wide.signum(), 1.) * size * vec2(wide.abs(), 1.));
    Puppet {
        sheet: sheet.into(), now: cell, was: cell, mix: 1., x: at.x + away.x * side, y: at.y + away.y, h: size, face: f.face * wide, lean: turn * side,
        squash: 1., sway: 0., breath: 0., feet: Vec2::ZERO, drag: Vec2::ZERO, fat: 0., show: Shown::All, ..f.clone()
    }
}
/// How a person wears a part: the spot of its painting that is held, its size in pixels of a pose cell, and how far it is turned.
fn fit(w: Part) -> (f32, f32, f32, f32) {
    use Body::*;
    match w.1 {
        // By the spot between the eyes.
        Place::Head => match w.0 { Fox => (0.72, 0.58, 160., 0.), Shell => (0.6, 0.96, 120., 0.), Moth => (0.6, 0.98, 130., 0.), Boar => (0.45, 0.2, 112., 0.), Toad => (0.74, 0.68, 170., 0.), Newt => (0.76, 0.86, 150., 0.) },
        Place::Eyes => (0.5, 0.5, 98., 0.),
        // By the root: at the neck, or on the back.
        Place::Back => match w.0 { Fox => (0.48, 0.12, 165., 0.), Shell => (0.5, 0.5, 172., 0.), Moth => (0.93, 0.66, 250., 0.), Boar => (0.5, 0.75, 210., -1.4), Toad => (0.5, 0.85, 175., -0.8), Newt => (0.5, 0.75, 210., -1.4) },
        // By the hand and by the ankle. The turn is that of the bone in the painting.
        Place::Arm => match w.0 { Fox => (0.8, 0.78, 118., 0.74), Shell => (0.76, 0.72, 128., 0.8), Moth => (0.8, 0.72, 128., 0.7), Boar => (0.72, 0.74, 118., 0.82), Toad => (0.68, 0.8, 122., 0.9), Newt => (0.74, 0.7, 120., 0.72) },
        Place::Leg => match w.0 { Fox => (0.5, 0.86, 125., 1.6), Shell => (0.5, 0.86, 118., 1.6), Moth => (0.5, 0.86, 125., 1.6), Boar => (0.55, 0.86, 118., 1.5), Toad => (0.22, 0.86, 125., 1.6), Newt => (0.45, 0.86, 125., 1.6) },
        Place::Tail => match w.0 { Fox => (0.95, 0.55, 185., 0.), Shell => (0.95, 0.5, 185., 0.), Moth => (0.9, 0.35, 165., 0.), Boar => (0.95, 0.45, 165., 0.), Toad => (0.95, 0.42, 185., 0.), Newt => (0.95, 0.86, 190., 0.) },
    }
}
/// What somebody wears: what the body hides, and what lies on it.
fn worn(p: &Canvas, f: &Puppet, q: &Person, behind: &mut Vec<Puppet>, front: &mut Vec<Puppet>) {
    let Some([hip, chest, neck, eye, chin, cape]) = p.joints(f, [HIP, CHEST, NECK, EYE, CHIN, TAIL + 1]) else { return };
    let side = if f.face < 0. { -1. } else { 1. };
    let k = f.h / 512. * [1., 1.18, 1.][q.class as usize];
    let way = |from: Vec2, to: Vec2| ((to - from) * vec2(side, 1.)).to_angle();
    // How far the head and the trunk lean from standing straight. A chin is a little before the eyes.
    let (nod, lean) = (way(chin, eye) + 1.69, way(hip, chest) + std::f32::consts::FRAC_PI_2);
    let from = |at: Vec2, turn: f32, x: f32, y: f32| at + Vec2::from_angle(turn).rotate(vec2(x, y) * k) * vec2(side, 1.);
    let live = (f.t != 0.) as i32 as f32;
    let trail = f.drag * vec2(side, 1.) * 0.004;
    let mut all: Vec<Part> = q.worn().collect();
    // Legs lie under everything, a mask under a hood, and a hand before the face.
    all.sort_by_key(|w| match w.1 { Place::Leg => 0, Place::Back => 1, Place::Eyes => 2, Place::Head => 3, Place::Arm => 4, Place::Tail => 5 });
    for w in all {
        let ((x, y, size, turn), sheet, cell) = (fit(w), format!("parts/{}", file(w.0)), w.1 as u32);
        let put = |at: Vec2, turn: f32, size: f32, wide: f32| stick(f, &sheet, cell, at, vec2(x, y), size * k, wide, turn);
        match w.1 {
            Place::Head => front.push(put(eye, nod + turn, size, 1.)),
            Place::Eyes => front.push(put(from(eye, nod, 3., 0.), nod, size, 0.86)),
            Place::Arm => if let Some([elbow, hand]) = p.joints(f, [ARM.0, ARM.1]) { front.push(put(hand, way(elbow, hand) - turn, size, 1.)) },
            Place::Leg => for (a, b) in LEGS {
                let Some([knee, foot]) = p.joints(f, [a, b]) else { continue };
                front.push(put(foot, way(knee, foot) - turn, size, 1.));
            },
            Place::Tail => {
                let swing = 0.09 * live * (f.t * 1.9).sin() - trail.y - trail.x * 0.4;
                behind.push(put(hip.lerp(cape, 0.45), lean * 0.5 + turn + swing, size, 1.));
            }
            Place::Back => match w.0 {
                Body::Fox => front.push(put(from(neck, lean, -4., 4.), lean * 0.7, size, 1.)),
                Body::Shell => front.push(put(from(hip.lerp(chest, 0.6), lean, -84., 2.), lean, size, 1.)),
                Body::Moth => {
                    let beat = 0.07 * live * (f.t * 5.2).sin();
                    let far = Puppet { tint: blend(f.tint, 0x000000, 0.35), ..put(from(chest, lean, -4., 14.), lean + 0.55 - beat, size * 0.86, 1.) };
                    behind.extend([far, put(from(chest, lean, -12., 14.), lean + beat, size, 1.)]);
                }
                Body::Toad => behind.push(put(from(chest, lean, -34., 8.), lean + turn, size, 1.)),
                _ => behind.push(put(from(hip.lerp(chest, 0.6), lean, -40., 0.), lean + turn, size, -1.)),
            },
        }
    }
}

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
pub fn trunk(b: Body) -> f32 {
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
    Some((stick(f, "ui/parts", g as u32, at, Vec2::splat(0.5), size * l, 1., way.to_angle() + turn + live), behind))
}
/// The body itself, with what the wild has done to its paint.
pub fn hide(f: &Puppet, b: &Beast) -> Puppet {
    let mut f = f.clone();
    let rim = |f: &mut Puppet, c: u32| if f.glow.1 == 0. { f.glow = (c, 0.5) };
    match b.wild {
        Some(Wild::Golden) => { f.tint = blend(f.tint, 0xffc02e, 0.95); f.grey = f.grey.max(0.75); f.light *= vec3(2.3, 2., 1.9); rim(&mut f, 0xffd978) }
        Some(Wild::Glass) => { f.tint = blend(f.tint, 0xa8ecff, 0.8); f.grey = f.grey.max(0.75); f.light *= 1.5; f.fade *= 0.6; rim(&mut f, WHITE) }
        Some(Wild::Moonmad) => { f.tint = blend(f.tint, 0xa9b8ff, 0.6); f.grey = f.grey.max(0.35); rim(&mut f, 0xcfdcff) }
        Some(Wild::Swollen) => { f.fat = 0.5; f.tint = blend(f.tint, 0xffb9b0, 0.5) }
        Some(Wild::Leeching) => f.tint = blend(f.tint, 0xff9c90, 0.5),
        Some(Wild::Giant) => f.fat = 0.14,
        _ => {}
    }
    f
}
/// What the wild has put on a body, and what you have done to it. Returns the crown.
fn grown(p: &Canvas, f: &Puppet, b: &Beast, behind: &mut Vec<Puppet>, front: &mut Vec<Puppet>) -> Option<Puppet> {
    let [hip, chest, neck, nose, eye, chin] = p.joints(f, [HIP, CHEST, NECK, NOSE, EYE, CHIN])?;
    let (side, l) = (if f.face < 0. { -1. } else { 1. }, trunk(b.body) * f.h);
    let way = |from: Vec2, to: Vec2| ((to - from) * vec2(side, 1.)).to_angle();
    let (back, brow) = (if b.body == Body::Moth { 0. } else { way(hip, chest) }, way(neck, nose) - [0.37, -0.3, 0.24, 0.48, 0.14, -0.03][b.body as usize]);
    let from = |at: Vec2, turn: f32, x: f32, y: f32| at + Vec2::from_angle(turn).rotate(vec2(x, y) * l) * vec2(side, 1.);
    let middle = hip.lerp(chest, 0.5);
    let put = |cell: u32, at: Vec2, size: f32, turn: f32| stick(f, "parts/wild", cell, at, Vec2::splat(0.5), size * l, 1., turn);
    // The crown sits on the highest head, and a second head nods by itself.
    let (mut crowned, nod) = (eye, 0.06 * (f.t * 1.1).sin() + f.look * 0.6);
    match b.wild {
        // Bristles and feelers hide a head behind the first one: these two have a painted one.
        Some(Wild::TwoHeaded) if b.body == Body::Boar => {
            crowned = from(eye, 0., -0.5, -0.5);
            front.push(stick(f, "parts/head-boar", 0, crowned, vec2(0.67, 0.5), eye.distance(nose) * 3., 1., -0.35 - nod));
        }
        Some(Wild::TwoHeaded) if b.body == Body::Moth => {
            crowned = from(eye, 0., -0.85, -0.2);
            front.push(stick(f, "parts/head-moth", 0, crowned, vec2(0.74, 0.56), 1.9 * l, -1., 0.25 + nod));
        }
        Some(Wild::TwoHeaded) => {
            let (up, look) = [(0.34, 0.5), (0.3, 0.5), (0., 0.), (0., 0.), (0.38, 0.42), (0.3, 0.42)][b.body as usize];
            let mut other = Puppet { show: Shown::Head, look: f.look + look + nod, x: f.x - 0.22 * l * side, y: f.y - up * l, ..f.clone() };
            // Flat on the ground the first head hides the other one of these two.
            let flat = |pose: u32| if matches!(b.body, Body::Shell | Body::Newt) && pose == 3 { 0. } else { 1. };
            other.fade *= flat(f.was) + (flat(f.now) - flat(f.was)) * f.mix;
            if let Some([e]) = p.joints(&other, [EYE]) { crowned = eye.lerp(e, other.fade / f.fade.max(0.01)) }
            behind.push(other);
        }
        Some(Wild::Swollen) => front.extend([put(0, from(middle, back, -0.32, -0.3), 0.62, back), put(0, from(middle, back, 0.3, -0.12), 0.45, back + 2.), put(0, from(neck, back, -0.05, -0.2), 0.36, back + 4.)]),
        Some(Wild::TwoHearted) => front.push(put(1, from(hip.lerp(chest, 0.7), back, 0., -0.02), 0.72 * (1. + 0.09 * beat(f.t)), back)),
        Some(Wild::Leeching) => front.push(put(2, chin, 1.1, brow)),
        _ => {}
    }
    if b.named() && let Some(w) = b.sore().or(b.scar) {
        front.push(match w {
            Way::Arrow => put(4, from(middle, back, -0.25, -0.46), 0.85, back - 0.5),
            Way::Fire => put(6, from(middle, back, -0.1, -0.05), 0.8, back),
            _ => put(5, from(middle, back, -0.25, 0.), 0.85, back),
        });
    }
    let skull = [(-0.12, -0.3), (0., -0.18), (-0.05, -0.34), (-0.1, -0.34), (0.05, -0.24), (0., -0.14)][b.body as usize];
    b.elder.then(|| stick(f, "parts/wild", 7, from(crowned, brow, skull.0, skull.1), vec2(0.5, 0.74), 1.05 * l, 1., brow))
}
/// Two beats of a heart and a rest.
pub fn beat(t: f32) -> f32 {
    let k = (t * 0.9).fract();
    (-((k - 0.12) / 0.07).powi(2)).exp() + 0.7 * (-((k - 0.36) / 0.08).powi(2)).exp()
}
/// Light that is no paint: sparks of gold, a sheen on glass, hearts that glow, white eyes.
fn gleam(p: &mut Canvas, f: &Puppet, b: &Beast) {
    let Some([hip, chest, neck, nose, eye]) = p.joints(f, [HIP, CHEST, NECK, NOSE, EYE]) else { return };
    let (l, a) = (trunk(b.body) * f.h, f.fade * (1. - f.burn).max(0.));
    match b.wild {
        Some(w @ (Wild::Golden | Wild::Glass)) => for i in 0..5 {
            let k = f.t * 0.55 + i as f32 * 0.618;
            let n = (k.floor() * 7.3 + i as f32 * 3.1).sin() * 43758.5;
            let (u, v) = (n.rem_euclid(1.), (n * 7.).rem_euclid(1.));
            let at = if u < 0.65 { hip.lerp(chest, u * 1.8 - 0.1) } else { neck.lerp(nose, (u - 0.65) * 2.5) } - vec2(0., (v * 0.8 - 0.25) * l);
            let s = l * (0.35 + 0.35 * v) * (k.fract() * std::f32::consts::PI).sin().powi(2);
            let c = if w == Wild::Golden { 0xfff0b0 } else { WHITE };
            for turn in [0.3, 1.87] { p.shine("gen/glow", at, s * 1.6, s * 0.2, turn, c, a) }
        },
        Some(Wild::TwoHearted) => p.glow(hip.lerp(chest, 0.7).x, hip.lerp(chest, 0.7).y, l * (1.7 + 0.5 * beat(f.t)), 0xff4a1c, a * (0.5 + 0.3 * beat(f.t))),
        Some(Wild::Moonmad) => {
            p.shine("gen/glow", eye, l * 0.9, l * 0.9, 0., 0xcfdcff, a * 0.5);
            p.shine("gen/glow", eye, l * 0.42, l * 0.3, 0., WHITE, a);
        }
        _ => {}
    }
}
/// Draws somebody with everything on the body. `f` is the figure `wear` gives for `k`; the same everywhere, on the board and off it.
pub fn dressed(p: &mut Canvas, f: &Puppet, k: &Kind) {
    if p.filmed(f, k, None) { return }
    let (mut behind, mut front, mut gold) = (vec![], vec![], None);
    let body = match k {
        Kind::Person(q) => { worn(p, f, q, &mut behind, &mut front); Puppet { show: if q.parts[Place::Leg as usize].is_some() { Shown::Bare } else { Shown::All }, ..f.clone() } }
        Kind::Beast(b) => {
            let plain = f;
            let f = hide(f, b);
            if let Some((x, under)) = b.gift.filter(|&g| !f.sheet.ends_with(gift_icon(g))).and_then(|g| hang(p, &f, b.body, g)) { if under { behind.push(x) } else { front.push(x) } }
            // No wild look dulls the crown, and the dark doesn't hide it.
            gold = grown(p, &f, b, &mut behind, &mut front).map(|x| Puppet { tint: plain.tint, grey: plain.grey, fade: plain.fade, light: (plain.light * 1.5).max(Vec3::splat(0.9)), glow: (GOLD, 0.6), ..x });
            f
        }
    };
    for x in &behind { p.puppet(x) }
    // The rim around a body must not run across it: what lies on the body gets its rim from behind it.
    if f.glow.1 > 0. { for x in &front { p.puppet(x) } }
    p.puppet(&body);
    if let Kind::Beast(b) = k { gleam(p, &body, b) }
    for x in &mut front { x.glow.1 = 0.; p.puppet(x) }
    if let Some(x) = gold { p.puppet(&x) }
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
/// Head and shoulders in a square of size `s`, for the row of turns, cards and lists. `face` is 1 for somebody who looks right.
pub fn bust(p: &mut Canvas, k: &Kind, x: f32, y: f32, s: f32, face: f32) {
    p.slab(x, y, s, s);
    if p.art.solid.is_some() {
        match k {
            // A painted portrait, as long as nothing hides the face.
            Kind::Person(q) if q.parts[0].is_none() && q.parts[1].is_none() => return p.stamp(&format!("solid/face-{}{}", ["archer", "warden", "witch"][q.class as usize], ["", "1", "2"][q.look as usize]), None, x, y, s, s, 0., WHITE, 1.),
            _ => {}
        }
        let near = match k {
            Kind::Person(_) => 36.,
            Kind::Beast(b) => [52., 62., 62., 84., 58., 50.][b.body as usize] * if b.wild == Some(Wild::TwoHeaded) || b.elder { 1.25 } else { 1. },
        };
        // As large as its square asks for: `h` is what the whole body would have then.
        let h = s / (2. * near) * crate::solid::frame(k).0 / crown(k);
        if p.filmed(&Puppet { x, y, h, face, ..default() }, k, Some((near, s))) { return }
    }
    let from = p.sheet.pieces.len();
    let (sheet, _) = wear(k, p.art);
    // How much of a pose cell the square shows, and what of the head lies in the middle of it.
    let (view, up) = match k {
        Kind::Person(q) => {
            let (view, hat) = ([205., 215., 200.][q.class as usize], q.parts[0].filter(|&b| b != Body::Boar).is_some());
            if hat { (view * 1.18, 30.) } else { (view, 0.) }
        }
        Kind::Beast(b) => {
            let view = [215., 235., 235., 250., 235., 255.][b.body as usize];
            let more = (b.wild == Some(Wild::TwoHeaded)) as i32 as f32 + b.elder as i32 as f32;
            (view * (1. + 0.25 * more), 42. * more)
        }
    };
    let mut f = Puppet { sheet, h: s * 512. / view, face, ..default() };
    let at = match k {
        Kind::Person(_) => p.joints(&f, [EYE, CHIN]).map(|[eye, chin]| eye.lerp(chin, 0.5)),
        Kind::Beast(_) => p.joints(&f, [EYE, NOSE, NECK]).map(|[eye, nose, neck]| (eye + nose + neck) / 3.),
    }.unwrap_or(vec2(0., -f.h * crown(k))) - vec2(0., up * f.h / 512.);
    (f.x, f.y) = (x - at.x, y - at.y);
    dressed(p, &f, k);
    p.trim(from, Rect::from_center_size(vec2(x, y), Vec2::splat(s)));
}

/// A sheet without joints would silently show nobody's parts, and a wrong one lets them fly beside the body.
#[test]
fn everything_hangs_on_every_body() {
    let mut art = Art::new();
    let p = Canvas::new(&mut art, Vec2::ZERO, vec2(1600., 900.), 1.);
    let mut bad = vec![];
    let mut near = |f: &Puppet, all: &[Puppet], what: String| {
        for x in all { let far = vec2(x.x - f.x, x.y - f.y + 0.4 * f.h).length() / f.h; if !(far < 0.7) { bad.push(format!("{what}: {} {} {far:.2}", x.sheet, x.now)) } }
    };
    for (class, look) in CLASSES.iter().flat_map(|&c| (0..3).map(move |l| (c, l))) {
        for &body in BODIES.iter() {
            let mut q = Person::new(FOLK, 0, class, look, &mut Dice(1));
            q.parts = [Some(body); 6];
            let (sheet, h) = wear(&Kind::Person(q), p.art);
            for now in 0..12 {
                let f = Puppet { sheet: sheet.clone(), was: now, now, h, ..default() };
                let (mut behind, mut front) = (vec![], vec![]);
                worn(&p, &f, &q, &mut behind, &mut front);
                assert!(behind.len() + front.len() >= 7, "{sheet} {now}");
                near(&f, &[behind, front].concat(), format!("{sheet} {now}"));
            }
        }
    }
    for &body in BODIES.iter() {
        for (age, gift) in [0, GROWN, OLD].into_iter().flat_map(|a| std::iter::once(None).chain(GIFTS.iter().copied().map(Some)).map(move |g| (a, g))) {
            let b = Beast { age, gift, wild: Some(Wild::TwoHeaded), elder: true, away: 1, scar: Some(Way::Arrow), ..Beast::new(1, body) };
            let (sheet, h) = wear(&Kind::Beast(b), p.art);
            for now in 0..10 {
                let f = Puppet { sheet: sheet.clone(), was: now, now, h, ..default() };
                let (mut behind, mut front) = (vec![], vec![]);
                let gold = grown(&p, &f, &b, &mut behind, &mut front);
                front.extend(gold);
                assert_eq!(behind.len() + front.len(), 3, "{sheet} {now}");
                near(&f, &front, format!("{sheet} {now}"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
