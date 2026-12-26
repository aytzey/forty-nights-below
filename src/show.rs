//! What the eye sees of a fight. The rules have already moved on; this plays their events back in order.
use crate::{dress::*, field::*, kit::*, paint::*, sound::{Mood, voice}};
use nights_rules::*;
use std::collections::VecDeque;

mod actor;
pub use actor::Actor;
mod signs;
pub use signs::*;

/// The small bounce of a step. Leaps go higher, shoves lower.
const WALK: f32 = 9.;
const HOP: f32 = 0.24;
/// A sound, how loud and how fast.
pub type Cue = (&'static str, f32, f32);
/// Seconds one hex of a walk takes.
const LEG: f32 = 0.2;

/// What flies off a body when it is hit, what that sounds like, and how deep its voice is.
fn stuff(k: &Kind) -> (u8, &'static str, f32) {
    match k {
        Kind::Person(_) => (fx::LEAF, "fur", 1.),
        Kind::Beast(b) => [(fx::FUR, "fur", 1.25), (fx::SHELL, "shell", 0.62), (fx::WING, "wing", 1.7), (fx::BARK, "bark", 0.7), (fx::DROP, "slime", 0.55), (fx::EMBER, "spark", 1.1)][b.body as usize],
    }
}

pub struct Show {
    pub units: Vec<Actor>,
    queue: VecDeque<Event>,
    wait: f32,
    /// A blow holds the picture still for so long.
    stop: f32,
    pub floats: Vec<Float>,
    pub bolts: Vec<Bolt>,
    pub bits: Vec<Bit>,
    pub rings: Vec<Ring>,
    pub puffs: Vec<Puff>,
    /// The rock that was hit last: where, which way, how long ago.
    pub jolt: (Vec2, Vec2, f32),
    /// Sounds that come a little later.
    later: Vec<(f32, Cue)>,
    /// How dark it is around a great moment.
    pub veil: f32,
    /// The setting that spares your eyes: the camera stands still.
    pub calm: bool,
    /// Camera: a spring for blows. And how close it is, to which point of the page.
    pub cam: Vec2,
    cam_v: Vec2,
    pub zoom: f32,
    pub eye: Vec2,
    pub shake: f32,
    /// 1 while somebody else acts.
    pub dusk: f32,
    /// The ground as the eye knows it.
    pub tiles: Vec<Tile>,
    pub flames: Vec<Hex>,
    /// Whose turn the picture is at, and the round.
    pub turn: Option<u32>,
    pub round: i32,
    /// Seconds since that turn began.
    pub since: f32,
    pub over: Option<(bool, f32)>,
    pub sounds: Vec<Cue>,
    dice: Dice,
}
impl Show {
    pub fn new(f: &Fight) -> Self {
        let mut s = Self {
            units: vec![], queue: default(), wait: 0., stop: 0., floats: vec![], bolts: vec![], bits: vec![], rings: vec![], puffs: vec![], jolt: (Vec2::ZERO, Vec2::ZERO, 9.), later: vec![], veil: 0., calm: false,
            cam: Vec2::ZERO, cam_v: Vec2::ZERO, zoom: 1., eye: vec2(800., 300.), shake: 0., dusk: 0., tiles: vec![], flames: vec![], turn: None, round: 0, since: 0., over: None, sounds: vec![], dice: Dice(7),
        };
        s.sync(f);
        s
    }
    /// Makes the picture agree with the rules, whatever was or wasn't played.
    fn sync(&mut self, f: &Fight) {
        self.units.retain(|a| a.gone.is_some_and(|g| g.1 < 1.6) || f.find(a.id).is_some_and(|u| u.up));
        for u in f.units.iter().filter(|u| u.up) {
            if !self.units.iter().any(|a| a.id == u.id && a.stands()) { self.units.push(Actor::new(u)) }
            let a = self.units.iter_mut().find(|a| a.id == u.id && a.stands()).unwrap();
            (a.hex, a.hp, a.max_hp, a.kind, a.role, a.asleep) = (u.at, u.hp, u.max, u.kind, u.role, u.asleep);
            if a.path.is_empty() { a.at = spot(u.at) }
        }
        self.tiles.clone_from(&f.board.tiles);
        self.flames = Hex::all().filter(|h| f.fire[h.idx()] > 0).collect();
        (self.turn, self.round) = (f.who_acts(), f.round);
        if self.over.is_none() { self.over = f.over.map(|o| (o, 0.)) }
    }
    pub fn play(&mut self, events: Vec<Event>) {
        self.queue.extend(events);
    }
    pub fn busy(&self) -> bool {
        self.over.is_none_or(|o| o.1 < 9.) && (!self.queue.is_empty() || self.wait > 0. || self.travelling())
    }
    fn travelling(&self) -> bool {
        self.units.iter().any(Actor::travelling)
    }
    pub fn actor(&self, id: u32) -> Option<&Actor> {
        self.units.iter().find(|a| a.id == id)
    }
    fn of(&mut self, id: u32) -> Option<&mut Actor> {
        self.units.iter_mut().find(|a| a.id == id)
    }
    fn at(&self, id: u32) -> Vec2 {
        self.actor(id).map_or(vec2(800., 400.), |a| a.at)
    }
    /// Who is drawn over whom: from back to front.
    pub fn depth(&self, a: &Actor) -> f32 {
        a.at.y
    }
    /// How much light somebody gets while it is dark around the others.
    pub fn glare(&self, _: &Actor) -> f32 {
        1. - 0.75 * self.veil
    }
    /// A click hurries whatever is only there to be looked at.
    pub fn skip(&mut self) {
        self.wait = self.wait.min(0.05);
    }

    // ---- small tools
    fn roll(&mut self) -> f32 {
        (self.dice.draw() >> 44) as f32 / 1048576.
    }
    fn cue(&mut self, name: &'static str, loud: f32, speed: f32) {
        // No two blows sound the same, but a note stays a note.
        const NOTES: [&str; 8] = ["dawn", "evolve", "fall", "lamp", "long-bell", "short-bell", "triumph", "zafer"];
        let k = if NOTES.contains(&name) { 1. } else { 0.95 + 0.1 * self.roll() };
        self.sounds.push((name, loud, speed * k));
    }
    fn cry(&mut self, id: u32, m: Mood, loud: f32) {
        let Some(Kind::Beast(b)) = self.actor(id).map(|a| a.kind) else { return };
        let (name, speed) = voice(&b, m);
        self.sounds.push((name, loud, speed));
    }
    fn kick(&mut self, dir: Vec2, px: f32) {
        self.cam_v += dir * px * 55.;
    }
    fn puff(&mut self, cell: u8, at: Vec2, size: (f32, f32), flat: f32, angle: f32, life: f32) {
        self.puffs.push(Puff { cell, at, size, flat, angle, age: 0., life, under: matches!(cell, fx::CRACK | fx::SLASH..=fx::GROUND) });
    }
    fn mark(&mut self, cell: u8, at: Vec2, size: f32, angle: f32) {
        self.puff(cell, at - vec2(0., 50.), (size * 0.6, size), 1., angle, 0.3);
    }
    /// Pieces of a body that fly along with the blow and come to lie on the ground.
    fn shed(&mut self, at: Vec2, dir: Vec2, cell: u8, n: usize) {
        for _ in 0..n {
            let (a, r, s, l) = (self.roll() - 0.5, self.roll(), self.roll(), self.roll());
            let v = Vec2::from_angle(dir.to_angle() + a * 2.1) * 260. * (0.45 + 0.8 * r) - vec2(0., 190.);
            self.bits.push(Bit { at: at - vec2(0., 30.), v, col: WHITE, size: 15. * (0.7 + 0.7 * s), age: 0., life: 0.55 + 0.6 * l, fall: 1250., cell: Some(cell), angle: a * 6., spin: (s - 0.5) * 22., floor: at.y + 20. });
        }
    }
    fn burst(&mut self, at: Vec2, n: usize, speed: f32, col: &[u32], fall: f32) {
        for i in 0..n {
            let (a, r, s, l) = (self.roll() * 6.283, self.roll(), self.roll(), self.roll());
            let v = Vec2::from_angle(a) * speed * (0.3 + r) * vec2(1., 0.7) - vec2(0., speed * 0.35);
            self.bits.push(Bit { at, v, col: col[i % col.len()], size: 4. + 7. * s, age: 0., life: 0.35 + 0.5 * l, fall, cell: None, angle: 0., spin: 0., floor: 9999. });
        }
    }
    fn tell(&mut self, id: u32, text: impl Into<String>, icon: Option<String>, col: u32, px: f32) {
        let Some(a) = self.actor(id) else { return };
        let at = a.at - vec2(0., a.tall() + 14.);
        // One above the other, so that none hides another.
        let n = self.floats.iter().filter(|x| x.id == id && x.age < 0.7).count() as f32;
        self.floats.push(Float { id, at: at - vec2(0., 40. * n), go: vec2(0., -36.), text: text.into(), icon, col, px, age: 0., life: 1.1 });
    }

    // ---- the clock
    pub fn update(&mut self, dt: f32, f: &Fight) {
        let was = self.busy();
        let slow = if self.stop > 0. { 0. } else { dt };
        self.stop -= dt;
        self.wait = (self.wait - slow).max(0.);
        while self.wait <= 0. && !self.travelling() && let Some(e) = self.queue.pop_front() { self.wait = self.begin(e) }
        self.units.iter_mut().for_each(|u| u.update(slow, dt));
        self.live(dt, slow);
        if was && !self.busy() { self.sync(f) }
    }
    /// Everything that isn't an event: camera, feet, and whatever flies.
    fn live(&mut self, dt: f32, slow: f32) {
        self.since += dt;
        for _ in 0..2 {
            let h = dt * 0.5;
            self.cam_v -= (self.cam * 900. + self.cam_v * 30.) * h;
            self.cam += self.cam_v * h;
        }
        if self.calm { self.cam = Vec2::ZERO }
        self.shake = (self.shake - dt * 2.6).max(0.);
        self.jolt.2 += dt;
        let steps: Vec<(Vec2, f32)> = self.units.iter_mut().filter_map(|a| (std::mem::take(&mut a.footfall) | std::mem::take(&mut a.landed)).then(|| (a.at, stuff(&a.kind).2))).collect();
        for (at, deep) in steps {
            self.cue("step", 0.3, 1.1 * deep);
            self.burst(at + vec2(0., 20.), 2, 40., &[0xcbbd98, 0x9a8c6c], 40.);
        }
        let mut due = vec![];
        self.later.retain_mut(|l| { l.0 -= slow; if l.0 <= 0. { due.push(l.1) } l.0 > 0. });
        self.sounds.extend(due);
        self.floats.retain_mut(|x| { x.age += dt; x.age < x.life });
        self.bolts.retain_mut(|x| { x.age += slow; x.age < x.life });
        self.rings.retain_mut(|x| { x.age += dt; x.age < 0.5 });
        self.puffs.retain_mut(|x| { x.age += dt; x.age < x.life });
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
        if let Some(o) = &mut self.over { o.1 += dt }
        // Heads follow whoever acts.
        let lead = self.turn.map(|id| self.at(id));
        for a in &mut self.units { a.gaze = if a.glance.1 > 0. { Some(a.glance.0) } else { lead.filter(|_| Some(a.id) != self.turn) } }
    }
    /// One event begins. Says how long the next one waits.
    fn begin(&mut self, e: Event) -> f32 {
        use Pose::*;
        match e {
            Event::Round(n) => { self.round = n; 0.1 }
            Event::Turn(id) => { (self.turn, self.since) = (Some(id), 0.); if id > FOLK { 0. } else { 0.25 } }
            Event::Walk(id, way) => {
                let Some(a) = self.of(id) else { return 0. };
                a.hex = *way.last().unwrap();
                a.travel(way[1..].iter().map(|&h| spot(h)), LEG, WALK);
                0.
            }
            Event::Leap(id, h) => {
                let Some(a) = self.of(id) else { return 0. };
                a.hex = h;
                a.act(&[(0., Leap), (0.4, Rest)]);
                a.travel([spot(h)], 0.4, 90.);
                self.cue("spring", 0.5, 1.);
                0.
            }
            Event::Shove(id, way, crash, _) => {
                let (from, to) = (spot(way[0]), spot(*way.last().unwrap()));
                let Some(a) = self.of(id) else { return 0. };
                a.hex = *way.last().unwrap();
                a.act(&[(0., Hurt), (0.3, Rest)]);
                if way.len() > 1 { a.travel(way[1..].iter().map(|&h| spot(h)), 0.09, 3.) }
                a.look = -a.look;
                match crash {
                    Crash::Free => {}
                    Crash::Rock | Crash::Body(_) => { self.jolt = (to, (to - from).normalize_or_zero(), 0.); self.cue("slam", 0.8, 1.); self.kick((to - from).normalize_or(Vec2::X), 11.) }
                    Crash::Water => { self.puff(fx::CROWN, to - vec2(0., 14.), (150., 300.), 0.62, 0., 0.45); self.cue("plunge", 0.7, 1.) }
                    Crash::Pit => self.cue("plunge", 0.6, 0.6),
                }
                0.12
            }
            Event::Swap(a, b) => {
                let (x, y) = (self.at(a), self.at(b));
                for (id, to) in [(a, y), (b, x)] { if let Some(o) = self.of(id) { o.travel([to], 0.3, 60.) } }
                self.cue("ruh", 0.6, 1.);
                0.
            }
            Event::Cast(id, deed, h) => {
                let to = spot(h);
                let Some(a) = self.of(id) else { return 0. };
                let from = a.at;
                a.toward(to);
                a.act(&[(0., Wind), (0.2, Hit), (0.3, Rest)]);
                let shot = match deed {
                    Deed::Skill(s) if matches!(s.class(), Class::Witch) => Some((Shot::Moon, "ruh")),
                    Deed::Skill(s) if s.class() == Class::Archer && s.reach().1 > 1 => Some((Shot::Arrow, "swish")),
                    Deed::Trick(Trick::Dust) => Some((Shot::Dust, "wing")),
                    Deed::Trick(Trick::Tongue) => Some((Shot::Tongue, "slurp")),
                    _ => None,
                };
                if let Deed::Skill(s) = deed { self.tell(id, s.name(), None, BONE, 26.) }
                if let Deed::Trick(t) = deed { self.tell(id, t.name(), None, GOLD, 26.) }
                match shot {
                    Some((kind, cue)) if from.distance(to) > 60. => {
                        let life = from.distance(to) / 1900.;
                        self.bolts.push(Bolt { kind, from: from - vec2(0., 70.), to: to - vec2(0., 60.), age: -0.2, life });
                        self.later.push((0.2, (cue, 0.6, 1.)));
                        0.2 + life
                    }
                    _ => {
                        let d = (to - from).clamp_length_max(60.);
                        if let Some(a) = self.of(id) { a.lean(&[(0., d * -0.3, 14.), (0.2, d, 30.), (0.14, Vec2::ZERO, 9.)]) }
                        self.later.push((0.18, ("swish", 0.5, 1.)));
                        0.24
                    }
                }
            }
            Event::Hurt { id, by, much, left, crit, way, .. } => {
                let at = self.at(id);
                let dir = by.map_or(Vec2::X, |b| (at - self.at(b)).normalize_or(Vec2::X));
                let Some(a) = self.of(id) else { return 0. };
                (a.hp, a.sting, a.flash) = (left, 1., 1.);
                a.act(&[(0., Hurt), (0.22, Rest)]);
                a.lean(&[(0., dir * 22., 30.), (0.08, Vec2::ZERO, 9.)]);
                let kind = a.kind;
                let (cell, sound, _) = stuff(&kind);
                self.shed(at, dir, cell, if crit { 9 } else { 4 });
                self.mark(match way { Some(Way::Arrow) => fx::PIERCE, Some(Way::Fire) => fx::BLOOM, Some(Way::Poison) => fx::VENOM, _ => fx::SLASH }, at, if crit { 330. } else { 220. }, dir.to_angle());
                self.tell(id, format!("{much}"), None, if id > FOLK { CORAL } else if crit { GOLD } else { BONE }, if crit { 74. } else { 50. });
                self.cue(sound, 0.6, 1.);
                self.cry(id, Mood::Hurt, 0.4);
                self.kick(dir, if crit { 14. } else { 7. });
                (self.stop, self.shake) = (if crit { 0.12 } else { 0.05 }, if crit { 0.7 } else { 0.2 });
                0.22
            }
            Event::Miss(id) => { self.tell(id, "Nothing", None, GRAY, 30.); self.cue("can", 0.5, 1.); 0.2 }
            Event::Heal(id, n, left) => { if let Some(a) = self.of(id) { a.hp = left } self.tell(id, format!("+{n}"), None, 0x9fe08a, 40.); self.cue("short-bell", 0.4, 1.1); 0.2 }
            Event::Edge(id) => { self.tell(id, "On the Edge", None, CORAL, 40.); self.cue("heart", 0.8, 1.); self.shake = 0.6; 0.7 }
            Event::Coin(id, held) => { self.tell(id, if held { "Holds on!" } else { "Lost" }, None, if held { GOLD } else { CORAL }, 42.); self.cue(if held { "spare" } else { "fall" }, 0.7, 1.); 0.7 }
            Event::Die(id) => {
                let at = self.at(id);
                self.cry(id, Mood::Hurt, 0.6);
                if let Some(a) = self.of(id) { a.gone = Some((true, 0.)); a.script.clear() }
                self.burst(at - vec2(0., 50.), 20, 260., &[GOLD, BONE, 0xffb04a], -30.);
                self.cue(if id > FOLK { "fall" } else { "burn" }, 0.7, 1.);
                if id > FOLK { 1.2 } else { 0.35 }
            }
            Event::Up(id) => { if let Some(a) = self.of(id) { a.gone = None; } self.tell(id, "Gets up again", None, GOLD, 34.); 0.5 }
            Event::Burst(id) => { let at = self.at(id); self.puff(fx::VENOM, at, (120., 420.), 0.7, 0., 0.6); self.cue("slam", 0.8, 0.8); 0.3 }
            Event::Runs(id) => { self.tell(id, "Runs", Some("icons/runs".into()), TEAL, 34.); self.cry(id, Mood::Call, 0.5); 0.4 }
            Event::Changes(id, w) => {
                let at = self.at(id);
                self.rings.push(Ring { at, col: GOLD, size: 420., age: 0. });
                if let Some(a) = self.of(id) { a.flash = 1.; a.spring = 3.; if let Kind::Beast(b) = &mut a.kind { b.wild = Some(w) } }
                self.tell(id, w.name(), None, GOLD, 48.);
                self.cue("evolve", 0.7, 1.);
                0.9
            }
            Event::Gone(id) => {
                if let Some(a) = self.of(id) { a.gone = Some((false, 0.)); let to = a.at + vec2(700., 0.); a.travel([to], 0.9, WALK) }
                self.tell(id, "Got away", None, GRAY, 34.);
                self.cue("leave", 0.5, 1.);
                0.5
            }
            Event::Sight(id) => { if let Some(w) = self.actor(id).and_then(|a| a.beast()?.wild) { self.tell(id, w.name(), None, GOLD, 40.) } self.cry(id, Mood::Call, 0.5); 0.8 }
            Event::Fear(id, n) => { self.tell(id, format!("{n:+} fear"), Some("icons/fear".into()), 0xc7a4ff, 28.); 0.12 }
            Event::Breaks(id) => { self.tell(id, "Breaks", None, CORAL, 48.); self.cue("long-bell", 0.6, 0.7); 0.9 }
            Event::Rises(id) => { self.tell(id, "Rises!", None, GOLD, 52.); self.cue("triumph", 0.5, 1.); 0.9 }
            Event::Fires(id, p) => {
                let name = match p { Perk::Part(p) => p.name(), Perk::Quirk(q) => q.name(), Perk::Nature(n) => n.name(), Perk::Skill(s) => s.name(), Perk::Wild(w) => w.name(), Perk::Gift(g) => g.name() };
                self.tell(id, name, None, TEAL, 26.);
                0.15
            }
            Event::Burn(all) => { self.flames.extend(all); self.cue("burn", 0.5, 1.); 0.1 }
            Event::Freeze(all) => { for h in all { self.tiles[h.idx()] = Tile::Ice } self.cue("kay-frost", 0.5, 1.); 0.1 }
            Event::Asleep(id) => { if let Some(a) = self.of(id) { a.asleep = true } self.tell(id, "Asleep", Some("icons/is-asleep".into()), 0xc7a4ff, 30.); 0.2 }
            Event::Pinned(id) => { self.tell(id, "Pinned", Some("icons/is-pinned".into()), BONE, 30.); 0.2 }
            Event::Alight(id) => { self.tell(id, "Burning", Some("icons/is-burning".into()), 0xffa04a, 30.); 0.15 }
            Event::Poison(id, n) => { self.tell(id, format!("Poison {n}"), Some("icons/is-poisoned".into()), 0xb6ff50, 30.); 0.15 }
            Event::Marked(id) => { self.tell(id, "Marked", Some("icons/is-marked".into()), GOLD, 30.); 0.2 }
            Event::Hexed(id) => { self.tell(id, "Hexed", Some("icons/is-hexed".into()), 0xc7a4ff, 30.); 0.2 }
            Event::Forgets(id) => { self.tell(id, "Loses it", None, TEAL, 34.); 0.4 }
            Event::Set(id, s) => { self.tell(id, s.name(), None, TEAL, 28.); self.cue("shell", 0.5, 1.); 0.25 }
            Event::Wakes(id) => { if let Some(a) = self.of(id) { a.asleep = false } 0. }
            Event::Skips(id) => { if let Some(a) = self.of(id) { a.asleep = false } self.tell(id, "Loses the turn", None, GRAY, 28.); 0.4 }
            Event::Over(won) => { self.over = Some((won, 0.)); self.cue(if won { "zafer" } else { "fall" }, 0.6, 1.); 0. }
        }
    }
}
