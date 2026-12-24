//! Skeletons under the painted figures. A sheet has a handful of painted moments; everything between two of them,
//! and every breath, look and swing on top, is one of them bent at its joints. tools/rig.py makes the skeletons.
use crate::paint::{Puppet, ease};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, MeshVertexAttribute, PrimitiveTopology, VertexAttributeValues, VertexFormat},
    platform::collections::HashMap,
    prelude::*,
};
use std::f32::consts::PI;

/// Corner of the grid, the four bones that hold it, and how firmly.
pub const CORNER: MeshVertexAttribute = MeshVertexAttribute::new("Puppet_Corner", 0x4e42_0001, VertexFormat::Uint8x4);
pub const BONE_OF: MeshVertexAttribute = MeshVertexAttribute::new("Puppet_Bones", 0x4e42_0002, VertexFormat::Uint8x4);
pub const SHARE: MeshVertexAttribute = MeshVertexAttribute::new("Puppet_Shares", 0x4e42_0003, VertexFormat::Unorm8x4);
/// Pixels between two corners. A cell is 512 pixels high.
pub const STEP: f32 = 10.;
pub const CELL: f32 = 512.;
pub const BONES: usize = 16;
/// Two rows of an affine map for every bone.
pub type Bones = [Vec4; BONES * 2];
pub const STILL: Bones = {
    let mut m = [Vec4::ZERO; BONES * 2];
    let mut i = 0;
    while i < BONES {
        m[i * 2] = Vec4::X;
        m[i * 2 + 1] = Vec4::Y;
        i += 1;
    }
    m
};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Beast,
    Moth,
    Hero,
}
const HIP: usize = 0;
const CHEST: usize = 1;
const NECK: usize = 2;
/// The nose of a beast, the top of a head.
const HEAD: usize = 3;
/// Ears, or hair.
const EAR: usize = 4;
/// Three joints of a tail or a cloak.
const TAIL: usize = 5;
/// Limbs come as knee and foot: two behind, then two in front. A hero's arms come last.
const LIMB: usize = 8;
const TIP: usize = 16;
const BUTT: usize = 17;
const JOINTS: usize = 18;

/// A walk on the bones: how much of the time a foot stands, how far it goes back meanwhile, and how far that carries the body in a full round,
/// in heights of the cell.
const GROUNDED: f32 = 0.66;
const STRIDE: f32 = 104.;
pub const ROUND: f32 = STRIDE / GROUNDED / CELL;

const BEAST: [(usize, usize); 14] = [(0, 1), (1, 2), (2, 3), (2, 4), (5, 6), (6, 7), (0, 8), (8, 9), (0, 10), (10, 11), (1, 12), (12, 13), (1, 14), (14, 15)];
/// Hanging legs where a tail would be, and four wings for limbs: eye spot and tip.
const MOTH: [(usize, usize); 14] = [(0, 1), (1, 2), (2, 3), (2, 4), (5, 6), (6, 7), (1, 8), (8, 9), (1, 10), (10, 11), (1, 12), (12, 13), (1, 14), (14, 15)];
const HERO: [(usize, usize); 14] = [(0, 1), (2, 3), (2, 4), (5, 6), (6, 7), (0, 8), (8, 9), (0, 10), (10, 11), (1, 12), (12, 13), (1, 14), (14, 15), (17, 16)];

type Joints = [Vec2; JOINTS];
struct Frame {
    at: Joints,
    corners: Vec<[u8; 10]>,
    mesh: Option<Handle<Mesh>>,
}
pub struct Rig {
    kind: Kind,
    pub wide: f32,
    /// Where the feet stand.
    ground: f32,
    /// How much of a bend the trunk may take. The Hart's beard hangs against its front legs and would smear.
    supple: f32,
    /// The four of the village: built like a hero, with poses of their own.
    folk: bool,
    frames: Vec<Frame>,
}

