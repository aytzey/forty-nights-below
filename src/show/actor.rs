//! One body on the field: where it stands, how it moves, which pose it is in.
use super::*;

/// Burning, poisoned, pinned, marked.
pub(super) type Ails = [bool; 3];

#[derive(Clone)]
pub struct Actor {
    pub id: u32,
    pub kind: Kind,
    /// How the Elder stands here.
    pub role: Role,
    pub hex: Hex,
    pub hp: i32,
    pub max_hp: i32,
    pub lag: f32,
    pub at: Vec2,
    /// Points still to pass and seconds per leg.
    pub(super) path: VecDeque<Vec2>,
    pub(super) leg: f32,
    pub(super) from: Vec2,
    pub(super) k: f32,
    pub(super) hop: f32,
    /// Hexes walked so far, for the legs, and how it stood before the first step.
    pub(super) gone_by: f32,
    pub(super) stem: Pose,
    pub lift: f32,
    pub pose: Pose,
    pub was: Pose,
    pub mix: f32,
    /// How much of the time between the two poses is over, and how long it takes.
    pub(super) done: f32,
    pub(super) melt: f32,
    /// How many times slower than usual it changes its pose. A death takes its time.
    pub(super) slow: f32,
    pub(super) script: VecDeque<(f32, Pose)>,
    pub face: f32,
    pub(super) look: f32,
    /// Where it really looks, on the board: a real body can turn all the way.
    pub way: Vec2,
    /// Where the body leans out to: when, how far, how fast.
    pub(super) reach: VecDeque<(f32, Vec2, f32)>,
    pub(super) goal: Vec2,
    pub(super) pace: f32,
    pub lunge: Vec2,
    /// Pixels a second.
    pub speed: Vec2,
    /// Everything loose hangs behind the body on a spring: where, how fast.
    pub drag: (Vec2, Vec2),
    /// How far the body leans off its planted feet.
    pub feet: Vec2,
    /// Where the eyes go, and how far the head is lifted for it.
    pub(super) gaze: Option<Vec2>,
    pub nod: f32,
    pub(super) last: Vec2,
    /// Something to look at, and for how long.
    pub(super) glance: (Vec2, f32),
    /// A small hop: how much of it is left, how high.
    pub(super) jig: (f32, f32),
    /// Seconds until it can't keep still any more.
    pub(super) fidget: f32,
    pub(super) footfall: bool,
    pub(super) landed: bool,
    /// The hero draws while you aim.
    pub aiming: bool,
    /// How much a hit still hurts.
    pub sting: f32,
    pub flash: f32,
    pub flash_col: u32,
    pub(super) stretch: f32,
    pub(super) spring: f32,
    pub asleep: bool,
    /// What is wrong with the body, for all to see.
    pub(super) ails: Ails,
    /// The pictures of everything that is up with it, and its fear, as far as the picture has got.
    pub marks: Vec<String>,
    pub fear: i32,
    /// A beast that has begun to run looks for the way out.
    pub runs: bool,
    /// Turning into somebody else: seconds before or after the new body breaks out, and who that is.
    pub bloom: Option<(f32, Kind)>,
    pub winding: bool,
    /// Where its next blow will go.
    pub(super) eye: Option<Vec2>,
    /// Dead (true) or on its way home (false), and for how long.
    pub gone: Option<(bool, f32)>,
    /// Out of this fight, but not dead: on the ground, and breathing. How far over it is, 0 upright and 1 flat.
    pub lies: bool,
    pub tilt: f32,
    /// How much of its height is under the water, or below the edge of a pit, and where that is going. More than all of it falls ever faster.
    pub sunk: f32,
    pub(super) deep: f32,
    /// Water carries it.
    pub(super) flies: bool,
}
pub(super) fn ails(u: &Figure) -> Ails {
    [u.burning, u.poison > 0, u.pinned]
}
impl Actor {
    pub fn new(u: &Figure) -> Self {
        let look = if u.man() { 1. } else { -1. };
        let at = spot(u.at);
        Self {
            id: u.id, kind: u.kind, role: u.role, hex: u.at, hp: u.hp, max_hp: u.max, lag: u.hp as f32, at, path: default(), leg: 0.1, from: at, k: 1., hop: 0., gone_by: 0., stem: Pose::Rest, lift: 0., pose: Pose::Rest,
            was: Pose::Rest, mix: 1., done: 1., melt: 0.1, slow: 1., script: default(), face: look, look, way: vec2(look, 0.), reach: default(), goal: Vec2::ZERO, pace: 12., lunge: Vec2::ZERO, speed: Vec2::ZERO, drag: default(), feet: Vec2::ZERO,
            gaze: None, nod: 0., last: at, glance: (at, 0.), jig: (0., 0.), fidget: 2., footfall: false, landed: false, aiming: false, sting: 0., flash: 0., flash_col: WHITE,
            stretch: 0., spring: 0., asleep: u.asleep, ails: ails(u), marks: vec![], fear: u.fear, runs: u.runs.is_some(), bloom: None, winding: u.watch, eye: None, gone: None, lies: false, tilt: 0., sunk: 0., deep: 0., flies: u.flies(),
        }
    }
    pub fn ails(&self) -> Ails {
        self.ails
    }
    pub fn man(&self) -> bool {
        matches!(self.kind, Kind::Person(_))
    }
    pub fn beast(&self) -> Option<&Beast> {
        if let Kind::Beast(b) = &self.kind { Some(b) } else { None }
    }
    pub fn person(&self) -> Option<&Person> {
        if let Kind::Person(p) = &self.kind { Some(p) } else { None }
    }
    /// Lies on the ground for good.
    pub fn down(&self) -> bool {
        self.gone.is_some_and(|g| g.0)
    }
    pub fn stands(&self) -> bool {
        self.gone.is_none()
    }
    /// The Elder.
    pub fn heavy(&self) -> bool {
        self.role != Role::Plain
    }
    /// How high the head is over the feet.
    pub fn tall(&self) -> f32 {
        self.beast().map_or(188., |b| [98., 116., 134., 122., 104., 96.][b.body as usize] * (1. + 0.17 * b.stage() as f32) * if self.heavy() { 1.2 } else { 1. } * if b.wild == Some(Wild::Giant) { HUGE } else { 1. })
    }
    pub fn squash(&self) -> f32 {
        1. + self.stretch
    }
    /// How far below the ground its feet are.
    pub fn low(&self) -> f32 {
        self.sunk * self.tall()
    }
    pub(super) fn rest(&self) -> Pose {
        if self.lies { Pose::Rest } else if self.down() { Pose::Down } else if self.winding || self.aiming { Pose::Wind } else { Pose::Rest }
    }
    pub(super) fn strike(&mut self, p: Pose) {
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
        (self.pose, self.melt) = (p, p.quick() * self.slow);
    }
    pub(super) fn act(&mut self, script: &[(f32, Pose)]) {
        self.script = script.iter().copied().collect();
    }
    pub(super) fn lean(&mut self, script: &[(f32, Vec2, f32)]) {
        self.reach = script.iter().copied().collect();
    }
    pub fn glance(&mut self, p: Vec2, secs: f32) {
        self.glance = (p, secs);
    }
    pub(super) fn hop(&mut self, high: f32) {
        self.jig = (HOP, high);
    }
    pub(super) fn toward(&mut self, p: Vec2) {
        if p.distance(self.at) > 8. { self.way = (p - self.at).normalize() }
        if (p.x - self.at.x).abs() > 8. {
            self.look = (p.x - self.at.x).signum();
        }
    }
    pub(super) fn travel(&mut self, path: impl IntoIterator<Item = Vec2>, leg: f32, hop: f32) {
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
    pub fn walking(&self) -> bool {
        !self.path.is_empty() && self.hop == WALK
    }
    pub(super) fn travelling(&self) -> bool {
        !self.path.is_empty() && self.gone.is_none()
    }
    /// `real` runs on while a blow holds everything else still.
    pub(super) fn update(&mut self, dt: f32, real: f32) {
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
            let half = if self.man() { 4 } else { 2 };
            let steps = |hexes: f32| (hexes * half as f32) as usize;
            let before = steps(self.gone_by);
            self.gone_by += dt / self.leg;
            let now = steps(self.gone_by);
            self.footfall |= now != before && now % half == 1;
            (self.was, self.pose, self.mix) = gait(self.beast().map(|b| b.body), self.gone_by);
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
        if let Some((t, kind)) = &mut self.bloom {
            *t += dt;
            if *t >= 0. { self.kind = *kind }
            if *t > 1.37 { self.bloom = None }
        }
        self.sunk += if self.deep > 1. { dt * (1. + 6. * self.sunk) } else { (self.deep - self.sunk) * (1. - (-dt * 16.).exp()) };
        // From the knees on it goes over: it is as low as if it were half down already.
        if self.lies && self.script.is_empty() { self.tilt = (self.tilt.max(0.5) + dt * 4. * self.tilt).min(1.) }
        self.lag += (self.hp as f32 - self.lag) * (1. - (-dt * 3.5).exp());
        if let Some(g) = &mut self.gone {
            g.1 += dt;
        }
    }
}

