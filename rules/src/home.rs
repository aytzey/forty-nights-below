//! The village on the Hart's antlers: your beasts and their errands, the market, the forge, what people ask for.
use crate::*;
use serde::{Deserialize, Serialize};

/// The four things you can build up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum House {
    Den,
    Market,
    Forge,
    Tower,
}
pub const HOUSES: [House; 4] = [House::Den, House::Market, House::Forge, House::Tower];
impl House {
    pub fn name(self) -> &'static str {
        ["The Den", "The Market", "The Forge", "The Bell Tower"][self as usize]
    }
    /// What level `n` brings.
    pub fn text(self, n: usize) -> &'static str {
        [
            ["", "Room for 3 beasts.", "Room for 5 beasts.", "Room for 8 beasts."],
            ["", "Four things for sale.", "Six things for sale, better prices.", "Eight things for sale, best prices."],
            ["", "Orrin makes gear from parts.", "His gear has 2 lines.", "His gear has 3 lines."],
            ["", "The dark comes a turn later.", "A fall costs a night less.", "Elders come a third weaker."],
        ][self as usize][n.min(3)]
    }
}
/// What the next level of a house costs, by the level it has.
pub const BUILD: [i32; 3] = [40, 100, 200];
pub const BEDS: [usize; 4] = [0, 3, 5, 8];
/// Pieces the chest at home holds.
pub const STASH: usize = 12;