fn turn(v: Vec2, a: f32) -> Vec2 {
    Vec2::from_angle(a).rotate(v)
}
/// Swings from one arm to another: the angle takes the short way, the length follows.
fn swing(a: Vec2, b: Vec2, k: f32) -> Vec2 {
    if a.length() < 1. || b.length() < 1. {
        return a.lerp(b, k);
    }
    let v = turn(a, a.angle_to(b) * k);
    v * (a.length() + (b.length() - a.length()) * k) / a.length()
}
/// Where the knee goes when the foot is here and the hip there. `side` says which way it bends.
fn knee(root: Vec2, foot: Vec2, upper: f32, lower: f32, side: f32) -> Vec2 {
    let line = foot - root;
    let d = line.length().max(1.);
    let along = ((upper * upper - lower * lower + d * d) / (2. * d)).clamp(-upper, upper);
    if upper + lower <= d {
        return root + line * upper / (upper + lower);
    }
    root + line / d * along + line.perp() / d * (upper * upper - along * along).max(0.).sqrt() * side
}
/// A short twitch every now and then, 0 to 1.
fn now_and_then(t: f32, every: f32, len: f32) -> f32 {
    let k = t.rem_euclid(every) / len;
    if k < 1. { (k * PI).sin() } else { 0. }
}

/// The pose to show when a sheet was painted before the newer poses were thought of.
pub fn have(poses: u32, i: u32) -> u32 {
    match (poses, i) {
        (9, 9..) => [6, 7, 8][i as usize % 3],
        (7, 7..) => [5, 4, 0][i as usize - 7],
        _ => i.min(poses - 1),
    }
}

