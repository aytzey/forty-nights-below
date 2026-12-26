//! How a scene and an Elder's great moment play out in the picture.
use super::*;

/// How long the herd needs to run through its row, and until its first stag has crossed it.
pub const HERD: f32 = 1.5;
const FRONT: f32 = 0.5;
/// How long everybody holds their breath when an Elder rears: it shakes the blow off, stands up, and the ground it will hit lights up.
pub const REAR: f32 = 1.55;
const STANDS: f32 = 0.34;
/// From here on the hexes light up, the near ones first, for so long.
const LIGHTS: (f32, f32) = (0.55, 0.42);
/// A great deed: how long it rises, and how long the wave runs until it has crossed the whole valley.
const RISES: f32 = 0.45;
const WAVE: f32 = 0.36;
pub const VALLEY: f32 = 1420.;
/// How long the eyes of the second wave are there before the first of them comes.
pub const EYES: f32 = 0.55;

/// The one thing only an Elder can do, while it happens.
pub struct Great {
    pub at: Vec2,
    pub hexes: Vec<Hex>,
    pub body: Body,
    pub age: f32,
}
impl Great {
    /// How far the wave has run.
    pub fn front(&self) -> f32 { (self.age - RISES) / WAVE * VALLEY }
    /// 0 to 1 while it rises.
    pub fn risen(&self) -> f32 { (self.age / RISES).min(1.) }
    /// How far the wave has to run to get to a hex. The board is seen from the side.
    pub fn way_to(&self, h: Hex) -> f32 { ((spot(h) - self.at) * vec2(1., 1.5)).length() }
}
/// Everybody who was still in the wood, coming at once.
pub struct Tide {
    /// Where on the page the eyes of each open.
    pub eyes: Vec<Vec2>,
    pub age: f32,
    /// How many have come out.
    pub out: usize,
}

