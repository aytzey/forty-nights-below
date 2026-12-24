//! Some valleys have a scene: one rule that changes where you want to stand, and when. Everything it will do shows a turn ahead.
use crate::*;
use serde::{Deserialize, Serialize};

/// What the herd does to whoever it runs down.
pub const TRAMPLE: i32 = 5;
/// What the sleeper does to whoever is near when it wakes.
pub const ROAR: i32 = 8;
/// Moons over a duel.
pub const DUEL: i32 = 3;
/// Moons over a siege, and the young ones that come with it.
pub const SIEGE: i32 = 10;
pub const SWARM: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Scene {
    Wind,
    Herd,
    Edge,
    Sleeper,
    Packs,
    Burrow,
    Duel,
}
pub const SCENES: [Scene; 7] = [Scene::Wind, Scene::Herd, Scene::Edge, Scene::Sleeper, Scene::Packs, Scene::Burrow, Scene::Duel];

impl Scene {
    pub fn name(self) -> &'static str {
        ["The wind", "The herd", "Bad ground", "The sleeper", "Two packs", "The siege", "A duel"][self as usize]
    }
    pub fn text(self) -> &'static str {
        [
            "Every turn ends with a gust. It moves everybody.",
            "Every turn ends with the herd. It clears one row.",
            "Cracked hexes fall when the turn ends.",
            "Hit the old one, and it hits everybody near.",
            "They hunt each other as gladly as you.",
            "One more every turn. Stand on the hole with eyes.",
            "Just you and it, until the last moon sets.",
        ][self as usize]
    }
    /// Goals this scene has something to say to.
    pub fn fits(self, g: Goal) -> bool {
        match self {
            Scene::Edge | Scene::Duel => g == Goal::Alpha,
            Scene::Burrow => g == Goal::Fire,
            Scene::Herd | Scene::Sleeper => matches!(g, Goal::Alpha | Goal::Seed | Goal::Cage | Goal::Lanterns),
            Scene::Wind | Scene::Packs => matches!(g, Goal::Alpha | Goal::Seed | Goal::Cage | Goal::Lanterns | Goal::Stones),
        }
    }
}

/// A scene as it stands tonight.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Play {
    pub scene: Scene,
    /// Wind and herd: the way they go when this turn ends.
    pub dir: usize,
    /// Herd: the row. Edge: what falls next. Sleeper: where it lies. Burrow: its holes, tonight's first.
    pub hexes: Vec<Hex>,
    /// Somebody has hit the sleeper.
    pub awake: bool,
    /// Whoever is still down the burrow, or has stayed out of the duel.
    pub waiting: Vec<Hunter>,
}

impl Board {
    /// The ground a scene needs.
    pub fn staged(scene: Option<Scene>, goal: Goal, avoid: [u8; 2], region: usize, rng: &mut Dice) -> Self {
        match scene {
            Some(Scene::Duel) => {
                let mut b = Self::shaped(goal, RING, region, rng);
                // Nineteen hexes and nowhere to hide.
                let (c, out) = (Hex(4, 2 + (b.start.1 > 2) as i32), if region == 3 { Tile::Pit } else { Tile::Water });
                b.start = Hex(c.0 - 2, c.1);
                Hex::all().for_each(|h| b.tiles[h.idx()] = if h.dist(c) > 2 { out } else if b.tile(h) == Tile::Ice { Tile::Ice } else { Tile::Ground });
                b.gate = Hex(c.0 + 2, c.1);
                b
            }
            // The middle holds longest, so it has to hold.
            Some(Scene::Edge) => {
                let mut b = Self::shaped(goal, 5, region, rng);
                Hex::all().filter(|&h| rim(h) > 1).for_each(|h| b.tiles[h.idx()] = Tile::Ground);
                b
            }
            _ => Self::make(goal, avoid, region, rng),
        }
    }
}
/// How many hexes lie between this one and the end of the board.
pub fn rim(h: Hex) -> i32 {
    h.0.min(h.1).min(COLS - 1 - h.0).min(ROWS - 1 - h.1)
}