impl Rig {
    pub fn poses(&self) -> u32 {
        self.frames.len() as u32
    }
    /// The painted pose to show, and how its bones lie. `side` is -1 for a figure that looks left.
    pub fn stand(&self, p: &Puppet, side: f32) -> (u32, Bones) {
        let (was, now) = (have(self.poses(), p.was), have(self.poses(), p.now));
        let shown = if p.mix < 0.5 { was } else { now };
        let hero = self.kind == Kind::Hero;
        let (a, mut b) = (&self.frames[was as usize].at, self.frames[now as usize].at);
        // Coming out of a long step the front leg takes the weight and the back one swings through.
        let cross = hero && p.mix < 1. && if self.folk { now != was && [4, 5].contains(&was) && now > 3 } else { now == 7 && [6, 8, 9, 11].contains(&was) };
        if cross {
            b[LIMB..LIMB + 4].rotate_left(2);
        }
        let (b, cross) = (&b, cross && shown == now);
        let painted = if shown == now { b } else { a };
        // Paint can't bend or stretch far. What has a long way to go is drawn anew in the middle of it.
        let far = |child: usize, parent: usize, before: Option<usize>, bend: f32| {
            let (v, w) = (a[child] - a[parent], b[child] - b[parent]);
            let turned = v.angle_to(w) - before.map_or(0., |q| (a[parent] - a[q]).angle_to(b[parent] - b[q]));
            let turned = (turned + PI).rem_euclid(PI * 2.) - PI;
            let long = (w.length().max(12.) / v.length().max(12.)).ln();
            if v.is_nan() || w.is_nan() { 1. } else { (bend / turned.abs().max(0.01)).min(0.4 / long.abs().max(0.01)).min(1.) }
        };
        let part = |k: f32, share: f32| if k < 0.5 { k * share } else { 1. - (1. - k) * share };
        let trunk = [far(CHEST, HIP, None, 0.9), far(NECK, CHEST, Some(HIP), 0.6), far(HEAD, NECK, Some(CHEST), 0.45)].into_iter().fold(1., f32::min) * self.supple;
        let k = part(p.mix, trunk);
        let brush = part(p.mix, trunk.min(far(TAIL + 1, TAIL, None, 0.8)).min(far(TAIL + 2, TAIL + 1, None, 0.8)));
        // Whatever hangs loose comes after.
        let late = if brush < 1. { brush.max(0.).powf(1.4) } else { brush };

        let mut s = [Vec2::NAN; JOINTS];
        let arm = |s: &Joints, child: usize, parent: usize, k: f32| {
            let (v, w) = (a[child] - a[parent], b[child] - b[parent]);
            s[parent] + if v.is_nan() { w } else if w.is_nan() { v } else { swing(v, w, k) }
        };
        s[HIP] = a[HIP].lerp(b[HIP], k);
        s[CHEST] = arm(&s, CHEST, HIP, k);
        s[NECK] = arm(&s, NECK, CHEST, k);
        s[HEAD] = arm(&s, HEAD, NECK, k);
        s[EAR] = arm(&s, EAR, NECK, late);
        s[TAIL] = arm(&s, TAIL, if hero { CHEST } else { HIP }, k);
        s[TAIL + 1] = arm(&s, TAIL + 1, TAIL, late);
        s[TAIL + 2] = arm(&s, TAIL + 2, TAIL + 1, late);
        let roots = if self.kind == Kind::Moth { [CHEST; 4] } else { [HIP, HIP, CHEST, CHEST] };
        let walk = if self.folk { was > 3 && now > 3 } else if hero { was > 5 && now > 5 } else { ![0, 1, 2, 3, 6, 9].contains(&was) && ![0, 1, 2, 3, 6, 9].contains(&now) && self.kind == Kind::Beast };
        let reach = [0, 1, 2, 3].map(|i| {
            let (r, j, f) = (roots[i], LIMB + i * 2, LIMB + i * 2 + 1);
            // Walking paws touch in the paintings: pulled far apart they drag a web of paint along.
            let bend = if self.kind == Kind::Moth { 0.5 } else if walk && !hero { 0.4 } else if hero && i > 1 && !walk { 0.6 } else { 0.9 };
            let share = far(j, r, None, bend).min(far(f, j, None, bend)).min(far(f, r, None, bend));
            // Hands that draw a bow don't pass through the face, wings not through each other: they are there.
            // Nor do they stretch in a run: the arms swing with the paintings.
            part(p.mix, if hero && i > 1 && (walk || share < 0.8) || !walk && share < 0.5 { 0. } else { share })
        });
        for i in 0..4 {
            let (j, f) = (LIMB + i * 2, LIMB + i * 2 + 1);
            if self.kind == Kind::Moth {
                s[j] = arm(&s, j, CHEST, reach[i]);
                s[f] = arm(&s, f, j, reach[i]);
            } else {
                // A hand goes with the shoulder, a foot stays on the ground.
                let from = |q: &Joints| q[f] - if hero && i > 1 { q[CHEST] } else { Vec2::ZERO };
                let (v, w) = (from(a), from(b));
                s[f] = if v.is_nan() { w } else if w.is_nan() { v } else { v.lerp(w, reach[i]) } + if hero && i > 1 { s[CHEST] } else { Vec2::ZERO };
            }
        }
        // Whoever lies down is a heap: paws against the chin, wings over the back. A heap doesn't bend, it sinks.
        let heap = shown == self.lying();
        if heap {
            s = *painted;
            let up = 1. + 0.3 * if shown == now { 1. - p.mix } else { p.mix };
            for q in &mut s {
                q.y = self.ground - (self.ground - q.y) * up;
            }
        }
        self.live(&mut s, p, side);
        // Knees and elbows go where feet and hands leave them.
        for (i, root) in roots.into_iter().enumerate().filter(|_| self.kind != Kind::Moth) {
            let k = if heap { (shown == now) as i32 as f32 } else { reach[i] };
            let (j, f) = (LIMB + i * 2, LIMB + i * 2 + 1);
            let bent = |q: &Joints, j: usize, f: usize| (q[j].distance(q[root]), q[f].distance(q[j]), (q[f] - q[root]).perp_dot(q[j] - q[root]).signum());
            let (v, w) = (bent(a, j, f), bent(b, j, f));
            let (v, w) = (if v.0.is_nan() { w } else { v }, if w.0.is_nan() { v } else { w });
            // A leg that neither painting shows.
            if (v.0 + v.1 + w.0 + w.1).is_nan() || s[f].is_nan() {
                continue;
            }
            s[j] = knee(s[root], s[f], v.0 + (w.0 - v.0) * k, v.1 + (w.1 - v.1) * k, if k < 0.5 { v.2 } else { w.2 });
        }
        if hero {
            // Going down it lets go only when it lies there.
            self.grip(&mut s, painted, a, b, if now == self.lying() && !heap { 0. } else { reach[3] });
        }

        let mut m = STILL;
        for (i, &(x, y)) in [BEAST, MOTH, HERO][self.kind as usize].iter().enumerate() {
            let (x0, y0, x1, y1) = (painted[x], painted[y], s[x], s[y]);
            if (x0 + y0 + x1 + y1).is_nan() {
                continue;
            }
            let i = if cross { CROSSED[i] } else { i };
            let (d0, d1) = (y0 - x0, y1 - x1);
            let (l0, l1) = (d0.length().max(1.), d1.length().max(1.));
            let (u, v) = (d0 / l0, d1 / l1);
            let long = (l1 / l0).clamp(0.6, 1.6);
            let thick = if i == 0 { 1. + p.breath * 0.7 } else { 1. };
            // Turn, and stretch along the bone only.
            let (up, vp) = (u.perp() * thick, v.perp());
            let col = |e: Vec2| v * u.dot(e) * long + vp * up.dot(e);
            let (cx, cy) = (col(Vec2::X), col(Vec2::Y));
            let off = x1 - cx * x0.x - cy * x0.y;
            m[i * 2] = vec4(cx.x, cy.x, off.x, 0.);
            m[i * 2 + 1] = vec4(cx.y, cy.y, off.y, 0.);
        }
        (shown, m)
    }

