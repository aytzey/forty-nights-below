// The fight of SPEC.md, as deep as the bots need. No crates: ./run.sh 1600 mixed long
pub const NO: usize = 99;
#[derive(Clone, Copy)]
pub struct Rng(pub u64);
impl Rng {
    pub fn new(s: u64) -> Self {
        let mut r = Rng(s.wrapping_mul(0x9E3779B97F4A7C15) ^ 0xD1B54A32D192ED03 | 1);
        for _ in 0..8 {
            r.n(2);
        }
        r
    }
    pub fn n(&mut self, n: i32) -> i32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) % n.max(1) as u64) as i32
    }
    pub fn pct(&mut self, p: i32) -> bool {
        self.n(100) < p
    }
    pub fn f(&mut self) -> f32 {
        self.n(10000) as f32 / 10000.
    }
}
// Words: the first six answer a way (arrow, blow, push, fire, poison, left alone), and are the own words of the six bodies in that order.
pub const WORD: [&str; 18] = [
    "Swift",
    "Shell",
    "Wings",
    "Ember",
    "Venom",
    "Tusks",
    "Two-headed",
    "Giant",
    "Golden",
    "Swollen",
    "Two-hearted",
    "Howling",
    "Leech",
    "Smoke",
    "Splitting",
    "Glass",
    "Moonmad",
    "Light-eater",
];
pub const SWIFT: u32 = 1;
pub const SHELL: u32 = 2;
pub const WINGS: u32 = 4;
pub const EMBER: u32 = 8;
pub const VENOM: u32 = 16;
pub const TUSKS: u32 = 32;
pub const HEADS: u32 = 1 << 6;
pub const GIANT: u32 = 1 << 7;
pub const GOLD: u32 = 1 << 8;
pub const SWOLLEN: u32 = 1 << 9;
pub const HEARTS: u32 = 1 << 10;
pub const HOWL: u32 = 1 << 11;
pub const LEECH: u32 = 1 << 12;
pub const SMOKE: u32 = 1 << 13;
pub const SPLIT: u32 = 1 << 14;
pub const GLASS: u32 = 1 << 15;
pub const MAD: u32 = 1 << 16;
pub const EATER: u32 = 1 << 17;
pub const ANSWERS: u32 = 63;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Way {
    Arrow,
    Blow,
    Push,
    Fire,
    Poison,
    None,
}
#[derive(Clone, Copy, PartialEq)]
pub enum T {
    Ground,
    Rock,
    Water,
    Thorn,
    Ice,
    Pit,
}
// hexes
fn ax(p: usize) -> (i32, i32) {
    let (x, y) = ((p % 8) as i32, (p / 8) as i32);
    (x - (y - (y & 1)) / 2, y)
}
fn from(q: i32, r: i32) -> usize {
    let x = q + (r - (r & 1)) / 2;
    if (0..8).contains(&x) && (0..5).contains(&r) { (r * 8 + x) as usize } else { NO }
}
pub const DIRS: [(i32, i32); 6] = [(1, 0), (0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1)];
pub struct Tab {
    d: [[u8; 40]; 40],
    nb: [[usize; 6]; 40],
}
pub fn tab() -> &'static Tab {
    static X: std::sync::OnceLock<Tab> = std::sync::OnceLock::new();
    X.get_or_init(|| {
        let mut t = Tab { d: [[0; 40]; 40], nb: [[NO; 6]; 40] };
        for a in 0..40 {
            for b in 0..40 {
                let ((q, r), (s, u)) = (ax(a), ax(b));
                let (x, y) = (q - s, r - u);
                t.d[a][b] = ((x.abs() + y.abs() + (x + y).abs()) / 2) as u8
            }
            for k in 0..6 {
                let (q, r) = ax(a);
                t.nb[a][k] = from(q + DIRS[k].0, r + DIRS[k].1)
            }
        }
        t
    })
}
pub fn dist(a: usize, b: usize) -> i32 {
    tab().d[a][b] as i32
}
pub fn step(a: usize, d: usize) -> usize {
    if a == NO { NO } else { tab().nb[a][d] }
}
fn near(a: usize) -> impl Iterator<Item = usize> {
    tab().nb[a].iter().copied().filter(|&n| n != NO)
}
pub fn toward(a: usize, b: usize) -> usize {
    let ((q, r), (s, t)) = (ax(a), ax(b));
    let (x, y) = ((s - q) as f32, (t - r) as f32);
    let f = |k: usize| {
        let (c, d) = (DIRS[k].0 as f32, DIRS[k].1 as f32);
        x * c + y * d + 0.5 * (x * d + y * c)
    };
    (0..6).max_by(|&i, &j| f(i).total_cmp(&f(j))).unwrap()
}
pub fn ray(a: usize, b: usize) -> Option<usize> {
    let ((q, r), (s, t)) = (ax(a), ax(b));
    let n = dist(a, b);
    (0..6).find(|&k| n > 0 && DIRS[k].0 * n == s - q && DIRS[k].1 * n == t - r)
}
fn line(a: usize, b: usize) -> Vec<usize> {
    let n = dist(a, b);
    let ((q, r), (s, t)) = (ax(a), ax(b));
    (1..=n)
        .map(|i| {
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
            let h = from(rx as i32, rz as i32);
            if h == NO { b } else { h }
        })
        .collect()
}
const SHAPE: [[&str; 5]; 8] = [
    ["..o.o.#.", "...#..o.", "..?..#..", "...o...#", "..o#.o.."],
    ["..o....#", "...1oo.o", "...ooo..", "...1oo2.", "..#..o?."],
    ["..?.o..#", "...?1.o.", "..o.o...", "....2.#.", "..#.o.?."],
    ["..?..o..", "...#..o.", "..o.#..#", "...#..o.", "..?..o.."],
    ["..o.o..o", "......o.", "..o.#o..", "...o..?o", "..?.oo.."],
    ["..?..o..", "...1..o.", "...#oo#o", "...2..o.", "..?..o.."],
    ["..oooooo", "...?...o", ".....#..", "...#..o.", "..o?.o.#"],
    ["...oo...", "..?...?o", "..o..#..", "..?...?o", "...oo..."],
];
#[derive(Clone)]
pub struct Board {
    pub t: [T; 40],
    sees: [u64; 40],
}
impl Board {
    pub fn make(land: usize, r: &mut Rng) -> Board {
        loop {
            let own = [T::Thorn, T::Water, T::Ice, T::Pit][land % 4];
            let mut t = [T::Ground; 40];
            let (s, top, half) = (r.n(8) as usize, r.n(2) == 0, if r.n(2) == 0 { '1' } else { '2' });
            for y in 0..5 {
                for (x, c) in SHAPE[s][y].chars().enumerate() {
                    t[if top { y * 8 + x } else { (4 - y) * 8 + x }] = match c {
                        '#' => T::Rock,
                        'o' if r.n(3) > 0 => own,
                        '?' if r.n(2) == 0 => own,
                        c if c == half => own,
                        _ => T::Ground,
                    }
                }
            }
            let ok = |p: usize| matches!(t[p], T::Ground | T::Thorn | T::Ice);
            if !ok(16) {
                continue;
            }
            let mut seen = 1u64 << 16;
            let mut go = vec![16];
            while let Some(p) = go.pop() {
                for n in near(p) {
                    if ok(n) && seen >> n & 1 == 0 {
                        seen |= 1 << n;
                        go.push(n)
                    }
                }
            }
            if (0..40).any(|p| ok(p) && seen >> p & 1 == 0) {
                continue;
            }
            let mut sees = [0u64; 40];
            for a in 0..40 {
                for b in 0..40 {
                    if line(a, b).iter().all(|&h| h == b || t[h] != T::Rock) {
                        sees[a] |= 1 << b
                    }
                }
            }
            return Board { t, sees };
        }
    }
}
/// Every number that may still move.
#[derive(Clone, Copy)]
pub struct Tune {
    pub ban: i32,
    pub turns: i32,
    pub drop: i32,
    pub rest: i32,
    pub price: i32,
    pub bowls: i32,
    pub bowl: i32,
    /// Cakes bought before each expedition, when there is amber after the forge.
    pub cakes: i32,
    pub cake: i32,
    pub wound: i32,
    pub paths: i32,
    pub same: bool,
    pub greedy: i32,
    pub each: i32,
    pub light: i32,
    pub p1: i32,
    pub p2: i32,
    pub sell: i32,
    pub eggp: i32,
    pub die: i32,
    pub run: i32,
    pub crit: i32,
    pub pals: i32,
    pub breath: i32,
    pub camp: i32,
    pub bhp: f32,
    pub bdmg: i32,
    pub fdoor: i32,
    pub fcrit: i32,
    pub fdead: i32,
    pub froom: i32,
    pub elder: i32,
    pub hart: i32,
    pub wild: i32,
    pub inherit: i32,
    pub size: [usize; 9],
    pub noanswer: bool,
    pub half: bool,
    pub norun: bool,
    pub pack: [usize; 9],
}
impl Default for Tune {
    fn default() -> Self {
        Tune {
            ban: 0,
            turns: 100,
            drop: 12,
            rest: 5,
            price: 8,
            bowls: 1,
            bowl: 5,
            cakes: 0,
            cake: 6,
            wound: 67,
            paths: 0,
            same: false,
            greedy: 2,
            each: 0,
            light: 7,
            p1: 20,
            p2: 40,
            sell: 4,
            eggp: 8,
            die: 25,
            run: 67,
            crit: 10,
            pals: 10,
            breath: 0,
            camp: 13,
            bhp: 1.0,
            bdmg: 0,
            fdoor: 3,
            fcrit: 2,
            fdead: 3,
            froom: 2,
            elder: 8,
            hart: 60,
            wild: 33,
            inherit: 50,
            size: [0, 12, 12, 13, 13, 14, 14, 15, 16],
            noanswer: false,
            half: true,
            norun: false,
            pack: [0, 3, 3, 3, 3, 4, 4, 4, 4],
        }
    }
}
/// One figure, on either side.
#[derive(Clone, Copy)]
pub struct Fig {
    pub k: usize,
    pub man: bool,
    pub hp: i32,
    pub max: i32,
    pub lo: i32,
    pub hi: i32,
    pub speed: i32,
    pub steps: i32,
    pub reach: i32,
    pub w: u32,
    pub age: i32,
    pub at: usize,
    pub up: bool,
    pub away: bool,
    pub dead: bool,
    pub fresh: bool,
    pub rank: i32,
    pub way: Way,
    pub leaves: bool,
    pub since: i32,
    pub tot: [i32; 5],
    pub stub: i32,
    /// What a wound could leave behind, set when somebody reaches the Edge.
    pub mark: u32,
    /// Words of the people it has killed.
    pub took: u32,
    pub fear: i32,
    pub broken: bool,
    pub risen: bool,
    pub nature: u8,
    pub rest: [i32; 4],
    pub skip: bool,
    pub pin: bool,
    pub poison: i32,
    pub guard: usize,
    pub want: usize,
    pub roar: usize,
    pub watch: bool,
    pub safe: usize,
    pub runs: bool,
    pub asked: bool,
    pub blown: bool,
    pub beat: bool,
    pub split: bool,
    pub twin: usize,
    pub great: bool,
    pub id: usize,
    pub wound: Way,
    pub lost: i32,
    pub first: bool,
    pub waited: bool,
}
pub const F0: Fig = Fig {
    k: 0,
    man: false,
    hp: 0,
    max: 0,
    lo: 0,
    hi: 0,
    speed: 0,
    steps: 0,
    reach: 1,
    w: 0,
    age: 0,
    at: NO,
    up: true,
    away: false,
    dead: false,
    fear: 0,
    fresh: true,
    rank: 0,
    way: Way::Blow,
    leaves: false,
    since: 0,
    tot: [0; 5],
    stub: 2,
    mark: 0,
    took: 0,
    broken: false,
    risen: false,
    nature: 0,
    rest: [0; 4],
    skip: false,
    pin: false,
    poison: 0,
    guard: NO,
    want: NO,
    roar: NO,
    watch: false,
    safe: NO,
    runs: false,
    asked: false,
    blown: false,
    beat: false,
    split: false,
    twin: NO,
    great: false,
    id: NO,
    wound: Way::None,
    lost: 0,
    first: true,
    waited: false,
};
/// HP, speed, steps, damage, reach. Lal, Boran, Saye, Tove.
pub const FOLK: [(i32, i32, i32, i32, i32, i32); 4] = [(18, 7, 3, 3, 5, 4), (28, 3, 3, 3, 6, 1), (20, 5, 3, 3, 4, 4), (22, 4, 3, 2, 4, 2)];
/// Fox, Shellback, Moth, Newt, Toad, Boar, White Hart.
pub const BEAST: [(i32, i32, i32, i32, i32, i32); 7] =
    [(7, 8, 4, 2, 3, 1), (11, 1, 2, 3, 5, 1), (6, 6, 3, 1, 2, 3), (9, 5, 3, 2, 3, 1), (10, 2, 2, 1, 3, 3), (10, 4, 3, 2, 4, 1), (0, 5, 4, 5, 8, 1)];
