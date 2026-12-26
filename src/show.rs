//! What the eye sees of a fight. The rules have already moved on; this plays their events back in order.
use crate::{kit::*, paint::*, sound::{Mood, voice}};
use nights_rules::{Event, *};
use std::collections::VecDeque;

pub mod scene;
use scene::Staged;
pub const HEX: Vec2 = vec2(166., 127.);
/// Centre of a hex on the page.
pub fn spot(h: Hex) -> Vec2 {
    vec2(800. + (h.0 as f32 - 3.75 + (h.1 & 1) as f32 * 0.5) * HEX.x, 246. + h.1 as f32 * HEX.y * 0.75)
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
const BACK: f32 = 0.82;
const FRONT: f32 = 1.10;
const REAR_ROW: f32 = 398.;
const FRONT_ROW: f32 = 716.;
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
    /// Where its next blow will go.
    eye: Option<Vec2>,
    /// Dead (true) or on its way home (false), and for how long.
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
            stretch: 0., spring: 0., dazed: false, winding: false, crowned: false, friend: false, eye: None, gone: None,
        }
    }
    pub fn hero(&self) -> bool {
        self.who == Who::Hero
    }
    pub fn down(&self) -> bool {
        self.hp <= 0
    }
    /// Elders and the Hart.
    pub fn heavy(&self) -> bool {
        self.crowned && self.hunter.as_ref().is_some_and(|h| h.stage() == 2 || h.body == Body::Hart)
    }
    /// How high the head is over the feet.
    fn tall(&self) -> f32 {
        self.hunter.as_ref().map_or(188., |h| [98., 116., 134., 122., 104., 96., 300.][h.body as usize] * (1. + 0.17 * h.stage() as f32) * if self.crowned { 1.2 } else { 1. })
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

/// Seconds a word stays across the valley.
pub const WORD: f32 = 2.6;
/// What beasts lose to each other. Good news, so it is not coral.
const KIN: u32 = 0xffb35c;
/// The small bounce of a step. Leaps go higher, shoves lower.
const WALK: f32 = 9.;
const HOP: f32 = 0.24;
/// D F G A C D: the notes of the music, for a pack that turns on itself and for kills that follow each other.
const LADDER: [f32; 6] = [1., 1.189, 1.335, 1.498, 1.782, 2.];

/// A sound, how loud and how fast.
pub type Cue = (&'static str, f32, f32);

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

/// The camera goes in on something, stays and comes back.
struct Push {
    from: (Vec2, f32),
    to: (Vec2, f32),
    /// Seconds in, there, and since it began.
    rise: f32,
    hold: f32,
    age: f32,
}
/// Seconds the camera takes to come back.
const BACK_OUT: f32 = 0.3;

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
    /// Whose blow is landing, from where, and where the last one landed.
    striker: Option<Who>,
    from: Vec2,
    struck: Vec2,
    /// The big painting the next harm leaves, if it has none of its own.
    look: Option<u8>,
    /// How often the pack has hit itself tonight, and how many have died since your turn began.
    chain: usize,
    kills: usize,
    tempo: f32,
    /// The next harm to this one counts double.
    bare: Option<u32>,
    /// Whose marked hexes go out when its blow lands.
    spent: Option<u32>,
    /// Whoever has died here: where, how, and how long ago. The wood is watching.
    pub deaths: Vec<(Vec2, Way, f32)>,
    /// A blow that did nothing: to whom, which way, how long ago.
    pub wards: Vec<(u32, Way, f32)>,
    /// Kills that followed each other: how many, where the last one was, how long ago.
    pub streak: Option<(usize, Vec2, f32)>,
    /// Somebody who is yours from now on.
    pub hearts: Vec<(Vec2, f32)>,
    /// A word across the valley: what you came for is done.
    pub word: Option<(&'static str, f32)>,
    /// The setting that spares your eyes: the camera stands still.
    pub calm: bool,
    /// Camera: a spring for blows, and a push towards a place.
    pub cam: Vec2,
    cam_v: Vec2,
    pub zoom: f32,
    pub eye: Vec2,
    push: Push,
    /// 1 while the pack acts, up to 2 while a big blow holds the picture.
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
    pub block: i32,
    pub turn: i32,
    pub ap: i32,
    pub rest: Vec<i32>,
    pub xp: i32,
    /// The XP bar runs after the number, and how long ago it filled up.
    pub purse: f32,
    pub ripe: f32,
    /// A relic that has just done something.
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
            bolts: vec![], bits: vec![], rings: vec![], puffs: vec![], slam: None, jolt: (Vec2::ZERO, Vec2::ZERO, 9.), striker: None, from: Vec2::ZERO, struck: Vec2::ZERO, look: None, chain: 0, kills: 0, tempo: 1., bare: None, spent: None,
            deaths: f.dead.iter().map(|d| (Vec2::ZERO, d.1, 99.)).collect(), wards: vec![], streak: None, hearts: vec![], word: None, calm: false,
            cam: Vec2::ZERO, cam_v: Vec2::ZERO, zoom: 1., eye: vec2(800., 300.), push: Push { from: (Vec2::ZERO, 1.), to: (Vec2::ZERO, 1.), rise: 1., hold: 0., age: 9. }, dusk: 0., shake: 0., marks: vec![], night: false, tossed: false, lit: vec![], flames: vec![], spouts: vec![], block: 0, turn: 1, ap: 0, rest: vec![], xp: 0, purse: f.hero.xp as f32, ripe: 9., pulse: None,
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
            // Whoever goes home is not called back.
            if a.path.is_empty() && f.over != Some(Outcome::Failed) {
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
            a.dazed = u.dazed;
            a.winding = u.blow.is_some();
            (a.crowned, a.friend) = (u.crowned, u.friend);
        }
        // Nobody strikes any more once it is over.
        if f.over.is_none() { self.mark(f) } else { self.marks.clear() }
        (self.night, self.xp) = (false, f.hero.xp);
        self.tally(f);
        self.lit.clone_from(&f.lit);
        self.flames = f.flames.iter().map(|x| x.0).collect();
        self.spouts.clone_from(&f.spouts);
        self.stage.tiles.clone_from(&f.board.tiles);
        self.set_stage(f);
        (self.block, self.turn) = (f.block, f.turn);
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
            self.wait = 0.16;
        }
        // Long nights are told faster.
        let blows = events.iter().filter(|e| matches!(e, Event::Strike(..) | Event::Cast(..))).count();
        self.tempo = 1. + 0.1 * blows.saturating_sub(3).min(4) as f32;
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
    fn close_in(&mut self, at: Vec2, zoom: f32, rise: f32, hold: f32) {
        let p = &self.push;
        // A small blow does not end the look at a big one.
        if self.calm || p.to.1 > zoom + 0.01 && p.age < p.rise + p.hold { return }
        let to = (at - vec2(0., 60.), zoom);
        self.push = Push { from: (if self.zoom < 1.01 { to.0 } else { self.eye }, self.zoom), to, rise, hold, age: 0. };
    }
    /// The weight of a blow: a nudge, or a moment that everything stops for.
    fn weigh(&mut self, at: Vec2, big: bool) {
        // At night the next one is already waiting.
        let hold = if self.night { 0.2 } else { 0.35 };
        if big { self.close_in(at, 1.45, 0.09, 0.1 + hold) } else { self.close_in(at, 1.12, 0.08, 0.06) }
        self.stop = self.stop.max(if big && !self.calm { 0.1 } else { 0.05 });
    }
    fn held(&self) -> bool {
        self.push.to.1 > 1.3 && self.push.age < self.push.rise + self.push.hold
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
        // While the camera is close the cursor points at something else than it seems to.
        !self.queue.is_empty() || self.wait > 0. || self.zoom > 1.03 || self.travelling() || self.units.iter().any(|u| u.gone.is_some_and(|g| g.1 < 0.55))
    }
    fn travelling(&self) -> bool {
        self.hero.travelling() || self.units.iter().any(Actor::travelling)
    }
    fn actor(&mut self, who: Who) -> Option<&mut Actor> {
        match who {
            Who::Hero => Some(&mut self.hero),
            Who::Unit(id) => self.units.iter_mut().find(|u| u.id() == id),
        }
    }
    pub fn update(&mut self, dt: f32, f: &Fight) {
        if self.step(dt, f) { self.sync(f) }
    }
    /// True when everything has been told and the picture may be compared with the rules.
    fn step(&mut self, dt: f32, f: &Fight) -> bool {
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
        self.shake = (self.shake - dt * 2.6).max(0.);
        self.marks.iter_mut().for_each(|m| m.2 += slow);
        if let Some(l) = &mut self.pulse {
            l.1 += dt;
        }
        self.deaths.iter_mut().for_each(|d| d.2 += dt);
        self.wards.retain_mut(|w| { w.2 += dt; w.2 < 0.9 });
        if let Some(k) = &mut self.streak { k.2 += dt }
        self.streak = self.streak.filter(|k| k.2 < 1.3);
        self.hearts.retain_mut(|h| { h.1 += dt; h.1 < 1.4 });
        if let Some(w) = &mut self.word { w.1 += dt }
        self.word = self.word.filter(|w| w.1 < WORD);
        self.pulse = self.pulse.filter(|l| l.1 < 0.9);
        self.ripe += dt;
        let (old, need) = (self.purse, f.hero.need() as f32);
        self.purse += (self.xp as f32 - old).clamp(-99., dt * need * 0.7);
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
        if let Some(o) = &mut self.over {
            o.1 += dt;
        }
        !self.busy() && (was || self.units.len() != f.units.len())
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
        if self.calm { self.cam = Vec2::ZERO }
        let p = &mut self.push;
        p.age += dt;
        let k = 1. - (1. - (p.age / p.rise).min(1.)).powi(3);
        let back = 1. - span(p.age, p.rise + p.hold, BACK_OUT);
        // It never stands quite still while it is close.
        self.zoom = 1. + (p.from.1 + (p.to.1 - p.from.1) * k - 1.) * (1. + 0.05 * (p.age / (p.rise + p.hold)).min(1.)) * back;
        self.eye = p.from.0.lerp(p.to.0, k);
        let dark = (self.night && busy) as i32 as f32 + self.held() as i32 as f32;
        self.dusk += (dark - self.dusk) * (1. - (-dt * if dark > self.dusk { 24. } else { 9. }).exp());
        self.jolt.2 += dt;
        self.puffs.retain_mut(|p| {
            p.age += dt;
            p.age < p.life
        });
        if let Some(s) = self.slam.take() {
            if self.actor(s.who).is_some_and(|a| a.travelling()) { self.slam = Some(s) } else { self.hit_wall(s) }
        }
        let hero = self.hero.at;
        let mut steps = vec![];
        for a in self.units.iter_mut().chain([&mut self.hero]) {
            let voice = a.hunter.as_ref().map_or(1., |h| stuff(h.body).2);
            let heavy = a.heavy();
            if std::mem::take(&mut a.footfall) {
                steps.push((a.at, voice, heavy, false));
            }
            if std::mem::take(&mut a.landed) {
                steps.push((a.at, voice, heavy, true));
            }
        }
        for (at, voice, heavy, landing) in steps {
            if landing {
                self.cue("step", 0.5, 0.6 * voice.min(1.));
                self.puff(fx::DUST, at + vec2(0., 8.), (70., 130.), 0.5, 0., 0.28);
                self.kick(vec2(0., 1.), if heavy { 9. } else { 3. });
            } else if heavy {
                // The ground feels an old one walk.
                self.cue("slam", 0.22, 0.55);
                self.puff(fx::DUST, at + vec2(0., 14.), (60., 130.), 0.45, 0., 0.4);
                self.kick(vec2(0., 1.), 4.);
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
                // An old one does not hop. It shifts its weight.
                3 | 4 if a.heavy() => a.spring = 1.1,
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
        self.look = None;
        let Some(a) = self.actor(s.who) else { return };
        a.lunge = a.at - s.to;
        (a.goal, a.pace, a.at, a.last) = (a.lunge, 1., s.to, a.at);
        a.lean(&[(0.02, Vec2::ZERO, 11.)]);
        (a.stretch, a.spring) = (-0.16, -1.5);
        let touch = s.to + s.dir * 60.;
        match s.kind {
            Crash::Water => {
                self.puff(fx::CROWN, s.to - vec2(0., 14.), (150., 300.), 0.62, 0., 0.45);
                self.shed(s.to, vec2(0., -1.), fx::DROP, 12, 360., 20.);
                self.cue("plunge", 0.7, 1.);
                self.kick(vec2(0., 1.), 6.);
                self.weigh(s.to, false);
            }
            _ => {
                self.jolt = (s.to + s.dir * 126., s.dir, 0.);
                self.puff(fx::DUST, touch + vec2(0., 16.), (80., 180.), 0.55, 0., 0.36);
                self.mark_of(fx::SHOCK, touch, s.dir, if s.kind == Crash::Body { 330. } else { 270. });
                if s.kind == Crash::Solid {
                    self.shed(touch, -s.dir, fx::BARK, 6, 280., 17.);
                } else if let Some(o) = self.units.iter_mut().chain([&mut self.hero]).filter(|o| o.who != s.who && !o.down()).find(|o| o.at.distance(s.to + s.dir * 126.) < 70.) {
                    // Whoever was in the way feels it too.
                    o.lunge = s.dir * 34.;
                    (o.goal, o.pace) = (o.lunge, 1.);
                    o.lean(&[(0.06, Vec2::ZERO, 9.)]);
                }
                self.cue("slam", 0.8, if s.kind == Crash::Body { 0.85 } else { 1. });
                self.kick(s.dir, 11.);
                // One beast thrown into another is what you came for.
                self.weigh(touch, s.kind == Crash::Body);
            }
        }
    }
    /// The mark of a blow: one big painting for a blink, and its light on the ground.
    fn mark_of(&mut self, cell: u8, at: Vec2, dir: Vec2, size: f32) {
        let tilt = (self.roll() - 0.5) * 0.7;
        let angle = match cell {
            fx::SLASH => dir.to_angle() + std::f32::consts::PI,
            fx::PIERCE => dir.to_angle(),
            fx::GROUND => 0.,
            _ => tilt,
        };
        self.puff(cell, at - vec2(0., if cell == fx::GROUND { 0. } else { 50. }), (size * 0.6, size), 1., angle, 0.3);
    }
    pub fn puff(&mut self, cell: u8, at: Vec2, size: (f32, f32), flat: f32, angle: f32, life: f32) {
        self.puffs.push(Puff { cell, at, size, flat, angle, age: 0., life, under: matches!(cell, fx::CRACK | fx::GROUND) });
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
        let text = text.into();
        // Said twice is said once.
        if let Some(f) = self.floats.iter_mut().find(|f| f.who.is_none() && f.text == text && f.at.distance(at) < 160.) {
            f.age = 0.;
            return;
        }
        // Numbers that land on the same body push the older ones up, line by line.
        let mut y = at.y - px * 0.5;
        for f in self.floats.iter_mut().rev().filter(|f| (f.at.x - at.x).abs() < 70. && (f.at.y - at.y).abs() < 160.) {
            f.at.y = f.at.y.min(y - f.px * 0.6);
            y = f.at.y - f.px * 0.6;
        }
        self.floats.push(Float { who: None, at, text, col, px, age: 0. });
    }
    /// Harm to one body within a moment is one number that grows.
    fn count(&mut self, who: Who, n: i32, at: Vec2, col: u32) {
        let size = |n: i32| 42. + n.min(9) as f32 * 4.;
        if let Some(f) = self.floats.iter_mut().find(|f| f.age < 0.75 && f.who.is_some_and(|w| w.0 == who)) {
            let sum = f.who.unwrap().1 + n;
            (f.who, f.text, f.px, f.age, f.col, f.at) = (Some((who, sum)), format!("-{sum}"), size(sum), 0., col, at);
            return;
        }
        self.say(at, format!("-{n}"), col, size(n));
        self.floats.last_mut().unwrap().who = Some((who, n));
    }
    /// Where words about somebody stand: over the head, never on the face.
    fn head(&mut self, who: Who) -> Vec2 {
        self.actor(who).map_or(vec2(800., 450.), |a| a.at - vec2(0., a.tall() + 26.))
    }
    /// Another hand, another number.
    fn part(&mut self) {
        (self.striker, self.look) = (None, None);
        self.floats.iter_mut().for_each(|f| f.who = None);
    }
    fn strikes(&mut self, who: Who) {
        self.part();
        self.striker = Some(who);
        if let Some(a) = self.actor(who) {
            // You see who it is before you see what it does.
            (a.flash, a.flash_col) = (if a.hero() { 0. } else { 0.55 }, if a.friend { TEAL } else { CORAL });
            self.from = a.at;
        }
        if let Who::Unit(id) = who { self.spent = Some(id) }
    }
    /// A hunter lets go: its hexes flash and are gone.
    fn loose(&mut self, who: Who) {
        let Who::Unit(id) = who else { return };
        let col = if self.actor(who).is_some_and(|a| a.friend) { TEAL } else { CORAL };
        for m in self.marks.extract_if(.., |m| m.0 == id) {
            // Every ring is a lamp: many of them share the light.
            let col = blend(INK, col, (1.4 / (m.1.len() as f32).sqrt()).min(1.));
            self.rings.extend(m.1.iter().map(|&h| Ring { at: spot(h), col, size: HEX.x * 1.25, age: 0. }));
        }
        if let Some(a) = self.actor(who) {
            a.winding = false;
        }
    }
    /// Starts one event and says how long the next one waits.
    fn begin(&mut self, e: Event, f: &Fight) -> f32 {
        let middle = vec2(0., -46.);
        if let Some(id) = self.spent.take() { self.loose(Who::Unit(id)) }
        match e {
            Event::Walk(who, path) => {
                let n = path.len() - 1;
                if let Some(a) = self.actor(who) {
                    a.hex = path[n];
                    a.travel(path[1..].iter().map(|&h| spot(h)), if a.heavy() { 0.24 } else { 0.15 }, WALK);
                }
                0.08
            }
            Event::Leap(who, from, to) => {
                let d = 0.2 + 0.035 * from.dist(to) as f32;
                let tossed = std::mem::take(&mut self.tossed) && who != Who::Hero;
                if let Who::Unit(id) = who && self.night { self.spent = Some(id) }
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
                        self.puff(fx::SMOKE, spot(to) - vec2(0., 30.), (90., 240.), 1., 0., 0.6);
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
                self.look = Some(fx::BITE);
                self.swing(who, at, if from.dist(at) > 1 { Some(Shot::Dust) } else { None }, 0.15)
            }
            Event::Cast(who, s, _, at) => {
                let target = spot(at);
                self.strikes(who);
                if let Who::Unit(id) = who { self.cry(id, Mood::Call, 0.35) }
                self.look = Some(match s {
                    Skill::Shoot => fx::PIERCE,
                    Skill::Moonfire | Skill::Dust | Skill::Switch => fx::BLOOM,
                    Skill::Hammer | Skill::Heave | Skill::Charge | Skill::Tongue | Skill::Quake => fx::SHOCK,
                    Skill::Tumble | Skill::Pounce | Skill::Blaze => fx::SLASH,
                });
                match s {
                    Skill::Shoot => self.swing(who, at, Some(Shot::Arrow), 0.2),
                    Skill::Moonfire => {
                        self.cue("buyu", 0.4, 1.);
                        self.swing(who, at, Some(Shot::Moon), 0.22)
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
                        self.look = None;
                        self.shake = 1.2;
                        self.puffs.push(Puff { cell: fx::GROUND, at: target + vec2(0., 8.), size: (260., 440.), flat: 0.8, angle: 0., age: -0.24, life: 0.6, under: true });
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
            Event::Weak(id) => {
                self.bare = Some(id);
                0.
            }
            Event::Glance(id, way) => {
                let who = Who::Unit(id);
                let p = self.head(who);
                let from = self.from;
                if let Some(a) = self.actor(who) {
                    // It shakes it off.
                    (a.flash, a.flash_col) = (0.6, TEAL);
                    a.lunge = (a.at - from).normalize_or_zero() * 7.;
                    a.spring = 1.4;
                    self.wards.push((id, way, 0.));
                }
                self.say(p - vec2(0., 40.), match way { Way::Slam => "Too heavy", Way::Fire => "Fireproof", Way::Kin => "Out of reach", _ => "Immune" }, TEAL, 26.);
                self.cue("shell", 0.5, 0.8);
                self.cue("anvil", 0.22, 0.7);
                if self.night { 0.25 } else { 0.12 }
            }
            Event::Come(id, h) => {
                let edge = spot(h) + if h.0 > 5 { vec2(240., 0.) } else { vec2(60., if h.1 == 0 { -150. } else { 190. }) };
                let leaf = [fx::LEAF, fx::DROP, fx::ICE, fx::LEAF, fx::LEAF][f.board.place.min(4)];
                if let Some(u) = f.unit(id) {
                    let mut a = Actor::new(Who::Unit(id), Some(u.hunter.clone()), h, u.max_hp, u.max_hp);
                    a.at = edge;
                    // The wood moves first. Then it is there.
                    a.travel([edge, spot(h)], 0.2, 46.);
                    a.act(&[(0.2, Pose::Leap), (0.2, Pose::Call), (0.34, Pose::Rest)]);
                    self.units.push(a);
                }
                let (at, half) = (spot(h), edge.lerp(spot(h), 0.45));
                for a in self.units.iter_mut().filter(|a| a.id() != id).chain([&mut self.hero]) { a.glance(at, 0.9) }
                self.shed(half, spot(h) - edge, leaf, 14, 300., 26.);
                self.puff(fx::DUST, half, (90., 190.), 0.5, 0., 0.4);
                self.cue("swish", 0.5, 0.55);
                self.cue("leave", 0.4, 1.);
                self.cry(id, Mood::Call, 0.45);
                0.3
            }
            Event::Pop(h) => {
                let at = spot(h);
                self.part();
                self.puff(fx::VENOM, at - vec2(0., 30.), (160., 520.), 0.75, 0., 0.55);
                self.shed(at, vec2(0., -1.), fx::DROP, 12, 420., 22.);
                self.burst(at - vec2(0., 30.), 34, 380., &[0xb9e45a, 0x7fae3a, 0xe6ff9a], 260.);
                self.rings.push(Ring { at, col: 0xb9e45a, size: 300., age: 0. });
                self.cue("slime", 0.8, 0.8);
                self.cue("plunge", 0.4, 0.7);
                self.shake = self.shake.max(0.8);
                self.from = at;
                0.12
            }
            Event::Hurt(who, n) => {
                // Over the white heart of the mark as well.
                let p = self.actor(who).map_or(Vec2::ZERO, |a| a.at - vec2(0., (a.tall() + 26.).max(168.)));
                let bare = self.bare.take().is_some_and(|id| who == Who::Unit(id));
                // A blow, the shove it gives and everybody it hits are one moment.
                let (one, dies) = match self.queue.front() {
                    Some(Event::Shove(..)) => (true, false),
                    Some(Event::Hurt(w, ..)) => (*w != who, false),
                    Some(Event::Die(id, ..)) => (true, who == Who::Unit(*id)),
                    Some(Event::Daze(_) | Event::Weak(_) | Event::Glance(..)) => (true, false),
                    _ => (false, false),
                };
                let hero = who == Who::Hero;
                if self.striker.is_none() && let Some(h) = self.actor(who).map(|a| a.hex) && self.flames.contains(&h) {
                    self.burst(spot(h), 18, 200., &[0xffb04a, 0xff7a3c, 0xffe2a0], -240.);
                    self.cue("burn", 0.4, 1.2);
                }
                // Whoever is hurt by its own blow ran into the spines of the one it hit.
                let spines = self.striker == Some(who);
                let from = self.striker.is_some().then_some(if spines { self.struck } else { self.from });
                let own = self.night && !hero && !spines && matches!(self.striker, Some(Who::Unit(_)));
                let look = if spines { Some(fx::PIERCE) } else { self.look };
                let Some(a) = self.actor(who) else { return 0. };
                a.hp = (a.hp - n).max(0);
                if n == 0 {
                    (a.flash, a.flash_col) = (0.5, TEAL);
                    self.say(p, "Blocked", TEAL, 26.);
                    self.cue("shell", 0.4, 1.3);
                    return 0.09;
                }
                let dir = from.map_or(vec2(0., -0.3), |f| (a.at - f).normalize_or_zero());
                (a.flash, a.flash_col, a.sting, a.spring) = (1., WHITE, 1., -2.4);
                if a.path.is_empty() {
                    // Knocked back, and home again.
                    a.lunge = dir * (18. + 4. * n.min(6) as f32);
                    (a.goal, a.pace) = (a.lunge, 1.);
                    a.lean(&[(0.07, Vec2::ZERO, 10.)]);
                }
                if !a.down() { a.act(&[(0., Pose::Hurt), (0.26, Pose::Rest)]) }
                let (at, body, half) = (a.at, a.hunter.as_ref().map(|h| stuff(h.body)), n * 2 >= a.max_hp);
                self.struck = at;
                self.chain += own as usize;
                self.count(who, n, p + vec2(dir.x * 26., 0.), if hero { CORAL } else if bare { GOLD } else if own { KIN } else { BONE });
                if bare {
                    // This is what its weak spot was for.
                    if let Some(f) = self.floats.iter_mut().find(|f| f.who == Some((who, n))) { f.px *= 1.3 }
                    // Next to the number, or to the sign of its death.
                    self.say(if dies { at + vec2(92., -128.) } else { p + vec2(dir.x * 26. + 98., 6.) }, "x2", GOLD, 40.);
                    self.rings.push(Ring { at, col: GOLD, size: 240., age: 0. });
                    self.burst(at + vec2(0., -30.), 18, 300., &[GOLD, 0xfff0c0], 300.);
                    self.cue("slam", 0.6, 1.35);
                }
                if let Some(cell) = look.filter(|_| from.is_some()) {
                    self.mark_of(cell, at - dir * if cell == fx::PIERCE { 0. } else { 24. }, dir, if dies || bare || half { 330. } else { 205. + 25. * n.min(4) as f32 });
                }
                if !dies { self.weigh(at, bare || half) }
                let hard = n.min(6) as f32;
                self.cue("thud", (0.45 + hard * 0.06).min(0.8), if hero { 0.8 } else { 1.15 - hard * 0.05 });
                if let Some((cell, sound, _)) = body {
                    self.shed(at, dir, cell, 4 + hard as usize, 250. + 20. * hard, 21.);
                    self.cue(sound, 0.42, 1.);
                    // One that goes down is heard when it falls.
                    if let Who::Unit(id) = who && !dies { self.cry(id, Mood::Hurt, 0.32) }
                } else {
                    self.burst(at + middle, 9 + hard as usize, 240., &[CORAL, 0xffd2b8], 420.);
                }
                if own {
                    // The good answer: every blow of the pack on the pack climbs one note, and the two have something to say to each other.
                    self.sounds.push(("turned", 0.5, LADDER[(self.chain - 1).min(5)]));
                    if let Some(b) = self.striker.and_then(|b| self.actor(b)) {
                        b.script.push_back((0.02, Pose::Hurt));
                        b.script.push_back((0.24, Pose::Rest));
                    }
                    if let Some(a) = self.actor(who).filter(|_| !dies) {
                        a.glance(from.unwrap(), 1.1);
                        a.script.push_back((0.12, Pose::Call));
                        a.script.push_back((0.24, Pose::Rest));
                    }
                }
                self.kick(dir, if hero { 9. } else { 5. } + hard);
                // At night you want to see who that was before the next one comes.
                if one { 0. } else if self.night { 0.22 } else { 0.1 }
            }
            Event::Heal(n) => {
                let p = self.head(Who::Hero);
                self.hero.hp = (self.hero.hp + n).min(self.hero.max_hp);
                self.say(p, format!("+{n}"), 0xa7e58a, 42.);
                self.burst(self.hero.at - vec2(0., 60.), 14, 120., &[0xa7e58a, 0xe6ffc8], -90.);
                0.1
            }
            Event::Poison(who) => {
                self.part();
                let p = self.head(who);
                self.say(p + vec2(0., 20.), "Venom", 0xb9e45a, 24.);
                self.puff(fx::VENOM, p + vec2(0., 60.), (50., 170.), 0.7, 0., 0.45);
                self.cue("slime", 0.3, 1.2);
                0.08
            }
            Event::Drain(n) => {
                let p = self.head(Who::Hero);
                self.say(p, format!("-{n} AP next turn"), 0xcdb0ff, 23.);
                self.burst(self.hero.at + middle, 12, 170., &[0xcf86f0, 0xe3b6ff], -40.);
                0.18
            }
            Event::Daze(id) => {
                if let Some(a) = self.actor(Who::Unit(id)) {
                    a.dazed = true;
                    a.winding = false;
                }
                self.marks.retain(|m| m.0 != id);
                let p = self.head(Who::Unit(id));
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
            Event::Die(id, way, xp) => {
                self.xp += xp;
                self.kills += 1;
                let from = self.striker.filter(|&w| w != Who::Unit(id)).map(|_| self.from);
                let (slammed, pit) = (self.jolt.2 < 0.3, f.board.tile(self.actor(Who::Unit(id)).map_or(Hex(0, 0), |a| a.hex)) == Tile::Pit);
                let Some(a) = self.actor(Who::Unit(id)) else { return 0. };
                a.hp = 0;
                a.winding = false;
                a.gone = Some((!pit, 0.));
                a.act(&[(0., Pose::Hurt), (0.12, Pose::Down)]);
                a.spring = -2.4;
                let (at, face, old) = (a.at, a.look, a.heavy());
                if pit {
                    // Straight down, and the dark closes over it.
                    a.travel([a.at + vec2(0., 46.)], 0.5, 0.);
                    a.act(&[(0., Pose::Hurt)]);
                } else if let Some(from) = from.filter(|_| !slammed && !old) {
                    // The blow carries it off its feet.
                    a.travel([a.at + (a.at - from).normalize_or_zero() * 74.], 0.3, 34.);
                }
                a.look = face;
                self.marks.retain(|m| m.0 != id);
                // The sign of its death takes the place of the number.
                self.floats.retain(|x| x.who.is_none_or(|w| w.0 != Who::Unit(id)));
                self.deaths.push((at, way, 0.));
                self.weigh(at, true);
                if old { (self.push.to.1, self.push.hold) = (self.push.to.1.min(1.5), 0.9) }
                self.cue("dus", 0.5, 1.);
                if !pit { self.puffs.push(Puff { cell: fx::DUST, at: at + vec2(0., 10.), size: (90., 220.), flat: 0.5, angle: 0., age: -0.24, life: 0.45, under: false }) }
                self.burst(at + middle, 14 + 8 * self.kills.min(4), 280. + 50. * self.kills.min(4) as f32, &[BONE, GOLD, WHITE], -80.);
                self.startle(id);
                // Each kill of a turn rings one note higher.
                let n = self.kills.min(6);
                self.sounds.push(("short-bell", 0.3 + 0.06 * n as f32, LADDER[n - 1]));
                if self.kills > 1 {
                    self.streak = Some((n, at, 0.));
                    self.rings.push(Ring { at, col: GOLD, size: 200. + 50. * n as f32, age: 0. });
                }
                // The first one at night gets its moment, the rest tumble after it.
                if self.night { (0.36 - 0.07 * self.kills as f32).max(0.15) } else { 0.16 }
            }
            Event::Tame(id) => {
                let hero = self.hero.at;
                self.marks.retain(|m| m.0 != id);
                let Some(a) = self.actor(Who::Unit(id)) else { return 0. };
                // It gets up, looks at you, and trots off to wait where you came from.
                (a.gone, a.friend, a.winding) = (Some((false, -0.75)), true, false);
                let at = a.at;
                a.travel([at, at - vec2(190., 0.)], 0.5, 20.);
                a.toward(hero);
                a.act(&[(0.1, Pose::Call), (0.4, Pose::Leap)]);
                self.welcome(at, id);
                0.6
            }
            Event::Won => {
                // When nobody is left either, the hunt ends and says so itself. "Three!" may finish first.
                let late = if self.streak.is_some() { -1. } else { 0. };
                if !matches!(self.queue.front(), Some(Event::Over(_))) { self.word = Some((match f.board.goal {
                    Goal::Alpha => "The Alpha is down",
                    Goal::Lanterns => "The lanterns burn",
                    Goal::Stones => "The stones are broken",
                    Goal::Cage => "The young one is free",
                    Goal::Elder => "The Elder has fallen",
                    Goal::Hart => "The White Hart kneels",
                }, late)) }
                self.cue("zafer", 0.5, 1.);
                0.4
            }
            Event::Lost => {
                self.cue("dus", 0.4, 0.9);
                0.3
            }
            Event::Fell(id) => {
                let p = self.head(Who::Unit(id));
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
                if let Some(u) = f.unit(id) {
                    let mut a = Actor::new(Who::Unit(id), Some(u.hunter.clone()), h, u.hp, u.max_hp);
                    (a.friend, a.look, a.at) = (true, 1., self.hero.at);
                    a.travel([spot(h)], 0.32, 60.);
                    self.units.push(a);
                }
                self.cue("cage", 0.5, 1.);
                self.welcome(self.hero.at, id);
                0.4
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
            Event::Tool(t, h) => {
                let col = [0xa7e58a, 0x9fd8ff, 0xcdb0ff, 0xff8a3c, GOLD][t as usize];
                self.rings.push(Ring { at: spot(h), col, size: 300., age: 0. });
                self.burst(spot(h) - vec2(0., 40.), 22, 190., &[col, BONE], if t == Tool::Smoke { -120. } else { 120. });
                self.cue(["bite", "mote", "smoke", "flask", "latch"][t as usize], 0.55, 1.);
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
            Event::Relic(r) => {
                self.pulse = Some((r, 0.));
                let p = self.head(Who::Hero);
                self.say(p - vec2(0., 26.), r.name(), GOLD, 22.);
                0.
            }
            Event::Dark(n) => {
                self.part();
                let p = self.head(Who::Hero);
                self.say(p - vec2(0., 28.), format!("The dark: {n}"), 0x9fb6ff, 24.);
                self.cue("gece", 0.4, 1.);
                0.2
            }
            Event::Turn(n) => {
                (self.turn, self.kills) = (n, 0);
                self.set_stage(f);
                self.tally(f);
                self.since = 0.;
                self.cue("dawn", 0.3, 1.);
                0.
            }
            Event::Over(o) => {
                self.over = Some((o, 0.));
                self.marks.clear();
                match o {
                    Outcome::Goal => {
                        self.cue(if matches!(f.board.goal, Goal::Elder | Goal::Hart) { "triumph" } else { "zafer" }, 0.5, 1.);
                        for id in self.units.iter().filter(|u| u.friend).map(Actor::id).collect::<Vec<_>>() { self.cry(id, Mood::Happy, 0.4) }
                        let p = self.hero.at;
                        self.close_in(p, 1.22, 0.35, 1.);
                        self.hero.act(&[(0., Pose::Leap), (0.3, Pose::Rest)]);
                        self.hero.hop(34.);
                        self.puff(fx::WHIRL, p, (180., 620.), 1., 0., 0.8);
                        self.burst(p + middle, 34, 320., &[GOLD, BONE, 0xffb04a], -40.);
                    }
                    Outcome::Dead => {
                        self.hero.hp = 0;
                        self.cue("dus", 0.5, 0.9);
                        self.cue("fall", 0.55, 1.);
                        let p = self.hero.at;
                        self.close_in(p, 1.4, 1.4, 3.);
                    }
                    Outcome::Failed => {
                        // You turn round and walk home, and yours come along.
                        self.cue("dus", 0.5, 1.);
                        for a in self.units.iter_mut().filter(|a| a.friend && !a.down()).chain([&mut self.hero]) {
                            let out = vec2(-260., a.at.y);
                            a.travel([out], (a.at.x - out.x) / 620., WALK);
                        }
                    }
                }
                0.5
            }
            e => self.begin_scene(e, f),
        }
    }
    /// Somebody is yours now: a warm light, a heart, and its own voice.
    fn welcome(&mut self, at: Vec2, id: u32) {
        self.hearts.push((at, 0.));
        self.rings.push(Ring { at, col: 0xffc27a, size: 240., age: 0. });
        self.puff(fx::WHIRL, at, (140., 380.), 0.75, 0., 0.7);
        self.burst(at - vec2(0., 46.), 16, 170., &[BONE, GOLD], -50.);
        self.close_in(at, 1.25, 0.2, 0.5);
        self.cue("yeni", 0.5, 1.);
        self.cry(id, Mood::Happy, 0.45);
    }
    /// Wind up, strike, and hand over at the moment of impact.
    fn swing(&mut self, who: Who, at: Hex, shot: Option<Shot>, wind: f32) -> f32 {
        let to = spot(at);
        // Nobody is there any more: only the ground takes it.
        let miss = who != Who::Hero && !matches!(self.queue.front(), Some(Event::Hurt(..) | Event::Weak(_) | Event::Glance(..) | Event::Shove(..) | Event::Daze(_) | Event::Drain(_) | Event::Break(_) | Event::Rouse(_)));
        let Some(a) = self.actor(who) else { return 0. };
        let from = a.at;
        a.toward(to);
        a.glance.1 = 0.;
        let dir = (to - from).normalize_or_zero();
        // You have watched the bow being drawn while you aimed.
        let wind = if std::mem::take(&mut a.aiming) && a.pose == Pose::Wind { 0.035 } else if a.hero() { wind * 0.62 } else { 0.18 };
        a.act(&[(0., Pose::Wind), (wind, Pose::Hit), (0.24, Pose::Rest)]);
        a.spring = -1.2;
        let far = from.distance(to);
        let lands = match shot {
            Some(kind) => {
                a.lean(&[(0., -dir * 7., 24.), (wind, -dir * 17., 60.), (0.07, Vec2::ZERO, 12.)]);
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
        };
        if !miss { return lands }
        self.puffs.push(Puff { cell: fx::DUST, at: to + vec2(0., 10.), size: (70., 190.), flat: 0.5, angle: 0., age: -lands, life: 0.4, under: false });
        lands + 0.18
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
    /// Everybody who stands: who, where, with how much HP.
    fn drawn(s: &Show) -> Vec<(u32, Hex, i32)> {
        let mut v: Vec<_> = s.units.iter().filter(|a| a.gone.is_none()).chain([&s.hero]).map(|a| (a.id(), a.hex, a.hp)).collect();
        v.sort_by_key(|a| a.0);
        v
    }
    fn true_ones(f: &Fight) -> Vec<(u32, Hex, i32)> {
        let mut v: Vec<_> = f.units.iter().map(|u| (u.id(), u.at, u.hp)).chain([(u32::MAX - 1, f.at, f.hero.hp)]).collect();
        v.sort_by_key(|a| a.0);
        v
    }
    /// Random hunts from every part of the winter, told by the picture. What it shows by itself has to be what the rules say.
    #[test]
    fn the_picture_ends_where_the_rules_do() {
        let (mut longest, mut ends) = (0, [0; 3]);
        for seed in 0..60u64 {
            let mut run = Run::new([Class::Lal, Class::Boran, Class::Saye][seed as usize % 3], seed);
            // One in four has to fear for its life.
            if seed % 4 > 0 { (run.hero.hp, run.hero.max_hp) = (300, 300) }
            run.hunt = seed as i32 % HUNTS;
            if let Stage::Fight(f) = &mut run.stage { f.over = Some(Outcome::Goal) }
            run.leave();
            while run.fight().is_none() {
                match run.stage {
                    Stage::Cards(_) => run.choose_card(0, 0),
                    Stage::Relic(_) => run.choose_relic(0),
                    Stage::Home => run.go(seed as usize % run.roads.len()),
                    _ => run.proceed(),
                }
            }
            if let Stage::Fight(f) = &mut run.stage {
                f.hero.tools = vec![TOOLS[seed as usize % 5], TOOLS[(seed as usize + 1) % 5]];
                // Elders and the Hart soon do what only they can.
                for u in f.units.iter_mut().filter(|u| u.crowned) { u.hp = u.max_hp / 2 + 2 }
            }
            let mut show = Show::new(run.fight().unwrap());
            let mut dice = Dice(seed);
            for n in 0..200 {
                let f = run.fight().unwrap();
                let mut acts: Vec<Act> = f.reach().into_iter().map(|r| Act::Walk(r.0)).collect();
                for i in (0..f.skills().len()).filter(|&i| f.ready(i)) { acts.extend(f.targets(i).into_iter().flat_map(|t| [Act::Use(i, t); 4])) }
                for i in 0..f.hero.tools.len() { acts.extend(f.throws(i).into_iter().map(|h| Act::Tool(i, h))) }
                for u in f.units.iter().filter(|u| u.friend) { acts.extend(f.sends(u.id()).into_iter().map(|h| Act::Send(u.id(), h))) }
                acts.extend([Act::End; 3]);
                let act = if n >= [15, 150][seed as usize % 2] && f.leaves() { Act::Leave } else { acts[dice.pick(acts.len())] };
                let events = run.act(act).unwrap();
                let f = run.fight().unwrap();
                let told = format!("seed {seed} step {n} {act:?} {events:?}");
                show.play(events, act == Act::End, f);
                let mut frames = 0;
                while !show.step(1. / 60., f) {
                    frames += 1;
                    assert!(frames < 1800, "playback hangs: {told}");
                }
                longest = longest.max(frames);
                assert_eq!(drawn(&show), true_ones(f), "{told}");
                assert_eq!((&show.lit, &show.stage.tiles, show.xp), (&f.lit, &f.board.tiles, f.hero.xp), "{told}");
                show.sync(f);
                assert!(show.units.iter().filter(|a| a.gone.is_none()).all(|a| f.over.is_some() || a.at == spot(a.hex)), "{told}");
                if let Some(o) = f.over {
                    ends[o as usize] += 1;
                    break;
                }
                assert_eq!(show.marks.len(), f.units.iter().filter(|u| u.blow.is_some()).count(), "{told}");
            }
        }
        println!("longest turn {:.1} s, ends {ends:?}", longest as f32 / 60.);
        assert!(ends.iter().all(|&n| n > 0), "every ending has to be seen: {ends:?}");
    }
}
