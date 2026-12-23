use crate::{Blood, Gift, Item, Line, Tool, GIFTS};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Class {
    Lal,
    Boran,
    Saye,
}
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
/// A skill of the bar. A gift comes along when the hunter you spared wore one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Known {
    pub skill: Skill,
    pub rank: u8,
    pub gift: Option<Gift>,
    pub second: Option<Gift>,
    /// What your gear lends it: a gift, and hexes.
    #[serde(default)]
    pub lent: Option<Gift>,
    #[serde(default)]
    pub reach: i32,
}
impl Known {
    pub fn plain(skill: Skill, rank: u8) -> Self {
        Self { skill, rank, gift: None, second: None, lent: None, reach: 0 }
    }
    pub fn has(&self, g: Gift) -> bool {
        self.gift == Some(g) || self.second == Some(g) || self.lent == Some(g)
    }
    pub fn gifts(&self) -> usize {
        self.gift.iter().chain(&self.second).count()
    }
    pub fn range(&self) -> i32 {
        self.skill.range() + self.reach + if !self.has(Gift::Wings) { 0 } else if self.skill == Skill::Quake { 1 } else { 2 }
    }
    pub fn damage(&self) -> i32 {
        self.skill.damage(self.rank) + 2 * self.has(Gift::Tusks) as i32
    }
}
/// Three for every blood, in the order of `GIFTS`; the third is the keystone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Boon {
    Stride, Feint, SecondWind,
    Bulwark, ThornHide, Landslide,
    Daze, Nightmare, Sleepwalk,
    Avalanche, Domino, Goad,
    Rot, Plague, Fever,
    Cinder, Wildfire, Pyre,
}
pub const BOONS: [Boon; 18] = [
    Boon::Stride, Boon::Feint, Boon::SecondWind, Boon::Bulwark, Boon::ThornHide, Boon::Landslide, Boon::Daze, Boon::Nightmare, Boon::Sleepwalk,
    Boon::Avalanche, Boon::Domino, Boon::Goad, Boon::Rot, Boon::Plague, Boon::Fever, Boon::Cinder, Boon::Wildfire, Boon::Pyre,
];
impl Boon {
    pub fn blood(self) -> Gift {
        GIFTS[self as usize / 3]
    }
    /// The first of a blood; the other two come after it.
    pub fn door(self) -> bool {
        self as usize % 3 == 0
    }
    pub fn name(self) -> &'static str {
        [
            "Stride", "Feint", "Second Wind", "Bulwark", "Thorn Hide", "Landslide", "Daze", "Nightmare", "Sleepwalk",
            "Avalanche", "Domino", "Goad", "Rot", "Plague", "Fever", "Cinder Trail", "Wildfire", "Pyre",
        ][self as usize]
    }
    pub fn text(self) -> &'static str {
        [
            "After your attack your next step is free, once a turn.",
            "The first hunter each turn that hits nobody is stunned.",
            "When a hunter kneels, gain 2 AP and all skills are ready.",
            "End a turn without walking: block 6.",
            "What you block, its hunter takes.",
            "Your attack adds all your block and spends it.",
            "A crash stuns everyone in it.",
            "Hits on open hunters count triple.",
            "Gain 1 AP for every hunter you stun.",
            "Crashes hurt twice as much.",
            "A push runs on through everyone in the row.",
            "Once a turn, a hunter you move strikes at once.",
            "Your attack poisons: 2 a turn, it adds up and stays.",
            "When a hunter kneels, its poison jumps to those near it.",
            "Poisoned hunters go for whoever is closest.",
            "Fire can't hurt you, and your steps burn behind you.",
            "Fire leaps to hunters beside it.",
            "A kneeling hunter lights the ground around it.",
        ][self as usize]
    }
}
/// Only Elders leave these. Each one gives and takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Relic {
    Thorns, Tooth, Acorn, Thread, Honey, Mirror, Horn, Dial,
}
pub const RELICS: [Relic; 8] = [
    Relic::Thorns, Relic::Tooth, Relic::Acorn, Relic::Thread, Relic::Honey, Relic::Mirror, Relic::Horn, Relic::Dial,
];
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum News {
    Blood(Blood),
    Got(Relic),
    Learned(Known),
}
impl Relic {
    pub fn name(self) -> &'static str {
        ["Thorn Coat", "Stag Tooth", "Iron Acorn", "Silver Thread", "Honey Jar", "Star Mirror", "Hunting Horn", "Moon Dial"][self as usize]
    }
    /// What it gives and what it takes.
    pub fn text(self) -> (&'static str, &'static str) {
        [
            ("Whoever hits you takes the same.", "You can't block."),
            ("Room for a third learned skill.", "Skills rest a turn longer."),
            ("Hits on you are 3 weaker and never move you.", "Goals no longer heal you."),
            ("Once a valley you rise with a third of your HP.", "Falls cost twice the nights."),
            ("Sparing pays XP like finishing.", "The spared return a level higher."),
            ("You deal double damage.", "Half your max HP."),
            ("Two beasts walk with you.", "You lose your own attack."),
            ("1 more AP every turn.", "The dark comes 2 turns sooner."),
        ][self as usize]
    }
}
impl Skill {
    pub fn cost(self) -> i32 {
        match self {
            Skill::Tumble | Skill::Heave | Skill::Switch | Skill::Dust | Skill::Tongue => 1,
            _ => 2,
        }
    }
    /// Turns until it can be used again. 0 means as often as AP allows.
    pub fn rest(self) -> i32 {
        match self {
            Skill::Shoot | Skill::Hammer | Skill::Moonfire => 0,
            Skill::Quake | Skill::Dust => 3,
            _ => 2,
        }
    }
    pub fn range(self) -> i32 {
        match self {
            Skill::Shoot => 5,
            Skill::Tumble | Skill::Quake => 2,
            Skill::Hammer | Skill::Heave => 1,
            Skill::Tongue | Skill::Charge => 5,
            Skill::Blaze => 3,
            _ => 4,
        }
    }
    /// Base damage at ranks I to III. Zero when the skill deals none.
    pub fn damage(self, rank: u8) -> i32 {
        let r = rank.clamp(1, 3) as usize - 1;
        match self {
            Skill::Shoot => 3,
            Skill::Hammer => 4,
            Skill::Moonfire => 3,
            Skill::Pounce | Skill::Charge => [4, 6, 8][r],
            Skill::Quake | Skill::Blaze => [3, 4, 6][r],
            Skill::Tongue => [2, 3, 5][r],
            Skill::Dust => 0,
            _ => 0,
        }
    }
    pub fn name(self) -> &'static str {
        ["Shoot", "Tumble", "Hammer", "Heave", "Moonfire", "Switch", "Pounce", "Quake", "Dust", "Charge", "Tongue", "Blaze"][self as usize]
    }
    pub fn text(self) -> &'static str {
        [
            "Pushes the hunter 1 hex away.",
            "Leap 2 hexes, over anyone.",
            "Pushes the hunter 2 hexes away.",
            "Throw a neighbour over your shoulder. It lands open.",
            "Burns everyone beside the target for half.",
            "Trade places with a hunter.",
            "Leap over a hunter and strike it.",
            "Hits and pushes everyone within 2 hexes.",
            "Stuns a hunter: no blow, and it is open.",
            "Rush a straight line and push 2 hexes.",
            "Drag a hunter to your side.",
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
        [32, 48, 32][self as usize]
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hero {
    pub class: Class,
    pub level: i32,
    pub xp: i32,
    pub hp: i32,
    pub max_hp: i32,
    pub might: i32,
    pub ap: i32,
    pub boons: Vec<Boon>,
    pub relics: Vec<Relic>,
    /// Up to two skills learned from spared hunters, with their rank.
    pub learned: Vec<Known>,
    /// The first Elder is behind you: room for a second learned skill.
    #[serde(default)]
    pub wide: bool,
    /// Hand, coat and charm.
    #[serde(default)]
    pub worn: [Option<Item>; 3],
    #[serde(default)]
    pub tools: Vec<Tool>,
}
impl Hero {
    pub fn new(class: Class) -> Self {
        let hp = class.hp();
        Self { class, level: 1, xp: 0, hp, max_hp: hp, might: 0, ap: 4, boons: vec![], relics: vec![], learned: vec![], wide: false, worn: [None, None, None], tools: vec![] }
    }
    pub fn has(&self, r: Relic) -> bool {
        self.relics.contains(&r)
    }
    pub fn boon(&self, b: Boon) -> bool {
        self.boons.contains(&b)
    }
    pub fn slots(&self) -> usize {
        1 + self.wide as usize + self.has(Relic::Tooth) as usize
    }
    /// Turns a skill rests after use.
    pub fn rest(&self, k: Known) -> i32 {
        let own = self.class.kit().contains(&k.skill);
        (k.skill.rest() + (k.skill.rest() > 0 && self.has(Relic::Tooth)) as i32 - if own { 0 } else { self.sum(Line::Quick) }).max((k.skill.rest() > 0) as i32)
    }
    /// XP that the next level costs.
    pub fn need(&self) -> i32 {
        [3, 4, 6, 11, 19, 30, 44, 61, 81, 104, 130, 160][(self.level as usize - 1).min(11)]
    }
    /// Skills grow with you.
    pub fn rank(&self) -> u8 {
        1 + (self.level >= 4) as u8 + (self.level >= 7) as u8
    }
    pub fn skills(&self) -> Vec<Known> {
        let mut all: Vec<Known> = self.class.kit().into_iter().map(|s| Known::plain(s, 1)).chain(self.learned.iter().map(|k| Known { rank: self.rank(), ..*k })).collect();
        all[0].reach = self.sum(Line::Reach);
        if let Some((g, n)) = self.set() {
            all.iter_mut().take(if n > 2 { 9 } else { 1 }).for_each(|k| k.lent = Some(g));
        }
        all
    }
    /// All your gear gives of one line.
    pub fn sum(&self, line: Line) -> i32 {
        self.worn.iter().flatten().map(|i| i.sum(line)).sum()
    }
    /// The blood you wear at least two pieces of, and how many.
    pub fn set(&self) -> Option<(Gift, usize)> {
        GIFTS.into_iter().map(|g| (g, self.worn.iter().flatten().filter(|i| i.blood == g).count())).find(|s| s.1 > 1)
    }
    /// Puts a piece on and hands back the one that was there.
    pub fn dress(&mut self, i: Item) -> Option<Item> {
        let old = self.strip(i.slot as usize);
        let n = i.sum(Line::Health);
        (self.max_hp, self.hp) = (self.max_hp + n, self.hp + n);
        let slot = i.slot as usize;
        self.worn[slot] = Some(i);
        old
    }
    pub fn strip(&mut self, slot: usize) -> Option<Item> {
        let old = self.worn.get_mut(slot)?.take()?;
        self.max_hp -= old.sum(Line::Health);
        self.hp = self.hp.min(self.max_hp);
        Some(old)
    }
    pub fn grow(&mut self) {
        self.level += 1;
        let up = if self.has(Relic::Mirror) { 2 } else { 4 };
        self.max_hp += up;
        self.hp += up;
        self.might += 1;
    }
    pub fn take(&mut self, b: Boon) {
        self.boons.push(b);
    }
    pub fn wear(&mut self, r: Relic) {
        match r {
            Relic::Dial => self.ap += 1,
            Relic::Mirror => {
                self.max_hp /= 2;
                self.hp = self.hp.min(self.max_hp)
            }
            _ => {}
        }
        self.relics.push(r);
    }
}
