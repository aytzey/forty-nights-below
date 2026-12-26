use crate::*;
use serde::{Deserialize, Serialize};

/// Everything on a board that hurts takes this much. One number to remember.
pub const THORN: i32 = 2;
/// Water and springs. A beast loses its blow there, too.
pub const WATER: i32 = 2;
pub const SLAM: i32 = 2;
/// Burning ground, on entering it and at the end of a turn on it.
pub const FLAME: i32 = 2;
/// A fall into a pit, for you and for whoever is too big to be lost in it.
pub const FALL: i32 = 4;
/// What a tusk coat does to whoever hits you, before the blow lands.
pub const SPINES: i32 = 3;
/// What bursts out of a venomous one when it dies.
pub const BURST: i32 = 2;
/// HP the crown gives to a leader.
pub const CROWN: i32 = 3;
/// Turns that poison lasts. It takes 1 each.
pub const SICK: i32 = 3;
/// No more than this many stand against you at once.
pub const CROWD: usize = 7;
/// At the end of this turn everybody still in the wood steps out.
pub const WAVE: i32 = 3;
/// How far the blow of a swift one follows you.
pub const RUN: i32 = 3;
/// Turns before dark, and what every turn costs after that.
pub const NIGHT: i32 = 8;
pub const DARK: i32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Who {
    Hero,
    Unit(u32),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crash {
    None,
    Solid,
    Body,
    Water,
    Pit,
}
/// What happened, in order. The board plays these back; the state has already moved on.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Walk(Who, Vec<Hex>),
    Leap(Who, Hex, Hex),
    Shove(Who, Hex, Hex, Crash),
    /// A skill lands: who, which, from, at.
    Cast(Who, Skill, Hex, Hex),
    /// A plain bite or shot: who, from, at.
    Strike(Who, Hex, Hex),
    /// A hunter marks the hexes it will hit when the turn ends.
    Mark(u32, Vec<Hex>),
    /// Who, HP lost.
    Hurt(Who, i32),
    /// The next `Hurt` counts double: its weak spot.
    Weak(u32),
    /// This way of hurting it does nothing: it was born with the answer.
    Glance(u32, Way),
    Heal(i32),
    Poison(Who),
    Drain(i32),
    Daze(u32),
    Wake(u32),
    /// It is dead: how, and what that taught you.
    Die(u32, Way, i32),
    /// A venomous one bursts.
    Pop(Hex),
    /// Your beast can't go on and limps home.
    Fell(u32),
    /// It hangs in your snare.
    Tame(u32),
    Lamp(Hex, bool),
    /// A standing stone breaks.
    Break(Hex),
    /// The cage opens and somebody small steps out.
    Free(u32, Hex),
    /// One more of the wood steps out.
    Come(u32, Hex),
    /// These hexes burn from now on.
    Burn(Vec<Hex>),
    /// Springs burst.
    Burst(Vec<Hex>),
    Relic(Relic),
    /// You used something from your pockets.
    Tool(Tool, Hex),
    Dark(i32),
    Turn(i32),
    /// What you came for is done.
    Won,
    Over(Outcome),
    /// The wind blows that way.
    Gust(usize),
    /// The herd runs down these hexes.
    Herd(Vec<Hex>, usize),
    /// These hexes are something else from now on.
    Turf(Vec<Hex>, Tile),
    /// The old one wakes, and what it does then.
    Rouse(Hex),
    Roar(Hex),
    /// Somebody comes out of the ground, or can't.
    Emerge(u32, Hex),
    Stuck(Hex),
    /// An Elder has lost half its blood and marks what only it can do. Then it does it.
    Rear(u32, Vec<Hex>),
    Great(u32, Vec<Hex>),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Goal,
    Dead,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Quest {
    Open,
    Won,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Walk(Hex),
    Use(usize, Hex),
    /// Something from your pockets, for no action points.
    Tool(usize, Hex),
    /// Your beast goes there and marks its next blow. Once a turn.
    Send(u32, Hex),
    End,
    /// Go home, once you have what you came for. Whoever still stands stays alive.
    Leave,
}

/// What a hunter is about to do. It belongs to the hunter: move it and the marked hexes move along.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blow {
    /// `None` is a plain bite or shot.
    pub skill: Option<Skill>,
    pub dir: usize,
    /// How far a pounce goes.
    pub far: i32,
    /// It follows somebody instead of staying on its hexes.
    pub aim: Option<Who>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Unit {
    pub hunter: Hunter,
    pub at: Hex,
    pub hp: i32,
    pub max_hp: i32,
    pub blow: Option<Blow>,
    /// A stunned one has lost its blow.
    pub dazed: bool,
    pub crowned: bool,
    /// It fights for you.
    pub friend: bool,
    /// Your beast has had its go this turn.
    pub sent: bool,
    pub poison: i32,
    /// An Elder at half its blood: 1 once it has reared, 2 when that is behind you. The Hart goes on: 3 when it is about to do it again, 4 when it has marked it.
    pub reared: u8,
    /// How you hurt it last. Its child will have the answer.
    #[serde(default)]
    pub by: Option<Way>,
}
impl Unit {
    pub fn new(hunter: Hunter, at: Hex, friend: bool) -> Self {
        let max_hp = hunter.max_hp();
        Self { hunter, at, hp: max_hp, max_hp, blow: None, dazed: false, crowned: false, friend, sent: false, poison: 0, reared: 0, by: None }
    }
    pub fn id(&self) -> u32 {
        self.hunter.id
    }
    pub fn up(&self) -> bool {
        self.hp > 0
    }
    /// Stands against you.
    pub fn foe(&self) -> bool {
        self.up() && !self.friend
    }
    pub fn skill(&self) -> Option<Skill> {
        (self.hunter.stage() > 0).then(|| self.hunter.body.skill())
    }
    fn elder(&self) -> i32 {
        (self.hunter.stage() == 2) as i32
    }
    /// How far a shot or a cloud of dust goes.
    fn sight(&self, skill: Option<Skill>) -> i32 {
        if self.hunter.range() == 1 { return RUN + self.hunter.has(Gift::Venom) as i32 }
        self.hunter.range() + skill.is_some() as i32 + 2 * self.hunter.has(Gift::Venom) as i32
    }
}
impl Body {
    pub fn skill(self) -> Skill {
        [Skill::Pounce, Skill::Quake, Skill::Dust, Skill::Charge, Skill::Tongue, Skill::Blaze, Skill::Charge][self as usize]
    }
}

/// Who comes to a valley besides you.
#[derive(Default)]
pub struct Cast {
    /// The crowned one first, if somebody wears the crown.
    pub pack: Vec<Hunter>,
    /// HP of the crowned one, when it is more than a leader.
    pub might: Option<i32>,
    /// Your beasts, and whether they still limp.
    pub beasts: Vec<(Hunter, bool)>,
    /// Who sits in the cage.
    pub cub: Option<Hunter>,
    /// How many are here when you come. The others follow all at once.
    pub first: usize,
    /// They have already marked their first blows when you arrive.
    pub ready: bool,
    pub scene: Option<Scene>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Fight {
    pub board: Board,
    pub hero: Hero,
    pub at: Hex,
    pub units: Vec<Unit>,
    /// Whoever is still in the wood, the next one last.
    pub coming: Vec<Hunter>,
    /// Where they step out when this turn ends, in the order they come.
    pub tracks: Vec<Hex>,
    pub turn: i32,
    pub ap: i32,
    pub poison: i32,
    pub drain: i32,
    /// Free steps left this turn, and whether Stride has given its one.
    pub stride: i32,
    pub strode: bool,
    /// Rest left on each skill of the bar.
    pub rest: Vec<i32>,
    /// The cage is open.
    pub opened: bool,
    /// Lanterns that burn, stones that are broken.
    pub lit: Vec<bool>,
    pub used: Vec<Relic>,
    /// Lanterns the pack has put out; each goes out only once.
    pub snuffed: Vec<Hex>,
    /// Hexes that burst when the turn ends.
    pub spouts: Vec<Hex>,
    /// Burning hexes and the nights they last.
    pub flames: Vec<(Hex, i32)>,
    pub cub: Option<Hunter>,
    /// Turns before the dark begins to hurt.
    pub night: i32,
    pub quest: Quest,
    pub over: Option<Outcome>,
    /// Whoever died here, and how.
    pub dead: Vec<Death>,
    /// Whoever hangs in your snare.
    pub tamed: Vec<Hunter>,
    /// Beasts of yours that could not go on.
    pub limping: Vec<u32>,
    /// The last one that hit you.
    pub last: Option<u32>,
    pub block: i32,
    #[serde(skip)]
    hasty: bool,
    /// The way of the skill you are using right now.
    #[serde(skip)]
    hand: Option<Way>,
    /// Things that happen once a turn: a swift skill per slot, a walk, the first blow on a shell coat.
    pub quick: [bool; 6],
    pub walked: bool,
    pub eased: bool,
    pub play: Option<Play>,
    pub(crate) dice: Dice,
}

/// What ending the turn would do.
#[derive(Clone, Debug)]
pub struct Forecast {
    pub events: Vec<Event>,
    pub after: Fight,
    pub loss: i32,
}

impl Fight {
    pub fn new(hero: Hero, board: Board, cast: Cast, rng: &mut Dice) -> Self {
        let crown = matches!(board.goal, Goal::Alpha | Goal::Elder | Goal::Hart);
        // They stand on the far side. Heavy ones in front, whoever shoots behind.
        let mut free: Vec<Hex> = Hex::all().filter(|&h| matches!(board.tile(h), Tile::Ground | Tile::Ice) && h.dist(board.start) >= 4 && !board.sites.contains(&h)).collect();
        rng.shuffle(&mut free);
        let mut units: Vec<Unit> = vec![];
        let mut pack = cast.pack;
        let mut coming = pack.split_off(cast.first.min(pack.len()));
        coming.reverse();
        for (i, hunter) in pack.into_iter().enumerate() {
            let want = |h: Hex| {
                let gap = units.iter().map(|u| u.at.dist(h)).min().unwrap_or(9).min(2);
                gap * 3 + match hunter.body {
                    Body::Shell | Body::Toad | Body::Boar => -h.0,
                    Body::Moth => h.0,
                    Body::Hart => -(h.dist(Hex(6, 2))) * 4,
                    _ => 0,
                }
            };
            let Some(k) = (0..free.len()).max_by_key(|&k| (want(free[k]), k)) else { break };
            let mut u = Unit::new(hunter, free.swap_remove(k), false);
            u.crowned = crown && i == 0;
            if u.crowned {
                u.max_hp = cast.might.unwrap_or(u.max_hp + CROWN);
                u.hp = u.max_hp;
            }
            units.push(u);
        }
        let mut f = Self {
            at: board.start, units, coming, tracks: vec![], turn: 1, ap: hero.ap, block: 0, poison: 0, drain: 0, stride: 2 * hero.wears(Gift::Swift) as i32, strode: false, rest: vec![0; 6], quick: [false; 6],
            walked: false, eased: false, opened: false, lit: vec![false; board.sites.len()], used: vec![], quest: Quest::Open, over: None, dead: vec![], tamed: vec![], limping: vec![],
            last: None, hasty: false, hand: None, spouts: vec![], flames: vec![], cub: cast.cub, night: NIGHT + 2 * (board.goal == Goal::Hart) as i32 - hero.has(Relic::Dial) as i32, board, hero, snuffed: vec![], play: None, dice: Dice(rng.draw()),
        };
        for (beast, limps) in cast.beasts {
            f.join(beast, f.at, limps);
        }
        if let Some(s) = cast.scene { f.set(s) }
        if cast.ready {
            f.wake();
        }
        f.scent();
        f
    }
    /// The pack moves and marks its first blows.
    pub(crate) fn wake(&mut self) {
        for id in self.order() {
            self.prowl(id, &mut vec![]);
        }
        self.well_up();
    }
    /// Whoever is still in the wood picks the place where it will come out: at the edge, and not beside you.
    fn scent(&mut self) {
        self.tracks.clear();
        let n = self.coming.len().min(CROWD.saturating_sub(self.units.iter().filter(|u| u.foe()).count()));
        if self.turn < WAVE || n == 0 { return }
        let mut all: Vec<Hex> = Hex::all().filter(|&h| (h.0 > 5 || h.0 > 2 && (h.1 == 0 || h.1 == ROWS - 1)) && self.board.tile(h).stands() && !self.taken(h) && !self.board.sites.contains(&h) && h.dist(self.at) > 2).collect();
        if all.len() < n { all = Hex::all().filter(|&h| self.board.tile(h).stands() && !self.taken(h) && h.dist(self.at) > 1).collect() }
        self.dice.shuffle(&mut all);
        all.truncate(n);
        self.tracks = all;
    }
    /// And there they are.
    fn come(&mut self, ev: &mut Vec<Event>) {
        for h in std::mem::take(&mut self.tracks) {
            let Some(at) = (0..4).find_map(|r| Hex::all().find(|&n| n.dist(h) == r && !self.taken(n) && self.board.tile(n).stands())) else { continue };
            let Some(hunter) = self.coming.pop() else { return };
            ev.push(Event::Come(hunter.id, at));
            self.units.push(Unit::new(hunter, at, false));
        }
    }
    /// The very first hunt opens in the middle of things: two of them have you between them, and one step aside makes them hit each other.
    /// The one on the left can't be hurt by your attack, so somebody else has to do it. The crowned one stands far off, and your attack hurts it double.
    /// Bodies, where they stand and where they look, and the rocks.
    pub fn opening(class: Class) -> (Hex, [(Body, Hex, usize); 3], [Hex; 3]) {
        let proof = [Body::Fox, Body::Boar, Body::Newt][class as usize];
        let last = [Body::Moth, Body::Fox, Body::Boar][class as usize];
        (Hex(3, 2), [(proof, Hex(2, 2), 0), (Body::Shell, Hex(4, 2), 3), (last, Hex(7, 1), 3)], [Hex(5, 0), Hex(1, 4), Hex(5, 4)])
    }
    /// Turns the pack into the opening's and puts everybody in place.
    pub fn open(&mut self) {
        let (at, cast, rocks) = Self::opening(self.hero.class);
        self.board.tiles.fill(Tile::Ground);
        for h in rocks {
            self.board.tiles[h.idx()] = Tile::Rock;
        }
        (self.at, self.board.start) = (at, at);
        let bite = Hunter::new(0, Body::Shell, None).bite();
        let mut foes: Vec<&mut Unit> = self.units.iter_mut().filter(|u| !u.friend).collect();
        foes.sort_by_key(|u| u.id());
        for (i, ((body, at, dir), u)) in cast.into_iter().zip(foes).enumerate() {
            *u = Unit { crowned: i == 2, ..Unit::new(Hunter { body, gift: None, ..u.hunter.clone() }, at, false) };
            if i < 2 { u.blow = Some(Blow { skill: None, dir, far: 1, aim: None }) }
            // Bruised already, so that one blow of the shellback is the end of it.
            if i == 0 { u.hp = u.hp.min(bite) }
            if u.crowned { (u.hp, u.max_hp) = (u.hp + CROWN, u.max_hp + CROWN) }
        }
        if let Some(u) = self.units.iter_mut().find(|u| u.friend) { u.at = Hex(2, 4) }
    }
    /// Somebody of yours steps onto the board beside `h`.
    fn join(&mut self, hunter: Hunter, h: Hex, limps: bool) -> Option<Hex> {
        let at = (1..4).find_map(|r| {
            Hex::all().filter(|&n| n.dist(h) == r && !self.taken(n) && self.board.tile(n) == Tile::Ground && !self.board.sites.contains(&n)).max_by_key(|n| n.0)
        })?;
        let mut u = Unit::new(hunter, at, true);
        if limps { u.hp = (u.max_hp / 2).max(1) }
        self.units.push(u);
        Some(at)
    }
    pub fn unit(&self, id: u32) -> Option<&Unit> {
        self.units.iter().find(|u| u.id() == id)
    }
    pub(crate) fn get(&mut self, id: u32) -> &mut Unit {
        self.units.iter_mut().find(|u| u.hunter.id == id).unwrap()
    }
    pub fn unit_at(&self, h: Hex) -> Option<&Unit> {
        self.units.iter().find(|u| u.at == h && u.up())
    }
    /// Someone or something stands here.
    pub fn taken(&self, h: Hex) -> bool {
        h == self.at || self.unit_at(h).is_some() || self.stone(h).is_some() || self.sleeper() == Some(h)
    }
    /// Your own beasts make way for you, but you can't stop on them.
    fn yours(&self, h: Hex) -> bool {
        self.unit_at(h).is_some_and(|u| u.friend)
    }
    /// The standing stone on `h` that nobody has broken yet.
    pub fn stone(&self, h: Hex) -> Option<usize> {
        self.board.sites.iter().position(|&s| self.board.goal == Goal::Stones && s == h).filter(|&i| !self.lit[i])
    }
    pub fn burning(&self, h: Hex) -> bool {
        self.flames.iter().any(|f| f.0 == h)
    }
    /// Where the goal wants the hero to go next.
    pub fn next_site(&self) -> Option<Hex> {
        if self.quest != Quest::Open { return None }
        match self.board.goal {
            Goal::Cage => Some(self.board.sites[0]),
            Goal::Lanterns | Goal::Stones => (0..self.lit.len()).filter(|&i| !self.lit[i]).map(|i| self.board.sites[i]).min_by_key(|s| s.dist(self.at)),
            Goal::Alpha | Goal::Elder | Goal::Hart => self.units.iter().find(|u| u.crowned).map(|u| u.at),
        }
    }

    // ---- the hero

    /// Every hex you can walk to, with its price.
    pub fn reach(&self) -> Vec<(Hex, i32)> {
        let ways = self.ways();
        Hex::all().filter_map(|h| Some((h, self.pick(&ways, h)?.0))).filter(|&(h, n)| h != self.at && n <= self.ap).collect()
    }
    /// The price and the hexes of the walk to `to`.
    pub fn route(&self, to: Hex) -> Option<(i32, Vec<Hex>)> {
        let ways = self.ways();
        let (n, way) = self.pick(&ways, to)?;
        Some((n, way.path(to)))
    }
    /// Whether that hex would hurt you.
    fn sore(&self, h: Hex) -> bool {
        self.board.tile(h) == Tile::Thorn && !self.hero.wears(Gift::Wings) || self.burning(h) && !self.hero.wears(Gift::Ember)
    }
    /// Hexes something from your pockets can be used on.
    pub fn throws(&self, i: usize) -> Vec<Hex> {
        let near = |h: Hex| h.dist(self.at) <= THROW && self.board.sees(self.at, h);
        match self.hero.tools.get(i) {
            Some(Tool::Snare) => self.units.iter().filter(|u| u.foe() && u.hp <= SNARE && u.hunter.body != Body::Hart && near(u.at)).map(|u| u.at).collect(),
            Some(Tool::Firepot) => Hex::all().filter(|&h| near(h) && h.dist(self.at) > 1 && self.board.tile(h) != Tile::Rock).collect(),
            Some(Tool::Cake) if self.hero.hp < self.hero.max_hp => vec![self.at],
            _ => vec![],
        }
    }
    fn throw(&mut self, i: usize, at: Hex, ev: &mut Vec<Event>) -> Result<(), &'static str> {
        if !self.throws(i).contains(&at) {
            return Err("Out of reach.");
        }
        let t = self.hero.tools.remove(i);
        ev.push(Event::Tool(t, at));
        match t {
            Tool::Cake => self.heal(5, ev),
            Tool::Firepot => self.flare(at.near().chain([at]).collect(), ev),
            Tool::Snare => {
                let i = self.units.iter().position(|u| u.at == at && u.up()).unwrap();
                let u = self.units.remove(i);
                ev.push(Event::Tame(u.id()));
                self.tamed.push(u.hunter);
            }
        }
        Ok(())
    }
    fn hot(&self, h: Hex) -> bool {
        self.board.tile(h) == Tile::Thorn || self.burning(h)
    }
    /// Around whatever hurts, and through it.
    fn ways(&self) -> [Flood; 2] {
        let fly = self.hero.wears(Gift::Wings);
        [true, false].map(|clean| self.board.flood(self.at, fly, |h| !fly && self.taken(h) && (!self.yours(h) || self.board.sites.contains(&h)) || clean && self.sore(h)))
    }
    /// The way without a scratch if you can pay for it, the short one otherwise.
    fn pick<'a>(&self, ways: &'a [Flood; 2], to: Hex) -> Option<(i32, &'a Flood)> {
        if to != self.at && self.taken(to) || !self.board.tile(to).stands() {
            return None;
        }
        let price = |w: &Flood| w.steps(to).map(|n| (n - self.stride).max(0));
        let clean = price(&ways[0]).filter(|&n| n <= self.ap);
        clean.map(|n| (n, &ways[0])).or_else(|| Some((price(&ways[1])?, &ways[1])))
    }
    /// Nobody is left to stop you.
    pub fn alone(&self) -> bool {
        !self.units.iter().any(Unit::foe) && self.coming.is_empty()
    }
    /// The bar. Your own attack wears the trait of the beast at your side, as long as it stands.
    pub fn skills(&self) -> Vec<Known> {
        self.hero.skills(self.units.iter().find(|u| u.friend && u.up()).map(|u| u.hunter.part()))
    }
    /// A swift skill costs 1 less the first time each turn.
    pub fn cost(&self, slot: usize) -> i32 {
        self.skills().get(slot).map_or(9, |k| (k.skill.cost() - (k.has(Gift::Swift) && !self.quick[slot]) as i32).max(0))
    }
    pub fn ready(&self, slot: usize) -> bool {
        self.skills().len() > slot && self.cost(slot) <= self.ap && self.rest[slot] == 0
    }
    /// Hexes this skill can be aimed at from here, whether or not it is ready.
    pub fn targets(&self, slot: usize) -> Vec<Hex> {
        let Some(k) = self.skills().get(slot).copied() else { return vec![] };
        let near = |u: &&Unit| u.up() && u.at.dist(self.at) <= k.range();
        // Your own beast can be moved around, but nothing you do hurts it.
        let any = self.units.iter().filter(near);
        let foes = self.units.iter().filter(near).filter(|u| u.foe());
        match k.skill {
            Skill::Heave => any.filter(|u| !u.hunter.has(Gift::Shell)).map(|u| u.at).filter(|&h| self.over(h).is_some()).collect(),
            Skill::Switch => any.map(|u| u.at).filter(|&h| self.board.tile(h).stands()).collect(),
            Skill::Quake => if foes.count() > 0 { vec![self.at] } else { vec![] },
            Skill::Tumble => Hex::all().filter(|&h| h.dist(self.at) <= k.range() && !self.taken(h) && self.board.tile(h).stands()).collect(),
            Skill::Hammer => foes.map(|u| u.at).chain(self.sleeper().filter(|h| h.dist(self.at) <= k.range())).collect(),
            // A bow is no use against whoever is right beside you.
            Skill::Shoot | Skill::Moonfire => foes.map(|u| u.at).chain(self.sleeper().filter(|h| h.dist(self.at) <= k.range())).filter(|&h| self.board.sees(self.at, h) && (k.skill == Skill::Moonfire || h.dist(self.at) > 1)).collect(),
            Skill::Dust => foes.filter(|u| self.board.sees(self.at, u.at)).map(|u| u.at).collect(),
            Skill::Tongue => foes
                                .filter(|u| !u.hunter.has(Gift::Shell) && u.at.dist(self.at) > 1 && self.board.sees(self.at, u.at) && self.landing(self.at, u.at).is_some())
                .map(|u| u.at)
                .collect(),
            Skill::Pounce => foes.filter(|u| u.at.dist(self.at) == 1 || self.landing(u.at, self.at).is_some()).map(|u| u.at).collect(),
            Skill::Charge => (0..6).filter_map(|d| self.rush(self.at, d, k.range()).1).collect(),
            // Any hex of a line will do.
            Skill::Blaze => (0..6).flat_map(|d| self.fuse(d, k.range())).collect(),
        }
    }
    /// The hexes a blaze runs over.
    pub fn fuse(&self, dir: usize, len: i32) -> Vec<Hex> {
        let mut h = self.at;
        (0..len).map_while(|_| {
            h = h.step(dir);
            (h.valid() && self.board.tile(h) != Tile::Rock).then_some(h)
        }).collect()
    }
    /// Where a neighbour at `h` lands when the hero throws it over the shoulder: straight behind, or beside that.
    fn over(&self, h: Hex) -> Option<Hex> {
        let dir = self.at.ray(h)?;
        [3, 2, 4].map(|d| self.at.step((dir + d) % 6)).into_iter().find(|&to| to.valid() && !self.taken(to) && self.board.tile(to) != Tile::Rock)
    }
    /// The free ground hex beside `spot` that lies closest to `from`.
    fn landing(&self, spot: Hex, from: Hex) -> Option<Hex> {
        spot.near().filter(|&h| !self.taken(h) && self.board.tile(h).stands()).min_by_key(|&h| (h.dist(from), self.hot(h), h))
    }
    /// Runs a straight line until something is in the way: the last free hex, and the hunter that was hit.
    fn rush(&self, from: Hex, dir: usize, len: i32) -> (Hex, Option<Hex>) {
        let mut at = from;
        for _ in 0..len {
            let n = at.step(dir);
            if let Some(u) = self.unit_at(n) {
                return (at, (!u.friend).then_some(n));
            }
            if self.taken(n) || !self.board.tile(n).stands() {
                break;
            }
            at = n;
        }
        (at, None)
    }
    /// What a skill does to one beast, before anything about that beast counts.
    pub fn dealt(&self, slot: usize) -> i32 {
        let Some(k) = self.skills().get(slot).copied().filter(|k| k.damage() > 0) else { return 0 };
        k.damage() * if self.hero.has(Relic::Mirror) { 2 } else { 1 }
    }

    pub fn act(&mut self, a: Act) -> Result<Vec<Event>, &'static str> {
        if self.over.is_some() {
            return Err("The valley is behind you.");
        }
        let mut ev = vec![];
        match a {
            Act::Walk(to) => self.walk(to, &mut ev)?,
            Act::Use(slot, at) => {
                self.hand = self.skills().get(slot).map(|k| k.way());
                let done = self.cast(slot, at, &mut ev);
                self.hand = None;
                done?
            }
            Act::Send(id, to) => self.send(id, to, &mut ev)?,
            Act::Tool(i, at) => self.throw(i, at, &mut ev)?,
            Act::End => self.end(&mut ev),
            Act::Leave if self.leaves() => self.close(Outcome::Goal, &mut ev),
            Act::Leave => return Err("Not without what you came for."),
        }
        self.settle(&mut ev);
        Ok(ev)
    }
    /// The way home is open once you have what you came for.
    pub fn leaves(&self) -> bool {
        self.quest == Quest::Won
    }
    fn walk(&mut self, to: Hex, ev: &mut Vec<Event>) -> Result<(), &'static str> {
        let (price, path) = self.route(to).filter(|_| to != self.at).ok_or("No way there.")?;
        if price > self.ap {
            return Err("Too far for this turn.");
        }
        // Opening the cage ends a walk: whoever steps out needs the room.
        if self.board.goal == Goal::Cage && !self.opened && let Some(&cage) = self.board.sites.first().filter(|&&s| s != to && s != self.at && path.contains(&s)) {
            return self.walk(cage, ev);
        }
        self.ap -= price;
        self.walked = true;
        if self.hero.boon(Boon::Bulwark) { self.block += 2 * (path.len() as i32 - 1) }
        if self.hero.wears(Gift::Ember) {
            self.burn(path[..path.len() - 1].to_vec(), ev);
        }
        self.stride = (self.stride - path.len() as i32 + 1).max(0);
        let mut done = vec![path[0]];
        for &h in &path[1..] {
            done.push(h);
            self.at = h;
            // You are only over it, not on it.
            if self.unit_at(h).is_some() || !self.board.tile(h).stands() { continue }
            let mut more = vec![];
            self.touch(&mut more);
            if !more.is_empty() {
                ev.push(Event::Walk(Who::Hero, std::mem::replace(&mut done, vec![h])));
                ev.append(&mut more);
            }
            if self.over.is_some() {
                break;
            }
        }
        if done.len() > 1 {
            ev.push(Event::Walk(Who::Hero, done));
        }
        Ok(())
    }
    /// The hero has arrived on a hex: thorns, flames, cage, lanterns.
    pub(crate) fn touch(&mut self, ev: &mut Vec<Event>) {
        if self.sore(self.at) {
            let n = THORN * (self.board.tile(self.at) == Tile::Thorn && !self.hero.wears(Gift::Wings)) as i32 + FLAME * (self.burning(self.at) && !self.hero.wears(Gift::Ember)) as i32;
            self.wound(None, n, ev);
        }
        if self.over.is_some() {
            return;
        }
        match self.board.goal {
            Goal::Cage if !self.opened && self.at == self.board.sites[0] => self.free(ev),
            Goal::Lanterns => {
                if let Some(i) = self.board.sites.iter().position(|&s| s == self.at).filter(|&i| !self.lit[i]) {
                    self.lit[i] = true;
                    ev.push(Event::Lamp(self.at, true));
                }
            }
            _ => {}
        }
    }
    fn free(&mut self, ev: &mut Vec<Event>) {
        self.opened = true;
        if let Some(cub) = self.cub.clone() {
            let id = cub.id;
            if let Some(h) = self.join(cub, self.board.sites[0], false) {
                ev.push(Event::Free(id, h));
            }
        }
    }
    pub(crate) fn close(&mut self, o: Outcome, ev: &mut Vec<Event>) {
        if self.over.is_none() {
            self.over = Some(o);
            ev.push(Event::Over(o));
        }
    }
    fn heal(&mut self, n: i32, ev: &mut Vec<Event>) {
        let n = n.min(self.hero.max_hp - self.hero.hp);
        if n > 0 && self.over.is_none() {
            self.hero.hp += n;
            ev.push(Event::Heal(n));
        }
    }
    fn cast(&mut self, slot: usize, at: Hex, ev: &mut Vec<Event>) -> Result<(), &'static str> {
        let k = *self.skills().get(slot).ok_or("Empty.")?;
        let s = k.skill;
        if self.rest[slot] > 0 {
            return Err("Not recovered yet.");
        }
        let cost = self.cost(slot);
        if cost > self.ap {
            return Err("Not enough flames.");
        }
        if !self.targets(slot).contains(&at) {
            return Err("Out of reach.");
        }
        self.ap -= cost;
        self.quick[slot] = true;
        self.rest[slot] = s.rest();
        // Stride: after your attack this turn's steps are free.
        if slot == 0 && self.hero.boon(Boon::Stride) && !self.strode {
            (self.stride, self.strode) = (self.stride + 9, true);
        }
        let (n, way, push) = (self.dealt(slot), k.way(), k.push() + (k.push() > 0 && self.hero.boon(Boon::Domino)) as i32);
        let from = self.at;
        let foe = self.unit_at(at).map(|u| u.id());
        if !matches!(s, Skill::Tumble | Skill::Heave | Skill::Switch | Skill::Pounce | Skill::Charge) {
            ev.push(Event::Cast(Who::Hero, s, from, at));
        }
        if self.sleeper() == Some(at) {
            self.rouse(ev);
            return Ok(());
        }
        // Whoever was struck, for the trait the skill carries.
        let mut struck: Vec<u32> = vec![];
        match s {
            Skill::Heave => {
                let (id, to) = (foe.unwrap(), self.over(at).unwrap());
                ev.push(Event::Cast(Who::Hero, s, from, at));
                self.get(id).at = to;
                ev.push(Event::Leap(Who::Unit(id), at, to));
                self.harm(id, SLAM, Way::Slam, ev);
                self.sink(id, at, ev);
                struck.push(id);
            }
            Skill::Tumble => {
                // Everybody in between, on the straight way or beside it.
                struck = self.units.iter().filter(|u| u.foe() && u.at != from && u.at.dist(from) + u.at.dist(at) == from.dist(at)).map(|u| u.id()).collect();
                self.at = at;
                ev.push(Event::Leap(Who::Hero, from, at));
                self.touch(ev);
                for &id in &struck {
                    if let Some(h) = self.unit(id).map(|u| u.at).filter(|_| self.over.is_none()) {
                        ev.push(Event::Cast(Who::Hero, s, at, h));
                        self.harm(id, n, way, ev);
                    }
                }
            }
            Skill::Shoot | Skill::Hammer => {
                let id = foe.unwrap();
                self.harm(id, n, way, ev);
                self.shove(id, from.toward(at), push, ev);
                struck.push(id);
            }
            Skill::Moonfire => {
                let id = foe.unwrap();
                // An ember beast swallows the fire: nothing is left for the others.
                let open = self.get(id).hunter.takes(way) > 0;
                let beside: Vec<_> = self.units.iter().filter(|u| open && u.foe() && u.at.dist(at) == 1).map(|u| u.id()).collect();
                self.harm(id, n, way, ev);
                self.shove(id, from.toward(at), push, ev);
                for id in beside {
                    self.harm(id, n / 2, way, ev);
                    if let Some(h) = self.unit(id).map(|u| u.at) { self.shove(id, at.toward(h), push, ev) }
                }
                struck.push(id);
            }
            Skill::Switch => {
                let id = foe.unwrap();
                ev.push(Event::Cast(Who::Hero, s, from, at));
                self.at = at;
                self.get(id).at = from;
                ev.push(Event::Leap(Who::Unit(id), at, from));
                ev.push(Event::Leap(Who::Hero, from, at));
                self.harm(id, SLAM, Way::Slam, ev);
                self.sink(id, from, ev);
                struck.push(id);
                self.touch(ev);
            }
            Skill::Pounce => {
                let id = foe.unwrap();
                // Over its head and down on the far side, if there is room.
                let back = at.step(from.toward(at));
                let room = back.valid() && !self.taken(back) && self.board.tile(back).stands();
                if room || from.dist(at) > 1 {
                    self.at = if room { back } else { self.landing(at, from).unwrap() };
                    ev.push(Event::Leap(Who::Hero, from, self.at));
                    self.touch(ev);
                }
                if self.over.is_none() {
                    ev.push(Event::Cast(Who::Hero, s, self.at, at));
                    self.harm(id, n, way, ev);
                    struck.push(id);
                }
            }
            Skill::Quake => {
                let mut all: Vec<_> = self.units.iter().filter(|u| u.foe() && u.at.dist(from) <= k.range()).map(|u| (u.at.dist(from), u.id())).collect();
                all.sort_by_key(|&(d, id)| (-d, id));
                for (_, id) in all {
                    if self.unit(id).is_some_and(|u| u.up()) {
                        self.harm(id, n, way, ev);
                        if let Some(at) = self.unit(id).map(|u| u.at) { self.shove(id, from.toward(at), push, ev) }
                        struck.push(id);
                    }
                }
            }
            Skill::Dust => {
                struck = vec![foe.unwrap()];
                self.daze(struck[0], ev);
            }
            Skill::Charge => {
                let dir = from.ray(at).unwrap();
                let id = foe.unwrap();
                let (to, _) = self.rush(from, dir, k.range());
                if to != from {
                    ev.push(Event::Leap(Who::Hero, from, to));
                    self.at = to;
                    self.touch(ev);
                }
                if self.over.is_none() {
                    ev.push(Event::Cast(Who::Hero, s, to, at));
                    self.harm(id, n, way, ev);
                    self.shove(id, dir, push, ev);
                    struck.push(id);
                }
            }
            Skill::Tongue => {
                let id = foe.unwrap();
                let to = self.landing(from, at).unwrap();
                self.get(id).at = to;
                ev.push(Event::Shove(Who::Unit(id), at, to, Crash::None));
                self.sink(id, at, ev);
                self.harm(id, n, way, ev);
                self.daze(id, ev);
                struck.push(id);
            }
            Skill::Blaze => {
                let line = self.fuse(from.ray(at).unwrap(), k.range());
                struck = line.iter().filter_map(|&h| self.unit_at(h)).filter(|u| u.foe()).map(|u| u.id()).collect();
                for &id in &struck {
                    self.harm(id, n, way, ev);
                }
                self.burn(line, ev);
            }
        }
        // Skills that don't hurt by themselves do so with tusks on them.
        if k.has(Gift::Tusks) && k.skill.damage() == 0 {
            struck.iter().for_each(|&id| self.harm(id, 1, Way::Strike, ev));
        }
        if k.has(Gift::Shell) {
            self.block += 3;
        }
        if k.has(Gift::Venom) || slot == 0 && self.hero.boon(Boon::Rot) {
            struck.iter().for_each(|&id| self.sicken(id, ev));
        }
        if k.has(Gift::Ember) {
            let spots = struck.iter().filter_map(|&id| self.unit(id)).map(|u| u.at).collect();
            self.burn(spots, ev);
        }
        Ok(())
    }
    /// Sets ground on fire for two nights. Whoever stands on it feels it when the turn ends.
    /// Fire that burns whoever stands in it at once.
    fn flare(&mut self, spots: Vec<Hex>, ev: &mut Vec<Event>) {
        let hit: Vec<u32> = self.units.iter().filter(|u| u.foe() && spots.contains(&u.at)).map(|u| u.id()).collect();
        self.burn(spots, ev);
        hit.into_iter().for_each(|id| self.harm(id, FLAME, Way::Fire, ev));
    }
    fn burn(&mut self, mut spots: Vec<Hex>, ev: &mut Vec<Event>) {
        spots.retain(|&h| self.board.tile(h).stands() && self.stone(h).is_none());
        self.flames.retain(|f| !spots.contains(&f.0));
        self.flames.extend(spots.iter().map(|&h| (h, 2)));
        if !spots.is_empty() {
            ev.push(Event::Burn(spots));
        }
    }
    pub(crate) fn daze(&mut self, id: u32, ev: &mut Vec<Event>) {
        // Nobody holds an Elder still: it would never get to do anything.
        if self.great_hunt() && self.unit(id).is_some_and(|u| u.crowned && u.foe()) {
            if !ev.iter().any(|e| matches!(e, Event::Hurt(Who::Unit(o), _) if *o == id)) { ev.push(Event::Glance(id, Way::Slam)) }
            return;
        }
        let Some(u) = self.units.iter_mut().find(|u| u.hunter.id == id && u.up() && !u.dazed) else { return };
        (u.dazed, u.blow) = (true, None);
        ev.push(Event::Daze(id));
    }
    fn sicken(&mut self, id: u32, ev: &mut Vec<Event>) {
        if let Some(u) = self.units.iter_mut().find(|u| u.hunter.id == id && u.up()) {
            if u.hunter.takes(Way::Venom) == 0 { return ev.push(Event::Glance(id, Way::Venom)) }
            u.poison = SICK;
        }
    }
    /// Thrown or pushed onto water, thorns, flames or into a pit. `back` is where it came from.
    pub(crate) fn sink(&mut self, id: u32, back: Hex, ev: &mut Vec<Event>) {
        let Some(u) = self.unit(id).filter(|u| u.up()) else { return };
        let (at, big) = (u.at, u.crowned && self.board.goal != Goal::Alpha || u.friend);
        match self.board.tile(at) {
            Tile::Water => {
                self.harm(id, WATER, Way::Slam, ev);
                self.daze(id, ev);
            }
            Tile::Pit => {
                // It hangs on to the edge, or it is gone.
                let edge = if self.taken(back) { self.landing(at, back).unwrap_or(back) } else { back };
                self.get(id).at = edge;
                if big { self.harm(id, FALL, Way::Slam, ev) } else { self.die(id, Way::Slam, ev) }
            }
            Tile::Thorn => self.harm(id, THORN, Way::Slam, ev),
            _ => {}
        }
        if self.burning(at) {
            self.harm(id, FLAME, Way::Fire, ev);
        }
    }
    /// A beast loses HP: double at its weak spot, nothing at all if it was born with the answer.
    pub(crate) fn harm(&mut self, id: u32, n: i32, way: Way, ev: &mut Vec<Event>) {
        let (hand, great) = (self.hand, self.great_hunt());
        let Some(u) = self.units.iter_mut().find(|u| u.hunter.id == id && u.hp > 0).filter(|_| n > 0) else { return };
        // Until it has done its great deed, nothing takes more than half its blood.
        let spare = if great && u.crowned && !u.friend && u.reared < 2 { u.max_hp / 2 } else { 0 };
        if u.hunter.takes(way) == 0 || u.hp <= spare { return ev.push(Event::Glance(id, way)) }
        if u.hunter.takes(way) == 2 { ev.push(Event::Weak(id)) }
        if hand.is_some() { u.by = hand }
        let more = match way {
            Way::Kin if !u.friend && self.hero.boon(Boon::Goad) => n,
            Way::Slam if self.hero.boon(Boon::Landslide) => 2,
            _ => 0,
        };
        let twice = 1 + (u.dazed && !u.friend && self.hero.boon(Boon::Sleepwalk)) as i32;
        let n = ((n + more) * u.hunter.takes(way) * twice).min(u.hp - spare);
        u.hp -= n;
        ev.push(Event::Hurt(Who::Unit(id), n));
        let (lives, foe) = (u.hp > 0, !u.friend);
        if lives {
            if foe && way == Way::Slam && self.hero.boon(Boon::Daze) { self.daze(id, ev) }
            // In the middle of your turn it rears at once. In theirs it waits until all blows have fallen.
            if hand.is_some() { self.rear(id, ev); }
            return;
        }
        if foe { return self.die(id, way, ev) }
        ev.push(Event::Fell(id));
        self.limping.push(id);
        self.units.retain(|u| u.hunter.id != id);
    }
    /// It is dead, and that gives you a breath: 1 AP, now or when the night is over.
    /// Its child learns the last thing you did to it, whatever finished it off. If you never touched it, it learns what did.
    fn die(&mut self, id: u32, way: Way, ev: &mut Vec<Event>) {
        let Some(i) = self.units.iter().position(|u| u.hunter.id == id) else { return };
        let u = self.units.remove(i);
        let way = self.hand.or(u.by).unwrap_or(way);
        let xp = 1 + 2 * u.crowned as i32;
        self.hero.xp += xp;
        self.ap += 1;
        ev.push(Event::Die(id, way, xp));
        if self.hero.boon(Boon::SecondWind) {
            self.rest.iter_mut().for_each(|r| *r = 0);
        }
        let near: Vec<u32> = self.units.iter().filter(|o| o.up() && o.at.dist(u.at) == 1).map(|o| o.id()).collect();
        if self.hero.boon(Boon::Plague) {
            near.iter().filter(|&&o| self.unit(o).is_some_and(|o| o.foe())).copied().collect::<Vec<_>>().into_iter().for_each(|o| self.sicken(o, ev));
        }
        if self.hero.boon(Boon::Pyre) {
            self.flare(u.at.near().filter(|&h| h != self.at).chain([u.at]).collect(), ev);
        }
        let (at, bursts) = (u.at, u.hunter.has(Gift::Venom));
        self.dead.push((u.hunter, way));
        if bursts {
            ev.push(Event::Pop(at));
            for o in near {
                self.harm(o, BURST, Way::Kin, ev);
            }
            if self.at.dist(at) == 1 {
                self.wound(None, BURST, ev);
            }
        }
    }
    /// Pushes a beast. A wall or a body stops it and hurts; water swallows its next turn; ice carries it on.
    pub(crate) fn shove(&mut self, id: u32, dir: usize, n: i32, ev: &mut Vec<Event>) {
        let Some(u) = self.unit(id).filter(|u| u.up() && n > 0) else { return };
        // What can't hurt it can't move it either.
        if self.hand.is_some_and(|w| u.hunter.takes(w) == 0) { return }
        if u.hunter.has(Gift::Shell) {
            return ev.push(Event::Glance(id, Way::Slam));
        }
        let from = u.at;
        let (mut at, mut back, mut crash, mut bump, mut left) = (from, from, Crash::None, None, n);
        while left > 0 {
            let h = at.step(dir);
            let t = self.board.tile(h);
            if !h.valid() || t == Tile::Rock {
                crash = Crash::Solid;
                break;
            }
            if self.taken(h) {
                crash = Crash::Body;
                bump = self.unit_at(h).map(|u| u.id());
                break;
            }
            (back, at) = (at, h);
            left -= 1;
            match t {
                Tile::Water => crash = Crash::Water,
                Tile::Pit => crash = Crash::Pit,
                Tile::Ice => left = left.max(1),
                _ => {}
            }
            if crash != Crash::None {
                break;
            }
        }
        self.get(id).at = at;
        if at != from || crash != Crash::None {
            ev.push(Event::Shove(Who::Unit(id), from, at, crash));
        }
        if at != from {
            self.sink(id, back, ev);
        }
        if matches!(crash, Crash::Solid | Crash::Body) {
            for id in [Some(id), bump].into_iter().flatten() {
                self.harm(id, SLAM, Way::Slam, ev);
            }
            if self.sleeper() == Some(at.step(dir)) { self.rouse(ev) }
            if let Some(b) = bump && self.hero.boon(Boon::Domino) && left > 0 && self.unit(b).is_some_and(|u| u.foe()) {
                self.shove(b, dir, left, ev);
            }
        }
    }
    /// What you came for is done.
    fn decided(&self) -> bool {
        match self.board.goal {
            Goal::Alpha | Goal::Elder | Goal::Hart => !self.units.iter().any(|u| u.foe() && u.crowned),
            Goal::Stones | Goal::Lanterns => self.lit.iter().all(|&l| l),
            Goal::Cage => self.opened,
        }
    }
    fn settle(&mut self, ev: &mut Vec<Event>) {
        if self.over.is_some() { return }
        if self.quest == Quest::Open {
            // With nobody left in the way, the walk there is not worth a turn.
            match self.board.goal {
                Goal::Cage if self.alone() && !self.opened => self.free(ev),
                Goal::Lanterns if self.alone() => {
                    self.lit.fill(true);
                    ev.extend(self.board.sites.iter().map(|&s| Event::Lamp(s, true)));
                }
                Goal::Stones if self.alone() => {
                    ev.extend(self.board.sites.iter().zip(&self.lit).filter(|s| !s.1).map(|s| Event::Break(*s.0)));
                    self.lit.fill(true);
                }
                _ => {}
            }
            if self.decided() {
                self.quest = Quest::Won;
                ev.push(Event::Won);
            }
        }
        if self.quest == Quest::Won && (self.alone() || self.board.goal == Goal::Hart) { self.close(Outcome::Goal, ev) }
    }
    /// AP you will miss next turn, but 2 are always left.
    pub(crate) fn tire(&mut self, n: i32, ev: &mut Vec<Event>) {
        let n = n.min(self.hero.ap - 2 - self.drain);
        if n < 1 { return }
        self.drain += n;
        ev.push(Event::Drain(n));
    }
    pub(crate) fn wound(&mut self, by: Option<u32>, n: i32, ev: &mut Vec<Event>) {
        if self.over.is_some() || n < 1 {
            return;
        }
        let mut n = n;
        if by.is_some() {
            n -= 2 * self.hero.has(Relic::Acorn) as i32;
            if self.hero.wears(Gift::Shell) && !self.eased {
                self.eased = true;
                n -= 2;
            }
            let held = n.clamp(0, self.block);
            self.block -= held;
            n -= held;
        }
        n = n.max(0);
        if n >= self.hero.hp && self.hero.has(Relic::Thread) && !self.used.contains(&Relic::Thread) {
            self.used.push(Relic::Thread);
            ev.push(Event::Relic(Relic::Thread));
            self.hero.hp = self.hero.max_hp;
            return;
        }
        n = n.min(self.hero.hp);
        self.hero.hp -= n;
        ev.push(Event::Hurt(Who::Hero, n));
        self.last = by.filter(|&id| self.unit(id).is_some_and(|u| !u.friend));
        if self.hero.hp == 0 {
            self.close(Outcome::Dead, ev);
        }
    }

    // ---- your beast

    /// Hexes a unit can go to on its own, with the steps. Its own hex is one of them.
    fn roam(&self, me: &Unit) -> (Flood, Vec<(Hex, i32)>) {
        let fly = me.hunter.flies();
        // Nobody walks into thorns or flames on purpose.
        let bad = |h: Hex| !fly && self.board.tile(h) == Tile::Thorn || self.burning(h) && !me.hunter.has(Gift::Ember) || !me.friend && self.spouts.contains(&h);
        let map = self.board.flood(me.at, fly, |h| self.taken(h) && !(fly && h != self.at && self.unit_at(h).is_some()) || bad(h));
        // Your beast keeps off the hexes you need yourself, and nobody sits down in the cage.
        let shut = self.board.goal == Goal::Cage && !self.opened;
        let near = Hex::all()
            .filter(|&h| h == me.at || self.board.tile(h).stands() && !self.taken(h) && !((me.friend || shut) && self.board.sites.contains(&h)))
            .filter_map(|h| map.steps(h).map(|n| (h, n)))
            .filter(|k| k.1 <= me.hunter.speed())
            .collect();
        (map, near)
    }
    /// AP it costs to send your beast.
    pub fn call(&self) -> i32 {
        !self.hero.has(Relic::Horn) as i32
    }
    /// Where your beast can be sent this turn.
    pub fn sends(&self, id: u32) -> Vec<Hex> {
        match self.unit(id) {
            Some(u) if u.friend && !u.sent && !u.dazed && self.ap >= self.call() => self.roam(u).1.into_iter().map(|k| k.0).collect(),
            _ => vec![],
        }
    }
    fn send(&mut self, id: u32, to: Hex, ev: &mut Vec<Event>) -> Result<(), &'static str> {
        let me = self.unit(id).filter(|u| u.friend).ok_or("Not yours.")?.clone();
        if me.dazed {
            return Err("It is stunned.");
        }
        if me.sent {
            return Err("It has had its go.");
        }
        if self.ap < self.call() {
            return Err("Not enough flames.");
        }
        let (map, near) = self.roam(&me);
        if !near.iter().any(|k| k.0 == to) {
            return Err("Too far for it.");
        }
        let blow = self.best(&me, to);
        self.ap -= self.call();
        let u = self.get(id);
        (u.at, u.sent, u.blow) = (to, true, blow);
        if to != me.at {
            ev.push(Event::Walk(Who::Unit(id), map.path(to)));
        }
        let marks = self.marks(self.unit(id).unwrap());
        ev.push(Event::Mark(id, marks));
        Ok(())
    }
    /// The blow of your beast that does the pack the most harm from `at`. It never aims at you.
    fn best(&self, me: &Unit, at: Hex) -> Option<Blow> {
        let kinds = [me.skill(), None];
        let far = 3 + me.elder();
        let all = kinds.into_iter().enumerate().filter(|&(i, k)| i == 1 || k.is_some()).flat_map(|(_, skill)| {
            (0..6).flat_map(move |dir| (1..=if skill == Some(Skill::Pounce) { far } else { 1 }).map(move |far| Blow { skill, dir, far, aim: None }))
        });
        let worth = |b: &Blow| -> i32 {
            let n = self.force(me, *b);
            self.shape(me, at, *b).into_iter().map(|h| match self.unit_at(h).filter(|u| u.id() != me.id()) {
                _ if h == self.at => -1000,
                Some(u) if u.friend => -1000,
                Some(u) => {
                    let n = (n * u.hunter.takes(Way::Kin)).min(u.hp);
                    n * 20 + 60 * (n == u.hp) as i32 + 25 * (b.skill == Some(Skill::Dust) && u.blow.is_some()) as i32
                }
                None => 90 * self.stone(h).is_some() as i32,
            }).sum()
        };
        all.map(|b| (worth(&b), b)).filter(|k| k.0 > 0).max_by_key(|k| (k.0, k.1.skill.is_some(), std::cmp::Reverse(k.1.dir))).map(|k| k.1)
    }

    // ---- the pack

    /// Whoever acts, in order: swift ones first, then by their steps.
    fn queue_of(&self, all: impl Fn(&Unit) -> bool) -> Vec<u32> {
        let mut order: Vec<_> = self.units.iter().filter(|u| all(u)).map(|u| (!u.hunter.has(Gift::Swift), -u.hunter.speed(), u.id())).collect();
        order.sort();
        order.into_iter().map(|k| k.2).collect()
    }
    fn order(&self) -> Vec<u32> {
        self.queue_of(Unit::foe)
    }
    /// The turn ends: the ground acts, every marked blow lands on whoever stands there, then the pack moves and marks again.
    fn end(&mut self, ev: &mut Vec<Event>) {
        self.ap = 0;
        self.ground(ev);
        let asleep: Vec<_> = self.units.iter().filter(|u| u.dazed).map(|u| u.id()).collect();
        for id in self.queue_of(Unit::up) {
            if self.over.is_none() && self.unit(id).is_some_and(Unit::up) {
                self.unleash(id, ev);
            }
        }
        if self.hero.wears(Gift::Venom) {
            let near: Vec<_> = self.units.iter().filter(|u| u.foe() && u.at.dist(self.at) < 3).map(|u| u.id()).collect();
            near.into_iter().for_each(|id| self.sicken(id, ev));
        }
        for id in asleep {
            if self.unit(id).is_some_and(Unit::up) {
                self.get(id).dazed = false;
                ev.push(Event::Wake(id));
            }
        }
        self.perform(ev);
        if self.over.is_none() { self.come(ev) }
        for id in self.order() {
            if !self.hasty && self.over.is_none() && self.unit(id).is_some_and(|u| u.up() && (!u.dazed || self.rears(u))) {
                self.prowl(id, ev);
            }
        }
        if self.turn > self.night && self.over.is_none() {
            ev.push(Event::Dark(DARK));
            self.wound(None, DARK, ev);
        }
        if self.over.is_some() {
            return;
        }
        self.turn += 1;
        self.scent();
        self.well_up();
        self.herd();
        self.veer();
        self.rest.iter_mut().for_each(|r| *r = (*r - 1).max(0));
        for u in self.units.iter_mut().filter(|u| u.friend) {
            (u.sent, u.blow) = (false, None);
        }
        (self.quick, self.walked, self.strode, self.eased) = ([false; 6], false, false, false);
        (self.stride, self.block) = (2 * self.hero.wears(Gift::Swift) as i32, 0);
        // Whoever fell in the night has already given you a breath.
        self.ap += self.hero.ap - self.drain;
        self.drain = 0;
        ev.push(Event::Turn(self.turn));
    }
    /// Venom, springs and flames. They come before the blows, so whoever stands on a spring loses its own.
    fn ground(&mut self, ev: &mut Vec<Event>) {
        if self.poison > 0 {
            self.poison -= 1;
            ev.push(Event::Poison(Who::Hero));
            self.wound(None, 1, ev);
        }
        let sick: Vec<_> = self.units.iter().filter(|u| u.up() && u.poison > 0).map(|u| u.id()).collect();
        for id in sick {
            if self.unit(id).is_none() { continue }
            ev.push(Event::Poison(Who::Unit(id)));
            self.harm(id, 1, Way::Venom, ev);
            if let Some(u) = self.units.iter_mut().find(|u| u.hunter.id == id) { u.poison -= 1 }
        }
        let on = |f: &Self, h: Hex| f.unit_at(h).map(|u| u.id());
        let spouts = std::mem::take(&mut self.spouts);
        if !spouts.is_empty() {
            ev.push(Event::Burst(spouts.clone()));
        }
        for h in spouts {
            if h == self.at {
                self.wound(None, WATER, ev);
            } else if let Some(id) = on(self, h) {
                self.harm(id, WATER, Way::Slam, ev);
                self.daze(id, ev);
            }
        }
        if self.hero.boon(Boon::Wildfire) {
            let new = self.units.iter().filter(|u| u.foe() && !self.burning(u.at) && u.at.near().any(|h| self.burning(h))).map(|u| u.at).collect();
            self.burn(new, ev);
        }
        for (h, _) in self.flames.clone() {
            if h == self.at {
                if self.sore(h) { self.wound(None, FLAME, ev) }
            } else if let Some(id) = on(self, h) {
                self.harm(id, FLAME, Way::Fire, ev);
            }
        }
        self.flames.iter_mut().for_each(|f| f.1 -= 1);
        self.flames.retain(|f| f.1 > 0);
    }
    /// In the grotto the next springs show a turn ahead, near somebody.
    fn well_up(&mut self) {
        self.spouts.clear();
        let foes: Vec<Hex> = self.units.iter().filter(|u| u.foe()).map(|u| u.at).collect();
        if self.board.place != 1 || foes.is_empty() {
            return;
        }
        let c = foes[self.dice.pick(foes.len())].step(self.dice.pick(6));
        let d = self.dice.pick(6);
        for h in [c, c.step(d), c.step((d + 1) % 6)] {
            if self.board.tile(h).stands() && !self.board.sites.contains(&h) {
                self.spouts.push(h);
            }
        }
    }
    /// The hexes a hunter's blow would hit if nothing moved any more.
    pub fn marks(&self, u: &Unit) -> Vec<Hex> {
        u.blow.map_or(vec![], |b| self.shape(u, u.at, b))
    }
    fn shape(&self, u: &Unit, at: Hex, b: Blow) -> Vec<Hex> {
        if matches!(u.reared, 1 | 4) { return self.great(u, at) }
        let body = |h: Hex| h == self.at || self.sleeper() == Some(h) || self.stone(h).is_some() || self.unit_at(h).is_some_and(|o| o.id() != u.id());
        let open = |h: Hex| h.valid() && self.board.tile(h) != Tile::Rock;
        // A straight line that ends at the first body, or runs through all of them.
        let line = |len: i32, through: bool, dry: bool| {
            let mut v = vec![];
            let mut h = at;
            for _ in 0..len {
                h = h.step(b.dir);
                if !open(h) || dry && !u.hunter.flies() && !self.board.tile(h).stands() {
                    break;
                }
                v.push(h);
                if !through && body(h) {
                    break;
                }
            }
            v
        };
        if let Some(prey) = b.aim {
            // Whoever stands on the way there takes it. Rock hides you, and so does distance.
            let prey = match prey {
                Who::Hero => Some(self.at),
                Who::Unit(id) => self.unit(id).filter(|u| u.up()).map(|u| u.at),
            };
            let way = prey.map_or(vec![], |p| at.line(p));
            if way.len() as i32 > u.sight(b.skill) || !way.iter().all(|&h| open(h)) {
                return vec![];
            }
            let n = way.iter().position(|&h| body(h)).map_or(way.len(), |i| i + 1);
            return way[..n].to_vec();
        }
        match b.skill {
            None if u.hunter.range() > 1 => line(u.sight(None), false, false),
            // A spit goes far and stops at the first body, a bite takes two hexes.
            None if u.hunter.has(Gift::Venom) => line(4, false, false),
            None => line(2, true, false),
            Some(Skill::Dust) => line(u.sight(b.skill), false, false),
            Some(Skill::Tongue) => line(4 + u.elder(), false, false),
            Some(Skill::Charge) => line(5 + u.elder(), false, true),
            Some(Skill::Blaze) => line(3 + u.elder(), true, false),
            Some(Skill::Pounce) => {
                let to = (0..b.far).fold(at, |h, _| h.step(b.dir));
                [to, to.step((b.dir + 2) % 6), to.step((b.dir + 4) % 6)].into_iter().filter(|&h| open(h)).collect()
            }
            _ => Hex::all().filter(|&h| (1..=1 + u.elder()).contains(&h.dist(at)) && open(h)).collect(),
        }
    }
    pub fn force(&self, u: &Unit, b: Blow) -> i32 {
        u.hunter.bite() + matches!(b.skill, Some(Skill::Pounce | Skill::Quake | Skill::Charge)) as i32
    }
    /// A marked blow lands.
    fn unleash(&mut self, id: u32, ev: &mut Vec<Event>) {
        let me = self.unit(id).unwrap().clone();
        let Some(mut b) = me.blow else { return };
        if me.rages() { return self.rage(&me, ev) }
        let mut marks = self.shape(&me, me.at, b);
        let n = self.force(&me, b);
        let who = Who::Unit(id);
        self.get(id).blow = None;
        let Some(&last) = marks.last() else { return };
        if b.aim.is_some() {
            b.dir = me.at.closest(last);
        }
        match b.skill {
            None | Some(Skill::Dust) => {
                let at = if b.aim.is_some() { last } else { marks[0] };
                let mut from = me.at;
                if b.aim.is_some() && me.hunter.range() == 1 {
                    // It runs up to you first.
                    from = marks[..marks.len() - 1].iter().rev().copied().find(|&h| self.board.tile(h).stands() && !self.taken(h)).unwrap_or(me.at);
                    if from != me.at { ev.push(Event::Leap(who, me.at, from)) }
                    self.get(id).at = from;
                    marks = vec![last];
                }
                ev.push(match b.skill {
                    Some(s) => Event::Cast(who, s, from, at),
                    None => Event::Strike(who, from, at),
                });
                if b.skill.is_some() && last == self.at {
                    self.tire(1 + me.elder(), ev);
                } else if b.skill.is_some() && let Some(o) = self.unit_at(last).map(|o| o.id()) {
                    self.daze(o, ev);
                }
            }
            Some(Skill::Tongue) => {
                ev.push(Event::Cast(who, Skill::Tongue, me.at, last));
                let to = self.landing(me.at, last).unwrap_or(last);
                if last == self.at {
                    if to != last && !self.hero.wears(Gift::Shell) {
                        self.at = to;
                        ev.push(Event::Shove(Who::Hero, last, to, Crash::None));
                        self.touch(ev);
                    }
                    return self.land(id, self.at, n, b.dir, ev);
                }
                if let Some((o, heavy)) = self.unit_at(last).map(|o| (o.id(), o.hunter.has(Gift::Shell))) {
                    let to = if heavy { last } else { to };
                    if to != last {
                        self.get(o).at = to;
                        ev.push(Event::Shove(Who::Unit(o), last, to, Crash::None));
                        self.sink(o, last, ev);
                    }
                    if self.unit(o).is_some() {
                        self.land(id, to, n, b.dir, ev);
                    }
                    return;
                }
            }
            Some(Skill::Charge) => {
                let hit = Some(last).filter(|&h| self.taken(h));
                let to = if hit.is_none() { last } else { marks.iter().rev().nth(1).copied().unwrap_or(me.at) };
                self.get(id).at = to;
                ev.push(Event::Leap(who, me.at, to));
                ev.push(Event::Cast(who, Skill::Charge, to, hit.unwrap_or(to.step(b.dir))));
                let Some(h) = hit else {
                    // Nobody in the way: it runs itself dizzy.
                    return self.daze(id, ev);
                };
                let other = self.unit_at(h).map(|u| u.id());
                self.land(id, h, n, b.dir, ev);
                if h == self.at && self.over.is_none() {
                    self.shove_hero(b.dir, 2, ev);
                } else if let Some(o) = other {
                    self.shove(o, b.dir, 2, ev);
                }
                return;
            }
            Some(Skill::Pounce) => {
                let near = (1..b.far).fold(me.at, |h, _| h.step(b.dir));
                let ok = |h: Hex| h == me.at || !self.taken(h) && self.board.tile(h).stands();
                let to = if ok(near) { near } else { self.landing(marks[0], me.at).unwrap_or(me.at) };
                self.get(id).at = to;
                if to != me.at {
                    ev.push(Event::Leap(who, me.at, to));
                }
                ev.push(Event::Cast(who, Skill::Pounce, to, marks[0]));
            }
            Some(Skill::Blaze) => {
                ev.push(Event::Cast(who, Skill::Blaze, me.at, last));
                self.burn(marks.clone(), ev);
            }
            Some(s) => ev.push(Event::Cast(who, s, me.at, me.at)),
        }
        // The farthest first, or a victim pushed along would be hit again.
        marks.sort_by_key(|h| -h.dist(me.at));
        for h in marks {
            self.land(id, h, n, me.at.toward(h), ev);
        }
    }
    /// Whoever stands on `h` takes it: you, the fire, a stone or another hunter.
    pub(crate) fn land(&mut self, by: u32, h: Hex, n: i32, dir: usize, ev: &mut Vec<Event>) {
        let Some(me) = self.unit(by).filter(|_| self.over.is_none()).cloned() else { return };
        if self.sleeper() == Some(h) {
            return self.rouse(ev);
        }
        if let Some(i) = self.stone(h) {
            self.lit[i] = true;
            ev.push(Event::Break(h));
        } else if h == self.at {
            self.bite(by, n, dir, ev);
        } else if let Some(o) = self.unit_at(h).filter(|o| o.id() != by).map(|o| o.id()) {
            self.harm(o, n, Way::Kin, ev);
            if me.hunter.has(Gift::Venom) {
                self.sicken(o, ev);
            }
            if me.hunter.has(Gift::Tusks) {
                self.shove(o, dir, 1, ev);
            }
        } else {
            return;
        }
        if me.hunter.has(Gift::Ember) && self.over.is_none() {
            self.burn(vec![h], ev);
        }
    }
    /// A hit on the hero, with whatever the hunter's traits add.
    fn bite(&mut self, id: u32, n: i32, dir: usize, ev: &mut Vec<Event>) {
        if self.hero.wears(Gift::Tusks) {
            self.harm(id, SPINES, Way::Strike, ev);
            if self.unit(id).is_none() || self.over.is_some() { return }
        }
        self.wound(Some(id), n, ev);
        let Some(u) = self.unit(id).filter(|_| self.over.is_none()).cloned() else { return };
        if u.hunter.has(Gift::Venom) {
            self.poison = SICK;
        }
        if u.hunter.has(Gift::Tusks) {
            self.shove_hero(dir, 1, ev);
        }
    }
    pub(crate) fn shove_hero(&mut self, dir: usize, n: i32, ev: &mut Vec<Event>) {
        if self.hero.wears(Gift::Shell) {
            return;
        }
        let from = self.at;
        let (mut crash, mut left) = (Crash::None, n);
        while left > 0 {
            let h = self.at.step(dir);
            match self.board.tile(h) {
                t if !h.valid() || t == Tile::Rock || self.taken(h) => {
                    crash = Crash::Solid;
                    break;
                }
                // You catch the edge.
                Tile::Pit => {
                    crash = Crash::Pit;
                    break;
                }
                t => {
                    self.at = h;
                    left -= 1;
                    if t == Tile::Water {
                        crash = Crash::Water;
                        break;
                    }
                    if t == Tile::Ice {
                        left = left.max(1);
                    }
                }
            }
        }
        if self.at != from || crash == Crash::Pit {
            ev.push(Event::Shove(Who::Hero, from, self.at, crash));
            match crash {
                Crash::Water => self.wound(None, WATER, ev),
                Crash::Pit => self.wound(None, FALL, ev),
                _ => {}
            }
            if self.over.is_none() && self.at != from {
                self.touch(ev);
            }
        }
    }
    /// Moves to where its next blow threatens its prey most, and marks it.
    fn prowl(&mut self, id: u32, ev: &mut Vec<Event>) {
        let me = self.unit(id).unwrap().clone();
        if self.rear(id, ev) { return }
        if me.hunter.body == Body::Hart && me.reared == 2 { self.get(id).reared = 3 }
        // You, or your beast when it is right in the way.
        let mine = self.units.iter().filter(|u| u.up() && u.friend && u.at.dist(me.at) < 3).map(|u| (u.at, 2));
        let prey = [(self.at, 0)].into_iter().chain(mine).min_by_key(|&(h, n)| h.dist(me.at) + n).unwrap().0;
        let fly = me.hunter.flies();
        let (map, near) = self.roam(&me);
        let red: Vec<Hex> = self.units.iter().filter(|u| u.id() != id).flat_map(|u| self.marks(u)).collect();
        let site = self.next_site().unwrap_or(prey);
        // Goaded, they strike whoever is in the way.
        let care = if self.hero.boon(Boon::Goad) { 0 } else { 14 };
        let mut best: Option<(i32, Hex, Option<Blow>)> = None;
        for &(h, n) in &near {
            for b in self.aims(&me, h, prey) {
                let marks = self.shape(&me, h, b);
                if !marks.contains(&prey) {
                    continue;
                }
                // Hexes you could step to that nobody covers yet; friends that would be hit.
                let cover = marks.iter().filter(|&&m| m != prey && m.dist(self.at) <= 2 && !self.taken(m) && !red.contains(&m)).count() as i32;
                let friends = marks.iter().filter(|&&m| self.sleeper() == Some(m) || self.unit_at(m).is_some_and(|u| u.foe() && u.id() != id && u.hunter.takes(Way::Kin) > 0)).count() as i32;
                let place = if me.hunter.range() > 1 { 3 * h.dist(prey).min(2) } else { 4 * (h.dist(self.at) == 1) as i32 - h.dist(site) };
                let v = 3 * self.force(&me, b) + 4 * cover - care * friends - 18 * red.contains(&h) as i32 + place;
                let key = (v * 10 - n, h, Some(b));
                if best.as_ref().is_none_or(|o| (key.0, std::cmp::Reverse(key.1)) > (o.0, std::cmp::Reverse(o.1))) {
                    best = Some(key);
                }
            }
        }
        let (to, blow) = best.map(|b| (b.1, b.2)).unwrap_or_else(|| {
            let lamp = |h: Hex| self.board.goal == Goal::Lanterns && self.board.sites.iter().zip(&self.lit).any(|(s, &l)| l && *s == h && !self.snuffed.contains(s));
            let way = self.board.flood(prey, fly, |h| !fly && self.board.tile(h) == Tile::Thorn);
            let cut = |h: Hex| if prey == self.at { h.dist(site) } else { 0 };
            let to = near.iter().min_by_key(|&&(h, n)| (!lamp(h), red.contains(&h), way.steps(h).unwrap_or(40 + h.dist(prey)) * 2 + cut(h), n, h));
            (to.map_or(me.at, |k| k.0), None)
        });
        self.get(id).at = to;
        if to != me.at {
            ev.push(Event::Walk(Who::Unit(id), map.path(to)));
        }
        if self.board.goal == Goal::Lanterns && let Some(i) = self.board.sites.iter().position(|&s| s == to).filter(|&i| self.lit[i] && !self.snuffed.contains(&to)) {
            self.lit[i] = false;
            self.snuffed.push(to);
            ev.push(Event::Lamp(to, false));
        }
        if let Some(b) = blow {
            self.get(id).blow = Some(b);
            ev.push(Event::Mark(id, self.marks(self.unit(id).unwrap())));
        }
    }
    /// The blows that could reach `prey` from `at`.
    fn aims(&self, me: &Unit, at: Hex, prey: Hex) -> impl Iterator<Item = Blow> {
        let far = at.dist(prey);
        let ray = at.ray(prey);
        let kinds = match me.hunter.body {
            Body::Hart => [None, Some(Skill::Quake), Some(Skill::Charge)],
            _ => [None, me.skill(), None],
        };
        let elder = me.elder();
        let aim = if prey == self.at { Some(Who::Hero) } else { self.unit_at(prey).map(|u| Who::Unit(u.id())) };
        kinds.into_iter().enumerate().filter(|&(i, k)| i == 0 || k.is_some()).filter_map(move |(_, skill)| match skill {
            Some(Skill::Quake) => (far <= 1 + elder).then_some(Blow { skill, dir: 0, far, aim: None }),
            Some(Skill::Pounce) => ray.filter(|_| far <= 3 + elder).map(|dir| Blow { skill, dir, far, aim: None }),
            // A moth needs no straight line: it aims at somebody, and the shot follows.
            // A swift one runs after you, too.
            _ if me.hunter.range() > 1 || skill.is_none() && me.hunter.has(Gift::Swift) => (far <= me.sight(skill)).then_some(Blow { skill, dir: at.closest(prey), far, aim }),
            _ => ray.map(|dir| Blow { skill, dir, far, aim: None }),
        })
    }

    /// Plays the coming night on a copy. Exact, because nothing in a fight is random.
    pub fn forecast(&self) -> Forecast {
        self.night_of(true)
    }
    /// `whole` also lets the pack move and mark again. Bots skip that when they only want the harm: it is most of the work.
    pub fn night_of(&self, whole: bool) -> Forecast {
        let mut after = self.clone();
        after.hasty = !whole;
        let mut events = vec![];
        if after.over.is_none() {
            after.end(&mut events);
            after.settle(&mut events);
        }
        Forecast { loss: self.hero.hp - after.hero.hp, events, after }
    }
    /// The state after an action, or `None` when it isn't legal.
    pub fn after(&self, a: Act) -> Option<Fight> {
        let mut f = self.clone();
        f.act(a).ok()?;
        Some(f)
    }
}