pub const REST: [[i32; 4]; 4] = [[0, 2, 2, 2], [0, 1, 2, 3], [0, 3, 3, 2], [0, 2, 3, 99]];
fn worn(f: &mut Fig, own: u32) {
    let w = f.w & !own;
    if w & SWIFT > 0 {
        f.steps += 2;
        f.speed += 3
    }
    if w & TUSKS > 0 {
        f.lo += 1;
        f.hi += 1
    }
    if w & GIANT > 0 {
        f.max += 8;
        f.lo += 1;
        f.hi += 1;
        f.steps -= 1
    }
    if w & MAD > 0 {
        f.lo += 2;
        f.hi += 2
    }
    f.hp = f.max
}
pub fn person(k: usize, rank: i32, w: u32, iron: i32) -> Fig {
    let b = FOLK[k];
    let a = rank / 2 + iron;
    let way = [Way::Arrow, Way::Blow, Way::Fire, Way::Blow][k];
    let mut f = Fig { k, man: true, max: b.0 + 3 * rank, speed: b.1, steps: b.2, lo: b.3 + a, hi: b.4 + a, reach: b.5, w, rank, way, ..F0 };
    worn(&mut f, 0);
    f
}
/// Somebody the wood has taken: the numbers and the attack of the class, on the other side. k is 7.
pub fn taken(k: usize, rank: i32, w: u32) -> Fig {
    Fig { k: 7, man: false, age: 2, ..person(k, rank, w, 0) }
}
pub fn beast(k: usize, stage: i32, w: u32, t: &Tune) -> Fig {
    let b = BEAST[k];
    let own = if k < 6 { 1 << k } else { 0 };
    let mut f = Fig {
        k,
        max: (b.0 as f32 * t.bhp).round() as i32 + 3 * stage,
        speed: b.1,
        steps: b.2,
        lo: b.3 + stage + t.bdmg,
        hi: b.4 + stage + t.bdmg,
        reach: b.5,
        w: w | own,
        age: stage,
        way: if matches!(k, 2 | 4) { Way::Arrow } else { Way::Blow },
        ..F0
    };
    worn(&mut f, own);
    f
}
impl Fig {
    pub fn has(&self, w: u32) -> bool {
        self.w & w > 0
    }
    pub fn avg(&self) -> f32 {
        (self.lo + self.hi) as f32 / 2.
    }
    /// Elders and the Hart can't be moved or put to sleep.
    pub fn firm(&self) -> bool {
        self.great || self.leaves
    }
    pub fn edge(&self) -> bool {
        self.man && self.up && self.hp <= 0
    }
    fn grown(&self) -> bool {
        self.age > 0 || self.k == 6
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    pub to: usize,
    pub s: usize,
    pub t: usize,
    pub v: f32,
} // s 0..3 skill, 4 nothing, 5 wait. t figure, or 100 + hex
#[derive(Clone, Default, Debug)]
pub struct Log {
    pub crit: [i32; 2],
    pub edge: i32,
    pub coin: i32,
    pub dead: i32,
    pub breaks: i32,
    pub rises: i32,
    pub slams: i32,
    pub sunk: i32,
    pub away: i32,
    pub killed: i32,
    pub ran: i32,
    pub turns: [i32; 2],
    pub used: [[i32; 5]; 4],
    pub acts: i32,
    pub ate: i32,
    pub hearts: i32,
    pub burst: i32,
    pub split: i32,
    pub bturn: i32,
    pub bact: i32,
    pub changed: i32,
    pub skills: [i32; 2],
}
#[derive(Clone)]
pub struct Fight {
    pub crown: [bool; 40],
    pub crowned: i32,
    /// Second acts still in the queue, they lie at its end.
    pub twice: usize,
    /// 1: people act first in round 1, -1: beasts.
    pub early: i32,
    /// Words that can be born now, and those the winter has seen.
    pub open: u32,
    pub seen: u32,
    hold: bool,
    /// The first fight of the first winter: no critical hits on people, every coin holds.
    pub gentle: bool,
    /// Before this round nobody walks off the board in their first room.
    pub stay: i32,
    /// The next blow of this one is a critical hit.
    pub sure: usize,
    pub b: Board,
    pub f: Vec<Fig>,
    pub fire: [i32; 40],
    pub round: i32,
    pub q: Vec<usize>,
    pub r: Rng,
    pub dark: bool,
    pub t: Tune,
    pub log: Log,
    pub ways: [i32; 5],
    pub howl: bool,
    pub scared: bool,
}
impl Fight {
    pub fn new(b: Board, men: &[Fig], pack: &[Fig], dark: bool, t: &Tune, seed: u64) -> Self {
        let mut x = Fight {
            crown: [false; 40],
            crowned: 0,
            twice: 0,
            early: 0,
            open: HEADS | GIANT | SWOLLEN | HEARTS,
            seen: !0,
            hold: false,
            gentle: false,
            stay: 0,
            sure: NO,
            b,
            f: vec![],
            fire: [0; 40],
            round: 0,
            q: vec![],
            r: Rng::new(seed),
            dark,
            t: *t,
            log: Log::default(),
            ways: [0; 5],
            howl: false,
            scared: false,
        };
        for m in men {
            let front = m.k == 1 || m.k == 3;
            let mut s: Vec<usize> =
                (0..40).filter(|&p| if front { (1..3).contains(&(p % 8)) } else { p % 8 < 2 }).filter(|&p| x.free(p) && x.b.t[p] != T::Thorn).collect();
            s.sort_by_key(|&p| ((p / 8) as i32 - 2).abs() * 2 + if front { -2 * (p % 8) as i32 } else { (p % 8) as i32 });
            let p = s[0];
            x.f.push(Fig { at: p, ..*m })
        }
        for m in pack {
            let s: Vec<usize> = (0..40).filter(|&p| p % 8 >= 5 && x.free(p) && x.b.t[p] != T::Thorn).collect();
            let s = if s.is_empty() { (0..40).filter(|&p| p % 8 >= 3 && x.free(p)).collect() } else { s };
            let back = m.reach > 1;
            let p = *s.iter().min_by_key(|&&p| (if back { -((p % 8) as i32) } else { (p % 8) as i32 }) * 3 + x.r.n(5)).unwrap();
            x.f.push(Fig { at: p, ..*m })
        }
        x
    }
    pub fn who(&self, h: usize) -> usize {
        (0..self.f.len()).find(|&i| self.f[i].up && self.f[i].at == h).unwrap_or(NO)
    }
    fn stands(&self, h: usize) -> bool {
        h != NO && matches!(self.b.t[h], T::Ground | T::Thorn | T::Ice)
    }
    fn free(&self, h: usize) -> bool {
        self.stands(h) && self.who(h) == NO
    }
    pub fn side(&self, man: bool) -> Vec<usize> {
        (0..self.f.len()).filter(|&i| self.f[i].up && self.f[i].man == man).collect()
    }
    pub fn over(&self) -> bool {
        self.side(true).is_empty() || self.side(false).is_empty() || self.round > 20
    }
    fn sees(&self, a: usize, b: usize) -> bool {
        self.b.sees[a] >> b & 1 == 1
    }
    fn sore(&self, i: usize, h: usize) -> i32 {
        let f = &self.f[i];
        if f.has(WINGS) {
            return 0;
        }
        3 * (self.b.t[h] == T::Thorn) as i32 + if self.fire[h] > 0 { if f.has(EMBER) { 0 } else { 3 } } else { 0 }
    }
    /// Hexes it can walk to: (hurt, steps, before).
    pub fn reach(&self, i: usize) -> Vec<Option<(i32, i32, usize)>> {
        let f = &self.f[i];
        let mut m = vec![None; 40];
        m[f.at] = Some((0, 0, NO));
        if f.pin {
            return m;
        }
        let mut occ = [NO; 40];
        for (j, o) in self.f.iter().enumerate() {
            if o.up {
                occ[o.at] = j
            }
        }
        let mut open = vec![(0, 0, f.at)];
        while let Some(k) = open.iter().enumerate().min_by_key(|x| (x.1.0, x.1.1)).map(|x| x.0) {
            let (h, s, p) = open.swap_remove(k);
            if m[p].is_some_and(|x| (x.0, x.1) < (h, s)) || s >= f.steps.max(1) {
                continue;
            }
            for n in near(p) {
                let fly = f.has(WINGS);
                if self.b.t[n] == T::Rock || !fly && (!self.stands(n) || occ[n] != NO && self.f[occ[n]].man != f.man) {
                    continue;
                }
                let c = (h + self.sore(i, n), s + 1);
                if m[n].is_none_or(|x| c < (x.0, x.1)) {
                    m[n] = Some((c.0, c.1, p));
                    open.push((c.0, c.1, n))
                }
            }
        }
        for h in 0..40 {
            if h != f.at && (occ[h] != NO || !self.stands(h)) {
                m[h] = m[h].filter(|_| false)
            }
        }
        m
    }
    pub fn go(&mut self, i: usize, to: usize) {
        let from = self.f[i].at;
        if from == to {
            return;
        }
        let m = self.reach(i);
        let Some(x) = m[to] else { return };
        // Watched ground: the first one that comes into range is shot and stops.
        if !self.f[i].man {
            for l in 0..self.f.len() {
                let w = self.f[l];
                if w.up && w.watch && dist(w.at, to) <= w.reach + 1 && self.sees(w.at, to) {
                    self.f[l].watch = false;
                    self.f[i].at = to;
                    if x.0 > 0 {
                        self.hurt(i, x.0, Way::Push, NO)
                    }
                    if self.f[i].up {
                        self.hit(l, i, w.lo + 2, w.hi + 2, Way::Arrow);
                    }
                    return;
                }
            }
        }
        self.f[i].at = to;
        if x.0 > 0 {
            self.hurt(i, x.0, Way::Push, NO)
        }
    }
    pub fn odds(&self, s: usize, t: usize) -> i32 {
        let a = &self.f[s];
        self.t.crit * if self.dark && !a.man { 2 } else { 1 }
            + self.t.pals * (0..self.f.len()).filter(|&o| o != s && self.f[o].up && self.f[o].man == a.man && dist(self.f[o].at, self.f[t].at) == 1).count() as i32
    }
    fn cut(&self, t: usize, way: Way) -> bool {
        self.t.half
            && match way {
                Way::Arrow => self.f[t].has(SWIFT),
                Way::Blow => self.f[t].has(SHELL),
                Way::Fire => self.f[t].has(EMBER),
                _ => false,
            }
    }
    /// One blow of s on t. True when it landed.
    pub fn hit(&mut self, s: usize, t: usize, lo: i32, hi: i32, way: Way) -> bool {
        if !self.f[t].up {
            return false;
        }
        let (mut t, mut half) = (t, 0);
        let g = self.f[t].guard;
        if way == Way::Blow && g != NO && self.f[g].up && !self.f[g].edge() && self.f[s].man != self.f[t].man {
            if dist(self.f[g].at, self.f[t].at) <= 1 {
                t = g;
                half = 1
            }
        }
        // The loyal one takes the blow for a neighbour on the Edge.
        if self.f[t].edge()
            && !self.f[s].man
            && let Some(l) = (0..self.f.len()).find(|&l| {
                let f = &self.f[l];
                f.man && f.up && f.k < 4 && f.nature == 3 && !f.edge() && dist(f.at, self.f[t].at) == 1
            })
        {
            t = l
        }
        let c = {
            let p = if self.sure == s {
                100
            } else if self.gentle && self.f[t].man {
                0
            } else {
                self.odds(s, t)
            };
            if self.sure == s {
                self.sure = NO
            }
            self.r.pct(p)
        };
        if self.f[t].has(SMOKE) && !self.f[t].blown && !c {
            self.f[t].blown = true;
            return false;
        }
        let mut n = lo + self.r.n(hi - lo + 1);
        if self.f[s].man && self.dark && self.f[s].has(EATER) {
            n += 2
        }
        if self.f[s].risen {
            n += 2
        }
        if self.f[s].man && self.f[s].nature == 1 && dist(self.f[s].at, self.f[t].at) == 1 {
            n += 1
        }
        if self.f[s].has(GLASS) {
            n *= 2
        }
        if self.f[t].has(GLASS) {
            n *= 2
        }
        if half > 0 && !c {
            n = (n + 1) / 2
        }
        if c {
            n *= 2;
            self.log.crit[!self.f[s].man as usize] += 1
        } else if self.cut(t, way) {
            n = (n + 1) / 2
        }
        self.hurt(t, n, way, s);
        if self.f[t].dead && !self.f[t].man && self.f[s].man && self.f[s].nature == 2 {
            for m in self.side(true) {
                self.calm(m, 1)
            }
        }
        if c {
            if self.f[t].man {
                let k = self.t.fcrit;
                self.dread(t, k)
            } else if self.f[s].man {
                self.calm(s, 1)
            }
        }
        if self.f[s].up && self.f[s].has(LEECH) && self.f[s].hp > 0 {
            self.f[s].hp = (self.f[s].hp + n / 2).min(self.f[s].max)
        }
        if self.f[t].up && self.f[t].man != self.f[s].man {
            if self.f[s].has(VENOM) {
                self.f[t].poison = 2
            }
            if self.f[s].has(EMBER) {
                let h = self.f[t].at;
                if self.stands(h) {
                    self.fire[h] = 2
                }
            }
            if self.f[s].k == 2 && !self.f[s].man {
                self.dread(t, 1)
            }
            if self.f[s].has(TUSKS) && !self.hold && !(self.f[s].man && self.f[s].k == 1) && !(self.f[s].k == 6 && self.round % 2 == 0) {
                let d = toward(self.f[s].at, self.f[t].at);
                self.push(t, d, 1, s)
            }
        }
        true
    }
    pub fn hurt(&mut self, t: usize, n: i32, way: Way, by: usize) {
        let f = self.f[t];
        if !f.up || n <= 0 {
            return;
        }
        if !f.man && (by == NO || self.f[by].man) {
            if way != Way::None {
                self.f[t].wound = way;
                if (way as usize) < 5 {
                    self.ways[way as usize] += n.min(f.hp);
                    self.f[t].tot[way as usize] += n.min(f.hp)
                }
            }
        }
        if f.man {
            if f.safe != NO && self.f[f.safe].up && f.hp <= n {
                self.f[t].hp = f.hp.max(1);
                return;
            }
            self.f[t].lost += n.min(f.hp.max(0))
        }
        if f.edge() {
            self.log.coin += 1;
            let p = self.t.die;
            if !self.gentle && self.r.pct(p) {
                if by != NO && !self.f[by].man {
                    self.f[by].took |= f.w
                }
                self.fall(t)
            }
            return;
        }
        self.f[t].hp -= n;
        // The Elder in the first room: at half its HP it goes, and nothing brings it down.
        if f.leaves && self.f[t].hp * 2 <= f.max {
            self.f[t].hp = self.f[t].hp.max(1);
            self.f[t].runs = true;
            return;
        }
        if self.f[t].hp <= 0 {
            self.f[t].hp = 0;
            if f.has(HEARTS) && !f.beat {
                self.f[t].beat = true;
                self.f[t].hp = f.max / 2;
                self.log.hearts += 1;
                return;
            }
            if f.has(SWOLLEN) && !f.beat {
                self.f[t].beat = true;
                self.log.burst += 1;
                for o in 0..self.f.len() {
                    if o != t && self.f[o].up && dist(self.f[o].at, f.at) == 1 {
                        self.hurt(o, 4, Way::None, NO)
                    }
                }
            }
            if f.twin != NO && self.f[f.twin].up {
                self.f[t].up = false;
                self.f[f.twin].twin = NO;
                if f.id != NO {
                    let (id, w) = (f.id, f.wound);
                    self.f[f.twin].id = id;
                    self.f[f.twin].wound = w;
                    self.f[t].id = NO
                }
                return;
            }
            if f.man {
                self.log.edge += 1;
                self.f[t].mark = match (way, by) {
                    (Way::Push, NO) => TUSKS,
                    (Way::Push, _) => WINGS,
                    (Way::Fire, NO) => EMBER,
                    (Way::Poison, _) => VENOM,
                    (_, NO) => SWOLLEN,
                    _ => {
                        let (wild, own) = (self.f[by].w >> 6 << 6, if self.f[by].k < 6 { 1 << self.f[by].k } else { TUSKS });
                        if wild > 0 && self.r.pct(50) { 1 << wild.trailing_zeros() } else { own }
                    }
                };
                for m in self.side(true) {
                    let k = self.t.fdoor;
                    self.dread(m, k)
                }
            } else {
                self.fall(t)
            }
            return;
        }
        if f.has(SPLIT) && !f.split && self.f[t].hp > 1 {
            if let Some(h) = near(f.at).find(|&h| self.free(h)) {
                self.log.split += 1;
                let a = self.f[t].hp;
                let j = self.f.len();
                self.f[t].split = true;
                self.f[t].hp = a - a / 2;
                self.f[t].twin = j;
                let c = Fig { hp: a / 2, at: h, twin: t, id: NO, lost: 0, ..self.f[t] };
                self.f.push(c);
                self.q.push(j)
            }
        }
        let f = self.f[t];
        if f.man || f.great || f.leaves || f.runs || self.t.norun {
        } else if f.has(GOLD) {
            self.f[t].runs = true;
            self.log.ran += 1
        } else if !f.asked && f.hp * if self.scared { 3 } else { 2 } <= f.max * if self.scared { 2 } else { 1 } {
            self.f[t].asked = true;
            let p = if f.age > 1 || f.has(MAD) {
                0
            } else if f.has(HEADS) {
                100
            } else {
                self.t.run
            };
            if self.r.pct(p) {
                self.f[t].runs = true;
                self.log.ran += 1
            } else if f.w >> 6 == 0 && self.r.pct(self.t.turns) {
                // It doesn't run, it changes.
                let pool: Vec<u32> = (6..18).map(|i| 1u32 << i).filter(|w| w & self.open & !(GOLD | HOWL | MAD) > 0).collect();
                let w = pool[self.r.n(pool.len() as i32) as usize];
                self.log.changed += 1;
                let x = &mut self.f[t];
                x.w |= w;
                if w == GIANT {
                    x.max += 8;
                    x.hp += 8;
                    x.lo += 1;
                    x.hi += 1;
                    x.steps = (x.steps - 1).max(1)
                }
                x.hp = (x.hp + 5).min(x.max);
                if self.seen & w == 0 {
                    self.seen |= w;
                    for m in self.side(true) {
                        self.dread(m, 1)
                    }
                }
            }
        }
    }
    fn fall(&mut self, t: usize) {
        self.f[t].up = false;
        self.f[t].dead = true;
        if self.f[t].man {
            self.log.dead += 1;
            for m in self.side(true) {
                let k = self.t.fdead;
                self.dread(m, k)
            }
        } else {
            self.log.killed += 1
        }
    }
    fn calm(&mut self, i: usize, n: i32) {
        self.f[i].fear = (self.f[i].fear - n).max(0)
    }
    pub fn dread(&mut self, i: usize, n: i32) {
        let f = self.f[i];
        if !f.man || !f.up || f.k > 3 || f.has(MAD) || f.twin != NO && f.id == NO {
            return;
        }
        let mut n = n;
        if f.nature == 5 {
            let k = n.min(f.stub);
            self.f[i].stub -= k;
            n -= k
        }
        self.f[i].fear += n * if f.has(HEADS) { 2 } else { 1 };
        if self.f[i].fear < 10 {
            return;
        }
        if f.risen {
            self.f[i].fear = 9
        } else if f.broken {
            self.f[i].fear = 6;
            if !f.edge() {
                self.f[i].hp = 0;
                self.f[i].mark = 0;
                self.log.edge += 1
            }
        } else if {
            let p = if f.nature == 9 { 67 } else { 33 };
            self.r.pct(p)
        } {
            self.log.rises += 1;
            self.f[i].risen = true;
            self.f[i].fear = 0;
            self.f[i].hp = (f.hp + 8).min(f.max);
            for m in self.side(true) {
                if m != i {
                    self.calm(m, 2)
                }
            }
        } else {
            self.log.breaks += 1;
            self.f[i].broken = true;
            self.f[i].fresh = true;
            self.f[i].fear = 6;
            for m in self.side(true) {
                if m != i && self.f[m].fear < 9 {
                    self.f[m].fear += 1
                }
            }
        }
    }
    /// Where a push ends: hex, hurt, 1 water 2 pit, body it hits.
    pub fn shove(&self, t: usize, d: usize, n: i32) -> (usize, i32, u8, usize) {
        let f = &self.f[t];
        if f.has(WINGS) || f.firm() {
            return (f.at, 0, 0, NO);
        }
        let (mut p, mut h, mut left) = (f.at, 0, n);
        while left > 0 {
            let x = step(p, d);
            if x == NO || self.b.t[x] == T::Rock {
                return (p, h + 3, 0, NO);
            }
            let o = self.who(x);
            if o != NO && o != t {
                return (p, h + 3, 0, o);
            }
            match self.b.t[x] {
                T::Water => return (x, h, 1, NO),
                T::Pit => return (p, h, 2, NO),
                _ => {}
            }
            p = x;
            h += self.sore(t, x);
            left -= 1;
            if self.b.t[x] == T::Ice && left == 0 {
                left = 1
            }
        }
        (p, h, 0, NO)
    }
    pub fn push(&mut self, t: usize, d: usize, n: i32, by: usize) {
        if !self.f[t].up {
            return;
        }
        let (p, h, e, o) = self.shove(t, d, n);
        self.f[t].at = p;
        if e == 1 {
            self.f[t].skip = true;
            self.log.sunk += 1;
            if !self.f[t].man {
                self.f[t].wound = Way::Push
            }
        }
        if h > 0 {
            self.log.slams += 1;
            self.hurt(t, h, Way::Push, by);
            if o != NO {
                self.hurt(o, 3, Way::Push, by)
            }
        }
        if e == 2 && self.f[t].up {
            self.log.sunk += 1;
            if self.f[t].man {
                if self.f[t].hp > 0 {
                    self.hurt(t, 99, Way::Push, by)
                }
            } else {
                self.ways[2] += self.f[t].hp;
                self.f[t].wound = Way::Push;
                self.fall(t)
            }
        }
    }
    fn wants(&mut self) {
        let men = self.side(true);
        let mut load = vec![0; self.f.len()];
        for i in self.side(false) {
            let f = self.f[i];
            if men.is_empty() {
                return;
            }
            let pal = |m: usize| men.iter().filter(|&&o| o != m && dist(self.f[o].at, self.f[m].at) <= 1).count() as i32;
            let v = |m: usize| {
                let x = &self.f[m];
                (match f.k {
                    0 => -x.hp * 2,
                    1 => -dist(f.at, x.at) * 6,
                    2 => x.fear * 5,
                    3 => pal(m) * 12,
                    4 => -pal(m) * 12 + dist(f.at, x.at),
                    7 => -dist(f.at, x.at) * 6,
                    5 => ray(f.at, x.at).is_some() as i32 * 12 - dist(f.at, x.at),
                    _ => 0,
                }) - load[m] * 25
                    + if x.has(GOLD) { 40 } else { 0 }
                    - if x.edge() && f.k != 0 { 15 } else { 0 }
            };
            let best = men.iter().copied().max_by_key(|&m| (v(m), m)).unwrap();
            load[best] += 1;
            self.f[i].want = best
        }
    }
    pub fn round_starts(&mut self) {
        self.round += 1;
        for x in &mut self.fire {
            *x = (*x - 1).max(0)
        }
        for f in &mut self.f {
            f.blown = false;
            f.waited = false
        }
        self.wants();
        let mut o: Vec<usize> = (0..self.f.len()).filter(|&i| self.f[i].up).collect();
        let e = if self.round == 1 { self.early } else { 0 };
        o.sort_by_key(|&i| (if self.f[i].man { -e } else { e }, -self.f[i].speed, !self.f[i].man, i));
        let twice: Vec<usize> = o.iter().copied().filter(|&i| self.f[i].great).collect();
        self.twice = twice.len();
        o.extend(twice);
        o.reverse();
        self.q = o;
        self.crown = [false; 40];
        if self.round % 2 == 0
            && let Some(h) = (0..self.f.len()).find(|&i| self.f[i].k == 6 && self.f[i].up)
        {
            let at = self.f[h].at;
            for p in 0..40 {
                self.crown[p] = dist(p, at) != 1
            }
        }
        for i in 0..self.f.len() {
            if self.f[i].up && !self.f[i].man && self.f[i].has(EATER) {
                self.log.ate += 1
            }
        }
    }
    fn begin(&mut self, i: usize) -> bool {
        if self.f[i].waited {
            return true;
        }
        self.log.acts += 1;
        for m in &mut self.f {
            if m.guard == i {
                m.guard = NO
            }
            if m.safe == i {
                m.safe = NO
            }
            if m.roar == i {
                m.roar = NO
            }
        }
        let f = &mut self.f[i];
        f.watch = false;
        for x in &mut f.rest {
            if *x < 90 {
                *x = (*x - 1).max(0)
            }
        }
        if f.runs && f.since == 0 {
            f.since = self.round
        }
        if f.runs && !f.skip && (f.leaves && self.round >= self.stay || !f.leaves && f.at % 8 == 7 && !f.pin && self.round > f.since) {
            f.up = false;
            f.away = true;
            self.log.away += 1;
            return false;
        }
        if f.first {
            self.f[i].first = false;
            if self.f[i].has(HOWL) {
                if self.f[i].man {
                    self.scared = true
                } else {
                    for m in self.side(true) {
                        self.dread(m, 2)
                    }
                }
            }
        }
        if self.f[i].poison > 0 {
            self.f[i].poison -= 1;
            self.hurt(i, 2, Way::Poison, NO)
        }
        let h = self.f[i].at;
        if self.f[i].up && self.fire[h] > 0 && self.b.t[h] != T::Water {
            let n = self.sore(i, h).min(3);
            self.hurt(i, n, Way::Fire, NO)
        }
        if !self.f[i].up {
            return false;
        }
        if self.f[i].skip {
            self.f[i].skip = false;
            let h = self.f[i].at;
            if !self.stands(h) {
                if let Some(x) = (0..40).filter(|&x| self.free(x)).min_by_key(|&x| (dist(x, h), self.sore(i, x))) {
                    self.f[i].at = x
                }
            }
            return false;
        }
        true
    }
    pub fn turn(&mut self, bot: &mut dyn FnMut(&Fight, usize) -> Plan) {
        while self.q.is_empty() {
            self.round_starts()
        }
        let again = self.q.len() <= self.twice;
        self.twice -= again as usize;
        let i = self.q.pop().unwrap();
        if !self.f[i].up {
            return;
        }
        // A second act has no start of a turn.
        if !again && !self.begin(i) {
            self.f[i].pin = false;
            return;
        }
        if again && self.f[i].skip {
            return;
        }
        self.log.turns[!self.f[i].man as usize] += 1;
        if self.f[i].k == 6 && self.round % 2 == 0 {
            if !again {
                // A round with a crown: it strikes without walking.
                self.f[i].pin = true;
                let p = self.brain(i);
                self.act(i, p);
                self.f[i].pin = false;
            } else {
                for m in self.side(true) {
                    if self.crown[self.f[m].at] {
                        self.crowned += 1;
                        self.hurt(m, 5, Way::None, i)
                    }
                }
            }
            return;
        }
        if self.f[i].man && self.f[i].k < 4 {
            if self.f[i].broken {
                self.log.bturn += 1;
                if self.f[i].fresh || self.r.pct(33) {
                    self.f[i].fresh = false;
                    self.log.bact += 1;
                    self.nature(i);
                    self.f[i].pin = false;
                    return;
                }
            }
            let p = bot(self, i);
            if p.s == 5 {
                self.f[i].waited = true;
                // Last of all, but before the second acts.
                self.q.insert(self.twice, i);
                return;
            }
            self.act(i, p)
        } else if self.f[i].man {
            let p = self.brain(i);
            self.act(i, p)
        } else {
            let p = self.brain(i);
            self.act(i, p)
        }
        self.f[i].pin = false
    }
    /// What somebody broken does instead of your order.
    fn nature(&mut self, i: usize) {
        let m = self.reach(i);
        let spots: Vec<usize> = (0..40).filter(|&h| m[h].is_some()).collect();
        match self.f[i].nature {
            0 => {
                let to = *spots.iter().min_by_key(|&&h| (h % 8, m[h].unwrap().1)).unwrap();
                self.go(i, to)
            }
            1 => {
                let u = self.f[i];
                let Some(o) = (0..self.f.len()).filter(|&o| o != i && self.f[o].up).min_by_key(|&o| (dist(self.f[o].at, u.at), o)) else { return };
                let q = self.f[o].at;
                let to = *spots.iter().min_by_key(|&&p| ((dist(p, q) - u.reach).max(0), m[p].unwrap().0, m[p].unwrap().1)).unwrap();
                self.go(i, to);
                if self.f[i].up && dist(self.f[i].at, q) <= u.reach {
                    self.hit(i, o, u.lo, u.hi, u.way);
                }
            }
            2 => {
                for m in self.side(true) {
                    self.dread(m, 1)
                }
            }
            3 => {
                if let Some(o) = self.side(true).into_iter().filter(|&o| o != i).min_by_key(|&o| self.f[o].hp) {
                    let q = self.f[o].at;
                    let to = *spots.iter().min_by_key(|&&p| (dist(p, q), m[p].unwrap().0)).unwrap();
                    self.go(i, to)
                }
            }
            _ => {}
        }
    }
    pub fn act(&mut self, i: usize, p: Plan) {
        self.go(i, p.to);
        if !self.f[i].up || self.f[i].at != p.to || p.s > 3 {
            return;
        }
        if self.f[i].man && self.f[i].k < 4 {
            self.log.used[self.f[i].k][p.s] += 1
        } else if !self.f[i].man && !self.f[i].runs {
            self.log.skills[(p.s > 0) as usize] += 1
        }
        if self.can(i, p.s, p.to, p.t) {
            self.skill(i, p.s, p.t)
        }
    }
    /// Whether i can use skill s from hex p on t.
    pub fn can(&self, i: usize, s: usize, p: usize, t: usize) -> bool {
        let u = &self.f[i];
        if s > 3 || u.rest[s] > 0 {
            return s > 3;
        }
        if u.man && u.k < 4 && (s > 0 && self.t.ban == 99 || self.t.ban == (u.k * 4 + s + 1) as i32 || u.rank < 2 && s == 3) {
            return false;
        }
        if t >= 100 {
            return u.man && u.k == 2 && s == 1 && dist(p, t - 100) == 1;
        }
        let v = &self.f[t];
        if !v.up {
            return false;
        }
        let me = t == i;
        let d = if me { 0 } else { dist(p, v.at) };
        let foe = v.man != u.man;
        let see = me || self.sees(p, v.at);
        if s == 0 && u.has(MAD) && u.man && !me {
            let n = (0..self.f.len()).filter(|&o| o != i && self.f[o].up).map(|o| dist(self.f[o].at, p)).min().unwrap_or(9);
            if d > n {
                return false;
            }
        }
        if !u.man || u.k > 3 {
            return foe
                && see
                && (if s == 1 {
                    match u.k {
                        0 => d <= u.steps + 1,
                        1 | 6 => d == 1,
                        2 => d <= 3,
                        3 => d <= 3 && ray(p, v.at).is_some(),
                        4 => (2..=4).contains(&d),
                        _ => d == 1,
                    }
                } else {
                    d <= u.reach
                });
        }
        match (u.k, s) {
            (0, 0) => foe && see && d > 1 && d <= u.reach,
            (0, 1) => foe && see && d <= u.reach,
            (0, 2) => foe && d == 1 && self.free(step(v.at, toward(p, v.at))),
            (0, 3) => me,
            (1, 0) => foe && d == 1,
            (1, 1) => me,
            (1, 2) => d == 1 && !v.firm(),
            (1, 3) => me,
            (2, 0) => foe && see && d <= u.reach,
            (2, 3) => !me && see && d <= 4 && !v.firm() && self.stands(v.at),
            (2, 2) => foe && see && d <= 3 && !v.firm(),
            (3, 0) => foe && see && d <= u.reach,
            (3, 1) => !foe && see && d <= 3,
            (3, 2) => me,
            (3, 3) => !foe && d <= 4,
            _ => false,
        }
    }
    fn over_shoulder(&self, p: usize, q: usize) -> Option<usize> {
        let d = toward(q, p);
        let a = step(p, d);
        let b = step(a, d);
        [b, a].into_iter().find(|&x| x != NO && self.b.t[x] != T::Rock && self.who(x) == NO)
    }
    pub fn skill(&mut self, i: usize, s: usize, t: usize) {
        let u = self.f[i];
        let p = u.at;
        if u.man && u.k < 4 {
            self.f[i].rest[s] = if REST[u.k][s] > 0 { REST[u.k][s] + 1 } else { 0 }
        }
        if t >= 100 {
            let d = toward(p, t - 100);
            let mut x = p;
            for _ in 0..3 {
                x = step(x, d);
                if x == NO || self.b.t[x] == T::Rock {
                    break;
                }
                self.fire[x] = 3;
                let o = self.who(x);
                if o != NO {
                    self.hurt_by_fire(o, i)
                }
            }
            return;
        }
        let q = self.f[t].at;
        if !u.man || u.k > 3 {
            return self.bite(i, s, t);
        }
        match (u.k, s) {
            (0, 0) => self.twice(i, t, Way::Arrow),
            (0, 1) => {
                if self.hit(i, t, u.lo, u.hi - 1, Way::Arrow) && self.f[t].up {
                    self.f[t].pin = true
                }
            }
            (0, 2) => {
                let to = step(q, toward(p, q));
                self.f[i].at = to;
                self.hit(i, t, u.lo + 2, u.hi + 2, Way::Blow);
            }
            (0, 3) => self.f[i].watch = true,
            (1, 0) => {
                self.twice(i, t, Way::Blow);
            }
            (1, 1) => {
                for m in self.side(true) {
                    self.f[m].guard = i
                }
            }
            (1, 2) => {
                if let Some(x) = self.over_shoulder(p, q) {
                    let foe = !self.f[t].man;
                    self.f[t].at = x;
                    let h = self.sore(t, x) + if foe { 5 + u.lo - 3 } else { 0 };
                    match self.b.t[x] {
                        T::Water => {
                            self.f[t].skip = true;
                            self.log.sunk += 1;
                            self.hurt(t, h, Way::Push, i)
                        }
                        T::Pit if foe => {
                            self.ways[2] += self.f[t].hp;
                            self.log.sunk += 1;
                            self.fall(t)
                        }
                        _ => self.hurt(t, h, Way::Push, i),
                    }
                }
            }
            (1, 3) => {
                for e in self.side(false) {
                    if dist(self.f[e].at, p) <= 3 {
                        self.f[e].roar = i
                    }
                }
            }
            (2, 0) => {
                self.twice(i, t, Way::Fire);
                for o in 0..self.f.len() {
                    if o != t && o != i && self.f[o].up && dist(self.f[o].at, q) == 1 {
                        let n = if self.cut(o, Way::Fire) { 1 } else { 2 };
                        self.hurt(o, n, Way::Fire, i)
                    }
                }
            }
            (2, 3) => {
                self.f[i].at = q;
                self.f[t].at = p;
                let (a, b) = (self.sore(t, p), self.sore(i, q));
                if !self.f[t].man {
                    self.f[t].wound = if a > 0 { Way::Push } else { self.f[t].wound }
                }
                self.hurt(t, a, Way::Push, i);
                self.hurt(i, b, Way::Push, NO)
            }
            (2, 2) => self.f[t].skip = true,
            (3, 0) => self.twice(i, t, Way::Blow),
            (3, 1) => {
                let n = 8 + self.r.n(4);
                self.f[t].hp = (self.f[t].hp + n).min(self.f[t].max);
                self.f[t].poison = 0;
                self.calm(t, 2)
            }
            (3, 2) => {
                for m in self.side(true) {
                    if dist(self.f[m].at, p) <= 2 {
                        self.calm(m, 3)
                    }
                }
            }
            (3, 3) => self.f[t].safe = i,
            _ => {}
        }
    }
    fn hurt_by_fire(&mut self, o: usize, by: usize) {
        let n = if self.f[o].has(EMBER) {
            0
        } else if self.f[by].man && self.f[by].k < 4 {
            5
        } else {
            3
        };
        self.hurt(o, n, Way::Fire, by)
    }
    /// The attack, and with two heads a second strike. Then comes the push, once.
    fn twice(&mut self, i: usize, t: usize, way: Way) {
        let u = self.f[i];
        self.hold = true;
        let mut struck = vec![];
        if self.hit(i, t, u.lo, u.hi, way) {
            struck.push(t)
        }
        if u.has(HEADS) && self.f[i].up {
            let p = self.f[i].at;
            // A beast's second head takes somebody else if it can. A person's strikes the same one, for half.
            let next = (0..self.f.len()).filter(|&o| self.f[o].up && self.can(i, 0, p, o)).max_by_key(|&o| ((o != t) != u.man, -self.f[o].hp));
            if let Some(o) = next {
                let (l, h) = if u.man { ((u.lo + 1) / 2, (u.hi + 1) / 2) } else { (u.lo, u.hi) };
                if self.hit(i, o, l, h, way) && !struck.contains(&o) {
                    struck.push(o)
                }
            }
        }
        self.hold = false;
        let n = (u.man && u.k == 1) as i32 + (u.has(TUSKS) && !(u.k == 6 && self.round % 2 == 0)) as i32;
        for o in struck {
            if n > 0 && self.f[i].up && self.f[o].up {
                let d = toward(self.f[i].at, self.f[o].at);
                self.push(o, d, n, i)
            }
        }
    }
    fn bite(&mut self, i: usize, s: usize, t: usize) {
        let u = self.f[i];
        let q = self.f[t].at;
        let way = if s == 1 { Way::Blow } else { u.way };
        if s == 1 {
            self.f[i].rest[1] = 3;
            match u.k {
                1 => {
                    for o in 0..self.f.len() {
                        if self.f[o].up && self.f[o].man != u.man && dist(self.f[o].at, u.at) == 1 {
                            self.hit(i, o, u.lo - 1, u.hi - 1, way);
                            let d = toward(u.at, self.f[o].at);
                            self.push(o, d, 1, i)
                        }
                    }
                    return;
                }
                2 => {
                    self.f[t].skip = true;
                    self.dread(t, 1);
                    return;
                }
                3 => {
                    let d = ray(u.at, q).unwrap();
                    let mut x = u.at;
                    for _ in 0..3 {
                        x = step(x, d);
                        if x == NO || self.b.t[x] == T::Rock {
                            break;
                        }
                        self.fire[x] = 3;
                        let o = self.who(x);
                        if o != NO && self.f[o].man != u.man {
                            self.hurt_by_fire(o, i)
                        }
                    }
                    return;
                }
                4 => {
                    if let Some(x) = near(u.at).filter(|&x| self.free(x)).min_by_key(|&x| dist(x, q)) {
                        if !self.f[t].has(WINGS) && self.f[t].guard == NO {
                            self.f[t].at = x;
                            let h = self.sore(t, x);
                            self.hurt(t, h, Way::Push, i)
                        }
                    }
                    if self.f[t].up {
                        self.hit(i, t, u.lo, u.hi, way);
                    }
                    return;
                }
                _ => {}
            }
        }
        if s == 2 {
            self.hit(i, t, u.lo + 2, u.hi + 2, way);
            if self.f[t].up {
                self.push(t, toward(u.at, q), 1, i)
            }
        } else {
            self.twice(i, t, way)
        }
    }
    /// The pack's head.
    fn brain(&mut self, i: usize) -> Plan {
        let u = self.f[i];
        let m = self.reach(i);
        let spots: Vec<usize> = (0..40).filter(|&h| m[h].is_some()).collect();
        if u.runs && !u.leaves {
            let to = spots.iter().copied().max_by_key(|&h| ((h % 8) as i32 * 10 - m[h].unwrap().0, h)).unwrap();
            return Plan { to, s: 4, t: NO, v: 0. };
        }
        let mad = u.has(MAD);
        let foes: Vec<usize> = if mad {
            let n = (0..self.f.len()).filter(|&o| o != i && self.f[o].up).min_by_key(|&o| (dist(self.f[o].at, u.at), o));
            n.into_iter().collect()
        } else {
            self.side(!u.man)
        };
        if mad
            && let Some(&o) = foes.first()
            && self.f[o].man == u.man
        {
            let q = self.f[o].at;
            let to = spots.iter().copied().min_by_key(|&p| ((dist(p, q) - u.reach).max(0), m[p].unwrap().0, m[p].unwrap().1)).unwrap();
            self.go(i, to);
            if self.f[i].up && dist(self.f[i].at, q) <= u.reach {
                self.hit(i, o, u.lo, u.hi, u.way);
            }
            return Plan { to: self.f[i].at, s: 4, t: NO, v: 0. };
        }
        let mut out: Vec<Plan> = vec![];
        for &t in &foes {
            let v = self.f[t];
            let mut base = if u.roar != NO && self.f[u.roar].up {
                if t == u.roar { 50. } else { 0. }
            } else if self.sure == i {
                // Marrow, the first time it comes back: at whoever is most afraid.
                if foes.iter().all(|&o| (self.f[o].fear, o) <= (v.fear, t)) { 50. } else { 0. }
            } else if u.want == t {
                4.
            } else {
                0.
            };
            if v.edge() {
                base += if u.k == 0 { 3. } else { -2. }
            } else if v.hp as f32 <= u.avg() {
                base += 2.
            }
            for &p in &spots {
                let x = m[p].unwrap();
                let mut c = base - x.0 as f32 * 0.8 - 0.05 * x.1 as f32;
                if u.reach > 1 {
                    c += 0.35 * dist(p, v.at) as f32
                }
                if self.can(i, 0, p, t) {
                    let run = u.k == 5 && u.grown() && x.1 >= 2 && ray(u.at, v.at).is_some() && ray(u.at, v.at) == ray(p, v.at) && dist(u.at, p) == x.1;
                    let pals = self.odds(i, t) as f32 / 100.;
                    out.push(Plan { to: p, s: if run { 2 } else { 0 }, t, v: u.avg() * (1. + pals) + c + if run { 3. } else { 0. } })
                }
                if u.grown() && u.k < 5 && u.k > 0 && u.rest[1] == 0 && self.can(i, 1, p, t) {
                    let k = match u.k {
                        1 => {
                            if foes.iter().filter(|&&o| dist(self.f[o].at, p) == 1).count() > 1 {
                                5.
                            } else {
                                -1.
                            }
                        }
                        2 => 1.5,
                        3 => 1.5,
                        _ => 2.5,
                    };
                    out.push(Plan { to: p, s: 1, t, v: u.avg() + c + k })
                }
            }
            if u.k == 0 && u.grown() && u.rest[1] == 0 && !u.pin {
                if let Some(p) = near(v.at).filter(|&p| self.free(p) && dist(p, u.at) <= u.steps + 1).min_by_key(|&p| (self.sore(i, p), p % 8)) {
                    out.push(Plan { to: p, s: 3, t, v: u.avg() + base + 1.2 - self.sore(i, p) as f32 })
                }
            }
        }
        out.sort_by(|a, b| b.v.total_cmp(&a.v));
        if out.is_empty() {
            let men = self.side(!u.man);
            let aim = if u.want != NO && self.f[u.want].up {
                u.want
            } else if let Some(&m) = men.first() {
                m
            } else {
                return Plan { to: u.at, s: 4, t: NO, v: 0. };
            };
            let q = self.f[aim].at;
            let mut d = [99; 40];
            d[q] = 0;
            let mut go = std::collections::VecDeque::from([q]);
            while let Some(p) = go.pop_front() {
                for n in near(p) {
                    if d[n] == 99 && (self.stands(n) || u.has(WINGS) && self.b.t[n] != T::Rock) {
                        d[n] = d[p] + 1;
                        go.push_back(n)
                    }
                }
            }
            let to = spots.iter().copied().min_by_key(|&p| (d[p] * 10 + m[p].unwrap().0 * 5, p)).unwrap();
            return Plan { to, s: 4, t: NO, v: 0. };
        }
        let k = if self.r.pct(15) { self.r.n(out.len().min(4) as i32) as usize } else { 0 };
        let p = out[k];
        if p.s == 3 {
            self.f[i].rest[1] = 3;
            self.log.skills[1] += 1;
            self.f[i].at = p.to;
            self.hit(i, p.t, u.lo + 1, u.hi + 1, Way::Blow);
            return Plan { to: p.to, s: 4, t: NO, v: 0. };
        }
        if p.s == 2 {
            self.go(i, p.to);
            if self.f[i].up && self.f[i].at == p.to {
                self.bite(i, 2, p.t)
            }
            return Plan { to: self.f[i].at, s: 4, t: NO, v: 0. };
        }
        p
    }
    // ---- a careful hand
    fn threat(&self, e: usize) -> f32 {
        let v = &self.f[e];
        if v.runs {
            return 1.5;
        }
        let mut t = v.avg() + [0.5, 1., 1.5, 1., 1., 1., 4.][v.k.min(6)];
        if v.has(HEADS) {
            t *= 1.8
        }
        if v.has(GLASS) {
            t *= 1.9
        }
        if v.great {
            t *= 1.7
        }
        if v.has(MAD) {
            t *= 0.6
        }
        t
    }
    fn danger(&self, i: usize, x: usize, dead: usize) -> f32 {
        let u = &self.f[i];
        let mut s = if self.crown[x] { 5. } else { 0. };
        for e in self.side(false) {
            let v = &self.f[e];
            if e == dead || v.runs || v.skip {
                continue;
            }
            let mv = if v.pin { 0 } else { v.steps };
            if dist(v.at, x) <= mv + v.reach {
                s += v.avg()
                    * if v.roar == i {
                        1.
                    } else if v.want == i {
                        0.8
                    } else {
                        0.25
                    }
            }
        }
        if u.edge() { s * 3. } else { s * (0.7 + 0.9 * (u.max - u.hp) as f32 / u.max as f32) * (20. / u.max as f32).sqrt() }
    }
    pub fn plans(&self, i: usize, careful: f32, chase: f32) -> Vec<Plan> {
        let u = self.f[i];
        let m = self.reach(i);
        let spots: Vec<usize> = (0..40).filter(|&h| m[h].is_some()).collect();
        let foes = self.side(false);
        let men = self.side(true);
        let mut out: Vec<Plan> = vec![];
        let base: Vec<f32> = spots
            .iter()
            .map(|&p| {
                let n = foes.iter().map(|&e| dist(self.f[e].at, p)).min().unwrap_or(0);
                -(m[p].unwrap().0 as f32) * if u.edge() { 7. } else { 1. }
                    - careful * self.danger(i, p, NO)
                    - 0.5 * self.sore(i, p) as f32
                    - 0.02 * m[p].unwrap().1 as f32
                    - 0.12 * (n - if u.k == 1 || u.k == 3 { 1 } else { 3 }).max(0) as f32
            })
            .collect();
        let mut add = |s: usize, t: usize, v: &dyn Fn(usize) -> f32| {
            let mut b: Option<Plan> = None;
            for (k, &p) in spots.iter().enumerate() {
                if s < 4 && !self.can(i, s, p, t) {
                    continue;
                }
                let w = base[k] + v(p);
                if b.is_none_or(|b| w > b.v) {
                    b = Some(Plan { to: p, s, t, v: w })
                }
            }
            if let Some(b) = b {
                out.push(b)
            }
        };
        let hit = |e: usize, lo: i32, hi: i32, way: Way| -> (f32, f32) {
            let v = &self.f[e];
            if v.has(SMOKE) && !v.blown {
                return (1., 0.);
            }
            let c = self.odds(i, e) as f32 / 100.;
            let g = if u.has(GLASS) { 2 } else { 1 } * if v.has(GLASS) { 2 } else { 1 };
            let x = |n: i32| if self.cut(e, way) { (n * g + 1) / 2 } else { n * g };
            let mut kill = 0.;
            let mut avg = 0.;
            for n in lo..=hi {
                let k = 1. / (hi - lo + 1) as f32;
                avg += k * (x(n) as f32 * (1. - c) + 2. * (n * g) as f32 * c);
                kill += k * ((x(n) >= v.hp) as i32 as f32 * (1. - c) + (2 * n * g >= v.hp) as i32 as f32 * c)
            }
            let two = if u.has(HEADS) { 1.45 } else { 1. };
            (avg.min(v.hp as f32) * two, kill)
        };
        let worth = |e: usize, (a, k): (f32, f32)| a * self.threat(e) / 5. + k * (self.threat(e) * 1.3 + 1. + if self.f[e].runs { chase } else { 0. });
        let lose = |e: usize| self.threat(e) * 0.8;
        let shoved = |e: usize, d: usize, n: i32| {
            let (_, h, x, o) = self.shove(e, d, n);
            worth(e, (h.min(self.f[e].hp) as f32, (h >= self.f[e].hp) as i32 as f32))
                + match x {
                    1 => lose(e),
                    2 => worth(e, (self.f[e].hp as f32, 1.)),
                    _ => 0.,
                }
                + if o == NO {
                    0.
                } else if self.f[o].man {
                    -4.
                } else {
                    worth(o, (3., (self.f[o].hp <= 3) as i32 as f32))
                }
        };
        let wanted = |m: usize| foes.iter().filter(|&&e| !self.f[e].runs && self.f[e].want == m && self.f[e].way == Way::Blow).map(|&e| self.f[e].avg()).sum::<f32>();
        add(4, NO, &|_| 0.);
        for &t in &foes {
            let v = self.f[t];
            match u.k {
                0 => {
                    let h = hit(t, u.lo, u.hi, Way::Arrow);
                    add(0, t, &|_| worth(t, h));
                    let h = hit(t, u.lo, u.hi - 1, Way::Arrow);
                    add(1, t, &|p| {
                        worth(t, h)
                            + if v.runs {
                                if v.at % 8 == 7 { 0. } else { 1. + chase }
                            } else if dist(p, v.at) > v.reach {
                                lose(t) * 0.7
                            } else {
                                0.
                            }
                    });
                    let h = hit(t, u.lo + 2, u.hi + 2, Way::Blow);
                    add(2, t, &|p| {
                        let to = step(v.at, toward(p, v.at));
                        worth(t, h) - careful * (self.danger(i, to, t) - self.danger(i, p, NO))
                    })
                }
                1 => {
                    let h = hit(t, u.lo, u.hi, Way::Blow);
                    add(0, t, &|p| worth(t, h) + (1. - h.1) * shoved(t, toward(p, v.at), 1));
                    add(2, t, &|p| {
                        self.over_shoulder(p, v.at).map_or(-9., |x| match self.b.t[x] {
                            T::Water => lose(t) + worth(t, (3., 0.)),
                            T::Pit => worth(t, (v.hp as f32, 1.)),
                            _ => {
                                let n = u.lo + 2 + self.sore(t, x);
                                worth(t, (n.min(v.hp) as f32, (n >= v.hp) as i32 as f32)) + 0.3
                            }
                        })
                    })
                }
                2 => {
                    let side: f32 = (0..self.f.len())
                        .filter(|&o| o != t && o != i && self.f[o].up && dist(self.f[o].at, v.at) == 1)
                        .map(|o| {
                            if self.f[o].man {
                                -4.
                            } else {
                                let n = if self.cut(o, Way::Fire) { 1 } else { 2 };
                                worth(o, (n.min(self.f[o].hp) as f32, (self.f[o].hp <= n) as i32 as f32))
                            }
                        })
                        .sum();
                    let h = hit(t, u.lo, u.hi, Way::Fire);
                    add(0, t, &|_| worth(t, h) + side);
                    add(3, t, &|p| worth(t, (self.sore(t, p).min(v.hp) as f32, 0.)) - 0.5);
                    add(2, t, &|_| {
                        if v.skip || v.runs && v.at % 8 < 7 {
                            -3.
                        } else if v.runs {
                            chase + 1.
                        } else {
                            lose(t) * 1.1
                        }
                    })
                }
                _ => {
                    let h = hit(t, u.lo, u.hi, Way::Blow);
                    add(0, t, &|_| worth(t, h))
                }
            }
        }
        for &t in &men {
            let v = self.f[t];
            match u.k {
                0 => {
                    if t == i {
                        add(3, t, &|p| {
                            foes.iter()
                                .filter(|&&e| {
                                    let v = &self.f[e];
                                    !v.skip && !v.pin && dist(v.at, p) > 1 && dist(v.at, p) <= u.reach + v.steps
                                })
                                .map(|&e| worth(e, hit(e, u.lo + 2, u.hi + 2, Way::Arrow)) * 0.75)
                                .fold(0., f32::max)
                        })
                    }
                }
                1 => {
                    if t == i {
                        add(1, t, &|p| {
                            men.iter().filter(|&&o| o != i && dist(self.f[o].at, p) == 1).map(|&o| wanted(o) * 0.6 * if self.f[o].edge() { 2.5 } else { 1. }).sum::<f32>()
                                + wanted(i) * 0.5
                                - 0.5
                        });
                        add(3, t, &|p| {
                            foes.iter().filter(|&&e| dist(self.f[e].at, p) <= 3 && self.f[e].want != i && !self.f[e].runs).map(|&e| self.f[e].avg() * 0.4).sum::<f32>()
                                - 0.5
                        })
                    }
                }
                2 => {
                    if t != i {
                        add(3, t, &|p| (self.danger(t, v.at, NO) - self.danger(t, p, NO)) * 0.9 - 0.3)
                    }
                }
                _ => {
                    let miss = (v.max - v.hp) as f32;
                    add(1, t, &|_| 9.5f32.min(miss) * (0.4 + 0.6 * miss / v.max as f32) + if v.edge() { 7. } else { -0.5 });
                    add(3, t, &|_| {
                        if v.edge() {
                            3. + wanted(t) * 0.7
                        } else if v.hp < 8 {
                            wanted(t) * 0.6
                        } else {
                            -3.
                        }
                    });
                    if t == i {
                        add(2, t, &|p| {
                            men.iter()
                                .filter(|&&o| dist(if o == i { p } else { self.f[o].at }, p) <= 2)
                                .map(|&o| self.f[o].fear.min(2) as f32 * if self.f[o].fear > 5 { 1.3 } else { 0.35 })
                                .sum::<f32>()
                                - 0.5
                        })
                    }
                }
            }
        }
        if u.k == 2 && self.can(i, 1, u.at, 100 + near(u.at).next().unwrap()) {
            for (k, &p) in spots.iter().enumerate() {
                for d in 0..6 {
                    let h = step(p, d);
                    if h == NO {
                        continue;
                    }
                    let (mut s, mut n, mut x) = (-1.5, 0, p);
                    for _ in 0..3 {
                        x = step(x, d);
                        if x == NO || self.b.t[x] == T::Rock {
                            break;
                        }
                        let o = self.who(x);
                        if o != NO && o != i {
                            if self.f[o].man {
                                s -= 7.
                            } else if !self.f[o].has(EMBER) {
                                n += 1;
                                s += worth(o, (5f32.min(self.f[o].hp as f32), (self.f[o].hp <= 5) as i32 as f32)) + 1.5
                            }
                        }
                    }
                    if n > 0 {
                        out.push(Plan { to: p, s: 1, t: 100 + h, v: base[k] + s })
                    }
                }
            }
        }
        out.sort_by(|a, b| b.v.total_cmp(&a.v));
        out
    }
}
