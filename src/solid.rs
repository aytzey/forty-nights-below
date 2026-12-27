//! Fights with real bodies: where each one stands in the engine's world and how every bone of it lies. The engine only dresses them and lights them.
//! A model's moves come from tools/solid/moves.py. The world is measured in units of the board: x away from the eye, y to the right, z up.
use crate::{dress::{self, Pose}, field::{BODY, HEX, spot}, kit::*, paint::{Puppet, ink}, show::Actor};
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
    /// How much of its own colour is gone, how much of it is metal, and how much it shines.
    pub coat: [f32; 4],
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
/// Something that hangs on a bone: how it is turned, where, how large (below nothing it is mirrored), how far it swings round which axis, and how fast.
struct Hung {
    model: CString,
    bone: usize,
    lies: Joint,
    swing: Vec3,
    pace: f32,
}
struct Model {
    name: CString,
    names: CString,
    /// Whatever can grow on it, by its name.
    grows: HashMap<String, Vec<Hung>>,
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
    (all.len() == IDLE + 1 + RUN + 1 + STILL.len()).then(|| Model { name: CString::new(name).unwrap(), names: CString::new(names.join(" ")).unwrap(), grows: HashMap::new(), head: names.iter().position(|n| n == "head"), parent, loose, far, frames: all })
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
    /// What it wears, and since when.
    worn: Vec<(String, f32)>,
}
/// A place where people fight: what stands round the board, by model, place, turn and size, and what lies on a hex that nobody can enter, by model, how deep and size.
struct Stage {
    name: CString,
    round: Vec<(CString, Vec3, f32, f32)>,
    rock: Vec<(CString, f32, f32)>,
    thorn: Vec<(CString, f32, f32)>,
}
#[derive(Default)]
pub struct Set {
    models: HashMap<&'static str, Model>,
    stands: HashMap<u32, Stand>,
    pub bodies: Vec<Solid>,
    /// Those in the studio.
    pub studio: Vec<Solid>,
    pub bones: Vec<Bone>,
    /// The pictures of this frame, by who is on them and how: whoever is on a page twice in the same pose stands in the studio once.
    shots: Vec<([u32; 11], Shot)>,
    /// How far the film is used up: the next place, and how high the row is. What was on the last picture, and whether anybody moves.
    reel: (f32, f32, f32),
    took: Vec<(usize, [u32; 5])>,
    moving: bool,
    /// Who moves in the studio, what they wear and since when, and whether they were there in this frame.
    cast: Vec<(u32, Vec<(String, f32)>, bool)>,
    /// This page has a scene behind it.
    pub on: bool,
    /// The lens over it: how much larger, and how far to the side, in units of the page.
    pub zoom: f32,
    pub off: Vec2,
    /// How dark the day is.
    pub dark: f32,
    /// Hexes without a slab, 21 to a number.
    pub holes: [f32; 4],
    stages: Vec<Stage>,
    here: usize,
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
/// What hangs on somebody besides the body, as assets/solid/worn.txt calls it.
fn worn(k: &Kind) -> Vec<String> {
    let mut all: Vec<String> = vec![];
    match k {
        Kind::Person(p) => all.extend(p.worn().map(|w| format!("{}-{}", dress::file(w.0), ["head", "eyes", "arm", "back", "tail", "leg"][w.1 as usize]))),
        Kind::Beast(b) => {
            all.extend(b.gift.filter(|&g| g != b.body.gift()).map(|g| ["swift", "shell", "wings", "tusks", "venom", "ember"][g as usize].into()));
            all.extend(b.wild.and_then(|w| Some(match w { Wild::TwoHeaded => "two", Wild::Swollen => "boils", Wild::TwoHearted => "hearts", Wild::Leeching => "jaw", _ => return None }.into())));
            if b.elder { all.push("crown".into()) }
            if b.named() { all.extend(b.sore().or(b.scar).map(|w| if w == Way::Arrow { "arrow" } else { "cloth" }.into())) }
        }
    }
    all
}
pub fn world(v: Vec2, up: f32) -> Vec3 {
    vec3(-(v.y - 246.) * DEEP, v.x - 800., up * UP)
}
impl Set {
    /// Every model there is a file for. None without any: then the fight is painted as before.
    pub fn load() -> Option<Self> {
        let dir = crate::assets().join("solid");
        let mut models: HashMap<_, _> = ["archer", "warden", "witch", "boar", "fox", "shell", "moth", "toad", "newt"].into_iter()
            .filter_map(|n| Some((n, read(n, &std::fs::read(dir.join(format!("{n}.moves"))).ok()?)?))).collect();
        for l in std::fs::read_to_string(dir.join("worn.txt")).unwrap_or_default().lines().filter(|l| !l.starts_with('#')) {
            let w: Vec<&str> = l.split_whitespace().collect();
            let n: Vec<f32> = w.iter().skip(4).filter_map(|x| x.parse().ok()).collect();
            let Some(m) = w.first().and_then(|&who| models.get_mut(who)).filter(|_| n.len() == 12) else { continue };
            let Some(bone) = m.names.to_str().unwrap().split(' ').position(|b| b == w[3]) else { continue };
            let lies = Joint { turn: Quat::from_xyzw(n[0], n[1], n[2], n[3]).normalize(), at: vec3(n[4], n[5], n[6]), size: n[7] };
            m.grows.entry(w[1].into()).or_default().push(Hung { model: CString::new(w[2]).unwrap(), bone, lies, swing: vec3(n[8], n[9], n[10]), pace: n[11] });
        }
        // The engine reads the same files: the hour, the skins, and the ground itself (src: NightsScene.cpp, Settle).
        let mut stages: Vec<Stage> = std::fs::read_dir(crate::assets().join("stage")).into_iter().flatten().flatten().filter_map(|f| {
            let name = f.file_name().to_str()?.strip_suffix(".txt")?.to_string();
            let mut s = Stage { name: CString::new(name).ok()?, round: vec![], rock: vec![], thorn: vec![] };
            for l in std::fs::read_to_string(f.path()).ok()?.lines() {
                let w: Vec<&str> = l.split('#').next()?.split_whitespace().collect();
                let n: Vec<f32> = w.iter().filter_map(|x| x.parse().ok()).collect();
                match (&w[..], &n[..]) {
                    (["tile", what, model, ..], &[low, size]) => (if *what == "rock" { &mut s.rock } else { &mut s.thorn }).push((CString::new(*model).ok()?, low, size)),
                    ([model, ..], &[x, y, z, yaw, size]) if w.len() == 6 && !["far", "yard", "shaft"].contains(model) => s.round.push((CString::new(*model).ok()?, vec3(x, y, z), yaw, size)),
                    _ => {}
                }
            }
            (!s.rock.is_empty() && !s.thorn.is_empty()).then_some(s)
        }).collect();
        stages.sort_by(|a, b| a.name.cmp(&b.name));
        (!models.is_empty()).then(|| Self { models, stages, zoom: 1., ..Default::default() })
    }
    /// Whether there is a scene for a place, by the name of its painting.
    pub fn knows(&self, plate: &str) -> bool {
        self.stages.iter().any(|s| s.name.to_str() == Ok(plate.trim_start_matches("kit/")))
    }
    /// The picture of a place without anybody, for pages that only show the ground. NIGHTS_BARE takes them.
    pub fn picture(&self, plate: &str) -> Option<String> {
        self.knows(plate).then(|| plate.replace("kit/", "maps/"))
    }
    /// The place the engine has to show.
    pub fn place(&self) -> *const std::ffi::c_char {
        self.stages.get(self.here).map_or(c"".as_ptr(), |s| s.name.as_ptr())
    }
    /// The ground of a fight and all that stands on it, before anybody steps in.
    pub fn open(&mut self, plate: &str, tile: impl Fn(Hex) -> Tile, now: f32, dark: f32, lens: (Vec2, f32), off: Vec2) {
        (self.dt, self.now) = ((now - self.now).clamp(0., 0.1), now);
        (self.on, self.dark, self.zoom) = (true, dark, lens.1);
        // The lens turns round a point of the page. What is left of that is a shift.
        self.off = (lens.0 - vec2(800., 450.)) * (1. - lens.1) + off;
        self.holes = [0.; 4];
        self.here = self.stages.iter().position(|s| s.name.to_str() == Ok(plate.trim_start_matches("kit/"))).unwrap_or(0);
        for i in 0..self.stages[self.here].round.len() {
            let (name, at, yaw, size) = &self.stages[self.here].round[i];
            let (name, at, yaw, size) = (name.as_ptr(), *at, *yaw, *size);
            // Whatever stands never moves, so each place has numbers of its own.
            self.thing(1 << 20 | (self.here as u32) << 8 | i as u32, name, at, yaw, size);
        }
        for h in Hex::all() {
            let (i, salt) = (h.idx(), h.idx() as f32 * 77.);
            let (at, id) = (world(spot(h), 0.), 1 << 21 | (self.here as u32) << 9 | i as u32);
            let hole = |s: &mut Self| s.holes[i / 21] += (1 << (i % 21)) as f32;
            match tile(h) {
                Tile::Ground => {}
                t @ (Tile::Rock | Tile::Thorn) => {
                    let s = &self.stages[self.here];
                    let all = if t == Tile::Rock { &s.rock } else { &s.thorn };
                    let (name, low, size) = &all[i % all.len()];
                    let (name, low, size) = (name.as_ptr(), *low, *size);
                    self.thing(id, name, at - vec3(0., 0., low), if t == Tile::Rock { salt } else { (i % 6) as f32 * 60. }, size);
                }
                Tile::Water => { hole(self); self.thing(id, c"water".as_ptr(), at - vec3(0., 0., 6.), (i % 6) as f32 * 60., 1.) }
                Tile::Ice => { hole(self); self.thing(id, c"ice".as_ptr(), at - vec3(0., 0., 3.), (i % 6) as f32 * 60., 1.) }
                Tile::Pit => { hole(self); self.thing(id, c"pit".as_ptr(), at - vec3(0., 0., 5.), 0., 1.) }
            }
        }
    }
    fn thing(&mut self, id: u32, model: *const std::ffi::c_char, at: Vec3, yaw: f32, size: f32) {
        self.bodies.push(Solid { id, first: 0, count: 0, yaw, model, names: c"".as_ptr(), at: at.to_array(), size, tint: [1.; 4], flash: [0.; 4], glow: [0.; 4], coat: [0.; 4] });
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
        self.studio.clear();
        self.shots.clear();
        self.bones.clear();
        (self.reel, self.moving) = ((0., 0., 0.), false);
        self.cast.retain_mut(|c| std::mem::take(&mut c.2));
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
        let (new, wears) = (!self.stands.contains_key(&a.id), worn(&a.kind));
        let s = self.stands.entry(a.id).or_insert(Stand { yaw: want, run: 0., phase: a.id as f32 * 0.37, last: a.at, seen: true, worn: vec![] });
        s.seen = true;
        // What was not there a moment ago grows out of the body.
        s.worn = wears.into_iter().map(|w| { let since = s.worn.iter().find(|x| x.0 == w).map_or(if new { now - 9. } else { now }, |x| x.1); (w, since) }).collect();
        let surge = a.bloom.as_ref().map(|b| b.0);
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
        let mut body = if let Some(t) = surge { let (was, now, k) = dress::surging(t); mix(&pose(was), &pose(now), k.clamp(0., 1.12)) } else if a.lies { mix(&pose(Pose::Rest), &pose(Pose::Down), a.tilt) } else { mix(&pose(a.was), &pose(a.pose), a.mix.clamp(0., 1.12)) };
        if let Some(h) = m.head { body[h].turn *= Quat::from_rotation_y(a.nod * 0.8) }
        if let Kind::Beast(b) = &a.kind { grow_wild(m, b, &mut body) }
        // Cloth, tails and ears stay behind whoever moves, and swing in the wind.
        let back = Quat::from_rotation_z(-s.yaw) * vec3(-a.drag.0.y * DEEP, a.drag.0.x, 0.) / 60.;
        let gust = vec3(0., 1., 0.) * ((now * 1.9 + a.id as f32).sin() * 0.05 + (now * 3.1 + a.at.x * 0.01).sin() * 0.03);
        let (yaw, stretch) = (s.yaw, a.squash());
        let (swell, air) = surge.map_or((0., 0.), dress::surge);
        let at = world(a.at + (vec2(f.x, a.at.y + a.lunge.y) - a.at) * BODY, (a.lift + air - a.low()) * BODY);
        let (coat, bright) = coat(&a.kind, f.grey);
        let f = &a.beast().map_or_else(|| f.clone(), |b| dress::hide(f, b));
        let burnt = 1. - 0.75 * f.burn.clamp(0., 1.);
        let me = Solid {
            id: a.id, first: 0, count: 0, yaw: yaw.to_degrees(), model: m.name.as_ptr(), names: m.names.as_ptr(), at: at.to_array(), size: size * grown * BODY * (1. + (stretch - 1.) * 0.4) * (1. + swell),
            tint: (rgb(f.tint) * bright * burnt).extend(f.fade * (1. - (f.burn - 0.6).clamp(0., 0.4) / 0.4)).to_array(), flash: rgb(f.flash.0).extend(f.flash.1).to_array(), glow: rgb(f.glow.0).extend(f.glow.1).to_array(), coat,
        };
        lay(m, &mut self.bones, &mut self.bodies, me, &body, back + gust, back.y, &s.worn, now);
    }
}
/// Puts a body and all it wears into the scene. `pull` is what drags at everything loose.
#[expect(clippy::too_many_arguments)]
fn lay(m: &Model, bones: &mut Vec<Bone>, bodies: &mut Vec<Solid>, mut me: Solid, body: &[Joint], pull: Vec3, side: f32, worn: &[(String, f32)], now: f32) {
    let (first, who) = (bones.len(), me.id);
    // Who walks on the feet of a beast has no boots on: they shrink into the ankle.
    let bare = worn.iter().any(|w| w.0.ends_with("-leg"));
    for ((i, j), name) in body.iter().enumerate().zip(m.names.to_str().unwrap().split(' ')) {
        let j = &Joint { size: if bare && name.starts_with("foot") { 0.05 } else { j.size }, ..*j };
        let own = match m.parent[i] {
            Some(p) => { let p = bones[first + p]; let q = Quat::from_array(p.turn); Joint { turn: q * j.turn, at: Vec3::from(p.at) + q * j.at, size: j.size } }
            None => *j,
        };
        // What hangs down is turned round the axis across the pull.
        let turn = if m.loose[i] > 0. { Quat::from_scaled_axis(vec3(pull.y, -pull.x, 0.) * m.loose[i] * 0.9) * own.turn } else { own.turn };
        bones.push(Bone { turn: turn.normalize().to_array(), at: own.at.to_array(), size: own.size });
    }
    (me.first, me.count) = (first as u32, body.len() as u32);
    bodies.push(me);
    let (mut n, hit) = (0, me.flash);
    for (what, since) in worn {
        // It shoots out, a little too far, and settles.
        let k = ((now - since) / 0.6).min(1.) - 1.;
        let grew = (1. + 2.9 * k * k * k + 1.9 * k * k).max(0.01);
        for h in m.grows.get(what).into_iter().flatten() {
            let b = bones[first + h.bone];
            let (q, swing) = (Quat::from_array(b.turn), h.swing * (now * h.pace + who as f32).sin() + vec3(0., 0., side * 1.2) * (h.swing.z != 0.) as i32 as f32);
            let turn = q * Quat::from_scaled_axis(swing) * h.lies.turn;
            (me.first, me.count, me.model, me.names) = (bones.len() as u32, 1, h.model.as_ptr(), c"".as_ptr());
            me.coat[3] = 0.;
            me.id = 1 << 28 | who & 1 << 27 | (who & 0x1fffff) << 6 | n;
            me.flash = if what == "hearts" { vec3(0.7, 0.02, 0.01).extend(0.22 * dress::beat(now)).to_array() } else { hit };
            bones.push(Bone { turn: turn.normalize().to_array(), at: (Vec3::from(b.at) + q * h.lies.at * b.size).to_array(), size: h.lies.size * grew });
            bodies.push(me);
            n += 1;
        }
    }
}
/// What the wild does to a skeleton itself.
fn grow_wild(m: &Model, b: &Beast, body: &mut [Joint]) {
    for (n, j) in m.names.to_str().unwrap().split(' ').zip(body) {
        // The first of two heads makes room for the other, and what swells swells at the trunk.
        if b.wild == Some(Wild::TwoHeaded) && (n == "neck" || n == "head" && b.body == Body::Moth) { j.turn = Quat::from_rotation_z(0.36) * j.turn }
        if b.wild == Some(Wild::Swollen) && matches!(n, "pelvis" | "spine" | "chest") { j.size *= 1.2 }
    }
}
/// Gold and glass are more than another colour: what a coat is, and how much brighter.
fn coat(k: &Kind, grey: f32) -> ([f32; 4], f32) {
    match k {
        Kind::Beast(Beast { wild: Some(Wild::Golden), .. }) => ([0.85, 0.7, 0.8, 0.], 1.9),
        Kind::Beast(Beast { wild: Some(Wild::Glass), .. }) => ([0.8, 0.1, 1., 0.], 1.5),
        // The last says whose cloth it is: `NightsDress`.
        Kind::Person(p) => ([grey, 0., 0., (3 * p.class as u8 + p.look) as f32], 1. - 0.2 * grey),
        _ => ([grey, 0., 0., 0.], 1. - 0.2 * grey),
    }
}
fn rgb(c: u32) -> Vec3 {
    let [r, g, b, _] = ink(c, 1.);
    vec3(r, g, b)
}

// ---- the studio: whoever is on a page without a board stands there, and the page shows the picture of it

/// The film is this wide and high in points, and one point is a centimetre of the studio. The eye there looks down a little.
pub const FILM: f32 = 2048.;
const TILT: f32 = 0.2;
/// How high the top of a body is, in centimetres of its model, and how thick it is round its bones.
pub fn frame(k: &Kind) -> (f32, f32) {
    match k {
        Kind::Person(p) => ([214., 225., 226.][p.class as usize], 58.),
        Kind::Beast(b) => [(140., 44.), (146., 64.), (235., 78.), (185., 68.), (108., 54.), (112., 42.)][b.body as usize],
    }
}
/// A picture from the studio: which part of the film, and where that lies from the feet, in lengths of the page (y down).
#[derive(Clone, Copy)]
pub struct Shot {
    pub uv: Rect,
    pub on: Rect,
}
impl Set {
    /// Lets somebody stand in the studio as `f` stands on the page, drawn `sharp` points to a length of the page. With `face` only what is that near to the head.
    /// Whoever stands still (t = 0) costs nothing as long as nobody else moves.
    pub fn shoot(&mut self, k: &Kind, f: &Puppet, sharp: f32, face: Option<f32>) -> Option<Shot> {
        let m = self.models.get(model(k).0)?;
        let who = match k { Kind::Person(p) => p.id, Kind::Beast(b) => b.id };
        let key = [who, f.was, f.now, f.mix.to_bits(), f.face.to_bits(), f.h.to_bits(), f.t.to_bits(), f.look.to_bits(), f.gait.unwrap_or(-1.).to_bits(), face.unwrap_or(0.).to_bits(), f.drag.x.to_bits()];
        if let Some(s) = self.shots.iter().find(|s| s.0 == key) { return Some(s.1) }
        let (top, thick) = frame(k);
        // Lengths of the page to a centimetre of the body.
        let unit = dress::crown(k) * f.h / top;
        // ---- how it stands
        let (now, still, id) = (f.t, f.t == 0., who);
        let idle = m.round(0, IDLE, now * 0.3 + id as f32 * 0.29);
        let (was, pose, mixed) = posed(f, matches!(k, Kind::Person(_)));
        let of = |p: Pose| m.still(p).cloned().unwrap_or_else(|| idle.clone());
        let mut body = match f.gait {
            Some(hexes) => mix(&idle, &m.round(IDLE + 1, RUN, hexes * 0.5), (hexes * 4.).clamp(0., 1.)),
            None => mix(&of(was), &of(pose), mixed.clamp(0., 1.12)),
        };
        if let Some(h) = m.head { body[h].turn *= Quat::from_rotation_y(-f.look * 0.8) }
        if let Kind::Beast(b) = k { grow_wild(m, b, &mut body) }
        let yaw = std::f32::consts::PI - 0.96 * f.face;
        let back = Quat::from_rotation_z(-yaw) * vec3(-f.drag.y, f.drag.x, 0.) / 60.;
        let gust = if still { 0. } else { (now * 1.9 + id as f32).sin() * 0.05 };
        // What was not there a moment ago grows out of the body.
        let wears = worn(k);
        let old = self.cast.iter().find(|c| c.0 == id && !still);
        let since: Vec<(String, f32)> = wears.into_iter().map(|w| { let s = old.map_or(-9., |o| o.1.iter().find(|x| x.0 == w).map_or(now, |x| x.1)); (w, s) }).collect();
        if !still {
            self.cast.retain(|c| c.0 != id);
            self.cast.push((id, since.clone(), true));
        }
        let (coat, bright) = coat(k, 0.);
        let hid = match k { Kind::Beast(b) => dress::hide(&Puppet { glow: f.glow, ..Default::default() }, b), _ => Puppet { glow: f.glow, ..Default::default() } };
        // The same number as in the last frame, and its own if somebody is on the page more than once.
        let mut ticket = 1 << 27 | (id & 0x3ffff) << 3;
        while self.studio.iter().any(|s| s.id == ticket) { ticket += 1 }
        let me = Solid {
            id: ticket, first: 0, count: 0, yaw: yaw.to_degrees(), model: m.name.as_ptr(), names: m.names.as_ptr(), at: [0.; 3], size: 1.,
            tint: (rgb(hid.tint) * bright).extend(1.).to_array(), flash: [0.; 4], glow: rgb(hid.glow.0).extend(hid.glow.1).to_array(), coat,
        };
        let (first, from) = (self.bones.len(), self.studio.len());
        lay(m, &mut self.bones, &mut self.studio, me, &body, back + vec3(0., gust, 0.), back.y, &since, now);
        // How far all of it reaches from the feet, as the camera sees it (y down). Wings are the longest thing one can wear, then tails.
        let flat = |p: [f32; 3]| { let q = Quat::from_rotation_z(yaw) * Vec3::from(p); vec2(q.y, q.x * TILT.sin() - q.z * TILT.cos()) };
        let wears = |all: &[&str]| since.iter().any(|w| all.iter().any(|a| w.0.ends_with(a)));
        let loose = if wears(&["wings", "moth-back"]) { 112. } else if wears(&["-tail", "swift"]) { 100. } else { 64. };
        let (mut lo, mut hi) = (Vec2::splat(-thick), Vec2::splat(thick * 0.4));
        for s in &self.studio[from..] {
            for b in &self.bones[s.first as usize..][..s.count as usize] {
                let r = if s.count == 1 { loose * b.size.abs() } else { thick };
                (lo, hi) = (lo.min(flat(b.at) - r), hi.max(flat(b.at) + r));
            }
        }
        // Beside the last one, or in a new row; when there is no more film, smaller.
        let (mut size, mut at) = (unit * sharp, None);
        for _ in 0..5 {
            let Vec2 { x: w, y: h } = ((hi - lo) * size).ceil() + 3.;
            let (x, y, row) = self.reel;
            if w <= FILM {
                if x + w <= FILM && y + h <= FILM { (at, self.reel) = (Some(vec2(x, y)), (x + w, y, row.max(h))); break }
                if y + row + h <= FILM { (at, self.reel) = (Some(vec2(0., y + row)), (w, y + row, h)); break }
            }
            size *= 0.7;
        }
        let Some(corner) = at else {
            self.bones.truncate(first);
            self.studio.truncate(from);
            return None;
        };
        let feet = (corner + 1. - lo * size).round();
        // On the plate of the camera, which leans back as the eye looks down.
        let (r, u) = (feet.x - FILM / 2., FILM / 2. - feet.y);
        for s in &mut self.studio[from..] { (s.at, s.size) = ([u * TILT.sin(), r, u * TILT.cos()], size) }
        self.moving |= !still;
        let shown = match face {
            None => Rect::from_corners(feet + lo * size, feet + hi * size),
            Some(r) => {
                // Half way from the root of the head to its tip lies the face.
                let h = self.bones[first + m.head?];
                let mid = Vec3::from(h.at) + Quat::from_array(h.turn) * vec3(if matches!(k, Kind::Person(_)) { 6. } else { 20. }, 0., 12.);
                Rect::from_center_size(feet + flat(mid.to_array()) * size, Vec2::splat(r * 2. * size))
            }
        };
        let shot = Shot { uv: Rect { min: shown.min / FILM, max: shown.max / FILM }, on: Rect { min: (shown.min - feet) / size * unit, max: (shown.max - feet) / size * unit } };
        self.shots.push((key, shot));
        Some(shot)
    }
    /// Whether the engine has to take the picture again. Ask once a frame, when everybody stands.
    pub fn expose(&mut self) -> bool {
        let now: Vec<(usize, [u32; 5])> = self.studio.iter().map(|s| (s.model as usize, [s.at[1].to_bits(), s.at[2].to_bits(), s.size.to_bits(), s.yaw.to_bits(), s.tint[0].to_bits()])).collect();
        let new = self.moving || now != self.took;
        self.took = now;
        new && !self.studio.is_empty()
    }
}
/// From which pose to which a painted figure is on its way, and how far.
fn posed(f: &Puppet, man: bool) -> (Pose, Pose, f32) {
    let of = |i: u32| if man { [Pose::Rest, Pose::Wind, Pose::Hit, Pose::Leap, Pose::Hurt, Pose::Down].get(i as usize).copied().unwrap_or(if i == 11 { Pose::Call } else { Pose::Rest }) }
        else { [Pose::Rest, Pose::Wind, Pose::Hit, Pose::Down, Pose::Rest, Pose::Rest, Pose::Hurt].get(i as usize).copied().unwrap_or(if i == 9 { Pose::Call } else { Pose::Rest }) };
    (of(f.was), of(f.now), f.mix)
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
    /// Whatever can be on somebody hangs on a bone of that body.
    #[test]
    fn everything_has_a_place() {
        let set = Set::load().expect("assets/solid");
        let mut all = vec![];
        for (class, &body) in CLASSES.iter().flat_map(|&c| BODIES.iter().map(move |b| (c, b))) {
            let mut q = Person::new(FOLK, 0, class, 0, &mut Dice(1));
            q.parts = [Some(body); 6];
            all.push(Kind::Person(q));
        }
        for &body in BODIES.iter() {
            for (&gift, wild) in GIFTS.iter().flat_map(|g| [Wild::TwoHeaded, Wild::Swollen, Wild::TwoHearted, Wild::Leeching].map(|w| (g, w))) {
                for scar in [Way::Arrow, Way::Fire] { all.push(Kind::Beast(Beast { gift: Some(gift), wild: Some(wild), elder: true, away: 1, scar: Some(scar), ..Beast::new(1, body) })) }
            }
        }
        for k in &all {
            let m = &set.models[model(k).0];
            for w in worn(k) { assert!(m.grows.contains_key(&w), "{} has no place for {w}", model(k).0) }
            assert!(worn(k).len() >= 3);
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