impl Fight {
    pub fn plays(&self, s: Scene) -> bool {
        self.play.as_ref().is_some_and(|p| p.scene == s)
    }
    /// Where the old one lies. It is as solid as a rock.
    pub fn sleeper(&self) -> Option<Hex> {
        self.play.as_ref().filter(|p| p.scene == Scene::Sleeper).map(|p| p.hexes[0])
    }
    /// Whoever still comes out of the burrow, the next one first.
    pub fn coming(&self) -> &[Hunter] {
        self.play.as_ref().filter(|p| p.scene == Scene::Burrow).map_or(&[], |p| &p.waiting)
    }
    /// Hexes that will be gone when this turn has ended.
    pub fn cracked(&self) -> &[Hex] {
        self.play.as_ref().filter(|p| p.scene == Scene::Edge).map_or(&[], |p| &p.hexes)
    }
    /// It has done all it will ever do here.
    pub fn spent(&self) -> bool {
        self.play.as_ref().is_some_and(|p| match p.scene {
            Scene::Edge => self.turn > 3,
            Scene::Burrow => p.waiting.is_empty(),
            _ => false,
        })
    }
    /// How many turns the fire has to last.
    pub fn vigil(&self) -> i32 {
        if self.plays(Scene::Burrow) { SIEGE } else { NIGHT }
    }
    /// Where the sleeper strikes once it is awake.
    pub fn roar(&self) -> Vec<Hex> {
        self.sleeper().map_or(vec![], |at| Hex::all().filter(|h| (1..3).contains(&h.dist(at)) && self.board.tile(*h) != Tile::Rock).collect())
    }
    /// Hexes the scene strikes when this turn ends.
    pub fn threatened(&self) -> Vec<Hex> {
        match &self.play {
            Some(p) if matches!(p.scene, Scene::Herd | Scene::Edge) => p.hexes.clone(),
            Some(p) if p.scene == Scene::Sleeper && p.awake => self.roar(),
            _ => vec![],
        }
    }
    /// Sets the scene, before anybody has moved.
    pub(crate) fn set(&mut self, scene: Scene) {
        let mut p = Play { scene, dir: self.dice.pick(6), hexes: vec![], awake: false, waiting: vec![] };
        // Somewhere in the middle, and never between you and where you have to go.
        let spot = |f: &mut Self| {
            let mut all: Vec<Hex> = Hex::all().filter(|&h| f.board.tile(h) == Tile::Ground && !f.taken(h) && !f.board.sites.contains(&h) && h != f.board.gate && h.dist(f.at) > 1).collect();
            f.dice.shuffle(&mut all);
            all.sort_by_key(|&h| (h.dist(Hex(4, 2)).min(h.dist(Hex(4, 3))), h.near().filter(|&n| !f.board.tile(n).stands()).count()));
            all.into_iter().find(|&h| {
                let map = f.board.flood(f.at, false, |o| o == h, |_| false);
                Hex::all().all(|s| s == h || f.board.tile(s) != Tile::Ground || map.steps(s).is_some())
            })
        };
        match scene {
            Scene::Sleeper => {
                let Some(h) = spot(self) else { return };
                p.hexes = vec![h];
            }
            // Three holes round the fire, so nobody can sit on all of them.
            Scene::Burrow => {
                let from = self.fire_at().unwrap_or(self.at);
                let mut all: Vec<Hex> = Hex::all().filter(|&h| self.board.tile(h) == Tile::Ground && !self.taken(h) && !self.board.sites.contains(&h) && h != self.board.gate && (2..5).contains(&h.dist(from))).collect();
                self.dice.shuffle(&mut all);
                for h in all {
                    if p.hexes.len() < 3 && p.hexes.iter().all(|o| o.dist(h) > 2) { p.hexes.push(h) }
                }
                self.night += SIEGE - NIGHT;
                // It has to feed on more to last that long.
                self.max_fire *= 2;
                self.fire = self.max_fire;
                // The weakest first, the leader last.
                self.units.sort_by_key(|u| (!u.friend, u.max_hp, u.id()));
            }
            // The two packs come from two sides.
            Scene::Packs => {
                let n = self.units.iter().filter(|u| u.foe()).count();
                let mut all: Vec<_> = self.units.iter().filter(|u| u.foe()).map(|u| (u.at, u.id())).collect();
                all.sort();
                for (_, id) in &all[n / 2..] {
                    self.units.iter_mut().filter(|u| u.id() == *id).for_each(|u| u.side = 1);
                }
            }
            _ => {}
        }
        if scene == Scene::Burrow {
            let mut left = self.units.iter().filter(|u| u.foe()).count().div_ceil(3);
            self.units.retain(|u| {
                let stays = !u.foe() || left > 0;
                left -= (u.foe() && left > 0) as usize;
                if !stays { p.waiting.push(u.hunter.clone()) }
                stays
            });
        }
        if scene == Scene::Duel {
            self.night = DUEL;
            self.units.retain(|u| {
                if !u.crowned && !u.friend { p.waiting.push(u.hunter.clone()) }
                u.crowned
            });
            // Three turns are enough for half a leader.
            for u in &mut self.units {
                u.max_hp = (u.max_hp + 1) / 2;
                u.hp = u.max_hp;
            }
        }
        // The ground won't wait for all of its blood.
        if scene == Scene::Edge {
            for u in self.units.iter_mut().filter(|u| u.crowned) {
                u.max_hp = u.max_hp * 2 / 3;
                u.hp = u.max_hp;
            }
        }
        if matches!(scene, Scene::Duel | Scene::Edge) { self.hares.clear() }
        self.play = Some(p);
        self.herd();
    }
    /// The next row the herd takes always has somebody on it.
    pub(crate) fn herd(&mut self) {
        if !self.plays(Scene::Herd) { return; }
        let mut rows: Vec<i32> = self.units.iter().filter(|u| u.foe()).map(|u| u.at.1).collect();
        rows.sort();
        rows.dedup();
        let dir = 3 * self.dice.pick(2);
        let row = if rows.is_empty() { None } else { Some(rows[self.dice.pick(rows.len())]) };
        let p = self.play.as_mut().unwrap();
        p.dir = dir;
        p.hexes = row.map_or(vec![], |y| (0..COLS).map(|x| Hex(if dir == 0 { x } else { COLS - 1 - x }, y)).collect());
    }
    /// The wind turns a little every night.
    pub(crate) fn veer(&mut self) {
        let turn = [5, 0, 1][self.dice.pick(3)];
        if let Some(p) = self.play.as_mut().filter(|p| p.scene == Scene::Wind) {
            p.dir = (p.dir + turn) % 6;
        }
    }
    /// Somebody was thrown against the old one, or a blow went into it.
    pub(crate) fn rouse(&mut self, ev: &mut Vec<Event>) {
        if let Some(p) = self.play.as_mut().filter(|p| !p.awake) {
            p.awake = true;
            ev.push(Event::Rouse(p.hexes[0]));
        }
    }
    /// What the scene does when the turn ends: after the blows, before the pack moves.
    pub(crate) fn perform(&mut self, ev: &mut Vec<Event>) {
        let Some(p) = self.play.clone().filter(|_| self.over.is_none()) else { return };
        let (down, hp) = (self.kneeling.len(), self.hero.hp);
        match p.scene {
            Scene::Wind => {
                ev.push(Event::Gust(p.dir));
                for id in self.queue(p.dir, Hex::all().collect()) {
                    self.carry(id, p.dir, 1, ev);
                }
            }
            Scene::Herd if !p.hexes.is_empty() => {
                ev.push(Event::Herd(p.hexes.clone(), p.dir));
                self.hares.retain(|h| !p.hexes.contains(h));
                for (k, id) in self.queue(p.dir, p.hexes).into_iter().enumerate() {
                    match id {
                        Some(id) => self.scald(id, TRAMPLE, ev),
                        None => self.wound(None, TRAMPLE, ev),
                    }
                    // To the end of the row, one behind the other.
                    let x = id.map_or(self.at, |id| self.unit(id).map_or(self.at, |u| u.at)).0;
                    self.carry(id, p.dir, if p.dir == 0 { COLS - 1 - x } else { x } - k as i32, ev);
                }
            }
            Scene::Edge => {
                if !p.hexes.is_empty() { self.crumble(p.hexes, ev) }
                let next = self.turn + 1;
                self.play.as_mut().unwrap().hexes = Hex::all().filter(|&h| next < 4 && rim(h) == next - 2 && self.board.tile(h) != Tile::Pit).collect();
            }
            Scene::Sleeper if p.awake => {
                let at = p.hexes[0];
                ev.push(Event::Roar(at));
                self.play.as_mut().unwrap().awake = false;
                let mut all: Vec<(i32, Option<u32>)> = self.units.iter().filter(|u| u.up()).map(|u| (-u.at.dist(at), Some(u.id()))).chain([(-self.at.dist(at), None)]).filter(|k| k.0 > -3).collect();
                all.sort();
                for (_, id) in all {
                    let Some(h) = id.map_or(Some(self.at), |id| self.unit(id).filter(|u| u.up()).map(|u| u.at)) else { continue };
                    match id {
                        Some(id) => self.scald(id, ROAR, ev),
                        None => self.wound(None, ROAR, ev),
                    }
                    self.carry(id, at.toward(h), 2, ev);
                }
            }
            Scene::Burrow if !p.waiting.is_empty() => {
                let h = p.hexes[0];
                if self.taken(h) {
                    ev.push(Event::Stuck(h));
                } else {
                    let hunter = self.play.as_mut().unwrap().waiting.remove(0);
                    ev.push(Event::Emerge(hunter.id, h));
                    self.units.push(Unit::new(hunter, h, false));
                }
                self.play.as_mut().unwrap().hexes.rotate_left(1);
            }
            Scene::Duel if self.turn >= self.night && self.kneeling.is_empty() => {
                ev.push(Event::Parted);
                self.close(Outcome::Failed, ev);
            }
            _ => {}
        }
        self.tally[0] += (self.kneeling.len() - down) as i32;
        self.tally[1] += hp - self.hero.hp;
    }
    /// Everybody on these hexes, whoever is farthest that way first, so that nobody runs into somebody who is about to leave.
    fn queue(&self, dir: usize, on: Vec<Hex>) -> Vec<Option<u32>> {
        let left = |h: Hex| std::iter::successors(Some(h), |h| Some(h.step(dir)).filter(|h| h.valid())).count();
        let mut all: Vec<(usize, Option<u32>)> = self.units.iter().filter(|u| u.up() && on.contains(&u.at)).map(|u| (left(u.at), Some(u.id()))).collect();
        if on.contains(&self.at) { all.push((left(self.at), None)) }
        all.sort();
        all.into_iter().map(|k| k.1).collect()
    }
    pub(crate) fn carry(&mut self, id: Option<u32>, dir: usize, n: i32, ev: &mut Vec<Event>) {
        match id {
            _ if self.over.is_some() => {}
            Some(id) => self.shove(id, dir, n, ev),
            None => self.shove_hero(dir, n, ev),
        }
    }
    /// The ground under these hexes is gone, and whoever stood there with it.
    fn crumble(&mut self, gone: Vec<Hex>, ev: &mut Vec<Event>) {
        for h in &gone {
            self.board.tiles[h.idx()] = Tile::Pit;
        }
        self.flames.retain(|f| !gone.contains(&f.0));
        self.chests.retain(|h| !gone.contains(h));
        ev.push(Event::Turf(gone.clone(), Tile::Pit));
        for h in gone {
            // Whatever is left of the ground, as near as can be.
            let back = Hex::all().filter(|&n| self.board.tile(n).stands() && !self.taken(n)).min_by_key(|&n| (n.dist(h), n)).unwrap_or(h);
            if h == self.at && self.over.is_none() {
                self.at = back;
                ev.push(Event::Shove(Who::Hero, h, back, Crash::Pit));
                self.wound(None, FALL, ev);
                if self.over.is_none() { self.touch(ev) }
            } else if let Some(id) = self.unit_at(h).filter(|u| !u.hunter.flies()).map(|u| u.id()) {
                ev.push(Event::Shove(Who::Unit(id), h, h, Crash::Pit));
                self.sink(id, back, ev);
            }
        }
    }
    /// One line about how it went, for afterwards.
    pub fn told(&self) -> Option<String> {
        let count = |n: i32| ["Nobody", "One", "Two", "Three", "Four", "Five", "Six"].get(n as usize).copied().unwrap_or("A lot");
        let [by_scene, _, by_kin] = self.tally;
        let line = match self.play.as_ref().map(|p| p.scene) {
            Some(Scene::Duel) => format!("You settled it in {}.", ["one turn", "two turns", "three turns", "four turns", "five turns"][(self.turn as usize).clamp(1, 5) - 1]),
            Some(Scene::Burrow) if !self.coming().is_empty() => format!("{} never got out of the burrow.", count(self.coming().len() as i32)),
            Some(Scene::Packs) if by_kin > 0 => format!("{} of them fell to the other pack.", count(by_kin)),
            Some(Scene::Wind) if by_scene > 0 => format!("The wind finished {} for you.", count(by_scene).to_lowercase()),
            Some(Scene::Herd) if by_scene > 0 => format!("The herd ran {} of them down.", count(by_scene).to_lowercase()),
            Some(Scene::Edge) if by_scene > 0 => format!("{} of them went down with the ground.", count(by_scene)),
            Some(Scene::Sleeper) if by_scene > 0 => format!("The old one settled it with {} of them.", count(by_scene).to_lowercase()),
            _ if self.hero.hp <= 5 => format!("You walked out with {} HP left.", self.hero.hp),
            _ => return None,
        };
        Some(line)
    }
}
impl Run {
    /// Puts this scene on every valley ahead. For looking at it.
    pub fn force(&mut self, s: Scene) {
        let Some(t) = self.trip.as_mut().filter(|t| t.land < 4 && t.stops.iter().all(|s| !matches!(s.goal, Goal::Elder | Goal::Hart))) else { return };
        for stop in t.stops.iter_mut().filter(|s| s.kind.fight()) {
            (stop.scene, stop.echo) = (Some(s), None);
            if !s.fits(stop.goal) { stop.goal = GOALS.into_iter().find(|&g| s.fits(g)).unwrap() }
        }
        self.scout();
    }
}
