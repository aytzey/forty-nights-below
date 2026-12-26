//! The village moves: people at their work, beasts in the straw, and you on the stairs.
//! Nothing here is a rule. It only shows what the rules already know.
use crate::{battle::dressed, pages::*, paint::*, show::*, village::*};
use crate::kit::*;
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
const TALL: f32 = 206.;
const YARD: Vec2 = at(1235., 655.);
/// Where everybody works, and how tall they are beside you.
const POSTS: [(Vec2, f32); 4] = [(at(790., 262.), 0.74), (at(1212., 392.), 1.06), (at(470., 385.), 1.), (at(545., 668.), 0.7)];
/// Where the beasts of the Den spend an evening: most of them in the straw, the rest wherever it smells good.
const HAUNTS: [(Vec2, Vec2); 4] = [(at(540., 664.), vec2(26., 8.)), (at(1296., 424.), vec2(24., 5.)), (at(1396., 668.), vec2(20., 6.)), (at(622., 622.), vec2(20., 6.)),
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
/// What you hear after a piece is ordered: two more blows, and it is on you.
const STROKES: [(f32, &str); 3] = [(0.42, "anvil"), (0.84, "anvil"), (2.5, "wear")];
/// Words over somebody's head.
struct Bubble {
    who: Talker,
    text: String,
    got: Option<Good>,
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
    /// The hunt that comes next.
    key: i32,
    dice: Dice,
    pub t: f32,
    folk: Vec<Walker>,
    you: Walker,
    beasts: Vec<(Hunter, Walker)>,
    words: Vec<Bubble>,
    /// You were carried.
    fell: bool,
    /// Parts and gear when you last looked, and the piece Orrin made since, with its moment.
    stock: ([i32; 6], [Option<Item>; 3]),
    made: Option<(Item, f32)>,
    pub sounds: Vec<&'static str>,
}
impl Default for Town {
    fn default() -> Self {
        Self {
            key: -1, dice: Dice(7), t: 0., folk: POSTS.iter().map(|p| Walker::new(p.0, 1.)).collect(), you: Walker::new(YARD, -1.), beasts: vec![], words: vec![],
            fell: false, stock: default(), made: None, sounds: vec![],
        }
    }
}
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
        let key = run.hunt;
        if self.key == key { return }
        // Whoever opens an old winter finds everybody at home already.
        let climbs = self.key >= 0 || run.spoils.outcome.is_some();
        *self = Self { key, dice: Dice(run.seed ^ (key as u64) << 8), sounds: std::mem::take(&mut self.sounds), ..default() };
        for (i, w) in self.folk.iter_mut().enumerate() {
            w.start(Doing::Work, 5. + i as f32 * 2.);
        }
        self.fell = run.spoils.outcome == Some(Outcome::Dead);
        let pace = if self.fell { 170. } else { 250. };
        if climbs { self.you.at = STAIRS[0]; self.you.go(up(YARD + vec2(46., 0.)), pace) }
        let own: Vec<u32> = run.beasts.iter().map(|b| b.0.id).collect();
        for (n, h) in all(run).into_iter().enumerate() {
            let place = if let Some(i) = own.iter().position(|&o| o == h.id) { YARD + vec2(-62. - 84. * i as f32, 2. + 6. * i as f32) } else { self.spot(n - own.len()) };
            let mut w = Walker::new(place, 1.);
            if climbs && own.contains(&h.id) {
                w.at = STAIRS[1];
                w.go(up(place), pace);
            }
            self.beasts.push((h.clone(), w));
        }
        // Somebody has seen you.
        let mut when = if climbs { if self.fell { 4.2 } else { 3. } } else { 1. };
        for (f, text) in &run.folk.calls {
            self.words.push(Bubble { who: Talker::Folk(*f as usize), text: text.clone(), got: None, from: when, len: 6.5 });
            when += 3.2;
        }
        // Whoever stayed at home has been out, and shows what it found.
        for (h, got) in &run.camp.chores {
            self.words.push(Bubble { who: Talker::Beast(h.id), text: String::new(), got: Some(*got), from: when, len: 6. });
            when += 0.8;
        }
        if climbs {
            for i in 0..4 { self.folk[i].start(Doing::Greet, 3.4 + i as f32 * 0.4) }
            // Bly can't wait.
            self.folk[3].go(route(POSTS[3].0, at(1050., 662.)), 270.);
        }
    }
    /// The piece Orrin has just made, and how many seconds ago.
    pub fn made(&self) -> Option<(Item, f32)> {
        self.made.map(|m| (m.0, self.t - m.1))
    }
    /// You don't have to watch.
    pub fn skip(&mut self, run: &Run) {
        while self.climbs() { self.update(0.05, run) }
    }
    pub fn climbs(&self) -> bool {
        self.you.moves()
    }
    pub fn update(&mut self, dt: f32, run: &Run) {
        let was = self.t;
        self.t += dt;
        self.you.step(dt);
        // Three parts fewer, and something new on you: that was the anvil.
        let new = run.hero.worn.into_iter().flatten().find(|i| !self.stock.1.contains(&Some(*i)) && self.stock.0[i.gift as usize] - run.camp.parts[i.gift as usize] == PIECE);
        if let Some(i) = new { self.made = Some((i, self.t)) }
        // The first blow sounds with the click, the others follow it.
        if let Some((_, from)) = self.made { self.sounds.extend(STROKES.into_iter().filter(|s| (was..self.t).contains(&(from + s.0))).map(|s| s.1)) }
        self.stock = (run.camp.parts, run.hero.worn);
        if was < 0.4 && self.t >= 0.4 && self.you.moves() { self.sounds.push("step") }
        // Everybody goes about their evening.
        for i in 0..4 {
            let mut w = self.folk[i].clone();
            let done = w.step(dt);
            if done {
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
        // Beasts come, go, chase each other and sleep.
        let here: Vec<&Hunter> = all(run);
        let own: Vec<u32> = run.beasts.iter().map(|b| b.0.id).collect();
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
            let place = with.map(|i| YARD + vec2(-62. - 84. * i as f32, 2. + 6. * i as f32));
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
    fn pose(&self, w: &Walker, i: usize) -> (u32, u32, f32) {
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
        let mut things: Vec<(f32, Thing)> = (0..4).map(|h| (site(h).y, Thing::House(h))).collect();
        things.push((at(0., 340.).y, Thing::Prop("cart", at(500., 0.).x)));
        things.push((at(0., 612.).y, Thing::Prop("straw", at(600., 0.).x)));
        things.push((at(0., 622.).y, Thing::Prop("soup", at(1385., 0.).x)));
        things.extend((0..4).map(|i| (self.folk[i].at.y, Thing::Folk(i))));
        things.extend(self.beasts.iter().filter(|b| b.1.t >= 0. || b.1.at != STAIRS[0]).map(|b| (b.1.at.y, Thing::Beast(&b.0, &b.1))));
        things.push((self.you.at.y, Thing::You));
        things.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, thing) in things {
            match thing {
                Thing::House(h) => house_at(p, g, h),
                Thing::Prop(name, x) => {
                    let (y, s) = match name { "cart" => (at(0., 340.).y, 96.), "straw" => (at(0., 612.).y, 78.), _ => (at(0., 622.).y, 84.) };
                    p.pic(&format!("village/{name}"), x, y - s * 0.42, s, s, WHITE, 1.);
                    if name == "soup" { p.glow(x, y - 12., 110., 0xffa040, 0.35 + 0.08 * (g.now * 7.).sin()); smoke(p, g.now, x, y - 58., 0.6) }
                }
                Thing::Folk(i) => self.person(p, g, i),
                Thing::Beast(h, w) => {
                    let (sheet, size) = wear(h, p.art);
                    let (x, y) = (w.at.x, w.at.y);
                    let rise = climb(y);
                    ground_shadow(p, x, y, size * 0.42, rise);
                    let hop = if w.doing == Doing::Play && !w.moves() { (w.t * 9.).sin().abs() * 13. } else { 0. };
                    let mut f = figure(sheet, x, y + 4. - hop, size * 0.7 * far(y), w.face, g.now);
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
                    let own = run.beasts.iter().any(|b| b.0.id == h.id);
                    if own && !w.moves() { f.glow = (TEAL, 0.55) }
                    if p.inside(x, y - 26., 64., 62.) {
                        f.glow = (BONE, 0.8);
                        p.tip = Some((h.name.clone(), told(h) + if h.minas() { "\nIt was Mina's." } else { "" }));
                    }
                    dressed(p, &f, h, false);
                }
                Thing::You => {
                    let w = &self.you;
                    let rise = climb(w.at.y);
                    ground_shadow(p, w.at.x, w.at.y, 96., rise);
                    let mut f = figure(hero_sheet(run.hero.class), w.at.x, w.at.y + 4., 204. * far(w.at.y), if w.moves() { w.face } else { -1. }, g.now);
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
    fn person(&self, p: &mut Canvas, g: &crate::game::Game, i: usize) {
        let w = &self.folk[i];
        let (x, y, h) = (w.at.x, w.at.y, TALL * POSTS[i].1 * far(w.at.y));
        ground_shadow(p, x, y, h * 0.5, 1.);
        let mut f = figure(format!("folk/{}-figure", FACES[i]), x, y + 4., h, w.face, g.now + i as f32);
        (f.now, f.was, f.mix) = self.pose(w, i);
        if w.moves() { f.y -= (w.walked / 26. * 3.14).sin().abs() * 3. }
        // Mended iron flies.
        if i == 1 && w.doing == Doing::Work && !w.moves() && f.now == 2 && f.mix < 1. { p.glow(x + 26. * w.face, y - 22., 60., 0xffa040, 0.9 * (1. - f.mix) + 0.2) }
        // Whoever speaks stands in the light, and the others listen.
        let speaks = |i| self.words.iter().any(|b| b.who == Talker::Folk(i) && (b.from..b.from + b.len).contains(&self.t));
        f.light *= if speaks(i) { 1.5 } else if (0..4).any(speaks) { 0.95 } else { 1.15 };
        if speaks(i) { p.glow(x, y - h * 0.45, h * 2.4, 0xffc870, 0.6) }
        let over = g.menu.is_none() && p.hit(x, y - h * 0.4, h * 0.55, h * 0.86, crate::game::Cmd::Place([Place::Roads, Place::Forge, Place::Market, Place::Den][i]));
        if over { f.glow = (GOLD, 0.9) }
        p.puppet(&f);
        if over || speaks(i) { tag(p, x, y + 18., 17., GOLD, FOLK[i].name()) }
    }
    /// What is being said, over everything else.
    pub fn talk(&self, p: &mut Canvas) {
        let mut taken: Vec<Rect> = vec![];
        for b in &self.words {
            let k = self.t - b.from;
            if !(0. ..b.len).contains(&k) { continue }
            let head = match b.who {
                Talker::Folk(i) => self.folk[i].at - vec2(0., TALL * POSTS[i].1 * far(self.folk[i].at.y) * 0.9),
                Talker::Beast(id) => match self.beasts.iter().find(|w| w.0.id == id) { Some(w) => w.1.at - vec2(0., 96.), None => continue },
            };
            bubble(p, head, &b.text, b.got.as_ref(), span(k, 0., 0.18) * (1. - span(k, b.len - 0.4, 0.4)), &mut taken);
        }
    }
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
/// What somebody says, or the thing it holds up, on paper. The tail points at the head, and the rest leans towards the middle.
fn bubble(p: &mut Canvas, head: Vec2, text: &str, got: Option<&Good>, a: f32, taken: &mut Vec<Rect>) {
    let lines = if got.is_some() { vec![] } else { even(text, 25) };
    let long = lines.iter().map(|l| p.art.letters.line(0, 18., l).wide).fold(0., f32::max);
    let size = if got.is_some() { vec2(108., 104.) } else { vec2(long * 1.3 + 40., (lines.len() as f32 * 23. + 36.) * 1.42) };
    let mut flip = head.x > 800.;
    let side = if flip { -1. } else { 1. };
    let mut at = head + vec2(side * size.x * 0.21, -size.y * 0.5);
    // No room above: beside the head, and clear of the face.
    if at.y - size.y * 0.5 < 66. { at = vec2(head.x + side * size.x * if 66. + size.y * 0.78 > head.y + 12. { 0.6 } else { 0.38 }, 66. + size.y * 0.5) }
    // Nobody talks across somebody else.
    for _ in 0..4 {
        let Some(r) = taken.iter().find(|r| !r.intersect(Rect::from_center_size(at, size * 0.9)).is_empty()) else { break };
        if r.min.y > size.y { at.y = r.min.y - size.y * 0.5; continue }
        // The page ends up there: on the other side of the head.
        flip = !flip;
        at = vec2(head.x + size.x * if flip { -0.6 } else { 0.6 }, 66. + size.y * 0.5);
    }
    taken.push(Rect::from_center_size(at, size * 0.9));
    let y = at.y + (1. - a) * 10.;
    p.paper(at.x, y, size.x, size.y, flip, a);
    let mid = y - size.y * 0.115;
    if let Some(g) = got {
        let n = if let Good::Amber(n) = g { Some(*n) } else { None };
        good(p, g, at.x - if n.is_some() { 14. } else { 0. }, mid, 44., WHITE);
        if let Some(n) = n { p.written(at.x + 27., mid, 21., 0x3a2412, a, n) }
    }
    for (i, l) in lines.iter().enumerate() { p.written(at.x, mid + (i as f32 - (lines.len() - 1) as f32 * 0.5) * 23., 18., 0x2b1a10, a, l) }
}
/// Every beast that is at home, yours first.
fn all(run: &Run) -> Vec<&Hunter> {
    run.beasts.iter().map(|b| &b.0).chain(&run.camp.den).collect()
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
        run.camp.den = (50..54).map(|i| Hunter { id: i, ..run.wood[0].clone() }).collect();
        let mut t = Town::default();
        t.enter(&run);
        for i in 0..6000 {
            if i == 900 { run.camp.den.remove(0); }
            t.update(0.05, &run);
            assert!(t.folk.iter().chain(t.beasts.iter().map(|b| &b.1)).chain([&t.you]).all(|w| w.at.is_finite() && w.at.x > 100. && w.at.x < 1500. && w.at.y > 200. && w.at.y < 820.));
        }
        assert!(!t.you.moves() && t.beasts.len() == all(&run).len());
    }
    /// The village, its houses and the roads, in a poor winter and in a rich one, with the cursor everywhere.
    #[test]
    fn every_place_opens_and_leads_back() {
        use crate::game::{Cmd, Game, Page};
        let mut art = Art::new();
        let mut g = Game::open(std::env::temp_dir().join(format!("nights-home-{}/nights-14.json", std::process::id())));
        g.page = Page::Run;
        for (hunt, rich) in [(2, false), (8, true), (10, true), (HUNTS, false), (HUNTS, true)] {
            let mut run = Run::new(CLASSES[hunt as usize % 3], hunt as u64);
            let h = |id: usize| Hunter { id: 100 + id as u32, age: id as i32 % 5, second: Some(GIFTS[(id + 2) % 6]), ..Hunter::new(0, BODIES[id % 6], Some(GIFTS[id / 2 % 6])) };
            run.hunt = hunt;
            run.beasts.clear();
            if rich {
                (run.lessons, run.camp.parts, run.camp.amber) = ([9; 6], [7; 6], 400);
                run.wood = (0..12).map(h).collect();
                run.camp.den = (20..20 + BEDS).map(h).collect();
                run.beasts = vec![(h(30), true), (h(31), false)];
                run.camp.bag = Item::all().skip(3).take(14).collect();
                run.hero.worn = SLOTS.map(|slot| Some(Item { slot, gift: Gift::Swift }));
                run.hero.tools = vec![Tool::Snare; POCKETS];
            }
            // The morning after a night in which nothing happened.
            run.stage = Stage::Dusk(default());
            run.proceed();
            assert!(run.at_home());
            g.town.enter(&run);
            g.save.run = Some(run);
            for at in [Place::Village, Place::Den, Place::Market, Place::Forge, Place::Roads] {
                g.place = at;
                for i in 0..60 {
                    let corner = vec2(130., 838.);
                    let mouse = if i == 0 { corner } else { vec2(80. + 160. * (i % 10) as f32, 75. + 150. * (i / 10) as f32) };
                    (g.t, g.now) = (0.1 * i as f32, 3. + 0.1 * i as f32);
                    let run = g.save.run.as_mut().unwrap();
                    if i == 20 && at == Place::Forge && rich { assert!(run.forge(Item { slot: Slot::Charm, gift: Gift::Ember })) }
                    g.town.update(0.1, run);
                    let mut p = Canvas::new(&mut art, mouse, vec2(1600., 900.), 1.);
                    match at { Place::Village => village(&mut p, &g), Place::Den => den(&mut p, &g), Place::Market => market(&mut p, &g), Place::Forge => forge(&mut p, &g), Place::Roads => roads(&mut p, &g) }
                    assert!(p.sheet.corners.iter().all(|c| c.at[0].is_finite() && c.at[1].is_finite()));
                    if mouse == corner && at != Place::Village { assert_eq!(p.hot, Some(Cmd::Place(Place::Village))) }
                }
                while art.ready.try_recv().is_ok() {}
            }
            assert_eq!(g.town.made().is_some(), rich);
        }
    }
}
