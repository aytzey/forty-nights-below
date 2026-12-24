use crate::Dice;
use crate::{Item, News};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Body {
    Fox,
    Shell,
    Moth,
    Boar,
    Toad,
    Newt,
    Hart,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Gift {
    Swift,
    Shell,
    Wings,
    Tusks,
    Venom,
    Ember,
}
pub const BODIES: [Body; 6] = [Body::Fox, Body::Shell, Body::Moth, Body::Boar, Body::Toad, Body::Newt];
pub const GIFTS: [Gift; 6] = [Gift::Swift, Gift::Shell, Gift::Wings, Gift::Tusks, Gift::Venom, Gift::Ember];
/// How deep the winter is, 0 to 3: one step for every Elder night.
pub fn region(depth: i32) -> usize {
    ((depth - 1) / 2).clamp(0, 3) as usize
}
/// What makes a line: a body and what the other parent gave it. The Grove keeps one of each.
pub type Blood = (Body, Option<Gift>);
impl Body {
    pub fn gift(self) -> Gift {
        match self {
            Body::Fox => Gift::Swift,
            Body::Shell => Gift::Shell,
            Body::Moth => Gift::Wings,
            Body::Boar | Body::Hart => Gift::Tusks,
            Body::Toad => Gift::Venom,
            Body::Newt => Gift::Ember,
        }
    }
    pub fn plural(self) -> &'static str {
        ["Foxes", "Shellbacks", "Moths", "Boars", "Toads", "Newts", "The Hart"][self as usize]
    }
    pub fn name(self) -> &'static str {
        ["Ember fox", "Shellback", "Moonmoth", "Thornboar", "Mire toad", "Cinder newt", "White Hart"][self as usize]
    }
    /// What its skill does to you.
    pub fn threat(self) -> &'static str {
        [
            "Leaps over anything and rakes 3 hexes.",
            "Shakes the ground around it.",
            "It aims at you wherever you go. Hide behind a rock or a hunter.",
            "Runs down a line and pushes. Stunned if it hits nobody.",
            "Drags the first body in its line to its side.",
            "Sets a line of ground on fire.",
            "Quakes up close, charges from afar.",
        ][self as usize]
    }
}
impl Gift {
    pub fn name(self) -> &'static str {
        ["Swift", "Shell", "Wings", "Tusks", "Venom", "Ember"][self as usize]
    }
    pub fn text(self) -> &'static str {
        [
            "Moves 2 hexes farther.",
            "Takes 2 less from every hit.",
            "Flies over rock, water and thorns, never slides or drowns.",
            "Hits push 1 hex and hurt 2 more.",
            "Hits poison: 2 HP a turn, 2 turns.",
            "Hits leave the ground burning.",
        ][self as usize]
    }
    /// What it does for a skill of yours.
    pub fn graft(self) -> &'static str {
        ["First use each turn costs 1 AP less.", "Blocks 3.", "Reaches 2 hexes farther.", "2 more damage, pushes 1 more.", "Poisons.", "Sets the ground on fire."][self as usize]
    }
}

/// Level at which a hunter learns its skill, and at which it is old.
pub const GROWN: i32 = 4;
pub const ELDER: i32 = 14;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hunter {
    pub id: u32,
    pub name: String,
    pub body: Body,
    pub gift: Option<Gift>,
    /// Elders and the White Hart wear two.
    #[serde(default)]
    pub second: Option<Gift>,
    pub level: i32,
    /// The parent that hurt you more comes first.
    pub parents: Option<(u32, u32)>,
    /// You have met it before and let it live.
    #[serde(default)]
    pub known: bool,
    /// The night it brought you down.
    #[serde(default)]
    pub felled: i32,
    /// HP it has taken from you in this valley.
    pub glory: i32,
    /// Ages it owes to the hares it ate.
    #[serde(default)]
    pub fed: u8,
    /// Something of yours that it took.
    #[serde(default)]
    pub loot: Option<Box<Item>>,
}
impl Hunter {
    /// 0 young, 1 grown, 2 old.
    pub fn stage(&self) -> usize {
        ((self.level >= GROWN) as usize + (self.level >= ELDER) as usize + self.fed as usize).min(2)
    }
    pub fn has(&self, g: Gift) -> bool {
        self.gift == Some(g) || self.second == Some(g)
    }
    fn base(&self) -> (i32, i32, i32, i32) {
        // hp, attack, speed, range
        match self.body {
            Body::Fox => (14, 5, 5, 1),
            Body::Shell => (25, 5, 3, 1),
            Body::Moth => (11, 4, 4, 4),
            Body::Boar => (20, 6, 4, 1),
            Body::Toad => (18, 5, 3, 1),
            Body::Newt => (17, 5, 4, 1),
            Body::Hart => (41, 7, 4, 1),
        }
    }
    pub fn max_hp(&self) -> i32 {
        self.base().0 * (100 + 55 * (self.level - 1)) / 100
    }
    pub fn attack(&self) -> i32 {
        self.base().1 + (self.level - 1) * 6 / 5 + 2 * self.has(Gift::Tusks) as i32
    }
    pub fn speed(&self) -> i32 {
        self.base().2 + 2 * self.has(Gift::Swift) as i32
    }
    pub fn range(&self) -> i32 {
        self.base().3
    }
    pub fn armor(&self) -> i32 {
        2 * self.has(Gift::Shell) as i32
    }
    pub fn blood(&self) -> Blood {
        (self.body, self.gift)
    }
    /// Blood you once let live.
    pub fn family(&self) -> bool {
        self.known || self.parents.is_some()
    }
    /// What finishing it teaches you. Family is worth double, revenge 4 more.
    pub fn xp(&self) -> i32 {
        (self.stage() as i32 + 5) * if self.family() { 2 } else { 1 } + 4 * (self.felled > 0) as i32
    }
    /// Its level after a night at danger `tier`.
    pub fn grown(&self, tier: i32) -> i32 {
        self.level.max(tier)
    }
    pub fn flies(&self) -> bool {
        self.body == Body::Moth || self.has(Gift::Wings)
    }
}