/// What the picture shows of the scene. It runs behind the rules while the night plays.
pub struct Staged {
    pub tiles: Vec<Tile>,
    pub play: Option<Play>,
    /// Seconds since the last gust, run, roar and rearing.
    pub gust: f32,
    pub herd: (Vec<Hex>, usize, f32),
    pub roar: f32,
    pub rear: (u32, f32),
    /// What it marks, the near hexes first.
    pub lights: Vec<Hex>,
    pub great: Option<Great>,
    /// Ground that has just become something else, and for how long.
    pub fresh: Vec<(Hex, f32)>,
}
impl Staged {
    pub(super) fn new(f: &Fight) -> Self {
        Self { tiles: f.board.tiles.clone(), play: f.play.clone(), gust: 9., herd: (vec![], 0, 9.), roar: 9., rear: (f.units.iter().find(|u| u.rages()).map_or(u32::MAX, Unit::id), 9.), lights: vec![], great: None, fresh: vec![] }
    }
    pub(super) fn update(&mut self, dt: f32) {
        if let Some(g) = &mut self.great { g.age += dt }
        if self.great.as_ref().is_some_and(|g| g.age > RISES + WAVE + 0.35) { self.great = None }
        for t in [&mut self.gust, &mut self.herd.2, &mut self.roar, &mut self.rear.1].into_iter().chain(self.fresh.iter_mut().map(|x| &mut x.1)) { *t += dt }
        self.fresh.retain(|x| x.1 < 0.8);
    }
    pub(super) fn sweeping(&self) -> bool { self.great.is_some() }
    /// Seconds since the `i`th hex it marks lit up.
    pub fn lit(&self, i: usize) -> f32 { self.rear.1 - LIGHTS.0 - LIGHTS.1 * i as f32 / self.lights.len() as f32 }
    /// You have seen this one rear, and it has not struck yet.
    pub fn reared(&self, u: &Unit) -> bool {
        u.rages() && self.rear.0 == u.id() && self.rear.1 > 0.9
    }
    /// How far a new rock has come out of the ground, 0 to 1.
    pub fn grown(&self, h: Hex) -> f32 {
        self.fresh.iter().find(|x| x.0 == h).map_or(1., |x| ease(x.1 / 0.35))
    }
}
/// The way a direction points on the page.
pub fn way(dir: usize) -> Vec2 {
    let h = Hex(4, 2);
    (spot(h.step(dir)) - spot(h)).normalize()
}
impl Show {
    /// While the wind blows, the herd runs or a great deed rolls over the board, everybody moves at once.
    pub(super) fn swept(&self) -> bool {
        self.stage.gust < 0.9 || self.stage.herd.2 < HERD || self.stage.sweeping()
    }
    /// How dark it gets around whoever this moment belongs to.
    pub(super) fn gloom(&self) -> f32 {
        if self.stage.great.as_ref().is_some_and(|g| g.age < RISES + 0.1) { 0.62 } else if self.stage.rear.1 < REAR - 0.25 { 0.5 } else if self.tide.is_some() { 0.66 } else if self.enter.is_some_and(|e| e.1 > 0.) || self.focus.2 > 0. && self.word.is_some_and(|w| w.2 < 1.) { 0.34 } else if self.spark.is_some() && self.over.is_none() { 0.5 } else { 0. }
    }
    /// The wood in the dark, before the second wave: eyes over the edge of the board, each about where it will come from.
    pub(super) fn rise(&mut self, h: Hex) {
        let hexes: Vec<Hex> = [h].into_iter().chain(self.queue.iter().map_while(|e| if let Event::Come(_, h) = e { Some(*h) } else { None })).collect();
        let mut eyes: Vec<Vec2> = vec![];
        for h in hexes {
            let at = far(spot(h)).0;
            let mut e = vec2(at.x + if h.0 > 5 { 70. } else { 0. }, 318. - 26. * self.roll()).clamp(vec2(120., 280.), vec2(1520., 330.));
            // No two look out of the same hole.
            while eyes.iter().any(|o| (o.x - e.x).abs() < 112.) { e.x -= 114. }
            eyes.push(e);
        }
        for a in self.units.iter_mut().chain([&mut self.hero]) { a.glance(spot(h), 1.) }
        let n = eyes.len();
        self.tide = Some(Tide { eyes, age: 0., out: 0 });
        self.let_go();
        self.cue("gece", 0.5, 0.8);
        for i in 0..n.min(4) { self.late_cue(0.1 * i as f32, "latch", 0.2 + 0.1 * i as f32, 0.7, 0.) }
        // It rolls nearer.
        for i in 0..3 { self.late_cue(0.18 * i as f32, "sars", 0.16 + 0.16 * i as f32, 1.5 - 0.25 * i as f32, 0.) }
    }
    /// What goes on by itself: an entrance, hexes that light up, a wave that runs, and the way home.
    pub(super) fn deeds(&mut self, slow: f32, dt: f32, f: &Fight) {
        if let Some((id, t)) = self.enter {
            let now = t + dt;
            self.enter = Some((id, now)).filter(|_| now < 0.95);
            if let Some((at, heart)) = self.actor(Who::Unit(id)).map(|a| (a.at, a.hunter.as_ref().is_some_and(|h| h.body == Body::Hart))) {
                if t <= 0. && now > 0. {
                    self.close_in(at, 1.26, 0.4, 0.55);
                    self.focus = (Some(Who::Unit(id)), None, 1.2);
                }
                if t <= 0.36 && now > 0.36 {
                    if let Some(a) = self.actor(Who::Unit(id)) {
                        a.act(&[(0., Pose::Call), (0.62, Pose::Rest)]);
                        a.spring = 1.6;
                    }
                    self.call(id, Mood::Call, 0.75, if heart { 0.8 } else { 0.62 }, 0.);
                    self.roar(at, if heart { fx::LEAF } else { fx::DUST });
                }
            }
        }
        let Staged { rear, lights, .. } = &self.stage;
        if rear.1 < REAR + 0.3 && !lights.is_empty() {
            let (id, n) = (rear.0, (0..lights.len()).filter(|&i| self.stage.lit(i) > 0.).count());
            let on = lights[..n].to_vec();
            if let Some(m) = self.marks.iter_mut().find(|m| m.0 == id && m.1.len() < n) {
                // Few clicks for many hexes.
                let tick = m.1.len() * 6 / lights.len() != n * 6 / lights.len();
                m.1 = on;
                if tick { self.cue("latch", 0.4, 0.8) }
            }
        }
        if let Some(g) = &self.stage.great {
            let (at, body, now, was) = (g.at, g.body, g.front(), g.front() - slow / WAVE * VALLEY);
            let reached: Vec<Hex> = g.hexes.iter().copied().filter(|&h| (was..now).contains(&g.way_to(h))).collect();
            if was <= 0. && now > 0. {
                // It comes down, and for a blink nothing moves.
                self.stop = if self.calm { 0. } else { 0.1 };
                self.shake = 1.9;
                self.kick(vec2(0., 1.), 18.);
                self.puff(fx::CRACK, at + vec2(0., 10.), (320., 470.), 0.7, 0., 0.9);
                if body == Body::Hart { self.leaves(at) } else { self.burst(at, 26, 420., &[deed(body).1, BONE], 200.) }
            }
            for &h in &reached { self.answer(h, body) }
            self.marks.iter_mut().for_each(|m| m.1.retain(|h| !reached.contains(h)));
        }
        // The hunt is over: a cheer, and then home, whoever is yours with you.
        if let Some((Outcome::Goal, t)) = self.over && t - dt <= 0.75 && t > 0.75 {
            for a in self.units.iter_mut().filter(|a| a.friend && a.gone.is_none()).chain([&mut self.hero]) { a.homeward(&f.board) }
        }
    }
    /// It calls: a ring from its feet, and what lies there jumps.
    pub(super) fn roar(&mut self, at: Vec2, cell: u8) {
        for i in 0..2 { self.rings.push(Ring { at, col: GOLD, size: 330. + 190. * i as f32, age: -0.1 * i as f32 }) }
        self.shed(at, vec2(0., -1.), cell, if cell == fx::LEAF { 16 } else { 5 }, 420., 26.);
        self.shake = self.shake.max(0.9);
    }
    /// The Hart shakes its crown: all its leaves at once, low over the ground.
    fn leaves(&mut self, at: Vec2) {
        for i in 0..76 {
            let (r, s, l) = (self.roll(), self.roll(), self.roll());
            let v = Vec2::from_angle((i as f32 + r) * 0.0827) * vec2(1., 0.62) * (900. + 1500. * s);
            self.bits.push(Bit { at: at + v * 0.03 - vec2(0., 24. + 40. * l), v, col: WHITE, size: 11. + 9. * r, age: 0., life: 0.7 + 0.6 * l, fall: 0., cell: Some(fx::LEAF), angle: 6.3 * l, spin: 9. - 18. * s, floor: 9999. });
        }
    }
    /// What the ground does when the wave gets there.
    fn answer(&mut self, h: Hex, body: Body) {
        let (at, k) = (spot(h), 0.8 + 0.4 * self.roll());
        let (cell, col) = deed(body);
        self.puff(cell, at - vec2(0., 14.), (34. * k, 92. * k), if cell == fx::DUST { 0.6 } else { 0.9 }, if cell == fx::LEAF { 6.3 * k } else { 0. }, 0.42);
        self.burst(at, 3, 190., &[col, BONE], 320.);
    }
    pub(super) fn set_stage(&mut self, f: &Fight) {
        self.stage.play.clone_from(&f.play);
    }
    /// Starts one of the scene's own events.
    pub(super) fn begin_scene(&mut self, e: Event, f: &Fight) -> f32 {
        match e {
            Event::Gust(dir) => {
                self.part();
                self.stage.gust = 0.;
                self.kick(way(dir), 12.);
                self.cue("swish", 0.8, 0.45);
                self.cue("swish", 0.6, 0.62);
                0.2
            }
            Event::Herd(row, dir) => {
                self.part();
                self.stage.herd = (row, dir, 0.);
                self.cue("sars", 0.8, 1.2);
                self.shake = 1.;
                FRONT
            }
            Event::Turf(hexes, t) => {
                self.part();
                for h in hexes {
                    let c = spot(h);
                    self.stage.tiles[h.idx()] = t;
                    self.stage.fresh.push((h, 0.));
                    self.flames.retain(|&o| o != h);
                    match t {
                        Tile::Water => {
                            self.puff(fx::CROWN, c - vec2(0., 20.), (90., 180.), 0.8, 0., 0.45);
                            self.shed(c, vec2(0., -1.), fx::DROP, 3, 320., 16.);
                        }
                        Tile::Pit => {
                            // The far end goes first, and no two clouds are alike.
                            let (late, big) = (0.12 * self.roll() + c.x * 0.0001, 0.7 + 0.6 * self.roll());
                            let at = c + vec2(40. * self.roll() - 20., 14. * self.roll());
                            let angle = 0.5 * self.roll() - 0.25;
                            self.puffs.push(Puff { cell: fx::DUST, at, size: (70. * big, 190. * big), flat: 0.6, angle, age: -late, life: 0.5, under: false });
                            self.burst(c, 6, 130., &[0x5a4a38, 0x8a7a5c, 0x2a3b4a], 900.);
                        }
                        _ => {
                            self.puff(fx::DUST, c + vec2(0., 14.), (90., 190.), 0.55, 0., 0.45);
                            self.burst(c, 9, 230., &[0xcbbd98, 0x8a7a5c], 700.);
                        }
                    }
                }
                self.shake = self.shake.max(1.3);
                self.cue(if t == Tile::Water { "plunge" } else { "sars" }, 0.8, 0.9);
                if t != Tile::Water { self.cue("slam", 0.6, 0.6) }
                0.4
            }
            Event::Rouse(h) => {
                if let Some(p) = &mut self.stage.play { p.awake = true }
                self.rings.push(Ring { at: spot(h), col: CORAL, size: 520., age: 0. });
                self.cue("yelp", 0.7, 0.42);
                self.shake = self.shake.max(0.6);
                0.3
            }
            Event::Roar(h) => {
                self.part();
                self.from = spot(h);
                self.stage.roar = 0.;
                if let Some(p) = &mut self.stage.play { p.awake = false }
                self.cue("yelp", 0.8, 0.36);
                self.cue("slam", 0.8, 0.55);
                self.shake = 1.5;
                self.puffs.push(Puff { cell: fx::CRACK, at: spot(h) + vec2(0., 8.), size: (300., 640.), flat: 0.7, angle: 0., age: -0.16, life: 0.8, under: true });
                for i in 0..12 {
                    let d = Vec2::from_angle(i as f32 * 0.524) * vec2(270., 150.);
                    self.puffs.push(Puff { cell: fx::DUST, at: spot(h) + d, size: (80., 180.), flat: 0.6, angle: 0., age: -0.18, life: 0.45, under: false });
                }
                0.22
            }
            Event::Emerge(id, h) => {
                if let Some(u) = f.unit(id) {
                    let mut a = Actor::new(Who::Unit(id), Some(u.hunter.clone()), h, u.max_hp, u.max_hp);
                    a.at = spot(h) + vec2(0., 20.);
                    a.travel([spot(h)], 0.3, 70.);
                    a.act(&[(0., Pose::Leap), (0.3, Pose::Rest)]);
                    self.units.push(a);
                }
                self.puff(fx::DUST, spot(h) + vec2(0., 12.), (90., 190.), 0.55, 0., 0.4);
                self.burst(spot(h), 14, 240., &[0x6a5136, 0x3d2e20, 0xcbbd98], 800.);
                self.cue("yelp", 0.5, 1.2);
                0.3
            }
            Event::Stuck(h) => {
                self.rings.push(Ring { at: spot(h), col: GOLD, size: 190., age: 0. });
                self.puff(fx::DUST, spot(h) + vec2(0., 16.), (70., 140.), 0.5, 0., 0.35);
                self.cue("thud", 0.5, 0.7);
                if let Some(a) = self.units.iter_mut().chain([&mut self.hero]).find(|a| a.hex == h && !a.down()) { a.hop(20.) }
                0.35
            }
            Event::Rear(id, mut hexes) => {
                self.part();
                let who = Who::Unit(id);
                let at = self.actor(who).map_or(vec2(800., 450.), |a| {
                    (a.winding, a.dazed) = (true, false);
                    // It shakes the blow off like water, and then it stands up.
                    a.lean(&[(0., vec2(-15., 0.), 42.), (0.07, vec2(15., 0.), 42.), (0.07, vec2(-12., 0.), 42.), (0.07, vec2(9., 0.), 42.), (0.07, Vec2::ZERO, 24.)]);
                    a.act(&[(0., Pose::Wind), (STANDS, Pose::Hurt), (0.36, Pose::Call), (0.5, Pose::Rest)]);
                    a.at
                });
                let fur = self.actor(who).and_then(|a| a.hunter.as_ref()).map_or(fx::FUR, |h| stuff(h.body).0);
                self.shed(at, vec2(0., -1.), fur, 10, 300., 20.);
                self.stage.rear = (id, 0.);
                hexes.sort_by(|a, b| spot(*a).distance(at).total_cmp(&spot(*b).distance(at)));
                self.marks.retain(|m| m.0 != id);
                self.marks.push((id, vec![], 1.));
                self.stage.lights = hexes;
                self.focus = (Some(who), None, REAR);
                self.let_go();
                self.close_in(at, 1.28, 0.25, REAR - 0.6);
                self.cue("fur", 0.6, 0.7);
                self.cue("nightfall", 0.6, 0.8);
                self.call(id, Mood::Call, 0.9, 0.55, STANDS);
                self.late_cue(STANDS, "slam", 0.7, 0.55, 1.2);
                for i in 0..3 { self.rings.push(Ring { at, col: CORAL, size: 300. + 260. * i as f32, age: -STANDS - 0.09 * i as f32 }) }
                for o in self.units.iter_mut().filter(|o| o.id() != id).chain([&mut self.hero]) {
                    o.glance(at, REAR);
                    if !o.down() { o.act(&[(STANDS, Pose::Hurt), (0.3, Pose::Rest)]) }
                }
                REAR
            }
            Event::Great(id, hexes) => {
                let who = Who::Unit(id);
                self.strikes(who);
                (self.look, self.spent) = (None, None);
                let Some(a) = self.actor(who) else { return 0. };
                (a.winding, a.flash) = (false, 0.);
                a.act(&[(0., Pose::Wind), (0.1, Pose::Hurt), (RISES - 0.17, Pose::Hit), (0.55, Pose::Rest)]);
                a.travel([a.at], RISES, 88.);
                let (at, body) = (a.at, a.hunter.as_ref().map_or(Body::Boar, |h| h.body));
                self.stage.great = Some(Great { at, hexes, body, age: 0. });
                self.focus = (Some(who), None, RISES + 0.3);
                self.let_go();
                self.close_in(at, 1.2, RISES * 0.8, 0.12);
                self.call(id, Mood::Call, 0.8, 0.6, 0.05);
                self.late_cue(RISES, "sars", 0.9, 0.8, 0.);
                self.late_cue(RISES, "slam", 0.9, 0.5, 0.);
                self.late_cue(RISES + 0.05, match body { Body::Moth => "buyu", Body::Toad => "plunge", Body::Newt => "blaze", Body::Hart => "leave", _ => "stone" }, 0.7, 0.8, 0.);
                // The wave takes the first of them along.
                RISES + 0.1
            }
            _ => 0.,
        }
    }
}
/// What a great deed throws up from the ground, and the colour of its wave.
pub fn deed(b: Body) -> (u8, u32) {
    match b {
        Body::Moth => (fx::MOON, 0xb58cff),
        Body::Newt => (fx::EMBER, 0xff8a3c),
        Body::Toad => (fx::CROWN, 0x5ce0cf),
        Body::Hart => (fx::LEAF, GOLD),
        _ => (fx::DUST, 0xffe2b0),
    }
}
impl Actor {
    /// Around the rocks and the water to the left edge, and out of the picture.
    fn homeward(&mut self, board: &Board) {
        let map = board.flood(self.hex, false, |_| false);
        let out = Hex::all().filter(|h| h.0 == 0).filter_map(|h| Some((map.steps(h)?, h))).min();
        let mut path: Vec<Vec2> = out.map_or(vec![], |o| map.path(o.1).into_iter().skip(1).map(spot).collect());
        let last = path.last().copied().unwrap_or(self.at);
        path.extend((1..=3).map(|i| last - vec2(HEX.x * i as f32, 0.)));
        let leg = (2.3 / path.len() as f32).min(0.26);
        self.script.clear();
        self.travel(path, leg, WALK);
    }
}
