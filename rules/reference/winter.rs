// The wood, the night and whole winters of SPEC.md.
use crate::fight::*;
pub static OLD: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(3);
#[derive(Clone, Copy, Debug)]
pub struct Beast {
    pub id: usize,
    pub k: usize,
    pub ans: u32,
    pub wild: u32,
    pub nights: i32,
    pub named: bool,
    pub times: i32,
    pub wound: Option<Way>,
    pub away: bool,
    pub passed: bool,
    pub mother: usize,
    pub kids: i32,
    pub born: i32,
}
impl Beast {
    pub fn stage(&self) -> i32 {
        (self.nights >= 1) as i32 + (self.nights >= OLD.load(std::sync::atomic::Ordering::Relaxed)) as i32
    }
    pub fn words(&self) -> u32 {
        self.ans | self.wild
    }
    pub fn all(&self) -> u32 {
        self.words() | 1 << self.k
    }
    pub fn fast(&self) -> bool {
        self.all() & SWIFT > 0
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Style {
    Mixed,
    Archers,
    Hammers,
    Fire,
    Shun,
    Spare,
}
pub struct Wood {
    pub b: Vec<Beast>,
    pub next: usize,
    pub trip: usize,
    pub last_new: Vec<u32>,
}
fn pool(trip: usize) -> &'static [u32] {
    if trip < 3 {
        &[HEADS, GIANT, GOLD, SWOLLEN, HEARTS, HOWL]
    } else if trip < 5 {
        &[HEADS, GIANT, GOLD, SWOLLEN, HEARTS, HOWL, LEECH, SMOKE, SPLIT]
    } else {
        &[HEADS, GIANT, GOLD, SWOLLEN, HEARTS, HOWL, LEECH, SMOKE, SPLIT, GLASS, MAD, EATER]
    }
}
fn wild(r: &mut Rng, trip: usize) -> u32 {
    let p = pool(trip);
    p[r.n(p.len() as i32) as usize]
}
impl Wood {
    pub fn new(t: &Tune, r: &mut Rng) -> Self {
        let mut w = Wood { b: vec![], next: 1, trip: 1, last_new: vec![] };
        let mut ks: Vec<usize> = (0..t.size[1]).map(|i| i % 6).collect();
        for i in (1..ks.len()).rev() {
            ks.swap(i, r.n(i as i32 + 1) as usize)
        }
        let mut one = [false; 6];
        for k in ks {
            let x = if r.pct(t.wild) { wild(r, 1) } else { 0 };
            w.add(k, 0, x);
            // Of each body one is a night old, so that the first camp has a mother.
            w.b.last_mut().unwrap().nights = !one[k] as i32;
            one[k] = true
        }
        w
    }
    fn add(&mut self, k: usize, ans: u32, wild: u32) {
        self.b.push(Beast {
            id: self.next,
            k,
            ans: if ans == 1 << k { 0 } else { ans },
            wild,
            nights: 0,
            named: false,
            times: 0,
            wound: None,
            away: false,
            passed: false,
            mother: 0,
            kids: 0,
            born: self.trip as i32,
        });
        self.next += 1
    }
    fn many(&self, k: usize) -> usize {
        self.b.iter().filter(|b| b.k == k).count()
    }
    fn body(&self, r: &mut Rng, cap: &dyn Fn(usize) -> usize) -> usize {
        let v: Vec<usize> = (0..6).filter(|&k| self.many(k) < cap(k)).collect();
        let low = v.iter().map(|&k| self.many(k)).min().unwrap();
        let v: Vec<usize> = v.into_iter().filter(|&k| self.many(k) <= low + 1).collect();
        v[r.n(v.len() as i32) as usize]
    }
    /// One night. `ways` is the harm done since the last one: arrow, blow, push, fire, poison. The dead are already gone.
    pub fn night(&mut self, home: bool, ways: [i32; 5], t: &Tune, r: &mut Rng) {
        let room = t.size[(self.trip + home as usize).min(8)];
        for b in &mut self.b {
            b.kids = 0;
            b.nights += home as i32;
            if b.away || b.passed {
                b.nights += 1;
                let a = if t.noanswer {
                    0
                } else if b.away {
                    b.wound.map_or(0, |w| if w == Way::None { 0 } else { 1 << w as u32 })
                } else {
                    TUSKS
                };
                if a > 0 && a != 1 << b.k {
                    b.ans = a
                }
                if b.away {
                    b.named = true;
                    b.times += 1
                }
            }
        }
        // The body you walked round most: the young look for its word, and it may be half of the wood.
        let n = |k: usize| self.b.iter().filter(|b| b.passed && b.k == k).count();
        let shy = (0..6).max_by_key(|&k| n(k)).filter(|&k| n(k) > 0 && !t.noanswer);
        let cap = move |k: usize| if shy == Some(k) { room.div_ceil(2) } else { room.div_ceil(3) };
        let space = if shy.is_some() { 4 } else { 2 };
        // Two places at least are free for the young, four after a walk round.
        while self.b.len() + space > room {
            let i = (0..self.b.len())
                .filter(|&i| !self.b[i].named && !self.b[i].passed && !self.b[i].away)
                .min_by_key(|&i| (shy == Some(self.b[i].k), self.b[i].words().count_ones(), self.b[i].nights, self.b[i].id))
                .or_else(|| (0..self.b.len()).min_by_key(|&i| self.b[i].times))
                .unwrap();
            self.b.remove(i);
        }
        let top = (0..5).max_by_key(|&i| ways[i]).filter(|&i| ways[i] > 0);
        let mut stranger = false;
        let keep = home as usize;
        while self.b.len() + keep < room {
            let most = |s: &Self, k: usize| s.many(k) >= cap(k);
            let Some(m) = (0..self.b.len()).filter(|&i| self.b[i].kids < 2 && self.b[i].nights > 0).min_by_key(|&i| {
                let b = &self.b[i];
                (b.kids, !b.away, !b.passed, !b.named, -b.nights, b.id)
            }) else {
                break;
            };
            let her = self.b[m];
            // Her own wound, else the body you walk round, else the way that did the most harm.
            let want = if t.noanswer {
                0
            } else if her.away && her.wound.is_some_and(|w| w != Way::None) {
                1 << her.wound.unwrap() as u32
            } else if let Some(k) = shy {
                1 << k
            } else {
                top.map_or(0, |w| 1u32 << w)
            };
            self.b[m].kids += 1;
            let mut dad = (0..self.b.len())
                .filter(|&i| i != m && (want == 0 || self.b[i].all() & want > 0))
                .min_by_key(|&i| (self.b[i].k == her.k, -self.b[i].nights, self.b[i].id));
            if dad.is_none() && want > 0 && her.all() & want == 0 && !stranger {
                stranger = true;
                let mut k = self.body(r, &cap);
                if 1u32 << k == want {
                    k = (k + 1) % 6
                }
                self.add(k, want, 0);
                dad = Some(self.b.len() - 1)
            }
            let him = dad.map(|d| self.b[d]).unwrap_or(her);
            let k = if !most(self, her.k) {
                her.k
            } else if !most(self, him.k) {
                him.k
            } else {
                self.body(r, &cap)
            };
            let own = 1u32 << k;
            let has = |b: &Beast| b.all() & want > 0;
            let ans = if want > 0 && want != own && (has(&her) || has(&him)) { want } else { 0 };
            let mut w = 0;
            let bits = |x: u32| (0..18).map(|i| 1u32 << i).filter(move |b| x & b > 0);
            let pa: Vec<u32> = bits((her.wild | him.wild) & !GOLD).collect();
            if !pa.is_empty() && r.pct(t.inherit) {
                w |= pa[r.n(pa.len() as i32) as usize]
            }
            if w == 0 && r.pct(t.wild) {
                w |= wild(r, self.trip)
            }
            if self.b.len() < room {
                let (n, st) = (self.trip as i32, 0);
                self.b.push(Beast {
                    id: self.next,
                    k,
                    ans: if ans == own { 0 } else { ans },
                    wild: w,
                    nights: st,
                    named: false,
                    times: 0,
                    wound: None,
                    away: false,
                    passed: false,
                    mother: her.id,
                    kids: 0,
                    born: n,
                });
                self.next += 1
            }
        }
        while self.b.len() < room {
            let k = self.body(r, &cap);
            let x = if r.pct(50) { wild(r, self.trip) } else { 0 };
            let a = if self.trip >= 5 && r.pct(33) { 1u32 << r.n(6) } else { 0 };
            self.add(k, a, x)
        }
        for b in &mut self.b {
            b.away = false;
            b.passed = false;
            b.wound = None
        }
    }
    /// Families: a leader, its young, whoever shares a word with it, then anybody.
    pub fn packs(&self, rooms: usize, n: usize, first: &[usize], r: &mut Rng, skip: &[usize]) -> Vec<Vec<usize>> {
        let mut free: Vec<usize> = (0..self.b.len()).filter(|&i| !skip.contains(&self.b[i].id)).collect();
        let mut out = vec![];
        for q in 0..rooms {
            let lead = free.iter().copied().max_by_key(|&i| {
                let b = &self.b[i];
                (first.contains(&b.id), if q == 0 { b.times } else { 0 }, r.n(100))
            });
            let Some(l) = lead else {
                out.push(vec![]);
                continue;
            };
            free.retain(|&i| i != l);
            let mut p = vec![l];
            let b = self.b[l];
            while p.len() < n && !free.is_empty() {
                let old = p.iter().any(|&i| self.b[i].stage() == 2);
                let i = *free
                    .iter()
                    .filter(|&&i| !(old && self.b[i].stage() == 2))
                    .max_by_key(|&&i| {
                        let x = &self.b[i];
                        (
                            (x.mother == b.id || b.mother == x.id || x.mother == b.mother && b.mother > 0) as i32 * 200
                                + (x.words() & b.words()).count_ones() as i32 * 40
                                + r.n(100),
                            i,
                        )
                    })
                    .unwrap_or(&free[0]);
                free.retain(|&j| j != i);
                p.push(i)
            }
            out.push(p)
        }
        out
    }
    pub fn share(&self, f: impl Fn(&Beast) -> bool) -> f32 {
        self.b.iter().filter(|b| f(b)).count() as f32 / self.b.len() as f32
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Man {
    pub k: usize,
    pub rank: i32,
    /// Won fights since the last rank, 0 to 3.
    pub won: i32,
    pub fear: i32,
    /// HP missing.
    pub miss: i32,
    pub grown: u32,
    pub worn: u32,
    pub nature: u8,
}
#[derive(Clone, Default)]
pub struct Sum {
    pub m: std::collections::BTreeMap<String, (f64, f64)>,
}
impl Sum {
    pub fn add(&mut self, k: impl Into<String>, v: f64) {
        let e = self.m.entry(k.into()).or_default();
        e.0 += v;
        e.1 += 1.
    }
    pub fn join(&mut self, o: Sum) {
        for (k, v) in o.m {
            let e = self.m.entry(k).or_default();
            e.0 += v.0;
            e.1 += v.1
        }
    }
    pub fn mean(&self, k: &str) -> f64 {
        self.m.get(k).map_or(f64::NAN, |v| v.0 / v.1)
    }
    pub fn sum(&self, k: &str) -> f64 {
        self.m.get(k).map_or(0., |v| v.0)
    }
}
#[derive(Clone, Copy)]
pub struct Hand {
    pub careful: f32,
    pub slip: i32,
    pub chase: f32,
    /// Turns back below this share of its HP.
    pub nerve: f32,
}
pub fn choose(f: &Fight, i: usize, h: &Hand, r: &mut Rng, st: Style, s: &mut Sum) -> Plan {
    let mut v = f.plans(i, h.careful, h.chase);
    if st == Style::Archers && f.f[i].k == 0 {
        if let Some(p) = v.iter().find(|p| p.s == 0) {
            return *p;
        }
    }
    let best = v[0].v;
    let near = v.iter().filter(|p| best - p.v <= 3.).count();
    s.add("turns with 2 plans", (near > 1) as i32 as f64);
    s.add("turns with 3 plans", (near > 2) as i32 as f64);
    if r.pct(h.slip) {
        let n = v.len().min(3) as i32;
        v.swap(0, r.n(n) as usize)
    }
    v[0]
}
/// Somebody the wood has taken, waiting to be the next Elder.
#[derive(Clone, Copy, Debug)]
pub struct Taken {
    pub k: usize,
    pub rank: i32,
    pub w: u32,
}
#[derive(Clone, Copy, PartialEq)]
enum Room {
    Beasts(usize),
    Job,
    Strange,
    Chest,
    Nest,
}
/// How good a trophy is on somebody, for the bots.
fn rate(w: u32) -> i32 {
    match w {
        HEADS => 9,
        LEECH => 7,
        HEARTS | SMOKE => 6,
        GIANT => 5,
        SPLIT => 4,
        HOWL => 2,
        MAD => 0,
        _ => 1,
    }
}
fn man(r: &mut Rng, k: usize, rank: i32) -> Man {
    Man { k, rank, won: 0, fear: r.n(2), miss: 0, grown: 0, worn: 0, nature: r.n(6) as u8 }
}
fn figure(m: &Man, i: usize, iron: i32) -> Fig {
    let mut f = person(m.k, m.rank, m.grown | m.worn, iron);
    f.hp = (f.max - m.miss).max(1);
    f.fear = m.fear;
    f.nature = m.nature;
    f.id = 900 + i;
    f.steps += (m.nature == 0) as i32;
    f
}
/// A new word on a living figure of the party.
fn grow(f: &mut Fig, m: &mut Man, x: u32, s: &mut Sum, why: &str) {
    if m.grown.count_ones() >= 2 || f.w & x > 0 || x == 0 {
        return;
    }
    m.grown |= x;
    let miss = f.max - f.hp;
    let keep = *f;
    let iron = f.lo - person(m.k, m.rank, m.grown & !x | m.worn, 0).lo;
    *f = Fig { hp: 0, fear: keep.fear, nature: keep.nature, id: keep.id, broken: keep.broken, ..person(m.k, m.rank, m.grown | m.worn, iron) };
    f.steps += (m.nature == 0) as i32;
    f.hp = (f.max - miss).max(1);
    s.add(why, 1.)
}
pub fn winter(st: Style, h: &Hand, t: &Tune, seed: u64) -> Sum {
    let mut r = Rng::new(seed);
    let mut s = Sum::default();
    let mut wood = Wood::new(t, &mut r);
    let like: [usize; 4] = match st {
        Style::Archers => [0, 0, 2, 3],
        Style::Hammers => [1, 1, 3, 2],
        Style::Fire => [2, 2, 1, 3],
        _ => [0, 1, 2, 3],
    };
    let mut left = [2i32; 4];
    left[like[3]] = 3;
    let mut folk: Vec<Man> = like[..3].iter().map(|&k| man(&mut r, k, 0)).collect();
    let (mut elders, mut won, mut met, mut trophies) = (0, false, 0u32, Vec::<u32>::new());
    let (mut deaths, mut amber, mut irons, mut taken) = (0, 0i32, [0i32; 4], Vec::<Taken>::new());
    let mut waiting: Vec<usize> = vec![];
    let mut topword = 0u32;
    let mut met_taken = false;
    for trip in 1..=8usize {
        wood.trip = trip;
        let tag = |x: &str| format!("{x} {trip}");
        if folk.is_empty() {
            s.add("nobody left", 1.);
            break;
        }
        // ---- the evening
        let fit = |m: &Man| m.miss * 100 / (FOLK[m.k].0 + 3 * m.rank) + 6 * m.fear;
        let hart = trip == 8 || elders >= 3 && (trip >= 7 || folk.iter().filter(|m| fit(m) < 45).count() >= 3);
        let elder = !hart && trip >= 3 && elders < 3;
        if t.same {
            folk.sort_by_key(|m| -m.rank * 100 + m.fear)
        } else {
            folk.sort_by_key(|m| (fit(m) >= 45, fit(m) - 14 * m.rank))
        }
        let mut go: Vec<usize> = vec![];
        if matches!(st, Style::Mixed | Style::Shun | Style::Spare) && !t.same {
            for i in 0..folk.len() {
                if go.len() < 3 && go.iter().all(|&j| folk[j].k != folk[i].k) && fit(&folk[i]) < 60 {
                    go.push(i)
                }
            }
        }
        for i in 0..folk.len() {
            if go.len() < 3 && !go.contains(&i) {
                go.push(i)
            }
        }
        {
            let mut v: Vec<i32> = folk.iter().map(|m| m.rank).collect();
            v.sort();
            let best: i32 = v.iter().rev().take(3).sum();
            s.add("best three went", (go.iter().map(|&i| folk[i].rank).sum::<i32>() == best) as i32 as f64);
        }
        // Edda's bowl, for whoever goes and needs it most.
        for _ in 0..t.bowls {
            let Some(&i) = go.iter().max_by_key(|&&i| fit(&folk[i])) else { break };
            if fit(&folk[i]) >= 25 && amber >= t.bowl {
                amber -= t.bowl;
                folk[i].miss = 0;
                folk[i].fear = (folk[i].fear - 5).max(0);
                s.add("bowls", 1.)
            }
        }
        // The forge, then one more oil.
        loop {
            let Some(k) = (0..4).filter(|&k| irons[k] < 2 && folk.iter().any(|m| m.k == k)).min_by_key(|&k| irons[k]) else { break };
            let price = [t.p1, t.p2][irons[k] as usize];
            if amber < price {
                break;
            }
            amber -= price;
            irons[k] += 1
        }
        let (mut oil, mut cakes, mut salt) = (1, 2, 1);
        if t.price > 0 && amber >= t.price {
            amber -= t.price;
            oil += 1;
            s.add("oils bought", 1.)
        }
        for _ in 0..t.cakes {
            if amber >= t.cake {
                amber -= t.cake;
                cakes += 1;
                s.add("cakes bought", 1.)
            }
        }
        s.add(tag("purse"), amber as f64);
        s.add(tag("iron"), irons.iter().sum::<i32>() as f64);
        // The best trophies for the three who go.
        for m in &mut folk {
            if m.worn > 0 {
                trophies.push(m.worn);
                m.worn = 0
            }
        }
        trophies.sort_by_key(|&w| rate(w));
        for &i in &go {
            if let Some(p) = trophies.iter().rposition(|&w| folk[i].grown & w == 0 && rate(w) > 1) {
                folk[i].worn = trophies.remove(p)
            }
        }
        while trophies.len() > 3 {
            amber += t.sell;
            trophies.remove(0);
        }
        let mut team: Vec<Fig> = go.iter().map(|&i| figure(&folk[i], i, irons[folk[i].k])).collect();
        // Who the Elder is stands on the card.
        let person_elder = if elder && !taken.is_empty() { Some(taken[0]) } else { None };
        let mut chief = NO;
        if elder && person_elder.is_none() {
            let b = wood.b.iter_mut().filter(|b| b.wild & SPLIT == 0).max_by_key(|b| (b.times, b.nights, b.id)).unwrap();
            chief = b.id;
            s.add("elder known", (b.times > 0) as i32 as f64);
        }
        if elder {
            s.add("elder a person", person_elder.is_some() as i32 as f64)
        }
        let mut chief_answer = 0u32;
        let crown = {
            let count = |w: usize| wood.b.iter().filter(|b| b.all() >> w & 1 > 0).count();
            let mut a: Vec<usize> = (0..6).collect();
            a.sort_by_key(|&w| std::cmp::Reverse(count(w)));
            let mut b: Vec<usize> = (6..18).filter(|w| ![8, 14, 16].contains(w)).collect();
            b.sort_by_key(|&w| std::cmp::Reverse(count(w)));
            1u32 << a[0] | 1 << a[1] | 1 << b[0] | 1 << b[1]
        };
        s.add(tag("fast"), wood.share(|b| b.fast()) as f64);
        for (i, w) in WORD.iter().enumerate() {
            s.add(tag(w), wood.share(|b| b.all() >> i & 1 > 0) as f64)
        }
        s.add(tag("wild"), wood.share(|b| b.wild > 0) as f64);
        s.add(tag("old"), wood.share(|b| b.stage() == 2) as f64);
        s.add(tag("grown"), wood.share(|b| b.stage() >= 1) as f64);
        if topword > 0 {
            let c = |x: u32| wood.share(|b| b.all() & x > 0) as f64;
            let other = (0..5).filter(|&i| 1u32 << i != topword).map(|i| c(1 << i)).fold(0., f64::max);
            s.add(tag("top"), c(topword));
            s.add(tag("leads"), (c(topword) > other + 0.1) as i32 as f64)
        }
        // ---- the expedition
        let mut light = t.light - team.iter().filter(|f| f.has(EATER)).count() as i32;
        let (mut ok, mut home, mut fights, mut again) = (true, false, 0, false);
        let (mut ways, mut allways) = ([0i32; 5], [0i32; 5]);
        let (mut got, mut passed): (Vec<usize>, Vec<usize>) = (vec![], vec![]);
        let mut first: Vec<usize> = waiting.drain(..).collect();
        let mut comes: Vec<usize> = vec![];
        let mut purse = 0i32;
        let mut done = vec![];
        let n = t.pack[trip];
        let (mut early, mut extra, mut mother) = (0, 0, false);
        let mut free8 = 8 - oil - cakes - salt;
        'trip: for half in 0..2 {
            // Deal the families: the last room first, then the rooms ahead.
            let kin = |a: &Beast, b: &Beast| {
                (a.mother == b.id || b.mother == a.id || a.mother == b.mother && b.mother > 0) as i32 * 200 + (a.words() & b.words()).count_ones() as i32 * 40
            };
            let mut skip: Vec<usize> = if chief != NO { vec![chief] } else { vec![] };
            let mut around = |wood: &Wood, m: usize, skip: &[usize], r: &mut Rng| -> Vec<usize> {
                let c = wood.b.iter().find(|b| b.id == chief).copied();
                let mut o: Vec<(i32, usize)> =
                    wood.b.iter().filter(|b| !skip.contains(&b.id) && b.stage() < 2).map(|b| (c.map_or(0, |c| kin(b, &c)) + r.n(100), b.id)).collect();
                o.sort();
                o.iter().rev().take(m).map(|x| x.1).collect()
            };
            let mut last: Vec<usize> = vec![];
            if elder {
                last = around(&wood, if half == 1 { 2 + (trip > 5) as usize } else { 2 }, &skip, &mut r)
            } else if hart && half == 1 {
                let mut o = wood.b.clone();
                o.sort_by_key(|b| std::cmp::Reverse((b.nights, b.id)));
                last = o.iter().take(2).map(|b| b.id).collect();
            } else if half == 1 {
                last = wood.packs(1, n, &[], &mut r, &skip)[0].iter().map(|&i| wood.b[i].id).collect()
            }
            skip.extend(&last);
            let ids: Vec<Vec<usize>> = wood.packs(4, n, &first, &mut r, &skip).iter().map(|p| p.iter().map(|&i| wood.b[i].id).collect()).collect();
            // The way: which of two families is a coin, on the second and third layer what lies on it.
            let x = if r.pct(50) { Room::Chest } else { Room::Nest };
            let mut l2 = [Room::Beasts(2), Room::Strange, x];
            for i in (1..3).rev() {
                l2.swap(i, r.n(i as i32 + 1) as usize)
            }
            let i = r.n(2) as usize;
            for layer in 0..3 {
                let up = || team.iter().filter(|f| f.up);
                let health = up().map(|f| f.hp).sum::<i32>() as f32 / up().map(|f| f.max).sum::<i32>().max(1) as f32;
                let mut pick = |a: Room, b: Room| {
                    let like = |a: Room| matches!(a, Room::Beasts(_));
                    let brave = match t.paths {
                        1 => false,
                        2 => true,
                        3 => health > 0.85,
                        _ => r.pct(50),
                    };
                    if like(a) == like(b) {
                        if r.pct(50) { a } else { b }
                    } else if like(a) == brave {
                        a
                    } else {
                        b
                    }
                };
                let q = match (half, layer) {
                    (0, 0) if elder => Room::Job,
                    (_, 0) => pick(Room::Beasts(0), Room::Beasts(1)),
                    (_, 1) => pick(l2[i], l2[i + 1]),
                    (0, _) => pick(Room::Beasts(3), Room::Strange),
                    _ => Room::Job,
                };
                light -= 1;
                if light < 4 && oil > 0 {
                    oil -= 1;
                    light += 3
                }
                let dark = light < 4;
                let twice = 1 + dark as i32;
                if dark {
                    for f in team.iter_mut().filter(|f| f.up && !f.has(EATER | MAD)) {
                        f.fear = (f.fear + t.froom * if f.has(HEADS) { 2 } else { 1 }).min(9)
                    }
                }
                let mut alone = false;
                match q {
                    Room::Chest => {
                        purse += 8 * twice;
                        continue;
                    }
                    Room::Nest => {
                        if free8 >= 2 {
                            free8 -= 2;
                            purse += t.eggp;
                            mother = true
                        }
                        continue;
                    }
                    Room::Strange => {
                        let th = loop {
                            let x = r.n(8);
                            if !done.contains(&x) {
                                break x;
                            }
                        };
                        done.push(th);
                        // Whoever is healthiest touches it. Cowards never do.
                        let Some(i) = (0..team.len()).filter(|&i| team[i].up && team[i].nature != 0).max_by_key(|&i| (team[i].hp, i)) else { continue };
                        let j = team[i].id - 900;
                        let sure = match th {
                            0 | 1 | 5 if salt > 0 && r.pct(50) => {
                                salt -= 1;
                                true
                            }
                            4 | 6 if cakes > 1 => {
                                cakes -= 1;
                                true
                            }
                            _ => false,
                        };
                        let good = sure || r.pct(50);
                        s.add("strange", 1.);
                        match (th, good) {
                            (0, true) => grow(&mut team[i], &mut folk[j], wild(&mut r, trip), &mut s, "grown by things"),
                            (0, _) => team[i].fear = (team[i].fear + 5).min(9),
                            (1 | 6, true) if free8 > 0 => {
                                free8 -= 1;
                                trophies.push(wild(&mut r, trip))
                            }
                            (1, false) => extra += 1,
                            (2, true) => team.iter_mut().for_each(|m| m.fear = (m.fear - 4).max(0)),
                            (2, _) => {
                                extra += 1;
                                early = -1
                            }
                            (3, true) => {
                                if folk[j].rank < 4 {
                                    folk[j].rank += 1;
                                    let miss = team[i].max - team[i].hp;
                                    let keep = team[i];
                                    team[i] = figure(&folk[j], j, irons[folk[j].k]);
                                    team[i].hp = team[i].max - miss;
                                    team[i].fear = keep.fear;
                                    team[i].broken = keep.broken
                                }
                            }
                            (3, _) => team[i].hp = (team[i].hp / 2).max(1),
                            (4, false) => team[i].hp = (team[i].hp - 5).max(1),
                            (5, true) => team[i].hp = team[i].max,
                            (5, _) => {
                                team[i].fear = (team[i].fear + 3).min(9);
                                grow(&mut team[i], &mut folk[j], wild(&mut r, trip), &mut s, "grown by things")
                            }
                            (6, false) => alone = true,
                            _ => {}
                        }
                        if !alone {
                            continue;
                        }
                    }
                    _ => {}
                }
                let hp: i32 = team.iter().filter(|f| f.up).map(|f| f.hp).sum();
                let max: i32 = team.iter().filter(|f| f.up).map(|f| f.max).sum();
                let job = q == Room::Job && half == 1;
                let whole = hp as f64 / max as f64;
                s.add(format!("door {half}{layer}"), whole);
                s.add("dark fights", dark as i32 as f64);
                if job {
                    s.add("dark at the last room", dark as i32 as f64)
                }
                let sick = team.iter().filter(|f| f.up && f.fear > 7).count() as f64;
                if whole - 0.08 * sick - if elder && job { 0.08 } else { 0. } < h.nerve as f64 && (half, layer) != (0, 0) && !(hart && trip == 8) {
                    ok = false;
                    home = true;
                    s.add("turned back", 1.);
                    break 'trip;
                }
                let mut ids: Vec<usize> = match q {
                    Room::Job => last.clone(),
                    Room::Beasts(i) => ids[i].clone(),
                    _ => vec![],
                };
                ids.retain(|&x| wood.b.iter().any(|b| b.id == x));
                let quick = ids.iter().filter(|&&x| wood.b.iter().any(|b| b.id == x && b.fast())).count();
                if st == Style::Shun && quick * 2 >= ids.len() && matches!(q, Room::Beasts(_)) && light > 3 {
                    light -= 1;
                    for x in &ids {
                        wood.b.iter_mut().find(|b| b.id == *x).unwrap().passed = true;
                        passed.push(*x)
                    }
                    s.add("walked round", 1.);
                    continue;
                }
                if !alone {
                    // Whoever got away in the first half and was not met stands in the last room, six at most.
                    if job {
                        for x in comes.drain(..) {
                            if !ids.contains(&x) && x != chief && wood.b.iter().any(|b| b.id == x) && ids.len() < 6 {
                                ids.push(x)
                            }
                        }
                    }
                    let mut more = extra + mother as i32;
                    (extra, mother) = (0, false);
                    while more > 0 && ids.len() < 6 {
                        more -= 1;
                        if let Some(b) = wood.b.iter().filter(|b| !ids.contains(&b.id) && b.id != chief).max_by_key(|b| (b.nights.min(1), b.id)) {
                            ids.push(b.id)
                        }
                    }
                }
                if ids.is_empty() && !alone && !(q == Room::Job) {
                    purse += 8 * twice;
                    continue;
                }
                let mut pack: Vec<Fig> = vec![];
                let early = std::mem::take(&mut early);
                if alone {
                    let mut f = beast(1, 2, 0, t);
                    f.id = 800;
                    pack.push(f)
                }
                let bonus = t.elder + t.each * trip as i32;
                if q == Room::Job && elder {
                    let mut f = if let Some(p) = person_elder {
                        // Without a wild word it gets one, like every Elder.
                        if p.w >> 6 == 0 && job {
                            taken[0].w |= wild(&mut r, trip)
                        }
                        let p = if job { taken[0] } else { p };
                        let mut f = crate::fight::taken(p.k, p.rank, p.w | chief_answer);
                        f.id = 801;
                        f
                    } else {
                        let b = wood.b.iter_mut().find(|b| b.id == chief).unwrap();
                        if b.wild == 0 {
                            b.wild = loop {
                                let w = wild(&mut r, trip);
                                if w != SPLIT {
                                    break w;
                                }
                            }
                        }
                        let mut f = beast(b.k, if job { 2 } else { b.stage() }, b.words(), t);
                        f.id = b.id;
                        f
                    };
                    if job {
                        f.max += bonus;
                        f.hp = f.max;
                        f.great = true
                    } else {
                        f.leaves = true
                    }
                    pack.push(f)
                } else if job && hart {
                    let mut f = beast(6, 0, crown, t);
                    f.max += t.hart + 15 * (3 - (elders as i32).min(3));
                    f.hp = f.max;
                    f.great = true;
                    pack.push(f);
                    for p in taken.iter().take(2) {
                        ids.pop();
                        pack.push(Fig { id: 802, ..crate::fight::taken(p.k, p.rank, p.w) })
                    }
                }
                for x in &ids {
                    let b = wood.b.iter().find(|b| b.id == *x).unwrap();
                    let mut f = beast(b.k, b.stage(), b.words(), t);
                    f.id = b.id;
                    pack.push(f)
                }
                for f in &pack {
                    let new = f.w >> 6 << 6 & !met;
                    if new > 0 {
                        s.add(tag("first"), new.count_ones() as f64);
                        met |= new;
                        for m in team.iter_mut().filter(|m| m.up && !m.has(MAD)) {
                            m.fear = (m.fear + new.count_ones() as i32 * if m.has(HEADS) { 2 } else { 1 }).min(9)
                        }
                    }
                }
                s.add("fights with a wild one", pack.iter().any(|f| f.w >> 6 > 0) as i32 as f64);
                s.add(tag("fast met"), pack.iter().filter(|f| f.has(SWIFT)).count() as f64 / pack.len() as f64);
                if job {
                    s.add(tag("last room"), pack.len() as f64)
                }
                if half == 1 && first.iter().any(|x| ids.contains(x)) {
                    again = true
                }
                met_taken |= pack.iter().any(|f| f.k == 7);
                let men: Vec<Fig> = team.iter().filter(|f| f.up).copied().collect();
                let b = Board::make(r.n(4) as usize, &mut r);
                let mut f = Fight::new(b, &men, &pack, dark, t, r.n(1 << 30) as u64);
                f.early = early;
                f.open = pool(trip).iter().fold(0, |a, b| a | b);
                f.seen = met;
                let hot = job && hart;
                let mut fled = false;
                while !f.over() {
                    if hot && !f.f.iter().any(|x| x.k == 6 && x.up) {
                        break;
                    }
                    let up = f.side(true);
                    let bad = up.iter().filter(|&&i| f.f[i].edge()).count();
                    let foes = f.side(false).iter().filter(|&&e| !f.f[e].runs).count();
                    if !hot && (f.log.dead > 0 && bad > 0 && foes > 1 || bad >= 2 && foes > 2) {
                        fled = true;
                        break;
                    }
                    let mut s2 = Sum::default();
                    f.turn(&mut |f, i| choose(f, i, h, &mut r, st, &mut s2));
                    s.join(s2)
                }
                met = f.seen;
                fights += 1;
                let l = &f.log;
                let lost: i32 = f.f.iter().filter(|x| x.man).map(|x| x.lost).sum();
                let kind = if hot {
                    "hart"
                } else if job && elder {
                    "elder"
                } else if q == Room::Job && elder {
                    "elder first"
                } else {
                    "fight"
                };
                s.add(format!("{kind}: lost"), lost as f64 / men.iter().map(|m| m.max).sum::<i32>() as f64);
                s.add(format!("{kind}: rounds"), f.round as f64);
                s.add(format!("{kind}: minutes"), (l.turns[0] as f64 * 13. + l.turns[1] as f64 * 2.2) / 60.);
                s.add(format!("{kind}: dead"), l.dead as f64);
                s.add("minutes of fight", (l.turns[0] as f64 * 13. + l.turns[1] as f64 * 2.2) / 60.);
                for (k, v) in [
                    ("edge", l.edge),
                    ("coins", l.coin),
                    ("deaths", l.dead),
                    ("breaks", l.breaks),
                    ("rises", l.rises),
                    ("crits by you", l.crit[0]),
                    ("crits on you", l.crit[1]),
                    ("slams", l.slams),
                    ("sunk", l.sunk),
                    ("away", l.away),
                    ("killed", l.killed),
                    ("ran", l.ran),
                    ("splits", l.split),
                    ("bursts", l.burst),
                    ("second hearts", l.hearts),
                    ("changed in the fight", l.changed),
                    ("turns while broken", l.bturn),
                    ("nature acts", l.bact),
                    ("beast skills", l.skills[1]),
                    ("beast plain", l.skills[0]),
                    ("your turns", l.turns[0]),
                ] {
                    s.add(k, v as f64)
                }
                for k in 0..4 {
                    for j in 0..4 {
                        s.add(format!("used {k}{j}"), l.used[k][j] as f64)
                    }
                }
                let fine = !fled && !f.side(true).is_empty();
                if fine && !alone {
                    purse += twice * (3 + t.greedy * team.iter().filter(|f| f.up && f.nature == 4).count() as i32);
                    if job {
                        purse += twice * if elder { 15 } else { 5 }
                    }
                }
                purse += 12 * twice * f.f.iter().filter(|x| !x.man && x.dead && x.has(GOLD) && x.id != NO).count() as i32;
                light -= l.ate.min(4);
                deaths += l.dead;
                for i in 0..5 {
                    ways[i] += f.ways[i];
                    allways[i] += f.ways[i]
                }
                for x in f.f.iter().filter(|x| !x.man && x.id != NO) {
                    let most = (0..5).max_by_key(|&i| x.tot[i]).filter(|&i| x.tot[i] > 0);
                    if x.id >= 800 && x.id < 900 {
                        // A person of the wood, or the sleeper.
                        if x.id == 801 && x.leaves {
                            chief_answer = most.map_or(0, |i| 1 << i)
                        }
                        if x.id == 801 && x.great && x.dead {
                            elders += 1;
                            taken.remove(0);
                            trophies.push(1 << (6 + (x.w >> 6).trailing_zeros()));
                            s.add("elder down", 1.)
                        }
                        continue;
                    }
                    let known = wood.b.iter().any(|b| b.id == x.id && b.named);
                    if x.dead {
                        let w = x.w >> 6 << 6;
                        if w > 0 && r.pct(if x.great || known { 100 } else { t.drop * twice }) {
                            s.add("trophies found", 1.);
                            trophies.push(1 << w.trailing_zeros())
                        }
                        wood.b.retain(|b| b.id != x.id);
                        if x.great {
                            elders += 1;
                            s.add("elder down", 1.)
                        }
                    } else {
                        let b = wood.b.iter_mut().find(|b| b.id == x.id).unwrap();
                        if x.w >> 6 > 0 {
                            b.wild = 1 << (6 + (x.w >> 6).trailing_zeros())
                        }
                        if x.took >> 6 > 0 {
                            b.wild = 1 << (6 + (x.took >> 6).trailing_zeros())
                        } else if x.took > 0 {
                            b.ans = 1 << x.took.trailing_zeros()
                        }
                        if x.away || x.leaves || fled || !fine {
                            b.away = true;
                            b.wound = most.map(|i| [Way::Arrow, Way::Blow, Way::Push, Way::Fire, Way::Poison][i]);
                            got.push(b.id)
                        }
                    }
                }
                // ---- after the fight
                let mut k = 0;
                for m in team.iter_mut().filter(|m| m.up) {
                    let x = f.f[k];
                    let twin = f.f.iter().find(|y| y.man && y.twin == k && y.up).map_or(0, |y| y.hp);
                    k += 1;
                    let j = m.id - 900;
                    if x.dead {
                        m.up = false;
                        s.add("died with a word", (folk[j].grown != 0) as i32 as f64);
                        if fine && folk[j].worn > 0 {
                            trophies.push(folk[j].worn)
                        }
                        if folk[j].grown > 0 {
                            taken.push(Taken { k: m.k, rank: folk[j].rank, w: folk[j].grown })
                        }
                        continue;
                    }
                    m.fear = x.fear;
                    m.broken = x.broken;
                    if x.risen {
                        m.nature = 9;
                        folk[j].nature = 9
                    }
                    m.hp = ((x.hp + twin).max(0) + t.breath).min(m.max);
                    if fine && x.mark > 0 && r.pct(t.wound) {
                        if matches!(x.mark, GLASS | GOLD | MAD) && salt > 0 { salt -= 1 } else { grow(m, &mut folk[j], x.mark, &mut s, "people changed") }
                    }
                    if fine {
                        folk[j].won += 1;
                        if folk[j].won == 4 {
                            folk[j].won = 0;
                            if folk[j].rank < 4 {
                                folk[j].rank += 1;
                                m.rank += 1;
                                m.max += 3;
                                m.hp += 3;
                                m.lo += (m.rank % 2 == 0) as i32;
                                m.hi += (m.rank % 2 == 0) as i32
                            }
                        }
                    }
                }
                if !fine {
                    ok = false;
                    home = true;
                    s.add(if fled { "fled" } else { "party gone" }, 1.);
                    break 'trip;
                }
                if hot && !f.f.iter().any(|x| x.k == 6 && x.up) {
                    won = true
                }
                for m in team.iter_mut().filter(|m| m.up) {
                    while (m.hp * 2 < m.max || cakes > 2 && m.hp + 8 < m.max) && cakes > 0 {
                        cakes -= 1;
                        m.hp = (m.hp + 8).min(m.max)
                    }
                }
            }
            if half == 1 {
                break;
            }
            // ---- the camp
            light -= 1;
            let live: Vec<usize> = (0..team.len()).filter(|&i| team[i].up).collect();
            let low = live.iter().map(|&i| team[i].hp as f32 / team[i].max as f32).sum::<f32>() / live.len() as f32;
            let scared = live.iter().map(|&i| team[i].fear).max().unwrap_or(0);
            let c = if low < 0.7 {
                0
            } else if scared > 4 {
                1
            } else if low < 0.85 {
                0
            } else {
                2
            };
            s.add(["camp: sleep", "camp: talk", "camp: watch"][c], 1.);
            for i in live {
                let f = &mut team[i];
                f.hp = (f.hp + t.rest + if c == 0 { t.camp - 5 } else { 0 }).min(f.max);
                f.fear = (f.fear - if c == 1 { 4 } else { 0 }).max(0);
                f.broken = false
            }
            early = (c == 2) as i32;
            s.add(tag("away by camp"), got.len() as f64);
            wood.night(false, ways, t, &mut r);
            s.add(tag("fast after camp"), wood.share(|b| b.fast()) as f64);
            comes = got.iter().copied().filter(|&x| x != chief).collect();
            first = comes.iter().chain(&passed).copied().collect();
            got.clear();
            passed.clear();
            ways = [0; 5]
        }
        if !first.is_empty() && !home {
            s.add("met again", again as i32 as f64)
        }
        s.add("fights a trip", fights as f64);
        s.add("goal", ok as i32 as f64);
        // ---- home
        let back = team.iter().any(|f| f.up);
        if back {
            amber += purse
        }
        s.add("amber", if back { purse as f64 } else { 0. });
        let mut gone = vec![];
        for f in &team {
            let m = &mut folk[f.id - 900];
            m.fear = f.fear;
            m.miss = f.max - f.hp;
            if !f.up {
                gone.push(f.id - 900)
            }
        }
        for (i, m) in folk.iter_mut().enumerate() {
            if !team.iter().any(|f| f.id == 900 + i) {
                m.fear = (m.fear - 5).max(0);
                m.miss = 0
            }
        }
        gone.sort();
        for g in gone.into_iter().rev() {
            folk.remove(g);
        }
        s.add(tag("alive back"), team.iter().filter(|f| f.up).count() as f64);
        if won {
            break;
        }
        // Somebody comes forward, and in the second expedition the lost one.
        for lost in 0..1 + (ok && trip == 2) as usize {
            let a: Vec<usize> = (0..4).filter(|&k| left[k] > 0).collect();
            if a.is_empty() {
                break;
            }
            let k = if trip == 1 {
                like[3]
            } else if matches!(st, Style::Mixed | Style::Shun | Style::Spare) {
                *a.iter().min_by_key(|&&k| (folk.iter().filter(|m| m.k == k).count(), r.n(9))).unwrap()
            } else if left[like[0]] > 0 {
                like[0]
            } else {
                a[r.n(a.len() as i32) as usize]
            };
            left[k] -= 1;
            let mut m = man(&mut r, k, (trip / 3) as i32);
            if lost > 0 {
                m.grown = wild(&mut r, trip)
            }
            folk.push(m)
        }
        s.add(tag("away by home"), got.len() as f64);
        wood.night(back, ways, t, &mut r);
        waiting = got.iter().chain(&passed).copied().collect();
        topword = (0..5).max_by_key(|&i| allways[i]).filter(|&i| allways[i] > 0).map_or(0, |i| 1 << i);
        s.add("trips", 1.);
    }
    s.add("a taken person met", met_taken as i32 as f64);
    s.add("won", won as i32 as f64);
    if won || s.m.contains_key("hart: lost") {
        s.add("hart beaten", won as i32 as f64)
    }
    s.add("elders", elders as f64);
    s.add("dead a winter", deaths as f64);
    s
}

/// The first expedition of the first winter, as chapter 14 tells it.
pub fn first(h: &Hand, t: &Tune, seed: u64) -> Sum {
    let mut r = Rng::new(seed);
    let mut s = Sum::default();
    let mut folk: Vec<Man> = (0..3).map(|k| Man { fear: [0, 0, 5][k], nature: [1 + r.n(5) as u8, 0, 1 + r.n(5) as u8][k], ..man(&mut r, k, 0) }).collect();
    let mut team: Vec<Fig> = folk.iter().enumerate().map(|(i, m)| figure(m, i, 0)).collect();
    let mut wound = None;
    let mut minutes = 0.;
    for room in 0..3 {
        let mut pack = vec![];
        if room == 0 {
            let mut b = beast(5, 0, HEADS, t);
            (b.max, b.hp, b.speed, b.leaves) = (20, 20, 9, true);
            pack.extend([b, Fig { asked: true, ..beast(0, 0, 0, t) }]);
        } else if room == 1 {
            pack.extend([beast(4, 0, [SWOLLEN, HEARTS, HOWL][r.n(3) as usize], t), beast(2, 0, 0, t), beast(3, 0, 0, t)]);
        } else {
            let a = 1 << wound.unwrap_or(Way::Arrow) as u32;
            let mut b = beast(5, 1, HEADS | a, t);
            (b.max, b.hp, b.speed) = (20, 20, 9);
            pack.extend([b, beast(5, 0, HEADS | a, t), beast(4, 0, 0, t), beast(4, 0, 0, t)]);
        }
        let new = [1, 1, 0][room];
        team.iter_mut().filter(|m| m.up).for_each(|m| m.fear = (m.fear + new + [0, 0, 2][room]).min(9));
        let men: Vec<Fig> = team.iter().filter(|m| m.up).copied().collect();
        let mut f = Fight::new(Board::make(0, &mut r), &men, &pack, room == 2, t, r.n(1 << 30) as u64);
        f.gentle = room == 0;
        f.stay = 3;
        if room == 2 {
            f.sure = men.len();
        }
        while !f.over() {
            let mut s2 = Sum::default();
            f.turn(&mut |f, i| choose(f, i, h, &mut r, Style::Mixed, &mut s2));
        }
        let l = &f.log;
        minutes += (l.turns[0] as f64 * 13. + l.turns[1] as f64 * 2.2) / 60.;
        if room == 0 {
            let b = &f.f[men.len()];
            s.add("the boar got away", b.away as i32 as f64);
            s.add("the boar had bitten", (men.iter().map(|m| m.hp).sum::<i32>() > f.f.iter().filter(|m| m.man).map(|m| m.hp).sum::<i32>()) as i32 as f64);
            wound = (0..5).max_by_key(|&i| b.tot[i]).map(|i| [Way::Arrow, Way::Blow, Way::Push, Way::Fire, Way::Poison][i]);
        }
        for (k, v) in [
            ("rounds", f.round),
            ("clicks", l.turns[0]),
            ("edge", l.edge),
            ("breaks", l.breaks),
            ("rises", l.rises),
            ("dead", l.dead),
            ("ran", l.ran),
            ("away", l.away),
            ("changed", l.changed),
        ] {
            s.add(format!("{k} {room}"), v as f64)
        }
        s.add(format!("HP lost {room}"), f.f.iter().map(|x| x.lost).sum::<i32>() as f64 / men.iter().map(|m| m.max).sum::<i32>() as f64);
        let mut k = 0;
        for m in team.iter_mut().filter(|m| m.up) {
            let x = f.f[k];
            k += 1;
            (m.up, m.hp, m.fear, m.broken) = (!x.dead, x.hp, x.fear, x.broken)
        }
        if f.side(true).is_empty() {
            s.add("lost", 1.);
            break;
        }
        if room == 2 {
            s.add("lost", 0.)
        }
        if room == 0 {
            let i = r.n(3) as usize;
            grow(&mut team[i], &mut folk[i], wild(&mut r, 1), &mut s, "fruit")
        }
        if room == 1 {
            // The camp: they sleep.
            team.iter_mut().filter(|m| m.up).for_each(|m| (m.hp, m.broken) = ((m.hp + t.camp).min(m.max), false))
        }
    }
    let of = |k: &str| (0..3).map(|i| s.sum(&format!("{k} {i}"))).sum::<f64>();
    let (e, b, d) = (of("edge") > 0., of("breaks") + of("rises") > 0., of("dead") > 0.);
    s.add("somebody on the Edge", e as i32 as f64);
    s.add("somebody broke or rose", b as i32 as f64);
    s.add("somebody died", d as i32 as f64);
    s.add("minutes of fight", minutes);
    s
}