    /// Breath, looks and everything that swings.
    fn live(&self, s: &mut Joints, p: &Puppet, side: f32) {
        let ground = self.ground;
        let (t, down) = (p.t, p.now == self.lying());
        let awake = if t == 0. { 0. } else if down { 0.25 } else { 1. };
        let px = CELL / p.h;
        // The trunk moves, the feet stay: legs bend by themselves.
        for i in 0..LIMB {
            let up = ground - s[i].y;
            s[i].y = ground - up * p.squash;
            s[i] += vec2(p.lean * side * up, 0.);
        }
        let chest = vec2(0., -p.breath * CELL * 0.3) + vec2((t * 0.7).sin() * 2.2, 0.) * awake;
        s[HIP] += chest * 0.35;
        for i in CHEST..LIMB {
            s[i] += chest * if i >= TAIL && self.kind != Kind::Hero { 0.35 } else { 1. };
        }
        let feet = p.feet * vec2(side, 1.) * px;
        let mut feet_at = [Vec2::ZERO; 4];
        for i in 0..4 {
            s[LIMB + i * 2 + 1] += if i > 1 && self.kind == Kind::Hero { chest } else { -feet };
        }
        if p.tread > 0. {
            // A walk on the bones alone, one foot after the other: each carries the body most of the way and comes back through the air.
            let k = (p.tread * 5.).min(1.);
            for i in 0..LIMB {
                s[i].y += (6. - 2.5 * (p.tread * PI * 4.).cos()) * k;
            }
            for (i, late) in [0., 0.5, 0.75, 0.25].into_iter().enumerate() {
                let (f, twin) = (LIMB + i * 2 + 1, LIMB + (i ^ 1) * 2 + 1);
                let on = (p.tread + late).fract();
                let (x, up) = if on < GROUNDED { (0.5 - on / GROUNDED, 0.) } else { (ease((on - GROUNDED) / (1. - GROUNDED)) - 0.5, ((on - GROUNDED) / (1. - GROUNDED) * PI).sin()) };
                feet_at[i] = vec2((s[twin].x - s[f].x) * 0.35 + x * STRIDE, up * -20.) * k;
            }
            for i in 0..4 {
                s[LIMB + i * 2 + 1] += feet_at[i];
            }
        }
        if self.kind == Kind::Moth {
            // It hangs in the air: the wings beat, the body answers. Folded wings only tremble.
            let folded = p.now == 1 || p.now == 3;
            let beat = |late: f32| (t * 8.5 - late).sin() * awake * if folded { 0.03 } else { 0.2 };
            for i in 0..4 {
                let (j, f) = (LIMB + i * 2, LIMB + i * 2 + 1);
                s[f] += feet + chest;
                s[j] += chest;
                let up = (s[CHEST].x - s[f].x).signum() * if i % 2 == 0 { 1. } else { 0.6 };
                let (v, w) = (s[j] - s[CHEST], s[f] - s[j]);
                s[j] = s[CHEST] + turn(v, beat(0.) * up);
                s[f] = s[j] + turn(w, (beat(0.) + beat(1.2) * 0.7) * up);
            }
        }
        // The head: where it looks, and a slow drift of its own.
        let nod = p.look + awake * (0.03 * (t * 0.83).sin() + 0.025 * (t * 1.9 + 1.).sin());
        let around = |s: &mut Joints, at: usize, who: &[usize], a: f32| {
            for &i in who {
                s[i] = s[at] + turn(s[i] - s[at], a);
            }
        };
        around(s, CHEST, &[NECK, HEAD, EAR], -nod * 0.35);
        around(s, NECK, &[HEAD, EAR], -nod * 0.65);
        let flick = now_and_then(t + 1.3, 4.7, 0.34) * (t * 34.).sin() * 0.16;
        let drag = p.drag * vec2(side, 1.) * px;
        let trail = |s: &mut Joints, who: usize, at: usize, k: f32| {
            let v = s[who] - s[at];
            s[who] = s[at] + (v + drag * k).normalize_or_zero() * v.length();
        };
        let blow = p.sway * -1.6;
        around(s, NECK, &[EAR], awake * (flick + 0.05 * (t * 2.1).sin()) + blow * 0.6);
        trail(s, EAR, NECK, 0.35);
        let wave = awake * if self.kind == Kind::Hero { 0.05 } else { 0.11 };
        around(s, TAIL, &[TAIL + 1, TAIL + 2], wave * (t * 1.9).sin() + blow * 0.5);
        around(s, TAIL + 1, &[TAIL + 2], wave * 1.9 * (t * 1.9 - 1.1).sin() + blow);
        trail(s, TAIL + 1, TAIL, 0.5);
        trail(s, TAIL + 2, TAIL + 1, 1.);
    }

