use crate::Dice;
use serde::{Deserialize, Serialize};

pub const COLS: i32 = 9;
pub const ROWS: i32 = 6;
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
    Seed,
    Lanterns,
    Fire,
    Stones,
    Flight,
    Cage,
    Alpha,
    Elder,
    Hart,
}
/// Every goal a road can lead to. Elders and the Hart come when it is their night.
pub const GOALS: [Goal; 7] = [Goal::Seed, Goal::Lanterns, Goal::Fire, Goal::Stones, Goal::Flight, Goal::Cage, Goal::Alpha];

impl Goal {
    pub fn name(self) -> &'static str {
        [
            "Carry the Seed", "Light the lanterns", "Keep the fire alive", "Break the stones", "Outrun the dark", "Free the young one", "Hunt the Alpha",
            "The Elder", "Face the White Hart",
        ][self as usize]
    }
    pub fn text(self) -> &'static str {
        [
            "Take the Sunseed to the gate. Carrying it costs 1 AP a turn.",
            "Walk onto all three. Hunters can put each one out once.",
            "It must last until the last moon sets, or until no hunter stands. They go for it too.",
            "You can't break the three stones, only beasts can. Make their blows land there.",
            "The night swallows two columns a turn. Reach the gate.",
            "Open the cage, then reach the gate. If it lives, it may follow you.",
            "Beat the crowned hunter.",
            "The oldest blood here. It wears two gifts.",
            "It wears the gifts of your own pack.",
        ][self as usize]
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Board {
    pub tiles: Vec<Tile>,
    pub goal: Goal,
    pub start: Hex,
    /// Seed: the Seed. Lanterns and Stones: all three. Fire: the fire. Cage: the cage.
    pub sites: Vec<Hex>,
    pub gate: Hex,
    /// Which generator shape made this board; the next valley avoids it.
    pub shape: u8,
    /// Which land it lies in: hollow, grotto, frost or brink.
    #[serde(default)]
    pub place: usize,
}
/// The last five are more than what stands on a field: they have an outline of their own.
pub const SHAPES: u8 = 14;
pub const RING: u8 = 10;

impl Board {
    pub fn tile(&self, h: Hex) -> Tile {
        if h.valid() { self.tiles[h.idx()] } else { Tile::Rock }
    }
    /// Only rock hides what stands behind it.
    pub fn sees(&self, a: Hex, b: Hex) -> bool {
        a.line(b).iter().all(|&h| h == b || self.tile(h) != Tile::Rock)
    }
    /// Steps from `from` to every hex, preferring paths with fewer thorns. `None` where it can't go. Leaving a `slow` hex costs two.
    pub fn flood(&self, from: Hex, fly: bool, shut: impl Fn(Hex) -> bool, slow: impl Fn(Hex) -> bool) -> Flood {
        let mut cost = vec![u32::MAX; CELLS];
        let mut prev = vec![from; CELLS];
        cost[from.idx()] = 0;
        let mut open = std::collections::BinaryHeap::from([(std::cmp::Reverse(0u32), from)]);
        while let Some((std::cmp::Reverse(c), h)) = open.pop() {
            if c > cost[h.idx()] {
                continue;
            }
            let step = if slow(h) { 200 } else { 100 };
            for n in h.near() {
                let t = self.tile(n);
                if shut(n) || !fly && !t.stands() {
                    continue;
                }
                let next = c + step + (t == Tile::Thorn && !fly) as u32;
                if next < cost[n.idx()] {
                    cost[n.idx()] = next;
                    prev[n.idx()] = h;
                    open.push((std::cmp::Reverse(next), n));
                }
            }
        }
        Flood { from, cost, prev }
    }

