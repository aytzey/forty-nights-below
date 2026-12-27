//! Fights with real bodies: where each one stands in the engine's world and how every bone of it lies. The engine only dresses them and lights them.
//! A model's moves come from tools/solid/moves.py. The world is measured in units of the board: x away from the eye, y to the right, z up.
use crate::{dress::Pose, field::{BODY, HEX, spot}, kit::*, paint::{Puppet, ink}, show::Actor};
use nights_rules::*;
use std::{collections::HashMap, ffi::CString};

/// How much deeper the ground is than its flat picture: hexes there are as wide as they are deep.
const DEEP: f32 = HEX.x * 1.1547 / HEX.y;
/// Someone upright looks lower from up here.
const UP: f32 = 1.31;
/// The still moves, in the order of tools/solid/body.py, after the frames of standing and of running.
const STILL: [Pose; 6] = [Pose::Wind, Pose::Hit, Pose::Leap, Pose::Hurt, Pose::Down, Pose::Call];
const IDLE: usize = 48;
const RUN: usize = 24;

/// A bone in the body: turned from where it was modelled, and its place.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Bone {
    pub turn: [f32; 4],
    pub at: [f32; 3],
    pub size: f32,
}
/// One body of the scene, for the engine.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Solid {
    pub id: u32,
    /// Its bones in this frame, among those of the whole page.
    pub first: u32,
    pub count: u32,
    /// Which way it looks, in degrees.
    pub yaw: f32,
    pub model: *const std::ffi::c_char,
    /// The names of its bones, a space between them.
    pub names: *const std::ffi::c_char,
    pub at: [f32; 3],
    pub size: f32,
    /// What its paint is multiplied with, and how much of it is there at all.
    pub tint: [f32; 4],
    /// Light on it from nowhere: colour and strength. Then the light round its edge.
    pub flash: [f32; 4],
    pub glow: [f32; 4],
}

#[derive(Clone, Copy)]
struct Joint {
    turn: Quat,
    at: Vec3,
    size: f32,
}
impl Joint {
    fn mix(self, to: Joint, k: f32) -> Joint {
        let b = if self.turn.dot(to.turn) < 0. { -to.turn } else { to.turn };
        Joint { turn: (self.turn * (1. - k) + b * k).normalize(), at: self.at.lerp(to.at, k), size: self.size + (to.size - self.size) * k }
    }
}
struct Model {
    name: CString,
    names: CString,
    parent: Vec<Option<usize>>,
    /// Cloth, tails and ears, and how loose each is.
    loose: Vec<f32>,
    head: Option<usize>,
    /// The ground one round of its legs covers.
    far: f32,
    /// Every frame, each bone as its parent sees it.
    frames: Vec<Vec<Joint>>,
}
fn read(name: &str, b: &[u8]) -> Option<Model> {
    let mut at = 0;
    let mut take = |n: usize| { at += n; b.get(at - n..at) };
    let bones = u32::from_le_bytes(take(4)?.try_into().ok()?) as usize;
    let frames = u32::from_le_bytes(take(4)?.try_into().ok()?) as usize;
    let far = f32::from_le_bytes(take(4)?.try_into().ok()?);
    let (mut names, mut parent) = (vec![], vec![]);
    for _ in 0..bones {
        let n = take(1)?[0] as usize;
        names.push(String::from_utf8(take(n)?.to_vec()).ok()?);
        let up = i32::from_le_bytes(take(4)?.try_into().ok()?);
        parent.push(usize::try_from(up).ok());
        // Where it was modelled: the engine knows that from the model.
        take(12)?;
    }
    let mut all = Vec::with_capacity(frames);
    for _ in 0..frames {
        let mut body: Vec<Joint> = Vec::with_capacity(bones);
        for _ in 0..bones {
            let mut f = [0f32; 8];
            for v in &mut f { *v = f32::from_le_bytes(take(4)?.try_into().ok()?) }
            body.push(Joint { turn: Quat::from_xyzw(f[0], f[1], f[2], f[3]).normalize(), at: vec3(f[4], f[5], f[6]), size: f[7] });
        }
        all.push((0..bones).map(|i| match parent[i] {
            Some(p) => { let (p, me) = (body[p], body[i]); let back = p.turn.inverse(); Joint { turn: back * me.turn, at: back * (me.at - p.at), size: me.size } }
            None => body[i],
        }).collect());
    }
    let loose = names.iter().map(|n| match n.trim_end_matches(|c: char| c.is_ascii_digit()) { "cape" => 0.9, "tail" | "hair" => 0.6, "ear_l" | "ear_r" => 0.35, _ => 0. }).collect();
    (all.len() == IDLE + 1 + RUN + 1 + STILL.len()).then(|| Model { name: CString::new(name).unwrap(), names: CString::new(names.join(" ")).unwrap(), head: names.iter().position(|n| n == "head"), parent, loose, far, frames: all })
}
impl Model {
    /// Between two frames of a round that ends where it began.
    fn round(&self, first: usize, len: usize, k: f32) -> Vec<Joint> {
        let t = k.rem_euclid(1.) * len as f32;
        let i = (t as usize).min(len - 1);
        mix(&self.frames[first + i], &self.frames[first + i + 1], t - i as f32)
    }
    fn still(&self, p: Pose) -> Option<&Vec<Joint>> {
        STILL.iter().position(|&s| s == p).map(|i| &self.frames[IDLE + RUN + 2 + i])
    }
}
fn mix(a: &[Joint], b: &[Joint], k: f32) -> Vec<Joint> {
    a.iter().zip(b).map(|(a, b)| a.mix(*b, k)).collect()
}