const NAMES: [&str; 60] = [
    "Pip", "Bramble", "Soot", "Honey", "Wisp", "Brindle", "Oat", "Vesper", "Reed", "Tansy", "Flint", "Moss", "Juniper", "Ash", "Pebble",
    "Dusk", "Fern", "Bean", "Thistle", "Rook", "Clover", "Ember", "Hush", "Sorrel", "Beetle", "Dawn", "Nettle", "Briar", "Marrow", "Tuck",
    "Hazel", "Grit", "Willow", "Smoke", "Plum", "Burr", "Lark", "Gale", "Rust", "Ivy", "Onyx", "Peat", "Sedge", "Quill", "Tarn", "Umber",
    "Vetch", "Wren", "Yarrow", "Zinnia", "Cinder", "Drift", "Elm", "Frost", "Gorse", "Heath", "Inky", "Jute", "Kelp", "Loam",
];
pub fn name(id: u32) -> String {
    let n = NAMES[id as usize % NAMES.len()];
    match id as usize / NAMES.len() {
        0 => n.into(),
        k => format!("{n} {}", ["II", "III", "IV", "V"][(k - 1).min(3)]),
    }
}

/// How many hunters a valley can feed.
pub fn room(depth: i32) -> usize {
    [3, 4, 5, 5, 5, 6, 6, 6][(depth - 1).clamp(0, 7) as usize]
}

/// The night between two valleys.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Dusk {
    pub finished: Vec<Hunter>,
    /// Before and after.
    pub grown: Vec<(Hunter, Hunter)>,
    /// Those you spared: each of them can be the first parent.
    pub mothers: Vec<u32>,
    /// Somebody from the wild who passes by, and only stays if chosen.
    pub stranger: Option<Hunter>,
    pub born: Vec<Hunter>,
    pub left: Vec<Hunter>,
    pub pack: Vec<Hunter>,
    pub mine: Option<(Hunter, Hunter)>,
    pub freed: Option<Hunter>,
    pub news: Vec<News>,
    pub fell: bool,
}
/// The child of two hunters: the first gives its body and its own gift, the second its blood.
pub fn child(a: &Hunter, b: &Hunter, id: u32) -> Hunter {
    let own = a.body.gift();
    // The other parent passes on its body's gift, or one it wears if the child already has that body.
    let new = [Some(b.body.gift()), b.gift, b.second].into_iter().flatten().find(|&g| g != own && Some(g) != a.gift).or(a.second);
    let (gift, second) = match (new, a.gift) {
        (None, g) => (g, None),
        (n, g) => (n, g.filter(|&g| Some(g) != n)),
    };
    Hunter { id, name: name(id), body: a.body, gift, second, level: a.level.min(b.level), parents: Some((a.id, b.id)), known: false, felled: 0, glory: 0, fed: 0, loot: None }
}
pub fn wild(tier: i32, next: &mut u32, rng: &mut Dice, bodies: &[Body]) -> Hunter {
    let id = *next;
    *next += 1;
    Hunter { id, name: name(id), body: bodies[rng.pick(bodies.len())], gift: None, second: None, level: tier, parents: None, known: false, felled: 0, glory: 0, fed: 0, loot: None }
}


