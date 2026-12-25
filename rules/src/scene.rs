//! Some valleys have a scene: one rule that changes where you want to stand, and when. Everything it will do shows a turn ahead.
use crate::*;
use serde::{Deserialize, Serialize};

/// What the herd does to whoever it runs down.
pub const TRAMPLE: i32 = 2;
/// What the sleeper does to whoever is near when it wakes.
pub const ROAR: i32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Scene {
    Wind,
    Herd,
    Sleeper,
}
pub const SCENES: [Scene; 3] = [Scene::Wind, Scene::Herd, Scene::Sleeper];

impl Scene {
    pub fn name(self) -> &'static str {
        ["The wind", "The herd", "The sleeper"][self as usize]
    }
    pub fn text(self) -> &'static str {
        [
            "Every turn ends with a gust. It moves everybody.",
            "Every turn ends with the herd. It clears one row.",
            "Hit the old one, and it hits everybody near.",
        ][self as usize]
    }
}

/// A scene as it stands tonight.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Play {
    pub scene: Scene,
    /// Wind and herd: the way they go when this turn ends.
    pub dir: usize,
    /// Herd: the row. Sleeper: where it is.
    pub hexes: Vec<Hex>,
    /// Somebody has hit the sleeper.
    pub awake: bool,
}

impl Fight {
    pub fn plays(&self, s: Scene) -> bool {
        self.play.as_ref().is_some_and(|p| p.scene == s)
    }
    /// Where the old one lies. It is as solid as a rock.
    pub fn sleeper(&self) -> Option<Hex> {
        self.play.as_ref().filter(|p| p.scene == Scene::Sleeper).map(|p| p.hexes[0])
    }
    /// Hexes the scene strikes when this turn ends.
    pub fn threatened(&self) -> Vec<Hex> {
        match &self.play {
            Some(p) if p.scene == Scene::Herd => p.hexes.clone(),
            Some(p) if p.scene == Scene::Sleeper && p.awake => Hex::all().filter(|h| (1..3).contains(&h.dist(p.hexes[0])) && self.board.tile(*h) != Tile::Rock).collect(),
            _ => vec![],
        }
    }
    /// Sets the scene, before anybody has moved.
    pub(crate) fn set(&mut self, scene: Scene) {
        let mut p = Play { scene, dir: self.dice.pick(6), hexes: vec![], awake: false };
        if scene == Scene::Sleeper {
            // Somewhere in the middle, and never between you and where you have to go.
            let mut all: Vec<Hex> = Hex::all().filter(|&h| self.board.tile(h) == Tile::Ground && !self.taken(h) && !self.board.sites.contains(&h) && h.dist(self.at) > 1).collect();
            self.dice.shuffle(&mut all);
            all.sort_by_key(|&h| h.dist(Hex(4, 2)));
            let spot = all.into_iter().find(|&h| {
                let map = self.board.flood(self.at, false, |o| o == h);
                Hex::all().all(|s| s == h || self.board.tile(s) != Tile::Ground || map.steps(s).is_some())
            });
            let Some(h) = spot else { return };
            p.hexes = vec![h];
        }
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
        match p.scene {
            Scene::Wind => {
                ev.push(Event::Gust(p.dir));
                for id in self.queue(p.dir, Hex::all().collect()) {
                    self.carry(id, p.dir, 1, ev);
                }
            }
            Scene::Herd if !p.hexes.is_empty() => {
                ev.push(Event::Herd(p.hexes.clone(), p.dir));
                for (k, id) in self.queue(p.dir, p.hexes).into_iter().enumerate() {
                    match id {
                        Some(id) => self.harm(id, TRAMPLE, Way::Kin, ev),
                        None => self.wound(None, TRAMPLE, ev),
                    }
                    // To the end of the row, one behind the other.
                    let x = id.map_or(self.at, |id| self.unit(id).map_or(self.at, |u| u.at)).0;
                    self.carry(id, p.dir, if p.dir == 0 { COLS - 1 - x } else { x } - k as i32, ev);
                }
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
                        Some(id) => self.harm(id, ROAR, Way::Kin, ev),
                        None => self.wound(None, ROAR, ev),
                    }
                    self.carry(id, at.toward(h), 2, ev);
                }
            }
            _ => {}
        }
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
}