    /// A weapon stays in the hand that holds it.
    fn grip(&self, s: &mut Joints, painted: &Joints, a: &Joints, b: &Joints, k: f32) {
        let hand = |q: &Joints| (0..2).map(|i| LIMB + 5 + i * 2).filter(|&i| !q[i].is_nan()).min_by(|&i, &j| off_line(q, i).total_cmp(&off_line(q, j)));
        let (Some(h), false) = (hand(painted), painted[TIP].is_nan()) else { return };
        if off_line(painted, h) > 40. {
            (s[TIP], s[BUTT]) = (painted[TIP], painted[BUTT]);
            return;
        }
        let same = hand(a) == hand(b) && off_line(a, h) < 40. && off_line(b, h) < 40.;
        for i in [TIP, BUTT] {
            let v = if same { swing(a[i] - a[h], b[i] - b[h], k) } else { painted[i] - painted[h] };
            s[i] = s[h] + v;
        }
    }

    /// The pose in which it is a heap on the ground. Nobody of the village ever is.
    fn lying(&self) -> u32 {
        if self.folk { 99 } else if self.kind == Kind::Hero { 5 } else { 3 }
    }
    /// The middle of its flank as it stands now, in parts of the cell.
    pub fn flank(&self, p: &Puppet, side: f32) -> Vec2 {
        let (shown, m) = self.stand(p, side);
        let at = &self.frames[shown as usize].at;
        let q = ((at[HIP] + at[CHEST]) * 0.5).extend(1.).extend(0.);
        vec2(m[0].dot(q), m[1].dot(q)) / vec2(self.wide, CELL)
    }
    pub fn mesh(&mut self, frame: u32, meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
        let f = &mut self.frames[frame as usize];
        f.mesh.get_or_insert_with(|| meshes.add(sew(&f.corners))).clone()
    }
}
/// How far a hand is from the line of the weapon.
fn off_line(q: &Joints, hand: usize) -> f32 {
    let (d, v) = (q[TIP] - q[BUTT], q[hand] - q[BUTT]);
    let k = (v.dot(d) / d.length_squared()).clamp(0., 1.);
    (v - d * k).length()
}
/// Bones of a hero when the legs have changed places.
const CROSSED: [usize; 14] = [0, 1, 2, 3, 4, 7, 8, 5, 6, 9, 10, 11, 12, 13];

fn sew(corners: &[[u8; 10]]) -> Mesh {
    let at: HashMap<(u8, u8), u32> = corners.iter().enumerate().map(|(i, c)| ((c[0], c[1]), i as u32)).collect();
    let mut faces = vec![];
    for c in corners {
        let (x, y) = (c[0], c[1]);
        if let (Some(&a), Some(&b), Some(&c), Some(&d)) = (at.get(&(x, y)), at.get(&(x + 1, y)), at.get(&(x, y + 1)), at.get(&(x + 1, y + 1))) {
            faces.extend([a, b, c, b, d, c]);
        }
    }
    let four = |k: usize| corners.iter().map(|c| [c[k], c[k + 1], c[k + 2], c[k + 3]]).collect::<Vec<_>>();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(CORNER, VertexAttributeValues::Uint8x4(corners.iter().map(|c| [c[0], c[1], 0, 0]).collect()))
        .with_inserted_attribute(BONE_OF, VertexAttributeValues::Uint8x4(four(2)))
        .with_inserted_attribute(SHARE, VertexAttributeValues::Unorm8x4(four(6)))
        .with_inserted_indices(Indices::U32(faces))
}
/// One square for everything that has no bones.
pub fn quad() -> Mesh {
    sew(&[[0, 0], [1, 0], [0, 1], [1, 1]].map(|[x, y]| [x, y, 0, 0, 0, 0, 255, 0, 0, 0]))
}

