//! The village moves: people at their work, beasts in the straw, and you on the stairs.
//! Nothing here is a rule. It only shows what the rules already know.
use crate::{pages::*, paint::*, show::*, village::*};
use bevy::prelude::*;
use nights_rules::*;

/// A place on the painting, in its own pixels.
const fn at(x: f32, y: f32) -> Vec2 {
    vec2(800. + (x - 836.) * 0.9665, 450. + (y - 470.5) * 0.9667)
}
/// Where feet can go: the middle of every platform, stairs, bridges, and the root over the way down.
const NODES: [Vec2; 21] = [
    at(400., 392.), at(800., 262.), at(1262., 392.), at(540., 650.), at(1240., 640.), at(320., 425.), at(395., 570.), at(560., 358.), at(670., 335.), at(765., 266.), at(925., 266.),
    at(1020., 335.), at(1130., 358.), at(1372., 425.), at(1290., 560.), at(640., 645.), at(740., 636.), at(838., 632.), at(937., 645.), at(1060., 655.), at(905., 672.),
];
const WAYS: [(usize, usize); 21] = [(0, 5), (5, 6), (6, 3), (0, 7), (7, 8), (8, 9), (9, 1), (1, 10), (10, 11), (11, 12), (12, 2), (2, 13), (13, 14), (14, 4), (3, 15), (15, 16), (16, 17), (17, 18), (18, 19), (19, 4), (18, 20)];
/// Up out of the light, one turn round the stairs.
const STAIRS: [Vec2; 6] = [at(880., 828.), at(790., 800.), at(762., 768.), at(766., 742.), at(800., 715.), at(860., 688.)];
/// How high the cell of somebody your size is.
const TALL: f32 = 148.;
const YARD: Vec2 = at(1235., 655.);
/// Where everybody works, and how tall they are beside you.
const POSTS: [(Vec2, f32); 4] = [(at(790., 262.), 0.74), (at(1212., 392.), 1.06), (at(470., 385.), 1.), (at(545., 668.), 0.7)];
/// Where the beasts of the Den spend an evening: most of them in the straw, the rest wherever it smells good.
const HAUNTS: [(Vec2, Vec2); 7] = [
    (at(530., 655.), vec2(34., 12.)), (at(610., 620.), vec2(34., 10.)), (at(545., 612.), vec2(30., 8.)), (at(1345., 662.), vec2(30., 9.)), (at(420., 432.), vec2(34., 7.)), (at(1290., 436.), vec2(30., 7.)), (at(1100., 632.), vec2(26., 7.)),
];

