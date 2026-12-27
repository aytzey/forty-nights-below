//! One expedition: a room, two doors, a camp, two doors, and the Elder's den. Three people. And what is kept for the next one.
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
/// What somebody gets up with who went down in a fight that was won: this part of their HP.
pub const RISE: i32 = 4;

/// How many parts one may take after a fight. One more when nobody got away.
pub const TAKE: usize = 1;
/// Parts that somebody new wears already, at most: one for every expedition before.
pub const NEW: usize = 3;
/// What the first three can do, so that the pieces of the tricks lie at hand.
pub const FIRST: [[Skill; 3]; 3] = [[Skill::Shoot, Skill::Pin, Skill::RopeArrow], [Skill::Hammer, Skill::Heave, Skill::Stomp], [Skill::Moonfire, Skill::Blaze, Skill::Dust]];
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
    /// The three who go.
    Party,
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
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Fate {
    /// The Elder is dead.
    Won,
    /// Nobody came back.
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
    /// Everybody of yours who didn't come back, and the expedition they went on.
    pub graves: Vec<(Person, u32)>,
    pub herd: Vec<Beast>,
    /// Who leads the wood.
    pub elder: u32,
    /// The layer you stand before or in.
    pub layer: usize,
    /// All rooms, layer by layer. Those after the camp are only dealt there.
    pub rooms: Vec<Vec<Room>>,
    /// Which of them you took.
    pub taken: Vec<usize>,
    /// Where the Elder lives. It stays the same as long as it does.
    pub den: Board,
    /// What lies before each at the camp: one of all these is learnt.
    pub offers: Vec<(u32, [Skill; 2])>,
    /// Hexes you may turn into thorns before every fight.
    pub stakes: u8,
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
    /// Elders killed.
    pub elders: u32,
    /// The three and the Elder as they were when you went down, and what became of whom since then.
    #[serde(default)]
    pub began: Vec<Person>,
    #[serde(default)]
    pub led: Option<Beast>,
    #[serde(default)]
    pub feats: Vec<(u32, Feat)>,
    /// Beasts that got away on this expedition.
    #[serde(default)]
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
            dice, trip: 1, people: vec![], graves: vec![], herd, elder, layer: 0, rooms: vec![], taken: vec![], den, offers: vec![], stakes: 0, stage: Stage::Party, harm: [0; 6], seen: 0, more: 0, drowsy: vec![],
            kills: 0, fled: 0, elders: 0, began: vec![], led: None, feats: vec![], gone: vec![], next, folk: FOLK, shape: SHAPES,
        };
        run.recruit();
        run.lay();
        run
    }
    /// Somebody new for every empty place, so that each class is there once.
    fn recruit(&mut self) {
        for &c in CLASSES {
            if self.people.iter().any(|p| p.class == c) { continue }
            let first = self.folk < FOLK + 3;
            // Names come back only when all have been used, looks never twice in a row.
            let last = self.graves.iter().rev().find(|g| g.0.class == c).map(|g| g.0.look);
            let look = if first { 0 } else { (last.unwrap_or(0) + 1 + self.dice.pick(2) as u8) % 3 };
            let name = if first { c as u8 } else {
                let free: Vec<u8> = (3..PEOPLE.len() as u8).filter(|&n| !self.people.iter().chain(self.graves.iter().map(|g| &g.0)).any(|p| p.name == n)).collect();
                if free.is_empty() { 3 + self.dice.pick(PEOPLE.len() - 3) as u8 } else { free[self.dice.pick(free.len())] }
            };
            self.folk += 1;
            let mut p = Person::new(self.folk, name, c, look, &mut self.dice);
            // Three people, three natures and no flaw twice. A sleepwalker can't be placed, and placing is the first thing the game shows.
            while first && p.is(Quirk::Sleepwalker) || self.people.iter().any(|o| o.nature == p.nature || o.flaw == p.flaw) { p = Person::new(self.folk, name, c, look, &mut self.dice) }
            if first { p.skills = FIRST[c as usize].map(Some).into_iter().chain([None]).collect::<Vec<_>>().try_into().unwrap() }
            // Whoever comes later has met the wood already.
            let mut places = PLACES.to_vec();
            self.dice.shuffle(&mut places);
            for &q in places.iter().take((self.trip as usize - 1).min(NEW)) { p.parts[q as usize] = Some(BODIES[self.dice.pick(6)]) }
            self.people.push(p);
        }
        self.people.sort_by_key(|p| p.class);
    }
    fn beast(&self, id: u32) -> Option<&Beast> {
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
        let odd = self.odd(&[]);
        self.rooms = vec![vec![Room::Beasts(packs.remove(0))], vec![Room::Beasts(packs.remove(0)), odd]];
        for r in &mut self.rooms { self.dice.shuffle(r) }
        (self.layer, self.taken) = (0, vec![]);
    }
    /// The second half, after the wood had its night: those who got away stand in front, the Elder at the end.
    fn lay_on(&mut self, dusk: &Dusk) {
        let others: Vec<Beast> = self.herd.iter().filter(|b| b.id != self.elder).copied().collect();
        let lead: Vec<u32> = dusk.grown.iter().map(|g| g.1.id).filter(|&id| id != self.elder).take(3).collect();
        // On the last expedition there is one more.
        let friends = PACK - 1 + (self.trip as usize >= EXTRA.len()) as usize;
        let [a, b, mut last]: [Vec<u32>; 3] = deal(&others, &lead, &[PACK + 1, PACK + 1, friends], &mut self.dice).try_into().unwrap();
        last.insert(0, self.elder);
        self.rooms.push(vec![]);
        for mut r in [vec![Room::Beasts(a), Room::Beasts(b)], vec![Room::Beasts(last)]] {
            self.dice.shuffle(&mut r);
            self.rooms.push(r);
        }
    }
    /// Something else than beasts, and not what was there before.
    fn odd(&mut self, before: &[Room]) -> Room {
        loop {
            let r = if self.dice.pick(4) == 0 { Room::Chest } else { Room::Strange(THINGS[self.dice.pick(THINGS.len())]) };
            if !before.contains(&r) { return r }
        }
    }

    // ---- the way down
    /// The rooms you can choose from now.
    pub fn doors(&self) -> &[Room] {
        if matches!(self.stage, Stage::Path) { self.rooms.get(self.layer).map_or(&[], |r| r) } else { &[] }
    }
    pub fn alive(&self) -> impl Iterator<Item = &Person> {
        self.people.iter().filter(|p| !p.dead)
    }
    /// Down the stairs, into the first room.
    pub fn go(&mut self) -> Vec<Event> {
        if !matches!(self.stage, Stage::Party) { return vec![] }
        (self.began, self.led, self.feats, self.gone) = (self.people.clone(), self.beast(self.elder).copied(), vec![], vec![]);
        self.stage = Stage::Path;
        self.enter(0)
    }
    /// Through one of the doors. Whoever stands behind the other one is left in peace, and the wood grows by it.
    pub fn enter(&mut self, door: usize) -> Vec<Event> {
        let Some(room) = self.doors().get(door).cloned() else { return vec![] };
        for (i, r) in self.rooms[self.layer].clone().iter().enumerate() {
            if let Room::Beasts(all) = r && i != door {
                for b in self.herd.iter_mut().filter(|b| all.contains(&b.id)) { if b.today == Today::Unmet { b.today = Today::Passed } }
            }
        }
        self.taken.push(door);
        match room {
            Room::Beasts(_) => return self.meet(&room),
            Room::Strange(t) => self.stage = Stage::Strange(t),
            Room::Chest => {
                let mut all: Vec<Part> = Part::all().collect();
                self.dice.shuffle(&mut all);
                all.truncate(4);
                self.stage = Stage::Spoils { parts: all, take: 1, away: vec![] };
            }
        }
        vec![]
    }
    fn meet(&mut self, room: &Room) -> Vec<Event> {
        let mut pack = self.pack(room);
        // Whoever was woken comes too: somebody who stands nowhere.
        let placed: Vec<u32> = self.rooms.iter().flatten().filter_map(|r| if let Room::Beasts(b) = r { Some(b.clone()) } else { None }).flatten().collect();
        let mut idle: Vec<Beast> = self.herd.iter().filter(|b| !placed.contains(&b.id) || b.today == Today::Passed).filter(|b| !pack.iter().any(|o| o.id == b.id)).copied().collect();
        idle.sort_by_key(|b| std::cmp::Reverse(b.age));
        pack.extend(idle.into_iter().take(std::mem::take(&mut self.more)));
        let elder = pack.iter().any(|b| b.id == self.elder).then_some(self.elder);
        let gentle = self.trip == 1 && self.layer == 0;
        let drowsy = std::mem::take(&mut self.drowsy);
        let (mut tries, extra) = (0, self.extra());
        let (f, ev) = loop {
            let mut board = if self.layer == LAYERS - 1 { self.den.clone() } else { Board::make(self.shape, PLACE[self.layer], &mut self.dice) };
            // The first room of all has nothing in it but thorns.
            if gentle { for t in &mut board.tiles { if !matches!(t, Tile::Rock | Tile::Ground) { *t = Tile::Thorn } } }
            let cast = Cast { board, party: self.people.clone(), pack: pack.clone(), elder, stakes: self.stakes, extra, seen: self.seen, gentle, drowsy: drowsy.clone() };
            let (f, ev) = Fight::new(cast, &mut self.dice);
            tries += 1;
            // And in it a beast can be turned on a friend by moving one of yours. Nothing else shows that they can be.
            if !gentle || tries == 200 || f.turns() { break (f, ev) }
        };
        self.shape = f.board.shape;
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
                    // The first of these that ever happens to them stays for life.
                    let grudge = u.hurt_by.and_then(|id| f.find(id)).is_some_and(|o| o.away);
                    let marks = [(!u.up && grudge, Quirk::Grudge), (u.risen, Quirk::Hums), (won && u.up && u.hp <= 0, Quirk::LuckyCoin), (u.earned >> Quirk::BigHands as u8 & 1 == 1, Quirk::BigHands), (u.earned >> Quirk::Poacher as u8 & 1 == 1, Quirk::Poacher)];
                    // In a fight that was won nobody dies. In a lost one whoever went down last holds the stairs for the others.
                    let mut x = Person { hp: u.hp.max(1), fear: u.fear.min(TERROR - 1), broken: u.broken, wound: p.wound || !u.up, dead: !won && f.last == Some(p.id), mark: p.mark.or(marks.iter().find(|m| m.0).map(|m| m.1)), ..p };
                    if !u.up { x.hp = x.max_hp() / RISE }
                    x.hp = x.hp.min(x.max_hp());
                    *q = x;
                }
                Kind::Beast(b) => {
                    for k in 0..6 { self.harm[k] += u.hurt[k] }
                    // Fallen, or gone and alive.
                    if !u.up && !u.away {
                        self.kills += 1;
                        if b.id == self.elder { self.feats.push((u.hurt_by.unwrap_or(0), Feat::Slew(b))) }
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
        for p in self.people.iter().filter(|p| p.dead) { if self.graves.iter().all(|g| g.0.id != p.id) { self.graves.push((*p, self.trip)) } }
        if !won {
            for p in self.people.iter_mut().filter(|p| !p.dead && p.mark.is_none()) { p.mark = Some(Quirk::OtherHalf) }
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
        let greedy = clean && self.alive().any(|p| p.nature == Nature::Greedy);
        let take = (TAKE + clean as usize + greedy as usize).min(all.len());
        self.stage = Stage::Spoils { parts: all, take, away };
    }
    /// Sews part `i` of those on the ground onto somebody. What was there before is gone.
    pub fn sew(&mut self, i: usize, person: u32) -> bool {
        let Stage::Spoils { parts, take, .. } = &mut self.stage else { return false };
        let Some(&part) = parts.get(i) else { return false };
        let Some(p) = self.people.iter_mut().find(|p| p.id == person && !p.dead) else { return false };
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
        let p = self.people.iter().find(|p| p.id == person && !p.dead)?;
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
                Deal::All(n) => for p in &mut self.people { p.fear = (p.fear + n).clamp(0, TERROR - 1) },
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
    /// Whoever got away on this expedition and wasn't met again stands with the Elder at the end, in the place of a stranger.
    fn follow(&mut self) {
        let met: Vec<u32> = (CAMP + 1..self.layer).filter_map(|k| self.rooms[k].get(self.taken[k])).flat_map(|r| self.pack(r)).map(|b| b.id).collect();
        let back: Vec<u32> = self.gone.iter().copied().filter(|&id| self.beast(id).is_some() && !met.contains(&id)).collect();
        let Some(Room::Beasts(all)) = self.rooms[self.layer].first_mut() else { return };
        for id in back.into_iter().filter(|id| !all.contains(id)).collect::<Vec<_>>() {
            if let Some(k) = all.iter().rposition(|o| *o != self.elder && !self.gone.contains(o)) { all[k] = id }
        }
    }
    fn wins(&mut self) -> Stage {
        // It can outlast you.
        if self.beast(self.elder).is_some() { return Stage::End(Fate::Back) }
        self.elders += 1;
        Stage::End(Fate::Won)
    }
    /// What somebody heals at the fire.
    pub fn heals(&self, person: &Person) -> i32 {
        let sweet = self.alive().any(|p| p.is(Quirk::SweetTooth) && p.id != person.id);
        (FIRE - if sweet { 3 } else { 0 } - if person.is(Quirk::LightSleeper) { 4 } else { 0 }).min(person.max_hp() - person.hp)
    }
    /// Two skills of their own class lie before each of the three.
    fn offer(&mut self) {
        self.offers = vec![];
        for p in self.people.clone().iter().filter(|p| !p.dead) {
            let mut all: Vec<Skill> = p.class.skills().iter().copied().filter(|&s| !p.skills.contains(&Some(s))).collect();
            self.dice.shuffle(&mut all);
            self.offers.push((p.id, [all[0], all[1]]));
        }
    }
    /// The fire, one skill for one of them, and then the wood has its night.
    pub fn learn(&mut self, person: u32, s: Skill) -> bool {
        if !matches!(self.stage, Stage::Camp) || !self.offers.iter().any(|o| o.0 == person && o.1.contains(&s)) { return false }
        let heal: Vec<i32> = self.people.iter().map(|p| self.heals(p)).collect();
        for (p, n) in self.people.iter_mut().zip(heal) {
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
    /// The night is over, or the end has been read: on the way again, or down once more.
    pub fn wake(&mut self) {
        match &self.stage {
            Stage::Night(_) if self.layer > CAMP && self.layer < LAYERS && self.rooms.len() > CAMP => self.stage = Stage::Path,
            Stage::Night(_) => self.stage = Stage::Party,
            Stage::End(_) => {
                // Whoever came home is well again and keeps what has grown.
                self.people.retain(|p| !p.dead);
                for p in &mut self.people { (p.wound, p.fear, p.broken, p.trips) = (false, 0, false, p.trips.saturating_add(1)); p.hp = p.max_hp() }
                self.trip += 1;
                self.recruit();
                (self.kills, self.fled, self.more, self.drowsy) = (0, 0, 0, vec![]);
                let dusk = night(&mut self.herd, std::mem::take(&mut self.harm), FEEDS, true, &mut self.next, &mut self.dice);
                // The one you know best leads the wood now.
                if self.beast(self.elder).is_none() {
                    let heir = self.herd.iter_mut().max_by_key(|b| (b.away, b.killed.is_some(), b.age, b.wild.is_some(), std::cmp::Reverse(b.id))).unwrap();
                    (heir.elder, self.elder) = (true, heir.id);
                    let land = self.dice.pick(4);
                    self.den = Board::make(self.den.shape, land, &mut self.dice);
                }
                self.lay();
                self.stage = Stage::Night(Box::new(dusk));
            }
            _ => {}
        }
    }
}
