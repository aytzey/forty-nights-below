use crate::Dice;
use serde::{Deserialize, Serialize};

pub const COLS: i32 = 8;
pub const ROWS: i32 = 5;
pub const CELLS: usize = (COLS * ROWS) as usize;
const DIRS: [(i32, i32); 6] = [(1, 0), (0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1)];

/// Column and row. Odd rows sit half a hex to the right.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Hex(pub i32, pub i32);
impl Hex {
    pub fn valid(self) -> bool {
        (0..COLS).contains(&self.0) && (0..ROWS).contains(&self.1)
    }
    pub fn all() -> impl Iterator<Item = Hex> {
        (0..ROWS).flat_map(|y| (0..COLS).map(move |x| Hex(x, y)))
    }
    pub fn idx(self) -> usize {
        (self.1 * COLS + self.0) as usize
    }
    fn axial(self) -> (i32, i32) {
        (self.0 - (self.1 - (self.1 & 1)) / 2, self.1)
    }
    fn from_axial(q: i32, r: i32) -> Self {
        Hex(q + (r - (r & 1)) / 2, r)
    }
    pub fn dist(self, o: Hex) -> i32 {
        let ((a, b), (c, d)) = (self.axial(), o.axial());
        let (q, r) = (a - c, b - d);
        (q.abs() + r.abs() + (q + r).abs()) / 2
    }
    pub fn step(self, dir: usize) -> Hex {
        let (q, r) = self.axial();
        Hex::from_axial(q + DIRS[dir].0, r + DIRS[dir].1)
    }
    pub fn near(self) -> impl Iterator<Item = Hex> {
        (0..6).map(move |d| self.step(d)).filter(|h| h.valid())
    }
    /// The hexes on the straight way to `o`, which comes last.
    pub fn line(self, o: Hex) -> Vec<Hex> {
        let n = self.dist(o);
        let ((q, r), (s, t)) = (self.axial(), o.axial());
        (1..=n).map(|i| {
            let k = i as f32 / n as f32;
            let (x, z) = (q as f32 + (s - q) as f32 * k + 1e-4, r as f32 + (t - r) as f32 * k + 1e-4);
            let y = -x - z;
            let (mut rx, ry, mut rz) = (x.round(), y.round(), z.round());
            let (dx, dy, dz) = ((rx - x).abs(), (ry - y).abs(), (rz - z).abs());
            if dx > dy && dx > dz {
                rx = -ry - rz
            } else if dz >= dy {
                rz = -rx - ry
            }
            Hex::from_axial(rx as i32, rz as i32)
        }).collect()
    }
    /// The direction of `o` when it lies on one of the six straight lines from here.
    pub fn ray(self, o: Hex) -> Option<usize> {
        let ((a, b), (c, d)) = (self.axial(), o.axial());
        let (q, r) = (c - a, d - b);
        let n = self.dist(o);
        (0..6).find(|&i| n > 0 && DIRS[i].0 * n == q && DIRS[i].1 * n == r)
    }
    /// The direction that best leads away from here through `o`.
    pub fn toward(self, o: Hex) -> usize {
        let far = |d: usize| (o.step(d).dist(self), -(o.step(d).dist(o.step(self.closest(o)))));
        (0..6).max_by_key(|&d| (far(d), std::cmp::Reverse(d))).unwrap()
    }
    pub fn closest(self, o: Hex) -> usize {
        let ((a, b), (c, d)) = (self.axial(), o.axial());
        let (q, r) = ((c - a) as f32, (d - b) as f32);
        let dot = |i: usize| {
            let (x, y) = (DIRS[i].0 as f32, DIRS[i].1 as f32);
            // axial basis vectors meet at 60 degrees
            q * x + r * y + 0.5 * (q * y + r * x)
        };
        (0..6).max_by(|&i, &j| dot(i).total_cmp(&dot(j)).then(j.cmp(&i))).unwrap()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tile {
    Ground,
    Rock,
    Water,
    Thorn,
    /// Whoever is pushed here slides on.
    Ice,
    /// Whoever is pushed here is gone.
    Pit,
}
impl Tile {
    /// Somebody can stand here.
    pub fn stands(self) -> bool {
        matches!(self, Tile::Ground | Tile::Thorn | Tile::Ice)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Goal {
    Alpha,
    Lanterns,
    Stones,
    Cage,
    Elder,
    Hart,
}
/// Every goal a road can lead to. Elders and the Hart come when it is their night.
pub const GOALS: [Goal; 4] = [Goal::Alpha, Goal::Lanterns, Goal::Stones, Goal::Cage];

impl Goal {
    pub fn name(self) -> &'static str {
        ["Hunt the Alpha", "Light the lanterns", "Break the stones", "Free the young one", "Bring down the Elder", "Face the White Hart"][self as usize]
    }
    pub fn text(self) -> &'static str {
        [
            "Beat the crowned one.",
            "Walk onto all three.",
            "Only a beast can break them. Make their blows land there.",
            "Open the cage. If it lives, it is yours.",
            "The oldest of the wood. It has two gifts.",
            "It has learned what the whole wood learned.",
        ][self as usize]
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Board {
    pub tiles: Vec<Tile>,
    pub goal: Goal,
    pub start: Hex,
    /// Lanterns: all three. Stones: both. Cage: the cage.
    pub sites: Vec<Hex>,
    /// Which generator shape made this board; the next valley avoids it.
    pub shape: u8,
    /// Which land it lies in: hollow, grotto, frost, brink or the heart.
    pub place: usize,
    /// Which of its pictures.
    pub view: usize,
}
pub const SHAPES: u8 = 8;

impl Board {
    pub fn tile(&self, h: Hex) -> Tile {
        if h.valid() { self.tiles[h.idx()] } else { Tile::Rock }
    }
    /// Only rock hides what stands behind it.
    pub fn sees(&self, a: Hex, b: Hex) -> bool {
        a.line(b).iter().all(|&h| h == b || self.tile(h) != Tile::Rock)
    }
    /// Steps from `from` to every hex, preferring paths with fewer thorns. `None` where it can't go.
    pub fn flood(&self, from: Hex, fly: bool, shut: impl Fn(Hex) -> bool) -> Flood {
        let mut cost = vec![u32::MAX; CELLS];
        let mut prev = vec![from; CELLS];
        cost[from.idx()] = 0;
        let mut open = std::collections::BinaryHeap::from([(std::cmp::Reverse(0u32), from)]);
        while let Some((std::cmp::Reverse(c), h)) = open.pop() {
            if c > cost[h.idx()] {
                continue;
            }
            for n in h.near() {
                let t = self.tile(n);
                if shut(n) || !fly && !t.stands() {
                    continue;
                }
                let next = c + 100 + (t == Tile::Thorn && !fly) as u32;
                if next < cost[n.idx()] {
                    cost[n.idx()] = next;
                    prev[n.idx()] = h;
                    open.push((std::cmp::Reverse(next), n));
                }
            }
        }
        Flood { from, cost, prev }
    }

    /// A board is a shape (what divides the ground), a goal laid across it and a little loose cover.
    /// You come from the left and they stand on the right. The land gives the ground its nature.
    pub fn make(goal: Goal, avoid: u8, place: usize, rng: &mut Dice) -> Self {
        let mut shape = rng.pick(SHAPES as usize) as u8;
        if shape == avoid {
            shape = (shape + 1) % SHAPES;
        }
        Self::shaped(goal, shape, place, rng)
    }
    pub fn shaped(goal: Goal, shape: u8, place: usize, rng: &mut Dice) -> Self {
        // An empty field is still a legal board, should no try ever pass.
        (0..200).map(|_| Self::attempt(goal, shape, place, rng)).find(Self::fair).unwrap_or_else(|| Self { tiles: vec![Tile::Ground; CELLS], ..Self::attempt(goal, shape, place, rng) })
    }
    fn attempt(goal: Goal, shape: u8, place: usize, rng: &mut Dice) -> Self {
        let mut tiles = vec![Tile::Ground; CELLS];
        let start = Hex(1, 1 + rng.pick(3) as i32);
        let far = |top: bool| if top { 0 } else { ROWS - 1 };
        let top = rng.pick(2) == 0;
        let sites = match goal {
            Goal::Lanterns => vec![Hex(3, far(top)), Hex(4 + rng.pick(2) as i32, far(!top)), Hex(6, 1 + rng.pick(3) as i32)],
            Goal::Stones => vec![Hex(3 + rng.pick(2) as i32, far(top)), Hex(5, 1 + rng.pick(3) as i32)],
            Goal::Cage => vec![Hex(5 + rng.pick(2) as i32, far(top))],
            _ => vec![],
        };
        // Water is a hole in the brink and ice in the frost, so the same shape is another valley there.
        let wet = [Tile::Water, Tile::Water, Tile::Ice, Tile::Pit, Tile::Water][place];
        let mut put = |h: Hex, t: Tile| if h.valid() { tiles[h.idx()] = t };
        let flip = |y: i32| if top { y } else { ROWS - 1 - y };
        match shape {
            // Standing stones.
            0 => for (x, y) in [(3, 1), (5, 3), (4, 4 * rng.pick(2) as i32)] {
                put(Hex(x + rng.pick(2) as i32, flip(y)), Tile::Rock);
            },
            // A pond and a rock to hide behind.
            1 => {
                let c = Hex(4, 1 + rng.pick(3) as i32);
                put(c, wet);
                put(c.step(rng.pick(6)), wet);
                put(Hex(3, flip(4)), Tile::Rock);
            }
            // A stream with a wide ford.
            2 => {
                let (x, gap) = (3 + rng.pick(2) as i32, rng.pick(3) as i32);
                for y in (0..ROWS).filter(|y| !(gap..gap + 3).contains(y)) {
                    put(Hex(x, y), wet);
                }
                put(Hex(6, flip(1)), Tile::Rock);
            }
            // A wall with two ways around.
            3 => {
                let y = 1 + rng.pick(2) as i32;
                put(Hex(4, y), Tile::Rock);
                put(Hex(4, y + 1), Tile::Rock);
            }
            // A thicket.
            4 => {
                let c = Hex(4, 1 + rng.pick(3) as i32);
                for h in c.near().chain([c]) {
                    if rng.pick(3) > 0 { put(h, Tile::Thorn) }
                }
                put(Hex(6, flip(0)), Tile::Rock);
            }
            // Two lanes.
            5 => for x in 3..6 {
                if x != 4 || rng.pick(2) == 0 { put(Hex(x, 2), if x == 4 { wet } else { Tile::Rock }) }
            },
            // A corner of the land is missing.
            6 => {
                put(Hex(4, flip(0)), wet);
                put(Hex(5, flip(0)), wet);
                put(Hex(5, flip(1)), wet);
                put(Hex(3, flip(3)), Tile::Rock);
            }
            // Open ground.
            _ => {
                put(Hex(3 + rng.pick(3) as i32, rng.pick(ROWS as usize) as i32), Tile::Rock);
                put(Hex(3 + rng.pick(3) as i32, rng.pick(ROWS as usize) as i32), wet);
            }
        }
        if rng.pick(3) == 0 {
            put(Hex(2 + rng.pick(5) as i32, rng.pick(ROWS as usize) as i32), Tile::Thorn);
        }
        for &h in sites.iter().chain([&start]) {
            tiles[h.idx()] = Tile::Ground;
        }
        Self { tiles, goal, start, sites, shape, place, view: rng.pick(3) }
    }
    fn fair(&self) -> bool {
        let map = self.flood(self.start, false, |h| self.tile(h) == Tile::Thorn);
        Hex::all().filter(|&h| matches!(self.tile(h), Tile::Ground | Tile::Ice)).all(|h| map.steps(h).is_some())
            && self.start.near().filter(|&h| self.tile(h) == Tile::Ground).count() >= 4
            && (self.place == 0 || self.place == 4 || self.tiles.iter().any(|&t| !matches!(t, Tile::Ground | Tile::Rock | Tile::Thorn)))
    }
}

pub struct Flood {
    from: Hex,
    cost: Vec<u32>,
    prev: Vec<Hex>,
}
impl Flood {
    pub fn steps(&self, h: Hex) -> Option<i32> {
        (h.valid() && self.cost[h.idx()] != u32::MAX).then(|| (self.cost[h.idx()] / 100) as i32)
    }
    /// Every hex from the start to `h`, both included.
    pub fn path(&self, h: Hex) -> Vec<Hex> {
        let mut p = vec![h];
        while *p.last().unwrap() != self.from {
            p.push(self.prev[p.last().unwrap().idx()]);
        }
        p.reverse();
        p
    }
}