fn nearest(p: Vec2) -> usize {
    (0..NODES.len()).min_by(|&a, &b| NODES[a].distance(p).total_cmp(&NODES[b].distance(p))).unwrap()
}
/// The way there over stairs and bridges, last step first.
fn route(from: Vec2, to: Vec2) -> Vec<Vec2> {
    let (a, b) = (nearest(from), nearest(to));
    let mut way = vec![to];
    if a == b { return way; }
    let mut came = [usize::MAX; NODES.len()];
    let mut queue = std::collections::VecDeque::from([a]);
    came[a] = a;
    while let Some(n) = queue.pop_front() {
        for (x, y) in WAYS {
            let m = if x == n { y } else if y == n { x } else { continue };
            if came[m] == usize::MAX { came[m] = n; queue.push_back(m) }
        }
    }
    let mut n = b;
    while n != a { way.push(NODES[n]); n = came[n] }
    way.push(NODES[a]);
    way
}
fn up(to: Vec2) -> Vec<Vec2> {
    let mut way = route(NODES[18], to);
    way.extend(STAIRS.iter().rev());
    way
}
/// The higher platforms are farther away.
fn far(y: f32) -> f32 {
    0.84 + 0.16 * ((y - 250.) / 370.).clamp(0., 1.)
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Doing {
    Stand,
    Work,
    Greet,
    Nap,
    /// Hops on the spot.
    Play,
}
#[derive(Clone, Debug)]
struct Walker {
    at: Vec2,
    /// Steps still to take, the last one first.
    way: Vec<Vec2>,
    speed: f32,
    face: f32,
    walked: f32,
    doing: Doing,
    /// Seconds it has been doing that, and how long it will.
    t: f32,
    till: f32,
    /// Runs down the stairs and is gone.
    leaves: bool,
}
impl Walker {
    fn new(at: Vec2, face: f32) -> Self {
        Self { at, way: vec![], speed: 80., face, walked: 0., doing: Doing::Stand, t: 0., till: 2., leaves: false }
    }
    fn go(&mut self, way: Vec<Vec2>, speed: f32) {
        (self.way, self.speed, self.doing, self.t) = (way, speed, Doing::Stand, 0.);
    }
    fn start(&mut self, d: Doing, till: f32) {
        (self.doing, self.t, self.till) = (d, 0., till);
    }
    /// True once it has nothing left to do.
    fn step(&mut self, dt: f32) -> bool {
        let mut left = self.speed * dt;
        while let Some(&to) = self.way.last() {
            let gap = to - self.at;
            if gap.x.abs() > 1. { self.face = gap.x.signum() }
            let d = gap.length();
            if d > left {
                self.at += gap / d * left;
                self.walked += left;
                self.t = 0.;
                return false;
            }
            (self.at, left, self.walked) = (to, left - d, self.walked + d);
            self.way.pop();
        }
        self.t += dt;
        self.t > self.till
    }
    fn moves(&self) -> bool {
        !self.way.is_empty()
    }
}
/// Words over somebody's head.
struct Bubble {
    who: Talker,
    text: String,
    got: Option<Good>,
    good: bool,
    from: f32,
    len: f32,
}
#[derive(Clone, Copy, PartialEq)]
enum Talker {
    Folk(usize),
    Beast(u32),
}
/// Something that stands in the village, sorted by its feet.
enum Thing<'a> {
    House(usize),
    Prop(&'static str, f32),
    Folk(usize),
    Beast(&'a Hunter, &'a Walker),
    You,
}

pub struct Town {
    /// The visit and the night that are shown.
    key: (i32, i32),
    dice: Dice,
    pub t: f32,
    folk: Vec<Walker>,
    you: Walker,
    beasts: Vec<(Hunter, Walker)>,
    words: Vec<Bubble>,
    /// A house that is being built, and for how long.
    works: Option<(House, f32)>,
    /// Trust that has just grown.
    trust: [(u8, f32); 4],
    /// You were carried.
    fell: bool,
    /// It is the morning after a night at home.
    slept: bool,
    pub sounds: Vec<&'static str>,
    /// Whoever you are talking to stands still for it.
    pub host: Option<Folk>,
}
impl Default for Town {
    fn default() -> Self {
        Self {
            key: (-1, -1), dice: Dice(7), t: 0., folk: POSTS.iter().map(|p| Walker::new(p.0, 1.)).collect(), you: Walker::new(YARD, -1.), beasts: vec![], words: vec![],
            works: None, trust: [(0, 9.); 4], fell: false, slept: false, sounds: vec![], host: None,
        }
    }
}
/// How long a house takes.
pub const BUILDING: f32 = 3.6;

impl Town {
    fn roll(&mut self, from: f32, to: f32) -> f32 {
        from + (to - from) * self.dice.pick(1000) as f32 / 1000.
    }
    fn spot(&mut self, i: usize) -> Vec2 {
        let (a, r) = (self.roll(0., 6.28), self.roll(0.1, 1.));
        let (at, wide) = HAUNTS[i % HAUNTS.len()];
        at + vec2(a.cos(), a.sin()) * wide * r.sqrt()
    }
    /// The village comes up: you climb the stairs, or it is simply the next morning.
    pub fn enter(&mut self, run: &Run) {
        let key = (run.home.visits, run.night);
        if self.key == key { return }
        let climbs = self.key.0 != key.0 && !run.folk.since.slept;
        *self = Self { key, dice: Dice(run.seed ^ (key.0 as u64) << 8 ^ key.1 as u64), trust: run.folk.trust.map(|t| (t, 9.)), sounds: std::mem::take(&mut self.sounds), ..default() };
        for (i, w) in self.folk.iter_mut().enumerate() {
            w.start(Doing::Work, 5. + i as f32 * 2.);
        }
        let since = &run.folk.since;
        (self.fell, self.slept) = (climbs && since.foe.is_some(), since.slept);
        let pace = if self.fell { 170. } else { 250. };
        if climbs { self.you.at = STAIRS[0]; self.you.go(up(YARD + vec2(46., 0.)), pace) }
        // Whoever has something to tell comes up after you, one by one.
        let mut later = if climbs { 3.4 } else { 0.5 };
        let own: Vec<u32> = run.beast.iter().chain(&run.other).map(|b| b.0.id).collect();
        for (n, h) in all(run).into_iter().enumerate() {
            let place = if let Some(i) = own.iter().position(|&o| o == h.id) { YARD + vec2(-34. - 74. * i as f32, 2. + 6. * i as f32) } else { self.spot(n - own.len()) };
            let mut w = Walker::new(place, 1.);
            let news: Vec<&Tiding> = run.home.tidings.iter().filter(|t| t.who.as_ref().is_some_and(|w| w.id == h.id)).collect();
            if !news.is_empty() {
                w.at = STAIRS[0];
                w.go(up(place), 230.);
                // It waits below until it is its turn.
                w.t = -later;
                for (k, t) in news.into_iter().enumerate() {
                    self.words.push(Bubble { who: Talker::Beast(h.id), text: t.text.clone(), got: t.got.clone(), good: t.good, from: later + 2.4 + 4.2 * k as f32, len: 4.4 });
                }
                later += 2.6;
            } else if climbs && own.contains(&h.id) {
                w.at = STAIRS[1];
                w.go(up(place), pace);
            }
            self.beasts.push((h.clone(), w));
        }
        // Somebody has seen you.
        let mut when = if climbs { if self.fell { 4.2 } else { 3. } } else { 1. };
        for f in &run.folk.calls {
            let i = *f as usize;
            let Some(text) = run.home.talk.get(i) else { continue };
            self.words.push(Bubble { who: Talker::Folk(i), text: text.clone(), got: None, good: true, from: when, len: 6.5 });
            when += 3.2;
        }
        if climbs {
            for i in 0..4 { self.folk[i].start(Doing::Greet, 3.4 + i as f32 * 0.4) }
            // Bly can't wait, and on the first evening Edda stands at the stairs.
            if run.folk.calls.contains(&Folk::Bly) { self.folk[3].go(route(POSTS[3].0, at(1050., 662.)), 270.) }
            if run.folk.wish == 1 { self.folk[0].at = at(1112., 664.); self.folk[0].face = 1. }
        }
    }
    /// You don't have to watch.
    pub fn skip(&mut self) {
        while !self.you.way.is_empty() { self.update(0.1, None) }
    }
    pub fn build(&mut self, h: House) {
        self.works = Some((h, 0.));
        let i = Folk::Orrin as usize;
        let way = route(self.folk[i].at, site(h).0 + vec2(-52., 8.));
        let long = way.iter().zip(&way[1..]).map(|(a, b)| a.distance(*b)).sum::<f32>() + way.last().map_or(0., |w| w.distance(self.folk[i].at));
        self.folk[i].go(way, (long / 0.9).max(200.));
        self.words.retain(|w| w.who != Talker::Folk(i));
    }
    pub fn update(&mut self, dt: f32, run: Option<&Run>) {
        let was = self.t;
        self.t += dt;
        self.you.step(dt);
        if was < 0.4 && self.t >= 0.4 && self.you.moves() { self.sounds.push("step") }
        if let Some((_, t)) = &mut self.works {
            let old = *t;
            *t += dt;
            if [1., 1.45, 1.9, 2.35].iter().any(|&b| old < b && *t >= b) { self.sounds.push("anvil") }
            if *t > BUILDING { self.works = None }
        }
        // Everybody goes about their evening.
        for i in 0..4 {
            if self.host == Some(FOLK[i]) && self.works.is_none() { continue }
            let mut w = self.folk[i].clone();
            let done = w.step(dt);
            let busy = i == Folk::Orrin as usize && self.works.is_some();
            if busy {
                if !w.moves() { (w.doing, w.face) = (Doing::Work, 1.) }
            } else if done {
                let home = w.at.distance(POSTS[i].0) < 6.;
                match (w.doing, self.dice.pick(5)) {
                    _ if self.t < 6. && !home => w.start(Doing::Stand, 4.),
                    (Doing::Stand, _) if !home => w.go(route(w.at, POSTS[i].0), 80.),
                    // A word with somebody across the bridge.
                    (Doing::Work, 0) => { let to = POSTS[(i + 1 + self.dice.pick(3)) % 4].0 + vec2(-46., 10.); w.go(route(w.at, to), 80.); w.till = 6. }
                    (Doing::Work, _) => { let n = self.roll(2., 5.); w.start(Doing::Stand, n) }
                    _ => { let n = self.roll(7., 14.); w.start(Doing::Work, n); w.face = if i == 2 { -1. } else { 1. } }
                }
            }
            self.folk[i] = w;
        }
        let Some(run) = run else { return };
        for i in 0..4 {
            let now = run.folk.trust[i];
            self.trust[i] = if now > self.trust[i].0 { (now, 0.) } else { (now, self.trust[i].1 + dt) };
        }
        // Beasts come, go, chase each other and sleep.
        let here: Vec<&Hunter> = all(run);
        let own: Vec<u32> = run.beast.iter().chain(&run.other).map(|b| b.0.id).collect();
        for h in &here {
            if !self.beasts.iter().any(|b| b.0.id == h.id && !b.1.leaves) {
                let place = self.spot(here.len() - own.len() - 1);
                self.beasts.push(((*h).clone(), Walker::new(place, 1.)));
            }
        }
        for k in 0..self.beasts.len() {
            let (h, mut w) = self.beasts[k].clone();
            let gone = !here.iter().any(|o| o.id == h.id);
            if gone && !w.leaves {
                let mut way: Vec<Vec2> = STAIRS.to_vec();
                way.extend(route(w.at, NODES[18]));
                w.go(way, 260.);
                w.leaves = true;
            }
            if w.t < 0. { w.t = (w.t + dt).min(0.); self.beasts[k].1 = w; continue; }
            let done = w.step(dt);
            let with = own.iter().position(|&o| o == h.id);
            let bed = here.iter().position(|o| o.id == h.id).unwrap_or(0).saturating_sub(own.len());
            let place = with.map(|i| YARD + vec2(-34. - 74. * i as f32, 2. + 6. * i as f32));
            if let Some(p) = place.filter(|p| w.at.distance(*p) > 60. && !w.moves()) { w.go(route(w.at, p), 170.) }
            else if with.is_none() && !gone && !w.moves() && w.at.distance(HAUNTS[bed % HAUNTS.len()].0) > 130. { let p = self.spot(bed); w.go(route(w.at, p), 120.) }
            else if done && !gone {
                let friend = self.beasts.iter().position(|b| b.0.id != h.id && !own.contains(&b.0.id) && b.1.doing != Doing::Nap && !b.1.moves() && b.1.at.distance(w.at) < 160.);
                match self.dice.pick(8) {
                    0 | 1 => { let n = self.roll(8., 16.); w.start(Doing::Nap, n) }
                    2 if with.is_none() && friend.is_some() => { let to = self.beasts[friend.unwrap()].1.at + vec2(-46., 4.); w.go(vec![to], 150.); (w.doing, w.till) = (Doing::Play, 1.6) }
                    3 | 4 => w.start(Doing::Play, 1.2),
                    5 | 6 if with.is_none() => { let p = self.spot(bed); w.go(vec![p], 46.); w.till = 2. }
                    _ => { let n = self.roll(2., 6.); w.start(Doing::Stand, n); w.face = if self.dice.pick(2) == 0 { 1. } else { -1. } }
                }
            }
            self.beasts[k].1 = w;
        }
        self.beasts.retain(|b| !b.1.leaves || b.1.moves());
    }
    /// How much of the night is still over everything.
    pub fn dark(&self) -> f32 {
        if self.slept { 1. - span(self.t, 0.5, 0.7) } else { 0. }
    }
    /// Everybody has said what they came for.
    pub fn quiet(&self) -> bool {
        self.t > 3.4 && self.words.iter().all(|w| self.t > w.from + w.len * 0.6)
    }
    fn pose(&self, w: &Walker, i: usize) -> (u32, u32, f32) {
        if self.host == Some(FOLK[i]) && self.works.is_none() { return (3, 3, 1.) }
        if w.moves() {
            let k = w.walked / 26.;
            return if k as i32 % 2 == 0 { (4, 5, (k.fract() * 4.).min(1.)) } else { (5, 4, (k.fract() * 4.).min(1.)) };
        }
        let beat = |len: f32, share: f32| {
            let k = (w.t / len).fract();
            if k < share { (1, 2, (k * len * 9.).min(1.)) } else { (2, 1, ((k - share) * len * 9.).min(1.)) }
        };
        match w.doing {
            Doing::Work => match i { 0 => beat(1.1, 0.5), 1 => beat(0.95, 0.62), 2 => beat(6., 0.5), _ => beat(4.4, 0.6) },
            Doing::Greet => (3, 0, (w.t * 6.).min(1.)),
            _ => (0, 3, 1.),
        }
    }
    pub fn draw(&self, p: &mut Canvas, g: &crate::game::Game, run: &Run) {
        let home = &run.home;
        let mut things: Vec<(f32, Thing)> = HOUSES.iter().map(|&h| (site(h).0.y, Thing::House(h as usize))).collect();
        let stump = home.level(House::Forge) == 0;
        if stump { things.push((at(0., 393.).y, Thing::Prop("anvil", at(1248., 0.).x))) }
        things.push((at(0., 340.).y, Thing::Prop("cart", at(500., 0.).x)));
        things.push((at(0., 612.).y, Thing::Prop("straw", at(600., 0.).x)));
        things.push((at(0., 622.).y, Thing::Prop("soup", at(1385., 0.).x)));
        things.extend((0..4).map(|i| (self.folk[i].at.y, Thing::Folk(i))));
        things.extend(self.beasts.iter().filter(|b| b.1.t >= 0. || b.1.at != STAIRS[0]).map(|b| (b.1.at.y, Thing::Beast(&b.0, &b.1))));
        things.push((self.you.at.y, Thing::You));
        things.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, thing) in things {
            match thing {
                Thing::House(h) => {
                    let works = self.works.filter(|w| w.0 as usize == h).map(|w| w.1);
                    house_at(p, g, run, HOUSES[h], works);
                }
                Thing::Prop(name, x) => {
                    let (y, s) = match name { "anvil" => (at(0., 393.).y, 62.), "cart" => (at(0., 340.).y, 96.), "straw" => (at(0., 612.).y, 78.), _ => (at(0., 622.).y, 84.) };
                    p.pic(&format!("village/{name}"), x, y - s * 0.42, s, s, WHITE, 1.);
                    if name == "soup" { p.glow(x, y - 12., 110., 0xffa040, 0.35 + 0.08 * (g.now * 7.).sin()); smoke(p, g.now, x, y - 58., 0.6) }
                }
                Thing::Folk(i) => self.person(p, g, run, i),
                Thing::Beast(h, w) => {
                    let (sheet, size) = wear(h, p.art);
                    let (x, y) = (w.at.x, w.at.y);
                    let rise = climb(y);
                    ground_shadow(p, x, y, size * 0.3, rise);
                    let hop = if w.doing == Doing::Play && !w.moves() { (w.t * 9.).sin().abs() * 13. } else { 0. };
                    let mut f = figure(sheet, x, y + 4. - hop, size * 0.5 * far(y), w.face, g.now);
                    f.fade = rise;
                    if w.moves() {
                        let k = w.walked / 34.;
                        (f.now, f.was, f.mix) = if k as i32 % 2 == 0 { (4, 5, (k.fract() * 3.).min(1.)) } else { (5, 4, (k.fract() * 3.).min(1.)) };
                        f.y -= (k.fract() * 3.14).sin() * 4.;
                    } else if w.doing == Doing::Nap {
                        f.now = 3;
                        for z in 0..2 {
                            let k = (g.now * 0.35 + z as f32 * 0.5 + h.id as f32 * 0.3).fract();
                            p.glyph(Icon::Sleep, x + 16. + k * 14., y - 44. - k * 30., 16. + k * 8., 16. + k * 8., MILK, (k * 3.14).sin() * 0.7);
                        }
                    } else if hop > 7. { f.now = 2 }
                    let own = run.beast.iter().chain(&run.other).any(|b| b.0.id == h.id);
                    if own && !w.moves() { f.glow = (TEAL, 0.55) }
                    if p.inside(x, y - 26., 64., 62.) {
                        f.glow = (BONE, 0.8);
                        // What it told you when it came up can be asked again.
                        let news: String = home.tidings.iter().filter(|t| t.who.as_ref().is_some_and(|w| w.id == h.id)).map(|t| format!("\n{}", t.text)).collect();
                        let more = if h.minas() { "\nIt always finds the way home." } else { "" };
                        p.tip = Some((format!("{}, {}", h.name, temper(h).name().to_lowercase()), told(h) + more + &news));
                    }
                    p.puppet(&f);
                }
                Thing::You => {
                    let w = &self.you;
                    let rise = climb(w.at.y);
                    ground_shadow(p, w.at.x, w.at.y, 70., rise);
                    let mut f = figure(hero_sheet(run.hero.class), w.at.x, w.at.y + 4., 144. * far(w.at.y), if w.moves() { w.face } else { -1. }, g.now);
                    f.fade = rise;
                    if w.moves() && self.fell {
                        // Dragged by the collar.
                        (f.now, f.face) = (5, -w.face);
                        f.y += (w.walked / 9.).sin() * 2.;
                    } else if w.moves() {
                        let k = w.walked / 22.;
                        let steps = [6, 7, 8, 7];
                        (f.now, f.was, f.mix) = (steps[k as usize % 4], steps[(k as usize + 3) % 4], (k.fract() * 2.5).min(1.));
                    }
                    p.puppet(&f);
                }
            }
        }
    }
    fn person(&self, p: &mut Canvas, g: &crate::game::Game, run: &Run, i: usize) {
        let w = &self.folk[i];
        let (x, y, h) = (w.at.x, w.at.y, TALL * POSTS[i].1 * far(w.at.y));
        ground_shadow(p, x, y, h * 0.5, 1.);
        let mut f = figure(format!("folk/{}-figure", FACES[i]), x, y + 4., h, w.face, g.now + i as f32);
        (f.now, f.was, f.mix) = self.pose(w, i);
        if w.moves() { f.y -= (w.walked / 26. * 3.14).sin().abs() * 3. }
        // Mended iron flies.
        if i == 1 && w.doing == Doing::Work && !w.moves() && f.now == 2 && f.mix < 1. { p.glow(x + 26. * w.face, y - 22., 60., 0xffa040, 0.9 * (1. - f.mix) + 0.2) }
        let over = g.menu.is_none() && p.hit(x, y - h * 0.4, h * 0.55, h * 0.86, crate::game::Cmd::Talk(FOLK[i]));
        if over { f.glow = (GOLD, 0.9) }
        p.puppet(&f);
        let top = y - h * 0.86;
        if over { tag(p, x, y + 16., 17., GOLD, FOLK[i].name()) }
        else if !w.moves() && !self.words.iter().any(|b| b.who == Talker::Folk(i) && self.t < b.from + b.len) {
            if wants(run, FOLK[i]) { mark(p, x + h * 0.2, top - 8., g.now + i as f32) } else if run.scene(FOLK[i]).is_some() { hint(p, x + h * 0.2, top - 8., g.now + i as f32) }
        }
        let risen = self.trust[i].1;
        if risen < 2.4 {
            let a = span(risen, 0., 0.2) * (1. - span(risen, 1.8, 0.6));
            p.glow(x, top - 10. - risen * 14., 90., GOLD, 0.8 * a);
            p.glyph(Icon::Dot, x, top - 10. - risen * 14., 18., 18., GOLD, a);
        }
    }
    /// What is being said, over everything else.
    pub fn talk(&self, p: &mut Canvas) {
        let mut taken: Vec<Rect> = vec![];
        for b in &self.words {
            let k = self.t - b.from;
            if !(0. ..b.len).contains(&k) { continue }
            let head = match b.who {
                Talker::Folk(i) => self.folk[i].at - vec2(0., TALL * POSTS[i].1 * far(self.folk[i].at.y) * 0.9),
                Talker::Beast(id) => match self.beasts.iter().find(|w| w.0.id == id) { Some(w) => w.1.at - vec2(0., 74.), None => continue },
            };
            bubble(p, head, if let Talker::Folk(i) = b.who { FOLK[i].name() } else { "" }, &b.text, b.got.as_ref(), b.good, span(k, 0., 0.18) * (1. - span(k, b.len - 0.4, 0.4)), &mut taken);
        }
    }
}
/// Somebody has a job for you, or waits for what you carry.
pub fn wants(run: &Run, f: Folk) -> bool {
    run.wish().is_some_and(|w| w.0 == f && w.1) || run.home.orders.iter().any(|o| o.folk == f && run.fills(o).is_some())
}
/// Out of the light, step by step.
fn climb(y: f32) -> f32 {
    span(STAIRS[0].y - y, 0., 40.)
}
pub fn smoke(p: &mut Canvas, now: f32, x: f32, y: f32, k: f32) {
    for i in 0..4 {
        let a = (now * 0.16 + i as f32 * 0.25).fract();
        let s = (40. + 90. * a) * k;
        p.pic("gen/glow", x + (a * 5. + i as f32).sin() * 7. + a * 26., y - a * 84. * k, s, s * 0.9, 0xc9d3dc, 0.4 * (a * 3.14).sin());
    }
}
#[expect(clippy::too_many_arguments)]
fn bubble(p: &mut Canvas, head: Vec2, name: &str, text: &str, got: Option<&Good>, good_news: bool, a: f32, taken: &mut Vec<Rect>) {
    let lines = wrap(text, 34);
    let wide = lines.iter().map(|l| l.chars().count()).max().unwrap_or(1) as f32 * 8.6 + 34. + if got.is_some() { 54. } else { 0. };
    let tall = lines.len() as f32 * 22. + if name.is_empty() { 20. } else { 40. };
    let tall = if got.is_some() { tall.max(72.) } else { tall };
    let x = head.x.clamp(wide * 0.5 + 16., 1584. - wide * 0.5);
    // The wish has the right corner.
    let lid = if x + wide * 0.5 > 1160. { 172. } else { 66. };
    let mut y = (head.y - 16. - tall * 0.5).max(tall * 0.5 + lid);
    // Nobody talks across somebody else.
    while let Some(r) = taken.iter().find(|r| !r.intersect(Rect::from_center_size(vec2(x, y), vec2(wide + 8., tall + 8.))).is_empty()) { y = r.min.y - tall * 0.5 - 14. }
    taken.push(Rect::from_center_size(vec2(x, y), vec2(wide, tall)));
    let y = y + (1. - a) * 8.;
    p.rect(x, y, wide + 3., tall + 3., if good_news { 0x8f7446 } else { 0x9a4a3c }, 0.95 * a);
    p.rect(x, y, wide, tall, 0x0d1c25, 0.96 * a);
    p.glyph(Icon::Dot, head.x.clamp(x - wide * 0.5 + 14., x + wide * 0.5 - 14.), y + tall * 0.5 + 7., 9., 9., 0x0d1c25, a);
    let mut mid = x;
    if let Some(g) = got {
        good(p, g, x - wide * 0.5 + 34., y, 52., WHITE);
        mid += 27.;
    }
    let mut line = y - tall * 0.5 + 21.;
    if !name.is_empty() { p.whisper(mid, line, 16., GOLD, a, name); line += 21. }
    for l in &lines { p.whisper(mid, line, 16.5, BONE, a, l); line += 22. }
}
/// Every beast that is at home, yours first.
fn all(run: &Run) -> Vec<&Hunter> {
    run.beast.iter().chain(&run.other).map(|b| &b.0).chain(run.home.den.iter().map(|k| &k.h)).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn everybody_finds_a_way_and_an_evening_never_stops() {
        for a in NODES { for b in NODES { assert_eq!(route(a, b)[0], b) } }
        for i in 0..NODES.len() { assert!(WAYS.iter().any(|w| w.0 == i || w.1 == i)) }
        let mut run = Run::new(Class::Lal, 3);
        run.stage = Stage::Home;
        run.home.visits = 1;
        run.home.den = (50..55).map(|i| Kin { h: Hunter { id: i, ..run.pack[0].clone() }, tired: 0 }).collect();
        let mut t = Town::default();
        t.enter(&run);
        for i in 0..6000 {
            if i == 900 { run.home.den.remove(0); }
            if i == 1500 { t.build(House::Market) }
            t.update(0.05, Some(&run));
            assert!(t.folk.iter().chain(t.beasts.iter().map(|b| &b.1)).chain([&t.you]).all(|w| w.at.is_finite() && w.at.x > 100. && w.at.x < 1500. && w.at.y > 200. && w.at.y < 820.));
        }
        assert!(!t.you.moves() && t.beasts.len() == all(&run).len() && t.works.is_none() && t.quiet());
    }
}