/// What you carry on a trip. It is yours once you are home.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Sack {
    pub amber: i32,
    pub items: Vec<Item>,
    pub parts: [i32; 6],
}
impl Sack {
    pub fn empty(&self) -> bool {
        self.amber == 0 && self.items.is_empty() && self.parts == [0; 6]
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Kin {
    pub h: Hunter,
    /// The night it has slept off its last errand or its limp.
    pub tired: i32,
}
/// What kind of beast it is. It is born that way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Temper {
    Brave,
    Greedy,
    Sly,
    Restless,
    Curious,
}
impl Temper {
    pub fn name(self) -> &'static str {
        ["Brave", "Greedy", "Sly", "Restless", "Curious"][self as usize]
    }
    pub fn text(self) -> &'static str {
        ["Better at dangerous errands.", "Brings half as much amber again.", "Never gets caught.", "Back a night sooner.", "Often brings a second thing."][self as usize]
    }
}
pub fn temper(h: &Hunter) -> Temper {
    [Temper::Brave, Temper::Greedy, Temper::Sly, Temper::Restless, Temper::Curious][(h.id as usize * 7 + h.body as usize * 3) % 5]
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Job {
    Amber,
    Gear,
    Parts(Gift),
    /// Marks the way for your next trip.
    Scout,
    /// Finds the weak spot of the next Elder.
    Stalk,
    /// Steals back what a hunter took from you.
    Steal,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Errand {
    pub job: Job,
    pub land: usize,
    pub nights: i32,
    /// What can go wrong, in percent.
    pub risk: i32,
    /// A blood or gift that makes it easier.
    pub likes: Gift,
}
impl Errand {
    pub fn name(&self) -> String {
        match self.job {
            Job::Amber => "Dig for amber".into(),
            Job::Gear => "Search the old graves".into(),
            Job::Parts(g) => format!("Gather {}", part_name(g).to_lowercase()),
            Job::Scout => "Mark the way".into(),
            Job::Stalk => "Watch the Elder".into(),
            Job::Steal => "Steal it back".into(),
        }
    }
    pub fn text(&self) -> &'static str {
        match self.job {
            Job::Amber => "Brings amber.",
            Job::Gear => "Brings a piece of gear.",
            Job::Parts(_) => "Brings parts for the forge.",
            Job::Scout => "Two more chests on your next trip.",
            Job::Stalk => "The next Elder has a third less HP.",
            Job::Steal => "Brings back what was taken from you.",
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Away {
    pub h: Hunter,
    pub errand: Errand,
    pub back: i32,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Good {
    Item(Item),
    Tool(Tool),
    Part(Gift),
}
impl Good {
    pub fn name(&self) -> String {
        match self {
            Good::Item(i) => i.name.clone(),
            Good::Tool(t) => t.name().into(),
            Good::Part(g) => part_name(*g).into(),
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Ware {
    pub good: Good,
    pub price: i32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Folk {
    Edda,
    Orrin,
    Tamsin,
    Bly,
}
pub const FOLK: [Folk; 4] = [Folk::Edda, Folk::Orrin, Folk::Tamsin, Folk::Bly];
impl Folk {
    pub fn name(self) -> &'static str {
        ["Edda", "Orrin", "Tamsin", "Bly"][self as usize]
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Want {
    Parts(Gift, i32),
    /// A beast with this blood or gift. It stays with them for good.
    Kin(Gift),
    /// Somebody has to do this below.
    Deed(Goal, bool),
}
/// Something a villager asks for.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Order {
    pub folk: Folk,
    pub want: Want,
    pub amber: i32,
    pub item: Option<Item>,
    /// The last night it is of any use.
    pub till: i32,
}
impl Order {
    pub fn text(&self) -> String {
        match self.want {
            Want::Parts(g, n) => format!("{} needs {n} x {}.", self.folk.name(), part_name(g).to_lowercase()),
            Want::Kin(g) => format!("{} wants company: a beast with {}.", self.folk.name(), ["speed", "a shell", "wings", "tusks", "venom", "fire"][g as usize]),
            Want::Deed(g, _) => match g {
                Goal::Seed => format!("{} wants a Sunseed carried home.", self.folk.name()),
                Goal::Lanterns => format!("{} wants the old lanterns lit again.", self.folk.name()),
                Goal::Fire => format!("{} wants to see a fire burn down there.", self.folk.name()),
                Goal::Stones => format!("{} wants the three stones broken.", self.folk.name()),
                Goal::Flight => format!("{} bets you can't outrun the dark.", self.folk.name()),
                Goal::Cage => format!("{} can't sleep: a young one sits in a cage.", self.folk.name()),
                _ => format!("{} wants an Alpha gone.", self.folk.name()),
            },
        }
    }
}
/// News that waits for you at home.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tiding {
    pub who: Option<Hunter>,
    pub text: String,
    pub got: Option<Good>,
    pub good: bool,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Home {
    pub amber: i32,
    pub stash: Vec<Item>,
    pub tools: Vec<Tool>,
    pub parts: [i32; 6],
    pub built: [u8; 4],
    pub den: Vec<Kin>,
    pub away: Vec<Away>,
    /// Beasts that did not come back: where they sit, and until when.
    pub caught: Vec<(Hunter, usize, i32)>,
    pub errands: Vec<Errand>,
    pub wares: Vec<Ware>,
    /// What people pay for each blood, -3 to 3. Your own sales push it down.
    pub mood: [i32; 6],
    pub orders: Vec<Order>,
    pub trips: Vec<Trip>,
    pub tidings: Vec<Tiding>,
    /// Three pieces Orrin has made for you to choose from.
    pub forged: Vec<Item>,
    /// Somebody has watched the next Elder.
    pub stalked: bool,
    pub visits: i32,
    /// What everybody says today.
    pub talk: Vec<String>,
    /// Tamsin has emptied her cellar for you: one thing from her shelf is free.
    #[serde(default)]
    pub treat: bool,
}
impl Home {
    pub fn level(&self, h: House) -> usize {
        self.built[h as usize] as usize
    }
    pub fn beds(&self) -> usize {
        BEDS[self.level(House::Den)]
    }
    pub fn full(&self) -> bool {
        self.den.len() + self.away.len() >= self.beds()
    }
    /// What the market pays for something of yours.
    pub fn offer(&self, g: &Good) -> i32 {
        let share = [30, 30, 40, 50][self.level(House::Market)];
        match g {
            Good::Item(i) => (i.worth() * share / 100 * (100 + 15 * self.mood[i.blood as usize]) / 100).max(1),
            Good::Part(p) => (PART_WORTH * (100 + 25 * self.mood[*p as usize]) / 100).max(1),
            Good::Tool(t) => t.worth() / 2,
        }
    }
    fn price(&self, g: &Good) -> i32 {
        match g {
            Good::Item(i) => i.worth() * (100 + 15 * self.mood[i.blood as usize]) / 100,
            Good::Part(p) => PART_WORTH * 3 / 2 * (100 + 25 * self.mood[*p as usize]) / 100,
            Good::Tool(t) => t.worth(),
        }.max(2)
    }
}

impl Run {
    /// Takes amber from the sack first, then from home.
    pub(crate) fn pay(&mut self, n: i32) {
        let own = n.min(self.sack.amber);
        self.sack.amber -= own;
        self.home.amber -= n - own;
    }
    /// Amber you can spend where you are.
    pub fn purse(&self) -> i32 {
        self.home.amber + self.sack.amber
    }
    pub(crate) fn pocket(&mut self, t: Tool) {
        if self.hero.tools.len() < POCKETS { self.hero.tools.push(t) } else { self.home.tools.push(t) }
    }
    /// A beast goes home. Without a free bed it stays below and will help you once. Mina's beast sleeps on the floor.
    pub fn house(&mut self, h: Hunter) -> bool {
        if self.home.full() && !h.minas() {
            self.note(h.id, Deed::NoBed);
            self.echo(Echo { twist: Twist::Friend, why: format!("There was no bed for {}. It waits for you.", h.name), who: Some(h) });
            return false;
        }
        self.take_in(h);
        true
    }
    pub(crate) fn take_in(&mut self, h: Hunter) {
        self.tame(h.id);
        if !self.life(h.id).has(|d| *d == Deed::Home) { self.note(h.id, Deed::Home) }
        self.home.den.push(Kin { h, tired: 0 });
    }
    /// Back in the village, with everything you carry, or without it after a fall.
    pub(crate) fn arrive(&mut self) {
        // The way back takes a night, but nobody walks past an Elder.
        self.pass(1);
        self.trip = None;
        let sack = std::mem::take(&mut self.sack);
        self.folk.since.took = sack.amber;
        let home = &mut self.home;
        home.amber += sack.amber;
        home.stash.extend(sack.items);
        (0..6).for_each(|i| home.parts[i] += sack.parts[i]);
        while home.stash.len() > STASH {
            // The chest is full: Tamsin takes the cheapest.
            let i = (0..home.stash.len()).min_by_key(|&i| home.stash[i].worth()).unwrap();
            let item = home.stash.remove(i);
            let n = home.offer(&Good::Item(item.clone()));
            home.amber += n;
            home.tidings.push(Tiding { who: None, text: format!("Your chest was full. Tamsin paid {n} amber."), got: Some(Good::Item(item)), good: true });
        }
        self.bed();
        self.home.visits += 1;
        self.return_together();
        if self.home.visits == 1 { self.settle_in() }
        self.home.treat = self.vow(Folk::Tamsin) == 2;
        self.stage = Stage::Home;
        self.dawn();
    }
    /// Three nights come back, for everybody: whoever is away or limps is not gone any longer for it.
    pub(crate) fn rewind(&mut self) {
        let old = self.night;
        self.night = (old - 3).max(REGION * self.elders + 1);
        let n = old - self.night;
        if n < 1 { return; }
        let home = &mut self.home;
        home.away.iter_mut().for_each(|a| a.back -= n);
        home.caught.iter_mut().for_each(|c| c.2 -= n);
        home.den.iter_mut().for_each(|k| k.tired -= n);
        home.orders.iter_mut().for_each(|o| o.till -= n);
        for l in self.lore.lives.values_mut().filter(|l| !l.deeds.is_empty() && !l.has(|d| matches!(d, Deed::Finished(_)))) { l.deeds.push((self.night, Deed::Back(n))) }
    }
    /// Everything that changes in the village while you are away, or asleep.
    pub(crate) fn dawn(&mut self) {
        let (night, tier, power) = (self.night, self.tier(), self.power());
        // Who is back?
        let (back, away): (Vec<Away>, Vec<Away>) = std::mem::take(&mut self.home.away).into_iter().partition(|a| a.back <= night);
        self.home.away = away;
        for a in back {
            if self.folk.dig && a.h.minas() { self.dug(a.h) } else { self.report(a) }
        }
        // Nobody came for them.
        for (h, _, till) in self.home.caught.extract_if(.., |c| c.2 <= night).collect::<Vec<_>>() {
            let since = self.life(h.id).deeds.iter().rev().find(|d| matches!(d.1, Deed::Caged(_))).map_or(till, |d| d.0);
            self.note(h.id, Deed::Left((till - since).max(1)));
            self.warm(h.id, -(HEARTS as i32));
            self.home.tidings.push(Tiding { who: Some(h.clone()), text: format!("{} waited in its cage for you. It hunts with them now.", h.name), got: None, good: false });
            self.echo(Echo { twist: Twist::Avenger, why: format!("You never came for {}.", h.name), who: Some(Hunter { felled: night, ..h }) });
        }
        // Your beasts grow with the nights like everybody else.
        for h in self.home.den.iter_mut().map(|k| &mut k.h).chain(self.beast.iter_mut().chain(&mut self.other).map(|b| &mut b.0)) {
            h.level = h.level.max(tier - 1);
        }
        self.beast.iter_mut().chain(&mut self.other).for_each(|b| b.1 = false);
        // Prices go back to normal, and something is suddenly wanted.
        let rng = &mut self.rng;
        self.home.mood.iter_mut().for_each(|m| *m -= m.signum());
        let hot = rng.pick(6);
        self.home.mood[hot] = 2 + rng.pick(2) as i32;
        let n = [0, 4, 6, 8][self.home.level(House::Market)];
        self.home.wares = (0..n).map(|i| {
            let good = match i {
                0 | 1 | 4 | 6 => {
                    let lines = 1 + rng.pick(2) + (rng.pick(5) == 0) as usize;
                    Good::Item(Item::make(rng, power, lines, None, None))
                }
                2 | 5 => Good::Tool(TOOLS[rng.pick(6)]),
                _ => Good::Part(GIFTS[rng.pick(6)]),
            };
            Ware { price: self.home.price(&good), good }
        }).collect();
        // What people ask for.
        self.home.orders.retain(|o| o.till >= night);
        while self.home.orders.len() < 2 {
            let folk = FOLK[rng.pick(4)];
            let gift = GIFTS[rng.pick(6)];
            let (want, amber) = match rng.pick(5) {
                0 | 1 => { let n = 2 + rng.pick(2) as i32; (Want::Parts(gift, n), n * PART_WORTH * 2) }
                2 => (Want::Kin(gift), 40 + 10 * power),
                _ => (Want::Deed([Goal::Seed, Goal::Lanterns, Goal::Fire, Goal::Stones, Goal::Flight, Goal::Cage, Goal::Alpha][rng.pick(7)], false), 20 + 6 * power),
            };
            // Nobody asks for a beast while you hardly have one.
            if matches!(want, Want::Kin(_)) && self.folk.wish > 0 || self.home.orders.iter().any(|o| std::mem::discriminant(&o.want) == std::mem::discriminant(&want) || o.folk == folk) { continue; }
            // Now and then somebody gives a thing of their own instead.
            let item = (rng.pick(3) == 0).then(|| Item { past: format!("It was {}'s.", folk.name()), ..Item::make(rng, power, 2, None, None) });
            self.home.orders.push(Order { folk, want, amber: if item.is_some() { 0 } else { amber }, item, till: night + 7 });
        }
        // Errands.
        let mut jobs = vec![Job::Amber, Job::Gear, Job::Parts(GIFTS[rng.pick(6)]), Job::Scout];
        if !self.home.stalked && self.elders < 3 { jobs.push(Job::Stalk) }
        rng.shuffle(&mut jobs);
        if self.echoes.iter().any(|e| e.who.as_ref().is_some_and(|w| w.loot.is_some())) { jobs.insert(0, Job::Steal) }
        jobs.truncate(3);
        self.home.errands = jobs.into_iter().map(|job| {
            let long = rng.pick(3) as i32;
            let risk = match job { Job::Amber | Job::Parts(_) => 20, Job::Scout => 25, Job::Gear => 35, Job::Stalk => 40, Job::Steal => 45 } + 5 * rng.pick(4) as i32;
            Errand { job, land: rng.pick(4), nights: 2 + long, risk: risk + 5 * long, likes: GIFTS[rng.pick(6)] }
        }).collect();
        self.offers_below();
        self.folk.told = false;
        self.call_out();
        self.vespers();
    }
    /// The ways down: up to three trips that fit in before the next Elder, or the Elder.
    pub(crate) fn offers_below(&mut self) {
        let left = self.eve() - 1 - self.night;
        if left <= 0 {
            let hart = self.eve() >= NIGHTS;
            // The Heart has its own painting: the ground of the Brink, no ice.
            let land = if hart { 3 } else { self.rng.pick(4) };
            self.home.trips = vec![Trip::single(if hart { "The Heart" } else { "The Elder's den" }, land, if hart { Goal::Hart } else { Goal::Elder })];
            return;
        }
        let power = self.power();
        let mut prizes: Vec<(usize, Prize)> = vec![];
        for (h, land, _) in self.home.caught.clone() {
            prizes.push((land, Prize::Kin(h)));
        }
        if self.pages < PAGES.len() - 1 && self.elders < 3 && self.pages < 2 * (self.elders as usize + 1) {
            prizes.push((self.rng.pick(4), Prize::Page));
        }
        let rare = Item::make(&mut self.rng, power + 1, 3, None, None);
        let mut rest = vec![Prize::Item(rare), Prize::Amber(35 + 15 * power)];
        let mut cub = self.cub();
        let more: Vec<Gift> = GIFTS.into_iter().filter(|&g| g != cub.body.gift() && !cub.has(g)).collect();
        cub.second = Some(more[self.rng.pick(more.len())]);
        rest.push(Prize::Kin(cub));
        let fine = Item::make(&mut self.rng, power, 3, None, None);
        rest.push(Prize::Item(fine));
        self.rng.shuffle(&mut rest);
        prizes.extend(rest.into_iter().map(|p| (self.rng.pick(4), p)));
        prizes.truncate(3);
        let mut trips: Vec<Trip> = prizes.into_iter().enumerate().map(|(i, (land, prize))| {
            let steps = (2 + (i + self.rng.pick(2)) % 3).min(left as usize);
            self.chart_trip(land, steps, prize)
        }).collect();
        // Everything you set in motion waits somewhere, each on a way of its own.
        let first = self.rng.pick(trips.len());
        for (i, e) in self.echoes.clone().into_iter().rev().enumerate() {
            let n = trips.len();
            self.lay(&mut trips[(first + i) % n], e);
        }
        self.home.trips = trips;
    }
    /// Chances of a beast on an errand, in percent.
    pub fn chance(&self, h: &Hunter, e: &Errand) -> i32 {
        let fits = h.body.gift() == e.likes || h.has(e.likes);
        let brave = temper(h) == Temper::Brave && e.risk > 30;
        (100 - e.risk + 25 * fits as i32 + 15 * brave as i32 + 5 * (h.level - self.tier() + 1)).clamp(10, 97)
    }
    /// A beast without a heart for you does the errand and never comes home.
    pub fn strays(&self, id: u32) -> bool {
        self.bond(id) == 0 && self.tree.iter().all(|h| h.id != id || !h.minas())
    }
    pub fn dispatch(&mut self, id: u32, errand: usize) {
        let Some(e) = self.home.errands.get(errand).cloned() else { return };
        let Some(i) = self.home.den.iter().position(|k| k.h.id == id && k.tired <= self.night) else { return };
        let h = self.home.den.remove(i).h;
        self.home.errands.remove(errand);
        let back = self.night + (e.nights - (temper(&h) == Temper::Restless) as i32).max(1);
        for x in self.home.away.iter().filter(|a| a.errand.land == e.land).map(|a| a.h.id).collect::<Vec<_>>() {
            self.note(x, Deed::Shared(h.id, e.land));
            self.note(h.id, Deed::Shared(x, e.land));
        }
        self.home.away.push(Away { h, errand: e, back });
    }
    /// How an errand went.
    fn report(&mut self, a: Away) {
        let (mut h, e, power) = (a.h, a.errand, self.power());
        let fine = (self.rng.pick(100) as i32) < self.chance(&h, &e);
        let place = ["the Hollow", "the Grotto", "the Frost", "the Brink"][e.land];
        let (id, land, stays) = (h.id, e.land, self.strays(h.id));
        let mut tell = |who: &Hunter, text: String, got: Option<Good>, good: bool| self.home.tidings.push(Tiding { who: Some(who.clone()), text, got, good });
        if !fine {
            // Mina's beast always finds the way home.
            if temper(&h) == Temper::Sly || h.minas() || self.rng.pick(100) < 55 {
                if stays { return self.stray(h, land) }
                let limps = self.folk.vow[Folk::Bly as usize] != 1;
                tell(&h, format!("{} came back from {place} {}with nothing.", h.name, if limps { "limping, " } else { "" }), None, false);
                if limps { self.note(id, Deed::Limped(land)) }
                self.home.den.push(Kin { h, tired: self.night + 3 * limps as i32 });
            } else {
                tell(&h, format!("{} did not come back from {place}. Somebody saw it in a cage.", h.name), None, false);
                self.note(id, Deed::Caged(land));
                self.home.caught.push((h, e.land, self.night + 9));
            }
            return;
        }
        h.level += 1;
        let greedy = temper(&h) == Temper::Greedy;
        let amber = |n: i32| if greedy { n * 3 / 2 } else { n };
        match e.job {
            Job::Amber => {
                let n = amber(8 + (4 + 3 * power) * e.nights);
                self.home.amber += n;
                tell(&h, format!("{} dug up {n} amber in {place}.", h.name), None, true);
                self.note(id, Deed::Dug(n, land));
            }
            Job::Gear => {
                let lines = 1 + self.rng.pick(2) + (e.nights > 3) as usize;
                let item = Item { past: format!("{} carried it out of {place}.", h.name), ..Item::make(&mut self.rng, power, lines, None, None) };
                tell(&h, format!("{} found {} in {place}.", h.name, item.name), Some(Good::Item(item.clone())), true);
                self.note(id, Deed::Found(plain(&item.name).into(), land));
                self.home.stash.push(item);
            }
            Job::Parts(g) => {
                let n = 1 + e.nights / 2;
                self.home.parts[g as usize] += n;
                tell(&h, format!("{} brought {n} x {} from {place}.", h.name, part_name(g).to_lowercase()), Some(Good::Part(g)), true);
                self.note(id, Deed::Brought(g, land));
            }
            Job::Scout => {
                tell(&h, format!("{} marked a way through {place}.", h.name), None, true);
                self.note(id, Deed::Marked(land));
                self.echo(Echo { twist: Twist::Hoard, why: format!("{} marked the chests for you.", h.name), who: None });
            }
            Job::Stalk => {
                self.home.stalked = true;
                tell(&h, format!("{} watched the Elder sleep. It knows where it hurts.", h.name), None, true);
                self.note(id, Deed::Stalked);
            }
            Job::Steal => {
                let loot = self.echoes.iter_mut().filter_map(|e| e.who.as_mut()).find_map(|w| w.loot.take());
                if let Some(item) = loot {
                    let item = *item;
                    self.pack.iter_mut().filter(|p| p.loot.as_ref().is_some_and(|l| **l == item)).for_each(|p| p.loot = None);
                    tell(&h, format!("{} stole {} back.", h.name, yours(&item.name)), Some(Good::Item(item.clone())), true);
                    self.note(id, Deed::Stole(plain(&item.name).into()));
                    self.home.stash.push(item);
                } else {
                    self.home.amber += 15;
                    tell(&h, format!("{} came too late, and brought 15 amber instead.", h.name), None, true);
                    self.note(id, Deed::Late(land));
                }
            }
        }
        if temper(&h) == Temper::Curious && self.rng.pick(2) == 0 {
            let t = TOOLS[self.rng.pick(6)];
            self.home.tidings.push(Tiding { who: Some(h.clone()), text: format!("{} also had {} in its mouth.", h.name, t.one()), got: Some(Good::Tool(t)), good: true });
            self.note(id, Deed::Mouth(t));
            self.pocket(t);
        }
        if stays { return self.stray(h, land) }
        self.home.den.push(Kin { h, tired: 0 });
    }
    /// The first evening: everybody finds a bed, and Edda brings the key to Mina's chest.
    fn settle_in(&mut self) {
        if !self.hero.has(Relic::Horn) && let Some((h, _)) = self.other.take() { self.house(h); }
        if self.folk.wish == 1 { self.unlock() }
    }

    // ---- what you do there

    /// A night in your own bed. Errands go on, and so does the pack.
    pub fn sleep(&mut self) {
        if self.stage_home() && self.night + 1 < self.eve() {
            self.night += 1;
            self.home.tidings.clear();
            self.bed();
            self.folk.since = Since { slept: true, built: self.folk.since.built, ..Default::default() };
            self.dawn();
        }
    }
    fn stage_home(&self) -> bool {
        matches!(self.stage, Stage::Home)
    }
    /// Somewhere things are bought and sold.
    pub fn trading(&self) -> bool {
        matches!(self.stage, Stage::Home | Stage::Tinker(_))
    }
    pub fn wares(&self) -> &[Ware] {
        if let Stage::Tinker(w) = &self.stage { w } else { &self.home.wares }
    }
    /// The next thing you take from Tamsin's shelf costs nothing.
    pub fn treat(&self) -> bool {
        self.home.treat && self.stage_home()
    }
    pub fn buy(&mut self, i: usize) -> bool {
        let Some(mut w) = self.wares().get(i).cloned() else { return false };
        let free = self.treat();
        if free { w.price = 0 }
        if !self.trading() || self.purse() < w.price || matches!(w.good, Good::Item(_)) && self.crammed() { return false; }
        self.pay(w.price);
        if free { self.home.treat = false }
        if let Stage::Tinker(all) = &mut self.stage { all.remove(i); } else { self.home.wares.remove(i); }
        match w.good {
            Good::Item(i) => self.bag().push(i),
            Good::Tool(t) => self.pocket(t),
            Good::Part(g) => if self.trip.is_some() { self.sack.parts[g as usize] += 1 } else { self.home.parts[g as usize] += 1 },
        }
        if self.trip.is_none() { self.deed(Folk::Tamsin) }
        true
    }
    /// The things you have at hand: the sack on a trip, the chest at home.
    pub fn bag(&mut self) -> &mut Vec<Item> {
        if self.trip.is_some() { &mut self.sack.items } else { &mut self.home.stash }
    }
    pub fn packed(&self) -> &[Item] {
        if self.trip.is_some() { &self.sack.items } else { &self.home.stash }
    }
    pub fn parts(&self) -> &[i32; 6] {
        if self.trip.is_some() { &self.sack.parts } else { &self.home.parts }
    }
    /// No place left for another piece.
    pub fn crammed(&self) -> bool {
        self.packed().len() >= STASH
    }
    fn earn(&mut self, n: i32) {
        if self.trip.is_some() { self.sack.amber += n } else { self.home.amber += n }
    }
    pub fn sell(&mut self, i: usize) {
        if !self.trading() || i >= self.packed().len() { return; }
        let item = self.bag().remove(i);
        let (blood, good) = (item.blood as usize, Good::Item(item));
        let price = self.home.offer(&good);
        self.earn(price);
        self.home.mood[blood] = (self.home.mood[blood] - 1).max(-3);
        // Until you leave you can have it back for what you got.
        let shelf = if let Stage::Tinker(all) = &mut self.stage { all } else { &mut self.home.wares };
        shelf.insert(0, Ware { good, price });
        shelf.truncate(8);
    }
    pub fn sell_part(&mut self, g: Gift) {
        if !self.trading() || self.parts()[g as usize] < 1 { return; }
        let n = self.home.offer(&Good::Part(g));
        if self.trip.is_some() { self.sack.parts[g as usize] -= 1 } else { self.home.parts[g as usize] -= 1 }
        self.earn(n);
        self.home.mood[g as usize] = (self.home.mood[g as usize] - 1).max(-3);
    }
    /// Puts on a piece from your bag; the old one goes back into it.
    pub fn wear(&mut self, i: usize) {
        if i >= self.packed().len() { return; }
        let item = self.bag().remove(i);
        if let Some(old) = self.hero.dress(item) {
            let at = i.min(self.packed().len());
            self.bag().insert(at, old);
        }
    }
    pub fn unwear(&mut self, slot: usize) {
        if !self.crammed() && let Some(old) = self.hero.strip(slot) { self.bag().push(old) }
    }
    pub fn build(&mut self, h: House) -> bool {
        let n = self.home.level(h);
        if !self.stage_home() || n > 2 || self.home.amber < BUILD[n] { return false; }
        self.home.amber -= BUILD[n];
        self.home.built[h as usize] += 1;
        self.folk.since.built = Some(h);
        self.deed(Folk::Orrin);
        // He has just hammered on it: that is what he talks about.
        if let Some(t) = self.home.talk.get_mut(Folk::Orrin as usize) {
            *t = if h == House::Forge && n == 0 { "A roof. A fire. Give me a minute. It's the smoke." } else { "There. Stand on it. Jump, if you like. Not you, Bly." }.into();
            self.folk.marks[Folk::Orrin as usize] = 0;
        }
        if h == House::Forge && self.folk.wish == 3 { self.folk.wish = 4 }
        if h == House::Market {
            // Two new shelves, filled at once.
            for good in [Good::Item(Item::make(&mut self.rng, 2 + self.elders, 2, None, None)), Good::Tool(TOOLS[self.rng.pick(6)])] {
                let price = self.home.price(&good);
                self.home.wares.push(Ware { good, price });
            }
        }
        true
    }
    /// What Orrin asks for his work, besides two parts.
    pub fn fee(&self) -> i32 {
        if self.folk.gift { return 0; }
        6 + 6 * self.power()
    }
    pub fn forge(&mut self, g: Gift) -> bool {
        let n = self.home.level(House::Forge);
        if !self.stage_home() || n == 0 || !self.home.forged.is_empty() || self.home.parts[g as usize] < 2 || self.home.amber < self.fee() || self.crammed() { return false; }
        self.home.amber -= self.fee();
        self.home.parts[g as usize] -= 2;
        self.folk.gift = false;
        if self.folk.wish == 5 { self.folk.wish = 0 }
        let power = self.power();
        self.home.forged = SLOTS.into_iter().map(|s| Item { past: "Orrin made it for you.".into(), ..Item::make(&mut self.rng, power, n, Some(s), Some(g)) }).collect();
        true
    }
    pub fn choose_forged(&mut self, i: usize) {
        if i < self.home.forged.len() {
            let item = self.home.forged.swap_remove(i);
            self.home.forged.clear();
            self.home.stash.push(item);
        }
    }
    /// Whether an order can be handed over now, and by whom when it asks for a beast: whoever is the least attached to you.
    pub fn fills(&self, o: &Order) -> Option<Option<u32>> {
        match o.want {
            Want::Parts(g, n) => (self.home.parts[g as usize] >= n).then_some(None),
            Want::Deed(_, done) => done.then_some(None),
            Want::Kin(g) => self.home.den.iter().filter(|k| !k.h.minas() && (k.h.body.gift() == g || k.h.has(g))).min_by_key(|k| (self.bond(k.h.id), k.h.level)).map(|k| Some(k.h.id)),
        }
    }
    pub fn deliver(&mut self, i: usize) -> bool {
        let Some(o) = self.home.orders.get(i).cloned() else { return false };
        let Some(who) = self.fills(&o).filter(|_| self.stage_home() && (o.item.is_none() || !self.crammed())) else { return false };
        if let Want::Parts(g, n) = o.want { self.home.parts[g as usize] -= n }
        if let Some(id) = who {
            self.home.den.retain(|k| k.h.id != id);
            self.note(id, Deed::Given(o.folk));
        }
        self.home.amber += o.amber;
        self.home.stash.extend(o.item);
        self.home.orders.remove(i);
        self.trust(o.folk);
        true
    }
    /// One from the Den walks with you, and whoever did so far goes to bed. `None` leaves you alone.
    pub fn walk_with(&mut self, id: Option<u32>) {
        if !self.stage_home() { return; }
        let new = id.and_then(|id| self.home.den.iter().position(|k| k.h.id == id && k.tired <= self.night)).map(|i| self.home.den.remove(i).h);
        if id.is_some() && new.is_none() || id.is_none() && self.home.full() { return; }
        // The Horn has room for two: the second place fills first.
        if self.hero.has(Relic::Horn) && self.other.is_none() && self.beast.is_some() && new.is_some() {
            self.other = new.map(|h| (h, false));
            return;
        }
        if let Some(id) = new.as_ref().map(|h| h.id) {
            if !self.life(id).has(|d| *d == Deed::Walks) { self.note(id, Deed::Walks) }
            if let Some(old) = self.beast.as_ref().map(|b| b.0.id) { self.note(old, Deed::Passed(id)) }
        }
        let old = std::mem::replace(&mut self.beast, new.map(|h| (h, false)));
        self.home.den.extend(old.map(|(h, _)| Kin { h, tired: 0 }));
    }
    /// Lets a beast go. It will help you once more.
    pub fn free(&mut self, id: u32) {
        if let Some(i) = self.home.den.iter().position(|k| k.h.id == id).filter(|_| self.stage_home()) {
            // One of them won't leave before Mina is back.
            if self.home.den[i].h.minas() {
                let h = self.home.den[i].h.clone();
                return self.home.tidings.push(Tiding { text: format!("{} walked once round the village and lay down again.", h.name), who: Some(h), got: None, good: true });
            }
            let h = self.home.den.remove(i).h;
            self.note(id, Deed::LetGo);
            self.echo(Echo { twist: Twist::Friend, why: format!("You let {} go. It did not forget.", h.name), who: Some(h) });
        }
    }
    /// Down one of the ways.
    pub fn depart(&mut self, i: usize) {
        if !self.stage_home() || i >= self.home.trips.len() { return; }
        self.trip = Some(self.home.trips[i].clone());
        while self.hero.tools.len() < POCKETS && let Some(t) = self.home.tools.pop() { self.hero.tools.push(t) }
        self.scout();
    }
    /// Back up before the first step. shortcut: a second look draws new strangers, draw them with the trip if that is ever abused.
    pub fn turn_back(&mut self) {
        if matches!(self.stage, Stage::Map(_)) && self.trip.as_ref().is_some_and(|t| t.at.is_none()) {
            self.trip = None;
            self.stage = Stage::Home;
        }
    }
}

/// Mina's diary. The last page is read at the Heart.
pub const PAGES: [(&str, &str, &str); 8] = [
    ("story-5", "Night 3", "They aren't wild. They stop when I ring. A fox cub sleeps on my coat, and nobody has bitten me yet."),
    ("story-5", "Night 6", "I let a hurt one go today. It came back with two others, and they brought me berries. Nobody at home will believe this."),
    ("story-6", "Night 9", "I climbed along the antler from below. It is full of our nails. Where we hammered them in, it cries. That is what we call amber."),
    ("story-3", "Night 14", "The Hart isn't asleep, and it isn't dying. It goes down by itself. A little every night, so that we don't notice."),
    ("story-6", "Night 19", "Edda's grandfather knew. He wrote it on the first beam: it carried us because we asked. We never asked again."),
    ("story-5", "Night 23", "I could ring until it wakes. It would shake us off. I could go home and say nothing. Then the dark takes us."),
    ("story-7", "Night 28", "Now I know why it goes down. It has young, and it hides them from us. I put my bell away."),
    ("story-7", "Night 33", "It listens only to somebody its children trust. If you read this: they will tell it how you treated them."),
];
/// How it all begins.
pub const STORY: [(&str, &str); 4] = [
    ("story-1", "Our village stands on the antlers of the White Hart. It sleeps through every winter."),
    ("story-2", "Mina rings the bell for it, so that it doesn't forget us."),
    ("story-3", "This winter the bell fell silent. Mina went down to look, and the Hart sinks deeper every night."),
    ("story-4", "In forty nights the dark reaches our doors. Somebody has to go after her."),
];
