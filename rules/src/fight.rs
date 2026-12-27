//! One fight, one round at a time: yours in any order, then theirs. Whoever acts walks and then does one thing. Everything that happens is told as events, in order.
use crate::*;
use serde::{Deserialize, Serialize};

/// What stops a beast that was pushed hurts it so much: a wall, a body, thorns. And fire, at the start of its turn.
pub const SLAM: i32 = 12;
/// The same for a person.
pub const SCRAPE: i32 = 3;
/// What Heave and the Boar Fist do.
pub const FIST: i32 = 8;
/// A bite that poisons, a part that poisons.
pub const VENOM: i32 = 2;
pub const BURST: i32 = 4;
/// Somebody who is hurt on the Edge dies so many times in a hundred.
pub const DEATH: i32 = 25;
/// A beast at half its HP runs so many times in a hundred. Otherwise it changes.
pub const FLIGHT: i32 = 67;
pub const CRITICAL: i32 = 10;
pub const TERROR: i32 = 10;
/// Whoever is there breaks. Or rises, so many times in a hundred.
pub const RISES: i32 = 33;
/// Fear of everybody who sees one of yours fall to the Edge or go down.
pub const DREAD: i32 = 3;
/// From this round on whatever can run runs.
pub const DAWN: i32 = 12;
/// After this one nobody is left, not even an Elder.
pub const NOON: i32 = 24;

