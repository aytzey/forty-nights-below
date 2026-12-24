//! A trip below: a small map of stops, what the last valley set in motion, and whoever you meet on the way.
use crate::*;
use serde::{Deserialize, Serialize};

/// What is different about one valley.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Twist {
    Early,
    Late,
    Flood,
    Thorns,
    Embers,
    Warren,
    Hoard,
    Fewer,
    Friend,
    Avenger,
}
impl Twist {
    pub fn name(self) -> &'static str {
        ["Early dark", "Late dark", "Wild springs", "Brambles", "Burning ground", "Hares", "Chests", "Leaderless", "A friend", "Revenge"][self as usize]
    }
    pub fn text(self) -> &'static str {
        [
            "The dark comes 2 turns sooner.",
            "The dark comes 2 turns later.",
            "Springs burst here every turn.",
            "Brambles have grown all over.",
            "Six hexes burn all night.",
            "Two more moon-hares.",
            "Two more chests.",
            "One hunter fewer.",
            "It fights at your side here.",
            "It leads them, a level higher.",
        ][self as usize]
    }
    /// Good news for you.
    pub fn kind(self) -> bool {
        matches!(self, Twist::Late | Twist::Hoard | Twist::Fewer | Twist::Friend | Twist::Warren)
    }
}
/// Something you did comes back.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Echo {
    pub twist: Twist,
    pub why: String,
    pub who: Option<Hunter>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Valley,
    /// A valley whose leader wears two gifts. Pays double.
    Lair,
    Tale,
    Tinker,
    Fire,
    Cache,
}
impl Kind {
    pub fn name(self) -> &'static str {
        ["Valley", "Lair", "A strange light", "The Tinker", "A fire", "A chest"][self as usize]
    }
    pub fn text(self) -> &'static str {
        [
            "",
            "A strong leader and twice the loot.",
            "Somebody, or something, beside the path.",
            "Buys, sells, and asks no questions.",
            "Heals half your HP. Your beast recovers.",
            "Nobody seems to watch it.",
        ][self as usize]
    }
    pub fn fight(self) -> bool {
        matches!(self, Kind::Valley | Kind::Lair)
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Stop {
    pub kind: Kind,
    pub step: usize,
    pub next: Vec<usize>,
    pub goal: Goal,
    pub echo: Option<Echo>,
    #[serde(default)]
    pub scene: Option<Scene>,
}
/// What lies at the end of a trip. You know it before you leave.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Prize {
    Nothing,
    Item(Item),
    Amber(i32),
    /// Somebody in a cage.
    Kin(Hunter),
    /// A page of Mina's diary.
    Page,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Trip {
    pub name: String,
    pub land: usize,
    pub stops: Vec<Stop>,
    pub at: Option<usize>,
    pub prize: Prize,
    pub why: String,
}
impl Trip {
    pub fn single(name: &str, land: usize, goal: Goal) -> Self {
        Self { name: name.into(), land, stops: vec![Stop { kind: Kind::Valley, step: 0, next: vec![], goal, echo: None, scene: None }], at: None, prize: Prize::Nothing, why: String::new() }
    }
    pub fn steps(&self) -> usize {
        self.stops.iter().map(|s| s.step + 1).max().unwrap_or(0)
    }
    /// Stops you can go to now.
    pub fn ahead(&self) -> Vec<usize> {
        match self.at {
            Some(i) => self.stops[i].next.clone(),
            None => (0..self.stops.len()).filter(|&i| self.stops[i].step == 0).collect(),
        }
    }
    /// Everything that can still be reached from here.
    pub fn open(&self) -> Vec<usize> {
        let mut all = self.ahead();
        let mut i = 0;
        while i < all.len() {
            for n in self.stops[all[i]].next.clone() {
                if !all.contains(&n) { all.push(n) }
            }
            i += 1;
        }
        all
    }
}
/// One of the four lands below, as it is this winter.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Land {
    /// Who lives there.
    pub fauna: Vec<Body>,
    pub mood: Option<Echo>,
}
pub const LANDS: [&str; 4] = ["The Hollow", "The Grotto", "The Frost", "The Brink"];

