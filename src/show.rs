//! What the eye sees of a fight. The rules have already moved on; this plays their events back in order.
use crate::{paint::*, sound::{Mood, voice}};
/// What hunters lose to each other.
pub const EMBERS: u32 = 0xffb35c;
use crate::kit::*;
use nights_rules::{Event, *};
use std::collections::VecDeque;

pub mod scene;
use scene::Staged;
pub const HEX: Vec2 = vec2(154., 118.);
/// Centre of a hex on the page.
pub fn spot(h: Hex) -> Vec2 {
    vec2(800. + (h.0 as f32 - 4.25 + (h.1 & 1) as f32 * 0.5) * HEX.x, 246. + h.1 as f32 * HEX.y * 0.75)
}
/// The board is flat for the rules and for whoever moves on it. On the page it lies in a valley: what is far is small and close together.
/// The page of a place on the board, and how large things are there.
pub fn far(v: Vec2) -> (Vec2, f32) {
    let t = (v.y - 246.) / ((ROWS - 1) as f32 * HEX.y * 0.75);
    let k = 1. / (1. / BACK + (1. / FRONT - 1. / BACK) * t).max(0.25);
    (vec2(800. + (v.x - 800.) * k, HORIZON + DROP * k), k)
}
/// The place on the board under a point of the page.
pub fn near(p: Vec2) -> Vec2 {
    let k = ((p.y - HORIZON) / DROP).max(0.3);
    let t = (1. / k - 1. / BACK) / (1. / FRONT - 1. / BACK);
    vec2(800. + (p.x - 800.) / k, 246. + t * (ROWS - 1) as f32 * HEX.y * 0.75)
}
/// How large things are in the last row and in the first, where the page puts these rows, and what follows from that.
const BACK: f32 = 0.86;
const FRONT: f32 = 1.16;
const REAR_ROW: f32 = 418.;
const FRONT_ROW: f32 = 764.;
const DROP: f32 = (FRONT_ROW - REAR_ROW) / (FRONT - BACK);
const HORIZON: f32 = REAR_ROW - DROP * BACK;
pub fn hex_at(p: Vec2) -> Option<Hex> {
    Hex::all().map(|h| (((p - spot(h)) / vec2(1., HEX.y / HEX.x * 1.1547)).length(), h)).filter(|k| k.0 < HEX.x * 0.56).min_by(|a, b| a.0.total_cmp(&b.0)).map(|k| k.1)
}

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
    fn ease(self, k: f32) -> f32 {
        match self {
            Pose::Hit | Pose::Down => k * k,
            _ => 1. + 2.2 * (k - 1.).powi(3) + 1.2 * (k - 1.).powi(2),
        }
    }
    /// Seconds a body takes to get there.
    fn quick(self) -> f32 {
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

/// How long you see who stands before you, in seconds.
pub const BRAVE: f32 = 1.9;
/// The sheet a hunter wears, and how tall its cell is drawn on the board.
pub fn wear(h: &Hunter, art: &Art) -> (String, f32) {
    let body = ["fox", "shell", "moth", "boar", "toad", "newt", "hart"][h.body as usize];
    if h.body == Body::Hart {
        return ("units/hart".into(), 330.);
    }
    let size = [172., 202., 232.][h.stage()];
    // Mina's beast never takes her scarf off, whatever it learns.
    let scarf = h.minas().then(|| format!("units/{body}-{}-mina", h.stage() + 1));
    let own = h.gift.map(|g| format!("units/{body}-{}", ["swift", "shell", "wings", "tusks", "venom", "ember"][g as usize]));
    let sheet = scarf.or(own).filter(|s| art.sheet(s)).unwrap_or_else(|| format!("units/{body}-{}", h.stage() + 1));
    // Two sheets were cut at another scale than the rest.
    let k = match sheet.as_str() {
        "units/fox-1" | "units/fox-1-mina" => 0.9,
        "units/shell-swift" => 1.15,
        _ => 1.,
    };
    (sheet, size * k)
}
pub fn hero_sheet(c: Class) -> String {
    format!("units/{}", ["lal", "boran", "saye"][c as usize])
}

#[derive(Clone)]
pub struct Actor {
    pub who: Who,
    pub hunter: Option<Hunter>,
    pub hex: Hex,
    pub hp: i32,
    pub max_hp: i32,
    pub lag: f32,
    pub at: Vec2,
    /// Points still to pass and seconds per leg.
    path: VecDeque<Vec2>,
    leg: f32,
    from: Vec2,
    k: f32,
    hop: f32,
    /// Hexes walked so far, for the legs, and how it stood before the first step.
    gone_by: f32,
    stem: Pose,
    pub lift: f32,
    pub pose: Pose,
    pub was: Pose,
    pub mix: f32,
    /// How much of the time between the two poses is over, and how long it takes.
    done: f32,
    melt: f32,
    script: VecDeque<(f32, Pose)>,
    pub face: f32,
    look: f32,
    /// Where the body leans out to: when, how far, how fast.
    reach: VecDeque<(f32, Vec2, f32)>,
    goal: Vec2,
    pace: f32,
    pub lunge: Vec2,
    /// Pixels a second.
    pub speed: Vec2,
    /// Everything loose hangs behind the body on a spring: where, how fast.
    pub drag: (Vec2, Vec2),
    /// How far the body leans off its planted feet.
    pub feet: Vec2,
    /// Where the eyes go, and how far the head is lifted for it.
    gaze: Option<Vec2>,
    pub nod: f32,
    last: Vec2,
    /// Something to look at, and for how long.
    glance: (Vec2, f32),
    /// A small hop: how much of it is left, how high.
    jig: (f32, f32),
    /// Seconds until it can't keep still any more.
    fidget: f32,
    footfall: bool,
    landed: bool,
    /// The hero draws while you aim.
    pub aiming: bool,
    /// How much a hit still hurts.
    pub sting: f32,
    pub flash: f32,
    pub flash_col: u32,
    stretch: f32,
    spring: f32,
    pub dazed: bool,
    pub winding: bool,
    pub crowned: bool,
    /// Fights for you.
    pub friend: bool,
    /// Which of two packs it runs with.
    pub side: u8,
    /// Off balance: the next hit counts double. And for how long it has been.
    pub open: bool,
    pub opened: f32,
    /// Where its next blow will go.
    eye: Option<Vec2>,
    /// Finished (true) or spared (false), and for how long.
    pub gone: Option<(bool, f32)>,
}
impl Actor {
    fn new(who: Who, hunter: Option<Hunter>, hex: Hex, hp: i32, max_hp: i32) -> Self {
        let look = if who == Who::Hero { 1. } else { -1. };
        let at = spot(hex);
        Self {
            who, hunter, hex, hp, max_hp, lag: hp as f32, at, path: default(), leg: 0.1, from: at, k: 1., hop: 0., gone_by: 0., stem: Pose::Rest, lift: 0., pose: Pose::Rest,
            was: Pose::Rest, mix: 1., done: 1., melt: 0.1, script: default(), face: look, look, reach: default(), goal: Vec2::ZERO, pace: 12., lunge: Vec2::ZERO, speed: Vec2::ZERO, drag: default(), feet: Vec2::ZERO, gaze: None, nod: 0., last: at,
            glance: (at, 0.), jig: (0., 0.), fidget: 2., footfall: false, landed: false, aiming: false, sting: 0., flash: 0., flash_col: WHITE,
            stretch: 0., spring: 0., dazed: false, winding: false, crowned: false, friend: false, side: 0, open: false, opened: 0., eye: None, gone: None,
        }
    }
    pub fn hero(&self) -> bool {
        self.who == Who::Hero
    }
    pub fn down(&self) -> bool {
        self.hp <= 0
    }
    pub fn squash(&self) -> f32 {
        1. + self.stretch
    }
    fn rest(&self) -> Pose {
        if self.down() { Pose::Down } else if self.winding || self.aiming { Pose::Wind } else { Pose::Rest }
    }
    fn strike(&mut self, p: Pose) {
        if self.pose == p {
            return;
        }
        if self.was == p && self.done < 1. {
            // Back the way it came.
            (self.was, self.done) = (self.pose, 1. - self.done);
        } else {
            // Stopped halfway, it goes on from the painting you see.
            if self.mix >= 0.5 {
                self.was = self.pose;
            }
            self.done = 0.;
        }
        (self.pose, self.melt) = (p, p.quick());
    }
    fn act(&mut self, script: &[(f32, Pose)]) {
        self.script = script.iter().copied().collect();
    }
    fn lean(&mut self, script: &[(f32, Vec2, f32)]) {
        self.reach = script.iter().copied().collect();
    }
    pub fn glance(&mut self, p: Vec2, secs: f32) {
        self.glance = (p, secs);
    }
    fn hop(&mut self, high: f32) {
        self.jig = (HOP, high);
    }
    fn toward(&mut self, p: Vec2) {
        if (p.x - self.at.x).abs() > 8. {
            self.look = (p.x - self.at.x).signum();
        }
    }
    fn travel(&mut self, path: impl IntoIterator<Item = Vec2>, leg: f32, hop: f32) {
        self.path = path.into_iter().collect();
        self.from = self.at;
        self.leg = leg;
        self.k = 0.;
        self.hop = hop;
        self.stem = if self.mix < 0.5 { self.was } else { self.pose };
        self.gone_by = 0.;
        if let Some(&p) = self.path.back() {
            self.toward(p);
        }
    }
    fn walking(&self) -> bool {
        !self.path.is_empty() && self.hop == WALK
    }
    fn travelling(&self) -> bool {
        !self.path.is_empty() && self.gone.is_none()
    }
    /// `real` runs on while a blow holds everything else still.
    fn update(&mut self, dt: f32, real: f32) {
        self.flash = (self.flash - real * 15.).max(0.);
        self.opened += real;
        self.sting = (self.sting - dt * 3.6).max(0.);
        // What a blow does to a body goes on while everything else holds still.
        let time = if matches!(self.pose, Pose::Hit | Pose::Hurt) { real } else { dt };
        self.done = (self.done + time / self.melt).min(1.);
        self.mix = self.pose.ease(self.done);
        if let Some(s) = self.script.front_mut() {
            s.0 -= dt;
            if s.0 <= 0. {
                let p = self.script.pop_front().unwrap().1;
                self.strike(if p == Pose::Rest { self.rest() } else { p });
            }
        } else if self.path.is_empty() {
            self.strike(self.rest());
            if let Some(p) = self.eye.filter(|_| self.winding) {
                self.toward(p);
            }
            if self.glance.1 > 0. {
                self.glance.1 -= dt;
                self.toward(self.glance.0);
            }
        } else if self.walking() {
            let half = if self.hero() { 4 } else { 2 };
            let steps = |hexes: f32| (hexes * half as f32) as usize;
            let before = steps(self.gone_by);
            self.gone_by += dt / self.leg;
            let now = steps(self.gone_by);
            self.footfall |= now != before && now % half == 1;
            (self.was, self.pose, self.mix) = gait(self.hunter.as_ref().map(|h| h.body), self.gone_by);
            if self.was == Pose::Rest {
                self.was = self.stem;
            }
            self.done = self.mix;
        }
        self.jig.0 = (self.jig.0 - dt).max(0.);
        self.lift = (self.jig.0 / HOP * std::f32::consts::PI).sin() * self.jig.1;
        if let Some(&next) = self.path.front() {
            self.k += dt / self.leg;
            let k = if self.hop > 40. { ease(self.k) } else { self.k.min(1.) };
            self.at = self.from.lerp(next, k);
            self.lift = (self.k.min(1.) * std::f32::consts::PI).sin() * self.hop;
            if self.k >= 1. {
                self.at = next;
                self.from = next;
                self.path.pop_front();
                self.k = 0.;
                if self.path.is_empty() && self.hop > 40. {
                    self.spring = -2.6;
                    self.lift = 0.;
                    self.landed = true;
                }
            }
        }
        self.face += (self.look - self.face) * (1. - (-dt * 22.).exp());
        if let Some(r) = self.reach.front_mut() {
            r.0 -= dt;
            if r.0 <= 0. {
                (_, self.goal, self.pace) = self.reach.pop_front().unwrap();
            }
        }
        self.lunge += (self.goal - self.lunge) * (1. - (-dt * self.pace).exp());
        if dt > 0. {
            self.speed = (self.at + self.lunge - vec2(0., self.lift) - self.last) / dt;
            self.last = self.at + self.lunge - vec2(0., self.lift);
        }
        // Tails, ears and cloaks: a soft spring that is pulled back by every movement and swings past.
        let pull = (self.speed * -0.035).clamp_length_max(60.);
        let (off, v) = &mut self.drag;
        *v += ((pull - *off) * 300. - *v * 14.) * dt.min(0.034);
        *off += *v * dt.min(0.034);
        // Drawing back or knocked back, the feet stay planted.
        self.feet = if matches!(self.pose, Pose::Wind | Pose::Hurt) && self.path.is_empty() { self.lunge.clamp_length_max(24.) } else { self.feet * (-dt * 26.).exp() };
        let up = self.gaze.map(|p| p - self.at + vec2(0., 70.)).filter(|d| d.x * self.look > 20. && !self.down()).map_or(0., |d| (-d.y).atan2(d.x.abs()).clamp(-0.45, 0.45));
        self.nod += (up - self.nod) * (1. - (-dt * 9.).exp());
        // A damped spring carries every squash.
        self.spring += (-self.stretch * 260. - self.spring * 13.) * dt;
        self.stretch = (self.stretch + self.spring * dt).clamp(-0.3, 0.3);
        self.lag += (self.hp as f32 - self.lag) * (1. - (-dt * 3.5).exp());
        if let Some(g) = &mut self.gone {
            g.1 += dt;
        }
    }
}

/// How long a meal takes, and when the new body stands there.
/// Seconds the one you judged stays before your eyes.
pub fn verdict_len(a: &Actor, finished: bool) -> f32 {
    match a.hunter.as_ref().is_some_and(|h| h.body == Body::Hart) {
        true if finished => 1.9,
        true => 4.,
        false => 0.6,
    }
}
pub const MEAL: f32 = 2.05;
pub const BLOOM: f32 = 0.95;
/// The small bounce of a step. Leaps go higher, shoves lower.
const WALK: f32 = 9.;
const HOP: f32 = 0.24;
/// D F G A C D: the notes of the music, for a pack that turns on itself.
const LADDER: [f32; 6] = [1., 1.189, 1.335, 1.498, 1.782, 2.];

/// A sound, how loud and how fast.
pub type Cue = (&'static str, f32, f32);

/// Pieces of ui/fx, a sheet of 4 by 4.
pub mod fx {
    pub const FUR: u8 = 0;
    pub const SHELL: u8 = 1;
    pub const BARK: u8 = 2;
    pub const WING: u8 = 3;
    pub const LEAF: u8 = 4;
    pub const EMBER: u8 = 5;
    pub const DROP: u8 = 7;
    pub const STAR: u8 = 8;
    pub const ARC: u8 = 9;
    pub const CROWN: u8 = 10;
    pub const DUST: u8 = 11;
    pub const MOON: u8 = 12;
    pub const SMOKE: u8 = 13;
    pub const CRACK: u8 = 14;
    pub const WHIRL: u8 = 15;
}
/// What flies off a body when it is hit, what that sounds like, and how deep its voice is.
fn stuff(b: Body) -> (u8, &'static str, f32) {
    [(fx::FUR, "fur", 1.25), (fx::SHELL, "shell", 0.62), (fx::WING, "wing", 1.7), (fx::BARK, "bark", 0.7), (fx::DROP, "slime", 0.55), (fx::EMBER, "spark", 1.1), (fx::LEAF, "fur", 0.8)][b as usize]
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
/// A body on its way into something.
struct Slam {
    who: Who,
    kind: Crash,
    to: Vec2,
    dir: Vec2,
}

/// Words or numbers that rise from a spot.
pub struct Float {
    /// Harm to one body adds up in one number.
    who: Option<(Who, i32)>,
    pub at: Vec2,
    pub text: String,
    pub col: u32,
    pub px: f32,
    pub age: f32,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Shot {
    Arrow,
    Moon,
    Dust,
    Tongue,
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
    spin: f32,
    floor: f32,
}
pub struct Ring {
    pub at: Vec2,
    pub col: u32,
    pub size: f32,
    pub age: f32,
}

/// How long a new skill flies.
pub const FLIGHT: f32 = 0.55;
pub struct Show {
    pub hero: Actor,
    pub units: Vec<Actor>,
    queue: VecDeque<Event>,
    wait: f32,
    stop: f32,
    pub floats: Vec<Float>,
    pub bolts: Vec<Bolt>,
    pub bits: Vec<Bit>,
    pub rings: Vec<Ring>,
    pub puffs: Vec<Puff>,
    slam: Option<Slam>,
    /// The rock that was hit last: where, which way, how long ago.
    pub jolt: (Vec2, Vec2, f32),
    /// Whose blow is landing, and from where.
    striker: Option<Who>,
    from: Vec2,
    /// What the next harm looks like: 2 teeth or iron, 1 a shot, 0 has a picture of its own.
    edge: u8,
    /// How often the pack has hit itself tonight.
    chain: usize,
    tempo: f32,
    /// Chests, and the ones you have emptied.
    pub chests: Vec<Hex>,
    pub opened: Vec<Hex>,
    /// Moon-hares on the board, and seconds since the last one came out.
    pub hares: Vec<Hex>,
    pub hopped: f32,
    /// Somebody is eating: who, what it was before if it grew, and for how long.
    pub meal: Option<(u32, Option<Hunter>, f32)>,
    /// The next harm to this one counts double.
    bare: Option<u32>,
    /// The judged one, large, for the moment after the choice.
    pub sentence: Option<(Actor, bool, f32, String)>,
    /// Somebody stands between you and a blow, large: who, whose blow, and for how long.
    pub brave: Option<(Actor, Actor, f32)>,
    /// Camera: a spring for blows, a slow push towards a place.
    pub cam: Vec2,
    cam_v: Vec2,
    pub zoom: f32,
    pub eye: Vec2,
    push_in: (f32, f32),
    /// 1 while the pack acts.
    pub dusk: f32,
    pub shake: f32,
    /// Hexes each hunter will hit, and how long they have been showing.
    pub marks: Vec<(u32, Vec<Hex>, f32)>,
    /// The pack is acting, so the rules are ahead of the picture.
    night: bool,
    /// The next leap of a hunter is not its own idea.
    tossed: bool,
    pub lit: Vec<bool>,
    pub flames: Vec<Hex>,
    pub spouts: Vec<Hex>,
    /// Columns the night has swallowed.
    pub gone: f32,
    swallowed: i32,
    pub carrying: bool,
    pub fire: i32,
    pub block: i32,
    pub turn: i32,
    pub ap: i32,
    pub rest: Vec<i32>,
    pub xp: i32,
    /// The XP bar runs after the number, and how long ago it filled up.
    pub purse: f32,
    pub ripe: f32,
    /// A new skill on its way to its slot, and a relic that has just done something.
    pub learnt: Option<(Skill, f32)>,
    pub pulse: Option<(Relic, f32)>,
    /// Seconds since the last turn began.
    pub since: f32,
    pub over: Option<(Outcome, f32)>,
    pub stage: Staged,
    pub sounds: Vec<Cue>,
    dice: Dice,
}
impl Show {
    pub fn new(f: &Fight) -> Self {
        let mut s = Self {
            hero: Actor::new(Who::Hero, None, f.at, f.hero.hp, f.hero.max_hp), units: vec![], queue: default(), wait: 0., stop: 0., floats: vec![],
            bolts: vec![], bits: vec![], rings: vec![], puffs: vec![], slam: None, jolt: (Vec2::ZERO, Vec2::ZERO, 9.), striker: None, from: Vec2::ZERO, edge: 0, chain: 0, tempo: 1., chests: vec![], opened: vec![], hares: vec![], hopped: 9., meal: None, bare: None, sentence: None, brave: None,
            cam: Vec2::ZERO, cam_v: Vec2::ZERO, zoom: 1., eye: vec2(800., 450.), push_in: (1., 0.), dusk: 0., shake: 0., marks: vec![], night: false, tossed: false, lit: vec![], flames: vec![], spouts: vec![], gone: 0., swallowed: 0, carrying: false, fire: 0, block: 0, turn: 1, ap: 0, rest: vec![], xp: 0, purse: f.hero.xp as f32, ripe: 9., learnt: None, pulse: None,
            since: 0., over: None, stage: Staged::new(f), sounds: vec![], dice: Dice(7),
        };
        s.sync(f);
        s
    }
    /// Makes the picture agree with the rules, whatever was or wasn't played.
    fn sync(&mut self, f: &Fight) {
        let settle = |a: &mut Actor, h: Hex, hp: i32| {
            a.hex = h;
            a.hp = hp;
            if a.path.is_empty() {
                a.at = spot(h);
            }
        };
        settle(&mut self.hero, f.at, f.hero.hp);
        self.hero.max_hp = f.hero.max_hp;
        self.units.retain(|u| u.gone.is_some_and(|g| g.1 < 1.4) || f.unit(u.id()).is_some());
        for u in &f.units {
            let a = match self.units.iter_mut().position(|a| a.id() == u.id()) {
                Some(i) => &mut self.units[i],
                None => {
                    self.units.push(Actor::new(Who::Unit(u.id()), Some(u.hunter.clone()), u.at, u.hp, u.max_hp));
                    self.units.last_mut().unwrap()
                }
            };
            settle(a, u.at, u.hp);
            a.max_hp = u.max_hp;
            a.hunter = Some(u.hunter.clone());
            a.open = u.open();
            a.dazed = u.dazed;
            a.winding = u.blow.is_some();
            (a.crowned, a.friend, a.side) = (u.crowned, u.friend, u.side);
        }
        self.mark(f);
        (self.night, self.xp) = (false, f.hero.xp);
        self.tally(f);
        self.lit.clone_from(&f.lit);
        self.flames = f.flames.iter().map(|x| x.0).collect();
        self.spouts.clone_from(&f.spouts);
        if f.hares.iter().any(|h| !self.hares.contains(h)) {
            self.hopped = 0.;
        }
        self.hares.clone_from(&f.hares);
        self.chests.clone_from(&f.chests);
        self.swallowed = f.swallowed().0;
        self.stage.tiles.clone_from(&f.board.tiles);
        self.set_stage(f);
        (self.carrying, self.fire, self.block, self.turn) = (f.carrying, f.fire, f.block, f.turn);
        if self.over.is_none() {
            self.over = f.over.map(|o| (o, 0.));
        }
    }
    /// What each hunter threatens, as the rules have it now.
    fn mark(&mut self, f: &Fight) {
        let old = std::mem::take(&mut self.marks);
        for u in f.units.iter().filter(|u| u.blow.is_some()) {
            let hexes = f.marks(u);
            let age = old.iter().find(|m| m.0 == u.id() && m.1 == hexes).map_or(0.4, |m| m.2);
            if let (Some(a), Some(&h)) = (self.units.iter_mut().find(|a| a.id() == u.id()), hexes.first()) {
                a.eye = Some(spot(h));
            }
            self.marks.push((u.id(), hexes, age));
        }
    }
    fn tally(&mut self, f: &Fight) {
        self.ap = f.ap;
        self.rest.clone_from(&f.rest);
    }
    /// `night` when the pack acts: then the numbers follow the events, not the rules.
    pub fn play(&mut self, events: Vec<Event>, night: bool, f: &Fight) {
        self.night = night;
        if !night {
            self.tally(f);
        }
        self.chain = 0;
        if night && !events.is_empty() {
            self.cue("nightfall", 0.4, 1.);
            self.wait = 0.08;
        }
        // Long nights are told faster.
        let blows = events.iter().filter(|e| matches!(e, Event::Strike(..) | Event::Cast(..))).count();
        self.tempo = 1. + 0.12 * blows.saturating_sub(2).min(4) as f32;
        self.queue.extend(events);
    }
    fn cue(&mut self, name: &'static str, loud: f32, speed: f32) {
        // No two blows sound the same, but a note stays a note.
        const NOTES: [&str; 11] = ["can", "dawn", "evolve", "fall", "lamp", "long-bell", "short-bell", "spare", "triumph", "yeni", "zafer"];
        let k = if NOTES.contains(&name) { 1. } else { 0.95 + 0.1 * self.roll() };
        self.sounds.push((name, loud, speed * k));
    }
    /// A beast says something in its own voice.
    fn cry(&mut self, id: u32, m: Mood, loud: f32) {
        let Some((name, speed)) = self.actor(Who::Unit(id)).and_then(|a| Some(voice(a.hunter.as_ref()?, m))) else { return };
        self.cue(name, loud, speed);
    }
    /// The page moves with a blow and swings back.
    fn kick(&mut self, dir: Vec2, px: f32) {
        self.cam_v += dir * px * 55.;
    }
    fn close_in(&mut self, at: Vec2, zoom: f32, secs: f32) {
        self.eye = at;
        self.push_in = (zoom, secs);
    }
    /// The hero follows your cursor, and draws when it is on somebody.
    pub fn point(&mut self, at: Vec2, aiming: bool) {
        if !self.busy() && !self.hero.down() {
            self.hero.glance(at, 0.1);
            self.hero.aiming = aiming;
        }
    }
    /// Playing out something you did yourself.
    pub fn mine(&self) -> bool {
        self.busy() && !self.night && self.over.is_none()
    }
    pub fn busy(&self) -> bool {
        !self.queue.is_empty() || self.wait > 0. || self.travelling() || self.units.iter().any(|u| u.gone.is_some_and(|g| g.1 < 0.55)) || self.sentence.as_ref().is_some_and(|s| s.2 < verdict_len(&s.0, s.1) - 0.08)
    }
    fn travelling(&self) -> bool {
        self.hero.travelling() || self.units.iter().any(Actor::travelling)
    }
    fn actor(&mut self, who: Who) -> Option<&mut Actor> {
        match who {
            Who::Hero => Some(&mut self.hero),
            Who::Unit(id) => self.units.iter_mut().find(|u| u.id() == id),
            Who::Fire => None,
        }
    }
    pub fn update(&mut self, dt: f32, f: &Fight) {
        let was = self.busy();
        // A blow holds the picture still. The camera, the flash and the numbers run on.
        let slow = if self.stop > 0. { 0. } else { dt * self.tempo };
        self.stop -= dt;
        self.wait = (self.wait - slow).max(0.);
        while self.wait <= 0.
            // The pack moves together. Everything else waits for whoever is on the way.
            && self.queue.front().is_some_and(|e| matches!(e, Event::Walk(Who::Unit(_), _) | Event::Mark(..)) || self.swept() && self.slam.is_none() && matches!(e, Event::Shove(.., Crash::None)) || !self.travelling())
            && let Some(e) = self.queue.pop_front()
        {
            self.wait = self.begin(e, f);
        }
        self.watch();
        self.hero.update(slow, dt);
        self.units.iter_mut().for_each(|u| u.update(slow, dt));
        self.live(dt, was);
        self.since += dt;
        self.stage.update(slow);
        self.gone += (self.swallowed as f32 - self.gone) * (1. - (-dt * 5.).exp());
        self.shake = (self.shake - dt * 2.6).max(0.);
        self.marks.iter_mut().for_each(|m| m.2 += slow);
        if let Some(l) = &mut self.learnt {
            l.1 += dt;
        }
        if let Some(l) = &mut self.pulse {
            l.1 += dt;
        }
        self.learnt = self.learnt.filter(|l| l.1 < FLIGHT + 0.5);
        self.pulse = self.pulse.filter(|l| l.1 < 0.9);
        self.ripe += dt;
        let (old, need) = (self.purse, f.hero.need() as f32);
        // It starts once the verdict is off the screen.
        if self.sentence.is_none() {
            self.purse += (self.xp as f32 - old).clamp(-99., dt * need * 0.7);
        }
        if old < need && self.purse >= need {
            self.ripe = 0.;
            self.cue("short-bell", 0.5, 1.2);
            self.burst(vec2(436., 821.), 22, 210., &[GOLD, BONE, 0xffb04a], -30.);
        }
        self.floats.retain_mut(|x| {
            x.age += dt;
            x.age < 1.15
        });
        self.bolts.retain_mut(|x| {
            x.age += slow;
            x.age < x.life
        });
        self.rings.retain_mut(|x| {
            x.age += dt;
            x.age < 0.5
        });
        self.bits.retain_mut(|x| {
            x.age += slow;
            x.at += x.v * slow;
            x.v.y += x.fall * slow;
            x.v *= 1. - 1.4 * slow;
            x.angle += x.spin * slow;
            if x.at.y > x.floor && x.v.y > 0. {
                x.at.y = x.floor;
                x.v *= vec2(0.5, -0.32);
                x.spin *= 0.4;
            }
            x.age < x.life
        });
        // The word about the night waits until the one you judged has left.
        if let Some(o) = self.over.as_mut().filter(|_| self.sentence.is_none()) {
            o.1 += dt;
        }
        if !self.busy() && (was || self.units.len() != f.units.len()) {
            self.sync(f);
        }
    }
    /// Heads follow whoever moves. The pack keeps an eye on you, or on what it is about to bite.
    fn watch(&mut self) {
        let hero = self.hero.at;
        let mover = [&self.hero].into_iter().chain(&self.units).find(|a| a.travelling()).map(|a| (a.who, a.at));
        for a in self.units.iter_mut().chain([&mut self.hero]) {
            let own = if a.glance.1 > 0. { Some(a.glance.0) } else if a.winding { a.eye } else { None };
            let idle = (a.who != Who::Hero).then_some(hero);
            a.gaze = own.or(mover.filter(|m| m.0 != a.who).map(|m| m.1)).or(idle);
        }
    }
    /// Everything that isn't an event: the camera, feet, landings, and a pack that can't stand still.
    fn live(&mut self, dt: f32, busy: bool) {
        for _ in 0..2 {
            let h = dt * 0.5;
            self.cam_v -= (self.cam * 900. + self.cam_v * 30.) * h;
            self.cam += self.cam_v * h;
        }
        self.push_in.1 -= dt;
        let (goal, rate) = if self.push_in.1 > 0. { (self.push_in.0, 22.) } else { (1., 6.) };
        self.zoom += (goal - self.zoom) * (1. - (-dt * rate).exp());
        self.dusk += ((self.night && busy) as i32 as f32 - self.dusk) * (1. - (-dt * 9.).exp());
        self.jolt.2 += dt;
        self.hopped += dt;
        if let Some(m) = &mut self.meal {
            m.2 += dt;
            if m.2 > MEAL {
                self.meal = None;
            }
        }
        self.puffs.retain_mut(|p| {
            p.age += dt;
            p.age < p.life
        });
        if let Some(s) = &mut self.sentence {
            s.2 += dt;
            if s.2 > verdict_len(&s.0, s.1) {
                self.sentence = None;
            }
        }
        if let Some(b) = &mut self.brave {
            let lands = b.2 < 0.62 && b.2 + dt >= 0.62;
            b.2 += dt;
            if b.2 > BRAVE { self.brave = None }
            if lands { self.cue("slam", 0.9, 0.85) }
        }
        if let Some(s) = self.slam.take() {
            if self.actor(s.who).is_some_and(|a| a.travelling()) { self.slam = Some(s) } else { self.hit_wall(s) }
        }
        let hero = self.hero.at;
        let mut steps = vec![];
        for a in self.units.iter_mut().chain([&mut self.hero]) {
            let heavy = a.hunter.as_ref().map_or(1., |h| stuff(h.body).2);
            if std::mem::take(&mut a.footfall) {
                steps.push((a.at, heavy, false));
            }
            if std::mem::take(&mut a.landed) {
                steps.push((a.at, heavy, true));
            }
        }
        for (at, voice, landing) in steps {
            if landing {
                self.cue("step", 0.5, 0.6 * voice.min(1.));
                self.puff(fx::DUST, at + vec2(0., 8.), (70., 130.), 0.5, 0., 0.28);
                self.kick(vec2(0., 1.), 3.);
            } else {
                self.cue("step", 0.3, 1.1 * voice);
                self.burst(at + vec2(0., 20.), 2, 40., &[0xcbbd98, 0x9a8c6c], 40.);
            }
        }
        if busy {
            return;
        }
        for i in 0..self.units.len() {
            let (kind, next) = (self.roll(), 2.5 + 5. * self.roll());
            let id = self.units[i].id();
            let a = &mut self.units[i];
            a.fidget -= dt;
            if a.fidget > 0. || a.down() || a.dazed || a.gone.is_some() {
                continue;
            }
            a.fidget = next;
            match (kind * 5.) as i32 {
                0 | 1 => a.glance(hero, 1.2),
                2 => {
                    a.spring = 2.2;
                    let mood = if a.friend { Mood::Happy } else { Mood::Call };
                    if kind < 0.45 { self.cry(id, mood, 0.18) }
                }
                3 if !a.winding => a.act(&[(0., Pose::Pass), (0.2, Pose::Rest), (0.24, Pose::Pass), (0.2, Pose::Rest)]),
                _ => a.hop(7.),
            }
        }
    }
    /// The moment a body meets what stopped it.
    fn hit_wall(&mut self, s: Slam) {
        self.edge = 0;
        let Some(a) = self.actor(s.who) else { return };
        a.lunge = a.at - s.to;
        (a.goal, a.pace, a.at, a.last) = (a.lunge, 1., s.to, a.at);
        a.lean(&[(0.02, Vec2::ZERO, 11.)]);
        (a.stretch, a.spring) = (-0.16, -1.5);
        let touch = s.to + s.dir * 52.;
        match s.kind {
            Crash::Water => {
                self.puff(fx::CROWN, s.to - vec2(0., 14.), (110., 210.), 0.62, 0., 0.42);
                self.shed(s.to, vec2(0., -1.), fx::DROP, 9, 330., 17.);
                self.cue("plunge", 0.7, 1.);
                self.kick(vec2(0., 1.), 5.);
                self.stop = self.stop.max(0.04);
            }
            _ => {
                self.jolt = (s.to + s.dir * 126., s.dir, 0.);
                self.puff(fx::DUST, touch + vec2(0., 16.), (80., 160.), 0.55, 0., 0.32);
                self.puff(fx::STAR, touch - vec2(0., 30.), (60., 130.), 1., 0.4, 0.12);
                if s.kind == Crash::Solid {
                    self.shed(touch, -s.dir, fx::BARK, 5, 260., 15.);
                }
                self.cue("slam", 0.75, 1.);
                self.kick(s.dir, 11.);
                self.stop = self.stop.max(0.075);
            }
        }
    }
    pub fn puff(&mut self, cell: u8, at: Vec2, size: (f32, f32), flat: f32, angle: f32, life: f32) {
        self.puffs.push(Puff { cell, at, size, flat, angle, age: 0., life, under: cell == fx::CRACK });
    }
    /// Pieces of a body that fly along with the blow and come to lie on the ground.
    fn shed(&mut self, at: Vec2, dir: Vec2, cell: u8, n: usize, speed: f32, size: f32) {
        for _ in 0..n {
            let (a, r, s, l) = (self.roll() - 0.5, self.roll(), self.roll(), self.roll());
            let v = Vec2::from_angle(dir.to_angle() + a * 2.1) * speed * (0.45 + 0.8 * r) - vec2(0., speed * 0.75);
            let spin = (s - 0.5) * 22.;
            self.bits.push(Bit { at: at - vec2(0., 30.), v, col: WHITE, size: size * (0.7 + 0.7 * s), age: 0., life: 0.55 + 0.6 * l, fall: 1250., cell: Some(cell), angle: a * 6., spin, floor: at.y + 26. * r });
        }
    }
    /// Everybody looks when one falls. Its family jumps.
    fn startle(&mut self, id: u32) {
        let Some((at, fallen)) = self.actor(Who::Unit(id)).and_then(|a| Some((a.at, a.hunter.clone()?))) else { return };
        let mut cry = None;
        for a in self.units.iter_mut().filter(|a| a.gone.is_none() && !a.down() && a.id() != id) {
            let Some(h) = &a.hunter else { continue };
            let of = |x: &Hunter, y: u32| x.parents.is_some_and(|p| p.0 == y || p.1 == y);
            let kin = of(h, id) || of(&fallen, h.id) || h.parents.is_some() && h.parents == fallen.parents;
            if kin {
                cry = Some(h.id);
            }
            a.glance(at, if kin { 1.5 } else { 0.8 });
            a.hop(if kin { 26. } else { 9. });
        }
        self.cry(id, Mood::Hurt, 0.5);
        if let Some(kin) = cry {
            self.cry(kin, Mood::Call, 0.35);
        }
    }
    fn roll(&mut self) -> f32 {
        (self.dice.draw() >> 44) as f32 / 1048576.
    }
    pub fn burst(&mut self, at: Vec2, n: usize, speed: f32, col: &[u32], fall: f32) {
        for i in 0..n {
            let (a, r, s, l) = (self.roll() * 6.283, self.roll(), self.roll(), self.roll());
            let v = Vec2::from_angle(a) * speed * (0.3 + r) * vec2(1., 0.7) - vec2(0., speed * 0.35);
            self.bits.push(Bit { at, v, col: col[i % col.len()], size: 4. + 7. * s, age: 0., life: 0.35 + 0.5 * l, fall, cell: None, angle: 0., spin: 0., floor: 9999. });
        }
    }
    fn say(&mut self, at: Vec2, text: impl Into<String>, col: u32, px: f32) {
        // Numbers that land on the same body push the older ones up, line by line.
        let mut y = at.y - px * 0.5;
        for f in self.floats.iter_mut().rev().filter(|f| (f.at.x - at.x).abs() < 70. && (f.at.y - at.y).abs() < 160.) {
            f.at.y = f.at.y.min(y - f.px * 0.5);
            y = f.at.y - f.px * 0.5;
        }
        self.floats.push(Float { who: None, at, text: text.into(), col, px, age: 0. });
    }
    /// Harm to one body within a moment is one number that grows.
    fn count(&mut self, who: Who, n: i32, at: Vec2, col: u32, chain: usize) {
        let times = if chain > 1 { format!("  x{chain}") } else { String::new() };
        let size = |n: i32| 34. + n.min(22) as f32 * 1.6;
        if let Some(f) = self.floats.iter_mut().find(|f| f.age < 0.75 && f.who.is_some_and(|w| w.0 == who)) {
            let sum = f.who.unwrap().1 + n;
            (f.who, f.text, f.px, f.age, f.col, f.at) = (Some((who, sum)), format!("-{sum}{times}"), size(sum), 0., col, at);
            return;
        }
        self.say(at, format!("-{n}{times}"), col, size(n));
        self.floats.last_mut().unwrap().who = Some((who, n));
    }
    fn head(&mut self, who: Who, f: &Fight) -> Vec2 {
        match who {
            Who::Fire => spot(f.board.sites[0]) - vec2(0., 100.),
            w => self.actor(w).map_or(vec2(800., 450.), |a| a.at - vec2(0., if a.hero() { 142. } else { 118. })),
        }
    }
    /// Another hand, another number.
    fn part(&mut self) {
        self.striker = None;
        self.floats.iter_mut().for_each(|f| f.who = None);
    }
    fn strikes(&mut self, who: Who) {
        self.part();
        self.loose(who);
        self.striker = Some(who);
        self.edge = 2;
        if let Some(at) = self.actor(who).map(|a| a.at) {
            self.from = at;
        }
    }
    /// A hunter lets go: its hexes flash and are gone.
    fn loose(&mut self, who: Who) {
        let Who::Unit(id) = who else { return };
        let col = if self.actor(who).is_some_and(|a| a.friend) { TEAL } else { CORAL };
        for m in self.marks.extract_if(.., |m| m.0 == id) {
            self.rings.extend(m.1.iter().map(|&h| Ring { at: spot(h), col, size: HEX.x * 1.25, age: 0. }));
        }
        if let Some(a) = self.actor(who) {
            a.winding = false;
        }
    }
    /// Starts one event and says how long the next one waits.
    fn begin(&mut self, e: Event, f: &Fight) -> f32 {
        let middle = vec2(0., -46.);
        match e {
            Event::Walk(who, path) => {
                let n = path.len() - 1;
                if let Some(a) = self.actor(who) {
                    a.hex = path[n];
                    a.travel(path[1..].iter().map(|&h| spot(h)), 0.15, WALK);
                }
                0.08
            }
            Event::Leap(who, from, to) => {
                let d = 0.2 + 0.035 * from.dist(to) as f32;
                let tossed = std::mem::take(&mut self.tossed) && who != Who::Hero;
                if self.night {
                    self.loose(who);
                }
                if let Some(a) = self.actor(who) {
                    a.hex = to;
                    a.travel([spot(to)], d, 75.);
                    a.act(&[(0., if tossed { Pose::Hurt } else { Pose::Leap }), (d, Pose::Rest)]);
                    a.spring = 2.4;
                }
                if !self.night {
                    self.mark(f);
                }
                self.cue("swish", 0.4, 0.75);
                self.puff(fx::DUST, spot(from) + vec2(0., 10.), (50., 105.), 0.5, 0., 0.25);
                d
            }
            Event::Shove(who, from, to, crash) => {
                let was = self.actor(who).map_or(spot(from), |a| a.at);
                let dir = if from == to { was - self.from } else { spot(to) - spot(from) }.normalize_or_zero();
                let stopped = matches!(crash, Crash::Solid | Crash::Body);
                if let Some(a) = self.actor(who) {
                    let face = a.look;
                    a.hex = to;
                    (a.goal, a.lunge) = (Vec2::ZERO, Vec2::ZERO);
                    a.reach.clear();
                    a.travel([spot(to) + if stopped { dir * 40. } else { Vec2::ZERO }], 0.045 + 0.045 * from.dist(to) as f32, 6.);
                    a.look = face;
                    a.act(&[(0., Pose::Hurt), (0.26, Pose::Rest)]);
                }
                if !self.swept() { self.cue("kay", 0.3, 1.) }
                self.puff(fx::DUST, was + vec2(0., 16.), (50., 105.), 0.5, 0., 0.26);
                if !self.night {
                    self.mark(f);
                } else if let Who::Unit(id) = who {
                    // Its blow comes along. The rules show where once the night is over.
                    self.marks.retain(|m| m.0 != id);
                }
                match crash {
                    Crash::Solid | Crash::Body | Crash::Water => self.slam = Some(Slam { who, kind: crash, to: spot(to), dir }),
                    Crash::Pit => {
                        self.puff(fx::SMOKE, spot(to) - vec2(0., 30.), (70., 170.), 1., 0., 0.6);
                        self.burst(spot(to), 14, 170., &[0x2a3b4a, 0x6d8aa0], 500.);
                        self.cue("pit", 0.6, 1.);
                        // It hangs on to the edge.
                        if let Who::Unit(id) = who
                            && let Some(edge) = f.unit(id).map(|u| u.at)
                            && let Some(a) = self.actor(who)
                        {
                            a.path.push_back(spot(edge));
                            a.hex = edge;
                        }
                    }
                    Crash::None if self.swept() => return 0.,
                    Crash::None => {}
                }
                0.05
            }
            Event::Strike(who, from, at) => {
                self.strikes(who);
                let ranged = from.dist(at) > 1;
                self.swing(who, at, if ranged { Some(Shot::Dust) } else { None }, 0.15)
            }
            Event::Cast(who, s, _, at) => {
                let target = spot(at);
                self.strikes(who);
                if let Who::Unit(id) = who { self.cry(id, Mood::Call, 0.35) }
                match s {
                    Skill::Shoot => self.swing(who, at, Some(Shot::Arrow), 0.2),
                    Skill::Moonfire => {
                        self.cue("buyu", 0.4, 1.);
                        let t = self.swing(who, at, Some(Shot::Moon), 0.22);
                        self.puffs.push(Puff { cell: fx::MOON, at: target + middle, size: (110., 300.), flat: 0.85, angle: 0., age: -t, life: 0.34, under: false });
                        t
                    }
                    Skill::Dust => {
                        self.cue("dust", 0.4, 1.);
                        self.swing(who, at, Some(Shot::Dust), 0.18)
                    }
                    Skill::Tongue => self.swing(who, at, Some(Shot::Tongue), 0.12),
                    Skill::Heave => {
                        self.tossed = true;
                        self.swing(who, at, None, 0.2)
                    }
                    Skill::Hammer => self.swing(who, at, None, 0.17),
                    Skill::Blaze => {
                        self.cue("blaze", 0.5, 1.);
                        self.swing(who, at, None, 0.16)
                    }
                    Skill::Quake => {
                        if let Some(a) = self.actor(who) {
                            a.act(&[(0., Pose::Wind), (0.16, Pose::Hit), (0.5, Pose::Rest)]);
                            a.travel([spot(at)], 0.24, 58.);
                        }
                        self.edge = 0;
                        self.shake = 1.2;
                        self.puffs.push(Puff { cell: fx::CRACK, at: target + vec2(0., 8.), size: (240., 330.), flat: 0.8, angle: 0., age: -0.24, life: 0.8, under: true });
                        for i in 0..6 {
                            let d = Vec2::from_angle(i as f32 * 1.047) * vec2(126., 73.);
                            self.puffs.push(Puff { cell: fx::DUST, at: target + d, size: (60., 135.), flat: 0.6, angle: 0., age: -0.24 - 0.012 * i as f32, life: 0.4, under: false });
                        }
                        self.cue("sars", 0.7, 0.9);
                        self.cue("slam", 0.6, 0.7);
                        0.25
                    }
                    Skill::Switch => {
                        self.cue("buyu", 0.4, 1.);
                        self.tossed = true;
                        for p in [target, self.hero.at] {
                            self.rings.push(Ring { at: p, col: 0xb796ff, size: 170., age: 0. });
                            self.burst(p + middle, 9, 150., &[0xc9b0ff, 0xf4e6ff], -60.);
                        }
                        0.06
                    }
                    _ => self.swing(who, at, None, 0.04),
                }
            }
            Event::Mark(id, hexes) => {
                // It shows once the hunter has arrived.
                let mut late = 0.;
                if let Some(a) = self.actor(Who::Unit(id)) {
                    a.winding = true;
                    a.eye = hexes.first().map(|&h| spot(h));
                    late = (a.path.len() as f32 - a.k.min(1.)).max(0.) * a.leg;
                }
                self.marks.push((id, hexes, -late));
                self.cue("latch", 0.22, 1.);
                0.
            }
            Event::Eat(id, h, grew) => {
                self.hares.retain(|&o| o != h);
                let fur = spot(h);
                self.shed(fur, vec2(0., -1.), fx::FUR, 5, 200., 15.);
                self.burst(fur - vec2(0., 20.), 12, 150., &[BONE, WHITE, 0xcfe0ff], -60.);
                self.part();
                let Some(a) = self.actor(Who::Unit(id)) else { return 0. };
                let (at, old) = (a.at, a.hunter.clone());
                if let Some(h) = &mut a.hunter {
                    h.fed = (h.fed + 1).min(2);
                }
                a.hp = a.max_hp;
                if !grew {
                    self.say(at - vec2(0., 118.), "Heals", BONE, 26.);
                    self.cue("eat", 0.5, 1.);
                    return 0.35;
                }
                // The one moment everybody waits for.
                self.meal = Some((id, old, 0.));
                self.close_in(at, 1.09, MEAL - 0.15);
                // The bloom of the sound lies 0.9 s in.
                self.cue("evolve", 0.75, 0.9 / BLOOM);
                self.cry(id, Mood::Call, 0.35);
                for o in self.units.iter_mut().filter(|o| o.gone.is_none() && !o.down() && o.id() != id) {
                    o.glance(at, MEAL);
                }
                self.hero.glance(at, MEAL);
                MEAL
            }
            Event::Bare(id) => {
                self.bare = Some(id);
                if let Some(a) = self.actor(Who::Unit(id)) {
                    a.open = false;
                }
                0.
            }
            Event::Crack(id) => {
                if let Some(a) = self.actor(Who::Unit(id)).filter(|a| !a.open) {
                    (a.open, a.opened) = (true, 0.);
                    let at = a.at;
                    self.puff(fx::CRACK, at + vec2(0., 14.), (70., 150.), 0.5, 0.6, 0.5);
                    self.cue("shell", 0.25, 0.8);
                }
                0.
            }
            Event::Hurt(who, n) => {
                let p = self.head(who, f);
                let bare = self.bare.take().is_some_and(|id| who == Who::Unit(id));
                // A blow, the shove it gives and everybody it hits are one moment.
                let one = match self.queue.front() {
                    Some(Event::Shove(..)) => true,
                    Some(Event::Hurt(w, ..)) => *w != who,
                    Some(Event::Kneel(_) | Event::Daze(_) | Event::Bare(_) | Event::Crack(_)) => true,
                    _ => false,
                };
                if who == Who::Fire {
                    self.fire = (self.fire - n).max(0);
                    self.say(p, format!("-{n}"), CORAL, 38.);
                    self.burst(p + vec2(0., 60.), 8, 150., &[0xffb04a, 0xff7a3c], -120.);
                    self.cue("thud", 0.5, 0.9);
                    self.cue("spark", 0.4, 1.);
                    return if one { 0. } else { 0.1 };
                }
                let hero = who == Who::Hero;
                let from = self.striker.is_some().then_some(self.from);
                let own = self.night && !hero && matches!(self.striker, Some(Who::Unit(_))) && self.striker != Some(who);
                let mut hit = None;
                if let Some(a) = self.actor(who) {
                    let dir = from.map_or(vec2(0., -0.3), |f| (a.at - f).normalize_or_zero());
                    a.hp = (a.hp - n).max(0);
                    a.flash = if n > 0 { 1. } else { 0.5 };
                    a.flash_col = if n > 0 { WHITE } else { TEAL };
                    if n > 0 {
                        a.sting = 1.;
                        a.spring = -2.4;
                        if a.path.is_empty() {
                            // Knocked back, and home again.
                            a.lunge = dir * (12. + n.min(12) as f32);
                            (a.goal, a.pace) = (a.lunge, 1.);
                            a.lean(&[(0.05, Vec2::ZERO, 10.)]);
                        }
                        if !a.down() {
                            a.act(&[(0., Pose::Hurt), (0.24, Pose::Rest)]);
                        }
                    }
                    hit = Some((a.at, dir, a.hunter.as_ref().map(|h| stuff(h.body))));
                }
                if n == 0 {
                    self.say(p, "Blocked", TEAL, 24.);
                    self.cue("shell", 0.4, 1.3);
                }
                if let Some((at, dir, body)) = hit.filter(|_| n > 0) {
                    let hard = n.min(14) as f32;
                    self.chain += own as usize;
                    self.count(who, n, p, if hero { CORAL } else if bare { GOLD } else if own { EMBERS } else { BONE }, if own { self.chain } else { 0 });
                    if bare {
                        // The ring bursts: this is what the crack was for.
                        self.floats.last_mut().unwrap().px *= 1.4;
                        self.rings.push(Ring { at, col: GOLD, size: 300., age: 0. });
                        self.burst(at + vec2(0., 10.), 16, 260., &[GOLD, 0xfff0c0], 300.);
                        self.cue("slam", 0.6, 1.35);
                        self.stop = self.stop.max(0.11);
                    }
                    let touch = at + middle - dir * 26.;
                    if self.edge > 0 && from.is_some() {
                        self.puff(fx::STAR, touch, (50. + 3. * hard, 95. + 8. * hard), 1., n as f32, 0.12);
                    }
                    if self.edge == 2 && from.is_some_and(|f| f.distance(at) < 190.) {
                        self.puff(fx::ARC, touch + dir * 18., (120. + 4. * hard, 170. + 5. * hard), 1., dir.to_angle(), 0.15);
                    }
                    self.cue("thud", (0.42 + hard * 0.03).min(0.8), if hero { 0.8 } else { 1.15 - hard * 0.025 });
                    if let Some((cell, sound, _)) = body {
                        self.shed(at, dir, cell, 3 + n.min(9) as usize / 2, 230. + 12. * hard, 19.);
                        self.cue(sound, 0.42, 1.);
                        // A scratch it bears. One that goes down is heard when it kneels.
                        if let Who::Unit(id) = who && self.actor(who).is_some_and(|a| a.hp > 0 && n * 4 >= a.max_hp) { self.cry(id, Mood::Hurt, 0.32) }
                    } else {
                        self.burst(at + middle, 9 + n.min(9) as usize, 240., &[CORAL, 0xffd2b8], 420.);
                    }
                    if own {
                        // The good answer: every blow of the pack on the pack climbs one note.
                        let step = (self.chain - 1).min(5);
                        self.sounds.push(("turned", 0.5, LADDER[step]));
                        self.rings.push(Ring { at, col: EMBERS, size: 230. + 40. * step as f32, age: 0. });
                    }
                    self.kick(dir, if hero { 7. + hard * 0.7 } else { 2.5 + hard * 0.6 });
                    self.stop = self.stop.max((0.04_f32 + hard * 0.006).min(0.13));
                }
                // The freeze is paid for out of the pause after it: a hard blow costs no more time than a soft one.
                if one { 0. } else { (0.145 - self.stop.max(0.)).clamp(0.03, 0.09) }
            }
            Event::Heal(n) => {
                let p = self.head(Who::Hero, f);
                self.say(p, format!("+{n}"), 0xa7e58a, 32.);
                0.1
            }
            Event::Poison(who) => {
                self.part();
                let p = self.head(who, f);
                self.say(p + vec2(0., 20.), "Venom", 0xb9e45a, 22.);
                0.08
            }
            Event::Drain(n) => {
                let p = self.head(Who::Hero, f);
                self.say(p, format!("-{n} AP next turn"), 0xcdb0ff, 23.);
                0.18
            }
            Event::Daze(id) => {
                if let Some(a) = self.actor(Who::Unit(id)) {
                    a.dazed = true;
                    a.winding = false;
                }
                self.marks.retain(|m| m.0 != id);
                let p = self.head(Who::Unit(id), f);
                self.say(p, "Stunned", 0xcdb0ff, 24.);
                0.1
            }
            Event::Wake(id) => {
                if let Some(a) = self.actor(Who::Unit(id)) {
                    a.dazed = false;
                    a.spring = 2.;
                }
                0.16
            }
            Event::Kneel(id) => {
                if let Some(a) = self.actor(Who::Unit(id)) {
                    a.hp = 0;
                    a.winding = false;
                    a.act(&[(0., Pose::Hurt), (0.1, Pose::Down)]);
                    a.spring = -2.4;
                }
                self.marks.retain(|m| m.0 != id);
                self.cue("dus", 0.5, 1.);
                let at = self.actor(Who::Unit(id)).map_or(Vec2::ZERO, |a| a.at);
                self.puff(fx::DUST, at + vec2(0., 10.), (90., 190.), 0.5, 0., 0.45);
                self.startle(id);
                self.close_in(at, 1.045, 0.3);
                self.stop = self.stop.max(0.13);
                0.24
            }
            // The one moment everything stops for: it jumps between you and the blow.
            Event::Shield(id, by) => {
                let me = self.hero.at;
                let foe = self.actor(Who::Unit(by)).map_or(me, |a| a.at);
                let to = me + (foe - me).normalize_or(vec2(1., 0.)) * 62.;
                if let Some(a) = self.actor(Who::Unit(id)) {
                    a.travel([to], 0.2, 90.);
                    a.toward(foe);
                    a.act(&[(0., Pose::Leap), (0.22, Pose::Hurt)]);
                    (a.flash, a.flash_col) = (1., GOLD);
                }
                self.rings.push(Ring { at: me, col: GOLD, size: 420., age: 0. });
                self.burst(to - vec2(0., 60.), 26, 320., &[GOLD, BONE, WHITE], 420.);
                // The board holds its breath while you see who it is.
                if let (Some(a), Some(b)) = (self.units.iter().find(|a| a.id() == id), self.units.iter().find(|a| a.id() == by)) {
                    self.brave = Some((Actor { hp: a.max_hp, ..a.clone() }, b.clone(), 0.));
                    self.stop = BRAVE - 0.15;
                }
                self.cue("short-bell", 0.6, 0.8);
                0.75
            }
            Event::Fell(id) => {
                let p = self.head(Who::Unit(id), f);
                if let Some(a) = self.actor(Who::Unit(id)) {
                    a.hp = 1;
                    a.gone = Some((false, 0.));
                    a.look = -1.;
                    let away = a.at - vec2(420., 0.);
                    a.travel([away], 0.8, 20.);
                    a.act(&[(0., Pose::Hurt)]);
                }
                self.marks.retain(|m| m.0 != id);
                self.say(p, "Limps home", BONE, 24.);
                self.cue("dus", 0.4, 1.);
                0.5
            }
            Event::Break(h) => {
                if let Some(l) = f.board.sites.iter().position(|&s| s == h).and_then(|i| self.lit.get_mut(i)) {
                    *l = true;
                }
                self.rings.push(Ring { at: spot(h), col: GOLD, size: 300., age: 0. });
                self.burst(spot(h) - vec2(0., 50.), 30, 280., &[0xd9cdb2, 0x9b8c74, GOLD], 520.);
                self.shake = self.shake.max(1.);
                self.cue("stone", 0.7, 1.);
                self.cue("short-bell", 0.4, 1.);
                0.3
            }
            Event::Free(id, h) => {
                self.carrying = true;
                if let Some(u) = f.unit(id) {
                    let mut a = Actor::new(Who::Unit(id), Some(u.hunter.clone()), h, u.hp, u.max_hp);
                    (a.friend, a.look, a.at) = (true, 1., self.hero.at);
                    a.travel([spot(h)], 0.32, 60.);
                    self.units.push(a);
                }
                self.rings.push(Ring { at: self.hero.at, col: BONE, size: 300., age: 0. });
                let at = self.hero.at + middle;
                self.burst(at, 18, 170., &[BONE, GOLD], -40.);
                self.cue("cage", 0.5, 1.);
                self.cue("yeni", 0.4, 1.);
                self.cry(id, Mood::Happy, 0.45);
                0.35
            }
            Event::Burn(hexes) => {
                for h in hexes {
                    self.burst(spot(h), 7, 130., &[0xffb04a, 0xff7a3c, 0xffe2a0], -190.);
                    if !self.flames.contains(&h) {
                        self.flames.push(h);
                    }
                }
                self.cue("burn", 0.5, 1.);
                0.12
            }
            Event::Burst(hexes) => {
                self.spouts.clear();
                for h in hexes {
                    self.puff(fx::CROWN, spot(h) - vec2(0., 34.), (90., 170.), 1.1, 0., 0.4);
                    self.shed(spot(h), vec2(0., -1.), fx::DROP, 4, 380., 16.);
                }
                self.part();
                self.kick(vec2(0., -1.), 6.);
                self.cue("spring", 0.6, 1.);
                0.24
            }
            Event::Swallow(n) => {
                self.part();
                self.swallowed = n;
                self.cue("gece", 0.4, 1.);
                0.35
            }
            Event::Finished(id, xp) => {
                if let Some(a) = self.actor(Who::Unit(id)) {
                    a.gone = Some((true, 9.));
                    self.sentence = Some((a.clone(), true, 0., format!("+{xp} XP")));
                }
                self.xp += xp;
                self.cue("ruh", 0.5, 1.);
                0.5
            }
            Event::Spared(id, got) => {
                let hart = self.actor(Who::Unit(id)).is_some_and(|a| a.hunter.as_ref().is_some_and(|h| h.body == Body::Hart));
                self.learnt = got.map(|k| (k.skill, -0.45));
                let word = match got {
                    Some(k) => format!("You learn {}", k.skill.name()),
                    None => if hart { "Free" } else { "Gone, for now" }.into(),
                };
                if let Some(a) = self.actor(Who::Unit(id)) {
                    a.hp = 1;
                    a.gone = Some((false, 9.));
                    self.sentence = Some((a.clone(), false, 0., word));
                }
                self.cue(if hart { "long-bell" } else { "spare" }, 0.45, 1.);
                self.cry(id, Mood::Happy, 0.4);
                0.5
            }
            Event::Loot(h) => {
                self.chests.retain(|&o| o != h);
                self.opened.push(h);
                self.rings.push(Ring { at: spot(h), col: GOLD, size: 260., age: 0. });
                self.burst(spot(h) - vec2(0., 40.), 26, 210., &[GOLD, 0xffa33c, BONE], 320.);
                self.say(spot(h) - vec2(0., 96.), "In your sack", GOLD, 25.);
                self.cue("chest", 0.6, 1.);
                0.12
            }
            Event::Tool(t, h) => {
                let col = [0xa7e58a, 0x9fd8ff, 0xcdb0ff, 0xff8a3c, BONE, GOLD][t as usize];
                self.rings.push(Ring { at: spot(h), col, size: 300., age: 0. });
                self.burst(spot(h) - vec2(0., 40.), 22, 190., &[col, BONE], if t == Tool::Smoke { -120. } else { 120. });
                self.cue(["bite", "mote", "smoke", "flask", "fur", "pour"][t as usize], 0.55, 1.);
                0.18
            }
            Event::Lamp(h, on) => {
                if let Some(i) = f.board.sites.iter().position(|&s| s == h)
                    && let Some(l) = self.lit.get_mut(i)
                {
                    *l = on;
                }
                let col = if on { GOLD } else { 0x6d8aa0 };
                self.rings.push(Ring { at: spot(h), col, size: 260., age: 0. });
                self.burst(spot(h) - vec2(0., 70.), 14, 140., &[col, BONE], -40.);
                self.cue(if on { "lamp" } else { "snuff" }, 0.5, 1.);
                0.24
            }
            Event::Lift(h) => {
                self.carrying = true;
                self.rings.push(Ring { at: spot(h), col: GOLD, size: 280., age: 0. });
                self.burst(spot(h) + middle, 20, 170., &[GOLD, 0xfff2c0], -50.);
                self.cue("yeni", 0.4, 1.);
                0.3
            }
            Event::Relic(r) => {
                self.pulse = Some((r, 0.));
                let p = self.head(Who::Hero, f);
                self.say(p - vec2(0., 26.), r.name(), GOLD, 22.);
                0.
            }
            Event::Dark(n) => {
                self.part();
                let p = self.head(Who::Hero, f);
                self.say(p - vec2(0., 28.), format!("The dark: {n}"), 0x9fb6ff, 24.);
                self.cue("gece", 0.4, 1.);
                0.2
            }
            Event::Turn(n) => {
                self.turn = n;
                self.set_stage(f);
                self.tally(f);
                self.since = 0.;
                self.cue("dawn", 0.3, 1.);
                0.
            }
            Event::Over(o) => {
                self.over = Some((o, 0.));
                match o {
                    Outcome::Goal => {
                        self.cue(if matches!(f.board.goal, Goal::Elder | Goal::Hart) { "triumph" } else { "zafer" }, 0.5, 1.);
                        for id in self.units.iter().filter(|u| u.friend).map(Actor::id).collect::<Vec<_>>() { self.cry(id, Mood::Happy, 0.4) }
                        let p = self.hero.at;
                        self.close_in(p, 1.07, 1.2);
                        self.hero.act(&[(0., Pose::Leap), (0.3, Pose::Rest)]);
                        self.hero.hop(34.);
                        self.puff(fx::WHIRL, p, (180., 620.), 1., 0., 0.8);
                        self.burst(p + middle, 34, 320., &[GOLD, BONE, 0xffb04a], -40.);
                    }
                    Outcome::Dead => {
                        self.hero.hp = 0;
                        self.cue("dus", 0.5, 0.9);
                        self.cue("fall", 0.55, 1.);
                    }
                    Outcome::Failed => self.cue("dus", 0.5, 1.),
                }
                0.5
            }
            e => self.begin_scene(e, f),
        }
    }
    /// Wind up, strike, and hand over at the moment of impact.
    fn swing(&mut self, who: Who, at: Hex, shot: Option<Shot>, wind: f32) -> f32 {
        let to = spot(at);
        let Some(a) = self.actor(who) else { return 0. };
        let from = a.at;
        a.toward(to);
        a.glance.1 = 0.;
        let dir = (to - from).normalize_or_zero();
        // You have watched the bow being drawn while you aimed.
        let wind = if std::mem::take(&mut a.aiming) && a.pose == Pose::Wind { 0.035 } else { wind * 0.62 };
        a.act(&[(0., Pose::Wind), (wind, Pose::Hit), (0.24, Pose::Rest)]);
        a.spring = -1.2;
        let far = from.distance(to);
        match shot {
            Some(kind) => {
                a.lean(&[(0., -dir * 7., 24.), (wind, -dir * 17., 60.), (0.07, Vec2::ZERO, 12.)]);
                self.edge = (kind == Shot::Arrow) as u8;
                let fly = if kind == Shot::Tongue { 0.26 } else { 0.03 + far / 3400. };
                let hand = from + vec2((to.x - from.x).signum() * 34., -72.);
                self.bolts.push(Bolt { kind, from: hand, to: to - vec2(0., 52.), age: -wind, life: fly });
                match kind {
                    Shot::Arrow => self.cue("ok", 0.55, 1.),
                    Shot::Tongue => self.cue("slurp", 0.45, 1.),
                    _ => {}
                }
                wind + if kind == Shot::Tongue { 0.12 } else { fly }
            }
            None => {
                // Back first, then in: the body is at its farthest when the blow lands.
                a.lean(&[(0., -dir * 20., 26.), (wind, dir * (far * 0.5).min(64.), 75.), (0.13, Vec2::ZERO, 11.)]);
                self.cue("swish", 0.45, 1.);
                wind + 0.035
            }
        }
    }
}
impl Actor {
    pub fn id(&self) -> u32 {
        if let Who::Unit(id) = self.who { id } else { u32::MAX - 1 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_hex_answers_to_its_own_centre() {
        for h in Hex::all() {
            assert_eq!(hex_at(spot(h)), Some(h));
        }
        assert_eq!(hex_at(vec2(800., 60.)), None);
    }
    /// Plays a whole descent through the picture: it must always settle on what the rules say.
    #[test]
    fn the_picture_ends_where_the_rules_do() {
        for seed in 0..40 {
            // From the second valley on there are other goals, other ground and a beast of your own.
            let mut run = Run::set_out(Class::Boran, seed, vec![], (seed % 2 == 0).then_some((Body::Newt, Some(Gift::Wings))), 0);
            run.hero.max_hp = 300;
            for _ in 0..seed % 8 {
                if let Stage::Fight(f) = &mut run.stage {
                    f.over = Some(Outcome::Goal);
                }
                run.leave();
                while run.fight().is_none() {
                    match run.stage.clone() {
                        Stage::Boon(_) => run.choose_boon(0),
                        Stage::Relic(_) => run.choose_relic(0),
                        Stage::Home => run.depart(seed as usize % run.home.trips.len()),
                        Stage::Map(_) => {
                            run.force(SCENES[seed as usize % 7]);
                            run.go(run.trip.as_ref().unwrap().ahead()[0])
                        }
                        Stage::Meet(_) => run.choose_meet(None),
                        Stage::Fire => run.choose_fire(0),
                        Stage::Tale(t) => run.choose_tale(!t.open(&run, 0) as usize),
                        _ => run.proceed(),
                    }
                }
            }
            if let Stage::Fight(f) = &mut run.stage {
                f.hero.tools = vec![TOOLS[seed as usize % 6], TOOLS[(seed as usize + 1) % 6]];
                // Every eighth is an Elder with half its blood gone.
                if seed % 8 == 0 {
                    f.board.goal = Goal::Elder;
                    let u = f.units.iter_mut().find(|u| u.crowned).unwrap();
                    (u.hunter.body, u.max_hp, u.hp) = (BODIES[seed as usize / 8], 80, 40);
                }
            }
            let mut show = Show::new(run.fight().unwrap());
            let mut dice = Dice(seed);
            for _ in 0..220 {
                let f = run.fight().unwrap().clone();
                if f.over.is_some() {
                    break;
                }
                let mut acts: Vec<Act> = f.reach().into_iter().map(|r| Act::Walk(r.0)).collect();
                for i in (0..f.skills().len()).filter(|&i| f.ready(i)) {
                    acts.extend(f.targets(i).into_iter().map(|t| Act::Use(i, t)));
                }
                acts.push(Act::End);
                for u in f.units.iter().filter(|u| u.friend) {
                    acts.extend(f.sends(u.id()).into_iter().map(|h| Act::Send(u.id(), h)));
                }
                for i in 0..f.hero.tools.len() { acts.extend(f.throws(i).into_iter().map(|h| Act::Tool(i, h))) }
                if !f.kneeling.is_empty() {
                    acts = vec![Act::Finish, Act::Spare(0)];
                }
                let act = acts[dice.pick(acts.len())];
                let events = run.act(act).unwrap();
                let f = run.fight().unwrap();
                show.play(events, act == Act::End, f);
                let mut n = 0;
                while show.busy() {
                    show.update(1. / 60., f);
                    n += 1;
                    assert!(n < 3600, "playback hangs");
                }
                assert_eq!((show.hero.hex, show.hero.hp, show.hero.at), (f.at, f.hero.hp, spot(f.at)));
                assert_eq!((&show.lit, show.spouts.len(), show.flames.len()), (&f.lit, f.spouts.len(), f.flames.len()));
                assert_eq!((&show.hares, &show.chests), (&f.hares, &f.chests));
                assert_eq!((&show.stage.tiles, show.stage.play.as_ref().map(|p| (&p.hexes, p.awake, p.dir))), (&f.board.tiles, f.play.as_ref().map(|p| (&p.hexes, p.awake, p.dir))));
                assert_eq!((show.ap, show.xp, show.marks.len()), (f.ap, f.hero.xp, f.units.iter().filter(|u| u.blow.is_some()).count()));
                for u in &f.units {
                    let a = show.units.iter().find(|a| a.id() == u.id()).unwrap();
                    assert_eq!((a.hex, a.hp, a.dazed, a.winding, a.open), (u.at, u.hp, u.dazed, u.blow.is_some(), u.open()));
                    assert_eq!(a.hunter.as_ref().unwrap().stage(), u.hunter.stage());
                }
            }
        }
    }
}