    /// A board is a shape (what divides the ground), a goal laid across it and some loose cover.
    /// `region` gives the ground its nature: 2 has ice, 3 has pits where others have water.
    pub fn make(goal: Goal, avoid: [u8; 2], region: usize, rng: &mut Dice) -> Self {
        let mut shape = if rng.pick(5) < 2 { 9 + rng.pick(5) } else { rng.pick(9) } as u8;
        while avoid.contains(&shape) {
            shape = (shape + 1) % SHAPES;
        }
        Self::shaped(goal, shape, region, rng)
    }
    pub(crate) fn shaped(goal: Goal, shape: u8, region: usize, rng: &mut Dice) -> Self {
        let mut b = (0..200).map(|_| Self::attempt(goal, shape, rng)).find(Self::fair).unwrap_or_else(|| {
            // Every shape passes within a few tries; an empty field is still a legal board.
            Self { tiles: vec![Tile::Ground; CELLS], ..Self::attempt(goal, shape, rng) }
        });
        b.place = region;
        if region == 2 {
            for k in 0..12 {
                if k > 1 && b.tiles.contains(&Tile::Ice) {
                    break;
                }
                let c = Hex(2 + rng.pick(5) as i32, 1 + rng.pick(4) as i32);
                for h in c.near().chain([c]) {
                    if b.tile(h) == Tile::Ground && !b.sites.contains(&h) {
                        b.tiles[h.idx()] = Tile::Ice;
                    }
                }
            }
        }
        if region == 3 {
            b.tiles.iter_mut().filter(|t| **t == Tile::Water).for_each(|t| *t = Tile::Pit);
            // Two at least, or the brink would be a plain like any other.
            for _ in 0..80 {
                if b.tiles.iter().filter(|t| **t == Tile::Pit).count() > 1 {
                    break;
                }
                let h = Hex(1 + rng.pick(7) as i32, rng.pick(6) as i32);
                let mut with = b.clone();
                if with.tile(h) == Tile::Ground && !b.sites.contains(&h) && h != b.start {
                    with.tiles[h.idx()] = Tile::Pit;
                    if with.fair() {
                        b = with;
                    }
                }
            }
        }
        b
    }
    /// The first valley: scattered stones, nothing to learn but hunters.
    pub fn first(rng: &mut Dice) -> Self {
        loop {
            let mut b = Self::attempt(Goal::Alpha, 5, rng);
            b.tiles.iter_mut().filter(|t| matches!(t, Tile::Water | Tile::Thorn)).for_each(|t| *t = Tile::Ground);
            if b.fair() {
                return b;
            }
        }
    }
    fn attempt(goal: Goal, shape: u8, rng: &mut Dice) -> Self {
        let mut tiles = vec![Tile::Ground; CELLS];
        let mid = 1 > 0 && matches!(goal, Goal::Alpha | Goal::Elder | Goal::Hart | Goal::Lanterns | Goal::Stones);
        // An outline leaves room for the pack only when you come from its side.
        let start = if mid && shape > 8 { Hex(1, 2 + rng.pick(2) as i32) } else if mid { Hex(4, 2 + rng.pick(2) as i32) } else { Hex(if goal == Goal::Flight { 0 } else { rng.pick(2) as i32 }, 1 + rng.pick(4) as i32) };
        let gate = Hex(COLS - 1, 1 + rng.pick(4) as i32);
        let edge = |rng: &mut Dice, top: bool| if top { rng.pick(2) as i32 } else { 4 + rng.pick(2) as i32 };
        let sites = match goal {
            Goal::Seed | Goal::Cage => vec![Hex(4 + rng.pick(2) as i32, edge(rng, start.1 > 2))],
            Goal::Lanterns => { let top = rng.pick(2) == 0; vec![Hex(2 + rng.pick(2) as i32, edge(rng, true)), Hex(4 + rng.pick(2) as i32, edge(rng, false)), Hex(7, edge(rng, top))] }
            Goal::Fire => vec![Hex(3, 2 + rng.pick(2) as i32)],
            Goal::Stones => vec![Hex(3, rng.pick(2) as i32), Hex(3 + rng.pick(2) as i32, 4), Hex(6, 2 + rng.pick(2) as i32)],
            Goal::Flight | Goal::Alpha | Goal::Elder | Goal::Hart => vec![],
        };
        let mut put = |h: Hex, t: Tile| {
            if h.valid() {
                tiles[h.idx()] = t
            }
        };
        let flip = rng.pick(2) == 0;
        let solid = |rng: &mut Dice| if rng.pick(2) == 0 { Tile::Rock } else { Tile::Water };
        match shape {
            // A river with two fords.
            0 => {
                let x = 3 + rng.pick(2) as i32;
                let (a, b) = (rng.pick(3) as i32, 3 + rng.pick(3) as i32);
                for y in 0..ROWS {
                    if y != a && y != b {
                        put(Hex(x + if flip { y / 3 } else { (5 - y) / 3 }, y), Tile::Water);
                    }
                }
            }
            // A pond in the middle with a rock on each side.
            1 => {
                let c = Hex(4 + rng.pick(2) as i32, 2 + rng.pick(2) as i32);
                put(c, Tile::Water);
                for (i, n) in c.near().enumerate() {
                    if i % 2 != flip as usize {
                        put(n, Tile::Water);
                    }
                }
                put(Hex(c.0 - 2, 1 + 3 * flip as i32), Tile::Rock);
                put(Hex(c.0 + 2, 4 - 3 * flip as i32), Tile::Rock);
            }
            // A broken wall running corner to corner.
            2 => {
                let t = solid(rng);
                let gap = 1 + rng.pick(3) as i32;
                for y in 0..ROWS {
                    if y != gap && y != gap + 1 {
                        put(Hex(3 + if flip { y * 2 / 3 } else { (5 - y) * 2 / 3 }, y), t);
                    }
                }
            }
            // Two lanes split by a long ridge.
            3 => {
                let (y, t) = (2 + rng.pick(2) as i32, solid(rng));
                let gap = 3 + rng.pick(3) as i32;
                for x in 2..7 {
                    if x != gap {
                        put(Hex(x, y), t);
                    }
                }
            }
            // A bramble thicket with a safe but longer way around.
            4 => {
                let c = Hex(4, 1 + rng.pick(4) as i32);
                for h in Hex::all().filter(|h| h.dist(c) <= 2 && h.0 > 2) {
                    if rng.pick(3) != 0 {
                        put(h, Tile::Thorn);
                    }
                }
                put(c, Tile::Rock);
                put(Hex(c.0 + 3, 5 - c.1), Tile::Rock);
            }
            // Ground that grew by itself: noise, smoothed once.
            6 => {
                let t = solid(rng);
                let seeds: Vec<bool> = (0..CELLS).map(|_| rng.pick(100) < 40).collect();
                for h in Hex::all().filter(|h| (2..8).contains(&h.0)) {
                    let n = h.near().filter(|n| n.valid() && seeds[n.idx()]).count() + seeds[h.idx()] as usize;
                    if n > 3 { put(h, if n > 4 { Tile::Rock } else { t }) }
                }
            }
            // A ring around the middle with three ways in.
            7 => {
                let (c, t, gap) = (Hex(4 + rng.pick(2) as i32, 2 + rng.pick(2) as i32), solid(rng), rng.pick(3));
                for (i, h) in Hex::all().filter(|h| h.dist(c) == 2).enumerate() {
                    if i % 3 != gap { put(h, if i % 4 == 0 { Tile::Thorn } else { t }) }
                }
            }
            // Something wandered through here and left a trail.
            8 => {
                let mut h = Hex(2 + rng.pick(5) as i32, if flip { 0 } else { 5 });
                let t = [Tile::Water, Tile::Rock, Tile::Thorn][rng.pick(3)];
                for i in 0..11 {
                    if i % 5 != 3 { put(h, t) }
                    let n = h.step(rng.pick(6));
                    if (2..8).contains(&n.0) && (0..ROWS).contains(&n.1) { h = n }
                }
            }
            // Two banks and a long bridge.
            9 => {
                let top = 1 + rng.pick(3) as i32;
                for h in Hex::all().filter(|h| (2..7).contains(&h.0) && !(top..top + 2).contains(&h.1)) {
                    put(h, Tile::Water);
                }
                put(Hex(4, top + flip as i32), Tile::Ground);
            }
            // A round island.
            RING => {
                let c = Hex(4, 2 + flip as i32);
                for h in Hex::all().filter(|h| h.dist(c) > 2) {
                    if h.dist(c) > 3 || rng.pick(5) < 3 { put(h, Tile::Water) }
                }
            }
            // Two halves and a ford.
            11 => {
                let y = 1 + rng.pick(4) as i32;
                for h in Hex::all().filter(|h| h.1 != y && (4..6).contains(&(h.0 + if flip { h.1 / 3 } else { (5 - h.1) / 3 }))) {
                    put(h, Tile::Water);
                }
            }
            // A lake with a shore around it.
            12 => {
                let c = Hex(4, 2 + flip as i32);
                for h in Hex::all().filter(|&h| h.dist(c) < 2 || h.dist(c) == 2 && h.1 == c.1) {
                    put(h, Tile::Water);
                }
            }
            // A bay cuts deep into the field.
            13 => {
                for h in Hex::all().filter(|h| (3..7).contains(&h.0)) {
                    if if flip { h.1 < 3 } else { h.1 > 2 } { put(h, Tile::Water) }
                }
                put(Hex(3, if flip { 2 } else { 3 }), Tile::Ground);
            }
            // Standing stones.
            _ => {
                for i in 0..6 {
                    put(Hex(2 + i % 3 * 2 + rng.pick(2) as i32, i / 3 * 3 + 1 + rng.pick(2) as i32 - (i / 3) as i32), Tile::Rock);
                }
            }
        }
        for _ in 0..2 + rng.pick(3) {
            let t = [Tile::Rock, Tile::Thorn, Tile::Thorn, Tile::Water][rng.pick(4)];
            let h = Hex(2 + rng.pick(6) as i32, rng.pick(6) as i32);
            if shape < 9 || tiles[h.idx()] == Tile::Ground && t != Tile::Water { tiles[h.idx()] = t }
        }
        // Whatever lies out in the water gets a tongue of land.
        if shape > 8 {
            for &h in sites.iter().chain([&start, &gate]) {
                let to = Hex::all().filter(|&n| n != h && tiles[n.idx()] == Tile::Ground && !sites.contains(&n) && n != start && n != gate).min_by_key(|&n| (h.dist(n), n)).unwrap();
                h.line(to).iter().for_each(|n| tiles[n.idx()] = Tile::Ground);
            }
        }
        for &h in sites.iter().chain([&start, &gate]) {
            tiles[h.idx()] = Tile::Ground;
        }
        Self { tiles, goal, start, sites, gate, shape, place: 0 }
    }
    fn fair(&self) -> bool {
        let f = self.flood(self.start, false, |h| self.tile(h) == Tile::Thorn, |_| false);
        let ground: Vec<_> = Hex::all().filter(|&h| matches!(self.tile(h), Tile::Ground | Tile::Ice)).collect();
        ground.len() >= if self.shape > 8 { 19 } else { CELLS * 64 / 100 }
            && ground.len() <= CELLS * 93 / 100
            && ground.iter().filter(|&&h| f.steps(h).is_none()).count() == 0
            && self.sites.iter().chain([&self.gate]).all(|&h| f.steps(h).is_some_and(|n| n <= 16))
            && ground.iter().filter(|h| h.dist(self.start) > 2).count() > 9
            && self.start.near().filter(|&h| self.tile(h) == Tile::Ground).count() >= 2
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