/// What somebody on the way asks for, and gives.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Cost {
    Hp(i32),
    Amber(i32),
    Part(Gift),
    Tool,
    /// The next valley gets an early dark.
    Time,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Gain {
    Amber(i32),
    Item(Item),
    Xp(i32),
    Tool(Tool),
    Parts(Gift, i32),
    /// It comes along, home to your village.
    Kin,
    /// It will stand with you in a valley to come.
    Friend,
}
/// Somebody beside the path, with two things to offer.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Meet {
    pub who: Hunter,
    pub text: String,
    pub ways: Vec<(Cost, Gain)>,
}
impl Cost {
    pub fn text(&self) -> String {
        match self {
            Cost::Hp(n) => format!("Costs {n} HP"),
            Cost::Amber(n) => format!("Costs {n} amber"),
            Cost::Part(g) => format!("Costs a {}", part_name(*g).to_lowercase()),
            Cost::Tool => "Costs what is in your last pocket".into(),
            Cost::Time => "The next dark comes early".into(),
        }
    }
}
impl Gain {
    pub fn name(&self, who: &Hunter) -> String {
        match self {
            Gain::Amber(n) => format!("{n} amber"),
            Gain::Item(i) => i.name.clone(),
            Gain::Xp(n) => format!("{n} XP"),
            Gain::Tool(t) => t.name().into(),
            Gain::Parts(g, n) => format!("{n} x {}", part_name(*g).to_lowercase()),
            Gain::Kin => format!("{} comes home with you", who.name),
            Gain::Friend => format!("{} owes you a fight", who.name),
        }
    }
}