/// Reads assets/rig/figures.bin. Without it everybody is a stiff card, as in 12.0.
pub fn load(file: &[u8]) -> Option<HashMap<String, Rig>> {
    let mut at = 4;
    let mut take = |n: usize| {
        at += n;
        file.get(at - n..at)
    };
    let two = |b: &[u8]| u16::from_le_bytes([b[0], b[1]]) as usize;
    let real = |b: &[u8]| f32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    let mut all = HashMap::default();
    for _ in 0..two(take(2)?) {
        let n = take(1)?[0] as usize;
        let name = std::str::from_utf8(take(n)?).ok()?;
        let folk = name.ends_with("-figure");
        let name = format!("{}/{name}", if name == "hare" { "props" } else if folk { "folk" } else { "units" });
        let head = take(7)?;
        let (kind, poses, joints) = ([Kind::Beast, Kind::Moth, Kind::Hero][head[0] as usize % 3], head[1], head[2] as usize);
        let mut rig = Rig { kind, wide: real(&head[3..]), ground: CELL * [("units/hart", 0.98), ("props/hare", 0.94)].iter().find(|g| g.0 == name).map_or(0.961, |g| g.1), supple: if name == "units/hart" { 0.4 } else { 1. }, folk, frames: vec![] };
        for _ in 0..poses {
            let mut at = [Vec2::NAN; JOINTS];
            for (j, b) in take(joints * 8)?.chunks(8).enumerate().take(JOINTS) {
                at[j] = vec2(real(b), real(&b[4..]));
            }
            let n = two(take(2)?);
            let corners = take(n * 10)?.chunks(10).map(|c| c.try_into().unwrap()).collect();
            rig.frames.push(Frame { at, corners, mesh: None });
        }
        all.insert(name, rig);
    }
    Some(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Every sheet, from every pose to every other: a painted moment stays as painted, and no bone flies off in between.
    #[test]
    fn bones_hold_the_paint_together() {
        // The art is not in git: a bare checkout has nothing to look at.
        let Ok(file) = std::fs::read("assets/rig/figures.bin") else { return };
        let rigs = load(&file).expect("a whole file");
        let mut worst = (0., String::new());
        for (name, rig) in &rigs {
            for was in 0..rig.poses() {
                let still = rig.stand(&Puppet { was, now: was, h: 150., ..default() }, 1.).1;
                for (a, b) in still.iter().zip(&STILL) {
                    assert!((a.xy() - b.xy()).length() < 0.02 && (a.z - b.z).abs() < 1.5, "{name} {was}: {a} is not {b}");
                }
                for now in 0..rig.poses() {
                    for step in 0..20 {
                        let p = Puppet { was, now, mix: step as f32 / 19., h: 150., t: 3. + step as f32, look: 0.3, drag: vec2(9., 4.), ..default() };
                        let (shown, bones) = rig.stand(&p, -1.);
                        let (at, list) = (&rig.frames[shown as usize].at, [BEAST, MOTH, HERO][rig.kind as usize]);
                        let go = |bone: usize, q: Vec2| vec2(bones[bone * 2].dot(q.extend(1.).extend(0.)), bones[bone * 2 + 1].dot(q.extend(1.).extend(0.)));
                        for (i, a) in list.iter().enumerate() {
                            for (j, b) in list.iter().enumerate().skip(i + 1) {
                                for q in [a.0, a.1].into_iter().filter(|&q| (q == b.0 || q == b.1) && ![a.0, a.1, b.0, b.1].iter().any(|&q| at[q].is_nan())) {
                                    let gap = go(i, at[q]).distance(go(j, at[q]));
                                    if gap > worst.0 { worst = (gap, format!("{name} {was}>{now} at {step}, joint {q}")) }
                                }
                            }
                        }
                    }
                }
            }
        }
        // Where two bones meet they may part by a hair: the skin blends over it. A cell is 512 high.
        assert!(worst.0 < 10., "{worst:?}");
    }
}
