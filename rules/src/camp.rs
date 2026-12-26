//! Home: gear from what they have become, a market, and whoever is yours.
use crate::*;
use serde::{Deserialize, Serialize};

/// Beds, the ones at your side not counted.
pub const BEDS: usize = 4;

/// Something for sale, or a prize.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Good {
    Item(Item),
    Part(Gift, i32),
    Tool(Tool),
    Amber(i32),
}
impl Good {
    pub fn worth(self) -> i32 {
        match self {
            Good::Item(_) => ITEM_WORTH,
            Good::Part(_, n) => 5 * PART_WORTH * n,
            Good::Tool(t) => t.worth(),
            Good::Amber(n) => n,
        }
    }
    pub fn name(self) -> String {
        match self {
            Good::Item(i) => i.name(),
            Good::Part(g, 1) => g.part().into(),
            Good::Part(g, n) => format!("{n} {}s", g.part()),
            Good::Tool(t) => t.name().into(),
            Good::Amber(n) => format!("{n} amber"),
        }
    }
    pub fn text(self) -> String {
        match self {
            Good::Item(i) => i.text(),
            Good::Part(g, _) => format!("{PIECE} make a piece of {}.", g.name()),
            Good::Tool(t) => t.text().into(),
            Good::Amber(_) => "Tamsin takes it.".into(),
        }
    }
}
/// What somebody at home did while you were away.
pub type Chore = (Hunter, Good);
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Camp {
    pub amber: i32,
    /// Parts by the place of their trait in `GIFTS`.
    pub parts: [i32; 6],
    /// Pieces you don't wear.
    pub bag: Vec<Item>,
    /// Whoever sleeps here.
    pub den: Vec<Hunter>,
    /// Whoever of them came home limping tonight.
    #[serde(default)]
    pub lame: Vec<u32>,
    /// What Tamsin has tonight. `None` is sold.
    pub shelf: Vec<Option<Good>>,
    /// What your beasts brought since you last looked.
    pub chores: Vec<Chore>,
}
impl Camp {
    pub fn has(&self, i: Item) -> bool {
        self.bag.contains(&i)
    }
}

impl Run {
    /// Everything of yours, worn or not.
    pub fn owns(&self, i: Item) -> bool {
        self.camp.has(i) || self.hero.worn.contains(&Some(i))
    }
    pub fn forges(&self, i: Item) -> bool {
        self.at_home() && !self.owns(i) && self.camp.parts[i.gift as usize] >= PIECE
    }
    /// Three parts of a kind make a piece, and you put it on.
    pub fn forge(&mut self, i: Item) -> bool {
        if !self.forges(i) { return false }
        self.camp.parts[i.gift as usize] -= PIECE;
        self.camp.bag.push(i);
        self.dress(i)
    }
    /// Puts a piece from the bag on.
    pub fn dress(&mut self, i: Item) -> bool {
        let Some(k) = self.camp.bag.iter().position(|&b| b == i).filter(|_| self.at_home()) else { return false };
        self.camp.bag.remove(k);
        let old = self.hero.worn[i.slot as usize].replace(i);
        self.camp.bag.extend(old);
        true
    }
    pub(crate) fn gain(&mut self, g: Good) {
        match g {
            Good::Item(i) if self.owns(i) => self.camp.amber += PIECE * PART_WORTH,
            Good::Item(i) => self.camp.bag.push(i),
            Good::Part(g, n) => self.camp.parts[g as usize] += n,
            Good::Tool(t) if self.hero.tools.len() < POCKETS => self.hero.tools.push(t),
            Good::Tool(t) => self.camp.amber += t.worth() / 2,
            Good::Amber(n) => self.camp.amber += n,
        }
    }
    /// Whether you can buy what lies there: the amber, and a pocket for it.
    pub fn buys(&self, k: usize) -> bool {
        self.at_home() && self.camp.shelf.get(k).copied().flatten().is_some_and(|g| g.worth() <= self.camp.amber && (!matches!(g, Good::Tool(_)) || self.hero.tools.len() < POCKETS))
    }
    pub fn buy(&mut self, k: usize) -> bool {
        if !self.buys(k) { return false }
        let g = self.camp.shelf[k].take().unwrap();
        self.camp.amber -= g.worth();
        self.gain(g);
        true
    }
    pub fn sell_part(&mut self, g: Gift) -> bool {
        if !self.at_home() || self.camp.parts[g as usize] < 1 { return false }
        self.camp.parts[g as usize] -= 1;
        self.camp.amber += PART_WORTH;
        true
    }
    pub fn sell_item(&mut self, i: Item) -> bool {
        let Some(k) = self.camp.bag.iter().position(|&b| b == i).filter(|_| self.at_home()) else { return false };
        self.camp.bag.remove(k);
        self.camp.amber += PIECE * PART_WORTH;
        true
    }
    /// How many beasts may walk with you.
    pub fn leads(&self) -> usize {
        1 + self.hero.has(Relic::Horn) as usize
    }
    /// Takes somebody from the den along. Whoever has walked with you longest stays home for it.
    pub fn take_along(&mut self, id: u32) -> bool {
        let Some(k) = self.camp.den.iter().position(|h| h.id == id).filter(|_| self.at_home()) else { return false };
        let h = self.camp.den.remove(k);
        if self.beasts.len() >= self.leads() {
            let old = self.beasts.remove(0);
            if old.1 { self.camp.lame.push(old.0.id) }
            self.camp.den.push(old.0);
        }
        self.beasts.push((h, self.camp.lame.contains(&id)));
        true
    }
    /// Somebody new is yours: at your side if there is room, else in the den. When all beds are taken, whoever slept here longest goes back to the wood.
    pub(crate) fn adopt(&mut self, h: Hunter) -> Option<Hunter> {
        if self.beasts.len() < self.leads() {
            self.beasts.push((h, false));
            return None;
        }
        self.camp.den.push(h);
        (self.camp.den.len() > BEDS).then(|| self.camp.den.remove(0))
    }
    /// What Tamsin puts out tonight.
    pub(crate) fn stock(&mut self) {
        let mut tools = TOOLS.to_vec();
        self.rng.shuffle(&mut tools);
        let mut items: Vec<Item> = Item::all().filter(|&i| !self.owns(i)).collect();
        self.rng.shuffle(&mut items);
        let part = GIFTS[self.rng.pick(6)];
        self.camp.shelf = tools.into_iter().map(Good::Tool).chain([Good::Part(part, 1)]).chain(items.into_iter().take(2).map(Good::Item)).map(Some).collect();
    }
    /// Whoever stayed home was not idle.
    pub(crate) fn chores(&mut self) {
        if self.hero.has(Relic::Horn) { return self.camp.chores.clear() }
        let done: Vec<Chore> = self.camp.den.iter().map(|h| (h.clone(), if self.rng.pick(3) == 0 { Good::Part(h.part(), 1) } else { Good::Amber(2 + h.stage() as i32) })).collect();
        for (_, g) in &done { self.gain(*g) }
        self.camp.chores = done;
    }
}
