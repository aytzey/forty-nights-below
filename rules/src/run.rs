//! One winter: twenty hunts, and after each of them a night in which the wood learns.
use crate::*;
use serde::{Deserialize, Serialize};

pub const NIGHTS: i32 = 40;
/// A hunt every second night; the wood has the other.
pub const HUNTS: i32 = 20;
/// Hunts in one land. The last of them is an Elder's.
pub const LAND: i32 = 5;
/// XP for doing what you came for.
pub const GOAL_XP: i32 = 3;
pub const GOAL_AMBER: i32 = 10;
/// The third fall is the last.
pub const FALLS: i32 = 3;
/// How many the wood feeds, hunt by hunt.
const ROOM: [usize; HUNTS as usize] = [3, 4, 5, 6, 6, 10, 11, 11, 12, 12, 13, 14, 14, 15, 15, 15, 16, 16, 16, 16];
/// After these hunts you find a page of Mina's diary.
pub(crate) const PAGE_HUNTS: [i32; 8] = [2, 4, 7, 9, 12, 14, 17, 19];

pub fn room(hunt: i32) -> usize {
    ROOM[(hunt.clamp(1, HUNTS) - 1) as usize]
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Prize {
    Good(Good),
    /// Whoever sits in the cage.
    Cub(Hunter),
    /// So much more max HP.
    Heart(i32),
}
/// A hunt you can choose.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Road {
    pub goal: Goal,
    pub board: Board,
    pub prize: Option<Prize>,
    pub scene: Option<Scene>,
}
/// What a hunt left you.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Spoils {
    pub xp: i32,
    pub amber: i32,
    pub parts: [i32; 6],
    pub prize: Option<Prize>,
    /// Whoever came home with you for the first time.
    pub kin: Vec<Hunter>,
    /// Whoever had to leave the den for them.
    #[serde(default)]
    pub freed: Vec<Hunter>,
    pub outcome: Option<Outcome>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Stage {
    Fight(Box<Fight>),
    /// What the wood did, and what you brought.
    Dusk(Box<Dusk>),
    Cards(Vec<Card>),
    /// What an Elder left behind: one of these.
    Relic(Vec<Relic>),
    /// A page of Mina's diary.
    Page(usize),
    Home,
    /// The Hart kneels.
    Mercy,
    End(bool),
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Run {
    pub seed: u64,
    pub rng: Dice,
    pub hero: Hero,
    /// 1 to 20.
    pub hunt: i32,
    /// Everybody who hunts you. Nobody comes to a hunt who isn't in it.
    pub wood: Vec<Hunter>,
    /// Whoever walks with you, and whether it limps.
    pub beasts: Vec<(Hunter, bool)>,
    pub stage: Stage,
    pub camp: Camp,
    pub roads: Vec<Road>,
    /// The hunt you are on, or were on last.
    pub road: Option<Road>,
    pub spoils: Spoils,
    /// How often each way has killed this winter, in the order of `WAYS`. The Hart keeps count too.
    pub lessons: [i32; 6],
    /// Everyone who ever lived in this wood.
    pub tree: Vec<Hunter>,
    pub next: u32,
    pub shape: u8,
    /// Bodies you have killed, whose skills you can learn.
    pub slain: Vec<Body>,
    /// An Elder's hoard still to be opened.
    pub hoard: bool,
    /// The last Elder you killed.
    #[serde(default)]
    pub trophy: Option<Hunter>,
    /// Pages of the diary you have read, in earlier winters too.
    pub pages: usize,
    pub page_due: bool,
    pub falls: i32,
    pub kills: i32,
    /// Who ended the winter.
    pub killer: Option<Hunter>,
    /// How the Hart's story ended.
    pub mercy: bool,
    pub folk: People,
}

impl Run {
    pub fn new(class: Class, seed: u64) -> Self {
        let mut rng = Dice(seed);
        let mut next = rng.pick(30) as u32;
        let wood: Vec<Hunter> = Fight::opening(class).1.into_iter().map(|b| { next += 1; Hunter::new(next, b.0, None) }).collect();
        let cub = minas(seed, &mut next);
        let mut run = Self {
            seed, hero: Hero::new(class), hunt: 1, tree: wood.iter().chain([&cub]).cloned().collect(), wood, beasts: vec![(cub, false)], stage: Stage::Home, camp: Camp { amber: 15, ..Default::default() },
            roads: vec![], road: None, spoils: Spoils::default(), lessons: [0; 6], next, shape: SHAPES, slain: vec![], hoard: false, trophy: None, pages: 0, page_due: false, falls: 0, kills: 0, killer: None, mercy: false,
            folk: People::default(), rng,
        };
        let board = Board::shaped(Goal::Alpha, 7, 0, &mut run.rng);
        // With the part of the one that wears the crown it makes three, so the smith has work on the first evening.
        let part = Fight::opening(class).1[2].0.gift();
        run.enter(Road { goal: Goal::Alpha, board, prize: Some(Prize::Good(Good::Part(part, 2))), scene: None });
        if let Stage::Fight(f) = &mut run.stage { f.open() }
        run
    }
    /// The night of this hunt, or the one you sleep through after the last.
    pub fn night(&self) -> i32 {
        (2 * self.hunt - 1).min(NIGHTS)
    }
    /// 0 to 3, and 4 for the last night.
    pub fn land(&self) -> usize {
        if self.hunt >= HUNTS { 4 } else { ((self.hunt - 1) / LAND) as usize }
    }
    /// Whether this hunt is an Elder's.
    pub fn elder(&self) -> bool {
        self.hunt % LAND == 0 && self.hunt < HUNTS
    }
    /// Hunts until the next Elder or the Hart, this one not counted.
    pub fn until(&self) -> i32 {
        (LAND - self.hunt % LAND) % LAND
    }
    pub fn at_home(&self) -> bool {
        matches!(self.stage, Stage::Home)
    }
    pub fn fight(&self) -> Option<&Fight> {
        if let Stage::Fight(f) = &self.stage { Some(f) } else { None }
    }
    /// What the wood has learned best, the most first. Ties go to the earlier way.
    pub fn learned(&self) -> Vec<Gift> {
        let mut all: Vec<(i32, usize)> = (0..6).filter(|&i| self.lessons[i] > 0).map(|i| (-self.lessons[i], i)).collect();
        all.sort();
        all.into_iter().map(|k| WAYS[k.1].gift()).collect()
    }
    /// The next Elder: whoever has lived longest, with the best answer of the wood.
    pub fn heir(&self) -> Option<Hunter> {
        let h = self.wood.iter().max_by_key(|h| (h.age, h.max_hp(), std::cmp::Reverse(h.id)))?;
        Some(self.crown(h.clone()))
    }
    /// An Elder can't be hurt the way you like most, the Hart not the two ways you like most.
    fn crown(&self, mut h: Hunter) -> Hunter {
        h.age = h.age.max(OLD);
        let own = Some(h.body.gift()).filter(|_| h.body != Body::Hart);
        let first = Known::plain(self.hero.class.kit()[0]).way().gift();
        let mut all = self.learned().into_iter().chain([first]).chain(GIFTS).filter(|&g| Some(g) != own);
        h.gift = all.next();
        h.second = all.find(|&g| h.body == Body::Hart && Some(g) != h.gift);
        h
    }
    pub fn hart(&self) -> Hunter {
        self.crown(Hunter { name: "The White Hart".into(), age: OLD, ..Hunter::new(u32::MAX, Body::Hart, None) })
    }
    fn enter(&mut self, road: Road) {
        // The two oldest are there first. The others come as they come.
        let mut pack = self.wood.clone();
        self.rng.shuffle(&mut pack);
        pack.sort_by_key(|h| std::cmp::Reverse(h.age));
        let mut young = pack.split_off(2.min(pack.len()));
        self.rng.shuffle(&mut young);
        // The first of every kind, then the second ones, so that you see who lives here.
        let mut seen = [0; 7];
        young.sort_by_cached_key(|h| { seen[h.body as usize] += 1; seen[h.body as usize] });
        // But before them one who was born last night with an answer: every hunt opens on what the last one taught.
        if let Some(i) = young.iter().position(|h| h.age == 0 && h.gift.is_some()) { young[..=i].rotate_right(1) }
        pack.extend(young);
        // Whoever you let live grows, and the Elder and the Hart with it.
        let age = self.wood.iter().map(|h| h.age).max().unwrap_or(0).max(OLD);
        let mut might = None;
        match road.goal {
            // The strongest wears the crown.
            Goal::Alpha => {
                let i = (0..pack.len()).max_by_key(|&i| (pack[i].age, pack[i].max_hp(), std::cmp::Reverse(pack[i].id))).unwrap_or(0);
                pack[..=i.min(self.wood.len().saturating_sub(1))].rotate_right(1);
            }
            Goal::Elder => {
                if let Some(h) = self.heir() {
                    pack.retain(|o| o.id != h.id);
                    self.wood.iter_mut().filter(|o| o.id == h.id).for_each(|o| *o = h.clone());
                    pack.insert(0, h);
                }
                might = Some(14 * self.hunt / LAND - 10 + 3 * age);
            }
            Goal::Hart => {
                pack.insert(0, self.hart());
                might = Some(80 + 3 * age);
            }
            _ => {}
        }
        let cub = if let Some(Prize::Cub(h)) = &road.prize { Some(h.clone()) } else { None };
        let cast = Cast { pack, might, beasts: self.beasts.clone(), cub, first: if self.hunt == 1 { 3 } else { 4 + self.land().min(3) }, ready: self.hunt > 1, scene: road.scene };
        self.shape = road.board.shape;
        let fight = Fight::new(self.hero.clone(), road.board.clone(), cast, &mut self.rng);
        self.road = Some(road);
        self.stage = Stage::Fight(Box::new(fight));
    }
    pub fn act(&mut self, a: Act) -> Result<Vec<Event>, &'static str> {
        match &mut self.stage {
            Stage::Fight(f) => f.act(a),
            _ => Err("Nothing to fight here."),
        }
    }
    /// The hunt is over: count, go home, and let the wood have its night.
    pub fn leave(&mut self) {
        let Stage::Fight(f) = &self.stage else { return };
        let Some(outcome) = f.over else { return };
        let mut f = f.clone();
        let fell = outcome == Outcome::Dead;
        let last = self.hunt == HUNTS;
        let mut spoils = Spoils { outcome: Some(outcome), ..Default::default() };
        spoils.xp = f.hero.xp - self.hero.xp;
        self.kills += f.dead.len() as i32;
        for (h, w) in &f.dead {
            self.lessons[*w as usize] += 1;
            if !self.slain.contains(&h.body) && h.body != Body::Hart { self.slain.push(h.body) }
            // Whoever falls loses what the night was worth.
            if !fell { spoils.parts[h.part() as usize] += 1 }
        }
        let road = self.road.clone().unwrap();
        if outcome == Outcome::Goal {
            f.hero.xp += GOAL_XP;
            spoils.xp += GOAL_XP;
            spoils.amber = GOAL_AMBER;
            spoils.prize = road.prize.clone().filter(|p| !matches!(p, Prize::Cub(_)));
        }
        self.hero = Hero { hp: f.hero.hp, ..f.hero.clone() };
        if fell {
            self.falls += 1;
            self.killer = f.last.and_then(|id| f.unit(id)).map(|u| u.hunter.clone());
            self.hero.hp = (self.hero.max_hp / 2).max(1);
        }
        // Whoever walked with you, and whoever joined you out there.
        let mut kin = std::mem::take(&mut f.tamed);
        if let Some(c) = &f.cub && !fell && f.unit(c.id).is_some() { kin.push(c.clone()) }
        for (h, limps) in &mut self.beasts {
            *limps = f.limping.contains(&h.id);
            h.age += 1;
        }
        if last {
            self.stage = if outcome == Outcome::Goal { Stage::Mercy } else { Stage::End(false) };
            return;
        }
        // Everybody of the wood who isn't dead or yours is alive, wherever it stood.
        let mut alive: Vec<Hunter> = f.units.iter().filter(|u| u.foe()).map(|u| u.hunter.clone()).collect();
        for h in &self.wood {
            if !alive.iter().chain(&kin).any(|o| o.id == h.id) && !f.dead.iter().any(|d| d.0.id == h.id) { alive.push(h.clone()) }
        }
        if let Some(k) = self.killer.as_ref().filter(|_| fell) {
            // It has tasted blood: it is old before its time.
            alive.iter_mut().filter(|h| h.id == k.id).for_each(|h| (h.felled, h.age) = (true, h.age.max(OLD)));
        }
        for h in &kin { spoils.freed.extend(self.adopt(h.clone())) }
        alive.extend(spoils.freed.iter().cloned());
        spoils.kin = kin;
        if fell && self.falls >= FALLS {
            self.stage = Stage::End(false);
            return;
        }
        self.hoard = road.goal == Goal::Elder && outcome == Outcome::Goal;
        if self.hoard { self.trophy = self.heir().and_then(|h| f.dead.iter().map(|d| &d.0).chain(&spoils.kin).find(|d| d.id == h.id)).cloned() }
        for g in 0..6 { self.camp.parts[g] += spoils.parts[g] }
        self.camp.amber += spoils.amber;
        match spoils.prize.clone() {
            Some(Prize::Good(g)) => self.gain(g),
            Some(Prize::Heart(n)) => (self.hero.max_hp, self.hero.hp) = (self.hero.max_hp + n, self.hero.hp + n),
            _ => {}
        }
        self.page_due = PAGE_HUNTS.contains(&self.hunt) && !fell && self.pages < PAGES.len();
        self.spoils = spoils;
        let dusk = night(alive, f.dead.clone(), fell, room(self.hunt + 1), &mut self.next, &mut self.rng);
        self.wood = dusk.pack();
        self.tree.extend(dusk.born.iter().map(|b| b.cub.clone()));
        self.hunt += 1;
        self.stage = Stage::Dusk(Box::new(dusk));
    }
    /// On to whatever this night still holds, and home in the end.
    pub fn proceed(&mut self) {
        match self.stage {
            Stage::Dusk(_) | Stage::Page(_) => self.onward(),
            _ => {}
        }
    }
    fn onward(&mut self) {
        if std::mem::take(&mut self.hoard) {
            let mut all: Vec<Relic> = RELICS.into_iter().filter(|&r| !self.hero.has(r)).collect();
            self.rng.shuffle(&mut all);
            all.truncate(3);
            self.stage = Stage::Relic(all);
        } else if self.hero.xp >= self.hero.need() {
            self.hero.grow();
            self.stage = Stage::Cards(self.cards());
        } else if std::mem::take(&mut self.page_due) {
            self.pages += 1;
            self.stage = Stage::Page(self.pages - 1);
        } else {
            self.arrive();
        }
    }
    /// Three cards: a skill of somebody you have killed, if there is one you don't know, and boons.
    fn cards(&mut self) -> Vec<Card> {
        let mut skills: Vec<Skill> = self.slain.iter().map(|b| b.skill()).filter(|s| !self.hero.learned.contains(s)).collect();
        self.rng.shuffle(&mut skills);
        // Nobody is offered what does nothing for them.
        let known = self.hero.skills(None);
        let fits = |b: Boon| match b {
            Boon::SecondWind => known.iter().any(|k| k.skill.rest() > 0),
            Boon::Sleepwalk => self.hero.boon(Boon::Daze) || known.iter().any(|k| matches!(k.skill, Skill::Dust | Skill::Tongue)),
            _ => true,
        };
        let mut boons: Vec<Boon> = BOONS.into_iter().filter(|&b| !self.hero.boon(b) && fits(b)).collect();
        self.rng.shuffle(&mut boons);
        let n = (!skills.is_empty()) as usize;
        let mut all: Vec<Card> = skills.into_iter().take(n).map(Card::Skill).chain(boons.into_iter().take(3 - n).map(Card::Boon)).collect();
        if all.is_empty() { all.push(Card::Boon(Boon::Stride)) }
        all
    }
    /// Takes card `i`. A skill replaces the learned one in `slot` when no place is free.
    pub fn choose_card(&mut self, i: usize, slot: usize) {
        let Stage::Cards(all) = &self.stage else { return };
        let Some(&c) = all.get(i) else { return };
        self.hero.take(c, slot);
        self.onward();
    }
    pub fn choose_relic(&mut self, i: usize) {
        let Stage::Relic(all) = &self.stage else { return };
        let Some(&r) = all.get(i) else { return };
        self.hero.wear(r);
        self.onward();
    }
    /// What a night at home gives back.
    pub fn rest(&self) -> i32 {
        if self.hero.has(Relic::Acorn) { 0 } else { (self.hero.max_hp / 4).min(self.hero.max_hp - self.hero.hp) }
    }
    fn arrive(&mut self) {
        self.hero.hp += self.rest();
        self.camp.lame.clear();
        self.chores();
        self.stock();
        self.roads = self.draw_roads();
        self.stage = Stage::Home;
        self.gather();
    }
    fn draw_roads(&mut self) -> Vec<Road> {
        let place = self.land();
        // Two hunts in a row never look alike.
        let last = self.road.as_ref().map(|r| r.board.view);
        let fresh = |view| if Some(view) == last { (view + 1) % 3 } else { view };
        if self.elder() || self.hunt == HUNTS {
            let goal = if self.elder() { Goal::Elder } else { Goal::Hart };
            let mut board = Board::make(goal, self.shape, place, &mut self.rng);
            board.view = fresh(board.view);
            return vec![Road { goal, board, prize: None, scene: None }];
        }
        let mut goals = GOALS.to_vec();
        self.rng.shuffle(&mut goals);
        let mut items: Vec<Item> = Item::all().filter(|&i| !self.owns(i)).collect();
        self.rng.shuffle(&mut items);
        let mut prizes = vec![
            Prize::Good(Good::Part(GIFTS[self.rng.pick(6)], 2)), Prize::Good(Good::Amber(25)), Prize::Heart(2), Prize::Good(Good::Tool(TOOLS[self.rng.pick(TOOLS.len())])), Prize::Good(Good::Part(GIFTS[self.rng.pick(6)], 2)),
        ];
        prizes.extend(items.into_iter().take(2).map(|i| Prize::Good(Good::Item(i))));
        self.rng.shuffle(&mut prizes);
        let mut views = [0, 1, 2];
        self.rng.shuffle(&mut views);
        goals.into_iter().take(3).zip(views).map(|(goal, view)| {
            let mut board = Board::make(goal, self.shape, place, &mut self.rng);
            board.view = fresh(view);
            let prize = if goal == Goal::Cage {
                self.next += 1;
                let (b, g) = (BODIES[self.rng.pick(6)], GIFTS[self.rng.pick(6)]);
                Prize::Cub(Hunter::new(self.next, b, Some(g)))
            } else { prizes.pop().unwrap() };
            let scene = (self.hunt > 3 && self.rng.pick(3) == 0).then(|| SCENES[self.rng.pick(3)]);
            Road { goal, board, prize: Some(prize), scene }
        }).collect()
    }
    /// Sets out on one of the roads.
    pub fn go(&mut self, i: usize) {
        if !self.at_home() { return }
        let Some(road) = self.roads.get(i).cloned() else { return };
        self.enter(road);
    }
    /// What happens to the Hart. Either way the winter is over.
    pub fn judge(&mut self, mercy: bool) {
        if let Stage::Mercy = self.stage {
            self.mercy = mercy;
            self.stage = Stage::End(true);
        }
    }
    /// Whether a stored winter still makes sense.
    pub fn sound(&self) -> bool {
        let board = |b: &Board| b.tiles.len() == CELLS && b.start.valid() && b.sites.iter().all(|h| h.valid());
        (1..=HUNTS).contains(&self.hunt) && self.roads.iter().all(|r| board(&r.board)) && self.fight().is_none_or(|f| board(&f.board) && f.at.valid() && f.units.iter().all(|u| u.at.valid()))
            && (!self.at_home() || !self.roads.is_empty())
    }
}
