use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Class {
    Lal,
    Boran,
    Saye,
}
pub const CLASSES: [Class; 3] = [Class::Lal, Class::Boran, Class::Saye];
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Skill {
    Shoot,
    Tumble,
    Hammer,
    Heave,
    Moonfire,
    Switch,
    Pounce,
    Quake,
    Dust,
    Charge,
    Tongue,
    Blaze,
}
/// A skill of the bar with everything your gear and your beast lend it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Known {
    pub skill: Skill,
    pub gifts: [Option<Gift>; 2],
}
impl Known {
    pub fn plain(skill: Skill) -> Self {
        Self { skill, gifts: [None; 2] }
    }
    pub fn has(&self, g: Gift) -> bool {
        self.gifts.contains(&Some(g))
    }
    pub fn range(&self) -> i32 {
        self.skill.range() + if !self.has(Gift::Wings) { 0 } else if self.skill == Skill::Quake { 1 } else { 2 }
    }
    pub fn damage(&self) -> i32 {
        self.skill.damage() + (self.has(Gift::Tusks) && self.skill.damage() > 0) as i32
    }
    pub fn push(&self) -> i32 {
        self.skill.push()
    }
    /// The way it hurts.
    pub fn way(&self) -> Way {
        match self.skill {
            Skill::Shoot => Way::Shot,
            Skill::Moonfire | Skill::Blaze => Way::Fire,
            _ => Way::Strike,
        }
    }
}
/// Two for every trait, in the order of `GIFTS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Boon {
    Stride, SecondWind,
    Bulwark, Landslide,
    Daze, Sleepwalk,
    Domino, Goad,
    Rot, Plague,
    Wildfire, Pyre,
}
pub const BOONS: [Boon; 12] = [
    Boon::Stride, Boon::SecondWind, Boon::Bulwark, Boon::Landslide, Boon::Daze, Boon::Sleepwalk,
    Boon::Domino, Boon::Goad, Boon::Rot, Boon::Plague, Boon::Wildfire, Boon::Pyre,
];
impl Boon {
    pub fn blood(self) -> Gift {
        GIFTS[self as usize / 2]
    }
    pub fn name(self) -> &'static str {
        ["Stride", "Second Wind", "Bulwark", "Landslide", "Daze", "Sleepwalk", "Domino", "Goad", "Rot", "Plague", "Wildfire", "Pyre"][self as usize]
    }
    pub fn text(self) -> &'static str {
        [
            "After your attack your next 2 steps are free.",
            "A kill makes all your skills ready again.",
            "End a turn without walking: block 5.",
            "Your attack adds all your block and spends it.",
            "A slam stuns everyone in it.",
            "1 AP for every beast you stun.",
            "A push runs on through everyone in the row.",
            "A beast you move strikes at once.",
            "Your attack poisons.",
            "Whoever dies poisons everyone beside it.",
            "Fire leaps to beasts beside it.",
            "A beast that dies lights the ground around it.",
        ][self as usize]
    }
}
/// Only Elders leave these. Each one gives and takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Relic {
    Tooth, Acorn, Thread, Mirror, Horn, Dial,
}
pub const RELICS: [Relic; 6] = [Relic::Tooth, Relic::Acorn, Relic::Thread, Relic::Mirror, Relic::Horn, Relic::Dial];
impl Relic {
    pub fn name(self) -> &'static str {
        ["Stag Tooth", "Iron Acorn", "Silver Thread", "Star Mirror", "Hunting Horn", "Moon Dial"][self as usize]
    }
    /// What it gives and what it takes.
    pub fn text(self) -> (&'static str, &'static str) {
        [
            ("Room for a third learned skill.", "Learned skills rest a turn longer."),
            ("Every blow on you hurts 1 less.", "A night at home heals nothing."),
            ("Once a hunt you rise with 5 HP.", "2 less max HP."),
            ("Your skills do double damage.", "Half your max HP."),
            ("Two beasts walk with you.", "The others bring you nothing."),
            ("1 more AP every turn.", "The dark comes a turn sooner."),
        ][self as usize]
    }
}
impl Skill {
    pub fn cost(self) -> i32 {
        match self {
            Skill::Hammer | Skill::Tumble | Skill::Heave | Skill::Switch | Skill::Dust | Skill::Tongue => 1,
            _ => 2,
        }
    }
    /// Turns until it can be used again. 0 means as often as AP allows.
    pub fn rest(self) -> i32 {
        match self {
            Skill::Shoot | Skill::Hammer | Skill::Moonfire => 0,
            Skill::Quake | Skill::Dust => 3,
            Skill::Switch => crate::lab("srest", 1),
            Skill::Heave => crate::lab("vrest", 1),
            _ => 2,
        }
    }
    pub fn range(self) -> i32 {
        match self {
            Skill::Hammer | Skill::Heave => 1,
            Skill::Tumble | Skill::Quake => 2,
            Skill::Blaze => 3,
            Skill::Shoot => crate::lab("far", 4), Skill::Tongue | Skill::Charge => 5,
            _ => 4,
        }
    }
    /// Zero when the skill deals none.
    pub fn damage(self) -> i32 {
        match self {
            Skill::Pounce | Skill::Charge => 3,
            Skill::Shoot | Skill::Hammer | Skill::Moonfire | Skill::Quake | Skill::Blaze | Skill::Tongue => 2,
            _ => 0,
        }
    }
    /// Hexes it pushes whoever it hits. Moonfire: whoever stands beside.
    pub fn push(self) -> i32 {
        match self {
            Skill::Shoot | Skill::Quake => 1,
            Skill::Charge | Skill::Moonfire => 2,
            Skill::Hammer => COLS,
            _ => 0,
        }
    }
    pub fn name(self) -> &'static str {
        ["Shoot", "Tumble", "Hammer", "Heave", "Moonfire", "Switch", "Pounce", "Quake", "Dust", "Charge", "Tongue", "Blaze"][self as usize]
    }
    pub fn text(self) -> &'static str {
        [
            "Pushes 1 hex.",
            "Leap 2 hexes, over anyone.",
            "Knocks it back until something stops it.",
            "Throw a neighbour over your shoulder. It lands with a slam.",
            "Burns whoever is beside the target for 1, and throws them 2 hexes.",
            "Trade places with a beast. It lands with a slam.",
            "Leap over a beast and strike it.",
            "Hits and pushes everyone within 2 hexes.",
            "Stuns a beast: it loses its blow.",
            "Rush a straight line and push 2 hexes.",
            "Drag a beast to your side.",
            "Set a line of 3 hexes on fire for 2 turns.",
        ][self as usize]
    }
}
impl Class {
    pub fn kit(self) -> [Skill; 2] {
        match self {
            Class::Lal => [Skill::Shoot, Skill::Tumble],
            Class::Boran => [Skill::Hammer, Skill::Heave],
            Class::Saye => [Skill::Moonfire, Skill::Switch],
        }
    }
    pub fn name(self) -> &'static str {
        ["Lal", "Boran", "Saye"][self as usize]
    }
    pub fn hp(self) -> i32 {
        [lab("lal", 10), lab("boran", 18), lab("saye", 16)][self as usize]
    }
}
/// What a new level offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Card {
    Boon(Boon),
    /// The skill of a body you have killed.
    Skill(Skill),
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hero {
    pub class: Class,
    pub level: i32,
    pub xp: i32,
    pub hp: i32,
    pub max_hp: i32,
    pub ap: i32,
    pub boons: Vec<Boon>,
    pub relics: Vec<Relic>,
    /// Up to two skills learned from beasts, three with the Tooth.
    pub learned: Vec<Skill>,
    /// Hand, coat and charm.
    pub worn: [Option<Item>; 3],
    pub tools: Vec<Tool>,
}
impl Hero {
    pub fn new(class: Class) -> Self {
        let hp = class.hp();
        Self { class, level: 1, xp: 0, hp, max_hp: hp, ap: 3, boons: vec![], relics: vec![], learned: vec![], worn: [None; 3], tools: vec![Tool::Cake] }
    }
    pub fn has(&self, r: Relic) -> bool {
        self.relics.contains(&r)
    }
    pub fn boon(&self, b: Boon) -> bool {
        self.boons.contains(&b)
    }
    /// Whether your coat gives you this trait.
    pub fn wears(&self, g: Gift) -> bool {
        self.worn[Slot::Coat as usize].is_some_and(|i| i.gift == g)
    }
    pub fn slots(&self) -> usize {
        2 + self.has(Relic::Tooth) as usize
    }
    /// Turns a skill rests after use.
    pub fn rest(&self, s: Skill) -> i32 {
        s.rest() + (self.learned.contains(&s) && self.has(Relic::Tooth)) as i32
    }
    /// XP that the next level costs.
    pub fn need(&self) -> i32 {
        lab("xp", 6) + 3 * self.level
    }
    /// The bar: your attack, your own skill, the learned ones. The beast at your side lends your attack its trait.
    pub fn skills(&self, beast: Option<Gift>) -> Vec<Known> {
        let worn = |s: Slot| self.worn[s as usize].map(|i| i.gift);
        self.class.kit().into_iter().chain(self.learned.iter().copied()).enumerate().map(|(i, skill)| Known {
            skill,
            gifts: if i == 0 { [worn(Slot::Hand), beast.filter(|&b| Some(b) != worn(Slot::Hand))] } else { [worn(Slot::Charm), None] },
        }).collect()
    }
    pub fn grow(&mut self) {
        self.xp -= self.need();
        self.level += 1;
        self.max_hp += 1;
        self.hp = (self.hp + 2).min(self.max_hp);
    }
    /// Takes a card. A skill without a free place goes into `slot`.
    pub fn take(&mut self, c: Card, slot: usize) {
        match c {
            Card::Boon(b) => self.boons.push(b),
            Card::Skill(s) if self.learned.len() < self.slots() => self.learned.push(s),
            Card::Skill(s) => { let n = self.learned.len() - 1; self.learned[slot.min(n)] = s }
        }
    }
    pub fn wear(&mut self, r: Relic) {
        match r {
            Relic::Dial => self.ap += 1,
            Relic::Mirror => self.max_hp /= 2,
            Relic::Thread => self.max_hp -= 2,
            _ => {}
        }
        self.hp = self.hp.min(self.max_hp);
        self.relics.push(r);
    }
}
