use crate::*;
use serde::{Deserialize, Serialize};

/// The White Hart comes on the last one, ready or not.
pub const NIGHTS: i32 = 40;
/// An Elder waits at the end of every region.
pub const REGION: i32 = 10;
/// The level of the White Hart.
pub const DEEPEST: i32 = 23;
/// XP for reaching a goal. Elders are worth twice as much.
pub const GOAL_XP: i32 = 3;
/// What a lair pays on top.
pub const LAIR_XP: i32 = 3;
/// What every colder descent adds to the one before.
pub const COLD: [&str; 5] =
    ["Hunters are a level higher.", "After the first Elder a fall costs 5 nights.", "A night at home heals only half your HP.", "The dark comes a turn sooner.", "Elders and the Hart have a third more HP."];

/// Bloods of one body in the Grove that open the third boon of that blood.
pub const ROW: usize = 3;
/// Relics an Elder only leaves once the Grove holds so many bloods.
pub const FINDS: [(usize, Relic); 4] = [(6, Relic::Thread), (12, Relic::Horn), (18, Relic::Dial), (24, Relic::Mirror)];
/// Whether this Grove has opened a boon.
pub fn boon_open(grove: &[Blood], b: Boon) -> bool {
    b as usize % 3 < 2 || grove.iter().filter(|g| g.0.gift() == b.blood()).count() >= ROW
}
pub fn relic_open(grove: &[Blood], r: Relic) -> bool {
    FINDS.iter().all(|f| f.1 != r || grove.len() >= f.0)
}
/// A valley ahead: what you can know about it before you go.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Road {
    pub goal: Goal,
    /// Its leader wears two gifts, and it pays double.
    pub hard: bool,
    /// The wild ones who live there and join the pack for this valley.
    pub strangers: Vec<Hunter>,
    pub board: Board,
    pub nights: i32,
    /// Its place on the map.
    pub stop: usize,
    pub echo: Option<Echo>,
}
/// What a valley or a chest left you.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Spoils {
    pub xp: i32,
    pub amber: i32,
    pub parts: [i32; 6],
    pub items: Vec<Item>,
    pub tools: Vec<Tool>,
    /// The end of the trip was worth this.
    pub prize: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Stage {
    Fight(Box<Fight>),
    Spoils(Box<Spoils>),
    Boon(Vec<Boon>),
    /// What an Elder left behind: one of these.
    Relic(Vec<Relic>),
    Dusk(Box<Dusk>),
    /// On a trip: the valleys you can go to next.
    Map(Vec<Road>),
    Tale(Tale),
    Meet(Box<Meet>),
    Tinker(Vec<Ware>),
    Fire,
    /// A page of Mina's diary.
    Page(usize),
    Home,
    End(bool),
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Run {
    pub seed: u64,
    pub rng: Dice,
    pub hero: Hero,
    pub night: i32,
    /// Elder nights behind you.
    pub elders: i32,
    /// Extra rules of `COLD` in force.
    pub cold: usize,
    pub pack: Vec<Hunter>,
    /// The beast that walks with you, and whether it limps.
    pub beast: Option<(Hunter, bool)>,
    pub stage: Stage,
    /// Everyone you have met, for the family tree and the ending.
    pub tree: Vec<Hunter>,
    pub next: u32,
    pub shape: u8,
    pub hard: bool,
    pub lands: Vec<Land>,
    pub home: Home,
    /// Where you are, unless you are at home.
    pub trip: Option<Trip>,
    pub sack: Sack,
    /// What you did and what has not come back to you yet.
    pub echoes: Vec<Echo>,
    /// Pages of the diary you have read, in earlier winters too.
    pub pages: usize,
    /// Spoils and a page still to be shown.
    pub spoils: Option<Spoils>,
    pub due: bool,
    /// The goals of the last three valleys.
    pub recent: Vec<Goal>,
    /// Their scenes.
    #[serde(default)]
    pub scenes: Vec<Option<Scene>>,
    /// First spared, first crowned: ids in the order you let them live in this region.
    pub line: Vec<u32>,
    /// Elders you let go. They stand with the Hart.
    pub old: Vec<Hunter>,
    pub other: Option<(Hunter, bool)>,
    /// Who offers you boons after this valley, the spared first.
    pub givers: Vec<Hunter>,
    /// Relics an Elder left behind, to choose from.
    pub hoard: Vec<Relic>,
    /// What you have not been told yet.
    pub news: Vec<News>,
    /// Levels the next Elder has gained from falls that had no nights left to take.
    pub grudge: i32,
    pub finished: i32,
    pub spared: i32,
    pub valleys: i32,
    pub falls: i32,
    /// Tales you have not heard yet.
    pub tales: Vec<Tale>,
    /// Bred while you were still choosing a boon.
    pub dusk: Option<Dusk>,
    /// The hunter that hurt you most in the last valley, or that brought you down. It leads the pack.
    pub rival: Option<u32>,
    /// Who ended the descent.
    pub killer: Option<Hunter>,
    /// How the Hart's story ended.
    pub mercy: bool,
    /// Every blood you have ever spared, this descent's included.
    pub grove: Vec<Blood>,
    /// How many of them were there when you set out.
    pub roots: usize,
    /// Who your beasts are to you.
    #[serde(default)]
    pub lore: Lore,
    /// The people at home. Older saves come without them.
    #[serde(default)]
    pub folk: People,
}

impl Run {
    pub fn new(class: Class, seed: u64) -> Self {
        Self::set_out(class, seed, vec![], None, 0)
    }
    /// `grove` is what earlier descents left you, `with` the blood that comes along.
    pub fn set_out(class: Class, seed: u64, grove: Vec<Blood>, with: Option<Blood>, cold: usize) -> Self {
        let mut rng = Dice(seed);
        let mut next = rng.pick(30) as u32;
        let lands = Self::chart(&mut rng);
        let mut kinds = BODIES[..5].to_vec();
        rng.shuffle(&mut kinds);
        kinds.truncate(room(1));
        let pack: Vec<_> = kinds.into_iter().map(|b| wild(1, &mut next, &mut rng, &[b])).collect();
        let beast = with.map(|(body, gift)| (Hunter { gift, known: true, ..wild(1, &mut next, &mut rng, &[body]) }, false));
        // Mina's beast sits in the first valley, and the others are after it.
        let cub = Some((minas(seed, &mut next), false));
        let (beast, other) = if beast.is_some() { (beast, cub) } else { (cub, None) };
        let mut tales = TALES.to_vec();
        rng.shuffle(&mut tales);
        let mut run = Self {
            seed, hero: Hero::new(class), night: 1, elders: 0, cold, tree: pack.iter().chain(beast.iter().chain(&other).map(|b| &b.0)).cloned().collect(), pack, beast,
            stage: Stage::End(false), next, shape: 9, hard: false, lands, home: Home { built: [1, 1, 0, 0], amber: 10, ..Default::default() }, trip: Some(Trip { at: Some(0), ..Trip::single("The way down", 0, Goal::Alpha) }), sack: Sack::default(), echoes: vec![], pages: 0, spoils: None, due: false, recent: vec![], scenes: vec![], line: vec![], old: vec![], other, givers: vec![], hoard: vec![], finished: 0, spared: 0, valleys: 0, falls: 0, tales, news: vec![], grudge: 0, dusk: None, rival: None, killer: None,
            mercy: false, roots: grove.len(), grove, rng, lore: Lore::default(), folk: People { wish: 1, ..Default::default() },
        };
        if let Some(id) = run.beast.as_ref().map(|b| b.0.id) {
            run.note(id, Deed::With);
            run.tame(id);
        }
        if let Some(id) = run.other.as_ref().map(|b| b.0.id) {
            run.note(id, Deed::Scarf);
            run.tame(id);
        }
        let board = Board::first(&mut run.rng);
        run.enter(Road { goal: Goal::Alpha, hard: false, strangers: vec![], board, nights: 0, stop: 0, echo: None });
        run
    }
    /// Somebody's very first descent: nothing about its first valley is left to chance.
    pub fn first(class: Class, seed: u64) -> Self {
        let mut run = Self::new(class, seed);
        run.open();
        run
    }
    /// Puts the first valley of a descent that sets out alone in the middle of things.
    pub fn open(&mut self) {
        let Stage::Fight(f) = &mut self.stage else { return };
        if self.valleys > 0 || self.other.is_some() {
            return;
        }
        f.set_scene();
        f.chests.clear();
        f.furnish(1, None);
        self.pack = f.units.iter().filter(|u| u.foe()).map(|u| u.hunter.clone()).collect();
        self.tree = self.pack.iter().chain(self.beast.iter().map(|b| &b.0)).cloned().collect();
    }
    /// The level of a wild hunter tonight. Danger follows the night, not the valleys behind you.
    pub fn tier(&self) -> i32 {
        self.tier_on(self.night)
    }
    fn tier_on(&self, night: i32) -> i32 {
        1 + (night.clamp(1, NIGHTS) - 1) * 3 / 5 + (self.cold > 0) as i32
    }
    /// 1 to 8, two for every region.
    pub fn depth(&self) -> i32 {
        1 + (self.night.clamp(1, NIGHTS) - 1) / (REGION / 2)
    }
    /// The next night an Elder waits, or the Hart.
    pub fn eve(&self) -> i32 {
        REGION * (self.elders + 1)
    }
    /// A boon from every giver's blood. A keystone needs another boon of the same blood first.
    fn cards(&mut self) -> Vec<Boon> {
        let mut cards: Vec<Boon> = vec![];
        let (hero, grove) = (self.hero.clone(), self.grove.clone());
        let fits = |b: Boon, cards: &[Boon]| !hero.boon(b) && !cards.contains(&b) && (b.door() || hero.boons.iter().any(|o| o.blood() == b.blood() && o.door()))
            && !(hero.has(Relic::Thorns) && b.blood() == Gift::Shell) && !(b == Boon::Landslide && hero.has(Relic::Horn));
        for h in self.givers.clone() {
            let blood: Vec<Gift> = [Some(h.body.gift()), h.gift, h.second].into_iter().flatten().collect();
            let mut own: Vec<Boon> = BOONS.into_iter().filter(|b| blood.contains(&b.blood()) && boon_open(&grove, *b) && fits(*b, &cards)).collect();
            // Three cards show at least two bloods.
            if cards.len() == 2 && cards[0].blood() == cards[1].blood() {
                own.retain(|b| b.blood() != cards[0].blood());
            }
            if cards.len() < 3 && !own.is_empty() {
                cards.push(own[self.rng.pick(own.len())]);
            }
        }
        while cards.len() < 3 {
            let mut any: Vec<Boon> = BOONS.into_iter().filter(|&b| fits(b, &cards)).collect();
            // A long descent runs out of what the Grove has opened. Then it gives the rest.
            if any.iter().any(|b| boon_open(&grove, *b)) {
                any.retain(|b| boon_open(&grove, *b));
            }
            if any.is_empty() { break; }
            cards.push(any[self.rng.pick(any.len())]);
        }
        cards
    }
    /// Time passes, but never past the next Elder.
    pub(crate) fn pass(&mut self, nights: i32) {
        self.night = (self.night + nights).min(self.eve() - 1).max(self.night);
    }
    /// How many stops from home this one is. Whoever lives there is that much stronger, and more is left lying around.
    pub fn deep(&self, stop: usize) -> i32 {
        self.trip.as_ref().map_or(0, |t| t.stops[stop].step as i32)
    }
    fn enter(&mut self, road: Road) {
        self.shape = road.board.shape;
        let pack = self.met(&road);
        self.news.clear();
        self.hard = road.hard;
        self.recent.insert(0, road.goal);
        self.recent.truncate(3);
        let scene = self.trip.as_ref().and_then(|t| t.stops[road.stop].scene);
        self.scenes.insert(0, scene);
        self.scenes.truncate(3);
        self.night = if matches!(road.goal, Goal::Elder | Goal::Hart) { self.eve() } else { (self.night + road.nights).min(self.eve() - 1) };
        let depth = self.depth() + (road.goal == Goal::Hart) as i32;
        // Nobody stays small while you rest.
        let least = self.tier();
        self.pack.iter_mut().for_each(|h| h.level = h.level.max(least));
        self.tree.extend(road.strangers.iter().cloned());
        let echo = road.echo.clone();
        let guest = echo.as_ref().filter(|e| e.twist == Twist::Friend).and_then(|e| e.who.clone()).map(|h| Hunter { level: h.level.max(least), ..h });
        if let Some(e) = &echo {
            self.echoes.retain(|o| o != e);
            if let Some(w) = e.who.as_ref() {
                self.pack.retain(|h| h.id != w.id || e.twist != Twist::Friend);
                if self.tree.iter().all(|t| t.id != w.id) { self.tree.push(w.clone()) }
            }
        }
        let caged = match self.trip.as_ref().map(|t| (&t.prize, t.stops[road.stop].next.is_empty())) {
            Some((Prize::Kin(h), true)) => Some(Hunter { level: h.level.max(least), ..h.clone() }),
            _ => None,
        };
        let cub = (road.goal == Goal::Cage).then(|| caged.unwrap_or_else(|| self.cub()));
        let cast = Cast { pack, beast: self.beast.clone(), other: self.other.clone(), cub, guest, ready: true, scene };
        let hunts = echo.as_ref().filter(|e| e.twist == Twist::Avenger).and_then(|e| e.who.as_ref()).map(|w| w.id);
        let mut f = Fight::new(self.hero.clone(), depth, road.board, cast, &mut self.rng);
        f.cold(self.cold);
        f.night += (self.home.level(House::Tower) > 0) as i32 + (self.vow(Folk::Edda) == 1) as i32;
        if road.goal == Goal::Elder {
            // Somebody watched it sleep, or it heard the bell.
            for _ in 0..std::mem::take(&mut self.home.stalked) as i32 + (self.home.level(House::Tower) > 2) as i32 {
                f.units.iter_mut().filter(|u| u.crowned).for_each(|u| { u.max_hp = u.max_hp * 2 / 3; u.hp = u.max_hp });
            }
        } else if road.goal != Goal::Hart {
            let n = 1 + road.hard as usize;
            f.furnish(n, echo.map(|e| e.twist));
        } else if self.vow(Folk::Orrin) == 1 {
            // Nothing hurts it any more, so it has nothing to shake off.
            f.units.iter_mut().filter(|u| u.hunter.body == Body::Hart).for_each(|u| u.reared = 2);
        }
        self.stage = Stage::Fight(Box::new(f));
        self.greet(hunts);
    }
    /// Somebody's young one, with a gift of the pack.
    pub(crate) fn cub(&mut self) -> Hunter {
        let lines = self.fauna();
        let mut cub = wild(self.tier(), &mut self.next, &mut self.rng, &lines);
        let gifts: Vec<_> = BODIES.iter().map(|b| b.gift()).filter(|&g| g != cub.body.gift()).collect();
        cub.gift = Some(gifts[self.rng.pick(gifts.len())]);
        self.tree.push(cub.clone());
        cub
    }
    /// Who waits at the end of a road, as they will be on that night. The leader comes first.
    pub fn met(&self, road: &Road) -> Vec<Hunter> {
        let least = self.tier_on(self.night + road.nights) + self.deep(road.stop) * if self.elders > 0 { 2 } else { 1 };
        let mut pack = self.pack.clone();
        pack.extend(road.strangers.iter().cloned());
        pack.iter_mut().for_each(|h| h.level = h.level.max(least));
        if road.goal == Goal::Hart {
            // Four stand beside the Hart, the Elders you let go first.
            pack.retain(|h| self.old.iter().all(|o| o.id != h.id));
            pack.splice(0..0, self.old.iter().map(|o| Hunter { level: least + 5, ..o.clone() }));
            pack.truncate(4);
            pack.insert(0, self.hart());
            return pack;
        }
        // The one that hurt you most leads, or else the toughest. An avenger comes before both.
        pack.sort_by_key(|h| (Some(h.id) != self.rival, -h.max_hp(), h.id));
        match &road.echo {
            Some(Echo { twist: Twist::Avenger, who: Some(w), .. }) => {
                // As it is by now, if it still runs with the pack.
                let now = pack.iter().position(|h| h.id == w.id).map_or(w.clone(), |i| pack.remove(i));
                if pack.len() >= room(self.depth()) { pack.pop(); }
                pack.insert(0, Hunter { level: now.level.max(least) + 1, ..now });
            }
            Some(Echo { twist: Twist::Friend, who: Some(w), .. }) => pack.retain(|h| h.id != w.id),
            Some(Echo { twist: Twist::Fewer, .. }) if pack.len() > 2 => { pack.pop(); }
            _ => {}
        }
        if road.hard {
            let own = pack[0].body.gift();
            let mut free = GIFTS.into_iter().filter(|&g| g != own && !pack[0].has(g)).collect::<Vec<_>>().into_iter().skip(pack[0].id as usize % 3);
            let old = &mut pack[0];
            old.level += 1;
            if old.gift.is_none() { old.gift = free.next() }
            if old.second.is_none() { old.second = free.next() }
        }
        if road.goal == Goal::Elder {
            // The first one you spared in this region, wherever it has been since.
            if let Some(h) = self.heir() {
                pack.retain(|p| p.id != h.id);
                pack.truncate(room(self.depth()) - 1);
                pack.insert(0, h);
            }
            // You have finished everybody, and whoever comes instead is still on its way.
            if pack.is_empty() { return pack; }
            let gifts: Vec<_> = pack[1..].iter().flat_map(|h| [h.gift, Some(h.body.gift())]).flatten().collect();
            let old = &mut pack[0];
            old.level = old.level.max(least + 2) + self.grudge;
            for g in gifts.into_iter().chain(GIFTS) {
                if old.gift.is_none() && g != old.body.gift() {
                    old.gift = Some(g);
                } else if old.second.is_none() && g != old.body.gift() && old.gift != Some(g) {
                    old.second = Some(g);
                }
            }
        }
        pack
    }
    pub fn heir(&self) -> Option<Hunter> {
        self.line.iter().find_map(|id| self.tree.iter().find(|h| h.id == *id).cloned())
    }
    /// The Hart wears the gifts of the two commonest bodies in the pack.
    pub fn hart(&self) -> Hunter {
        let mut kinds: Vec<_> = BODIES.into_iter().map(|b| (self.pack.iter().filter(|h| h.body == b).count(), b)).collect();
        kinds.sort_by_key(|k| std::cmp::Reverse(k.0));
        Hunter {
            id: u32::MAX, name: "The White Hart".into(), body: Body::Hart, gift: Some(kinds[0].1.gift()), second: (kinds[1].0 > 0).then(|| kinds[1].1.gift()),
            level: DEEPEST + 6 + self.grudge, parents: None, known: false, felled: 0, glory: 0, fed: 0, loot: None,
        }
    }
    pub fn fight(&self) -> Option<&Fight> {
        if let Stage::Fight(f) = &self.stage { Some(f) } else { None }
    }
    pub fn act(&mut self, a: Act) -> Result<Vec<Event>, &'static str> {
        let Stage::Fight(f) = &mut self.stage else { return Err("Not now.") };
        let events = f.act(a)?;
        // What you spare is kept at once, whatever becomes of this descent.
        let kept = events.iter().any(|e| matches!(e, Event::Spared(..)));
        if let Some(b) = f.spared.last().filter(|_| kept).map(Hunter::blood) {
            self.root(vec![b]);
        }
        self.witness(&events);
        Ok(events)
    }
    /// HP a hero gets back after a goal, with the relic it brings.
    pub fn mend(&self, h: &Hero) -> i32 {
        if h.has(Relic::Acorn) { 0 } else { (h.max_hp / 8).min(h.max_hp - h.hp) }
    }
    /// What a fall costs: nights, and levels for the next Elder when there are not enough nights left before it.
    pub fn toll(&self, goal: Goal) -> (i32, i32) {
        // Until the first Elder a fall costs one night, and so does every fall once the Hart has been asked.
        let one = self.elders == 0 && goal != Goal::Elder || self.vow(Folk::Edda) == 2;
        let full = if self.cold > 1 { 5 } else { 3 } - (self.home.level(House::Tower) > 1) as i32;
        let all = if one { 1 } else { full } * if self.hero.has(Relic::Thread) { 2 } else { 1 };
        let paid = if goal == Goal::Elder { all } else { all.min(self.eve() - 1 - self.night) };
        (paid, (all - paid + 1) / 2)
    }
    /// HP a rest gives back.
    pub fn rest(&self) -> i32 {
        (self.hero.max_hp / 2).min(self.hero.max_hp - self.hero.hp)
    }
    /// A night in your own bed.
    pub(crate) fn bed(&mut self) {
        self.hero.hp = if self.cold > 2 { self.hero.hp + self.rest() } else { self.hero.max_hp };
    }
    /// Leaves a decided fight: the night after a valley, or the end of the story.
    pub fn leave(&mut self) {
        let Stage::Fight(f) = &self.stage else { return };
        let Some(o) = f.over else { return };
        let mut f = f.clone();
        let goal = f.board.goal;
        self.reckon(&f, o);
        self.hero = f.hero.clone();
        self.finished += f.finished.len() as i32;
        self.spared += f.spared.len() as i32;
        self.valleys += 1;
        let killer = f.last.filter(|_| o == Outcome::Dead);
        self.recall(&f, o);
        if goal == Goal::Hart {
            self.killer = killer.and_then(|id| f.unit(id)).map(|u| u.hunter.clone());
            self.mercy = f.spared.iter().any(|h| h.body == Body::Hart);
            self.stage = Stage::End(o == Outcome::Goal);
            self.remember();
            return;
        }
        let (tier, toll) = (self.tier(), self.toll(goal));
        if goal == Goal::Elder {
            self.elders += 1;
            self.hero.wide = true;
            self.grudge = 0;
            self.line.clear();
            self.old.retain(|o| Some(o.id) != f.first);
            self.old.extend(f.spared.iter().filter(|h| h.second.is_some() && Some(h.id) == f.first).cloned());
        }
        // Your beast keeps what it ate.
        for (b, _) in self.beast.iter_mut().chain(self.other.iter_mut()) {
            b.fed = f.unit(b.id).map_or(b.fed, |u| u.hunter.fed);
        }
        // Bly's big one helps you once and goes its way.
        let mine: Vec<u32> = self.beast.iter().chain(&self.other).map(|b| b.0.id).chain(self.folk.straw.as_ref().map(|s| s.0.id)).collect();
        let (own, foes): (Vec<Unit>, Vec<Unit>) = f.units.drain(..).partition(|u| u.friend);
        let freed = own.into_iter().map(|u| u.hunter).find(|h| o == Outcome::Goal && !mine.contains(&h.id));
        let mut spoils = Spoils { prize: self.trip.as_ref().is_some_and(|t| t.at.is_some_and(|i| t.stops[i].next.is_empty()) && !matches!(t.prize, Prize::Nothing)) && !matches!(goal, Goal::Elder), ..Default::default() };
        // What it took from you comes back with a story.
        for h in f.finished.iter_mut().chain(f.spared.iter_mut()) {
            if let Some(item) = h.loot.take() {
                let mut item = *item;
                self.note(h.id, Deed::Returned(plain(&item.name).into()));
                item.grow(&mut self.rng);
                item.name = format!("{}'s {}", h.name, item.name);
                item.past = format!("{} wore it, and lost it to you.", h.name);
                spoils.items.push(item);
                self.echoes.retain(|e| e.who.as_ref().is_none_or(|w| w.id != h.id));
            }
        }
        // The dead owe you nothing, and nobody meets them again.
        let dead = |e: &Echo| e.who.as_ref().is_some_and(|w| f.finished.iter().any(|h| h.id == w.id));
        self.echoes.retain(|e| !dead(e));
        self.trip.iter_mut().flat_map(|t| &mut t.stops).filter(|s| s.echo.as_ref().is_some_and(dead)).for_each(|s| s.echo = None);
        for h in &f.finished { spoils.parts[h.body.gift() as usize % 6] += 1 + (h.stage() > 0) as i32 }
        let mut alive: Vec<Hunter> = foes.into_iter().map(|u| u.hunter).chain(f.play.iter().flat_map(|p| p.waiting.iter().cloned())).chain(f.spared.iter().cloned()).collect();
        let spared: Vec<u32> = f.spared.iter().map(|h| h.id).collect();
        let mut fell = None;
        match o {
            Outcome::Goal => {
                self.hero.hp += self.mend(&self.hero);
                let xp = GOAL_XP * if goal == Goal::Elder { 2 } else { 1 } + LAIR_XP * self.hard as i32 + f.hares.len() as i32;
                self.hero.xp += xp;
                spoils.xp = xp;
                let power = self.power();
                spoils.amber = (5 + 2 * power + 3 * self.trip.as_ref().and_then(|t| t.at).map_or(0, |i| self.deep(i)) + self.rng.pick(4) as i32) * if self.hard || goal == Goal::Elder { 2 } else { 1 } + self.hero.sum(Line::Greed);
                if spoils.prize {
                    match self.trip.as_ref().map(|t| t.prize.clone()) {
                        Some(Prize::Item(i)) => spoils.items.push(i),
                        Some(Prize::Amber(n)) => spoils.amber += n,
                        Some(Prize::Page) => self.due = true,
                        Some(Prize::Kin(h)) => self.home.caught.retain(|c| c.0.id != h.id),
                        _ => {}
                    }
                }
                self.due |= goal == Goal::Elder;
                for o in &mut self.home.orders {
                    if let Want::Deed(g, done) = &mut o.want { *done |= *g == goal }
                }
                if goal == Goal::Elder {
                    let mut left: Vec<Relic> = RELICS.into_iter().filter(|r| !self.hero.has(*r) && relic_open(&self.grove, *r)).collect();
                    self.rng.shuffle(&mut left);
                    left.truncate(3);
                    self.hoard = left;
                }
            }
            Outcome::Dead => {
                // The pack goes on without you for a while.
                self.falls += 1;
                self.hero.hp = self.hero.max_hp / 2;
                self.pass(toll.0);
                self.grudge += toll.1;
                if let Some(h) = alive.iter_mut().find(|h| Some(h.id) == killer) {
                    (h.felled, h.level) = (self.night, h.level + 1);
                    fell = Some(h.id);
                    // What was Mina's goes home with you. Of the rest it keeps the best you carried, or a piece off your back.
                    self.home.stash.extend(self.sack.items.extract_if(.., |i| i.minas()));
                    let best = (0..self.sack.items.len()).max_by_key(|&i| self.sack.items[i].worth());
                    let worn: Vec<usize> = (0..3).filter(|&i| self.hero.worn[i].as_ref().is_some_and(|w| !w.minas())).collect();
                    let item = match best {
                        Some(i) => Some(self.sack.items.remove(i)),
                        None if h.loot.is_none() && !worn.is_empty() => self.hero.strip(worn[self.rng.pick(worn.len())]),
                        None => None,
                    };
                    let p = self.here();
                    self.note(h.id, Deed::Felled(p));
                    if h.loot.is_none() {
                        if let Some(i) = &item { self.note(h.id, Deed::Took(plain(&i.name).into())) }
                        h.loot = item.map(Box::new);
                    }
                    let e = Echo { twist: Twist::Avenger, why: h.loot.as_ref().map_or(format!("{} brought you down. It wants more.", h.name), |i| format!("{} has {}.", h.name, yours(&i.name))), who: Some(h.clone()) };
                    self.echo(e);
                }
                self.sack = Sack::default();
            }
            Outcome::Failed => {}
        }
        for _ in 0..if o == Outcome::Dead { 0 } else { f.looted } { self.unpack(&mut spoils) }
        if o != Outcome::Dead {
            self.plant(&f, &alive, o);
            self.keep(&spoils);
            self.spoils = (spoils.amber > 0 || !spoils.items.is_empty() || !spoils.tools.is_empty() || spoils.parts != [0; 6]).then_some(spoils);
        }
        self.root(freed.iter().map(Hunter::blood).collect());
        // Who has something to offer you: the spared, those who still stand, and the dead if nobody else is left.
        self.givers = f.spared.iter().chain(alive.iter().filter(|h| !spared.contains(&h.id))).chain(&f.finished).cloned().collect();
        // Who has led once already never leads again.
        self.line.extend(spared.iter().filter(|&&id| self.old.iter().all(|o| o.id != id)));
        self.old.retain(|o| f.finished.iter().all(|h| h.id != o.id));
        self.line.retain(|id| f.finished.iter().all(|h| h.id != *id));
        let honey = self.hero.has(Relic::Honey) as i32;
        alive.sort_by_key(|h| (-h.glory, -h.level, h.id));
        let mut d = Dusk { finished: f.finished, mothers: spared.clone(), ..Default::default() };
        for h in &alive {
            let mut up = h.clone();
            up.level = h.grown(tier) + honey * spared.contains(&h.id) as i32;
            (up.glory, up.known) = (0, true);
            d.grown.push((h.clone(), up));
        }
        let own: Vec<Body> = d.grown.iter().map(|g| g.1.body).collect();
        let kinds = self.fauna();
        let new: Vec<Body> = kinds.iter().copied().filter(|b| !own.contains(b)).collect();
        if d.grown.is_empty() {
            self.pack.clear();
        } else {
            d.stranger = Some(wild(tier, &mut self.next, &mut self.rng, if new.is_empty() { &kinds } else { &new }));
        }
        for (b, limps) in self.beast.iter_mut().chain(self.other.iter_mut()) {
            let mut up = b.clone();
            (up.level, up.glory) = (b.grown(tier - 1), 0);
            d.mine = Some((b.clone(), up.clone()));
            (*b, *limps) = (up, f.limping.contains(&b.id) && self.folk.vow[Folk::Bly as usize] != 1);
            self.folk.since.limps |= *limps;
        }
        for (old, new) in d.grown.iter().chain(&d.mine) {
            if new.stage() > old.stage() { self.note(new.id, Deed::Grown(new.stage())) }
        }
        (d.freed, d.news, d.fell) = (freed, std::mem::take(&mut self.news), fell.is_some() || o == Outcome::Dead);
        for (_, g) in d.grown.iter().chain(&d.mine) {
            if let Some(t) = self.tree.iter_mut().find(|t| t.id == g.id) {
                *t = g.clone();
            }
        }
        self.rival = fell.or(d.grown.first().filter(|g| g.0.glory > 0).map(|g| g.0.id));
        self.dusk = Some(d);
        self.proceed();
    }
    /// Who can be the second parent for `a`: everyone alive, your beast and the stranger, but nobody of its close family.
    pub fn fathers(&self, a: u32) -> Vec<Hunter> {
        let Stage::Dusk(d) = &self.stage else { return vec![] };
        let me = d.grown.iter().map(|g| &g.1).find(|h| h.id == a);
        d.grown.iter().map(|g| &g.1).chain(self.beast.iter().chain(&self.other).map(|b| &b.0)).chain(&d.stranger).filter(|h| h.id != a && me.is_none_or(|m| kin(m, h).is_none())).cloned().collect()
    }
    /// The night's one child. Without a choice of yours the pack makes it: the two that hurt you most.
    pub fn mate(&mut self, pick: Option<(u32, u32)>) {
        let Stage::Dusk(d) = &self.stage else { return };
        if !d.born.is_empty() || d.grown.is_empty() { return }
        let a = pick.map(|p| p.0).filter(|a| d.mothers.contains(a)).or(d.mothers.first().copied()).unwrap_or(d.grown[0].1.id);
        let all = self.fathers(a);
        let b = pick.and_then(|p| all.iter().find(|h| h.id == p.1)).unwrap_or(&all[0]).clone();
        let a = d.grown.iter().find(|g| g.1.id == a).unwrap().1.clone();
        let mut c = child(&a, &b, self.next);
        if !d.mothers.is_empty() {
            c.level += self.hero.sum(Line::Cradle);
            self.folk.since.child = Some((c.clone(), a.name.clone()));
        }
        self.next += 1;
        self.tree.push(c.clone());
        if d.stranger.as_ref().is_some_and(|s| s.id == b.id) {
            self.tree.push(b.clone());
        }
        let Stage::Dusk(d) = &mut self.stage else { return };
        let id = c.id;
        d.born.push(c);
        self.note(id, Deed::Born(a.id, b.id, pick == Some((a.id, b.id))));
        self.note(a.id, Deed::Child(id, b.id));
        self.note(b.id, Deed::Child(id, a.id));
        self.settle();
    }
    /// The child first, then those you spared, then whoever hurt you most. No body fills more than half the pack.
    fn settle(&mut self) {
        let seats = room(self.depth());
        let Stage::Dusk(d) = &mut self.stage else { return };
        let half = seats.div_ceil(2);
        let (kept, stood): (Vec<_>, Vec<_>) = d.grown.iter().map(|g| g.1.clone()).partition(|h| d.mothers.contains(&h.id));
        let mut all: Vec<Hunter> = vec![];
        d.left.clear();
        for h in d.born.clone().into_iter().chain(kept).chain(stood) {
            if all.len() < seats && all.iter().filter(|o| o.body == h.body).count() < half { all.push(h) } else { d.left.push(h) }
        }
        d.pack = all.clone();
        self.pack = all;
    }
    /// These bloods take root in the Grove, and it may turn something up for them.
    pub(crate) fn root(&mut self, bloods: Vec<Blood>) {
        for b in bloods.into_iter().filter(|b| b.0 != Body::Hart) {
            if !self.grove.contains(&b) {
                self.grove.push(b);
                self.news.push(News::Blood(b));
            }
        }
    }
    /// First your own growth, then the pack's, then the roads.
    pub fn proceed(&mut self) {
        // Nobody chose any parents: the pack does.
        if matches!(&self.stage, Stage::Dusk(d) if d.born.is_empty()) {
            self.mate(None);
        }
        if let Some(s) = self.spoils.take() {
            self.stage = Stage::Spoils(Box::new(s));
        } else if !self.hoard.is_empty() {
            self.stage = Stage::Relic(std::mem::take(&mut self.hoard));
        } else if self.hero.xp >= self.hero.need() {
            let cards = self.cards();
            if cards.is_empty() {
                // Nothing left to choose: you still grow.
                self.hero.xp -= self.hero.need();
                self.hero.grow();
                return self.proceed();
            }
            self.stage = Stage::Boon(cards);
        } else if let Some(d) = self.dusk.take() {
            // The first fall leads straight to the stairs. Whose child the pack has can wait.
            let straight = d.fell && self.home.visits == 0 && d.mothers.is_empty();
            self.stage = Stage::Dusk(Box::new(d));
            if straight { self.proceed() }
        } else {
            self.onward();
        }
    }
    /// On with the trip, or home when it is over.
    fn onward(&mut self) {
        let down = matches!(&self.stage, Stage::Dusk(d) if d.fell);
        if std::mem::take(&mut self.due) && self.pages < PAGES.len() {
            self.stage = Stage::Page(self.pages);
            self.pages += 1;
            self.folk.since.page = true;
            self.deed(Folk::Edda);
        } else if down || self.trip.as_ref().is_none_or(|t| t.ahead().is_empty()) {
            self.arrive();
        } else {
            let mut t = self.trip.take().unwrap();
            self.haunt(&mut t);
            self.trip = Some(t);
            self.scout();
        }
    }
    /// The spoils are yours: into the sack, or a pocket.
    fn keep(&mut self, s: &Spoils) {
        self.sack.amber += s.amber;
        (0..6).for_each(|i| self.sack.parts[i] += s.parts[i]);
        self.sack.items.extend(s.items.iter().cloned());
        s.tools.iter().for_each(|&t| self.pocket(t));
    }
    /// One chest.
    fn unpack(&mut self, s: &mut Spoils) {
        let power = self.power();
        let fauna = self.fauna();
        match self.rng.pick(100) {
            n if n < 45 => { let lines = 1 + self.rng.pick(2); s.items.push(Item::make(&mut self.rng, power, lines, None, None)) }
            n if n < 65 => s.tools.push(TOOLS[self.rng.pick(6)]),
            n if n < 80 => s.parts[fauna[self.rng.pick(fauna.len())].gift() as usize] += 2,
            _ => s.amber += 8 + 4 * power,
        }
    }
    /// What lies ahead on the map, with everything you can know about it.
    pub(crate) fn scout(&mut self) {
        let Some(t) = self.trip.clone() else { return };
        let mut shapes = [self.shape; 2];
        let roads = t.ahead().into_iter().filter(|&i| t.stops[i].kind.fight()).map(|i| {
            let s = &t.stops[i];
            let mut strangers = self.strangers(1);
            if s.scene == Some(Scene::Packs) {
                let (tier, kinds) = (self.tier_on(self.night + 1), self.fauna());
                strangers.extend((0..2).map(|_| wild(tier, &mut self.next, &mut self.rng, &kinds)));
            }
            let board = Board::staged(s.scene, s.goal, shapes, t.land, &mut self.rng);
            shapes[1] = board.shape;
            Road { goal: s.goal, hard: s.kind == Kind::Lair, strangers, board, nights: 1, stop: i, echo: s.echo.clone() }
        }).collect();
        self.stage = Stage::Map(roads);
    }
    /// Goes to the next stop.
    pub fn go(&mut self, i: usize) {
        let (Stage::Map(roads), Some(t)) = (&self.stage, &mut self.trip) else { return };
        if !t.ahead().contains(&i) { return; }
        let road = roads.iter().find(|r| r.stop == i).cloned();
        let kind = t.stops[i].kind;
        if t.at.is_none() {
            self.home.trips.clear();
            self.home.tidings.clear();
            let built = self.folk.since.built;
            (self.folk.since, self.folk.deed) = (Since { built, ..Default::default() }, [false; 4]);
            if self.folk.vow[Folk::Orrin as usize] == 2 {
                if self.hero.tools.len() == POCKETS { self.home.tools.extend(self.hero.tools.pop()) }
                self.hero.tools.push(Tool::Firepot);
            }
        }
        t.at = Some(i);
        if let Some(road) = road { return self.enter(road); }
        self.news.clear();
        self.pass(1);
        self.folk.since.tinker |= kind == Kind::Tinker;
        self.stage = match kind {
            Kind::Tale => {
                let tale = (self.rng.pick(2) == 0).then(|| self.tales.iter().position(|t| t.fits(self))).flatten();
                match tale {
                    Some(i) => Stage::Tale(self.tales.remove(i)),
                    None => Stage::Meet(Box::new(self.meet())),
                }
            }
            Kind::Tinker => {
                let power = self.power();
                Stage::Tinker((0..4).map(|i| {
                    let lines = 1 + i + self.rng.pick(2);
                    let good = if i < 2 { Good::Item(Item::make(&mut self.rng, power, lines, None, None)) } else { Good::Tool(TOOLS[self.rng.pick(6)]) };
                    let price = match &good { Good::Item(i) => i.worth() * 9 / 10, Good::Tool(t) => t.worth(), _ => 1 };
                    Ware { good, price }
                }).collect())
            }
            Kind::Fire => Stage::Fire,
            _ => {
                let mut s = Spoils::default();
                self.unpack(&mut s);
                self.unpack(&mut s);
                self.keep(&s);
                Stage::Spoils(Box::new(s))
            }
        };
    }
    /// Home with what you have, after at least one stop.
    pub fn go_home(&mut self) {
        if matches!(self.stage, Stage::Map(_)) && self.trip.as_ref().is_some_and(|t| t.at.is_some()) {
            self.arrive();
        }
    }
    /// By a fire: sleep, train your beast, or keep watch.
    pub fn choose_fire(&mut self, i: usize) {
        if !matches!(self.stage, Stage::Fire) || i == 1 && self.beast.is_none() { return; }
        match i {
            0 => {
                self.hero.hp += self.rest();
                self.beast.iter_mut().chain(&mut self.other).for_each(|b| b.1 = false);
            }
            1 => {
                self.beast.iter_mut().for_each(|b| b.0.level += 1);
                if let Some(id) = self.beast.as_ref().map(|b| b.0.id) { self.note(id, Deed::Trained) }
            }
            _ => self.hero.xp += 4,
        }
        self.proceed();
    }
    /// Wild hunters for the empty places at the end of a road.
    fn strangers(&mut self, nights: i32) -> Vec<Hunter> {
        let seats = room(1 + (self.night + nights - 1).min(NIGHTS - 1) / (REGION / 2));
        let tier = self.tier_on(self.night + nights);
        let kinds = &self.fauna()[..];
        let mut all = self.pack.clone();
        while all.len() < seats {
            let lacks: Vec<_> = kinds.iter().copied().filter(|b| all.iter().all(|h| h.body != *b)).collect();
            all.push(wild(tier, &mut self.next, &mut self.rng, if lacks.is_empty() { kinds } else { &lacks }));
        }
        all.split_off(self.pack.len())
    }
    pub fn choose_relic(&mut self, i: usize) {
        let Stage::Relic(r) = &self.stage else { return };
        let Some(&r) = r.get(i) else { return };
        self.hero.wear(r);
        self.news.push(News::Got(r));
        self.proceed();
    }
    pub fn choose_boon(&mut self, i: usize) {
        let Stage::Boon(b) = &self.stage else { return };
        let Some(&b) = b.get(i) else { return };
        self.hero.xp -= self.hero.need();
        self.hero.grow();
        self.hero.take(b);
        self.proceed();
    }
    /// Young ones that would walk with you after this valley.
    pub fn offers(&self) -> Vec<Hunter> {
        let Stage::Dusk(d) = &self.stage else { return vec![] };
        // Those who had it alone keep it.
        d.freed.iter().chain(d.born.iter().filter(|_| !d.mothers.is_empty())).cloned().collect()
    }
    /// One of `offers` walks with you from now on, or goes home. The beast you had goes home too.
    pub fn adopt(&mut self, id: u32, home: bool) {
        let Some(h) = self.offers().into_iter().find(|h| h.id == id) else { return };
        self.pack.retain(|p| p.id != id);
        self.line.retain(|&l| l != id);
        self.root(vec![h.blood()]);
        let h = Hunter { known: true, ..h };
        self.tame(id);
        self.folk.since.kin = Some(h.clone());
        if home {
            self.house(h);
            return;
        }
        self.note(id, Deed::Walks);
        let new = (h, false);
        if self.hero.has(Relic::Horn) && self.other.is_none() {
            self.other = Some(new);
            return;
        }
        let spot = if self.other.as_ref().is_some_and(|o| o.0.level < self.beast.as_ref().map_or(0, |b| b.0.level)) { &mut self.other } else { &mut self.beast };
        if let Some((old, _)) = spot.replace(new) {
            self.note(old.id, Deed::Passed(id));
            self.house(old);
        }
    }
    /// Takes one of the two ways a tale can end.
    pub fn choose_tale(&mut self, i: usize) {
        let Stage::Tale(t) = self.stage else { return };
        if t.open(self, i) {
            t.end(self, i);
            self.folk.since.tale = Some((t, i));
            self.proceed();
        }
    }
}
impl Run {
    /// A saved descent that the rules can carry on with.
    pub fn sound(&self) -> bool {
        let board = |b: &Board| b.tiles.len() == CELLS && b.start.valid() && b.gate.valid() && b.sites.iter().all(|s| s.valid())
            && b.sites.len() == match b.goal { Goal::Lanterns | Goal::Stones => 3, Goal::Seed | Goal::Fire | Goal::Cage => 1, _ => 0 };
        (1..=NIGHTS).contains(&self.night) && (0..NIGHTS / REGION).contains(&self.elders) && self.hero.learned.len() <= 3 && self.pack.len() <= 8 && self.lands.len() == 4
            && self.trip.iter().chain(&self.home.trips).all(|t| t.land < 4 && t.at.is_none_or(|i| i < t.stops.len()) && t.stops.iter().all(|s| s.next.iter().all(|&n| n < t.stops.len())))
            && match &self.stage {
            Stage::Fight(f) => {
                board(&f.board) && f.at.valid() && f.units.iter().all(|u| u.at.valid()) && f.rest.len() == 5 && f.lit.len() == f.board.sites.len()
                    && f.hero.learned.len() <= 3 && f.kneeling.iter().all(|&k| f.unit(k).is_some())
            }
            Stage::Map(r) => self.trip.as_ref().is_some_and(|t| !t.ahead().is_empty()) && r.iter().all(|r| board(&r.board)),
            Stage::Boon(b) => !b.is_empty(),
            Stage::Relic(r) => !r.is_empty(),
            _ => true,
        }
    }
}