impl Run {
    /// The lands as they are this winter: who lives where, and what is odd about it.
    pub(crate) fn chart(rng: &mut Dice) -> Vec<Land> {
        let mut moods = vec![
            (Twist::Flood, "The springs run wild there this winter."),
            (Twist::Thorns, "The brambles never stopped growing there."),
            (Twist::Embers, "The ground there has burned since autumn."),
            (Twist::Warren, "Hares live there by the hundred."),
            (Twist::Early, "The moon hardly gets in there."),
            (Twist::Late, "The moon stands long over it."),
        ];
        rng.shuffle(&mut moods);
        (0..4).map(|i| {
            let mut fauna = BODIES.to_vec();
            rng.shuffle(&mut fauna);
            fauna.truncate(4);
            let (twist, why) = moods[i];
            Land { fauna, mood: Some(Echo { twist, why: why.into(), who: None }) }
        }).collect()
    }
    /// Who lives where you are.
    pub fn fauna(&self) -> Vec<Body> {
        self.trip.as_ref().map_or(BODIES.to_vec(), |t| self.lands[t.land].fauna.clone())
    }
    /// How good a find is by now, 1 to 5.
    pub fn power(&self) -> i32 {
        1 + self.elders + (self.night % REGION > 5) as i32
    }
    /// A trip of so many stops. Every way through it is a different one.
    pub(crate) fn chart_trip(&mut self, land: usize, steps: usize, prize: Prize) -> Trip {
        let rng = &mut self.rng;
        let mut stops: Vec<Stop> = vec![];
        let mut goals: Vec<Goal> = GOALS.into_iter().filter(|g| !self.recent.contains(g)).collect();
        rng.shuffle(&mut goals);
        let mut goals = goals.into_iter().cycle();
        let mut last: Vec<usize> = vec![];
        for step in 0..steps {
            let end = step + 1 == steps;
            let n = if end { 1 } else { 2 + (step > 0 && rng.pick(2) == 0) as usize };
            let first = stops.len();
            let mut quiet = 0;
            for i in 0..n {
                let kind = match rng.pick(100) {
                    _ if end => Kind::Lair,
                    // Every step has a valley, and you never start with a rest.
                    _ if i + 1 == n && quiet == i => Kind::Valley,
                    k if step == 0 => if k < 75 { Kind::Valley } else { [Kind::Tale, Kind::Cache][k % 2] },
                    k if k < 40 => Kind::Valley,
                    k if k < 50 => Kind::Lair,
                    k if k < 66 => Kind::Tale,
                    k if k < 78 => Kind::Tinker,
                    k if k < 91 => Kind::Fire,
                    _ => Kind::Cache,
                };
                quiet += !kind.fight() as usize;
                stops.push(Stop { kind, step, next: vec![], goal: goals.next().unwrap(), echo: None, scene: None });
            }
            // Every stop leads somewhere, and everything can be reached.
            for (k, &p) in last.iter().enumerate() {
                let to = first + k * n / last.len();
                stops[p].next.push(to);
                if to + 1 < first + n && rng.pick(3) > 0 { stops[p].next.push(to + 1) }
            }
            for s in first..first + n {
                if !last.is_empty() && !last.iter().any(|&p| stops[p].next.contains(&s)) {
                    let p = last[(s - first) * last.len() / n];
                    stops[p].next.push(s);
                }
            }
            for &p in &last { stops[p].next.sort() }
            last = (first..first + n).collect();
        }
        if matches!(prize, Prize::Kin(_)) {
            stops.last_mut().unwrap().goal = Goal::Cage;
        }
        // One valley in three has a scene, never one you have just seen, and never more than three plain valleys in a row. The first of a winter comes sooner.
        let most = if self.scenes.iter().all(Option::is_none) { 2 } else { 3 };
        let kept = stops.len() - matches!(prize, Prize::Kin(_)) as usize;
        let mut plain = vec![self.scenes.iter().take_while(|s| s.is_none()).count(); stops.len()];
        for i in 0..stops.len() {
            let back = stops.iter().zip(&plain).filter(|(p, _)| p.next.contains(&i));
            if let Some(n) = back.map(|(p, n)| if p.scene.is_some() { 0 } else { n + p.kind.fight() as usize }).max() { plain[i] = n }
            if !stops[i].kind.fight() || plain[i] < most && rng.pick(6) > 0 { continue }
            let new: Vec<Scene> = SCENES.into_iter().filter(|&x| !self.scenes.contains(&Some(x)) && !stops.iter().any(|s| s.scene == Some(x)) && (i < kept || x.fits(stops[i].goal))).collect();
            if new.is_empty() { continue }
            let x = new[rng.pick(new.len())];
            if !x.fits(stops[i].goal) {
                let fit: Vec<Goal> = GOALS.into_iter().filter(|&g| x.fits(g)).collect();
                stops[i].goal = fit[rng.pick(fit.len())];
            }
            stops[i].scene = Some(x);
        }
        for s in stops.iter_mut().filter(|s| s.kind.fight() && s.scene.is_none()) {
            if rng.pick(4) == 0 { s.echo = self.lands[land].mood.clone() }
        }
        let first = ["Whispering", "Sunken", "Crooked", "Hungry", "Forgotten", "Singing", "Bitter", "Drowsy", "Thorny", "Nameless", "Broken", "Red", "Sleepless", "Lantern", "Moonless", "Humming"];
        let second = [["Hollow", "Thicket", "Glade", "Roots"], ["Grotto", "Springs", "Cistern", "Halls"], ["Frost", "Ice", "Mere", "Rime"], ["Brink", "Ledges", "Chasm", "Edge"]][land];
        let name = format!("The {} {}", first[rng.pick(first.len())], second[rng.pick(4)]);
        let why = match &prize {
            Prize::Item(i) => ["A trader lost it there: {}.", "Somebody buried it there: {}.", "The Tinker swears it is there: {}."][rng.pick(3)].replace("{}", &i.name),
            Prize::Amber(_) => ["Old amber hangs from the roots there.", "A cart full of amber went over the edge there."][rng.pick(2)].into(),
            Prize::Kin(h) if h.known => format!("{} sits in a cage there. It is one of yours.", h.name),
            Prize::Kin(h) => format!("{} sits in a cage there. It has a rare blood.", h.name),
            Prize::Page => self.minas().map_or("Mina's thread hangs at the entrance.".into(), |c| format!("{} can smell Mina there.", c.name)),
            Prize::Nothing => String::new(),
        };
        Trip { name, land, stops, at: None, prize, why }
    }
    /// What you did before finds you on this trip: one echo on a valley ahead that has none.
    pub(crate) fn haunt(&mut self, trip: &mut Trip) {
        let there = |t: &Trip, e: &Echo| t.stops.iter().any(|s| s.echo.as_ref() == Some(e));
        if let Some(e) = self.echoes.iter().find(|e| !there(trip, e)).cloned() { self.lay(trip, e) }
    }
    pub(crate) fn lay(&mut self, trip: &mut Trip, e: Echo) {
        let near = trip.ahead();
        let mut spots: Vec<usize> = trip.open().into_iter().filter(|&i| trip.stops[i].kind.fight() && trip.stops[i].echo.as_ref().is_none_or(|o| !self.echoes.contains(o))).collect();
        // Only somebody who knows you takes the place of a scene, and only when no plain valley is left.
        if e.who.is_none() || spots.iter().any(|&i| trip.stops[i].scene.is_none()) { spots.retain(|&i| trip.stops[i].scene.is_none()) }
        // Right away if there is a valley right ahead.
        let soon: Vec<usize> = spots.iter().copied().filter(|i| near.contains(i)).collect();
        let from = if soon.is_empty() { &spots } else { &soon };
        if !from.is_empty() {
            let i = from[self.rng.pick(from.len())];
            (trip.stops[i].echo, trip.stops[i].scene) = (Some(e), None);
        }
    }
    /// What the valley you leave behind sets in motion.
    pub(crate) fn plant(&mut self, f: &Fight, alive: &[Hunter], o: Outcome) {
        let mut all: Vec<Echo> = vec![];
        let mut add = |twist: Twist, why: String, who: Option<&Hunter>, n: usize| (0..n).for_each(|_| all.push(Echo { twist, why: why.clone(), who: who.cloned() }));
        for x in &f.finished {
            let kin = alive.iter().find_map(|k| match (k.parents, x.parents) {
                (Some((a, b)), _) if a == x.id || b == x.id => Some((k, "child")),
                (_, Some((a, b))) if a == k.id || b == k.id => Some((k, "parent")),
                (Some(p), Some(q)) if p.0 == q.0 || p.1 == q.1 => Some((k, "sibling")),
                _ => None,
            });
            if let Some((k, what)) = kin {
                add(Twist::Avenger, format!("You finished {}. {} is its {what}.", x.name, k.name), Some(k), 9);
            }
        }
        for s in f.spared.iter().filter(|s| s.body != Body::Hart && self.old.iter().all(|o| o.id != s.id)) {
            add(Twist::Friend, format!("You let {} go. It did not forget.", s.name), Some(s), 2);
        }
        if o == Outcome::Goal {
            match f.board.goal {
                Goal::Seed => add(Twist::Warren, "The Sunseed took root, and hares came.".into(), None, 3),
                Goal::Lanterns => add(Twist::Late, "Your lanterns are still burning.".into(), None, 3),
                Goal::Fire => add(Twist::Hoard, "Somebody saw your fire and left things for you.".into(), None, 3),
                Goal::Stones => add(Twist::Flood, "The stones held the water back. You broke them.".into(), None, 3),
                Goal::Flight => add(Twist::Early, "The dark is still running after you.".into(), None, 3),
                Goal::Cage => add(Twist::Hoard, "The trappers ran and left their chests.".into(), None, 3),
                Goal::Alpha => add(Twist::Fewer, "You beat their leader. One of them ran away.".into(), None, 3),
                Goal::Elder | Goal::Hart => {}
            }
        } else if f.board.goal == Goal::Fire {
            add(Twist::Early, "The fire went out.".into(), None, 4);
        }
        if f.flames.iter().any(|f| f.1 < 9) {
            add(Twist::Embers, "What you lit is still burning.".into(), None, 1);
        }
        if !all.is_empty() {
            let e = all.swap_remove(self.rng.pick(all.len()));
            self.echo(e);
        }
    }
    pub(crate) fn echo(&mut self, e: Echo) {
        // Nobody comes back twice at once.
        if let Some(w) = &e.who {
            self.echoes.retain(|o| o.who.as_ref().is_none_or(|h| h.id != w.id));
        }
        self.echoes.push(e);
        if self.echoes.len() > 5 { self.echoes.remove(0); }
    }
    /// Somebody beside the path. No two are alike.
    pub(crate) fn meet(&mut self) -> Meet {
        let (tier, fauna, power) = (self.tier(), self.fauna(), self.power());
        let mut who = wild((tier - 1).max(1), &mut self.next, &mut self.rng, &fauna);
        let rng = &mut self.rng;
        if rng.pick(2) == 0 {
            who.gift = GIFTS.into_iter().filter(|&g| g != who.body.gift()).nth(rng.pick(5));
        }
        let kind = who.body.name().to_lowercase();
        let text = [
            "A {kind} sits on something and won't move.",
            "A {kind} limps out of the dark and sniffs at your sack.",
            "A {kind} has followed you since the last valley.",
            "A {kind} drops something at your feet and waits.",
            "A {kind} guards a hole between the roots.",
            "A {kind} hums the song Mina used to ring.",
            "A {kind} is stuck in an old snare. It watches your hands.",
            "A {kind} wears a mustard-yellow thread round its neck.",
        ][rng.pick(8)].replace("A {kind}", &format!("{} {kind}", if who.body == Body::Fox { "An" } else { "A" }));
        let lines = 1 + rng.pick(2);
        let mut gains: Vec<Gain> = vec![
            Gain::Amber(12 + 6 * power),
            Gain::Xp(4 + 2 * power),
            Gain::Tool(TOOLS[rng.pick(6)]),
            Gain::Parts(who.body.gift(), 2),
            Gain::Item(Item::make(rng, power, lines, None, None)),
            Gain::Kin,
            Gain::Friend,
        ];
        rng.shuffle(&mut gains);
        let mut costs = vec![Cost::Hp(4 + 2 * power), Cost::Amber(8 + 4 * power), Cost::Part(GIFTS[rng.pick(6)]), Cost::Tool, Cost::Time];
        costs.retain(|c| self_pays(&self.hero, &self.sack, &self.home, c));
        self.rng.shuffle(&mut costs);
        let mut ways = vec![];
        while let (Some(c), Some(g), true) = (costs.pop(), gains.pop(), ways.len() < 2) {
            ways.push((c, g));
        }
        Meet { who, text, ways }
    }
    pub fn can_pay(&self, c: &Cost) -> bool {
        self_pays(&self.hero, &self.sack, &self.home, c)
    }
    /// Takes a deal, or walks on.
    pub fn choose_meet(&mut self, i: Option<usize>) {
        let Stage::Meet(m) = &self.stage else { return };
        let m = m.clone();
        if let Some((c, g)) = i.and_then(|i| m.ways.get(i)) {
            if !self.can_pay(c) { return; }
            match c {
                Cost::Hp(n) => self.hero.hp -= n,
                Cost::Amber(n) => self.pay(*n),
                Cost::Part(g) => if self.sack.parts[*g as usize] > 0 { self.sack.parts[*g as usize] -= 1 } else { self.home.parts[*g as usize] -= 1 },
                Cost::Tool => { self.hero.tools.pop(); }
                Cost::Time => self.echo(Echo { twist: Twist::Early, why: format!("You gave {} your time.", m.who.name), who: None }),
            }
            let (id, p) = (m.who.id, self.here());
            self.note(id, Deed::Path(p));
            match g.clone() {
                Gain::Amber(n) => self.sack.amber += n,
                Gain::Item(i) => self.sack.items.push(i),
                Gain::Xp(n) => self.hero.xp += n,
                Gain::Tool(t) => self.pocket(t),
                Gain::Parts(g, n) => self.sack.parts[g as usize] += n,
                Gain::Kin => {
                    self.root(vec![m.who.blood()]);
                    self.tame(id);
                    self.house(Hunter { known: true, ..m.who.clone() });
                }
                Gain::Friend => {
                    self.note(id, Deed::Helped);
                    self.echo(Echo { twist: Twist::Friend, why: format!("You helped {} on the way.", m.who.name), who: Some(Hunter { known: true, ..m.who.clone() }) });
                }
            }
            self.tree.push(m.who);
        }
        self.proceed();
    }
}
fn self_pays(hero: &Hero, sack: &Sack, home: &Home, c: &Cost) -> bool {
    match c {
        Cost::Hp(n) => hero.hp > *n,
        Cost::Amber(n) => sack.amber + home.amber >= *n,
        Cost::Part(g) => sack.parts[*g as usize] + home.parts[*g as usize] > 0,
        Cost::Tool => !hero.tools.is_empty(),
        Cost::Time => true,
    }
}
