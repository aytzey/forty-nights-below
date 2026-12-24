use crate::*;
use serde::{Deserialize, Serialize};

/// Where a piece of gear is worn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Slot {
    Hand,
    Coat,
    Charm,
}
pub const SLOTS: [Slot; 3] = [Slot::Hand, Slot::Coat, Slot::Charm];
impl Slot {
    pub fn name(self) -> &'static str {
        ["Hand", "Coat", "Charm"][self as usize]
    }
}
/// One property of a piece. Its number lies beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Line {
    Might,
    Opener,
    Punish,
    Slam,
    Reach,
    Bane(Body),
    Fang,
    Health,
    Guard,
    Skin,
    Soles,
    Feast,
    Ward(Body),
    Nurse,
    Haste,
    Lamp,
    Greed,
    Quick,
    Cradle,
}
impl Line {
    /// Its number on a piece of this power, 1 to 5.
    pub(crate) fn size(self, p: i32) -> i32 {
        match self {
            Line::Might => 1 + p / 3,
            Line::Opener => 3 + 3 * p,
            Line::Punish | Line::Slam => 1 + 2 * p,
            Line::Bane(_) | Line::Fang => 2 + p,
            Line::Health => 3 + 3 * p,
            Line::Guard => 3 + 2 * p,
            Line::Feast | Line::Ward(_) => 1 + p,
            Line::Nurse => 5 + 5 * p,
            Line::Greed => 2 + 2 * p,
            Line::Skin | Line::Reach | Line::Soles | Line::Haste | Line::Lamp | Line::Quick | Line::Cradle => 1,
        }
    }
    /// The word it gives to the name of a piece.
    fn word(self) -> &'static str {
        match self {
            Line::Might => "Strength",
            Line::Opener => "the First Blow",
            Line::Punish => "No Mercy",
            Line::Slam => "Falling Rocks",
            Line::Reach => "the Long Arm",
            Line::Bane(b) => ["the Fox Hunt", "Cracked Shells", "Torn Wings", "the Boar Hunt", "the Dry Mire", "Cold Ashes", "the Hart"][b as usize],
            Line::Fang => "the Pack",
            Line::Health => "Deep Breath",
            Line::Guard => "the Closed Door",
            Line::Skin => "Thick Skin",
            Line::Soles => "Quiet Feet",
            Line::Feast => "the Feast",
            Line::Ward(b) => ["Fox Sleep", "Still Ground", "Clear Air", "the Dodged Boar", "Dry Feet", "Doused Fire", "the Hart"][b as usize],
            Line::Nurse => "the Nursery",
            Line::Haste => "the Early Start",
            Line::Lamp => "the Long Evening",
            Line::Greed => "the Magpie",
            Line::Quick => "Restless Hands",
            Line::Cradle => "the Cradle",
        }
    }
    pub fn text(self, n: i32) -> String {
        match self {
            Line::Might => format!("+{n} damage"),
            Line::Opener => format!("+{n} damage on your first hit"),
            Line::Punish => format!("+{n} damage on open hunters"),
            Line::Slam => format!("Crashes hurt {n} more"),
            Line::Reach => "Your attack reaches 1 farther".into(),
            Line::Bane(b) => format!("+{n} damage to {}", b.plural()),
            Line::Fang => format!("Your beast hits {n} harder"),
            Line::Health => format!("+{n} max HP"),
            Line::Guard => format!("Start each valley with {n} block"),
            Line::Skin => format!("Every hit on you is {n} weaker"),
            Line::Soles => "Thorns and fire can't hurt you".into(),
            Line::Feast => format!("Heal {n} when a hunter kneels"),
            Line::Ward(b) => format!("{} hit you {n} weaker", b.plural()),
            Line::Nurse => format!("Your beast has {n} more HP"),
            Line::Haste => format!("+{n} AP on the first turn"),
            Line::Lamp => format!("The dark comes {n} turn{} later", if n > 1 { "s" } else { "" }),
            Line::Greed => format!("+{n} amber from every valley"),
            Line::Quick => format!("Learned skills rest {n} turn{} less", if n > 1 { "s" } else { "" }),
            Line::Cradle => format!("Your young are born {n} level{} higher", if n > 1 { "s" } else { "" }),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub name: String,
    pub slot: Slot,
    /// What it is made of. Two pieces of one blood lend its gift to your own attack, three to every skill.
    pub blood: Gift,
    /// 1 to 5: how deep it comes from.
    pub power: i32,
    pub lines: Vec<(Line, i32)>,
    /// Where it has been.
    #[serde(default)]
    pub past: String,
}
impl Item {
    /// A new piece with so many lines. `slot` and `blood` are drawn when they are not given.
    pub fn make(rng: &mut Dice, power: i32, lines: usize, slot: Option<Slot>, blood: Option<Gift>) -> Self {
        let slot = slot.unwrap_or_else(|| SLOTS[rng.pick(3)]);
        let blood = blood.unwrap_or_else(|| GIFTS[rng.pick(6)]);
        let power = power.clamp(1, 5);
        let mut item = Self { name: String::new(), slot, blood, power, lines: vec![], past: String::new() };
        for _ in 0..lines.max(1) {
            item.grow(rng);
        }
        let stuff = ["Foxfur", "Shell", "Mothsilk", "Boarhide", "Toadskin", "Newtscale"][blood as usize];
        let kinds = match slot {
            Slot::Hand => ["Gloves", "Claws", "Bracer"],
            Slot::Coat => ["Coat", "Cloak", "Mantle"],
            Slot::Charm => ["Charm", "Amulet", "Knot"],
        };
        item.name = format!("{stuff} {}", kinds[rng.pick(3)]);
        if lines > 1 {
            item.name += &format!(" of {}", item.lines.last().unwrap().0.word());
        }
        item
    }
    /// One more line it doesn't have yet.
    pub fn grow(&mut self, rng: &mut Dice) {
        let any = BODIES[rng.pick(6)];
        let pool: &[Line] = match self.slot {
            Slot::Hand => &[Line::Might, Line::Opener, Line::Punish, Line::Slam, Line::Reach, Line::Bane(any), Line::Fang],
            Slot::Coat => &[Line::Health, Line::Health, Line::Guard, Line::Skin, Line::Soles, Line::Feast, Line::Ward(any), Line::Nurse],
            Slot::Charm => &[Line::Haste, Line::Lamp, Line::Greed, Line::Quick, Line::Cradle, Line::Feast, Line::Nurse, Line::Fang],
        };
        let kind = |l: Line| std::mem::discriminant(&l);
        let free: Vec<Line> = pool.iter().copied().filter(|&l| self.lines.iter().all(|o| kind(o.0) != kind(l))).collect();
        if !free.is_empty() {
            let l = free[rng.pick(free.len())];
            self.lines.push((l, l.size(self.power)));
        }
    }
    /// What it is worth in amber before anybody haggles.
    pub fn worth(&self) -> i32 {
        self.lines.iter().map(|l| (10 + 5 * self.power) * if matches!(l.0, Line::Reach | Line::Skin | Line::Haste | Line::Quick | Line::Might) { 3 } else { 2 } / 2).sum()
    }
    pub fn sum(&self, line: Line) -> i32 {
        self.lines.iter().filter(|l| l.0 == line).map(|l| l.1).sum()
    }
}
/// Used up in a fight, for no action points.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tool {
    Cake,
    Salt,
    Smoke,
    Firepot,
    Bait,
    Oil,
}
pub const TOOLS: [Tool; 6] = [Tool::Cake, Tool::Salt, Tool::Smoke, Tool::Firepot, Tool::Bait, Tool::Oil];
/// Pockets for them.
pub const POCKETS: usize = 3;
/// "your Foxfur Gloves", but "Ember's Foxfur Gloves".
pub fn yours(item: &str) -> String {
    if item.contains("'s ") { item.into() } else { format!("your {item}") }
}
/// How far you can throw one.
pub const THROW: i32 = 4;
impl Tool {
    pub fn name(self) -> &'static str {
        ["Honey cake", "Moon salt", "Smoke jar", "Fire pot", "Hare bait", "Lamp oil"][self as usize]
    }
    /// The way you would say it.
    pub fn one(self) -> &'static str {
        ["a honey cake", "some moon salt", "a smoke jar", "a fire pot", "some hare bait", "some lamp oil"][self as usize]
    }
    pub fn text(self) -> &'static str {
        [
            "Heals a third of your HP.",
            "2 more AP this turn.",
            "Stuns a hunter: no blow, and it is open.",
            "Sets a hex and all around it on fire.",
            "Puts a moon-hare on a hex. Whose will it be?",
            "The dark comes 2 turns later.",
        ][self as usize]
    }
    pub fn worth(self) -> i32 {
        [12, 14, 16, 14, 12, 10][self as usize]
    }
    /// Whether it wants a hex.
    pub fn thrown(self) -> bool {
        matches!(self, Tool::Smoke | Tool::Firepot | Tool::Bait)
    }
}
/// What a finished hunter leaves: a part of its blood, by the gift's place in `GIFTS`.
pub fn part_name(g: Gift) -> &'static str {
    ["Fox fur", "Shell plate", "Moth silk", "Boar tusk", "Toad gland", "Newt scale"][g as usize]
}
pub const PART_WORTH: i32 = 8;