/// "one time in four", for so many times in a hundred.
pub fn often(of_100: i32) -> String {
    let (n, of) = (1..=10).flat_map(|of| (1..=of).map(move |n| (n, of))).min_by_key(|&(n, of)| ((n * 100 - of_100 * of).abs() / of, of)).unwrap();
    let word = |n: i32| ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"][n as usize - 1];
    format!("{} time{} in {}", word(n), if n == 1 { "" } else { "s" }, word(of))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Person(Person),
    Beast(Beast),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Plain,
    /// The Elder: it acts twice, never runs and nothing moves it.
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
    /// Was asleep until this very order.
    woken: bool,
    /// Fell into the water: loses its next turn, a beast two, and climbs out.
    pub wet: bool,
    pub pinned: bool,
    /// Hits of yours on it since it lies in the water or can't walk.
    stung: u8,
    pub burning: bool,
    /// Hurts so much at its next turn, and 1 less every turn.
    pub poison: i32,
    /// For so many of its turns every hit does 2 more.
    pub hexed: i32,
    // What it has set up.
    pub watch: bool,
    pub brace: bool,
    /// Was braced until now and hits harder this turn.
    pub braced: bool,
    /// Who shouted at it.
    pub roar: Option<u32>,
    /// Whom it wants this round.
    pub want: Option<u32>,
    /// The round it began to run.
    pub runs: Option<i32>,
    // What has happened already.
    pub asked: bool,
    /// Turns it still sleeps and burns.
    nap: i32,
    embers: i32,
    beat: bool,
    fresh: bool,
    stub: i32,
    coin: bool,
    cap: bool,
    dodge: bool,
    /// It walked two hexes at most in its last turn.
    pub(crate) still: bool,
    /// Bites for half in its next turn.
    pub weak: bool,
    /// Has hit somebody in this fight.
    struck: bool,
    /// Hexes walked this turn, and whether in one line.
    walked: (i32, bool),
    /// Has pushed somebody, so it hits harder next round.
    pushed: bool,
    rush: bool,
    pub hurt_by: Option<u32>,
    /// And what hurt it last.
    pub hit: Option<Way>,
    /// What has fired this turn, by number of the part.
    fired: u64,
    /// HP lost to people and to its own kind here, by way.
    pub hurt: [i32; 6],
    /// What it did here that may become a mark, a bit for each.
    pub earned: u8,
}
impl Figure {
    pub fn of_person(p: &Person, at: Hex) -> Self {
        let (_, lo, hi, steps, reach) = p.class.base();
        let steps = (steps + p.has(Part(Body::Moth, Place::Back)) as i32 - p.has(Part(Body::Newt, Place::Tail)) as i32 + (p.nature == Nature::Coward) as i32 - p.is(Quirk::WeakLungs) as i32).max(1);
        Self {
            hp: p.hp, max: p.max_hp(), lo, hi, steps, reach, way: p.class.skills()[0].way(), fear: p.fear, broken: p.broken,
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
            asleep: false, woken: false, wet: false, nap: 0, embers: 0, pinned: false, stung: 0, burning: false, poison: 0, hexed: 0, watch: false, brace: false, braced: false, roar: None, want: None, runs: None,
            asked: false, beat: false, fresh: false, stub: 0, coin: false, cap: false, dodge: false, still: true, weak: false, struck: false, walked: (0, false), pushed: false, rush: false, hurt_by: None, hit: None, fired: 0, hurt: [0; 6], earned: 0,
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
    /// Asleep, pinned or in the water. Every hit of yours on a beast like that is critical, wings don't help it, and it can be moved.
    pub fn held(&self) -> bool {
        self.asleep || self.pinned || self.wet
    }
    /// Nothing moves it.
    pub fn firm(&self) -> bool {
        self.role == Role::Boss || self.brace || self.gift(Gift::Wings) && !self.held() || self.has(Body::Shell, Place::Leg)
    }
    pub fn flies(&self) -> bool {
        self.gift(Gift::Wings) && !self.held() || self.has(Body::Moth, Place::Back)
    }
    /// What a wall, a body, thorns or fire do to it.
    pub fn bruise(&self) -> i32 {
        if self.man() { SCRAPE } else { SLAM }
    }
    /// Old ones and Moonmad ones never run.
    fn stays(&self) -> bool {
        self.beast().is_some_and(|b| b.stage() == 2) || self.wild(Wild::Moonmad)
    }
    /// A beast hurt so much that it runs or changes now.
    pub(crate) fn torn(&self) -> bool {
        let half = !self.asked && self.hp * 2 <= self.max && (!self.stays() || self.beast().is_some_and(|b| b.wild.is_none()));
        !self.man() && self.role == Role::Plain && self.runs.is_none() && (half || self.wild(Wild::Golden) && self.hp < self.max)
    }
    /// The damage of a skill in its hands.
    pub fn power(&self, slot: usize) -> Option<(i32, i32)> {
        self.person()?.skills[slot]?.harm(self.lo, self.hi)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Act {
    /// Walk there (or stay) and use a skill of this slot on a hex, or none.
    Do(Hex, Option<(usize, Hex)>),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    /// Before the first round: `place` yours, then `open`.
    Place,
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
    /// Through the air: Pounce, a flutter.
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
    /// One of yours is out of this fight.
    Down(u32),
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
    Hexed(u32),
    /// Something with a name has just happened, and who did it. It comes every time, not only the first in a fight.
    Ruse(Ruse, u32),
    /// Thorns grow here.
    Stake(Hex),
    /// Something it set up on somebody: Watch, Brace, Roar.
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
/// What a beast does with its turn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Does {
    /// Goes for `on` and hits all of these, whoever stands in the way first. `most`: the most it does to the first of them without a critical hit.
    Hits { on: u32, hits: Vec<u32>, deed: Deed, from: Hex, most: i32 },
    /// Only walks.
    Comes,
    /// Loses its turn, or falls before it has one.
    Skips,
    /// Fire or poison finishes it before its turn: nobody has to hit it.
    Falls,
    Runs,
    /// At half its HP: it runs or changes, nobody knows which.
    Half,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sign {
    pub id: u32,
    /// The first to act is 1. An Elder has two signs.
    pub order: u8,
    pub does: Does,
    /// Whom it throws into a pit, one of yours or of its own.
    pub pit: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Luck {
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
    /// Hexes you may still turn into thorns before it begins.
    pub stakes: u8,
    /// The turn belongs to a nature.
    pub(crate) lost: bool,
    /// Has killed and may walk once more.
    pub again: bool,
    /// Has killed and may do everything once more.
    pub more: bool,
    /// Wild things seen this winter, a bit each.
    pub seen: u16,
    /// Nobody of yours goes down and no critical hits on people: the first fight ever.
    pub gentle: bool,
    pub over: Option<bool>,
    /// Every named thing that happened, each time, and who did it.
    pub ruses: Vec<(Ruse, u32)>,
    /// Who of yours went down last.
    pub last: Option<u32>,
    pub(crate) dice: Dice,
    pub(crate) luck: Luck,
    #[serde(skip)]
    pub(crate) ev: Vec<Event>,
    #[serde(skip)]
    pub(crate) slain: Vec<(u32, Option<u32>, Option<Way>)>,
}
pub struct Cast {
    pub board: Board,
    pub party: Vec<Person>,
    pub pack: Vec<Beast>,
    /// The Elder among them.
    pub elder: Option<u32>,
    pub stakes: u8,
    /// HP that every beast has more.
    pub extra: i32,
    pub seen: u16,
    pub gentle: bool,
    /// People who sleep through their first turn.
    pub drowsy: Vec<u32>,
}

impl Fight {
    /// Sets everybody up. You may still change where yours stand, and then `open` begins the first round.
    pub fn new(c: Cast, dice: &mut Dice) -> (Self, Vec<Event>) {
        let mut f = Self {
            fire: vec![0; CELLS], board: c.board, units: vec![], round: 0, queue: vec![], stakes: c.stakes, lost: false, again: false, more: false, seen: c.seen, gentle: c.gentle, over: None, ruses: vec![], last: None,
            dice: Dice(dice.draw()), luck: Luck::Real, ev: vec![], slain: vec![],
        };
        for p in c.party.iter().filter(|p| !p.dead) {
            let front = p.class == Class::Warden;
            let cols = if p.is(Quirk::Sleepwalker) { YOURS..YOURS + 1 } else if front { 2..4 } else { 1..3 };
            let mut all: Vec<Hex> = Hex::all().filter(|&h| cols.contains(&h.0) && f.free(h) && f.board.tile(h) != Tile::Thorn).collect();
            if all.is_empty() { all = Hex::all().filter(|&h| h.0 < THEIRS && f.free(h)).collect() }
            let at = all.into_iter().min_by_key(|h| ((h.1 - ROWS / 2).abs() * 2 + if front { -2 * h.0 } else { h.0 }, *h)).unwrap_or(Hex(0, 0));
            f.units.push(Figure { asleep: c.drowsy.contains(&p.id), nap: 1, ..Figure::of_person(p, at) });
        }
        for b in &c.pack {
            let role = if c.elder == Some(b.id) { Role::Boss } else { Role::Plain };
            let mut all: Vec<Hex> = Hex::all().filter(|&h| h.0 >= THEIRS && f.free(h) && f.board.tile(h) != Tile::Thorn).collect();
            if all.is_empty() { all = Hex::all().filter(|&h| h.0 > YOURS && f.free(h)).collect() }
            f.dice.shuffle(&mut all);
            let back = b.body.base().5 > 1;
            // Nobody stands straight behind somebody else, or you couldn't tell them apart.
            let behind = |h: &Hex| f.units.iter().filter(|u| !u.man() && u.at.1 != h.1 && u.at.dist(*h) == 1).count() as i32;
            let at = all.iter().enumerate().min_by_key(|(i, h)| if back { -h.0 } else { h.0 } * 3 + *i as i32 % 5 + 6 * behind(h)).map_or(Hex(COLS - 1, ROWS / 2), |x| *x.1);
            let mut u = Figure::of_beast(b, role, at);
            (u.max, u.hp) = (u.max + c.extra, u.hp + c.extra);
            f.units.push(u);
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
        f.wants();
        let ev = std::mem::take(&mut f.ev);
        (f, ev)
    }

    /// Nobody is about to hit its own kind yet, but on three hexes or more one of yours would make a charge do so, and over some way: beside each other nobody would see it.
    pub(crate) fn turns(&self) -> bool {
        let kin = |f: &Self| f.signs().iter().filter_map(|n| match &n.does { Does::Hits { hits, deed, .. } if hits[0] < FOLK => Some((*deed, f.find(n.id)?.at.dist(f.find(hits[0])?.at))), _ => None }).collect::<Vec<_>>();
        let after = |id: u32, h: Hex| { let mut f = self.clone(); f.place(id, h) && kin(&f).iter().any(|k| k.0 == Deed::Trick(Trick::Charge) && k.1 > 1) };
        kin(self).is_empty() && self.side(true).into_iter().map(|i| self.units[i].id).flat_map(|id| Hex::all().filter(|h| h.0 < YOURS).map(move |h| (id, h))).filter(|&(id, h)| after(id, h)).nth(2).is_some()
    }

    // ---- before the first round
    /// Puts one of yours on a hex of the columns on the left that are `YOURS`. Whoever of yours stands there takes the old place.
    pub fn place(&mut self, id: u32, to: Hex) -> bool {
        let Some(i) = self.no(id).filter(|&i| self.next() == Next::Place && self.units[i].man() && !self.units[i].is(Quirk::Sleepwalker)) else { return false };
        if !to.valid() || to.0 >= YOURS || !self.board.tile(to).stands() { return false }
        if let Some(o) = self.who(to) {
            if !self.units[o].man() || self.units[o].is(Quirk::Sleepwalker) { return false }
            self.units[o].at = self.units[i].at;
        }
        self.units[i].at = to;
        self.wants();
        true
    }
    /// Thorns can be put on this hex now: free ground on your side of the beasts.
    pub fn stakes(&self, at: Hex) -> bool {
        self.next() == Next::Place && self.stakes > 0 && at.valid() && at.0 < THEIRS && self.board.tile(at) == Tile::Ground && self.who(at).is_none()
    }
    pub fn stake(&mut self, at: Hex) -> bool {
        if !self.stakes(at) { return false }
        self.board.tiles[at.idx()] = Tile::Thorn;
        self.stakes -= 1;
        self.ev.push(Event::Stake(at));
        true
    }
    pub fn open(&mut self) -> Vec<Event> {
        if self.next() == Next::Place { self.ready() }
        std::mem::take(&mut self.ev)
    }

    /// The first round as it begins if nothing is left to chance, for whoever tries places out.
    pub(crate) fn quiet(&mut self) {
        self.luck = Luck::Set(2);
        self.ready();
        self.ev.clear();
    }
    // ---- who is where
    pub fn find(&self, id: u32) -> Option<&Figure> {
        self.units.iter().find(|u| u.id == id)
    }
    pub(crate) fn no(&self, id: u32) -> Option<usize> {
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
    pub(crate) fn beside(&self, h: Hex) -> Vec<usize> {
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
    /// Something with a name has happened, and this one did it.
    pub(crate) fn ruse(&mut self, r: Ruse, by: u32) {
        self.ev.push(Event::Ruse(r, by));
        self.ruses.push((r, by));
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
        u.bruise() * ((self.board.tile(h) == Tile::Thorn) as i32 + fire as i32)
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
        (0..self.units.len()).find(|&w| { let o = &self.units[w]; o.up && o.watch && o.at.dist(h) <= 6 && self.board.sees(o.at, h) })
    }
    /// Shoots whoever came near. False: its turn is over. Only a swift one goes on.
    fn shot(&mut self, i: usize, by: Option<usize>) -> bool {
        let Some(w) = by.filter(|_| self.units[i].up) else { return self.units[i].up };
        self.fires(w, Perk::Skill(Skill::Watch));
        if let Some((lo, hi)) = Skill::Watch.harm(self.units[w].lo, self.units[w].hi) {
            let hit = self.strike(w, i, lo, hi, Way::Arrow);
            self.knock(w, hit, 0);
        }
        self.units[w].watch = false;
        let on = self.units[i].up && self.units[i].gift(Gift::Swift);
        self.settle();
        on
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
        if let Some((k, _)) = near.filter(|_| !u.gift(Gift::Swift)) { path.truncate(k + 1) }
        let line = (0..6).any(|d| path.windows(2).all(|w| w[0].step(d) == w[1]));
        self.units[i].walked = (path.len() as i32 - 1, line);
        self.units[i].at = *path.last().unwrap();
        self.ev.push(Event::Walk(u.id, path.clone()));
        if self.units[i].has(Body::Newt, Place::Leg) {
            let near: Vec<usize> = self.side(false).into_iter().filter(|&o| !self.units[o].burning && !self.units[o].gift(Gift::Ember) && path[1..].iter().any(|h| h.dist(self.units[o].at) == 1)).collect();
            if !near.is_empty() { self.fires(i, Perk::Part(Part(Body::Newt, Place::Leg))) }
            for o in near { self.kindle(o) }
        }
        for &h in &path[1..] { self.tread(i, h) }
        self.shot(i, near.map(|n| n.1))
    }
    /// What the ground does to somebody who steps or is pushed on it.
    pub(crate) fn tread(&mut self, i: usize, h: Hex) {
        let u = self.units[i];
        if u.flies() || !u.up { return }
        if self.fire[h.idx()] > 0 { self.kindle(i) }
        if self.board.tile(h) == Tile::Thorn { self.hurt(i, u.bruise(), Some(Way::Push), None, false, false) }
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
        u.embers = 1 + (longer && !u.man()) as i32;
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
        if !u.up || u.asleep { return }
        if u.is(Quirk::LightSleeper) { return self.fires(i, Perk::Quirk(Quirk::LightSleeper)) }
        self.units[i].asleep = true;
        // People and Elders wake up sooner.
        self.units[i].nap = if self.units[i].man() || self.units[i].role == Role::Boss { 1 } else { 2 };
        self.ev.push(Event::Asleep(self.units[i].id));
    }

    // ---- hitting
    /// How many times in a hundred a hit of `s` on `t` is critical.
    pub fn odds(&self, s: u32, t: u32) -> i32 {
        let (Some(a), Some(b)) = (self.find(s), self.find(t)) else { return 0 };
        // Beasts don't look where they hit each other.
        if !a.man() && !b.man() || a.man() && !b.man() && (b.held() || a.watch) || a.has(Body::Toad, Place::Eyes) && b.poison > 0 || a.has(Body::Fox, Place::Head) && !a.struck { return 100 }
        if b.man() && self.gentle { 0 } else { CRITICAL }
    }
    /// One hit of `s` on `t`, with everything that hangs on it, and who took it in the end. Kills are settled by whoever calls.
    pub(crate) fn strike(&mut self, s: usize, t: usize, lo: i32, hi: i32, way: Way) -> Option<usize> {
        use Body::*;
        use Place::*;
        if !self.units[t].up || !self.units[s].up { return None }
        let (mut t, mut half, mut cap) = (t, false, false);
        let foes = self.units[s].man() != self.units[t].man();
        if self.units[t].edge() && foes && let Some(&l) = self.beside(self.units[t].at).iter().find(|&&l| self.units[l].nature(Nature::Loyal) && !self.units[l].edge()) {
            self.fires(l, Perk::Nature(Nature::Loyal));
            t = l;
        }
        let near = self.units[s].at.dist(self.units[t].at) == 1;
        let way = if self.units[s].man() || self.units[t].man() { way } else { Way::Kin };
        // What stops it altogether.
        if foes {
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
        let mut n = self.roll(lo, hi);
        let (a, b) = (self.units[s], self.units[t]);
        let down = a.man() && self.units.iter().any(|o| o.man() && o.id != a.id && (!o.up || o.hp <= 0));
        // What is added, and the names of what adds it.
        let more = [
            (a.risen, 2, None),
            (b.hexed > 0, 2, None),
            (a.braced, 3, None),
            (a.is(Quirk::OtherHalf) && down, 3, Some(Perk::Quirk(Quirk::OtherHalf))),
            (a.nature(Nature::Hothead) && near, 1, None),
            (b.is(Quirk::TooTall) && way == Way::Arrow, 1, None),
            (a.has(Fox, Eyes) && a.hp * 2 < a.max, 3, Some(Perk::Part(Part(Fox, Eyes)))),
            (a.has(Boar, Eyes) && a.hurt_by == Some(b.id), 4, Some(Perk::Part(Part(Boar, Eyes)))),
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
        // A critical hit: twice as hard on people, three times on beasts.
        let mut hard = if b.man() { 2 } else { 3 };
        if b.burning && a.man() && let Some(m) = self.side(true).into_iter().find(|&m| self.units[m].has(Newt, Eyes)) { n *= 2; self.fires(m, Perk::Part(Part(Newt, Eyes))) }
        if b.held() && a.man() && foes && let Some(m) = self.side(true).into_iter().find(|&m| self.units[m].has(Moth, Tail)) { hard = 4; self.fires(m, Perk::Part(Part(Moth, Tail))) }
        half |= a.weak || b.brace || match way {
            Way::Arrow => b.gift(Gift::Swift),
            Way::Blow => b.gift(Gift::Shell),
            Way::Fire => b.gift(Gift::Ember),
            Way::Kin => b.gift(Gift::Tusks),
            _ => false,
        };
        if crit { n *= hard }
        if half { n = (n + 1) / 2 }
        if cap { n = 1 }
        self.hurt(t, n, Some(way), Some(s), crit, half);
        if a.man() && foes && b.held() {
            self.units[t].stung += !b.asleep as u8;
            if b.wet { self.ruse(Ruse::Undertow, a.id) } else if b.pinned && b.stung > 0 && 2 * self.units[t].hp <= b.max { self.ruse(Ruse::SittingDuck, a.id) }
        }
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
        let way = if !f.man() && by.is_some_and(|b| !self.units[b].man()) { Some(Way::Kin) } else { way };
        if let (false, Some(w)) = (f.man(), way) { self.units[t].hurt[w as usize] += n.min(f.hp) }
        if by.is_some() { self.units[t].hurt_by = by.map(|b| self.units[b].id) }
        self.units[t].hit = way.or(f.hit);
        let left = (f.hp - n).max(0);
        self.units[t].hp = left;
        self.ev.push(Event::Hurt { id: f.id, by: by.map(|b| self.units[b].id), much: n, left, crit, half, way });
        if std::mem::take(&mut self.units[t].asleep) {
            self.units[t].woken = true;
            self.ev.push(Event::Wakes(f.id));
        }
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
                    return self.fall(t, by, way);
                }
                self.ev.push(Event::Coin(f.id, true));
            } else if left == 0 {
                self.ev.push(Event::Edge(f.id));
                for m in self.side(true) { self.dread(m, DREAD) }
            }
            return;
        }
        if left == 0 {
            if f.wild(Wild::TwoHearted) && !f.beat {
                self.units[t].beat = true;
                self.units[t].hp = f.max / 2;
                return self.ev.push(Event::Up(f.id));
            }
            self.fall(t, by, way);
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
        // The way to the border is long, and who gets away is what the wood learns from.
        self.units[t].steps += 1;
        self.ev.push(Event::Runs(self.units[t].id));
    }
    fn fall(&mut self, t: usize, by: Option<usize>, way: Option<Way>) {
        let f = self.units[t];
        self.units[t].up = false;
        self.ev.push(if f.man() { Event::Down(f.id) } else { Event::Die(f.id) });
        self.slain.push((f.id, by.map(|b| self.units[b].id), way));
        if f.burning && !f.man() && let Some(m) = self.side(true).into_iter().find(|&m| self.units[m].has(Body::Newt, Place::Arm)) {
            let next = self.side(false);
            if !next.is_empty() { self.fires(m, Perk::Part(Part(Body::Newt, Place::Arm))) }
            for o in next { self.kindle(o); self.hurt(o, 2 * BURST, Some(Way::Fire), Some(m), false, false) }
        }
        if f.man() {
            self.last = Some(f.id);
            if let Some(b) = by && let Kind::Beast(b) = &mut self.units[b].kind { b.killed = f.person().map(|p| p.name) }
            for m in self.side(true) { self.dread(m, DREAD) }
        }
    }
    /// What the kills of a turn set off. A kill made here can set off more, but every part only once a turn.
    pub(crate) fn settle(&mut self) {
        for u in &mut self.units { u.woken = false }
        while let Some((dead, by, way)) = self.slain.pop() {
            let Some(s) = by.and_then(|b| self.no(b)).filter(|&s| self.units[s].man()) else { continue };
            let Some(d) = self.find(dead).filter(|d| !d.man()) else { continue };
            self.units[s].earned |= ((way == Some(Way::Push)) as u8) << Quirk::BigHands as u8 | (d.runs.is_some() as u8) << Quirk::Poacher as u8;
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
    /// Pushes somebody `n` hexes, further with the right hands. Whoever stands in the way is pushed on by one, and so on down the row.
    fn push(&mut self, t: usize, dir: usize, n: i32, by: Option<usize>) {
        if !self.units[t].up || self.units[t].firm() || n <= 0 { return }
        let mut left = n;
        if let Some(b) = by {
            if self.units[b].is(Quirk::BigHands) { self.fires(b, Perk::Quirk(Quirk::BigHands)); left += 1 }
        }
        let mut row = vec![t];
        loop {
            let t = *row.last().unwrap();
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
            // Whoever was run into has been hurt by that already.
            self.land(t, path, crash, row.len() == 1, by, false);
            let Crash::Body(o) = crash else { break };
            let Some(o) = self.no(o) else { break };
            row.push(o);
            let n = self.units[o].bruise();
            self.hurt(o, n, Some(Way::Push), by, false, false);
            if !self.units[o].up || self.units[o].firm() || row.len() > 6 { break }
            left = 1;
        }
        let beasts = row.iter().filter(|&&o| !self.units[o].man()).count();
        let last = self.units[*row.last().unwrap()];
        if let Some(b) = by.filter(|&b| self.units[b].man()) && (beasts > 2 || beasts == 2 && !last.up && !last.man()) { self.ruse(Ruse::Domino, self.units[b].id) }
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
        if path.len() > 1 { self.land(t, path, crash, false, Some(by), true) }
    }
    /// Where a push, a pull or a throw ends. `slam`: what stops it hurts.
    fn land(&mut self, t: usize, path: Vec<Hex>, crash: Crash, slam: bool, by: Option<usize>, pulled: bool) {
        let was = self.units[t];
        self.units[t].at = *path.last().unwrap();
        self.ev.push(Event::Shove(was.id, path.clone(), crash, pulled));
        if let Some(b) = by { self.named(b, &was, &path[1..], crash) }
        for &h in &path[1..] { if self.board.tile(h).stands() { self.tread(t, h) } }
        match crash {
            Crash::Rock | Crash::Body(_) => if slam { self.hurt(t, was.bruise(), Some(Way::Push), by, false, false) },
            // It climbs out after a turn, a beast after two.
            Crash::Water => { self.douse(t); self.hurt(t, was.bruise(), Some(Way::Push), by, false, false) }
            Crash::Pit if !self.units[t].up => {}
            Crash::Pit if self.units[t].man() => {
                self.shore(t);
                if self.units[t].hp > 0 { let n = self.units[t].hp; self.hurt(t, n, Some(Way::Push), by, false, false) }
            }
            Crash::Pit => {
                let hp = self.units[t].hp;
                let way = if by.is_some_and(|b| !self.units[b].man()) { Way::Kin } else { Way::Push };
                self.units[t].hurt[way as usize] += hp;
                self.units[t].hp = 0;
                self.fall(t, by, Some(way));
            }
            Crash::Free => {}
        }
        // What hangs on every push and pull of somebody.
        if let Some(b) = by.filter(|&b| self.units[b].man() && !self.units[t].man()) {
            if self.units[t].up && self.part(b, Body::Boar, Place::Arm) { self.hurt(t, FIST, Some(Way::Push), by, false, false) }
            if self.units[t].up && !self.units[t].gift(Gift::Venom) && self.part(b, Body::Toad, Place::Arm) { self.venom(t, VENOM + 1) }
            if self.units[b].has(Body::Boar, Place::Tail) && !self.units[b].pushed { self.units[b].pushed = true; self.fires(b, Perk::Part(Part(Body::Boar, Place::Tail))) }
        }
    }
    /// Whether moving a beast over these hexes has a name.
    fn named(&mut self, by: usize, was: &Figure, over: &[Hex], crash: Crash) {
        if was.man() || !self.units[by].man() { return }
        let by = self.units[by].id;
        let hot = !was.flies() && !was.gift(Gift::Ember) && over.iter().any(|h| self.fire[h.idx()] > 0);
        if crash == Crash::Pit { self.ruse(Ruse::Landslide, by) }
        if hot { self.ruse(Ruse::Pyre, by) }
        if (was.asleep || was.woken) && matches!(crash, Crash::Water | Crash::Pit) { self.ruse(Ruse::Sleepwalk, by) }
    }
    fn douse(&mut self, t: usize) {
        let u = &mut self.units[t];
        (u.burning, u.wet, u.nap) = (false, true, u.nap.max(if u.man() { 1 } else { 2 }));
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
        } else if self.chance(if f.nature(Nature::Brave) { 2 * RISES + 1 } else { RISES }) {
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
        if self.round == 0 { return Next::Place }
        let Some(u) = self.who_acts().and_then(|id| self.find(id)) else { return Next::Over(false) };
        if u.man() && !self.lost { Next::You(u.id) } else { Next::Other(u.id) }
    }
    /// Has nobody left on one side: the fight is over.
    pub(crate) fn ends(&mut self) -> bool {
        if self.over.is_none() {
            let (men, pack) = (!self.side(true).is_empty(), !self.side(false).is_empty());
            if men && pack && self.round > NOON {
                self.vanish();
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
    /// All beasts that are left get away.
    fn vanish(&mut self) {
        for i in self.side(false) {
            (self.units[i].up, self.units[i].away) = (false, true);
            self.ev.push(Event::Gone(self.units[i].id));
        }
    }
    /// Every beast that is left only wants to get away.
    pub fn routed(&self) -> bool {
        let left = self.side(false);
        !left.is_empty() && left.into_iter().all(|i| self.units[i].runs.is_some())
    }
    /// You let them run: the fight is won, and they are gone with their parts.
    pub fn release(&mut self) -> Vec<Event> {
        if self.routed() && matches!(self.next(), Next::You(_)) {
            self.vanish();
            self.ends();
        }
        std::mem::take(&mut self.ev)
    }
    /// The fight is won and there is nothing left to do: every beast is gone as soon as its turn begins, and no order of yours gets to one before. In doubt it goes on.
    fn idle(&self) -> bool {
        let left = self.side(false);
        if left.iter().any(|&i| !self.goes(self.units[i].id)) { return false }
        let hands: Vec<usize> = self.hands().into_iter().filter_map(|id| self.no(id)).collect();
        !hands.iter().any(|&i| {
            let u = &self.units[i];
            // Also hexes where a friend still stands.
            let map = self.ways(u);
            u.person().unwrap().skills.into_iter().enumerate().filter(|s| u.rest[s.0] == 0).filter_map(|(k, s)| Some((k, s?))).any(|(k, s)| {
                // Whoever can move a friend could bring them near enough.
                hands.len() > 1 && s.aim() == Aim::Anybody || !self.again && left.iter().any(|&t| {
                    let at = self.units[t].at;
                    Hex::all().filter(|h| map[h.idx()].is_some()).any(|h| match s.aim() {
                        Aim::Me => s == Skill::Stomp && h.dist(at) == 1,
                        Aim::Line => h.dist(at) <= 3 && h.ray(at).is_some(),
                        _ => self.can(i, k, h, at),
                    })
                })
            })
        })
    }
    fn begin_round(&mut self) {
        self.round += 1;
        self.ev.push(Event::Round(self.round));
        for f in &mut self.fire { *f = f.saturating_sub(1) }
        if self.round >= DAWN {
            for i in self.side(false) { if self.units[i].role == Role::Plain && self.units[i].runs.is_none() { self.flee(i) } }
        }
        self.queue = self.order();
        for u in &mut self.units { u.rush = std::mem::take(&mut u.pushed) }
        // The turns of all of yours begin at once. Whoever is asleep or beside themselves is through with it.
        for s in self.queue.clone() {
            let Some(i) = self.no(s.id).filter(|&i| self.units[i].man()) else { continue };
            self.ev.push(Event::Turn(s.id));
            let fit = self.begin(i, false);
            if fit && !self.lost { continue }
            if fit { self.nature(i); self.settle() }
            self.lost = false;
            self.units[i].still = self.units[i].walked.0 <= 2;
            self.queue.retain(|q| q.id != s.id);
        }
        self.wants();
    }
    /// Everybody in the order of a round. Later rounds are as good a guess as you have.
    pub fn order(&self) -> Vec<Slot> {
        let mut all: Vec<&Figure> = self.units.iter().filter(|u| u.up).collect();
        all.sort_by_key(|u| (!u.man(), -u.speed, u.id));
        let twice = all.iter().filter(|u| u.role == Role::Boss);
        all.iter().map(|u| Slot { id: u.id, second: false }).chain(twice.map(|u| Slot { id: u.id, second: true })).collect()
    }
    /// The turn is over: on to the next one who can act, with everything that happens when its turn begins.
    fn ready(&mut self) {
        loop {
            self.settle();
            if self.ends() { return }
            if self.queue.is_empty() { self.begin_round(); continue }
            let Slot { id, second } = self.queue[0];
            let Some(i) = self.no(id) else { self.queue.remove(0); continue };
            if self.units[i].man() {
                if self.luck != Luck::Real || !self.idle() { return }
                self.vanish();
                continue;
            }
            self.ev.push(Event::Turn(id));
            if self.begin(i, second) { return }
            self.done();
        }
    }
    /// Whoever of yours can still act this round.
    pub fn hands(&self) -> Vec<u32> {
        let Next::You(id) = self.next() else { return vec![] };
        if self.again || self.more { return vec![id] }
        self.queue.iter().map(|s| s.id).filter(|&id| self.find(id).is_some_and(|u| u.man() && u.up)).collect()
    }
    /// This one of yours acts next.
    pub fn pick(&mut self, id: u32) -> bool {
        if !self.hands().contains(&id) { return false }
        let k = self.queue.iter().position(|s| s.id == id).unwrap();
        let s = self.queue.remove(k);
        self.queue.insert(0, s);
        true
    }
    /// Ends the turn of whoever is first in the queue.
    pub(crate) fn done(&mut self) {
        if let Some(i) = self.queue.first().and_then(|s| self.no(s.id)) {
            let u = &mut self.units[i];
            (u.pinned, u.weak, u.braced, u.stung) = (false, false, false, 0);
            u.still = u.walked.0 <= 2;
        }
        (self.lost, self.again, self.more) = (false, false, false);
        if !self.queue.is_empty() { self.queue.remove(0); }
    }
    /// Whether a runner is gone when its next turn begins. Not in the round it began to run, and not while something holds it.
    pub fn goes(&self, id: u32) -> bool {
        let next = self.round + !self.queue.iter().any(|s| s.id == id) as i32;
        self.find(id).is_some_and(|u| u.runs.is_some_and(|since| next > since) && !u.pinned && !u.asleep && !u.wet && u.at.0 == COLS - 1)
    }
    /// The start of a turn. False when it is over already.
    pub(crate) fn begin(&mut self, i: usize, second: bool) -> bool {
        self.units[i].fired = 0;
        self.units[i].walked = (0, false);
        let id = self.units[i].id;
        if second { return !self.units[i].asleep && !self.units[i].wet }
        for u in &mut self.units { if u.roar == Some(id) { u.roar = None } }
        let u = &mut self.units[i];
        (u.watch, u.braced, u.brace) = (false, u.brace, false);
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
            self.hurt(i, u.bruise(), Some(Way::Fire), None, false, false);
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
            let u = &mut self.units[i];
            u.nap -= 1;
            (u.wet, u.asleep) = (u.wet && u.nap > 0, u.asleep && u.nap > 0);
            if !u.wet { self.shore(i) }
            return false;
        }
        if self.units[i].broken && (std::mem::take(&mut self.units[i].fresh) || self.chance(33)) { self.lost = true }
        true
    }
    /// Plays the turn of whoever acts by itself.
    pub fn step(&mut self) -> Vec<Event> {
        let Next::Other(id) = self.next() else { return vec![] };
        if let Some(i) = self.no(id) { self.beast(i); }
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
                    self.ev.push(Event::Cast(u.id, Deed::Skill(u.person().unwrap().class.skills()[0]), o.at));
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
        let Some(s) = u.person().and_then(|p| p.skills.get(slot).copied().flatten()) else { return false };
        if u.rest[slot] > 0 { return false }
        let (least, mut most) = s.reach();
        if most > 0 && from.dist(u.at) <= 1 && u.walked.0 == 0 && u.has(Body::Shell, Place::Eyes) { most += 1 }
        let d = from.dist(at);
        // Everybody but the one who walks stands where it stood.
        let there = self.on(at).filter(|o| o.id != u.id);
        match s.aim() {
            Aim::Me => at == from,
            Aim::Line => d == 1 && at.valid() && self.board.tile(at) != Tile::Rock,
            Aim::Foe | Aim::Anybody => {
                let Some(o) = there else { return false };
                if d < least || d > most || !self.board.sees(from, at) || o.man() && s.aim() == Aim::Foe { return false }
                match s {
                    Skill::Heave => !o.firm() && self.shoulder(from, at, u.id).is_some(),
                    Skill::Switch => !o.firm() && !u.firm() && self.board.tile(at).stands(),
                    Skill::Drag => !o.firm(),
                    _ => true,
                }
            }
        }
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
        let Some(s) = self.units[i].person().and_then(|p| p.skills.get(slot).copied().flatten()) else { return vec![] };
        match s.aim() {
            Aim::Me => if self.units[i].rest[slot] == 0 { vec![self.units[i].at] } else { vec![] },
            Aim::Line => { let h = self.units[i].at; h.near().filter(|&a| self.can(i, slot, h, a)).collect() }
            _ => Hex::all().filter(|&a| spots.iter().any(|&h| self.can(i, slot, h, a))).collect(),
        }
    }
    /// The best hex to use a skill from: `near` for whoever fights hand to hand. Everybody else stays where they are if they can, so that what the beasts are up to stays as it is, or goes as safe and as far as can be.
    pub fn stand(&self, slot: usize, at: Hex, near: Option<Hex>) -> Option<Hex> {
        let Next::You(id) = self.next() else { return None };
        let i = self.no(id)?;
        let u = self.units[i];
        let s = u.person()?.skills[slot]?;
        if matches!(s.aim(), Aim::Me | Aim::Line) { return Some(u.at) }
        let map = self.reach(id);
        let bite = |h: Hex| self.units.iter().filter(|o| o.up && !o.man() && !o.asleep && o.runs.is_none() && o.at.dist(h) <= if o.pinned { 0 } else { o.steps } + o.reach).count();
        Hex::all().filter(|&h| map[h.idx()].is_some() && self.can(i, slot, h, at)).min_by_key(|&h| {
            let (harm, steps, _) = map[h.idx()].unwrap();
            // It burns whoever is still there next turn.
            let harm = harm + (self.fire[h.idx()] > 0) as i32;
            if s.reach().1 <= 1 { (harm, near.map_or(0, |n| n.dist(h)) as usize, 0, steps, h) } else if h == u.at { (harm, 0, i32::MIN, 0, h) } else { (harm, bite(h), -h.dist(at), steps, h) }
        })
    }
    pub fn act(&mut self, a: Act) -> Result<Vec<Event>, &'static str> {
        let Next::You(id) = self.next() else { return Err("Not your turn.") };
        let i = self.no(id).unwrap();
        let Act::Do(to, skill) = a;
        if self.reach(id).get(to.idx()).copied().flatten().is_none() || !to.valid() { return Err("Too far.") }
        if let Some((slot, at)) = skill {
            if self.again { return Err("Only a walk now.") }
            if self.units[i].person().is_none_or(|p| p.skills.get(slot).copied().flatten().is_none()) { return Err("No such skill.") }
            if self.units[i].rest[slot] > 0 { return Err("Not ready yet.") }
            if !self.can(i, slot, to, at) { return Err("Out of reach.") }
        }
        self.again = false;
        self.go(i, to);
        if let Some((slot, at)) = skill && self.units[i].up && self.units[i].at == to { self.cast(i, slot, at) }
        self.settle();
        if !self.units[i].up || self.ends() || !(self.more || self.again) {
            self.done();
        } else if std::mem::take(&mut self.more) {
            // The same one goes on, with everything. Or, further down, with a walk and nothing else.
            (self.again, self.units[i].walked) = (false, (0, false));
        }
        self.wants();
        self.ready();
        Ok(std::mem::take(&mut self.ev))
    }
    fn cast(&mut self, i: usize, slot: usize, at: Hex) {
        let Some(s) = self.units[i].person().and_then(|p| p.skills[slot]) else { return };
        self.units[i].rest[slot] = if s.rest() > 0 { s.rest() + 1 } else { 0 };
        self.attack(i, s, at);
    }
    fn attack(&mut self, i: usize, s: Skill, at: Hex) {
        use Skill::*;
        let u = self.units[i];
        let me = u.at;
        self.ev.push(Event::Cast(u.id, Deed::Skill(s), at));
        let (lo, hi) = s.harm(u.lo, u.hi).unwrap_or_default();
        let way = s.way();
        match s {
            Watch => { self.units[i].watch = true; self.ev.push(Event::Set(u.id, s)) }
            Brace => { self.units[i].brace = true; self.ev.push(Event::Set(u.id, s)) }
            Roar => {
                for e in self.side(false) {
                    if self.units[e].at.dist(me) <= 4 { (self.units[e].roar, self.units[e].weak) = (Some(u.id), true); self.ev.push(Event::Set(self.units[e].id, s)) }
                }
            }
            Stomp => {
                let all: Vec<usize> = self.beside(me).into_iter().filter(|&o| !self.units[o].man()).collect();
                let hit: Vec<usize> = all.into_iter().filter_map(|o| self.strike(i, o, lo, hi, way)).collect();
                self.knock(i, hit, 1);
            }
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
                    Dust => self.sleep(t),
                    Hex => {
                        self.units[t].hexed = 2;
                        self.ev.push(Event::Hexed(self.id(t)));
                        self.venom(t, VENOM + 1);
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
                        self.land(t, vec![at, h], if self.units[t].flies() { Crash::Free } else { crash }, false, Some(i), false);
                        if foe && self.units[t].up { self.hurt(t, FIST, Some(Way::Push), Some(i), false, false) }
                    }
                    Drag => {
                        if !self.units[t].man() { self.strike(i, t, lo, hi, way); }
                        self.pull(t, me, 3, i);
                    }
                    RopeArrow => {
                        let hit = self.strike(i, t, lo, hi, way);
                        self.pull(t, me, 4, i);
                        self.knock(i, hit, 0);
                    }
                    Switch => {
                        (self.units[i].at, self.units[t].at) = (at, me);
                        self.ev.push(Event::Swap(u.id, self.units[t].id));
                        if !self.units[t].man() { self.units[t].pinned = true; self.ev.push(Event::Pinned(self.id(t))) }
                        let was = self.units[t];
                        self.named(i, &was, &[me], Crash::Free);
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
                        self.knock(i, hit, matches!(s, Hammer | Frost) as i32);
                    }
                }
            }
        }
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
    pub fn after(&self, a: Act, thirds: i32) -> Option<Self> {
        let Next::You(id) = self.next() else { return None };
        let i = self.no(id)?;
        let Act::Do(to, skill) = a;
        self.reach(id).get(to.idx()).copied().flatten().filter(|_| to.valid())?;
        if let Some((slot, at)) = skill && (self.again || !self.can(i, slot, to, at)) { return None }
        let mut f = Self { luck: Luck::Set(thirds), again: false, ..self.clone() };
        f.go(i, to);
        if let Some((slot, at)) = skill && f.units[i].up && f.units[i].at == to { f.cast(i, slot, at) }
        f.settle();
        let more = f.more;
        f.done();
        f.wants();
        f.ends();
        f.more = more && f.over.is_none();
        Some(f)
    }
    /// What an order would do. Nothing if it can't be given.
    pub fn foresee(&self, a: Act) -> Option<Sight> {
        let Next::You(id) = self.next() else { return None };
        let i = self.no(id)?;
        let mut s = Sight::default();
        let Act::Do(to, skill) = a;
        self.reach(id).get(to.idx()).copied().flatten().filter(|_| to.valid())?;
        if let Some((slot, at)) = skill && (self.again || slot > 3 || !self.can(i, slot, to, at)) { return None }
        // Every roll of a die as it could come out, the lowest first. Only this turn, not what comes after it.
        for k in 0..4 {
            let mut f = Self { luck: Luck::Set(k), ..self.clone() };
            f.go(i, to);
            if k == 0 { s.toll = self.units[i].hp - f.units[i].hp + SCRAPE * (f.units[i].burning && !self.units[i].burning) as i32 }
            if let Some((slot, at)) = skill && f.units[i].up {
                if k == 0 && let Some(o) = self.on(at) && self.units[i].power(slot).is_some() && self.units[i].person()?.skills[slot] != Some(Skill::Heave) { s.critical = f.odds(id, o.id).min(100) }
                f.cast(i, slot, at);
                f.settle();
            }
            // Whoever falls and gets up again has still been hurt, so it is read from what happened.
            // Last comes what is lost for certain: after a coin on the Edge there may be nobody left to lose more.
            let mut hp: Vec<(i32, i32, i32)> = self.units.iter().map(|u| (u.hp, 0, i32::MAX)).collect();
            for e in &f.ev {
                match *e {
                    Event::Hurt { id, much, left, .. } => { let x = &mut hp[self.units.iter().position(|u| u.id == id)?]; *x = (left, x.1 + if x.0 > 0 { much.min(x.0) } else { much }, x.2) }
                    Event::Heal(id, _, left) => hp[self.units.iter().position(|u| u.id == id)?].0 = left,
                    // A coin on the Edge is never certain.
                    Event::Coin(id, _) => {
                        if !s.falls.iter().any(|h| h.0 == id) { s.falls.push((id, false)) }
                        let x = &mut hp[self.units.iter().position(|u| u.id == id)?];
                        x.2 = x.2.min(x.1);
                    }
                    _ => {}
                }
            }
            for ((was, now), (_, n, sure)) in self.units.iter().zip(&f.units).zip(hp) {
                match s.harm.iter_mut().find(|h| h.0 == was.id) {
                    Some(h) => (h.1, h.2) = (h.1.min(n).min(sure), h.2.max(n)),
                    None => if n > 0 { s.harm.push((was.id, if k == 0 { n.min(sure) } else { 0 }, n)) },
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
