//! How a scene and an Elder's great moment play out in the picture.
use super::*;

/// How long the herd needs to run through its row, and until its first stag has crossed it.
pub const HERD: f32 = 1.5;
const FRONT: f32 = 0.5;
/// How long everybody holds their breath when an Elder rears.
pub const REAR: f32 = 1.9;

/// What the picture shows of the scene. It runs behind the rules while the night plays.
pub struct Staged {
    pub tiles: Vec<Tile>,
    pub play: Option<Play>,
    /// Seconds since the last gust, run, roar and rearing.
    pub gust: f32,
    pub herd: (Vec<Hex>, usize, f32),
    pub roar: f32,
    pub rear: (u32, f32),
    /// Ground that has just become something else, and for how long.
    pub fresh: Vec<(Hex, f32)>,
}
impl Staged {
    pub(super) fn new(f: &Fight) -> Self {
        Self { tiles: f.board.tiles.clone(), play: f.play.clone(), gust: 9., herd: (vec![], 0, 9.), roar: 9., rear: (f.units.iter().find(|u| u.rages()).map_or(u32::MAX, Unit::id), 9.), fresh: vec![] }
    }
    pub(super) fn update(&mut self, dt: f32) {
        for t in [&mut self.gust, &mut self.herd.2, &mut self.roar, &mut self.rear.1].into_iter().chain(self.fresh.iter_mut().map(|x| &mut x.1)) { *t += dt }
        self.fresh.retain(|x| x.1 < 0.8);
    }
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
    /// While the wind blows or the herd runs, everybody moves at once.
    pub(super) fn swept(&self) -> bool {
        self.stage.gust < 0.9 || self.stage.herd.2 < HERD
    }
    pub(super) fn set_stage(&mut self, f: &Fight) {
        let cracks = f.cracked().len();
        if cracks > 0 && self.stage.play.as_ref().is_none_or(|p| p.hexes != f.cracked()) {
            self.cue("shell", 0.5, 0.55);
            self.shake = self.shake.max(0.7);
        }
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
                self.hares.retain(|h| !row.contains(h));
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
                    self.chests.retain(|&o| o != h);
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
                self.say(spot(h) - vec2(0., 150.), "It is awake", CORAL, 28.);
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
                    a.side = u.side;
                    a.at = spot(h) + vec2(0., 20.);
                    a.travel([spot(h)], 0.3, 70.);
                    a.act(&[(0., Pose::Leap), (0.3, Pose::Rest)]);
                    self.units.push(a);
                }
                if let Some(p) = self.stage.play.as_mut().filter(|p| p.scene == Scene::Burrow && !p.waiting.is_empty()) { p.waiting.remove(0); }
                self.puff(fx::DUST, spot(h) + vec2(0., 12.), (90., 190.), 0.55, 0., 0.4);
                self.burst(spot(h), 14, 240., &[0x6a5136, 0x3d2e20, 0xcbbd98], 800.);
                self.cue("yelp", 0.5, 1.2);
                0.3
            }
            Event::Stuck(h) => {
                self.say(spot(h) - vec2(0., 128.), "Nobody gets out", GOLD, 26.);
                self.puff(fx::DUST, spot(h) + vec2(0., 16.), (70., 140.), 0.5, 0., 0.35);
                self.cue("thud", 0.5, 0.7);
                if let Some(a) = self.units.iter_mut().chain([&mut self.hero]).find(|a| a.hex == h && !a.down()) { a.hop(20.) }
                0.35
            }
            Event::Parted => {
                if let Some(a) = self.units.iter_mut().find(|a| a.crowned) {
                    a.winding = false;
                    a.look = -a.look;
                    a.hop(10.);
                }
                self.marks.clear();
                0.5
            }
            Event::Rear(id, hexes) => {
                self.part();
                self.stage.rear = (id, 0.);
                let at = self.actor(Who::Unit(id)).map_or(vec2(800., 450.), |a| {
                    a.winding = true;
                    a.hop(30.);
                    a.at
                });
                self.marks.push((id, hexes, -0.5));
                self.close_in(at, 1.1, REAR - 0.5);
                self.shake = 1.1;
                self.cue("yelp", 0.8, 0.5);
                self.cue("nightfall", 0.6, 0.8);
                for o in self.units.iter_mut().filter(|o| o.id() != id) { o.glance(at, REAR) }
                self.hero.glance(at, REAR);
                REAR
            }
            Event::Great(id, hexes) => {
                let who = Who::Unit(id);
                self.strikes(who);
                self.edge = 0;
                let body = self.actor(who).and_then(|a| {
                    a.act(&[(0., Pose::Wind), (0.18, Pose::Hit), (0.6, Pose::Rest)]);
                    a.travel([a.at], 0.26, 74.);
                    a.hunter.as_ref().map(|h| h.body)
                });
                let cell = match body { Some(Body::Moth) => fx::MOON, Some(Body::Newt) => fx::EMBER, Some(Body::Hart) => fx::LEAF, _ => fx::DUST };
                for h in &hexes {
                    let far = spot(*h).distance(self.from) / 2600.;
                    let k = if cell == fx::DUST { 0.6 } else { 0.9 };
                    let (big, angle) = (0.75 + 0.5 * self.roll(), if cell == fx::LEAF { 6.3 * self.roll() } else { 0. });
                    self.puffs.push(Puff { cell, at: spot(*h) - vec2(0., 20.), size: (60. * big, 170. * big), flat: k, angle, age: -0.24 - far, life: 0.45, under: false });
                }
                self.rings.push(Ring { at: self.from, col: GOLD, size: 900., age: -0.2 });
                self.shake = 1.7;
                self.cue("sars", 0.9, 0.8);
                self.cue("slam", 0.8, 0.55);
                if body == Some(Body::Moth) { self.cue("buyu", 0.6, 0.8) }
                0.42
            }
            _ => 0.,
        }
    }
}
