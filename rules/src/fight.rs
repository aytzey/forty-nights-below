use crate::*;
use serde::{Deserialize, Serialize};

pub const THORN: i32 = 3;
pub const WATER: i32 = 6;
pub const SLAM: i32 = 4;
/// Burning ground, on entering it and at the end of a turn on it.
pub const FLAME: i32 = 3;
/// What the running dark takes from whoever it swallows, in `Goal::Flight`.
pub const SWALLOW: i32 = 10;
/// A fall into a pit, for you and for hunters too big to be lost in it.
pub const FALL: i32 = 10;
/// What sparing heals when the hunter has nothing new to teach.
pub const MERCY: i32 = 3;
/// The answer to a lesson you don't want: you heal instead.
pub const KEEP: usize = 9;
/// Turns before dark. The fire has to last exactly that long.
pub const NIGHT: i32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Who {
    Hero,
    Unit(u32),
    Fire,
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
    /// A hunter marks the hexes it will hit tomorrow night.
    Mark(u32, Vec<Hex>),
    /// Who, HP lost.
    Hurt(Who, i32),
    Heal(i32),
    Poison(Who),
    Drain(i32),
    Daze(u32),
    Wake(u32),
    Kneel(u32),
    /// Your beast can't go on and limps home.
    Fell(u32),
    /// Your beast throws itself in front of the blow of this hunter.
    Shield(u32, u32),
    Finished(u32, i32),
    Spared(u32, Option<Known>),
    Lamp(Hex, bool),
    /// A standing stone breaks.
    Break(Hex),
    /// The cage opens and somebody small steps out.
    Free(u32, Hex),
    Lift(Hex),
    /// These hexes burn from now on.
    Burn(Vec<Hex>),
    /// Springs burst.
    Burst(Vec<Hex>),
    /// The night has swallowed so many columns.
    Swallow(i32),
    Relic(Relic),
    /// A hare is eaten: who, where, and whether the hunter grew an age.
    Eat(u32, Hex, bool),
    /// The next `Hurt` hits an open hunter and counts double.
    Bare(u32),
    /// It stands open until the end of your next turn.
    Crack(u32),
    /// You opened a chest.
    Loot(Hex),
    /// You used something from your pockets.
    Tool(Tool, Hex),
    Dark(i32),
    Turn(i32),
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
    /// Somebody comes out of the burrow, or can't.
    Emerge(u32, Hex),
    Stuck(Hex),
    /// The duel is over and nobody has won it.
    Parted,
    /// An Elder has lost half its blood and marks what only it can do. Then it does it.
    Rear(u32, Vec<Hex>),
    Great(u32, Vec<Hex>),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Goal,
    /// The fire died, or nobody is left to break the stones. The way down stays open, without the relic.
    Failed,
    Dead,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Walk(Hex),
    Use(usize, Hex),
    /// Something from your pockets, for no action points.
    Tool(usize, Hex),
    /// For 1 AP your beast goes there and marks its next blow. Once a turn.
    Send(u32, Hex),
    Finish,
    /// Which learned skill to give up when both places are taken. `KEEP` learns nothing.
    Spare(usize),
    End,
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
    #[serde(default)]
    pub aim: Option<Who>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Unit {
    pub hunter: Hunter,
    pub at: Hex,
    pub hp: i32,
    pub max_hp: i32,
    #[serde(default)]
    pub blow: Option<Blow>,
    /// A stunned hunter has lost its blow and holds nobody.
    pub dazed: bool,
    pub crowned: bool,
    /// It fights for you.
    pub friend: bool,
    /// Your beast has had its go this turn.
    pub sent: bool,
    pub poison: i32,
    /// Nights it still stands open.
    #[serde(default)]
    pub broken: i32,
    /// What poison does to it for the rest of the valley, with Rot.
    #[serde(default)]
    pub rot: i32,
    /// Which of two packs it runs with.
    #[serde(default)]
    pub side: u8,
    /// An Elder at half its blood: 1 once it has reared, 2 when that is behind you.
    #[serde(default)]
    pub reared: u8,
}
impl Unit {
    pub fn new(hunter: Hunter, at: Hex, friend: bool) -> Self {
        let max_hp = hunter.max_hp();
        Self { hunter, at, hp: max_hp, max_hp, blow: None, dazed: false, crowned: false, friend, sent: false, poison: 0, broken: 0, rot: 0, side: 0, reared: 0 }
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
    /// Open: slammed into something, stunned, or hit by another beast. The next hit counts double and closes it.
    pub fn open(&self) -> bool {
        !self.friend && self.broken > 0
    }
    fn elder(&self) -> i32 {
        (self.hunter.stage() == 2) as i32
    }
    /// How far a shot or a cloud of dust goes.
    fn sight(&self, skill: Option<Skill>) -> i32 {
        self.hunter.range() + skill.is_some() as i32
    }
    /// Too big to be lost in a pit.
    pub(crate) fn big(&self) -> bool {
        self.crowned || self.hunter.body == Body::Hart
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
    pub pack: Vec<Hunter>,
    /// Your beast, and whether it still limps.
    pub beast: Option<(Hunter, bool)>,
    pub other: Option<(Hunter, bool)>,
    /// Who sits in the cage.
    pub cub: Option<Hunter>,
    /// Somebody you once let go, who stands with you here.
    pub guest: Option<Hunter>,
    /// The hunters have already marked their first blows when you arrive.
    pub ready: bool,
    pub scene: Option<Scene>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Fight {
    pub board: Board,
    pub hero: Hero,
    pub at: Hex,
    pub units: Vec<Unit>,
    pub turn: i32,
    pub ap: i32,
    pub poison: i32,
    pub drain: i32,
    /// Free steps left this turn, and whether Stride has given its one.
    pub stride: i32,
    #[serde(default)]
    pub strode: bool,
    /// Rest left on each skill of the bar.
    pub rest: Vec<i32>,
    /// The Seed is in your hands, or the cage is open.
    pub carrying: bool,
    /// Lanterns that burn, stones that are broken.
    pub lit: Vec<bool>,
    pub fire: i32,
    pub max_fire: i32,
    /// Beaten hunters waiting for your word.
    pub kneeling: Vec<u32>,
    pub used: Vec<Relic>,
    /// Lanterns the pack has put out; each goes out only once.
    pub snuffed: Vec<Hex>,
    /// Hexes that burst when the turn ends.
    pub spouts: Vec<Hex>,
    /// Burning hexes and the nights they last.
    pub flames: Vec<(Hex, i32)>,
    pub cub: Option<Hunter>,
    pub depth: i32,
    /// Turns before the dark begins to hurt.
    pub night: i32,
    pub over: Option<Outcome>,
    /// Every hunter finished here.
    pub finished: Vec<Hunter>,
    /// Hunters that left the board alive.
    pub spared: Vec<Hunter>,
    /// Beasts of yours that could not go on.
    pub limping: Vec<u32>,
    /// The last hunter that hit you.
    pub last: Option<u32>,
    /// Beasts that would take the blow that brings you down, and whether one just has.
    #[serde(default)]
    pub brave: Vec<u32>,
    #[serde(default)]
    pub shielded: bool,
    #[serde(default)]
    pub block: i32,
    /// Moon-hares: whoever eats one grows on the spot.
    #[serde(default)]
    pub hares: Vec<Hex>,
    #[serde(default)]
    pub eaten: i32,
    #[serde(skip)]
    hasty: bool,
    /// The one with the crown.
    #[serde(default)]
    pub first: Option<u32>,
    /// Things that happen once a turn: a swift skill per slot, the first feint, the first goad, a walk.
    #[serde(default)]
    pub quick: [bool; 5],
    #[serde(default)]
    pub feinted: bool,
    #[serde(default)]
    pub goaded: bool,
    #[serde(default)]
    pub walked: bool,
    /// Closed chests, and how many you have opened.
    pub chests: Vec<Hex>,
    pub looted: i32,
    /// Springs burst here, whatever the place.
    flood: bool,
    /// Your first hit is still to come.
    pub fresh: bool,
    #[serde(default)]
    pub play: Option<Play>,
    /// Hunters the scene has beaten, what it took from you, and hunters beaten by the other pack.
    #[serde(default)]
    pub tally: [i32; 3],
    pub(crate) dice: Dice,
}

/// What ending the turn would do.
#[derive(Clone, Debug)]
pub struct Forecast {
    pub events: Vec<Event>,
    pub after: Fight,
    pub loss: i32,
    pub fire_loss: i32,
}

impl Fight {
    pub fn new(hero: Hero, depth: i32, board: Board, cast: Cast, rng: &mut Dice) -> Self {
        let mut free: Vec<Hex> = Hex::all()
            .filter(|&h| (board.tile(h) == Tile::Ground || board.shape > 8 && board.tile(h) == Tile::Ice) && h.dist(board.start) >= if depth == 1 && board.shape < 9 { 4 } else { 3 } && h != board.gate && !board.sites.contains(&h))
            .collect();
        rng.shuffle(&mut free);
        let post = board.sites.last().copied().unwrap_or(Hex(6, 3));
        let mut units: Vec<Unit> = vec![];
        for (i, hunter) in cast.pack.into_iter().enumerate() {
            let want = |h: Hex| {
                let gap = units.iter().map(|u| u.at.dist(h)).min().unwrap_or(9).min(3);
                let place = match hunter.body {
                    Body::Shell | Body::Toad => -h.dist(post),
                    Body::Moth => h.0 / 2,
                    Body::Fox | Body::Newt => -(h.1 - 2).abs().min(1) - h.0 / 3,
                    Body::Boar => -(h.dist(board.start) - 5).abs(),
                    Body::Hart => -h.dist(board.gate) * 4,
                };
                gap * 4 + place
            };
            let k = (0..free.len()).max_by_key(|&k| (want(free[k]), k)).unwrap();
            let mut u = Unit::new(hunter, free.swap_remove(k), false);
            u.crowned = matches!(board.goal, Goal::Alpha | Goal::Elder) && i == 0;
            if u.crowned && board.goal == Goal::Elder {
                // The body of an Elder decides how it fights, not how long. Only a moth stays frail.
                let base = if u.hunter.body == Body::Moth { u.max_hp } else { 20 * (100 + 55 * (u.hunter.level - 1)) / 100 };
                u.max_hp = base * 13 / 10;
                u.hp = u.max_hp;
            }
            units.push(u);
        }
        let first = units.iter().find(|u| u.crowned).map(|u| u.id());
        let max_fire = 18 + 11 * depth;
        let mut f = Self {
            at: board.start,
            units,
            turn: 1,
            ap: hero.ap + hero.sum(Line::Haste),
            block: if hero.has(Relic::Thorns) { 0 } else { hero.sum(Line::Guard) },
            chests: vec![],
            looted: 0,
            flood: false,
            fresh: true,
            poison: 0,
            drain: 0,
            stride: 0,
            strode: false,
            rest: vec![0; 5],
            quick: [false; 5],
            feinted: false,
            goaded: false,
            walked: false,
            carrying: false,
            lit: vec![false; board.sites.len()],
            fire: max_fire,
            max_fire,
            kneeling: vec![],
            used: vec![],
            over: None,
            finished: vec![],
            spared: vec![],
            limping: vec![],
            brave: vec![],
            shielded: false,
            last: None,
            hares: vec![],
            eaten: 0,
            hasty: false,
            first,
            spouts: vec![],
            flames: vec![],
            cub: cast.cub,
            board,
            night: NIGHT - 2 * hero.has(Relic::Dial) as i32 + hero.sum(Line::Lamp),
            hero,
            depth,
            snuffed: vec![],
            play: None,
            tally: [0; 3],
            dice: Dice(rng.draw()),
        };
        if let Some((beast, limps)) = cast.beast {
            f.join(beast, f.at, limps);
        }
        if let Some((beast, limps)) = cast.other {
            f.join(beast, f.at, limps);
        }
        if let Some(guest) = cast.guest {
            f.join(guest, f.at, false);
        }
        f.hop();
        if let Some(s) = cast.scene { f.set(s) }
        if cast.ready && f.board.goal != Goal::Fire {
            for id in f.order() {
                f.prowl(id, &mut vec![]);
            }
            f.well_up();
        }
        f
    }
    /// A moon-hare comes out near you when there is none. Hunters that eat one grow an age.
    fn hop(&mut self) {
        if !self.hares.is_empty() || self.board.goal == Goal::Hart || self.alone() || self.plays(Scene::Duel) || self.plays(Scene::Edge) {
            return;
        }
        let gone = self.swallowed().1 + 2 * (self.board.goal == Goal::Flight) as i32;
        let mut all: Vec<Hex> = Hex::all()
            .filter(|&h| !self.taken(h) && !self.chests.contains(&h) && self.board.tile(h) == Tile::Ground && !self.burning(h) && !self.spouts.contains(&h) && !self.play.as_ref().is_some_and(|p| p.hexes.contains(&h)) && !self.board.sites.contains(&h) && h != self.board.gate && h.dist(self.at) >= 2 && h.0 >= gone)
            .collect();
        all.sort_by_key(|&h| {
            let foe = self.units.iter().filter(|u| u.foe()).map(|u| u.at.dist(h)).min().unwrap_or(9).min(3);
            (4 * (h.dist(self.at) - 2).abs() - 2 * foe, self.dice.0 ^ (h.idx() as u64 * 7919))
        });
        // It never moves, so it must not wall off a goal.
        let spot = all.into_iter().find(|&h| {
            let map = self.board.flood(self.at, false, |o| o == h, |_| false);
            self.board.sites.iter().chain([&self.board.gate]).all(|&s| map.steps(s).is_some())
        });
        self.hares.extend(spot);
    }
    /// The very first valley opens in the middle of things: two hunters have you between them, and stepping aside makes them hit each other.
    /// Alpha first. Bodies, where they stand and where they look; whoever looks at you has marked you.
    pub fn scene(class: Class) -> (Hex, [(Body, Hex, usize); 3], &'static [Hex]) {
        match class {
            Class::Lal => (Hex(3, 3), [(Body::Shell, Hex(2, 3), 0), (Body::Fox, Hex(4, 3), 3), (Body::Moth, Hex(7, 1), 3)], &[Hex(5, 1), Hex(1, 1), Hex(5, 5), Hex(8, 4), Hex(8, 2), Hex(2, 5)]),
            Class::Boran => (Hex(3, 3), [(Body::Toad, Hex(4, 3), 3), (Body::Fox, Hex(2, 3), 0), (Body::Moth, Hex(7, 5), 3)], &[Hex(5, 5), Hex(1, 1), Hex(5, 1), Hex(7, 3), Hex(8, 5), Hex(2, 5)]),
            Class::Saye => (Hex(3, 3), [(Body::Boar, Hex(6, 2), 3), (Body::Toad, Hex(4, 3), 3), (Body::Fox, Hex(2, 3), 0)], &[Hex(5, 5), Hex(1, 1), Hex(4, 1), Hex(7, 4), Hex(8, 1), Hex(1, 5)]),
        }
    }
    /// Turns the pack into the scene's and puts everybody in place.
    pub fn set_scene(&mut self) {
        let (at, cast, rocks) = Self::scene(self.hero.class);
        self.board.tiles.fill(Tile::Ground);
        for h in rocks {
            self.board.tiles[h.idx()] = Tile::Rock;
        }
        (self.at, self.board.start) = (at, at);
        self.hares = match self.hero.class {
            Class::Lal => vec![Hex(5, 4)],
            Class::Boran => vec![Hex(5, 2)],
            Class::Saye => vec![Hex(4, 5)],
        };
        for (i, (u, (body, at, _))) in self.units.iter_mut().zip(cast).enumerate() {
            let hunter = Hunter { body, ..u.hunter.clone() };
            *u = Unit { crowned: i == 0, ..Unit::new(hunter, at, false) };
        }
        for i in 0..cast.len() {
            let u = &self.units[i];
            let far = u.at.dist(at);
            let aim = (u.hunter.range() > 1).then_some(Who::Hero);
            let b = Blow { skill: None, dir: cast[i].2, far, aim };
            if self.shape(u, u.at, b).contains(&at) {
                self.units[i].blow = Some(b);
            }
        }
        // Mina's beast stands apart, and whoever is nearest has marked it.
        let Some(k) = self.units.iter().position(|u| u.friend) else { return };
        let (spot, by) = [(Hex(6, 3), 2), (Hex(6, 3), 2), (Hex(5, 2), 0)][self.hero.class as usize];
        self.units[k].at = spot;
        let (hunter, prey) = (&self.units[by], self.units[k].id());
        let aim = (hunter.hunter.range() > 1).then_some(Who::Unit(prey));
        let blows = (0..6).map(|dir| Blow { skill: None, dir, far: hunter.at.dist(spot), aim });
        self.units[by].blow = blows.into_iter().find(|&b| self.shape(hunter, hunter.at, b).contains(&spot));
    }
    /// What colder descents change inside a fight.
    pub fn cold(&mut self, n: usize) {
        self.night -= (n > 3 && !self.plays(Scene::Duel)) as i32;
        for u in self.units.iter_mut().filter(|u| n > 4 && u.foe() && u.big() && self.board.goal != Goal::Alpha) {
            u.max_hp = u.max_hp * 4 / 3;
            u.hp = u.max_hp;
        }
    }
    /// Somebody of yours steps onto the board beside `h`.
    fn join(&mut self, hunter: Hunter, h: Hex, limps: bool) -> Option<Hex> {
        let at = (1..4).find_map(|r| {
            Hex::all().filter(|&n| n.dist(h) == r && !self.taken(n) && self.board.tile(n) == Tile::Ground && !self.board.sites.contains(&n)).max_by_key(|n| n.0)
        })?;
        let mut u = Unit::new(hunter, at, true);
        u.max_hp += self.hero.sum(Line::Nurse);
        u.hp = if limps { u.max_hp / 2 } else { u.max_hp };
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
        h == self.at || self.unit_at(h).is_some() || self.fire_at() == Some(h) || self.stone(h).is_some() || self.hares.contains(&h) || self.sleeper() == Some(h)
    }
    /// Your own beasts make way for you, but you can't stop on them.
    fn yours(&self, h: Hex) -> bool {
        self.unit_at(h).is_some_and(|u| u.friend)
    }
    pub fn fire_at(&self) -> Option<Hex> {
        (self.board.goal == Goal::Fire).then(|| self.board.sites[0])
    }
    /// The standing stone on `h` that nobody has broken yet.
    pub fn stone(&self, h: Hex) -> Option<usize> {
        self.board.sites.iter().position(|&s| self.board.goal == Goal::Stones && s == h).filter(|&i| !self.lit[i])
    }
    pub fn burning(&self, h: Hex) -> bool {
        self.flames.iter().any(|f| f.0 == h)
    }
    /// Columns the running dark holds now, and after this turn.
    pub fn swallowed(&self) -> (i32, i32) {
        // What moves the dark forward or back moves this one too, but never more than a column ahead of your first turn.
        let n = |t: i32| if self.board.goal == Goal::Flight { (2 * (t + NIGHT - self.night) - 1).min(3 * t - 2).clamp(0, COLS) } else { 0 };
        (n(self.turn - 1), n(self.turn))
    }
    /// What the running dark takes from you. Hunters always lose all of `SWALLOW`.
    pub fn swallow_loss(&self) -> i32 {
        SWALLOW
    }
    /// Where the goal wants the hero to go next.
    pub fn next_site(&self) -> Option<Hex> {
        let near = |mut i: Vec<usize>| {
            i.sort_by_key(|&i| self.board.sites[i].dist(self.at));
            i.first().map(|&i| self.board.sites[i])
        };
        match self.board.goal {
            Goal::Seed | Goal::Cage if !self.carrying => Some(self.board.sites[0]),
            Goal::Seed | Goal::Cage | Goal::Flight => Some(self.board.gate),
            Goal::Lanterns | Goal::Stones => near((0..self.lit.len()).filter(|&i| !self.lit[i]).collect()),
            Goal::Fire => self.fire_at(),
            Goal::Alpha | Goal::Elder | Goal::Hart => self.units.iter().find(|u| u.big()).map(|u| u.at),
        }
    }

    // ---- the hero

    /// Every hex you can walk to, with its price.
    pub fn reach(&self) -> Vec<(Hex, i32)> {
        let ways = self.ways();
        Hex::all().filter_map(|h| Some((h, self.pick(&ways, h)?.0))).filter(|&(h, n)| h != self.at && n <= self.ap).collect()
    }
    /// With nobody left to fight, your beast makes room on the hex you still need.
    fn yields(&self, h: Hex) -> bool {
        self.yours(h) && self.alone() && self.next_site() == Some(h)
    }
    /// The price and the hexes of the walk to `to`.
    pub fn route(&self, to: Hex) -> Option<(i32, Vec<Hex>)> {
        let ways = self.ways();
        let (n, way) = self.pick(&ways, to)?;
        Some((n, way.path(to)))
    }
    /// What colder nights and the past bring to a valley before you act: so many chests, and a twist.
    pub fn furnish(&mut self, chests: usize, twist: Option<Twist>) {
        let free = |f: &Self| {
            let gone = 3 * (f.board.goal == Goal::Flight) as i32;
            Hex::all().filter(move |&h| f.board.tile(h) == Tile::Ground && !f.taken(h) && !f.chests.contains(&h) && !f.play.as_ref().is_some_and(|p| p.scene == Scene::Burrow && p.hexes.contains(&h)) && !f.board.sites.contains(&h) && h != f.board.gate && h.dist(f.at) >= 2 && h.0 >= gone).collect::<Vec<_>>()
        };
        match twist {
            Some(Twist::Early) => self.night = (self.night - 2).max(2),
            Some(Twist::Late) => self.night += 2,
            Some(Twist::Flood) => {
                self.flood = true;
                self.well_up();
            }
            Some(Twist::Thorns) => {
                let mut all = free(self);
                self.dice.shuffle(&mut all);
                all.iter().take(9).for_each(|h| self.board.tiles[h.idx()] = Tile::Thorn);
            }
            Some(Twist::Embers) => {
                let mut all = free(self);
                self.dice.shuffle(&mut all);
                // It burns longer than any night lasts.
                self.flames.extend(all.into_iter().take(6).map(|h| (h, 99)));
            }
            Some(Twist::Warren) => {
                for _ in 0..2 {
                    let all = free(self);
                    let h = all[self.dice.pick(all.len())];
                    self.hares.push(h);
                }
            }
            _ => {}
        }
        for _ in 0..chests + 2 * (twist == Some(Twist::Hoard)) as usize {
            // Off the straight way: a chest is a detour.
            let goal = self.next_site().unwrap_or(self.at);
            let mut all = free(self);
            all.retain(|h| h.near().any(|n| n.valid() && self.board.tile(n).stands()));
            if all.is_empty() { return; }
            let off = |h: Hex| h.dist(self.at).min(5) + h.dist(goal).min(3);
            let two = [all[self.dice.pick(all.len())], all[self.dice.pick(all.len())]];
            self.chests.push(if off(two[0]) >= off(two[1]) { two[0] } else { two[1] });
        }
    }
    /// Whether that hex would hurt you.
    fn sore(&self, h: Hex) -> bool {
        self.hero.sum(Line::Soles) == 0 && (self.board.tile(h) == Tile::Thorn || self.burning(h) && !self.hero.boon(Boon::Cinder))
    }
    /// Hexes something from your pockets can be used on.
    pub fn throws(&self, i: usize) -> Vec<Hex> {
        let near = |h: Hex| h.dist(self.at) <= THROW && self.board.sees(self.at, h);
        match self.hero.tools.get(i) {
            Some(Tool::Smoke) => self.units.iter().filter(|u| u.foe() && !u.dazed && near(u.at)).map(|u| u.at).collect(),
            Some(Tool::Firepot) => Hex::all().filter(|&h| near(h) && h.dist(self.at) > 1 && self.board.tile(h) != Tile::Rock).collect(),
            Some(Tool::Bait) => Hex::all().filter(|&h| near(h) && !self.taken(h) && self.board.tile(h) == Tile::Ground && !self.board.sites.contains(&h) && h != self.board.gate).collect(),
            Some(_) => vec![self.at],
            None => vec![],
        }
    }
    fn throw(&mut self, i: usize, at: Hex, ev: &mut Vec<Event>) -> Result<(), &'static str> {
        if !self.throws(i).contains(&at) {
            return Err("Out of reach.");
        }
        let t = self.hero.tools.remove(i);
        ev.push(Event::Tool(t, at));
        match t {
            Tool::Cake => self.heal(self.hero.max_hp / 3, ev),
            Tool::Salt => self.ap += 2,
            Tool::Oil => self.night += 2,
            Tool::Bait => self.hares.push(at),
            Tool::Firepot => self.burn(at.near().chain([at]).collect(), ev),
            Tool::Smoke => {
                if let Some(id) = self.unit_at(at).map(|u| u.id()) {
                    self.daze(id, ev);
                }
            }
        }
        Ok(())
    }
    fn hot(&self, h: Hex) -> bool {
        self.board.tile(h) == Tile::Thorn || self.burning(h)
    }
    /// Around the brambles and flames, and through them. Leaving a hunter's side costs one more.
    fn ways(&self) -> [Flood; 2] {
        [true, false].map(|clean| self.board.flood(self.at, false, |h| self.taken(h) && (!self.yours(h) || self.board.sites.contains(&h)) && !self.yields(h) || clean && self.sore(h), |h| self.held(h)))
    }
    /// The way without a scratch if you can pay for it, the short one otherwise.
    fn pick<'a>(&self, ways: &'a [Flood; 2], to: Hex) -> Option<(i32, &'a Flood)> {
        if self.yours(to) && !self.yields(to) {
            return None;
        }
        let price = |w: &Flood| w.steps(to).map(|n| if self.alone() { 0 } else { (n - self.stride).max(0) });
        let clean = price(&ways[0]).filter(|&n| n <= self.ap);
        clean.map(|n| (n, &ways[0])).or_else(|| Some((price(&ways[1])?, &ways[1])))
    }
    /// Nobody is left to stop you: walking is free and the dark holds its breath.
    pub fn alone(&self) -> bool {
        !self.units.iter().any(Unit::foe) && self.coming().is_empty()
    }
    pub fn held(&self, h: Hex) -> bool {
        self.units.iter().any(|u| u.foe() && !u.dazed && u.at.dist(h) == 1)
    }
    /// Your own attack wears the gifts of the beast at your side, as long as it stands.
    pub fn skills(&self) -> Vec<Known> {
        let mut all = self.hero.skills();
        if let Some(b) = self.units.iter().find(|u| u.friend && u.up()) {
            (all[0].gift, all[0].second) = (b.hunter.gift, b.hunter.second);
        }
        all
    }
    /// A swift skill costs 1 less the first time each turn.
    pub fn cost(&self, slot: usize) -> i32 {
        self.skills().get(slot).map_or(9, |k| k.skill.cost() - (k.has(Gift::Swift) && !self.quick[slot]) as i32)
    }
    pub fn ready(&self, slot: usize) -> bool {
        self.skills().len() > slot && !(slot == 0 && self.hero.has(Relic::Horn)) && self.cost(slot) <= self.ap && self.rest[slot] == 0
    }
    /// The ground hurts hunters more the deeper you are.
    fn deep(&self, n: i32) -> i32 {
        n + n * region(self.depth) as i32 / 2
    }
    /// Hexes this skill can be aimed at from here, whether or not it is ready.
    pub fn targets(&self, slot: usize) -> Vec<Hex> {
        let Some(k) = self.skills().get(slot).copied() else { return vec![] };
        let near = |u: &&Unit| u.up() && u.at.dist(self.at) <= k.range();
        // Your own beast can be moved around, but nothing you do hurts it.
        let any = self.units.iter().filter(near);
        let foes = self.units.iter().filter(near).filter(|u| u.foe());
        match k.skill {
            Skill::Heave => any.map(|u| u.at).filter(|&h| self.over(h).is_some()).collect(),
            Skill::Switch => any.map(|u| u.at).filter(|&h| self.board.tile(h).stands()).collect(),
            Skill::Quake => if foes.count() > 0 { vec![self.at] } else { vec![] },
            Skill::Tumble => Hex::all().filter(|&h| h.dist(self.at) <= 2 && !self.taken(h) && self.board.tile(h).stands()).collect(),
            Skill::Hammer => foes.map(|u| u.at).chain(self.sleeper().filter(|h| h.dist(self.at) <= k.range())).collect(),
            Skill::Shoot | Skill::Moonfire => foes.map(|u| u.at).chain(self.sleeper().filter(|h| h.dist(self.at) <= k.range())).filter(|&h| self.board.sees(self.at, h)).collect(),
            Skill::Dust => foes.filter(|u| self.board.sees(self.at, u.at)).map(|u| u.at).collect(),
            Skill::Tongue => foes
                .filter(|u| u.at.dist(self.at) > 1 && self.board.sees(self.at, u.at) && self.landing(self.at, u.at).is_some())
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
    /// Where a neighbour at `h` lands when the hero throws it over the shoulder.
    fn over(&self, h: Hex) -> Option<Hex> {
        let to = self.at.step((self.at.ray(h)? + 3) % 6);
        (to.valid() && !self.taken(to) && self.board.tile(to) != Tile::Rock).then_some(to)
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
    /// What a skill does to one hunter, before anything about that hunter counts.
    pub fn dealt(&self, k: Known) -> i32 {
        if k.damage() == 0 { return 0; }
        (k.damage() + self.hero.might + self.hero.sum(Line::Might)) * if self.hero.has(Relic::Mirror) { 2 } else { 1 }
    }

    pub fn act(&mut self, a: Act) -> Result<Vec<Event>, &'static str> {
        if self.over.is_some() {
            return Err("The valley is behind you.");
        }
        let mut ev = vec![];
        if let Some(&id) = self.kneeling.first() {
            match a {
                Act::Finish => self.finish(id, &mut ev),
                Act::Spare(slot) => self.spare(id, slot, &mut ev),
                _ => return Err("A hunter kneels. Finish or spare it."),
            }
            self.settle(&mut ev);
            return Ok(ev);
        }
        match a {
            Act::Walk(to) => self.walk(to, &mut ev)?,
            Act::Use(slot, at) => self.cast(slot, at, &mut ev)?,
            Act::Send(id, to) => self.send(id, to, &mut ev)?,
            Act::Tool(i, at) => self.throw(i, at, &mut ev)?,
            Act::End => self.end(&mut ev),
            _ => return Err("Nobody kneels."),
        }
        self.settle(&mut ev);
        Ok(ev)
    }
    fn walk(&mut self, to: Hex, ev: &mut Vec<Event>) -> Result<(), &'static str> {
        let (price, path) = self.route(to).filter(|_| to != self.at).ok_or("No way there.")?;
        if price > self.ap {
            return Err("Too far for this turn.");
        }
        // Opening the cage ends a walk: whoever steps out needs the room.
        if self.board.goal == Goal::Cage && !self.carrying && let Some(&cage) = self.board.sites.first().filter(|&&s| s != to && s != self.at && path.contains(&s)) {
            return self.walk(cage, ev);
        }
        self.ap -= price;
        self.walked = true;
        if self.hero.boon(Boon::Cinder) && !self.alone() {
            let trail: Vec<Hex> = path[..path.len() - 1].to_vec();
            self.burn(trail, ev);
        }
        self.stride = (self.stride - path.len() as i32 + 1).max(0) * (price == 0) as i32;
        let mut done = vec![path[0]];
        for &h in &path[1..] {
            done.push(h);
            let mut more = vec![];
            if self.yields(h) && let Some(id) = self.unit_at(h).map(|u| u.id()) {
                self.get(id).at = self.at;
                more.push(Event::Walk(Who::Unit(id), vec![h, self.at]));
            }
            self.at = h;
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
    /// The hero has arrived on a hex: thorns, flames, Seed, cage, lanterns, gate.
    pub(crate) fn touch(&mut self, ev: &mut Vec<Event>) {
        if self.sore(self.at) {
            let n = THORN * (self.board.tile(self.at) == Tile::Thorn) as i32 + FLAME * (self.burning(self.at) && !self.hero.boon(Boon::Cinder)) as i32;
            self.wound(None, n, ev);
        }
        if self.over.is_some() {
            return;
        }
        if let Some(i) = self.chests.iter().position(|&h| h == self.at) {
            self.chests.remove(i);
            self.looted += 1;
            ev.push(Event::Loot(self.at));
        }
        match self.board.goal {
            Goal::Seed if !self.carrying && self.at == self.board.sites[0] => {
                self.carrying = true;
                ev.push(Event::Lift(self.at));
            }
            Goal::Cage if !self.carrying && self.at == self.board.sites[0] => {
                self.carrying = true;
                if let Some(cub) = self.cub.clone() {
                    let id = cub.id;
                    if let Some(h) = self.join(cub, self.at, false) {
                        ev.push(Event::Free(id, h));
                    }
                }
            }
            Goal::Seed | Goal::Cage if self.carrying && self.at == self.board.gate => self.close(Outcome::Goal, ev),
            Goal::Flight if self.at == self.board.gate => self.close(Outcome::Goal, ev),
            Goal::Lanterns => {
                if let Some(i) = self.board.sites.iter().position(|&s| s == self.at).filter(|&i| !self.lit[i]) {
                    self.lit[i] = true;
                    ev.push(Event::Lamp(self.at, true));
                    if self.lit.iter().all(|&l| l) {
                        self.close(Outcome::Goal, ev);
                    }
                }
            }
            _ => {}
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
        if cost > self.ap || !self.ready(slot) {
            return Err("Not enough action points.");
        }
        if !self.targets(slot).contains(&at) {
            return Err("Out of reach.");
        }
        self.ap -= cost;
        self.quick[slot] = true;
        self.rest[slot] = self.hero.rest(k);
        // Stride: a free step after your attack, once a turn.
        if slot == 0 && self.hero.boon(Boon::Stride) && !self.strode {
            (self.stride, self.strode) = (1, true);
        }
        // Landslide: the block goes into the hero's own attack.
        let slam = if slot == 0 && self.hero.boon(Boon::Landslide) { std::mem::take(&mut self.block) } else { 0 };
        let from = self.at;
        let foe = self.unit_at(at).map(|u| u.id());
        let ram = k.has(Gift::Tusks) as i32;
        if !matches!(s, Skill::Tumble | Skill::Heave | Skill::Switch | Skill::Pounce | Skill::Charge) {
            ev.push(Event::Cast(Who::Hero, s, from, at));
        }
        if self.sleeper() == Some(at) {
            self.rouse(ev);
            return Ok(());
        }
        // Whoever was struck, for the gift the skill carries.
        let mut struck: Vec<u32> = vec![];
        match s {
            Skill::Heave => {
                let id = foe.unwrap();
                let to = self.over(at).unwrap();
                ev.push(Event::Cast(Who::Hero, s, from, at));
                self.get(id).at = to;
                ev.push(Event::Leap(Who::Unit(id), at, to));
                self.sink(id, at, ev);
                self.crack(id, ev);
                struck.push(id);
            }
            Skill::Tumble => {
                self.at = at;
                ev.push(Event::Leap(Who::Hero, from, at));
                self.touch(ev);
            }
            Skill::Shoot | Skill::Hammer => {
                let id = foe.unwrap();
                self.smite(id, self.dealt(k) + slam, ev);
                self.shove(id, from.toward(at), if s == Skill::Hammer { 2 } else { 1 } + ram, ev);
                struck.push(id);
            }
            Skill::Moonfire => {
                let beside: Vec<_> = self.units.iter().filter(|u| u.foe() && u.at.dist(at) == 1).map(|u| u.id()).collect();
                let id = foe.unwrap();
                self.smite(id, self.dealt(k) + slam, ev);
                for id in beside {
                    self.strike(id, (self.dealt(k) + slam) / 2, ev);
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
                    self.smite(id, self.dealt(k), ev);
                    struck.push(id);
                }
            }
            Skill::Quake => {
                let mut all: Vec<_> = self.units.iter().filter(|u| u.foe() && u.at.dist(from) <= k.range()).map(|u| (u.at.dist(from), u.id())).collect();
                all.sort_by_key(|&(d, id)| (-d, id));
                for (_, id) in all {
                    if self.unit(id).is_some_and(|u| u.up()) {
                        self.smite(id, self.dealt(k), ev);
                        self.shove(id, from.toward(self.unit(id).unwrap().at), 1 + ram, ev);
                        struck.push(id);
                    }
                }
            }
            Skill::Dust => {
                struck = vec![foe.unwrap()];
                self.daze(struck[0], ev);
                if k.damage() > 0 {
                    self.smite(struck[0], self.dealt(k), ev);
                }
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
                    self.smite(id, self.dealt(k), ev);
                    self.shove(id, dir, 2 + ram, ev);
                    struck.push(id);
                }
            }
            Skill::Tongue => {
                let id = foe.unwrap();
                let to = self.landing(from, at).unwrap();
                self.get(id).at = to;
                ev.push(Event::Shove(Who::Unit(id), at, to, Crash::None));
                self.sink(id, at, ev);
                self.smite(id, self.dealt(k), ev);
                struck.push(id);
            }
            Skill::Blaze => {
                let line = self.fuse(from.ray(at).unwrap(), k.range());
                struck = line.iter().filter_map(|&h| self.unit_at(h)).filter(|u| u.foe()).map(|u| u.id()).collect();
                for &id in &struck {
                    self.smite(id, self.dealt(k), ev);
                }
                self.burn(line, ev);
            }
        }
        if k.has(Gift::Shell) && !self.hero.has(Relic::Thorns) {
            self.block += 3;
        }
        if k.has(Gift::Venom) || slot == 0 && self.hero.boon(Boon::Rot) {
            struck.iter().for_each(|&id| self.sicken(id));
        }
        // Skills that push nobody by themselves do with tusks.
        if k.has(Gift::Tusks) && matches!(s, Skill::Moonfire | Skill::Pounce | Skill::Tongue | Skill::Dust | Skill::Blaze) {
            for &id in &struck {
                if let Some(at) = self.unit(id).map(|u| u.at).filter(|&h| h != self.at) {
                    self.shove(id, self.at.toward(at), 1, ev);
                }
            }
        }
        if k.has(Gift::Ember) {
            let spots = struck.iter().filter_map(|&id| self.unit(id)).map(|u| u.at).collect();
            self.burn(spots, ev);
        }
        // Goad: whoever you moved strikes at once.
        let moves = matches!(s, Skill::Shoot | Skill::Hammer | Skill::Heave | Skill::Switch | Skill::Quake | Skill::Charge | Skill::Tongue) || k.has(Gift::Tusks);
        if self.hero.boon(Boon::Goad) && moves && !self.goaded && self.over.is_none()
            && let Some(&id) = struck.iter().find(|&&id| self.unit(id).is_some_and(|u| u.foe() && u.blow.is_some()))
        {
            self.goaded = true;
            self.unleash(id, ev);
        }
        Ok(())
    }
    /// Sets ground on fire for two nights. Whoever stands on it feels it when the turn ends.
    fn burn(&mut self, mut spots: Vec<Hex>, ev: &mut Vec<Event>) {
        spots.retain(|&h| self.board.tile(h).stands() && self.fire_at() != Some(h) && self.stone(h).is_none());
        self.flames.retain(|f| !spots.contains(&f.0));
        self.flames.extend(spots.iter().map(|&h| (h, 2)));
        if !spots.is_empty() {
            ev.push(Event::Burn(spots));
        }
    }
    pub(crate) fn daze(&mut self, id: u32, ev: &mut Vec<Event>) {
        let Some(u) = self.units.iter_mut().find(|u| u.hunter.id == id && u.up() && !u.dazed) else { return };
        (u.dazed, u.blow) = (true, None);
        let foe = !u.friend;
        ev.push(Event::Daze(id));
        self.crack(id, ev);
        if foe && self.hero.boon(Boon::Sleepwalk) {
            self.ap += 1;
        }
    }
    fn sicken(&mut self, id: u32) {
        let rots = self.hero.boon(Boon::Rot);
        if let Some(u) = self.units.iter_mut().find(|u| u.hunter.id == id && u.up()) {
            if rots && !u.friend { u.rot += 2 } else { u.poison = 2 }
        }
    }
    /// A hit that a shell can soften.
    fn strike(&mut self, id: u32, n: i32, ev: &mut Vec<Event>) {
        if let Some(u) = self.unit(id) {
            self.harm(id, (n - u.hunter.armor()).max(1), ev);
        }
    }
    /// What your own hits are worth on an open hunter.
    fn edge(&self) -> i32 {
        2 + self.hero.boon(Boon::Nightmare) as i32
    }
    /// A hit of your own, with all your gear adds to it.
    fn smite(&mut self, id: u32, n: i32, ev: &mut Vec<Event>) {
        let Some(u) = self.unit(id).filter(|u| u.up()) else { return };
        let n = n + self.hero.sum(Line::Bane(u.hunter.body)) + if self.fresh { self.hero.sum(Line::Opener) } else { 0 };
        self.fresh = false;
        self.hit(id, n, self.edge(), self.hero.sum(Line::Punish), ev);
    }
    /// A hit on an open hunter counts `times` over, and `more`, and closes it.
    fn hit(&mut self, id: u32, n: i32, times: i32, more: i32, ev: &mut Vec<Event>) {
        let Some(u) = self.unit(id).filter(|u| u.up()) else { return };
        let bare = u.open();
        if bare {
            ev.push(Event::Bare(id));
            self.get(id).broken = 0;
        }
        self.strike(id, if bare { n * times + more } else { n }, ev);
    }
    /// It stands open until the end of your next turn.
    fn crack(&mut self, id: u32, ev: &mut Vec<Event>) {
        if let Some(u) = self.units.iter_mut().find(|u| u.hunter.id == id && u.foe()) {
            u.broken = 2;
            ev.push(Event::Crack(id));
        }
    }
    /// What the ground does to a unit: more to hunters the deeper you are.
    pub(crate) fn scald(&mut self, id: u32, n: i32, ev: &mut Vec<Event>) {
        if let Some(u) = self.unit(id) {
            self.harm(id, if u.friend { n } else { self.deep(n) }, ev);
        }
    }
    /// Thrown or pushed onto water, thorns, flames or into a pit. `back` is where it came from.
    pub(crate) fn sink(&mut self, id: u32, back: Hex, ev: &mut Vec<Event>) {
        let u = self.unit(id).unwrap();
        if u.hunter.flies() {
            return;
        }
        let at = u.at;
        match self.board.tile(at) {
            Tile::Water => {
                self.scald(id, WATER, ev);
                if self.unit(id).is_some() {
                    self.daze(id, ev);
                }
            }
            Tile::Pit => {
                let n = if u.big() { FALL } else { u.hp };
                // It hangs on to the edge, or it is beaten there.
                let edge = if self.taken(back) { self.landing(at, back).unwrap_or(back) } else { back };
                self.get(id).at = edge;
                self.harm(id, n, ev);
            }
            Tile::Thorn => self.scald(id, THORN, ev),
            _ => {}
        }
        if self.burning(at) {
            self.scald(id, FLAME, ev);
        }
    }
    /// A hunter loses HP; at zero it kneels. Your beast limps home instead.
    fn harm(&mut self, id: u32, n: i32, ev: &mut Vec<Event>) {
        let Some(u) = self.units.iter_mut().find(|u| u.hunter.id == id && u.hp > 0) else { return };
        let n = n.min(u.hp);
        u.hp -= n;
        ev.push(Event::Hurt(Who::Unit(id), n));
        if u.hp > 0 {
            return;
        }
        u.blow = None;
        if u.friend {
            ev.push(Event::Fell(id));
            self.limping.push(id);
            self.units.retain(|u| u.hunter.id != id);
            return;
        }
        self.kneeling.push(id);
        ev.push(Event::Kneel(id));
        let (at, rot, sick) = self.unit(id).map(|u| (u.at, u.rot, u.poison)).unwrap();
        self.heal(self.hero.sum(Line::Feast), ev);
        if self.hero.boon(Boon::SecondWind) {
            self.ap += 2;
            self.rest.iter_mut().for_each(|r| *r = 0);
        }
        if self.hero.boon(Boon::Plague) && rot + sick > 0 {
            for u in self.units.iter_mut().filter(|u| u.foe() && u.at.dist(at) <= 2) {
                (u.rot, u.poison) = (u.rot + rot, u.poison.max(sick).max(2 * (rot == 0) as i32));
            }
        }
        if self.hero.boon(Boon::Pyre) {
            self.burn(at.near().collect(), ev);
        }
    }
    /// Pushes a hunter. A wall or a body stops it and hurts; water swallows its next turn; ice carries it on.
    pub(crate) fn shove(&mut self, id: u32, dir: usize, n: i32, ev: &mut Vec<Event>) {
        let Some(u) = self.unit(id).filter(|u| u.up()) else { return };
        let (from, fly) = (u.at, u.hunter.flies());
        let (mut at, mut back, mut crash, mut bump, mut left) = (from, from, Crash::None, None, n);
        while left > 0 {
            let h = at.step(dir);
            let t = self.board.tile(h);
            if !h.valid() || t == Tile::Rock && !fly {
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
                _ if fly => {}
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
            let n = self.deep(SLAM) * if self.hero.boon(Boon::Avalanche) { 2 } else { 1 } + self.hero.sum(Line::Slam);
            for id in [Some(id), bump].into_iter().flatten() {
                self.strike(id, n, ev);
                self.crack(id, ev);
                if self.hero.boon(Boon::Daze) && self.unit(id).is_some_and(|u| u.foe()) {
                    self.daze(id, ev);
                }
            }
            if self.sleeper() == Some(at.step(dir)) { self.rouse(ev) }
            if let Some(b) = bump {
                if self.hero.boon(Boon::Domino) && left > 0 && self.unit(b).is_some_and(|u| u.foe()) {
                    self.shove(b, dir, left, ev);
                }
            }
        }
    }
    fn finish(&mut self, id: u32, ev: &mut Vec<Event>) {
        let u = self.leave(id);
        let xp = u.hunter.xp();
        self.hero.xp += xp;
        ev.push(Event::Finished(id, xp));
        self.finished.push(u.hunter);
    }
    /// What sparing this hunter would leave you with, or `None` when it has nothing new for you.
    pub fn lesson(&self, h: &Hunter) -> Option<Known> {
        let skill = h.body.skill();
        let old = self.hero.learned.iter().find(|l| l.skill == skill).copied();
        let new = Known { skill, rank: 1, gift: h.gift, second: h.second, lent: None, reach: 0 };
        // Sparing a plain one never takes a gift away.
        (h.body != Body::Hart && old.is_none_or(|o| new.gifts() >= o.gifts() && (new.gift, new.second) != (o.gift, o.second))).then_some(new)
    }
    fn spare(&mut self, id: u32, slot: usize, ev: &mut Vec<Event>) {
        let u = self.leave(id);
        let got = self.lesson(&u.hunter).filter(|_| slot != KEEP);
        match got {
            Some(k) => self.learn(k, slot),
            None => self.heal(MERCY, ev),
        }
        if self.hero.has(Relic::Honey) {
            self.hero.xp += u.hunter.xp();
        }
        ev.push(Event::Spared(id, got));
        self.spared.push(u.hunter);
    }
    fn leave(&mut self, id: u32) -> Unit {
        self.kneeling.retain(|&k| k != id);
        let i = self.units.iter().position(|u| u.id() == id).unwrap();
        self.units.remove(i)
    }
    fn learn(&mut self, k: Known, slot: usize) {
        let n = self.hero.slots();
        let l = &mut self.hero.learned;
        if let Some(old) = l.iter_mut().find(|o| o.skill == k.skill) {
            *old = k;
        } else if l.len() < n {
            l.push(k);
        } else {
            l[slot.min(n - 1)] = k;
            self.rest[2 + slot.min(n - 1)] = 0;
        }
    }
    /// Nothing left to do here once the beaten are judged.
    fn decided(&self) -> bool {
        match self.board.goal {
            Goal::Alpha | Goal::Elder | Goal::Hart => !self.units.iter().any(|u| u.foe() && u.big()),
            Goal::Fire => self.turn > self.vigil() || self.alone(),
            Goal::Stones => self.lit.iter().all(|&l| l),
            Goal::Seed | Goal::Lanterns | Goal::Flight | Goal::Cage => false,
        }
    }
    fn settle(&mut self, ev: &mut Vec<Event>) {
        // Nothing is bred after the last night, so only the Hart waits for a verdict there. The others slip away.
        while self.board.goal == Goal::Hart && let Some(&id) = self.kneeling.iter().find(|&&k| self.unit(k).unwrap().hunter.body != Body::Hart) {
            let u = self.leave(id);
            ev.push(Event::Spared(id, None));
            self.spared.push(u.hunter);
        }
        if self.kneeling.is_empty() && self.decided() {
            self.close(Outcome::Goal, ev);
        } else if self.kneeling.is_empty() && self.board.goal == Goal::Stones && self.alone() {
            // Nobody is left to break the rest, unless your beast does it.
            let mine = self.units.iter().any(|u| u.friend);
            self.close(if mine { Outcome::Goal } else { Outcome::Failed }, ev);
        }
    }
    pub(crate) fn wound(&mut self, by: Option<u32>, n: i32, ev: &mut Vec<Event>) {
        if self.over.is_some() {
            return;
        }
        let ward = by.and_then(|id| self.unit(id)).map_or(0, |u| self.hero.sum(Line::Ward(u.hunter.body)));
        let n = if by.is_some() { (n - 3 * self.hero.has(Relic::Acorn) as i32 - self.hero.sum(Line::Skin) - ward).max(1) } else { n };
        let held = if by.is_some() { n.min(self.block) } else { 0 };
        self.block -= held;
        let mut n = n - held;
        if n >= self.hero.hp && self.hero.has(Relic::Thread) && !self.used.contains(&Relic::Thread) {
            self.hero.hp = self.hero.hp.max(self.hero.max_hp / 3);
            n = self.hero.hp - self.hero.max_hp / 3;
            self.used.push(Relic::Thread);
            ev.push(Event::Relic(Relic::Thread));
        }
        if n >= self.hero.hp && !self.shielded && let Some(by) = by.filter(|&id| self.unit(id).is_some_and(|u| !u.friend)) && let Some(id) = self.brave.iter().copied().find(|&id| self.unit(id).is_some()) {
            // It takes the blow, and nothing else brings you down before morning.
            self.brave.clear();
            self.shielded = true;
            self.limping.push(id);
            self.units.retain(|u| u.id() != id);
            ev.extend([Event::Shield(id, by), Event::Fell(id)]);
        }
        let n = if self.shielded { n.min(self.hero.hp - 1) } else { n.min(self.hero.hp) };
        self.hero.hp -= n;
        ev.push(Event::Hurt(Who::Hero, n));
        if let Some(id) = by.filter(|&id| self.unit(id).is_some_and(|u| !u.friend)) {
            self.get(id).hunter.glory += n;
            self.last = Some(id);
            if self.hero.boon(Boon::ThornHide) && held > 0 {
                self.harm(id, held, ev);
            }
            if self.hero.has(Relic::Thorns) && n > 0 {
                self.harm(id, n, ev);
            }
        }
        if self.hero.hp == 0 {
            self.close(Outcome::Dead, ev);
        }
    }

    // ---- your beast

    /// Hexes a unit can go to on its own, with the steps. Its own hex is one of them.
    fn roam(&self, me: &Unit) -> (Flood, Vec<(Hex, i32)>) {
        let fly = me.hunter.flies();
        // Nobody walks into thorns, flames or the dark on purpose.
        let gone = self.swallowed().1;
        let bad = |h: Hex| !fly && self.hot(h) || !me.friend && (self.spouts.contains(&h) || !fly && self.cracked().contains(&h));
        let map = self.board.flood(me.at, fly, |h| self.taken(h) || bad(h), |_| false);
        // Your beast keeps off the hexes you need yourself, and nobody sits down on the Seed or in the cage.
        let shut = matches!(self.board.goal, Goal::Seed | Goal::Cage) && !self.carrying;
        let yours = |h: Hex| (me.friend || shut) && self.board.sites.contains(&h) || me.friend && h == self.board.gate;
        let near = Hex::all()
            .filter(|&h| h == me.at || h.0 >= gone && self.board.tile(h).stands() && !yours(h) && !self.chests.contains(&h))
            .filter_map(|h| map.steps(h).map(|n| (h, n)))
            .filter(|k| k.1 <= me.hunter.speed())
            .collect();
        (map, near)
    }
    /// Where your beast can be sent this turn.
    pub fn sends(&self, id: u32) -> Vec<Hex> {
        match self.unit(id) {
            Some(u) if u.friend && !u.sent && !u.dazed && self.ap > 0 => self.roam(u).1.into_iter().map(|k| k.0).collect(),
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
        if self.ap < 1 {
            return Err("Not enough action points.");
        }
        let (map, near) = self.roam(&me);
        if !near.iter().any(|k| k.0 == to) {
            return Err("Too far for it.");
        }
        let blow = self.best(&me, to);
        self.ap -= 1;
        let u = self.get(id);
        (u.at, u.sent, u.blow) = (to, true, blow);
        if to != me.at {
            ev.push(Event::Walk(Who::Unit(id), map.path(to)));
        }
        let marks = self.marks(self.unit(id).unwrap());
        ev.push(Event::Mark(id, marks));
        Ok(())
    }
    /// The blow of your beast that does the pack the most harm from `at`. It never aims at you or the fire.
    fn best(&self, me: &Unit, at: Hex) -> Option<Blow> {
        let kinds = [me.skill(), None];
        let far = 3 + me.elder();
        let all = kinds.into_iter().enumerate().filter(|&(i, k)| i == 1 || k.is_some()).flat_map(|(_, skill)| {
            (0..6).flat_map(move |dir| (1..=if skill == Some(Skill::Pounce) { far } else { 1 }).map(move |far| Blow { skill, dir, far, aim: None }))
        });
        let worth = |b: &Blow| -> i32 {
            let n = self.force(me, *b);
            self.shape(me, at, *b).into_iter().map(|h| match self.unit_at(h).filter(|u| u.id() != me.id()) {
                _ if h == self.at || self.fire_at() == Some(h) => -1000,
                Some(u) if u.friend => -1000,
                Some(u) => {
                    let n = (n - u.hunter.armor()).max(1).min(u.hp);
                    n * 10 + 60 * (n == u.hp) as i32 + 25 * (b.skill == Some(Skill::Dust) && u.blow.is_some()) as i32
                }
                None => 90 * self.stone(h).is_some() as i32 + 40 * self.hares.contains(&h) as i32,
            }).sum()
        };
        all.map(|b| (worth(&b), b)).filter(|k| k.0 > 0).max_by_key(|k| (k.0, k.1.skill.is_some(), std::cmp::Reverse(k.1.dir))).map(|k| k.1)
    }

    // ---- the pack

    /// Hunters that stand, fastest first.
    fn order(&self) -> Vec<u32> {
        let mut order: Vec<_> = self.units.iter().filter(|u| u.foe()).map(|u| (-u.hunter.speed(), u.id())).collect();
        order.sort();
        order.into_iter().map(|k| k.1).collect()
    }
    /// The turn ends: the ground acts, every marked blow lands on whoever stands there, then the hunters move and mark again.
    fn end(&mut self, ev: &mut Vec<Event>) {
        self.ap = 0;
        if self.hero.boon(Boon::Bulwark) && !self.walked && !self.hero.has(Relic::Thorns) {
            self.block = self.block.max(6);
        }
        self.feinted = false;
        self.ground(ev);
        let mut order: Vec<_> = self.units.iter().filter(|u| u.up()).map(|u| (-u.hunter.speed(), u.id())).collect();
        order.sort();
        let asleep: Vec<_> = self.units.iter().filter(|u| u.dazed).map(|u| u.id()).collect();
        for &(_, id) in &order {
            if self.over.is_none() && let Some(u) = self.unit(id).filter(|u| u.up()) {
                let (foe, side, down) = (!u.friend, u.side, self.kneeling.len());
                self.unleash(id, ev);
                self.tally[2] += self.kneeling[down..].iter().filter(|&&k| foe && self.unit(k).is_some_and(|k| k.side != side)).count() as i32;
            }
        }
        for id in asleep {
            if self.unit(id).is_some_and(Unit::up) {
                self.get(id).dazed = false;
                ev.push(Event::Wake(id));
            }
        }
        self.swallow(ev);
        self.perform(ev);
        for id in self.order() {
            if !self.hasty && self.over.is_none() && self.unit(id).is_some_and(|u| u.up() && !u.dazed) {
                self.prowl(id, ev);
            }
        }
        if self.turn > self.night && self.over.is_none() && !self.alone() && self.board.goal != Goal::Flight {
            let n = 4 * (self.turn - self.night);
            ev.push(Event::Dark(n));
            self.wound(None, n, ev);
        }
        if self.over.is_some() {
            return;
        }
        self.well_up();
        self.herd();
        self.veer();
        self.turn += 1;
        self.rest.iter_mut().for_each(|r| *r = (*r - 1).max(0));
        for u in self.units.iter_mut().filter(|u| u.friend) {
            (u.sent, u.blow) = (false, None);
        }
        self.units.iter_mut().for_each(|u| u.broken = (u.broken - 1).max(0));
        (self.quick, self.goaded, self.walked, self.strode, self.stride) = ([false; 5], false, false, false, 0);
        self.shielded = false;
        // Sleepwalk may already have earned a point during the night.
        self.ap += (self.hero.ap - self.drain - (self.carrying && self.board.goal == Goal::Seed) as i32).max(2);
        self.drain = 0;
        self.hop();
        ev.push(Event::Turn(self.turn));
    }
    /// Venom, springs and flames. They come before the blows, so a hunter on a spring loses its own.
    fn ground(&mut self, ev: &mut Vec<Event>) {
        if self.poison > 0 {
            self.poison -= 1;
            ev.push(Event::Poison(Who::Hero));
            self.wound(None, 2, ev);
        }
        let more = region(self.depth) as i32;
        let sick: Vec<_> = self.units.iter_mut().filter(|u| u.up() && u.poison + u.rot > 0).map(|u| {
            let n = if u.poison > 0 { 2 + more } else { 0 } + u.rot;
            u.poison = (u.poison - 1).max(0);
            (u.id(), n)
        }).collect();
        for (id, n) in sick {
            ev.push(Event::Poison(Who::Unit(id)));
            self.harm(id, n, ev);
        }
        let on = |f: &Self, h: Hex| f.unit_at(h).filter(|u| !u.hunter.flies()).map(|u| u.id());
        let spouts = std::mem::take(&mut self.spouts);
        if !spouts.is_empty() {
            ev.push(Event::Burst(spouts.clone()));
        }
        for h in spouts {
            if h == self.at {
                self.wound(None, WATER, ev);
            } else if let Some(id) = on(self, h) {
                self.scald(id, WATER, ev);
                if self.unit(id).is_some() {
                    self.daze(id, ev);
                }
            }
        }
        if self.hero.boon(Boon::Wildfire) {
            let new = self.units.iter().filter(|u| u.foe() && !self.burning(u.at) && u.at.near().any(|h| self.burning(h))).map(|u| u.at).collect();
            self.burn(new, ev);
        }
        for (h, _) in self.flames.clone() {
            if h == self.at && !self.sore(h) {
                continue;
            } else if h == self.at {
                self.wound(None, FLAME, ev);
            } else if let Some(id) = on(self, h) {
                self.scald(id, FLAME, ev);
            }
        }
        self.flames.iter_mut().for_each(|f| f.1 -= 1);
        self.flames.retain(|f| f.1 > 0);
    }
    /// The running dark takes its next columns and bites whoever is in them.
    fn swallow(&mut self, ev: &mut Vec<Event>) {
        let (_, n) = self.swallowed();
        if n == 0 || self.over.is_some() {
            return;
        }
        ev.push(Event::Swallow(n));
        if self.at.0 < n {
            self.wound(None, self.swallow_loss(), ev);
        }
        let caught: Vec<_> = self.units.iter().filter(|u| u.up() && u.at.0 < n).map(|u| u.id()).collect();
        for id in caught {
            self.harm(id, SWALLOW, ev);
        }
    }
    /// In the grotto the next springs show a turn ahead, near somebody.
    fn well_up(&mut self) {
        self.spouts.clear();
        if self.board.place != 1 && !self.flood || self.board.goal == Goal::Hart || self.alone() {
            return;
        }
        let foes: Vec<Hex> = self.units.iter().filter(|u| u.foe()).map(|u| u.at).collect();
        // The rest may still be down the burrow.
        if foes.is_empty() { return; }
        for _ in 0..2 {
            let c = foes[self.dice.pick(foes.len())].step(self.dice.pick(6));
            let d = self.dice.pick(6);
            for h in [c, c.step(d), c.step((d + 1) % 6)] {
                if self.board.tile(h).stands() && !self.board.sites.contains(&h) && h != self.board.gate && !self.spouts.contains(&h) {
                    self.spouts.push(h);
                }
            }
        }
    }
    /// The hexes a hunter's blow would hit if nothing moved any more.
    pub fn marks(&self, u: &Unit) -> Vec<Hex> {
        u.blow.map_or(vec![], |b| self.shape(u, u.at, b))
    }
    fn shape(&self, u: &Unit, at: Hex, b: Blow) -> Vec<Hex> {
        if u.reared == 1 { return self.great(u, at) }
        let body = |h: Hex| h == self.at || self.sleeper() == Some(h) || self.hares.contains(&h) || self.fire_at() == Some(h) || self.stone(h).is_some() || self.unit_at(h).is_some_and(|o| o.id() != u.id());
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
                Who::Fire => self.fire_at(),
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
            None if u.hunter.range() > 1 => line(u.hunter.range(), false, false),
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
        let n = u.hunter.attack()
            + match b.skill {
                None => 0,
                Some(Skill::Dust | Skill::Tongue | Skill::Blaze) => 2 * u.elder(),
                _ => 2 + 2 * u.elder(),
            };
        // Your beast holds back against its own kind.
        if u.friend { n * 2 / 3 + self.hero.sum(Line::Fang) } else { n }
    }
    /// A marked blow lands.
    fn unleash(&mut self, id: u32, ev: &mut Vec<Event>) {
        let me = self.unit(id).unwrap().clone();
        let Some(mut b) = me.blow else { return };
        if me.reared == 1 { return self.rage(&me, ev) }
        let mut marks = self.shape(&me, me.at, b);
        let n = self.force(&me, b);
        let who = Who::Unit(id);
        self.get(id).blow = None;
        let Some(&last) = marks.last() else { return };
        if b.aim.is_some() {
            b.dir = me.at.closest(last);
        }
        // Feint: the first hunter each night that hits nobody is stunned.
        if !me.friend && self.hero.boon(Boon::Feint) && !self.feinted && b.skill != Some(Skill::Charge) && !marks.iter().any(|&h| self.taken(h) && h != me.at) {
            self.feinted = true;
            self.daze(id, ev);
        }
        match b.skill {
            None | Some(Skill::Dust) => {
                let at = if me.hunter.range() > 1 { last } else { marks[0] };
                ev.push(match b.skill {
                    Some(s) => Event::Cast(who, s, me.at, at),
                    None => Event::Strike(who, me.at, at),
                });
                if b.skill.is_some() && last == self.at {
                    self.drain += 1 + me.elder();
                    ev.push(Event::Drain(1 + me.elder()));
                } else if b.skill.is_some() && let Some(o) = self.unit_at(last).map(|o| o.id()) {
                    self.daze(o, ev);
                }
            }
            Some(Skill::Tongue) => {
                ev.push(Event::Cast(who, Skill::Tongue, me.at, last));
                let to = self.landing(me.at, last).unwrap_or(last);
                if last == self.at {
                    if to != last && !self.hero.has(Relic::Acorn) {
                        self.at = to;
                        ev.push(Event::Shove(Who::Hero, last, to, Crash::None));
                        self.touch(ev);
                    }
                    return self.land(id, self.at, n, b.dir, ev);
                }
                if let Some(o) = self.unit_at(last).map(|o| o.id()) {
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
        } else if self.fire_at() == Some(h) {
            let n = n.min(self.fire);
            self.fire -= n;
            ev.push(Event::Hurt(Who::Fire, n));
            if self.fire == 0 {
                self.close(Outcome::Failed, ev);
            }
        } else if let Some(i) = self.hares.iter().position(|&o| o == h) {
            self.hares.remove(i);
            self.eaten += 1;
            let u = self.get(by);
            let old = u.hunter.stage();
            u.hunter.fed = (u.hunter.fed + 1).min(2);
            u.hp = u.max_hp;
            let grew = u.hunter.stage() > old;
            ev.push(Event::Eat(by, h, grew));
        } else if h == self.at {
            self.bite(by, n, dir, ev);
        } else if let Some(o) = self.unit_at(h).filter(|o| o.id() != by) {
            // A blow on an open hunter closes it, any other one opens it.
            let (o, was) = (o.id(), o.open());
            self.hit(o, n, 2, 0, ev);
            if !was {
                self.crack(o, ev);
            }
            if self.unit(o).is_some_and(Unit::up) {
                if me.hunter.has(Gift::Venom) {
                    self.sicken(o);
                }
                if me.hunter.has(Gift::Tusks) {
                    self.shove(o, dir, 1, ev);
                }
            }
        } else {
            return;
        }
        if me.hunter.has(Gift::Ember) && self.over.is_none() {
            self.burn(vec![h], ev);
        }
    }
    /// A hit on the hero, with whatever the hunter's gift adds.
    fn bite(&mut self, id: u32, n: i32, dir: usize, ev: &mut Vec<Event>) {
        self.wound(Some(id), n, ev);
        let Some(u) = self.unit(id).filter(|_| self.over.is_none() && !self.shielded).cloned() else { return };
        if u.hunter.has(Gift::Venom) {
            self.poison = 2;
        }
        if u.hunter.has(Gift::Tusks) {
            self.shove_hero(dir, 1, ev);
        }
    }
    pub(crate) fn shove_hero(&mut self, dir: usize, n: i32, ev: &mut Vec<Event>) {
        if self.hero.has(Relic::Acorn) {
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
        if self.rears(&me) {
            let u = self.get(id);
            (u.blow, u.reared) = (Some(Blow { skill: None, dir: 0, far: 0, aim: None }), 1);
            let marks = self.marks(self.unit(id).unwrap());
            return ev.push(Event::Rear(id, marks));
        }
        // You or the fire, whichever is closer. Your beast only when it is right in the way.
        let mine = self.units.iter().filter(|u| u.up() && u.friend && u.at.dist(me.at) < 3).map(|u| (u.at, 2));
        let mad = self.hero.boon(Boon::Fever) && me.poison + me.rot > 0;
        let kin = self.units.iter().filter(|u| (mad || u.side != me.side) && u.foe() && u.id() != id).map(|u| (u.at, 0));
        let prey = [self.at].into_iter().chain(self.fire_at()).map(|h| (h, 0)).chain(self.hares.iter().filter(|_| !me.crowned).map(|&h| (h, 0))).chain(mine).chain(kin).min_by_key(|&(h, n)| h.dist(me.at) + n).unwrap().0;
        let fly = me.hunter.flies();
        let (map, near) = self.roam(&me);
        let red: Vec<Hex> = self.units.iter().filter(|u| u.id() != id).flat_map(|u| self.marks(u)).collect();
        let site = self.next_site().unwrap_or(prey);
        let mut best: Option<(i32, Hex, Option<Blow>)> = None;
        for &(h, n) in &near {
            for b in self.aims(&me, h, prey) {
                let marks = self.shape(&me, h, b);
                if !marks.contains(&prey) {
                    continue;
                }
                // Hexes you could step to that nobody covers yet; friends that would be hit.
                let cover = marks.iter().filter(|&&m| m != prey && m.dist(self.at) <= 2 && !self.taken(m) && !red.contains(&m)).count() as i32;
                let friends = marks.iter().filter(|&&m| self.sleeper() == Some(m) || self.unit_at(m).is_some_and(|u| u.foe() && u.id() != id && u.side == me.side)).count() as i32;
                let place = if me.hunter.range() > 1 { 3 * h.dist(prey) } else { 4 * (h.dist(self.at) == 1) as i32 - h.dist(site) };
                let v = 3 * self.force(&me, b) + 4 * cover - if mad { 0 } else { 14 * friends } - 18 * red.contains(&h) as i32 - 40 * (!fly && self.cracked().contains(&h)) as i32 + place;
                let key = (v * 10 - n, h, Some(b));
                if best.as_ref().is_none_or(|o| (key.0, std::cmp::Reverse(key.1)) > (o.0, std::cmp::Reverse(o.1))) {
                    best = Some(key);
                }
            }
        }
        let (to, blow) = best.map(|b| (b.1, b.2)).unwrap_or_else(|| {
            let lamp = |h: Hex| self.board.goal == Goal::Lanterns && self.board.sites.iter().zip(&self.lit).any(|(s, &l)| l && *s == h && !self.snuffed.contains(s));
            let way = self.board.flood(prey, fly, |h| !fly && self.board.tile(h) == Tile::Thorn, |_| false);
            let cut = |h: Hex| if prey == self.at { h.dist(site) } else { 0 };
            let to = near.iter().min_by_key(|&&(h, n)| (!fly && self.cracked().contains(&h), !lamp(h), red.contains(&h), way.steps(h).unwrap_or(40 + h.dist(prey)) * 2 + cut(h), n, h));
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
        let aim = if prey == self.at { Some(Who::Hero) } else if self.fire_at() == Some(prey) { Some(Who::Fire) } else { self.unit_at(prey).map(|u| Who::Unit(u.id())) };
        kinds.into_iter().enumerate().filter(|&(i, k)| i == 0 || k.is_some()).filter_map(move |(_, skill)| match skill {
            Some(Skill::Quake) => (far <= 1 + elder).then_some(Blow { skill, dir: 0, far, aim: None }),
            Some(Skill::Pounce) => ray.filter(|_| far <= 3 + elder).map(|dir| Blow { skill, dir, far, aim: None }),
            // A moth needs no straight line: it aims at somebody, and the shot follows.
            _ if me.hunter.range() > 1 => (far <= me.sight(skill)).then_some(Blow { skill, dir: at.closest(prey), far, aim }),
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
        after.kneeling.clear();
        let mut events = vec![];
        if after.over.is_none() && !after.decided() {
            after.end(&mut events);
            after.settle(&mut events);
        }
        Forecast { loss: self.hero.hp - after.hero.hp, fire_loss: self.fire - after.fire, events, after }
    }
    /// The state after an action, or `None` when it isn't legal.
    pub fn after(&self, a: Act) -> Option<Fight> {
        let mut f = self.clone();
        f.act(a).ok()?;
        Some(f)
    }
}

