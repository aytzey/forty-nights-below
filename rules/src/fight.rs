//! One fight, one turn at a time. Whoever's turn it is walks and then does one thing. Everything that happens is told as events, in order.
use crate::*;
use serde::{Deserialize, Serialize};

/// What the ground and whoever stands in the way do to somebody pushed.
pub const SLAM: i32 = 3;
pub const THORN: i32 = 3;
/// What fire takes at the start of a turn, and for how many turns it holds on.
pub const BURN: i32 = 3;
pub const EMBERS: i32 = 1;
/// A bite that poisons, a part that poisons.
pub const VENOM: i32 = 2;
pub const BURST: i32 = 4;
/// Somebody who is hurt on the Edge dies so many times in a hundred.
pub const DEATH: i32 = 25;
/// A beast at half its HP runs so many times in a hundred. Otherwise it changes.
pub const FLIGHT: i32 = 67;
pub const CRITICAL: i32 = 10;
/// More for every other friend beside the target.
pub const PALS: i32 = 10;
pub const TERROR: i32 = 10;
/// From this round on whatever can run runs.
pub const DAWN: i32 = 12;
/// After this one nobody is left, not even an Elder.
pub const NOON: i32 = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Person(Person),
    Beast(Beast),
}
/// How the Elder stands in a fight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Plain,
    /// In the first room: it can't fall. At half its HP it goes.
    Leaves,
    /// In the last one: it acts twice, never runs and can't be moved.
    Boss,
}
/// Somebody on the field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Figure {
    pub id: u32,
    pub kind: Kind,
    pub role: Role,
    pub at: Hex,
    pub hp: i32,
    pub max: i32,
    pub lo: i32,
    pub hi: i32,
    pub speed: i32,
    pub steps: i32,
    pub reach: i32,
    pub way: Way,
    /// Stands on the field.
    pub up: bool,
    /// Left the field alive.
    pub away: bool,
    /// Turns until each skill can be used. A beast's trick is the second.
    pub rest: [i32; 4],
    pub fear: i32,
    pub broken: bool,
    pub risen: bool,
    // What is wrong with it.
    /// Loses its turns until something hurts it, two at most.
    pub asleep: bool,
    /// Fell into the water: loses its next turn and climbs out.
    #[serde(default)]
    pub wet: bool,
    pub pinned: bool,
    pub burning: bool,
    /// Hurts so much at its next turn, and 1 less every turn.
    pub poison: i32,
    /// So many hits on it will be critical.
    pub marked: i32,
    /// For so many of its turns every hit does 2 more.
    pub hexed: i32,
    // What it has set up.
    /// Who takes the blows meant for it.
    pub guard: Option<u32>,
    pub watch: bool,
    pub brace: bool,
    /// Was braced until now and hits harder this turn.
    #[serde(default)]
    pub braced: bool,
    pub mirror: bool,
    /// Who shouted at it.
    pub roar: Option<u32>,
    /// Whom it wants this round.
    pub want: Option<u32>,
    /// The round it began to run.
    pub runs: Option<i32>,
    // What has happened already.
    pub asked: bool,
    /// Turns it still sleeps and burns.
    #[serde(default)]
    nap: i32,
    #[serde(default)]
    embers: i32,
    beat: bool,
    fresh: bool,
    stub: i32,
    coin: bool,
    cap: bool,
    dodge: bool,
    pub waited: bool,
    /// It walked two hexes at most in its last turn.
    pub(crate) still: bool,
    /// Bites for half in its next turn.
    #[serde(default)]
    pub weak: bool,
    /// Has hit somebody in this fight.
    #[serde(default)]
    struck: bool,
    /// Hexes walked this turn, and whether in one line.
    walked: (i32, bool),
    /// Has pushed somebody, so it acts first next round and hits harder then.
    pushed: bool,
    #[serde(default)]
    rush: bool,
    pub hurt_by: Option<u32>,
    /// What has fired this turn, by number of the part.
    fired: u64,
    /// HP lost to people here, by way.
    pub hurt: [i32; 5],
}
impl Figure {
    pub fn of_person(p: &Person, at: Hex) -> Self {
        let (_, lo, hi, speed, steps, reach) = p.class.base();
        let steps = (steps + p.has(Part(Body::Moth, Place::Back)) as i32 - p.has(Part(Body::Newt, Place::Tail)) as i32 + (p.nature == Nature::Coward) as i32 - p.is(Quirk::WeakLungs) as i32).max(1);
        Self {
            hp: p.hp, max: p.max_hp(), lo, hi, speed: speed - 3 * p.is(Quirk::BellDeaf) as i32, steps, reach, way: Skill::way(p.skills[0]), fear: p.fear, broken: p.broken,
            stub: if p.nature == Nature::Stubborn { 2 } else { 0 }, ..Self::blank(p.id, Kind::Person(*p), at)
        }
    }
    pub fn of_beast(b: &Beast, role: Role, at: Hex) -> Self {
        let (hp, lo, hi, speed, steps, reach) = b.body.base();
        let s = b.stage() as i32;
        let mut f = Self { max: hp + 5 * s, lo: lo + s, hi: hi + s, speed, steps, reach, way: b.body.way(), ..Self::blank(b.id, Kind::Beast(*b), at) };
        f.role = role;
        match b.gift {
            Some(Gift::Swift) => (f.steps, f.speed) = (f.steps + 2, f.speed + 3),
            Some(Gift::Tusks) => (f.lo, f.hi) = (f.lo + 1, f.hi + 1),
            _ => {}
        }
        if role == Role::Boss { f.max += 12 }
        f.grow(b.wild);
        f.hp = f.max;
        f
    }
    fn blank(id: u32, kind: Kind, at: Hex) -> Self {
        Self {
            id, kind, role: Role::Plain, at, hp: 0, max: 0, lo: 0, hi: 0, speed: 0, steps: 0, reach: 1, way: Way::Blow, up: true, away: false, rest: [0; 4], fear: 0, broken: false, risen: false,
            asleep: false, wet: false, nap: 0, embers: 0, pinned: false, burning: false, poison: 0, marked: 0, hexed: 0, guard: None, watch: false, brace: false, braced: false, mirror: false, roar: None, want: None, runs: None, asked: false,
            beat: false, fresh: false, stub: 0, coin: false, cap: false, dodge: false, waited: false, still: true, weak: false, struck: false, walked: (0, false), pushed: false, rush: false, hurt_by: None, fired: 0, hurt: [0; 5],
        }
    }
    fn grow(&mut self, w: Option<Wild>) {
        match w {
            Some(Wild::Giant) => (self.max, self.hp, self.lo, self.hi, self.steps) = (self.max + 8, self.hp + 8, self.lo + 1, self.hi + 1, (self.steps - 1).max(1)),
            Some(Wild::Moonmad) => (self.lo, self.hi) = (self.lo + 2, self.hi + 2),
            _ => {}
        }
    }
    pub fn person(&self) -> Option<&Person> {
        if let Kind::Person(p) = &self.kind { Some(p) } else { None }
    }
    pub fn beast(&self) -> Option<&Beast> {
        if let Kind::Beast(b) = &self.kind { Some(b) } else { None }
    }
    pub fn man(&self) -> bool {
        self.person().is_some()
    }
    pub fn has(&self, b: Body, p: Place) -> bool {
        self.person().is_some_and(|x| x.has(Part(b, p)))
    }
    pub fn gift(&self, g: Gift) -> bool {
        self.beast().is_some_and(|b| b.has(g))
    }
    pub fn wild(&self, w: Wild) -> bool {
        self.beast().is_some_and(|b| b.wild == Some(w))
    }
    pub fn is(&self, q: Quirk) -> bool {
        self.person().is_some_and(|p| p.is(q))
    }
    pub fn nature(&self, n: Nature) -> bool {
        self.person().is_some_and(|p| p.nature == n)
    }
    /// A person at 0 HP who still stands.
    pub fn edge(&self) -> bool {
        self.man() && self.up && self.hp <= 0
    }
    /// Nothing moves it.
    pub fn firm(&self) -> bool {
        self.role != Role::Plain || self.brace || self.gift(Gift::Wings) || self.has(Body::Shell, Place::Leg)
    }
    pub fn flies(&self) -> bool {
        self.gift(Gift::Wings) || self.has(Body::Moth, Place::Back)
    }
    /// Old ones and Moonmad ones never run.
    fn stays(&self) -> bool {
        self.beast().is_some_and(|b| b.stage() == 2) || self.wild(Wild::Moonmad)
    }
    /// A beast hurt so much that it runs or changes now.
    fn torn(&self) -> bool {
        let half = !self.asked && self.hp * 2 <= self.max && (!self.stays() || self.beast().is_some_and(|b| b.wild.is_none()));
        !self.man() && self.role == Role::Plain && self.runs.is_none() && (half || self.wild(Wild::Golden) && self.hp < self.max)
    }
    /// The damage of a skill in its hands.
    pub fn power(&self, slot: usize) -> Option<(i32, i32)> {
        self.person()?.skills[slot].harm(self.lo, self.hi)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Act {
    /// Walk there (or stay) and use a skill of this slot on a hex, or none.
    Do(Hex, Option<(usize, Hex)>),
    /// Act after everybody else this round.
    Wait,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    /// This one waits for your order.
    You(u32),
    /// This one acts by itself: `step`.
    Other(u32),
    Over(bool),
}
/// What a push ended in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crash {
    Free,
    Rock,
    Body(u32),
    Water,
    Pit,
}
/// What fires by itself and is named over somebody's head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Perk {
    Part(Part),
    Quirk(Quirk),
    Nature(Nature),
    Skill(Skill),
    Wild(Wild),
    Gift(Gift),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    Skill(Skill),
    Bite,
    Trick(Trick),
}
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Round(i32),
    /// It is this one's turn now.
    Turn(u32),
    /// The hexes it passes, the first is where it stood.
    Walk(u32, Vec<Hex>),
    /// Through the air: Tumble, Pounce, a flutter.
    Leap(u32, Hex),
    /// Pushed (or, if true, pulled) along these hexes, the first is where it stood.
    Shove(u32, Vec<Hex>, Crash, bool),
    Swap(u32, u32),
    /// It does something at this hex.
    Cast(u32, Deed, Hex),
    /// `left` is its HP afterwards.
    Hurt { id: u32, by: Option<u32>, much: i32, left: i32, crit: bool, half: bool, way: Option<Way> },
    /// A hit that did nothing. The perk that stopped it comes right before this.
    Miss(u32),
    Heal(u32, i32, i32),
    /// Somebody of yours is at 0 HP and still stands.
    Edge(u32),
    /// Hurt on the Edge: true, it held.
    Coin(u32, bool),
    Die(u32),
    /// Fell and gets up again.
    Up(u32),
    Burst(u32),
    Runs(u32),
    /// Didn't run. Something grows on it, now.
    Changes(u32, Wild),
    /// Got away.
    Gone(u32),
    /// The first time you see something wild on this one.
    Sight(u32),
    Fear(u32, i32),
    Breaks(u32),
    Rises(u32),
    Fires(u32, Perk),
    Burn(Vec<Hex>),
    Freeze(Vec<Hex>),
    /// A condition began: it is in the figure too.
    Asleep(u32),
    Pinned(u32),
    Alight(u32),
    Poison(u32, i32),
    Marked(u32),
    Hexed(u32),
    /// It lost what it had grown.
    Forgets(u32),
    /// Something it set up on somebody: Shield, Watch, Brace, Mirror, Roar.
    Set(u32, Skill),
    /// It was asleep and something hurt it.
    Wakes(u32),
    /// It loses this turn.
    Skips(u32),
    Over(bool),
}

