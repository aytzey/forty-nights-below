use crate::Dice;
use serde::{Deserialize, Serialize};

pub const COLS: i32 = 12;
pub const ROWS: i32 = 7;
/// In so many columns on the left you may place your people, and from this one on the beasts wait.
pub const YOURS: i32 = 4;
pub const THEIRS: i32 = 7;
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
        // Odd rows lie half a hex to the right, so half of the ways lead one column farther there.
        let (x, y) = DIRS[dir];
        Hex(self.0 + x + (y > 0 && self.1 & 1 == 1) as i32 - (y < 0 && self.1 & 1 == 0) as i32, self.1 + y)
    }
    pub fn near(self) -> impl Iterator<Item = Hex> {
        (0..6).map(move |d| self.step(d)).filter(|h| h.valid())
    }
    /// The hexes on the straight way to `o`, which comes last.
    pub fn line(self, o: Hex) -> impl Iterator<Item = Hex> {
        let n = self.dist(o);
        let ((q, r), (s, t)) = (self.axial(), o.axial());
        (1..=n).map(move |i| {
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
        })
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
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Board {
    pub tiles: Vec<Tile>,
    pub start: Hex,
    /// Which generator shape made this board; the next valley avoids it.
    pub shape: u8,
    /// Which land it lies in: hollow, grotto, frost or brink.
    pub place: usize,
    /// Which of its pictures.
    pub view: usize,
}
pub const SHAPES: u8 = 8;
/// What a valley is built around. `#` is rock, `o` the land's own ground, `?` perhaps, `1` or `2` one of the two.
const SHAPE: [[&str; ROWS as usize]; SHAPES as usize] = [
    // Standing stones.
    ["...o....#...", ".#....o...o.", "....#...#...", "..?...#...?.", "....#..o...#", ".o...?..#...", "...#..o...o."],
    // A pond with an island.
    ["...o......#.", ".#....oo....", "....1oooo.o.", "...ooo#ooo..", "....1oooo2..", ".o....2o..#.", "...#.....o.."],
    // A stream with two fords, and one of them is open.
    ["....?.oo..#.", ".#....oo..o.", ".....oo.....", "..o..1...#..", ".....oo...o.", "..#..2......", "....oo...#.."],
    // A wall with two ways around.
    ["...?.....o..", ".o...#...o..", "....#...#...", "..o..#.o..#.", "....#...#...", ".o...#...o..", "...?.....o.."],
    // Everywhere a little.
    ["..o...o...o.", ".....#....?.", ".o.o....o...", "......o#..o.", "...#..o..?..", ".?...o..#...", "....o....o.."],
    // Two lanes.
    ["...?....o...", ".o.....1..o.", "....#.o..#..", "...#oo#oo#o.", "....#..o.#..", ".o.....2..o.", "...?....o..."],
    // The edge is missing.
    ["....oooooooo", ".....?oo..oo", ".#..?.....?o", "......#..#..", "...#.....o..", ".o....o?....", "....#....o#."],
    // A ring.
    ["....oooo....", "..o......o..", "...?..#...?o", "..o..#.#..o.", "...?..#...?o", "..o......o..", "....oooo...."],
];

impl Board {
    pub fn tile(&self, h: Hex) -> Tile {
        if h.valid() { self.tiles[h.idx()] } else { Tile::Rock }
    }
    /// Only rock hides what stands behind it.
    pub fn sees(&self, a: Hex, b: Hex) -> bool {
        a.dist(b) < 2 || a.line(b).all(|h| h == b || self.tile(h) != Tile::Rock)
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

    /// You come from the left and they stand on the right. The land gives the ground its nature.
    pub fn make(avoid: u8, place: usize, rng: &mut Dice) -> Self {
        let mut shape = rng.pick(SHAPES as usize) as u8;
        if shape == avoid {
            shape = (shape + 1) % SHAPES;
        }
        Self::shaped(shape, place, rng)
    }
    pub fn shaped(shape: u8, place: usize, rng: &mut Dice) -> Self {
        // An empty field is still a legal board, should no try ever pass.
        (0..200).map(|_| Self::attempt(shape, place, rng)).find(Self::fair).unwrap_or_else(|| Self { tiles: vec![Tile::Ground; CELLS], ..Self::attempt(shape, place, rng) })
    }
    fn attempt(shape: u8, place: usize, rng: &mut Dice) -> Self {
        let mut tiles = vec![Tile::Ground; CELLS];
        let start = Hex(1, 2 + rng.pick(3) as i32);
        let top = rng.pick(2) == 0;
        // Every land has one kind of ground of its own, so the same shape is another valley in each.
        const OWN: [Tile; 4] = [Tile::Thorn, Tile::Water, Tile::Ice, Tile::Pit];
        let own = OWN[place % 4];
        // And a bit of another's: a third of it.
        let other = OWN[(place + 1 + rng.pick(3)) % 4];
        let half = ['1', '2'][rng.pick(2)];
        for (y, row) in SHAPE[shape as usize].iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                tiles[Hex(x as i32, if top { y as i32 } else { ROWS - 1 - y as i32 }).idx()] = match c {
                    '#' => Tile::Rock,
                    'o' => if rng.pick(3) == 0 { other } else { own },
                    '?' if rng.pick(2) == 0 => own,
                    c if c == half => own,
                    _ => Tile::Ground,
                };
            }
        }
        tiles[start.idx()] = Tile::Ground;
        Self { tiles, start, shape, place, view: rng.pick(3) }
    }
    fn fair(&self) -> bool {
        let map = self.flood(self.start, false, |h| self.tile(h) == Tile::Thorn);
        Hex::all().filter(|&h| matches!(self.tile(h), Tile::Ground | Tile::Ice)).all(|h| map.steps(h).is_some())
            && self.start.near().filter(|&h| self.tile(h) == Tile::Ground).count() >= 4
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

