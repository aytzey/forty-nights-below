//! One winter: an evening at home, then an expedition of three people, a room, two doors, a camp, two doors, and the Elder's den. Eight times.
use crate::*;
use serde::{Deserialize, Serialize};

/// Layers of the way down. The third is the camp, the last is the Elder's den.
pub const LAYERS: usize = 5;
pub const CAMP: usize = 2;
/// The land of each layer. The deeper, the stranger the ground.
pub const PLACE: [usize; LAYERS] = [0, 1, 1, 2, 3];
/// How many beasts wait in a room before the camp and after it. In the den as many as before it, with the Elder.
pub const PACK: usize = 4;
/// How many the wood feeds.
pub const FEEDS: usize = 18;
/// HP that every beast has more, by expedition. The one screw for how hard it is.
pub const EXTRA: [i32; 8] = [24, 27, 31, 34, 35, 35, 35, 35];
pub const FIRE: i32 = 11;
/// Expeditions of a winter, and the nights each of them takes.
pub const TRIPS: u32 = 8;
pub const NIGHTS: u32 = 5;
/// How many go down.
pub const PARTY: usize = 3;
/// How many live at home, without the Den and with it.
pub const BEDS: [usize; 2] = [4, 6];
/// Parts that lie on the Market's table every evening.
pub const SHELF: usize = 3;
/// What somebody gets up with who went down in a fight that was won: this part of their HP.
pub const RISE: i32 = 4;
/// How many parts one may take after a fight. One more when nobody got away.
pub const TAKE: usize = 1;
/// Parts that somebody new wears already, at most: one for every expedition before.
pub const NEW: usize = 3;
/// What the first four can do, so that the pieces of the tricks lie at hand: Wren, Bram, Hazel and Ansel.
pub const FIRST: [[Skill; 3]; 4] = [[Skill::Shoot, Skill::Pin, Skill::RopeArrow], [Skill::Hammer, Skill::Heave, Skill::Stomp], [Skill::Moonfire, Skill::Blaze, Skill::Dust], [Skill::Shoot, Skill::Watch, Skill::RopeArrow]];
/// Something strange. What it does depends on who touches it, and is written on them before.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Thing {
    Fruit,
    Grave,
    Ring,
    Rope,
}
pub const THINGS: &[Thing] = &[Thing::Fruit, Thing::Grave, Thing::Ring, Thing::Rope];
impl Thing {
    pub fn name(self) -> &'static str {
        ["Red Fruit", "Open Grave", "Mushroom Ring", "Bell Rope"][self as usize]
    }
    pub fn text(self) -> &'static str {
        ["It hums when you look at it.", "You know the name on the board.", "Somebody has slept here.", "It goes up into the dark."][self as usize]
    }
}
/// What touching something does. Everything of it is certain.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Deal {
    /// A part grows, in this place.
    Grows(Part),
    /// Learns this, in the fourth place.
    Learns(Skill),
    Heals(i32),
    Fear(i32),
    /// Fear for everybody.
    All(i32),
    /// One more beast in the next fight.
    Wakes,
    /// Starts the next fight asleep.
    Drowsy,
}
impl Deal {
    pub fn text(self) -> String {
        match self {
            Deal::Grows(p) => format!("Grows {}", p.name()),
            Deal::Learns(s) => format!("Learns {}", s.name()),
            Deal::Heals(n) => format!("Heals {n}"),
            Deal::Fear(n) => if n > 0 { format!("Gets {n} fear") } else { format!("Loses {} fear", -n) },
            Deal::All(n) => if n > 0 { format!("Everybody gets {n} fear") } else { format!("Everybody loses {} fear", -n) },
            Deal::Wakes => "One more beast in the next fight".into(),
            Deal::Drowsy => "Starts the next fight asleep".into(),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Room {
    /// These beasts, by id.
    Beasts(Vec<u32>),
    Strange(Thing),
    /// Somebody else's bag: four parts to choose from.
    Chest,
}
/// A room and the ground that is fought on there. Both are dealt long before, so that the door can show them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Door {
    pub room: Room,
    /// Nothing where nobody fights.
    pub board: Option<Board>,
}
/// Somebody who stayed behind.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Grave {
    pub who: Person,
    /// The expedition they went on.
    pub trip: u32,
    pub lines: [String; 2],
}
/// What this part would work together with if this one wore it: skills and parts of theirs, and what friends do to beasts.
pub fn goes<'a>(people: impl IntoIterator<Item = &'a Person>, who: &Person, part: Part) -> Vec<(u32, Perk)> {
    let mut all = vec![];
    for p in people.into_iter().filter(|p| !p.dead) {
        let fits = |t: Tie| p.id == who.id || t.shared();
        for s in p.skills.into_iter().flatten() { if part.wants().is_some_and(|t| fits(t) && s.makes().contains(&t)) { all.push((p.id, Perk::Skill(s))) } }
        for q in p.worn().filter(|q| q.1 != part.1 || p.id != who.id) {
            if part.wants().is_some_and(|t| fits(t) && q.makes() == Some(t)) || part.makes().is_some_and(|t| fits(t) && q.wants() == Some(t)) { all.push((p.id, Perk::Part(q))) }
        }
    }
    all
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Stage {
    /// The evening: who goes, and what is mended or taken from the Market.
    Home,
    /// Two ways on.
    Path,
    Fight(Box<Fight>),
    /// What lies on the ground: these parts, so many can still be taken. And whoever got away with theirs.
    Spoils { parts: Vec<Part>, take: usize, away: Vec<Beast> },
    Strange(Thing),
    Camp,
    /// The wood's turn.
    Night(Box<Dusk>),
    End(Fate),
    /// The winter is over. True: the last den was won.
    Spring(bool),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Fate {
    /// The Elder is dead.
    Won,
    /// One of the three stayed behind.
    Lost,
    /// You turned back.
    Back,
}
/// What is worth telling about somebody when it is over.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Feat {
    /// Walked out of a fight at 0 HP.
    Edge,
    Broke,
    Rose,
    /// Struck down this Elder.
    Slew(Beast),
    /// Died in this layer, of this one. Nobody: the wood itself did it.
    Fell(usize, Option<Beast>),
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Run {
    pub dice: Dice,
    /// The first expedition is 1.
    pub trip: u32,
    pub people: Vec<Person>,
    /// Who goes down, or stands at the stairs.
    pub party: Vec<u32>,
    pub graves: Vec<Grave>,
    /// What stands at home, in the order it was mended: the last is the first to fall.
    pub houses: Vec<House>,
    /// So many ruins can be mended now.
    pub mend: u8,
    /// What lies on the Market's table this evening. One of them is yours.
    pub shelf: Vec<Part>,
    /// How the last expedition ended, which house fell for it, and who has come up the stairs since.
    pub ended: Option<Fate>,
    pub fell: Option<House>,
    pub came: Option<u32>,
    pub herd: Vec<Beast>,
    /// Who leads the wood.
    pub elder: u32,
    /// The layer you stand before or in.
    pub layer: usize,
    /// All rooms, layer by layer. Those after the camp are only dealt there.
    pub rooms: Vec<Vec<Door>>,
    /// Which of them you took.
    pub taken: Vec<usize>,
    /// Where the Elder lives. It stays the same as long as it does.
    pub den: Board,
    /// What lies before each at the camp: one of all these is learnt.
    pub offers: Vec<(u32, [Skill; 2])>,
    pub stage: Stage,
    /// Damage your people did since the last night, by way.
    pub harm: [i32; 6],
    /// Wild things you have seen, a bit each.
    pub seen: u16,
    /// Beasts that join the next fight, and people who start it asleep.
    pub more: usize,
    pub drowsy: Vec<u32>,
    /// Killed and got away, this time.
    pub kills: u32,
    pub fled: u32,
    /// Every ruse of this winter in the order they were found: in how many fights, and who did it first.
    pub ruses: Vec<(Ruse, u8, u32)>,
    /// Elders killed.
    pub fallen: Vec<Beast>,
    /// The three and the Elder as they were when you went down, and what became of whom since then.
    pub began: Vec<Person>,
    pub led: Option<Beast>,
    pub feats: Vec<(u32, Feat)>,
    /// Beasts that got away on this expedition.
    pub gone: Vec<u32>,
    next: u32,
    folk: u32,
    shape: u8,
}
impl Run {
    pub fn new(seed: u64) -> Self {
        let mut dice = Dice(seed);
        let mut next = dice.pick(40) as u32;
        let mut herd = wood(&mut next, &mut dice);
        // The first Elder is one you can't forget: a boar with two heads.
        let boar = herd.iter().position(|b| b.body == Body::Boar && b.age > 0).unwrap();
        (herd[boar].wild, herd[boar].age, herd[boar].elder) = (Some(Wild::TwoHeaded), 2, true);
        let elder = herd[boar].id;
        let den = Board::make(SHAPES, PLACE[LAYERS - 1], &mut dice);
        let mut run = Self {
            dice, trip: 1, people: vec![], party: vec![], graves: vec![], houses: vec![], mend: 0, shelf: vec![], ended: None, fell: None, came: None, herd, elder, layer: 0, rooms: vec![], taken: vec![], den, offers: vec![], stage: Stage::Home,
            harm: [0; 6], seen: 0, more: 0, drowsy: vec![], kills: 0, fled: 0, ruses: vec![], fallen: vec![], began: vec![], led: None, feats: vec![], gone: vec![], next, folk: FOLK, shape: SHAPES,
        };
        for (k, skills) in FIRST.iter().enumerate() {
            // The second archer looks different.
            let p = run.joins(k as u8, skills[0].class(), (k == 3) as u8);
            for (s, new) in p.skills.iter_mut().zip(skills) { *s = Some(*new) }
        }
        run.people.sort_by_key(|p| (p.class, p.id));
        run.lay();
        run
    }
    /// Somebody who comes to live here. No two have the same nature or the same flaw. A sleepwalker can't be placed, and placing is the first thing the game shows.
    fn joins(&mut self, name: u8, class: Class, look: u8) -> &mut Person {
        self.folk += 1;
        let mut p = Person::new(self.folk, name, class, look, &mut self.dice);
        while self.trip == 1 && p.is(Quirk::Sleepwalker) || self.people.iter().any(|o| o.nature == p.nature || o.flaw == p.flaw) { p = Person::new(self.folk, name, class, look, &mut self.dice) }
        self.people.push(p);
        self.people.last_mut().unwrap()
    }
    /// If there is a bed somebody new comes up the stairs, of the class of which fewest live here.
    fn recruit(&mut self) {
        if self.people.len() >= self.beds() { return }
        let many = |c: Class| self.people.iter().filter(|p| p.class == c).count();
        let few = CLASSES.iter().map(|&c| many(c)).min().unwrap();
        let classes: Vec<Class> = CLASSES.iter().copied().filter(|&c| many(c) == few).collect();
        // A name nobody had this winter, and a look that neither anybody here nor the last grave has.
        let last = self.graves.last().map(|g| (g.who.class, g.who.look));
        let names: Vec<u8> = (FIRST.len() as u8..PEOPLE.len() as u8).filter(|&n| !self.people.iter().chain(self.graves.iter().map(|g| &g.who)).any(|p| p.name == n)).collect();
        let class = classes[self.dice.pick(classes.len())];
        let looks: Vec<u8> = (0..3).filter(|&l| last != Some((class, l)) && !self.people.iter().any(|p| (p.class, p.look) == (class, l))).collect();
        let look = looks[self.dice.pick(looks.len())];
        // One that goes with the painted face, as long as there is one.
        let fit: Vec<u8> = names.iter().copied().filter(|&n| suits(n, class, look)).collect();
        let names = if fit.is_empty() { names } else { fit };
        let name = names[self.dice.pick(names.len())];
        // They have met the wood already.
        let mut places = PLACES.to_vec();
        self.dice.shuffle(&mut places);
        let worn: Vec<(Place, Body)> = places.into_iter().take((self.trip as usize - 1).min(NEW)).map(|q| (q, BODIES[self.dice.pick(6)])).collect();
        let p = self.joins(name, class, look);
        for (q, b) in worn { p.parts[q as usize] = Some(b) }
        self.came = Some(p.id);
        self.people.sort_by_key(|p| (p.class, p.id));
    }
    /// How many can live here.
    pub fn beds(&self) -> usize {
        BEDS[self.stands(House::Den) as usize]
    }
    pub fn stands(&self, h: House) -> bool {
        self.houses.contains(&h)
    }
    /// "Night 6 of 40".
    pub fn night(&self) -> u32 {
        1 + (self.trip - 1) * NIGHTS
    }
    pub fn beast(&self, id: u32) -> Option<&Beast> {
        self.herd.iter().find(|b| b.id == id)
    }
    /// The beasts of a room.
    pub fn pack(&self, r: &Room) -> Vec<Beast> {
        if let Room::Beasts(all) = r { all.iter().filter_map(|&id| self.beast(id)).copied().collect() } else { vec![] }
    }
    /// HP that every beast has more on this expedition.
    pub fn extra(&self) -> i32 {
        EXTRA[(self.trip as usize - 1).min(EXTRA.len() - 1)]
    }
    /// The three who go down, one who has fallen on the way too.
    pub fn trio(&self) -> impl Iterator<Item = &Person> {
        self.people.iter().filter(|p| self.party.contains(&p.id))
    }
    /// Somebody of yours, alive or in a grave.
    pub fn person(&self, id: u32) -> Option<&Person> {
        self.people.iter().chain(self.graves.iter().map(|g| &g.who)).find(|p| p.id == id)
    }

    // ---- the evening
    /// To the stairs, or back from there. False when three stand there already.
    pub fn choose(&mut self, id: u32) -> bool {
        if !matches!(self.stage, Stage::Home) || !self.alive().any(|p| p.id == id) { return false }
        if let Some(k) = self.party.iter().position(|&p| p == id) { self.party.remove(k); return true }
        if self.party.len() == PARTY { return false }
        self.party.push(id);
        true
    }
    /// Three stand at the stairs.
    pub fn ready(&self) -> bool {
        matches!(self.stage, Stage::Home) && self.party.len() == PARTY
    }
    /// Mends this ruin, for a fallen Elder. What it does it does from this evening on.
    pub fn mend(&mut self, h: House) -> bool {
        if !matches!(self.stage, Stage::Home) || self.mend == 0 || self.stands(h) { return false }
        self.mend -= 1;
        self.houses.push(h);
        if h == House::Market { self.stock() }
        if self.came.is_none() { self.recruit() }
        true
    }
    fn stock(&mut self) {
        self.shelf = if self.stands(House::Market) { self.parts(SHELF) } else { vec![] };
    }
    /// So many parts of any kind.
    fn parts(&mut self, n: usize) -> Vec<Part> {
        let mut all: Vec<Part> = Part::all().collect();
        self.dice.shuffle(&mut all);
        all.truncate(n);
        all
    }
    /// Part `i` of those on the Market's table, for somebody who lives here. The others are gone then.
    pub fn buy(&mut self, i: usize, person: u32) -> bool {
        if !matches!(self.stage, Stage::Home) { return false }
        let Some(&part) = self.shelf.get(i) else { return false };
        let Some(p) = self.people.iter_mut().find(|p| p.id == person) else { return false };
        p.parts[part.1 as usize] = Some(part.0);
        self.shelf.clear();
        true
    }
    /// What the Tower shows in the evening: room one and both doors behind it. Nothing without it.
    pub fn view(&self) -> &[Vec<Door>] {
        if matches!(self.stage, Stage::Home) && self.stands(House::Tower) { &self.rooms } else { &[] }
    }
    /// What the wood has learnt from you, in one sentence: the answer most of them have grown, and how many have it.
    pub fn say(&self) -> String {
        let learnt = |w: Way| self.herd.iter().filter(|b| b.gift == Some(w.answer())).count();
        let most = WAYS.iter().rev().copied().max_by_key(|&w| learnt(w)).unwrap();
        if learnt(most) == 0 { return "The wood knows nothing about you yet.".into() }
        let n = self.herd.iter().filter(|b| b.has(most.answer())).count();
        let (many, one, why) = [
            ("are swift", "is swift", "You shot most."), ("wear shells", "wears a shell", "You struck most."), ("fly", "flies", "You pushed most."),
            ("burn", "burns", "You lit most."), ("are venomous", "is venomous", "You poisoned most."), ("have tusks", "has tusks", "You let them hit each other."),
        ][most as usize];
        format!("{n} of {} {} now. {why}", self.herd.len(), if n == 1 { one } else { many })
    }

    // ---- the rooms
    /// New ground. The first room of all has nothing in it but thorns.
    fn ground(&mut self, layer: usize) -> Board {
        let mut board = Board::make(self.shape, PLACE[layer], &mut self.dice);
        self.shape = board.shape;
        if self.trip == 1 && layer == 0 { for t in &mut board.tiles { if !matches!(t, Tile::Rock | Tile::Ground) { *t = Tile::Thorn } } }
        board
    }
    fn lair(&mut self, layer: usize, pack: Vec<u32>) -> Door {
        Door { room: Room::Beasts(pack), board: Some(self.ground(layer)) }
    }
    /// The first half of the way: a room, then two doors.
    fn lay(&mut self) {
        let others: Vec<Beast> = self.herd.iter().filter(|b| b.id != self.elder).copied().collect();
        let mut lead: Vec<u32> = others.iter().filter(|b| b.away > 0).map(|b| b.id).collect();
        lead.truncate(2);
        let mut packs = deal(&others, &lead, &[PACK, PACK], &mut self.dice);
        if self.trip == 1 {
            // The first room of all is always the same four.
            let four = [(Body::Boar, true), (Body::Shell, true), (Body::Fox, false), (Body::Newt, false)];
            let ids: Vec<u32> = four.iter().filter_map(|&(b, grown)| others.iter().find(|o| o.body == b && (o.stage() > 0) == grown).map(|o| o.id)).collect();
            for b in &mut self.herd { if ids.contains(&b.id) { b.wild = None } }
            let rest: Vec<Beast> = others.iter().filter(|b| !ids.contains(&b.id)).copied().collect();
            packs = vec![ids, deal(&rest, &[], &[PACK], &mut self.dice).remove(0)];
        }
        let one = self.lair(0, packs.remove(0));
        // Something else than beasts.
        let odd = if self.dice.pick(4) == 0 { Room::Chest } else { Room::Strange(THINGS[self.dice.pick(THINGS.len())]) };
        let mut two = vec![self.lair(1, packs.remove(0)), Door { room: odd, board: None }];
        self.dice.shuffle(&mut two);
        self.rooms = vec![vec![one], two];
        (self.layer, self.taken) = (0, vec![]);
    }
    /// The second half, after the wood had its night. Whoever got away until now is in the den already.
    fn lay_on(&mut self, dusk: &Dusk) {
        let mut den: Vec<u32> = self.waiting().iter().map(|b| b.id).collect();
        let mut others: Vec<Beast> = self.herd.iter().filter(|b| !den.contains(&b.id)).copied().collect();
        if self.trip == TRIPS {
            // On the last evening the den fills up with whoever got away most often.
            others.sort_by_key(|b| (std::cmp::Reverse((b.away, b.age)), b.id));
            let rest = others.split_off(self.friends() + 1 - den.len());
            den.extend(std::mem::replace(&mut others, rest).iter().map(|b| b.id));
        }
        let lead: Vec<u32> = dusk.grown.iter().map(|g| g.1.id).filter(|id| !den.contains(id)).take(3).collect();
        let [a, b, last]: [Vec<u32>; 3] = deal(&others, &lead, &[PACK + 1, PACK + 1, self.friends() + 1 - den.len()], &mut self.dice).try_into().unwrap();
        den.extend(last);
        let two = vec![self.lair(CAMP + 1, a), self.lair(CAMP + 1, b)];
        self.rooms.extend([vec![], two, vec![Door { room: Room::Beasts(den), board: Some(self.den.clone()) }]]);
    }
    /// How many stand beside the Elder in its den. On the last expedition one more.
    fn friends(&self) -> usize {
        PACK - 1 + (self.trip == TRIPS) as usize
    }
    /// Who waits in the den now: the Elder first, then whoever got away on this expedition, in that order, as long as there is room.
    pub fn waiting(&self) -> Vec<Beast> {
        std::iter::once(self.elder).chain(self.gone.iter().copied().filter(|&id| id != self.elder)).filter_map(|id| self.beast(id)).take(1 + self.friends()).copied().collect()
    }

    // ---- the way down
    /// The rooms you can choose from now.
    pub fn doors(&self) -> &[Door] {
        if matches!(self.stage, Stage::Path) { self.rooms.get(self.layer).map_or(&[], |r| r) } else { &[] }
    }
    pub fn alive(&self) -> impl Iterator<Item = &Person> {
        self.people.iter().filter(|p| !p.dead)
    }
    /// Down the stairs, into the first room.
    pub fn go(&mut self) -> Vec<Event> {
        if !self.ready() { return vec![] }
        (self.began, self.led, self.feats) = (self.trio().copied().collect(), self.beast(self.elder).copied(), vec![]);
        self.stage = Stage::Path;
        self.enter(0)
    }
    /// Through one of the doors. Whoever stands behind the other one is left in peace, and the wood grows by it.
    pub fn enter(&mut self, door: usize) -> Vec<Event> {
        let Some(Door { room, board }) = self.doors().get(door).cloned() else { return vec![] };
        for (i, r) in self.rooms[self.layer].clone().iter().enumerate() {
            if let Room::Beasts(all) = &r.room && i != door {
                for b in self.herd.iter_mut().filter(|b| all.contains(&b.id)) { if b.today == Today::Unmet { b.today = Today::Passed } }
            }
        }
        self.taken.push(door);
        match room {
            Room::Beasts(_) => return self.meet(&room, board.unwrap()),
            Room::Strange(t) => self.stage = Stage::Strange(t),
            Room::Chest => self.stage = Stage::Spoils { parts: self.parts(4), take: 1, away: vec![] },
        }
        vec![]
    }
    fn meet(&mut self, room: &Room, board: Board) -> Vec<Event> {
        let mut pack = self.pack(room);
        // Whoever was woken comes too: somebody who stands nowhere.
        let placed: Vec<u32> = self.rooms.iter().flatten().filter_map(|r| if let Room::Beasts(b) = &r.room { Some(b.clone()) } else { None }).flatten().collect();
        let mut idle: Vec<Beast> = self.herd.iter().filter(|b| !placed.contains(&b.id) || b.today == Today::Passed).filter(|b| !pack.iter().any(|o| o.id == b.id)).copied().collect();
        idle.sort_by_key(|b| std::cmp::Reverse(b.age));
        pack.extend(idle.into_iter().take(std::mem::take(&mut self.more)));
        let elder = pack.iter().any(|b| b.id == self.elder).then_some(self.elder);
        let gentle = self.trip == 1 && self.layer == 0;
        let drowsy = std::mem::take(&mut self.drowsy);
        let (mut board, mut tries, extra) = (board, 0, self.extra());
        let (f, ev) = loop {
            let cast = Cast { board, party: self.trio().copied().collect(), pack: pack.clone(), elder, stakes: self.stands(House::Forge) as u8, extra, seen: self.seen, gentle, drowsy: drowsy.clone() };
            let (f, ev) = Fight::new(cast, &mut self.dice);
            tries += 1;
            // In the first room of all a beast can be turned on a friend by moving one of yours. Nothing else shows that they can be.
            if !gentle || tries == 200 || f.turns() { break (f, ev) }
            board = self.ground(0);
        };
        if gentle { self.rooms[0][0].board = Some(f.board.clone()) }
        self.stage = Stage::Fight(Box::new(f));
        ev
    }
    pub fn fight(&self) -> Option<&Fight> {
        if let Stage::Fight(f) = &self.stage { Some(f) } else { None }
    }
    pub fn act(&mut self, a: Act) -> Result<Vec<Event>, &'static str> {
        if let Stage::Fight(f) = &mut self.stage { f.act(a) } else { Err("Nothing to fight here.") }
    }
    /// Yours stand where you want them: the first round begins.
    pub fn open(&mut self) -> Vec<Event> {
        if let Stage::Fight(f) = &mut self.stage { f.open() } else { vec![] }
    }
    pub fn step(&mut self) -> Vec<Event> {
        if let Stage::Fight(f) = &mut self.stage { f.step() } else { vec![] }
    }
    /// The fight is over: count everybody, and see what lies on the ground.
    pub fn leave(&mut self) {
        let Stage::Fight(f) = &self.stage else { return };
        let Some(won) = f.over else { return };
        let f = f.clone();
        self.seen |= f.seen;
        let (mut parts, mut away) = (vec![], vec![]);
        for u in &f.units {
            match u.kind {
                Kind::Person(p) => {
                    let Some(q) = self.people.iter_mut().find(|q| q.id == p.id) else { continue };
                    let by = u.hurt_by.and_then(|id| f.find(id)).and_then(|o| o.beast()).copied();
                    let told = [(u.up && u.hp <= 0, Feat::Edge), (u.broken && !q.broken, Feat::Broke), (u.risen, Feat::Rose), (!won && f.last == Some(p.id), Feat::Fell(self.layer, by))];
                    self.feats.extend(told.into_iter().filter(|t| t.0).map(|t| (p.id, t.1)));
                    // The first of these that ever happens to them stays for life. Of two in one fight the weightier one.
                    let (dead, earned) = (!won && f.last == Some(p.id), |q: Quirk| u.earned >> q as u8 & 1 == 1);
                    let grudge = !u.up && u.hurt_by.and_then(|id| f.find(id)).is_some_and(|o| o.away);
                    let marks = [(!won && !dead, Quirk::OtherHalf), (grudge, Quirk::Grudge), (u.risen, Quirk::Hums), (won && u.up && u.hp <= 0, Quirk::LuckyCoin), (earned(Quirk::BigHands), Quirk::BigHands), (earned(Quirk::Poacher), Quirk::Poacher)];
                    // In a fight that was won nobody dies. In a lost one whoever went down last holds the stairs for the others.
                    let mut x = Person { hp: u.hp.max(1), fear: u.fear.min(TERROR - 1), broken: u.broken, dead, mark: p.mark.or(marks.iter().find(|m| m.0).map(|m| m.1)), ..p };
                    if !u.up { (x.hp, x.wound) = ((u.max + RISE - 1) / RISE, Some(u.hit.unwrap_or(Way::Blow))) }
                    x.hp = x.hp.min(x.max_hp());
                    for &r in RUSES { if f.ruses.contains(&(r, p.id)) { x.did(r) } }
                    *q = x;
                }
                Kind::Beast(b) => {
                    for k in 0..6 { self.harm[k] += u.hurt[k] }
                    // Fallen, or gone and alive.
                    if !u.up && !u.away {
                        self.kills += 1;
                        if b.id == self.elder { self.feats.push((u.hurt_by.unwrap_or(0), Feat::Slew(b))); self.fallen.push(b) }
                        self.herd.retain(|o| o.id != b.id);
                        parts.push(b);
                    } else if let Some(o) = self.herd.iter_mut().find(|o| o.id == b.id) {
                        self.fled += 1;
                        *o = Beast { hurt: u.hurt, today: Today::Away, away: b.away.saturating_add(1), ..b };
                        away.push(*o);
                        if !self.gone.contains(&b.id) { self.gone.push(b.id) }
                    }
                }
            }
        }
        // Each ruse once a fight, however often it was done in it.
        for (k, &(r, by)) in f.ruses.iter().enumerate() {
            if f.ruses[..k].iter().any(|x| x.0 == r) { continue }
            match self.ruses.iter_mut().find(|x| x.0 == r) { Some(x) => x.1 = x.1.saturating_add(1), None => self.ruses.push((r, 1, by)) }
        }
        if !won {
            self.bury(&f);
            self.stage = Stage::End(Fate::Lost);
            return;
        }
        // Every dead one leaves a part of its body, and one of whatever it had learnt. A golden one leaves everything.
        let clean = away.is_empty();
        let mut all: Vec<Part> = vec![];
        let add = |body: Body, all: &mut Vec<Part>, dice: &mut Dice| {
            let free: Vec<Place> = PLACES.iter().copied().filter(|&p| !all.contains(&Part(body, p))).collect();
            if !free.is_empty() { all.push(Part(body, free[dice.pick(free.len())])) }
        };
        for b in &parts {
            for _ in 0..if b.wild == Some(Wild::Golden) { 3 } else { 1 } { add(b.body, &mut all, &mut self.dice) }
            if let Some(g) = b.gift { add(g.body(), &mut all, &mut self.dice) }
        }
        for b in parts.iter().cycle().take(if parts.is_empty() { 0 } else { 12 }) {
            if all.len() >= 5 { break }
            add(b.body, &mut all, &mut self.dice);
        }
        all.truncate(5);
        let greedy = clean && self.trio().any(|p| p.nature == Nature::Greedy);
        let take = (TAKE + clean as usize + greedy as usize).min(all.len());
        self.stage = Stage::Spoils { parts: all, take, away };
    }
    /// A grave for whoever held the stairs, and what is written on it.
    fn bury(&mut self, f: &Fight) {
        let Some(who) = self.trio().find(|p| p.dead).copied() else { return };
        let up: Vec<&str> = self.trio().filter(|p| !p.dead).map(|p| p.name()).collect();
        let hurt = f.find(self.elder).filter(|u| u.up && u.hp * 4 < u.max).and_then(|u| u.beast());
        let line = if let Some(e) = hurt { format!("{} limped away from this one.", e.name()) }
            else if who.trips == 0 { "Went down once.".into() }
            else if who.trips > 1 { format!("Came home {} times.", who.trips) }
            else if let Some(r) = who.second() { format!("Nobody does the {} like this again.", r.name()) }
            else if who.mark == Some(Quirk::LuckyCoin) { "The coin was still in the pocket.".into() }
            else { "Left the boots by the door.".into() };
        self.graves.push(Grave { who, trip: self.trip, lines: [format!("Held the stairs until {} were up.", up.join(" and ")), line] });
    }
    /// Sews part `i` of those on the ground onto somebody. What was there before is gone.
    pub fn sew(&mut self, i: usize, person: u32) -> bool {
        let Stage::Spoils { parts, take, .. } = &mut self.stage else { return false };
        let Some(&part) = parts.get(i) else { return false };
        let Some(p) = self.people.iter_mut().find(|p| p.id == person && self.party.contains(&p.id)) else { return false };
        p.parts[part.1 as usize] = Some(part.0);
        parts.remove(i);
        *take -= 1;
        if *take == 0 || parts.is_empty() { self.on() }
        true
    }
    /// Leaves whatever still lies there.
    pub fn pass(&mut self) {
        if matches!(self.stage, Stage::Spoils { .. } | Stage::Strange(_)) { self.on() }
    }
    /// What a strange thing would do to somebody. Nothing if they won't touch it.
    pub fn deal(&self, person: u32) -> Option<Vec<Deal>> {
        let Stage::Strange(t) = &self.stage else { return None };
        let p = self.trio().find(|p| p.id == person)?;
        if p.nature == Nature::Coward { return None }
        // The same answer every time you look.
        let mut dice = Dice(self.dice.0 ^ (person as u64) << 20 ^ (*t as u64) << 50);
        dice.draw();
        let scare = |n: i32| if p.nature == Nature::Stubborn { 0 } else { n };
        let mut out = vec![];
        match t {
            Thing::Fruit => {
                let mut free: Vec<Place> = PLACES.iter().copied().filter(|&q| p.parts[q as usize].is_none()).collect();
                if free.is_empty() { free = PLACES.to_vec() }
                dice.shuffle(&mut free);
                for &q in free.iter().take(1 + (p.nature == Nature::Greedy) as usize) { out.push(Deal::Grows(Part(BODIES[dice.pick(6)], q))) }
                out.push(Deal::Fear(scare(3)));
            }
            Thing::Grave => {
                let all: Vec<Skill> = SKILLS.iter().copied().filter(|s| s.class() != p.class && !p.skills.contains(&Some(*s))).collect();
                out.push(Deal::Learns(all[dice.pick(all.len())]));
                out.push(Deal::Fear(scare(2)));
            }
            Thing::Ring => {
                out.push(Deal::Heals(p.max_hp() - p.hp));
                if !p.is(Quirk::LightSleeper) { out.push(Deal::Drowsy) }
            }
            Thing::Rope => {
                out.push(Deal::All(-4));
                out.push(Deal::Wakes);
            }
        }
        out.retain(|d| !matches!(d, Deal::Fear(0) | Deal::Heals(0)));
        Some(out)
    }
    /// Somebody touches it.
    pub fn touch(&mut self, person: u32) -> bool {
        let Some(all) = self.deal(person) else { return false };
        for d in all {
            let who = self.people.iter_mut().find(|p| p.id == person).unwrap();
            match d {
                Deal::Grows(p) => who.parts[p.1 as usize] = Some(p.0),
                Deal::Learns(s) => who.skills[3] = Some(s),
                Deal::Heals(n) => who.hp = (who.hp + n).min(who.max_hp()),
                Deal::Fear(n) => who.fear = (who.fear + n).clamp(0, TERROR - 1),
                Deal::All(n) => for p in self.people.iter_mut().filter(|p| self.party.contains(&p.id)) { p.fear = (p.fear + n).clamp(0, TERROR - 1) },
                Deal::Wakes => self.more += 1,
                Deal::Drowsy => self.drowsy.push(person),
            }
        }
        self.dice.draw();
        self.on();
        true
    }
    /// To the next layer.
    fn on(&mut self) {
        self.layer += 1;
        if self.layer == LAYERS - 1 { self.follow() }
        if self.layer == CAMP { self.offer() }
        self.stage = if self.layer == CAMP { Stage::Camp } else if self.layer >= LAYERS { self.wins() } else { Stage::Path };
    }
    /// Whoever got away after the camp stands in the den too, in the place of a stranger.
    fn follow(&mut self) {
        let mut all: Vec<u32> = self.waiting().iter().map(|b| b.id).collect();
        let Some(Door { room: Room::Beasts(pack), .. }) = self.rooms[LAYERS - 1].first_mut() else { return };
        let strangers: Vec<u32> = pack.iter().copied().filter(|id| !all.contains(id)).collect();
        all.extend(strangers);
        all.truncate(pack.len());
        *pack = all;
    }
    fn wins(&mut self) -> Stage {
        // It can outlast you.
        if self.beast(self.elder).is_some() { return Stage::End(Fate::Back) }
        Stage::End(Fate::Won)
    }
    /// What somebody heals at the fire.
    pub fn heals(&self, person: &Person) -> i32 {
        let sweet = self.trio().any(|p| p.is(Quirk::SweetTooth) && p.id != person.id);
        (FIRE - if sweet { 3 } else { 0 } - if person.is(Quirk::LightSleeper) { 4 } else { 0 }).min(person.max_hp() - person.hp)
    }
    /// Two skills of their own class lie before each of the three.
    fn offer(&mut self) {
        self.offers = vec![];
        for p in self.trio().copied().collect::<Vec<_>>() {
            let mut all: Vec<Skill> = p.class.skills().iter().copied().filter(|&s| !p.skills.contains(&Some(s))).collect();
            self.dice.shuffle(&mut all);
            self.offers.push((p.id, [all[0], all[1]]));
        }
    }
    /// The fire, one skill for one of them, and then the wood has its night.
    pub fn learn(&mut self, person: u32, s: Skill) -> bool {
        if !matches!(self.stage, Stage::Camp) || !self.offers.iter().any(|o| o.0 == person && o.1.contains(&s)) { return false }
        let heal: Vec<(u32, i32)> = self.trio().map(|p| (p.id, self.heals(p))).collect();
        for (id, n) in heal {
            let p = self.people.iter_mut().find(|p| p.id == id).unwrap();
            (p.hp, p.broken, p.fear) = (p.hp + n, false, (p.fear - 3).max(0));
            if p.id == person { p.skills[3] = Some(s) }
        }
        let dusk = night(&mut self.herd, std::mem::take(&mut self.harm), FEEDS, false, &mut self.next, &mut self.dice);
        self.lay_on(&dusk);
        self.taken.push(0);
        self.layer = CAMP + 1;
        self.stage = Stage::Night(Box::new(dusk));
        true
    }
    /// Home, with everybody who still walks. The wood keeps the rest.
    pub fn turn_back(&mut self) {
        if matches!(self.stage, Stage::Path) { self.stage = Stage::End(Fate::Back) }
    }
    /// The night is over, or the end has been read: on the way again, or home. After the last expedition it is spring.
    pub fn wake(&mut self) {
        match self.stage {
            Stage::Night(_) => self.stage = if self.layer > CAMP { Stage::Path } else { Stage::Home },
            Stage::End(fate) => {
                self.people.retain(|p| !p.dead);
                // Whoever went is well again but for a wound, and that heals in an expedition at home.
                for p in &mut self.people {
                    if self.party.contains(&p.id) { p.trips = p.trips.saturating_add(1) } else { p.wound = None }
                    (p.fear, p.broken) = (0, false);
                    p.hp = p.max_hp();
                }
                (self.ended, self.fell, self.came) = (Some(fate), if fate == Fate::Lost { self.houses.pop() } else { None }, None);
                if self.trip == TRIPS { self.stage = Stage::Spring(fate == Fate::Won); return }
                let fallen = self.beast(self.elder).is_none();
                self.mend = (self.mend + fallen as u8).min((HOUSES.len() - self.houses.len()) as u8);
                self.trip += 1;
                self.recruit();
                self.stock();
                (self.kills, self.fled, self.more, self.drowsy, self.gone, self.party) = (0, 0, 0, vec![], vec![], vec![]);
                // The one you know best leads the wood now, from a den of its own.
                if fallen {
                    let heir = self.herd.iter_mut().max_by_key(|b| (b.away, b.killed.is_some(), b.age, b.wild.is_some(), std::cmp::Reverse(b.id))).unwrap();
                    (heir.elder, self.elder) = (true, heir.id);
                    let land = self.dice.pick(4);
                    self.den = Board::make(self.den.shape, land, &mut self.dice);
                }
                let dusk = night(&mut self.herd, std::mem::take(&mut self.harm), FEEDS, true, &mut self.next, &mut self.dice);
                self.lay();
                self.stage = Stage::Night(Box::new(dusk));
            }
            _ => {}
        }
    }
}