/// What an order would do, worked out by doing it. Damage without critical hits.
#[derive(Clone, Debug, Default)]
pub struct Sight {
    /// Who loses how much, at least and at most.
    pub harm: Vec<(u32, i32, i32)>,
    /// Who falls, and whether that is certain.
    pub falls: Vec<(u32, bool)>,
    /// Who ends up elsewhere.
    pub ends: Vec<(u32, Hex)>,
    /// How many times in a hundred the first hit is critical.
    pub critical: i32,
    /// HP the walk costs.
    pub toll: i32,
    /// Who will be at half its HP for certain: it runs or it changes.
    pub halves: Vec<u32>,
}
/// What a beast is going to do if nothing changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Intent {
    pub on: u32,
    pub deed: Deed,
    /// It has to walk here first.
    pub from: Hex,
    /// The most it can hurt without a critical hit.
    pub most: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Luck {
    Real,
    /// Nothing is left to chance: every roll comes out this many thirds of the way from its lowest to its highest.
    Set(i32),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Slot {
    pub id: u32,
    /// An Elder's second act: no new turn.
    pub second: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Fight {
    pub board: Board,
    /// Rounds each hex still burns.
    pub fire: Vec<u8>,
    pub units: Vec<Figure>,
    pub round: i32,
    /// Who acts, from now to the end of the round.
    pub queue: Vec<Slot>,
    pub dark: bool,
    /// The turn belongs to a nature.
    lost: bool,
    /// Has killed and may walk once more.
    pub again: bool,
    /// Has killed and may do everything once more.
    #[serde(default)]
    pub more: bool,
    /// Wild things seen this winter, a bit each.
    pub seen: u16,
    /// Nobody of yours dies and no critical hits on people: the first fight ever.
    pub gentle: bool,
    pub over: Option<bool>,
    dice: Dice,
    luck: Luck,
    #[serde(skip)]
    pub(crate) ev: Vec<Event>,
    #[serde(skip)]
    slain: Vec<(u32, Option<u32>)>,
}
pub struct Cast {
    pub board: Board,
    pub party: Vec<Person>,
    pub pack: Vec<Beast>,
    /// The Elder among them, and how it stands.
    pub elder: Option<(u32, Role)>,
    pub dark: bool,
    pub seen: u16,
    pub gentle: bool,
    /// People who sleep through their first turn.
    pub drowsy: Vec<u32>,
}

impl Fight {
    /// Sets everybody up and begins the first round.
    pub fn new(c: Cast, dice: &mut Dice) -> (Self, Vec<Event>) {
        let mut f = Self {
            fire: vec![0; CELLS], board: c.board, units: vec![], round: 0, queue: vec![], dark: c.dark, lost: false, again: false, more: false, seen: c.seen, gentle: c.gentle, over: None,
            dice: Dice(dice.draw()), luck: Luck::Real, ev: vec![], slain: vec![],
        };
        for p in c.party.iter().filter(|p| !p.dead) {
            let front = p.class == Class::Warden;
            let cols = if p.is(Quirk::Sleepwalker) { 3..4 } else if front { 1..3 } else { 0..2 };
            let mut all: Vec<Hex> = Hex::all().filter(|&h| cols.contains(&h.0) && f.free(h) && f.board.tile(h) != Tile::Thorn).collect();
            if all.is_empty() { all = Hex::all().filter(|&h| h.0 < 5 && f.free(h)).collect() }
            let at = all.into_iter().min_by_key(|h| ((h.1 - 2).abs() * 2 + if front { -2 * h.0 } else { h.0 }, *h)).unwrap_or(Hex(0, 0));
            f.units.push(Figure { asleep: c.drowsy.contains(&p.id), nap: 1, ..Figure::of_person(p, at) });
        }
        for b in &c.pack {
            let role = c.elder.filter(|e| e.0 == b.id).map_or(Role::Plain, |e| e.1);
            let mut all: Vec<Hex> = Hex::all().filter(|&h| h.0 >= 5 && f.free(h) && f.board.tile(h) != Tile::Thorn).collect();
            if all.is_empty() { all = Hex::all().filter(|&h| h.0 >= 3 && f.free(h)).collect() }
            f.dice.shuffle(&mut all);
            let back = b.body.base().5 > 1;
            // Nobody stands straight behind somebody else, or you couldn't tell them apart.
            let behind = |h: &Hex| f.units.iter().filter(|u| !u.man() && u.at.1 != h.1 && u.at.dist(*h) == 1).count() as i32;
            let at = all.iter().enumerate().min_by_key(|(i, h)| if back { -h.0 } else { h.0 } * 3 + *i as i32 % 5 + 6 * behind(h)).map_or(Hex(7, 2), |x| *x.1);
            f.units.push(Figure::of_beast(b, role, at));
        }
        for i in f.side(false) {
            let Some(w) = f.units[i].beast().and_then(|b| b.wild) else { continue };
            if f.seen >> w as u32 & 1 == 0 {
                f.seen |= 1 << w as u32;
                f.ev.push(Event::Sight(f.units[i].id));
            }
            for m in f.side(true) {
                if f.units[m].is(Quirk::Superstitious) { f.fires(m, Perk::Quirk(Quirk::Superstitious)); f.dread(m, 1) }
            }
        }
        if f.dark {
            for m in f.side(true) {
                if f.units[m].is(Quirk::NightEyes) { f.fires(m, Perk::Quirk(Quirk::NightEyes)) } else { f.dread(m, 2) }
            }
        }
        f.ready();
        let ev = std::mem::take(&mut f.ev);
        (f, ev)
    }

    // ---- who is where
    pub fn find(&self, id: u32) -> Option<&Figure> {
        self.units.iter().find(|u| u.id == id)
    }
    fn no(&self, id: u32) -> Option<usize> {
        self.units.iter().position(|u| u.id == id && u.up)
    }
    pub(crate) fn who(&self, h: Hex) -> Option<usize> {
        self.units.iter().position(|u| u.up && u.at == h)
    }
    pub fn on(&self, h: Hex) -> Option<&Figure> {
        self.who(h).map(|i| &self.units[i])
    }
    pub(crate) fn free(&self, h: Hex) -> bool {
        self.board.tile(h).stands() && self.who(h).is_none()
    }
    /// Everybody who stands on one side: people or beasts.
    pub(crate) fn side(&self, man: bool) -> Vec<usize> {
        (0..self.units.len()).filter(|&i| self.units[i].up && self.units[i].man() == man).collect()
    }
    fn beside(&self, h: Hex) -> Vec<usize> {
        (0..self.units.len()).filter(|&i| self.units[i].up && self.units[i].at.dist(h) == 1).collect()
    }
    fn id(&self, i: usize) -> u32 {
        self.units[i].id
    }
    fn fires(&mut self, i: usize, p: Perk) {
        self.ev.push(Event::Fires(self.units[i].id, p));
    }
    fn part(&mut self, i: usize, b: Body, p: Place) -> bool {
        let it = self.units[i].has(b, p);
        if it { self.fires(i, Perk::Part(Part(b, p))) }
        it
    }
    /// A part that fires once a turn at most, so that no chain runs for ever.
    fn once(&mut self, i: usize, b: Body, p: Place) -> bool {
        let bit = 1 << Part(b, p).number();
        if self.units[i].fired & bit != 0 || !self.units[i].has(b, p) { return false }
        self.units[i].fired |= bit;
        self.fires(i, Perk::Part(Part(b, p)));
        true
    }

    // ---- dice
    fn chance(&mut self, of_100: i32) -> bool {
        match self.luck {
            Luck::Real => (self.dice.pick(100) as i32) < of_100,
            _ => of_100 >= 100,
        }
    }
    fn roll(&mut self, lo: i32, hi: i32) -> i32 {
        match self.luck {
            Luck::Real => lo + self.dice.pick((hi - lo).max(0) as usize + 1) as i32,
            Luck::Set(k) => lo + (hi - lo).max(0) * k / 3,
        }
    }
    /// Other dice from here on, for whoever tries things out.
    pub fn reseed(&mut self, seed: u64) {
        self.dice = Dice(seed);
    }

    // ---- walking
    /// What entering this hex costs somebody: thorns now, fire at its next turn.
    fn sore(&self, u: &Figure, h: Hex) -> i32 {
        if u.flies() { return 0 }
        let fire = self.fire[h.idx()] > 0 && !u.gift(Gift::Ember) && !u.has(Body::Newt, Place::Back);
        THORN * (self.board.tile(h) == Tile::Thorn) as i32 + EMBERS * BURN * fire as i32
    }
    /// Where somebody can go this turn: for every hex what it costs, the steps, and the hex before it.
    pub fn reach(&self, id: u32) -> Vec<Option<(i32, i32, Hex)>> {
        let Some(u) = self.find(id).filter(|u| u.up) else { return vec![None; CELLS] };
        let mut map = self.ways(u);
        for h in Hex::all() {
            if h != u.at && !self.free(h) { map[h.idx()] = None }
        }
        map
    }
    /// The way there, the first hex is where it stands.
    pub fn path(&self, id: u32, to: Hex) -> Vec<Hex> {
        let Some(u) = self.find(id) else { return vec![] };
        // The hexes between may be taken by friends, so the way is searched again and not read off `reach`.
        let mut from = vec![[u.at; CELLS]; u.steps.max(1) as usize + 1];
        let Some((_, n, _)) = self.search(u, |n, h, before| from[n as usize][h.idx()] = before)[to.idx()] else { return vec![u.at, to] };
        let mut p = vec![to];
        for k in (1..=n as usize).rev() { p.push(from[k][p.last().unwrap().idx()]) }
        p.reverse();
        p
    }
    /// The same with the hexes it can only pass.
    fn ways(&self, u: &Figure) -> Vec<Option<(i32, i32, Hex)>> {
        self.search(u, |_, _, _| {}).to_vec()
    }
    /// One step farther each time, from every hex that has become cheaper by the last one. `told`: with so many steps this hex comes after that.
    fn search(&self, u: &Figure, mut told: impl FnMut(i32, Hex, Hex)) -> [Option<(i32, i32, Hex)>; CELLS] {
        let mut map = [None; CELLS];
        map[u.at.idx()] = Some((0, 0, u.at));
        if u.pinned { return map }
        let mut foes = [false; CELLS];
        for o in self.units.iter().filter(|o| o.up && o.man() != u.man()) { foes[o.at.idx()] = true }
        let mut edge = vec![(u.at, 0)];
        for n in 1..=u.steps.max(1) {
            let mut next: Vec<(Hex, i32)> = vec![];
            for (h, harm) in edge {
                for to in h.near() {
                    let t = self.board.tile(to);
                    if t == Tile::Rock || !u.flies() && (!t.stands() || foes[to.idx()]) { continue }
                    let c = harm + self.sore(u, to);
                    if map[to.idx()].is_none_or(|x| c < x.0) {
                        map[to.idx()] = Some((c, n, h));
                        told(n, to, h);
                        match next.iter_mut().find(|x| x.0 == to) { Some(x) => x.1 = c, None => next.push((to, c)) }
                    }
                }
            }
            edge = next;
        }
        map
    }
    /// Who watches this hex.
    fn watcher(&self, h: Hex) -> Option<usize> {
        (0..self.units.len()).find(|&w| { let o = &self.units[w]; o.up && o.watch && o.at.dist(h) <= 5 && self.board.sees(o.at, h) })
    }
    /// Shoots whoever came near. False: its turn is over.
    fn shot(&mut self, i: usize, by: Option<usize>) -> bool {
        let Some(w) = by.filter(|_| self.units[i].up) else { return self.units[i].up };
        self.units[w].watch = false;
        self.fires(w, Perk::Skill(Skill::Watch));
        if let Some((lo, hi)) = Skill::Watch.harm(self.units[w].lo, self.units[w].hi) {
            let hit = self.strike(w, i, lo, hi, Way::Arrow);
            self.knock(w, hit, 0);
        }
        self.settle();
        false
    }
    /// Through the air to another hex. False when it can't do anything more this turn.
    pub(crate) fn leap(&mut self, i: usize, to: Hex) -> bool {
        self.units[i].at = to;
        self.ev.push(Event::Leap(self.units[i].id, to));
        self.tread(i, to);
        let by = if self.units[i].man() { None } else { self.watcher(to) };
        self.shot(i, by)
    }
    /// Walks there. Whoever watches may stop it halfway: then it is false, and the turn is over.
    pub(crate) fn go(&mut self, i: usize, to: Hex) -> bool {
        let u = self.units[i];
        if u.at == to { return true }
        let mut path = self.path(u.id, to);
        // The first hex of the way that somebody watches.
        let near = path.iter().enumerate().skip(1).filter(|(_, h)| !u.man() && self.free(**h)).find_map(|(k, &h)| Some((k, self.watcher(h)?)));
        if let Some((k, _)) = near { path.truncate(k + 1) }
        let line = (0..6).any(|d| path.windows(2).all(|w| w[0].step(d) == w[1]));
        self.units[i].walked = (path.len() as i32 - 1, line);
        self.units[i].at = *path.last().unwrap();
        self.ev.push(Event::Walk(u.id, path.clone()));
        if self.units[i].has(Body::Newt, Place::Leg) {
            let near: Vec<usize> = self.side(false).into_iter().filter(|&o| !self.units[o].burning && !self.units[o].gift(Gift::Ember) && path[1..].iter().any(|h| h.dist(self.units[o].at) == 1)).collect();
            if !near.is_empty() { self.fires(i, Perk::Part(Part(Body::Newt, Place::Leg))) }
            for o in near { self.hurt(o, 3, Some(Way::Fire), Some(i), false, false); self.kindle(o) }
        }
        for &h in &path[1..] { self.tread(i, h) }
        self.shot(i, near.map(|n| n.1))
    }
    /// What the ground does to somebody who steps or is pushed on it.
    pub(crate) fn tread(&mut self, i: usize, h: Hex) {
        let u = self.units[i];
        if u.flies() || !u.up { return }
        if self.fire[h.idx()] > 0 { self.kindle(i) }
        if self.board.tile(h) == Tile::Thorn { self.hurt(i, THORN, Some(Way::Push), None, false, false) }
    }
    /// Sets hexes on fire, and whoever stands there.
    pub(crate) fn light(&mut self, all: &[Hex], rounds: u8) {
        let burn: Vec<Hex> = all.iter().copied().filter(|&h| h.valid() && self.board.tile(h).stands()).collect();
        for h in &burn { self.fire[h.idx()] = self.fire[h.idx()].max(rounds) }
        if !burn.is_empty() { self.ev.push(Event::Burn(burn)) }
    }
    pub(crate) fn kindle(&mut self, i: usize) {
        let longer = self.side(true).iter().any(|&m| self.units[m].has(Body::Newt, Place::Eyes));
        let u = &mut self.units[i];
        if !u.up || u.gift(Gift::Ember) { return }
        // People know that one can roll on the ground.
        u.embers = EMBERS + !u.man() as i32 * (1 + longer as i32);
        if std::mem::replace(&mut u.burning, true) { return }
        self.ev.push(Event::Alight(u.id));
    }
    fn venom(&mut self, i: usize, much: i32) {
        let u = &mut self.units[i];
        if !u.up || u.gift(Gift::Venom) { return }
        u.poison += much;
        self.ev.push(Event::Poison(u.id, u.poison));
    }
    pub(crate) fn sleep(&mut self, i: usize) {
        let u = &self.units[i];
        if !u.up || u.asleep || u.role != Role::Plain { return }
        if u.is(Quirk::LightSleeper) { return self.fires(i, Perk::Quirk(Quirk::LightSleeper)) }
        self.units[i].asleep = true;
        // People wake up sooner.
        self.units[i].nap = if self.units[i].man() { 1 } else { 2 };
        self.ev.push(Event::Asleep(self.units[i].id));
    }

    // ---- hitting
    /// How many times in a hundred a hit of `s` on `t` is critical.
    pub fn odds(&self, s: u32, t: u32) -> i32 {
        let (Some(a), Some(b)) = (self.find(s), self.find(t)) else { return 0 };
        if b.marked > 0 || a.has(Body::Toad, Place::Eyes) && b.poison > 0 || a.has(Body::Fox, Place::Head) && !a.struck { return 100 }
        if b.man() && self.gentle { return 0 }
        let pals = self.units.iter().filter(|o| o.up && o.id != s && o.man() == a.man() && o.id != t && o.at.dist(b.at) == 1).count() as i32;
        CRITICAL * if self.dark && !a.man() { 2 } else { 1 } + PALS * pals + 10 * a.is(Quirk::LeftHanded) as i32
    }
    /// One hit of `s` on `t`, with everything that hangs on it, and who took it in the end. Kills are settled by whoever calls.
    pub(crate) fn strike(&mut self, s: usize, t: usize, lo: i32, hi: i32, way: Way) -> Option<usize> {
        use Body::*;
        use Place::*;
        if !self.units[t].up || !self.units[s].up { return None }
        let (mut t, mut half, mut cap) = (t, false, false);
        let foes = self.units[s].man() != self.units[t].man();
        if way == Way::Blow && foes && let Some(g) = self.units[t].guard.and_then(|g| self.no(g)).filter(|&g| g != t && !self.units[g].edge() && self.units[g].at.dist(self.units[t].at) == 1) {
            self.fires(g, Perk::Skill(Skill::Shield));
            (t, half) = (g, true);
        } else if self.units[t].edge() && foes && let Some(&l) = self.beside(self.units[t].at).iter().find(|&&l| self.units[l].nature(Nature::Loyal) && !self.units[l].edge()) {
            self.fires(l, Perk::Nature(Nature::Loyal));
            t = l;
        }
        let near = self.units[s].at.dist(self.units[t].at) == 1;
        // What stops it altogether.
        if foes {
            if std::mem::take(&mut self.units[t].mirror) {
                self.fires(t, Perk::Skill(Skill::Mirror));
                self.ev.push(Event::Miss(self.units[t].id));
                let n = self.roll(lo, hi);
                self.hurt(s, n, Some(way), Some(t), false, false);
                return None;
            }
            if self.units[t].dodge {
                self.units[t].dodge = false;
                half |= self.part(t, Moth, Head);
            }
            if self.units[t].has(Shell, Head) && !self.units[t].cap {
                (self.units[t].cap, cap) = (true, true);
                self.fires(t, Perk::Part(Part(Shell, Head)));
            }
        }
        let p = self.odds(self.units[s].id, self.units[t].id);
        let crit = self.chance(p);
        if foes && self.units[s].has(Fox, Head) && !self.units[s].struck { self.fires(s, Perk::Part(Part(Fox, Head))) }
        if foes && self.units[t].poison > 0 { self.part(s, Toad, Eyes); }
        self.units[s].struck = true;
        if self.units[t].marked > 0 { self.units[t].marked -= 1 }
        let mut n = self.roll(lo, hi);
        let (a, b) = (self.units[s], self.units[t]);
        let down = a.man() && self.units.iter().any(|o| o.man() && o.id != a.id && (!o.up || o.hp <= 0));
        // What is added, and the names of what adds it.
        let more = [
            (a.risen, 2, None),
            (b.hexed > 0, 2, None),
            (a.braced, 3, None),
            (a.is(Quirk::NightEyes) && self.dark, 2, Some(Perk::Quirk(Quirk::NightEyes))),
            (a.is(Quirk::LastOfNine) && down, 3, Some(Perk::Quirk(Quirk::LastOfNine))),
            (a.nature(Nature::Hothead) && near, 1, None),
            (b.is(Quirk::TooTall) && way == Way::Arrow, 1, None),
            (a.has(Fox, Eyes) && a.hp * 2 < a.max, 3, Some(Perk::Part(Part(Fox, Eyes)))),
            (a.has(Boar, Eyes) && a.hurt_by == Some(b.id), 4, Some(Perk::Part(Part(Boar, Eyes)))),
            (a.has(Newt, Head) && foes, 1, None),
            (a.has(Shell, Eyes) && a.walked.0 <= 1, 2, Some(Perk::Part(Part(Shell, Eyes)))),
            (a.has(Boar, Leg) && a.walked.0 >= 2 && a.walked.1, 2, None),
            (a.rush, 4, Some(Perk::Part(Part(Boar, Tail)))),
        ];
        for (it, k, perk) in more {
            if it {
                n += k;
                if let Some(p) = perk { self.fires(s, p) }
            }
        }
        let twice = [
            (a.wild(Wild::Glass), None),
            (b.wild(Wild::Glass), None),
            (a.is(Quirk::Grudge) && b.beast().is_some_and(|b| b.away > 0), Some(Perk::Quirk(Quirk::Grudge))),
            (a.is(Quirk::Poacher) && b.runs.is_some(), Some(Perk::Quirk(Quirk::Poacher))),
        ];
        for (it, perk) in twice {
            if it {
                n *= 2;
                if let Some(p) = perk { self.fires(s, p) }
            }
        }
        if foes && b.man() && let Some(m) = self.behind_plate(b.at) { half |= self.part(m, Shell, Back) }
        // What one of you wears and everybody has something of.
        for (it, k, q) in [(b.burning, 2, Part(Newt, Eyes)), (b.asleep || b.pinned, 3, Part(Moth, Tail))] {
            if it && a.man() && let Some(m) = self.side(true).into_iter().find(|&m| self.units[m].has(q.0, q.1)) { n *= k; self.fires(m, Perk::Part(q)) }
        }
        half |= a.weak || b.brace || match way {
            Way::Arrow => b.gift(Gift::Swift),
            Way::Blow => b.gift(Gift::Shell),
            Way::Fire => b.gift(Gift::Ember),
            _ => false,
        };
        half &= !crit;
        if half { n = (n + 1) / 2 }
        if crit { n *= 2 }
        if cap { n = 1 }
        self.hurt(t, n, Some(way), Some(s), crit, half);
        if crit {
            if b.man() { self.dread(t, 2) } else { self.calm(s, 1) }
        }
        if a.wild(Wild::Leeching) { self.heal(s, (n + 1) / 2) }
        if !foes { return Some(t) }

        // What the hit leaves on whoever was hit.
        if self.units[t].up {
            if a.gift(Gift::Venom) { self.venom(t, VENOM) }
            if a.gift(Gift::Ember) { let h = self.units[t].at; self.light(&[h], 2); self.kindle(t) }
            if a.beast().is_some_and(|b| b.body == Moth) { self.dread(t, 1) }
            if self.part(s, Newt, Head) || a.walked.0 >= 2 && self.once(s, Fox, Tail) { self.kindle(t) }
            if a.man() && self.part(s, Moth, Arm) { self.units[t].weak = true }
        }
        if crit && self.units[s].has(Moth, Eyes) {
            let at = self.units[t].at;
            let all: Vec<usize> = self.side(false).into_iter().filter(|&o| self.units[o].at.dist(at) <= 2).collect();
            if !all.is_empty() && self.part(s, Moth, Eyes) { for o in all { self.sleep(o) } }
        }
        // What whoever was hit does about it.
        if self.units[t].man() {
            for m in self.side(true) {
                if m != t && self.units[m].has(Moth, Head) { self.units[m].dodge = true }
            }
            if near && way == Way::Blow {
                if self.part(t, Toad, Back) { self.venom(s, 1) }
                if self.once(t, Shell, Arm) { self.hurt(s, 2, Some(Way::Blow), Some(t), false, false) }
                if self.part(t, Boar, Back) { let d = self.units[t].at.closest(self.units[s].at); self.push(s, d, 2, Some(t)) }
            }
            if self.units[t].has(Shell, Tail) {
                let next: Vec<usize> = self.beside(self.units[t].at).into_iter().filter(|&o| !self.units[o].man()).collect();
                if !next.is_empty() && self.once(t, Shell, Tail) { for o in next { self.hurt(o, 2, Some(Way::Blow), Some(t), false, false) } }
            }
            if self.units[t].up && !self.units[t].firm() && self.units[t].has(Moth, Leg) {
                let (here, from) = (self.units[t].at, self.units[s].at);
                if let Some(h) = here.near().filter(|&h| self.free(h) && self.sore(&self.units[t], h) == 0 && h.dist(from) > here.dist(from)).max_by_key(|h| (h.dist(from), *h)) {
                    self.fires(t, Perk::Part(Part(Moth, Leg)));
                    self.units[t].at = h;
                    self.ev.push(Event::Leap(self.units[t].id, h));
                }
            }
        }
        Some(t)
    }
    /// Whose Shell Plate covers this hex.
    pub(crate) fn behind_plate(&self, h: Hex) -> Option<usize> {
        self.side(true).into_iter().find(|&m| self.units[m].still && self.units[m].has(Body::Shell, Place::Back) && self.units[m].at.dist(h) <= 1)
    }
    /// The pulls and pushes that hang on every hit of somebody, after all its strikes.
    pub(crate) fn knock(&mut self, s: usize, struck: impl IntoIterator<Item = usize>, push: i32) {
        for t in struck {
            if !self.units[t].up || !self.units[s].up { continue }
            if self.units[s].has(Body::Toad, Place::Head) && self.units[s].at.dist(self.units[t].at) > 1 && !self.units[t].firm() {
                self.fires(s, Perk::Part(Part(Body::Toad, Place::Head)));
                self.pull(t, self.units[s].at, 1, s);
            }
            let mut n = push + self.units[s].gift(Gift::Tusks) as i32;
            if self.units[t].up && !self.units[t].firm() && self.part(s, Body::Boar, Place::Head) { n += 1 }
            if self.units[t].up && !self.units[t].firm() && self.units[s].walked.0 >= 2 && self.units[s].walked.1 && self.once(s, Body::Boar, Place::Leg) { n += 2 }
            if n > 0 && self.units[t].up { let d = self.units[s].at.closest(self.units[t].at); self.push(t, d, n, Some(s)) }
        }
    }
    /// Takes HP. Everything that can fall or burst does so here.
    fn hurt(&mut self, t: usize, n: i32, way: Option<Way>, by: Option<usize>, crit: bool, half: bool) {
        let f = self.units[t];
        if !f.up || n <= 0 { return }
        if way == Some(Way::Fire) && self.units[t].has(Body::Newt, Place::Back) {
            self.once(t, Body::Newt, Place::Back);
            return;
        }
        let mine = by.is_none_or(|b| self.units[b].man());
        if let (false, true, Some(w)) = (f.man(), mine, way) { self.units[t].hurt[w as usize] += n.min(f.hp) }
        if by.is_some() { self.units[t].hurt_by = by.map(|b| self.units[b].id) }
        let left = (f.hp - n).max(0);
        self.units[t].hp = left;
        self.ev.push(Event::Hurt { id: f.id, by: by.map(|b| self.units[b].id), much: n, left, crit, half, way });
        if std::mem::take(&mut self.units[t].asleep) { self.ev.push(Event::Wakes(f.id)) }
        if f.man() {
            if f.hp <= 0 {
                // One more blow on the Edge.
                if f.is(Quirk::LuckyCoin) && !f.coin {
                    self.units[t].coin = true;
                    self.fires(t, Perk::Quirk(Quirk::LuckyCoin));
                } else if !self.gentle && self.chance(DEATH) {
                    if f.has(Body::Newt, Place::Tail) {
                        self.fires(t, Perk::Part(Part(Body::Newt, Place::Tail)));
                        if let Kind::Person(p) = &mut self.units[t].kind { p.parts[Place::Tail as usize] = None }
                        return self.heal(t, 1);
                    }
                    self.ev.push(Event::Coin(f.id, false));
                    return self.fall(t, by);
                }
                self.ev.push(Event::Coin(f.id, true));
            } else if left == 0 {
                self.ev.push(Event::Edge(f.id));
                for m in self.side(true) { self.dread(m, 3) }
            }
            return;
        }
        if f.role == Role::Leaves && left * 2 <= f.max {
            self.units[t].hp = left.max(1);
            if f.runs.is_none() {
                self.units[t].runs = Some(self.round);
                self.ev.push(Event::Runs(f.id));
            }
            return;
        }
        if left == 0 {
            if f.wild(Wild::TwoHearted) && !f.beat {
                self.units[t].beat = true;
                self.units[t].hp = f.max / 2;
                return self.ev.push(Event::Up(f.id));
            }
            self.fall(t, by);
            if f.wild(Wild::Swollen) {
                self.ev.push(Event::Burst(f.id));
                for o in self.beside(f.at) { self.hurt(o, BURST, None, None, false, false) }
            }
            return;
        }
    }
    /// Whoever was hurt enough runs or changes, but only when everything that hurt it is over: so whatever you were shown before stays true.
    fn ask(&mut self) {
        if self.luck != Luck::Real { return }
        for t in 0..self.units.len() {
            let f = self.units[t];
            if !f.up || !f.torn() { continue }
            if f.wild(Wild::Golden) { self.flee(t); continue }
            self.units[t].asked = true;
            if !f.stays() && self.chance(FLIGHT) { self.flee(t); continue }
            // It doesn't run, it changes.
            if f.beast().is_some_and(|b| b.wild.is_none()) {
                let w = [Wild::Giant, Wild::Swollen, Wild::TwoHearted, Wild::Leeching, Wild::TwoHeaded, Wild::Glass][self.dice.pick(if self.gentle { 4 } else { 6 })];
                self.units[t].grow(Some(w));
                let u = &mut self.units[t];
                if let Kind::Beast(b) = &mut u.kind { b.wild = Some(w) }
                u.hp = (u.hp + 5).min(u.max);
                self.seen |= 1 << w as u32;
                self.ev.push(Event::Changes(f.id, w));
                for m in self.side(true) { self.dread(m, 1) }
            }
        }
    }
    fn flee(&mut self, t: usize) {
        self.units[t].runs = Some(self.round);
        self.ev.push(Event::Runs(self.units[t].id));
    }
    fn fall(&mut self, t: usize, by: Option<usize>) {
        let f = self.units[t];
        self.units[t].up = false;
        self.ev.push(Event::Die(f.id));
        self.slain.push((f.id, by.map(|b| self.units[b].id)));
        if f.burning && !f.man() && let Some(m) = self.side(true).into_iter().find(|&m| self.units[m].has(Body::Newt, Place::Arm)) {
            let next = self.side(false);
            if !next.is_empty() { self.fires(m, Perk::Part(Part(Body::Newt, Place::Arm))) }
            for o in next { self.kindle(o); self.hurt(o, 2 * BURST, Some(Way::Fire), Some(m), false, false) }
        }
        if f.man() {
            if let Some(b) = by && let Kind::Beast(b) = &mut self.units[b].kind { b.killed = f.person().map(|p| p.name) }
            for m in self.side(true) { self.dread(m, 3) }
        }
    }
    /// What the kills of a turn set off. A kill made here can set off more, but every part only once a turn.
    fn settle(&mut self) {
        while let Some((dead, by)) = self.slain.pop() {
            let Some(s) = by.and_then(|b| self.no(b)).filter(|&s| self.units[s].man()) else { continue };
            if self.find(dead).is_some_and(|d| d.man()) { continue }
            if let Kind::Person(p) = &mut self.units[s].kind { p.kills += 1 }
            self.calm(s, 1);
            if self.units[s].nature(Nature::Joker) {
                self.fires(s, Perk::Nature(Nature::Joker));
                for m in self.side(true) { self.calm(m, 1) }
            }
            if self.once(s, Body::Fox, Place::Back) { for m in self.side(true) { self.heal(m, 1); self.calm(m, 1) } }
            if self.who_acts() == Some(self.units[s].id) && self.once(s, Body::Fox, Place::Arm) { self.more = true }
            if self.who_acts() == Some(self.units[s].id) && self.once(s, Body::Fox, Place::Leg) { (self.again, self.units[s].rest) = (true, [0; 4]) }
        }
        self.ask();
    }
    fn heal(&mut self, i: usize, n: i32) {
        let u = &mut self.units[i];
        let n = n.min(u.max - u.hp);
        if !u.up || n <= 0 { return }
        u.hp += n;
        self.ev.push(Event::Heal(u.id, n, u.hp));
    }

    // ---- pushing
    /// Pushes somebody `n` hexes, further with the right hands. What stands in the way hurts.
    fn push(&mut self, t: usize, dir: usize, n: i32, by: Option<usize>) {
        if !self.units[t].up || self.units[t].firm() || n <= 0 { return }
        let mut left = n;
        if let Some(b) = by {
            if self.units[b].is(Quirk::BigHands) { self.fires(b, Perk::Quirk(Quirk::BigHands)); left += 1 }
        }
        let mut path = vec![self.units[t].at];
        let mut crash = Crash::Free;
        while left > 0 {
            let h = path.last().unwrap().step(dir);
            if !h.valid() || self.board.tile(h) == Tile::Rock { crash = Crash::Rock; break }
            if let Some(o) = self.who(h).filter(|&o| o != t) { crash = Crash::Body(self.units[o].id); break }
            match self.board.tile(h) {
                Tile::Water if !self.units[t].flies() => { path.push(h); crash = Crash::Water; break }
                Tile::Pit if !self.units[t].flies() => { path.push(h); crash = Crash::Pit; break }
                _ => {}
            }
            path.push(h);
            left -= 1;
            if left == 0 && self.board.tile(h) == Tile::Ice { left = 1 }
        }
        self.land(t, path, crash, SLAM, by, false);
    }
    /// Pulls somebody up to `n` hexes towards a hex. It stops where something is in the way.
    pub(crate) fn pull(&mut self, t: usize, to: Hex, n: i32, by: usize) {
        if !self.units[t].up || self.units[t].firm() { return }
        let mut path = vec![self.units[t].at];
        let mut crash = Crash::Free;
        for _ in 0..n {
            let here = *path.last().unwrap();
            if here.dist(to) <= 1 { break }
            let next = here.near().filter(|h| h.dist(to) < here.dist(to) && self.board.tile(*h) != Tile::Rock && self.who(*h).is_none()).min_by_key(|&h| (h != here.step(here.closest(to)), h));
            let Some(h) = next else { break };
            path.push(h);
            match self.board.tile(h) {
                Tile::Water if !self.units[t].flies() => { crash = Crash::Water; break }
                Tile::Pit if !self.units[t].flies() => { crash = Crash::Pit; break }
                _ => {}
            }
        }
        if path.len() > 1 { self.land(t, path, crash, 0, Some(by), true) }
    }
    fn land(&mut self, t: usize, path: Vec<Hex>, crash: Crash, slam: i32, by: Option<usize>, pulled: bool) {
        let id = self.units[t].id;
        self.units[t].at = *path.last().unwrap();
        self.ev.push(Event::Shove(id, path.clone(), crash, pulled));
        for &h in &path[1..] { if self.board.tile(h).stands() { self.tread(t, h) } }
        match crash {
            Crash::Rock => self.crush(t, slam, by),
            Crash::Body(o) => {
                self.crush(t, slam, by);
                if let Some(o) = self.no(o) { self.hurt(o, slam, Some(Way::Push), by, false, false) }
            }
            // It climbs out at its next turn.
            Crash::Water => self.douse(t),
            Crash::Pit if !self.units[t].up => {}
            Crash::Pit if self.units[t].man() => {
                self.shore(t);
                if self.units[t].hp > 0 { let n = self.units[t].hp; self.hurt(t, n, Some(Way::Push), by, false, false) }
            }
            Crash::Pit => {
                let hp = self.units[t].hp;
                self.units[t].hurt[Way::Push as usize] += hp;
                self.units[t].hp = 0;
                self.fall(t, by);
            }
            Crash::Free => {}
        }
        // What hangs on every push and pull of somebody.
        if let Some(b) = by.filter(|&b| self.units[b].man() && !self.units[t].man()) {
            if self.units[t].up && self.part(b, Body::Boar, Place::Arm) { self.hurt(t, 5, Some(Way::Push), by, false, false) }
            if self.units[t].up && !self.units[t].gift(Gift::Venom) && self.part(b, Body::Toad, Place::Arm) { self.venom(t, VENOM + 1) }
            if self.units[b].has(Body::Boar, Place::Tail) && !self.units[b].pushed { self.units[b].pushed = true; self.fires(b, Perk::Part(Part(Body::Boar, Place::Tail))) }
        }
    }
    fn crush(&mut self, t: usize, slam: i32, by: Option<usize>) {
        self.hurt(t, slam, Some(Way::Push), by, false, false);
    }
    fn douse(&mut self, t: usize) {
        (self.units[t].burning, self.units[t].wet) = (false, true);
    }
    /// Out of the water or the pit, to the nearest free hex.
    fn shore(&mut self, t: usize) {
        let here = self.units[t].at;
        if self.board.tile(here).stands() { return }
        if let Some(h) = Hex::all().filter(|&h| self.free(h)).min_by_key(|&h| (h.dist(here), self.sore(&self.units[t], h), h)) {
            self.units[t].at = h;
            self.ev.push(Event::Leap(self.units[t].id, h));
        }
    }

    // ---- fear
    fn calm(&mut self, i: usize, n: i32) {
        let n = n.min(self.units[i].fear);
        if n <= 0 || !self.units[i].up { return }
        self.units[i].fear -= n;
        self.ev.push(Event::Fear(self.units[i].id, -n));
    }
    fn dread(&mut self, i: usize, n: i32) {
        let f = self.units[i];
        if !f.man() || !f.up || f.risen { return }
        let kept = n.min(f.stub);
        self.units[i].stub -= kept;
        let n = n - kept;
        if n <= 0 { return }
        self.units[i].fear = (f.fear + n).min(TERROR);
        self.ev.push(Event::Fear(f.id, n));
        // Ten in the middle of a guess is only a guess.
        if self.units[i].fear < TERROR || self.luck != Luck::Real { return }
        if f.broken {
            self.units[i].fear = 6;
            if f.hp > 0 {
                self.units[i].hp = 0;
                self.ev.push(Event::Edge(f.id));
            }
        } else if self.chance(if f.nature(Nature::Brave) { 67 } else { 33 }) {
            (self.units[i].risen, self.units[i].fear) = (true, 0);
            self.ev.push(Event::Rises(f.id));
            self.heal(i, 8);
            for m in self.side(true) { if m != i { self.calm(m, 2) } }
        } else {
            (self.units[i].broken, self.units[i].fresh, self.units[i].fear) = (true, true, 6);
            self.ev.push(Event::Breaks(f.id));
        }
    }

    // ---- turns
    pub fn who_acts(&self) -> Option<u32> {
        self.queue.first().map(|s| s.id)
    }
    pub fn next(&self) -> Next {
        if let Some(won) = self.over { return Next::Over(won) }
        let Some(u) = self.who_acts().and_then(|id| self.find(id)) else { return Next::Over(false) };
        if u.man() && !self.lost { Next::You(u.id) } else { Next::Other(u.id) }
    }
    /// Has nobody left on one side: the fight is over.
    fn ends(&mut self) -> bool {
        if self.over.is_none() {
            let (men, pack) = (!self.side(true).is_empty(), !self.side(false).is_empty());
            if men && pack && self.round > NOON {
                for i in self.side(false) {
                    (self.units[i].up, self.units[i].away) = (false, true);
                    self.ev.push(Event::Gone(self.units[i].id));
                }
                return self.ends();
            }
            if !men || !pack {
                self.over = Some(men && !pack);
                (self.again, self.more) = (false, false);
                self.ev.push(Event::Over(men && !pack));
            }
        }
        self.over.is_some()
    }
    fn begin_round(&mut self) {
        self.round += 1;
        self.ev.push(Event::Round(self.round));
        for f in &mut self.fire { *f = f.saturating_sub(1) }
        for u in &mut self.units { u.waited = false }
        if self.round >= DAWN {
            for i in self.side(false) { if self.units[i].role == Role::Plain && self.units[i].runs.is_none() { self.flee(i) } }
        }
        self.wants();
        self.queue = self.order();
        for u in &mut self.units { u.rush = std::mem::take(&mut u.pushed) }
    }
    /// Everybody in the order of a round. Later rounds are as good a guess as you have.
    pub fn order(&self) -> Vec<Slot> {
        let mut all: Vec<&Figure> = self.units.iter().filter(|u| u.up).collect();
        all.sort_by_key(|u| (!u.pushed, -u.speed, !u.man(), u.id));
        let twice = all.iter().filter(|u| u.role == Role::Boss);
        all.iter().map(|u| Slot { id: u.id, second: false }).chain(twice.map(|u| Slot { id: u.id, second: true })).collect()
    }
    /// The turn is over: on to the next one who can act, with everything that happens when its turn begins.
    fn ready(&mut self) {
        loop {
            self.settle();
            if self.ends() { return }
            if self.queue.is_empty() { self.begin_round(); }
            let Slot { id, second } = self.queue[0];
            let Some(i) = self.no(id) else { self.queue.remove(0); continue };
            self.ev.push(Event::Turn(id));
            if self.begin(i, second) { return }
            self.done();
        }
    }
    /// Ends the turn of whoever is first in the queue.
    fn done(&mut self) {
        if let Some(i) = self.queue.first().and_then(|s| self.no(s.id)) {
            let u = &mut self.units[i];
            (u.pinned, u.weak, u.braced) = (false, false, false);
            u.still = u.walked.0 <= 2;
        }
        (self.lost, self.again, self.more) = (false, false, false);
        if !self.queue.is_empty() { self.queue.remove(0); }
    }
    /// Whether a runner is gone when its next turn begins. Not in the round it began to run, and not while something holds it.
    pub fn goes(&self, id: u32) -> bool {
        let next = self.round + !self.queue.iter().any(|s| s.id == id) as i32;
        self.find(id).is_some_and(|u| u.runs.is_some_and(|since| next > since) && !u.pinned && !u.asleep && !u.wet && (u.role == Role::Leaves || u.at.0 == COLS - 1))
    }
    /// The start of a turn. False when it is over already.
    fn begin(&mut self, i: usize, second: bool) -> bool {
        self.units[i].fired = 0;
        self.units[i].walked = (0, false);
        let id = self.units[i].id;
        if second { return !self.units[i].asleep && !self.units[i].wet }
        if self.units[i].waited { return true }
        for u in &mut self.units {
            if u.guard == Some(id) { u.guard = None }
            if u.roar == Some(id) { u.roar = None }
        }
        let u = &mut self.units[i];
        (u.watch, u.braced, u.brace, u.mirror) = (false, u.brace, false, false);
        for r in &mut u.rest { *r = (*r - 1).max(0) }
        u.hexed = (u.hexed - 1).max(0);
        let u = *u;
        if self.goes(id) {
            self.units[i].up = false;
            self.units[i].away = true;
            self.ev.push(Event::Gone(id));
            return false;
        }
        if u.poison > 0 {
            self.units[i].poison -= 1;
            self.hurt(i, u.poison, Some(Way::Poison), None, false, false);
            if !u.man() {
                for m in self.side(true) {
                    if self.part(m, Body::Toad, Place::Tail) { for o in self.side(true) { self.heal(o, 2) } }
                    if self.side(true).iter().any(|&o| self.units[o].rest != [0; 4]) && self.part(m, Body::Toad, Place::Leg) { for o in self.side(true) { self.units[o].rest = [0; 4] } }
                }
            }
        }
        if self.units[i].burning && self.units[i].up {
            self.hurt(i, BURN, Some(Way::Fire), None, false, false);
            let u = &mut self.units[i];
            u.embers -= 1;
            u.burning = u.embers > 0 || self.fire[u.at.idx()] > 0 && !u.flies();
        }
        if !self.units[i].up { return false }
        self.ask();
        if u.is(Quirk::Hums) {
            let near: Vec<usize> = self.beside(u.at).into_iter().filter(|&m| self.units[m].man() && self.units[m].fear > 0).collect();
            if !near.is_empty() { self.fires(i, Perk::Quirk(Quirk::Hums)); for m in near { self.calm(m, 1) } }
        }
        if self.units[i].asleep || self.units[i].wet {
            self.ev.push(Event::Skips(id));
            self.shore(i);
            let u = &mut self.units[i];
            u.nap -= 1;
            (u.wet, u.asleep) = (false, u.asleep && u.nap > 0);
            return false;
        }
        if self.units[i].broken && (std::mem::take(&mut self.units[i].fresh) || self.chance(33)) { self.lost = true }
        true
    }
    /// Plays the turn of whoever acts by itself.
    pub fn step(&mut self) -> Vec<Event> {
        let Next::Other(id) = self.next() else { return vec![] };
        if let Some(i) = self.no(id) {
            if self.units[i].man() { self.nature(i) } else { self.beast(i) }
        }
        self.settle();
        self.done();
        self.ready();
        std::mem::take(&mut self.ev)
    }
    /// What somebody broken does instead of your order.
    fn nature(&mut self, i: usize) {
        let u = self.units[i];
        let Some(n) = u.person().map(|p| p.nature) else { return };
        self.fires(i, Perk::Nature(n));
        let map = self.reach(u.id);
        let spots = || Hex::all().filter_map(|h| map[h.idx()].map(|x| (h, x)));
        match n {
            Nature::Coward => if let Some((h, _)) = spots().min_by_key(|(h, x)| (h.0, x.0, x.1)) { self.go(i, h); },
            Nature::Hothead => {
                let Some(o) = self.units.iter().filter(|o| o.up && o.id != u.id).min_by_key(|o| (o.at.dist(u.at), o.id)).copied() else { return };
                let reach = if u.reach > 1 { u.reach } else { 1 };
                if let Some((h, _)) = spots().min_by_key(|(h, x)| ((h.dist(o.at) - reach).max(0), x.0, x.1)) { self.go(i, h); }
                if self.units[i].up && self.units[i].at.dist(o.at) <= reach && self.board.sees(self.units[i].at, o.at) && let Some(t) = self.no(o.id) {
                    self.ev.push(Event::Cast(u.id, Deed::Skill(u.person().unwrap().skills[0]), o.at));
                    self.strike(i, t, u.lo, u.hi, u.way);
                }
            }
            Nature::Joker => for m in self.side(true) { self.dread(m, 1) },
            Nature::Loyal => {
                let weak = self.side(true).into_iter().filter(|&m| m != i).min_by_key(|&m| self.units[m].hp);
                if let Some(m) = weak && let at = self.units[m].at && let Some((h, _)) = spots().min_by_key(|(h, x)| (h.dist(at), x.0, x.1)) { self.go(i, h); }
            }
            _ => {}
        }
    }

    // ---- your orders
    /// Whether somebody could use a skill from this hex on that one.
    pub(crate) fn can(&self, i: usize, slot: usize, from: Hex, at: Hex) -> bool {
        let u = &self.units[i];
        let Some(&s) = u.person().and_then(|p| p.skills.get(slot)) else { return false };
        if u.rest[slot] > 0 { return false }
        let (least, mut most) = s.reach();
        if most > 0 && from.dist(u.at) <= 1 && u.walked.0 == 0 && u.has(Body::Shell, Place::Eyes) { most += 1 }
        let d = from.dist(at);
        // Everybody but the one who walks stands where it stood.
        let there = self.on(at).filter(|o| o.id != u.id);
        match s.aim() {
            Aim::Me => at == from,
            Aim::Line => d == 1 && at.valid() && self.board.tile(at) != Tile::Rock,
            Aim::Friend => at == from || d <= most && there.is_some_and(|o| o.man()) && self.board.sees(from, at),
            Aim::Foe | Aim::Anybody => {
                let Some(o) = there else { return false };
                if d < least || d > most || !self.board.sees(from, at) || o.man() && s.aim() == Aim::Foe { return false }
                match s {
                    Skill::Tumble => self.behind(from, at, u.id).is_some(),
                    Skill::Heave => !o.firm() && self.shoulder(from, at, u.id).is_some(),
                    Skill::Switch => !o.firm() && !u.firm() && self.board.tile(at).stands(),
                    Skill::Drag | Skill::RopeArrow => s == Skill::RopeArrow || !o.firm(),
                    Skill::Dust => o.role == Role::Plain,
                    _ => true,
                }
            }
        }
    }
    fn clear(&self, h: Hex, id: u32) -> bool {
        self.board.tile(h).stands() && self.on(h).is_none_or(|o| o.id == id)
    }
    /// Where Tumble comes down.
    fn behind(&self, from: Hex, at: Hex, id: u32) -> Option<Hex> {
        Some(at.step(from.closest(at))).filter(|&h| self.clear(h, id))
    }
    /// Where Heave throws somebody: two hexes behind, or one.
    fn shoulder(&self, from: Hex, at: Hex, id: u32) -> Option<Hex> {
        let d = at.closest(from);
        let a = from.step(d);
        [a.step(d), a].into_iter().find(|&h| h.valid() && self.board.tile(h) != Tile::Rock && self.on(h).is_none_or(|o| o.id == id) && h != from)
    }
    /// Every hex a skill can be used on this turn, from somewhere.
    pub fn aims(&self, slot: usize) -> Vec<Hex> {
        let Next::You(id) = self.next() else { return vec![] };
        if self.again { return vec![] }
        let i = self.no(id).unwrap();
        let map = self.reach(id);
        let spots: Vec<Hex> = Hex::all().filter(|h| map[h.idx()].is_some()).collect();
        let Some(&s) = self.units[i].person().and_then(|p| p.skills.get(slot)) else { return vec![] };
        match s.aim() {
            Aim::Me => if self.units[i].rest[slot] == 0 { vec![self.units[i].at] } else { vec![] },
            Aim::Line => { let h = self.units[i].at; h.near().filter(|&a| self.can(i, slot, h, a)).collect() }
            _ => Hex::all().filter(|&a| spots.iter().any(|&h| self.can(i, slot, h, a))).collect(),
        }
    }
    /// The best hex to use a skill from: `near` for whoever fights hand to hand, else as safe and as far as can be.
    pub fn stand(&self, slot: usize, at: Hex, near: Option<Hex>) -> Option<Hex> {
        let Next::You(id) = self.next() else { return None };
        let i = self.no(id)?;
        let u = self.units[i];
        let s = u.person()?.skills[slot];
        if matches!(s.aim(), Aim::Me | Aim::Line) { return Some(u.at) }
        let map = self.reach(id);
        let bite = |h: Hex| self.units.iter().filter(|o| o.up && !o.man() && !o.asleep && o.runs.is_none() && o.at.dist(h) <= if o.pinned { 0 } else { o.steps } + o.reach).count();
        Hex::all().filter(|&h| map[h.idx()].is_some() && self.can(i, slot, h, at)).min_by_key(|&h| {
            let (harm, steps, _) = map[h.idx()].unwrap();
            if s.reach().1 <= 1 { (harm, near.map_or(0, |n| n.dist(h)) as usize, 0, steps, h) } else { (harm, bite(h), -h.dist(at), steps, h) }
        })
    }
    pub fn act(&mut self, a: Act) -> Result<Vec<Event>, &'static str> {
        let Next::You(id) = self.next() else { return Err("Not your turn.") };
        let i = self.no(id).unwrap();
        match a {
            Act::Wait => {
                if self.units[i].waited || self.again { return Err("Only once a round.") }
                self.units[i].waited = true;
                let last = self.queue.iter().position(|s| s.second).unwrap_or(self.queue.len());
                let me = self.queue.remove(0);
                self.queue.insert(last - 1, me);
            }
            Act::Do(to, skill) => {
                if self.reach(id).get(to.idx()).copied().flatten().is_none() || !to.valid() { return Err("Too far.") }
                if let Some((slot, at)) = skill {
                    if self.again { return Err("Only a walk now.") }
                    if slot > 3 { return Err("No such skill.") }
                    if self.units[i].rest[slot] > 0 { return Err("Not ready yet.") }
                    if !self.can(i, slot, to, at) { return Err("Out of reach.") }
                }
                self.again = false;
                self.go(i, to);
                if let Some((slot, at)) = skill && self.units[i].up && self.units[i].at == to { self.cast(i, slot, at) }
                self.settle();
                if self.units[i].up && !self.ends() && (self.more || self.again) {
                    // The same one goes on: with everything, or with a walk and nothing else.
                    if std::mem::take(&mut self.more) { (self.again, self.units[i].walked) = (false, (0, false)) }
                    return Ok(std::mem::take(&mut self.ev));
                }
                self.done();
            }
        }
        self.ready();
        Ok(std::mem::take(&mut self.ev))
    }
    fn cast(&mut self, i: usize, slot: usize, at: Hex) {
        let s = self.units[i].person().unwrap().skills[slot];
        self.units[i].rest[slot] = if s.rest() > 0 { s.rest() + 1 } else { 0 };
        self.attack(i, slot, at);
    }
    /// A skill at a hex, whether it is somebody's turn or a part strikes again.
    fn attack(&mut self, i: usize, slot: usize, at: Hex) {
        use Skill::*;
        let u = self.units[i];
        let (s, me) = (u.person().unwrap().skills[slot], u.at);
        self.ev.push(Event::Cast(u.id, Deed::Skill(s), at));
        let (lo, hi) = s.harm(u.lo, u.hi).unwrap_or_default();
        let way = s.way();
        match s {
            Watch => { self.units[i].watch = true; self.ev.push(Event::Set(u.id, s)) }
            Brace => { self.units[i].brace = true; self.ev.push(Event::Set(u.id, s)) }
            Shield => {
                for m in self.side(true) { if m != i { self.units[m].guard = Some(u.id) } }
                self.ev.push(Event::Set(u.id, s));
            }
            Roar => {
                for e in self.side(false) {
                    if self.units[e].at.dist(me) <= 3 { (self.units[e].roar, self.units[e].weak) = (Some(u.id), true); self.ev.push(Event::Set(self.units[e].id, s)) }
                }
            }
            Stomp => {
                let all: Vec<usize> = self.beside(me).into_iter().filter(|&o| !self.units[o].man()).collect();
                let hit: Vec<usize> = all.into_iter().filter_map(|o| self.strike(i, o, lo, hi, way)).collect();
                self.knock(i, hit, 1);
            }
            Mirror => if let Some(t) = self.who(at) { self.units[t].mirror = true; self.ev.push(Event::Set(self.units[t].id, s)) },
            Blaze => {
                let d = me.closest(at);
                let line: Vec<crate::Hex> = std::iter::successors(Some(at), |h| Some(h.step(d))).take(3).take_while(|&h| h.valid() && self.board.tile(h) != Tile::Rock).collect();
                self.light(&line, 3);
                let mut hit = vec![];
                for h in line {
                    let Some(o) = self.who(h) else { continue };
                    hit.extend(self.strike(i, o, lo, hi, way));
                    if !self.units[o].flies() { self.kindle(o) }
                }
                self.knock(i, hit, 0);
            }
            _ => {
                let Some(t) = self.who(at) else { return };
                match s {
                    Mark => { self.units[t].marked = 3; self.ev.push(Event::Marked(self.id(t))) }
                    Dust => self.sleep(t),
                    Unname => self.forget(t),
                    Hex => {
                        self.units[t].hexed = 2;
                        self.ev.push(Event::Hexed(self.id(t)));
                        self.venom(t, VENOM + 1);
                    }
                    Tumble => {
                        let Some(h) = self.behind(me, at, u.id) else { return };
                        self.leap(i, h);
                        let hit = self.strike(i, t, lo, hi, way);
                        self.knock(i, hit, 0);
                    }
                    Volley => {
                        let all: Vec<usize> = std::iter::once(t).chain(self.beside(at).into_iter().filter(|&o| !self.units[o].man())).collect();
                        let hit: Vec<usize> = all.into_iter().filter_map(|o| self.strike(i, o, lo, hi, way)).collect();
                        self.knock(i, hit, 0);
                    }
                    Moonfire => {
                        let near = self.beside(at);
                        let hit = self.strike(i, t, lo, hi, way);
                        // The sparks are hits like any other, but not for friends.
                        let mut all: Vec<usize> = hit.into_iter().collect();
                        for o in near {
                            if o == i { continue }
                            if self.units[o].man() { self.hurt(o, 2, Some(way), Some(i), false, false) } else { all.extend(self.strike(i, o, 2, 2, way)) }
                        }
                        self.knock(i, all, 0);
                    }
                    Heave => {
                        let Some(h) = self.shoulder(me, at, u.id) else { return };
                        let foe = !self.units[t].man();
                        let crash = match self.board.tile(h) { Tile::Water => Crash::Water, Tile::Pit => Crash::Pit, _ => Crash::Free };
                        self.land(t, vec![at, h], if self.units[t].flies() { Crash::Free } else { crash }, 0, Some(i), false);
                        if foe && self.units[t].up { self.hurt(t, lo, Some(Way::Push), Some(i), false, false) }
                    }
                    Drag => {
                        if !self.units[t].man() { self.strike(i, t, lo, hi, way); }
                        self.pull(t, me, 3, i);
                    }
                    RopeArrow => {
                        let hit = self.strike(i, t, lo, hi, way);
                        self.pull(t, me, 3, i);
                        self.knock(i, hit, 0);
                    }
                    Switch => {
                        (self.units[i].at, self.units[t].at) = (at, me);
                        self.ev.push(Event::Swap(u.id, self.units[t].id));
                        if !self.units[t].man() { self.units[t].pinned = true; self.ev.push(Event::Pinned(self.id(t))) }
                        self.tread(t, me);
                        self.tread(i, at);
                    }
                    _ => {
                        let hit = self.strike(i, t, lo, hi, way);
                        if self.units[t].up {
                            match s {
                                Pin => { self.units[t].pinned = true; self.ev.push(Event::Pinned(self.id(t))) }
                                FireArrow => self.kindle(t),
                                _ => {}
                            }
                        }
                        if s == Frost {
                            let ice: Vec<crate::Hex> = std::iter::once(at).chain(at.near()).filter(|&h| matches!(self.board.tile(h), Tile::Ground | Tile::Water | Tile::Thorn)).collect();
                            for h in &ice { self.board.tiles[h.idx()] = Tile::Ice; self.fire[h.idx()] = 0 }
                            self.ev.push(Event::Freeze(ice));
                        }
                        let push = matches!(s, Hammer | HammerThrow) as i32 + (s == Frost) as i32;
                        self.knock(i, hit, push);
                    }
                }
            }
        }
    }
    fn forget(&mut self, t: usize) {
        let u = &mut self.units[t];
        let Kind::Beast(b) = &mut u.kind else { return };
        if b.gift.is_none() && b.wild.is_none() { return }
        let plain = if b.wild.is_some() { Beast { wild: None, ..*b } } else { Beast { gift: None, ..*b } };
        let (max, hp, role) = (u.max, u.hp, u.role);
        *b = plain;
        let fresh = Figure::of_beast(&plain, role, u.at);
        (u.max, u.lo, u.hi, u.steps, u.speed) = (fresh.max, fresh.lo, fresh.hi, fresh.steps, fresh.speed);
        u.hp = (hp - (max - fresh.max).max(0)).clamp(1, fresh.max);
        self.ev.push(Event::Forgets(u.id));
    }
    /// What has happened to a field out of `guess`.
    pub fn told(&self) -> &[Event] {
        &self.ev
    }
    /// The field after an order, with the lowest and with the highest damage and nothing critical. Nothing if it can't be given.
    pub fn guess(&self, a: Act) -> Option<(Self, Self)> {
        Some((self.after(a, 0)?, self.after(a, 3)?))
    }
    /// The same with every roll so many thirds of the way up.
    pub(crate) fn after(&self, a: Act, thirds: i32) -> Option<Self> {
        let Next::You(id) = self.next() else { return None };
        let i = self.no(id)?;
        let Act::Do(to, skill) = a else { return None };
        let mut f = Self { luck: Luck::Set(thirds), again: false, ..self.clone() };
        f.go(i, to);
        if let Some((slot, at)) = skill && f.units[i].up && f.units[i].at == to { f.cast(i, slot, at) }
        f.settle();
        let more = f.more;
        f.done();
        f.ends();
        f.more = more && f.over.is_none();
        Some(f)
    }
    /// What an order would do. Nothing if it can't be given.
    pub fn foresee(&self, a: Act) -> Option<Sight> {
        let Next::You(id) = self.next() else { return None };
        let i = self.no(id)?;
        let mut s = Sight::default();
        let Act::Do(to, skill) = a else { return Some(s) };
        self.reach(id).get(to.idx()).copied().flatten().filter(|_| to.valid())?;
        if let Some((slot, at)) = skill && (self.again || slot > 3 || !self.can(i, slot, to, at)) { return None }
        // Every roll of a die as it could come out, the lowest first. Only this turn, not what comes after it.
        for k in 0..4 {
            let mut f = Self { luck: Luck::Set(k), ..self.clone() };
            f.go(i, to);
            if k == 0 { s.toll = self.units[i].hp - f.units[i].hp + EMBERS * BURN * (f.units[i].burning && !self.units[i].burning) as i32 }
            if let Some((slot, at)) = skill && f.units[i].up {
                if k == 0 && let Some(o) = self.on(at) && self.units[i].power(slot).is_some() && self.units[i].person()?.skills[slot] != Skill::Heave { s.critical = f.odds(id, o.id).min(100) }
                f.cast(i, slot, at);
                f.settle();
            }
            // Whoever falls and gets up again has still been hurt, so it is read from what happened.
            let mut hp: Vec<(i32, i32)> = self.units.iter().map(|u| (u.hp, 0)).collect();
            for e in &f.ev {
                match *e {
                    Event::Hurt { id, much, left, .. } => { let x = &mut hp[self.units.iter().position(|u| u.id == id)?]; *x = (left, x.1 + if x.0 > 0 { much.min(x.0) } else { much }) }
                    Event::Heal(id, _, left) => hp[self.units.iter().position(|u| u.id == id)?].0 = left,
                    // A coin on the Edge is never certain.
                    Event::Coin(id, _) => if !s.falls.iter().any(|h| h.0 == id) { s.falls.push((id, false)) },
                    _ => {}
                }
            }
            for ((was, now), (_, n)) in self.units.iter().zip(&f.units).zip(hp) {
                match s.harm.iter_mut().find(|h| h.0 == was.id) {
                    Some(h) => (h.1, h.2) = (h.1.min(n), h.2.max(n)),
                    None => if n > 0 { s.harm.push((was.id, if k == 0 { n } else { 0 }, n)) },
                }
                match s.falls.iter_mut().find(|h| h.0 == was.id) {
                    Some(h) => h.1 &= !now.up,
                    None => if was.up && !now.up { s.falls.push((was.id, k == 0)) },
                }
                if k == 3 && was.at != now.at && now.up && was.id != id { s.ends.push((was.id, now.at)) }
                // At half its HP it runs or it changes.
                if k == 0 && now.up && now.hp < was.hp && now.torn() { s.halves.push(was.id) }
            }
        }
        Some(s)
    }
}
#[cfg(test)]
mod tests;