/// What a body remembers from one frame to the next.
struct Stand {
    yaw: f32,
    /// How much of it runs, and which part of its round.
    run: f32,
    phase: f32,
    last: Vec2,
    seen: bool,
}
#[derive(Default)]
pub struct Set {
    models: HashMap<&'static str, Model>,
    stands: HashMap<u32, Stand>,
    pub bodies: Vec<Solid>,
    pub bones: Vec<Bone>,
    /// This page has a scene behind it.
    pub on: bool,
    /// The lens over it: how much larger, and how far to the side, in units of the page.
    pub zoom: f32,
    pub off: Vec2,
    /// How dark the day is.
    pub dark: f32,
    /// Hexes without a slab, 21 to a number.
    pub holes: [f32; 4],
    /// What stands round the board: model, place, turn, size.
    stage: Vec<(CString, Vec3, f32, f32)>,
    now: f32,
    dt: f32,
}
/// The model of somebody, and how large it is.
fn model(k: &Kind) -> (&'static str, f32) {
    match k {
        Kind::Person(p) => (match p.class { Class::Archer => "archer", Class::Warden => "warden", Class::Witch => "witch" }, 1.),
        Kind::Beast(b) => match b.body {
            Body::Boar => ("boar", 0.7),
            Body::Fox => ("fox", 0.8),
            Body::Shell => ("shell", 0.8),
            Body::Moth => ("moth", 0.66),
            Body::Toad => ("toad", 0.8),
            Body::Newt => ("newt", 0.8),
        },
    }
}
pub fn world(v: Vec2, up: f32) -> Vec3 {
    vec3(-(v.y - 246.) * DEEP, v.x - 800., up * UP)
}
impl Set {
    /// Every model there is a file for. None without any: then the fight is painted as before.
    pub fn load() -> Option<Self> {
        let dir = crate::assets().join("solid");
        let models: HashMap<_, _> = ["archer", "warden", "witch", "boar", "fox", "shell", "moth", "toad", "newt"].into_iter()
            .filter_map(|n| Some((n, read(n, &std::fs::read(dir.join(format!("{n}.moves"))).ok()?)?))).collect();
        let stage = std::fs::read_to_string(crate::assets().join("stage/hollow.txt")).unwrap_or_default().lines().filter_map(|l| {
            let w: Vec<&str> = l.split('#').next()?.split_whitespace().collect();
            let n: Vec<f32> = w.get(1..6)?.iter().filter_map(|x| x.parse().ok()).collect();
            (n.len() == 5).then(|| (CString::new(w[0]).unwrap(), vec3(n[0], n[1], n[2]), n[3], n[4]))
        }).collect();
        (!models.is_empty()).then(|| Self { models, stage, zoom: 1., ..Default::default() })
    }
    /// The ground of a fight and all that stands on it, before anybody steps in.
    pub fn open(&mut self, tile: impl Fn(Hex) -> Tile, now: f32, dark: f32, lens: (Vec2, f32), off: Vec2) {
        (self.dt, self.now) = ((now - self.now).clamp(0., 0.1), now);
        (self.on, self.dark, self.zoom) = (true, dark, lens.1);
        // The lens turns round a point of the page. What is left of that is a shift.
        self.off = (lens.0 - vec2(800., 450.)) * (1. - lens.1) + off;
        self.holes = [0.; 4];
        for i in 0..self.stage.len() {
            let (name, at, yaw, size) = &self.stage[i];
            let (name, at, yaw, size) = (name.as_ptr(), *at, *yaw, *size);
            self.thing(1 << 20 | i as u32, name, at, yaw, size);
        }
        for h in Hex::all() {
            let (i, salt) = (h.idx(), h.idx() as f32 * 77.);
            let (at, id) = (world(spot(h), 0.), 1 << 21 | (i as u32) << 2);
            let hole = |s: &mut Self| s.holes[i / 21] += (1 << (i % 21)) as f32;
            match tile(h) {
                Tile::Ground => {}
                Tile::Rock => self.thing(id, if i % 3 == 0 { c"p-rock2" } else { c"p-rock" }.as_ptr(), at - vec3(0., 0., if i % 3 == 0 { 11. } else { 7. }), salt, if i % 3 == 0 { 0.56 } else { 0.67 }),
                Tile::Thorn => self.thing(id, c"p-bramble".as_ptr(), at - vec3(0., 0., 2.), (i % 6) as f32 * 60., HEX.x / 166.),
                Tile::Water => { hole(self); self.thing(id, c"water".as_ptr(), at - vec3(0., 0., 6.), (i % 6) as f32 * 60., 1.) }
                Tile::Ice => { hole(self); self.thing(id, c"ice".as_ptr(), at - vec3(0., 0., 3.), (i % 6) as f32 * 60., 1.) }
                Tile::Pit => { hole(self); self.thing(id, c"pit".as_ptr(), at - vec3(0., 0., 5.), 0., 1.) }
            }
        }
    }
    fn thing(&mut self, id: u32, model: *const std::ffi::c_char, at: Vec3, yaw: f32, size: f32) {
        self.bodies.push(Solid { id, first: 0, count: 0, yaw, model, names: c"".as_ptr(), at: at.to_array(), size, tint: [1.; 4], flash: [0.; 4], glow: [0.; 4] });
    }
    pub fn has(&self, k: &Kind) -> bool {
        self.models.contains_key(model(k).0)
    }
    /// A new page: nobody is on it yet.
    pub fn clear(&mut self) {
        if !self.on { self.stands.clear() }
        self.stands.retain(|_, s| std::mem::take(&mut s.seen));
        self.on = false;
        self.bodies.clear();
        self.bones.clear();
    }
    /// Somebody steps into the scene. `f` is how the painted one would look.
    pub fn enter(&mut self, a: &Actor, f: &Puppet) {
        let (now, dt) = (self.now, self.dt);
        let (name, size) = model(&a.kind);
        let Some(m) = self.models.get(name) else { return };
        let grown = a.beast().map_or(1., |b| (1. + 0.17 * b.stage() as f32) / 1.17) * if a.heavy() { 1.2 } else { 1. };
        let toward = |w: Vec2, home: f32| {
            // Upright and at rest it looks a little to the eye, or one would see its back.
            let d = vec2(-w.y * DEEP, w.x).normalize_or_zero() + vec2(-home, 0.);
            d.y.atan2(d.x)
        };
        let want = if a.walking() { toward(a.way, 0.) } else if a.down() || a.lies { toward(a.way, 0.) } else { toward(a.way, 0.45) };
        let s = self.stands.entry(a.id).or_insert(Stand { yaw: want, run: 0., phase: a.id as f32 * 0.37, last: a.at, seen: true });
        s.seen = true;
        let turn = (want - s.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        s.yaw += turn * (1. - (-dt * 13.).exp());
        s.run += (a.walking() as u32 as f32 - s.run) * (1. - (-dt * 16.).exp());
        // The feet go as fast as the ground under them, however fast that is.
        // But no legs go round more than so many times a second.
        let went = world(a.at, 0.).distance(world(s.last, 0.));
        s.last = a.at;
        if a.walking() { s.phase += (went / (m.far * size * grown * BODY)).min(dt * 3.6) }
        let calm = if a.asleep || a.lies { 0.16 } else if a.hp * 10 <= a.max_hp * 3 { 0.42 } else { 0.3 };
        let idle = m.round(0, IDLE, now * calm + a.id as f32 * 0.29);
        let base = if s.run > 0.01 { mix(&idle, &m.round(IDLE + 1, RUN, s.phase), s.run) } else { idle.clone() };
        // What is held still breathes too.
        let pose = |p: Pose| match m.still(p).filter(|_| !a.walking()) {
            Some(q) => {
                let first = &m.frames[0];
                q.iter().zip(&idle).zip(first).map(|((q, i), f)| Joint { turn: q.turn * (f.turn.inverse() * i.turn), at: q.at, size: q.size }).collect()
            }
            None => base.clone(),
        };
        let mut body = if a.lies { mix(&pose(Pose::Rest), &pose(Pose::Down), a.tilt) } else { mix(&pose(a.was), &pose(a.pose), a.mix.clamp(0., 1.12)) };
        if let Some(h) = m.head { body[h].turn *= Quat::from_rotation_y(a.nod * 0.8) }
        // Cloth, tails and ears stay behind whoever moves, and swing in the wind.
        let back = Quat::from_rotation_z(-s.yaw) * vec3(-a.drag.0.y * DEEP, a.drag.0.x, 0.) / 60.;
        let gust = vec3(0., 1., 0.) * ((now * 1.9 + a.id as f32).sin() * 0.05 + (now * 3.1 + a.at.x * 0.01).sin() * 0.03);
        let first = self.bones.len();
        let (yaw, stretch) = (s.yaw, a.squash());
        for (i, j) in body.iter().enumerate() {
            let own = match m.parent[i] {
                Some(p) => { let p = self.bones[first + p]; let q = Quat::from_array(p.turn); Joint { turn: q * j.turn, at: Vec3::from(p.at) + q * j.at, size: j.size } }
                None => *j,
            };
            let pull = (back + gust) * m.loose[i];
            // What hangs down is turned round the axis across the pull.
            let turn = if m.loose[i] > 0. { Quat::from_scaled_axis(vec3(pull.y, -pull.x, 0.) * 0.9) * own.turn } else { own.turn };
            self.bones.push(Bone { turn: turn.normalize().to_array(), at: own.at.to_array(), size: own.size });
        }
        let at = world(a.at + (vec2(f.x, a.at.y + a.lunge.y) - a.at) * BODY, (a.lift - a.low()) * BODY);
        let rgb = |c: u32| { let [r, g, b, _] = ink(c, 1.); vec3(r, g, b) };
        let grey = 1. - 0.35 * f.grey;
        let burnt = 1. - 0.75 * f.burn.clamp(0., 1.);
        self.bodies.push(Solid {
            id: a.id, first: first as u32, count: body.len() as u32, yaw: yaw.to_degrees(), model: m.name.as_ptr(), names: m.names.as_ptr(), at: at.to_array(), size: size * grown * BODY * (1. + (stretch - 1.) * 0.4),
            tint: (rgb(f.tint) * grey * burnt).extend(f.fade * (1. - (f.burn - 0.6).clamp(0., 0.4) / 0.4)).to_array(), flash: rgb(f.flash.0).extend(f.flash.1).to_array(), glow: rgb(f.glow.0).extend(f.glow.1).to_array(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_model_moves_without_a_break() {
        let set = Set::load().expect("assets/solid");
        for (name, m) in &set.models {
            assert!(m.head.is_some() && m.far > 50., "{name}");
            for (a, b) in [(0, IDLE), (IDLE + 1, IDLE + 1 + RUN)] {
                // A round ends where it began.
                for (x, y) in m.frames[a].iter().zip(&m.frames[b]) { assert!(x.at.distance(y.at) < 0.1 && x.turn.dot(y.turn).abs() > 0.9999, "{name}") }
            }
            assert!(m.parent.iter().enumerate().all(|(i, p)| p.is_none_or(|p| p < i)), "{name}: a bone before its parent");
        }
    }
    /// The camera of the engine sees a hex where the page has it.
    #[test]
    fn the_world_lies_under_the_page() {
        crate::field::scene(true);
        let (tilt, f, high, back) = (40.362f32.to_radians(), 1799.4, 1225.5, -1641.95);
        for h in Hex::all() {
            let d = world(spot(h), 0.) - vec3(back, 0., high);
            let deep = d.x * tilt.cos() - d.z * tilt.sin();
            let on = vec2(800. + d.y / deep * f, 450. - (d.x * tilt.sin() + d.z * tilt.cos()) / deep * f);
            let (page, k) = (crate::field::far(spot(h)).0, crate::field::deep(spot(h).y));
            assert!(crate::field::near(page).distance(spot(h)) < 0.1, "{h:?} is not found again");
            assert!(on.distance(page) < 0.6 && (f / deep / k - 1.).abs() < 0.002, "{h:?} {on} {page} {}", f / deep / k);
        }
    }
}
