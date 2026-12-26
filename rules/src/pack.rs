//! The wood: who lives in it, how they die, and what their children are born with.
use crate::*;
use serde::{Deserialize, Serialize};

/// The body decides what a hunter does, and the first of its traits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Body {
    Fox,
    Shell,
    Moth,
    Boar,
    Toad,
    Newt,
    Hart,
}
/// A trait. The same six on a hunter, on your attack and on you.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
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

/// How a hunter loses HP. The last one decides what the wood learns from its death.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Way {
    /// From afar.
    Shot,
    /// Up close.
    Strike,
    /// Pushed into something, or off the edge.
    Slam,
    Fire,
    /// By another beast, yours or theirs.
    Kin,
    Venom,
}
pub const WAYS: [Way; 6] = [Way::Shot, Way::Strike, Way::Slam, Way::Fire, Way::Kin, Way::Venom];
impl Way {
    /// What a child of that death is born with.
    pub fn gift(self) -> Gift {
        [Gift::Swift, Gift::Tusks, Gift::Shell, Gift::Ember, Gift::Wings, Gift::Venom][self as usize]
    }
    pub fn name(self) -> &'static str {
        ["Shot", "Strike", "Slam", "Fire", "Kin", "Venom"][self as usize]
    }
    /// How somebody died of it.
    pub fn told(self) -> &'static str {
        ["was shot from afar", "was struck down up close", "was slammed", "was burnt", "was killed by another beast", "was poisoned"][self as usize]
    }
}
impl Gift {
    pub fn name(self) -> &'static str {
        ["Swift", "Shell", "Wings", "Tusks", "Venom", "Ember"][self as usize]
    }
    /// The way that hurts it twice as much.
    pub fn weak(self) -> Option<Way> {
        [Some(Way::Strike), Some(Way::Kin), Some(Way::Shot), Some(Way::Fire), None, Some(Way::Slam)][self as usize]
    }
    /// What it does for a hunter.
    pub fn text(self) -> &'static str {
        [
            "Fast, and its blow follows you. Shots can't hurt it.",
            "Can't be pushed or slammed. 2 more HP.",
            "Crosses everything. Other beasts can't hurt it.",
            "Its blow throws you 1 hex. Strikes can't hurt it.",
            "Spits 2 hexes farther and poisons. Poison can't hurt it.",
            "Its blow sets the ground on fire. Fire can't hurt it.",
        ][self as usize]
    }
    /// What it can't stand.
    pub fn flaw(self) -> &'static str {
        [
            "Strikes hurt it double.",
            "Blows of other beasts hurt it double.",
            "Shots hurt it double.",
            "Fire hurts it double.",
            "Bursts when it dies: 2 to everyone beside it.",
            "Slams hurt it double.",
        ][self as usize]
    }
    /// What it does for one of your skills.
    pub fn graft(self) -> &'static str {
        ["Costs a flame less, once a turn", "Blocks 3", "Reaches 2 hexes farther", "1 more damage", "Poisons", "Sets the ground on fire"][self as usize]
    }
    /// What it does for you.
    pub fn worn(self) -> &'static str {
        [
            "Your first 2 steps each turn are free",
            "Nothing moves you, and the first blow each turn hurts 2 less",
            "You cross water, thorns and beasts",
            "Whoever hits you takes 3 first. The dead don't hit",
            "Whoever ends the turn within 2 hexes of you is poisoned",
            "Fire can't hurt you, and your steps leave it behind",
        ][self as usize]
    }
    /// A part of a body that had it.
    pub fn part(self) -> &'static str {
        ["Fox tail", "Shell plate", "Moth wing", "Boar tusk", "Toad gland", "Newt scale"][self as usize]
    }
}
impl Body {
    /// The trait every one of them is born with.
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
    pub fn name(self) -> &'static str {
        ["Ember fox", "Shellback", "Moonmoth", "Thornboar", "Mire toad", "Cinder newt", "White Hart"][self as usize]
    }
    pub fn plural(self) -> &'static str {
        ["Foxes", "Shellbacks", "Moths", "Boars", "Toads", "Newts", "Harts"][self as usize]
    }
    /// HP, bite, steps, range, all without its trait.
    pub fn base(self) -> (i32, i32, i32, i32) {
        match self {
            Body::Fox => (4, 2, 1, 1),
            Body::Shell => (5, 5, 1, 1),
            Body::Moth => (3, 2, 1, 4),
            Body::Boar => (6, 3, 1, 1),
            Body::Toad => (5, 3, 1, 1),
            Body::Newt => (5, 3, 1, 1),
            Body::Hart => (24, 5, 3, 1),
        }
    }
}

/// One kind can be two thirds of the wood and no more. After that new ones come over the ridge.
const SHARE: (usize, usize) = (2, 3);
/// Valleys a hunter has to live through to be grown, and to be old.
pub const GROWN: i32 = 1;
pub const OLD: i32 = 3;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hunter {
    pub id: u32,
    pub name: String,
    pub body: Body,
    /// What it was born with, or has learned, besides the trait of its body.
    pub gift: Option<Gift>,
    /// What it has from its mother besides that. The Hart has learned twice.
    #[serde(default)]
    pub second: Option<Gift>,
    /// Hunts it has lived through.
    pub age: i32,
    pub parents: Option<(u32, u32)>,
    /// It brought you down.
    #[serde(default)]
    pub felled: bool,
}
impl Hunter {
    pub fn new(id: u32, body: Body, gift: Option<Gift>) -> Self {
        let gift = gift.filter(|&g| g != body.gift());
        Self { id, name: name(id), body, gift, second: None, age: 0, parents: None, felled: false }
    }
    /// 0 young, 1 grown, 2 old.
    pub fn stage(&self) -> usize {
        (self.age >= GROWN) as usize + (self.age >= OLD) as usize
    }
    /// What it was not born with, in the order it came.
    pub fn learned(&self) -> impl Iterator<Item = Gift> + use<> {
        [self.gift, self.second].into_iter().flatten()
    }
    /// Every trait it has, its body's first. The Hart is white: all it has, it has from you.
    pub fn gifts(&self) -> impl Iterator<Item = Gift> + use<> {
        [Some(self.body.gift()).filter(|_| self.body != Body::Hart), self.gift, self.second].into_iter().flatten()
    }
    pub fn has(&self, g: Gift) -> bool {
        self.gifts().any(|o| o == g)
    }
    /// How many times a hit of this kind counts: 0 if it was born with the answer, 2 at its weak spot.
    pub fn takes(&self, w: Way) -> i32 {
        if self.has(w.gift()) { 0 } else { 1 + self.gifts().any(|g| g.weak() == Some(w)) as i32 }
    }
    pub fn max_hp(&self) -> i32 {
        self.body.base().0 + 2 * self.stage() as i32 + 2 * self.has(Gift::Shell) as i32
    }
    pub fn bite(&self) -> i32 {
        self.body.base().1 + self.stage() as i32
    }
    pub fn speed(&self) -> i32 {
        self.body.base().2 + (self.stage() > 0) as i32 + 2 * self.has(Gift::Swift) as i32
    }
    pub fn range(&self) -> i32 {
        self.body.base().3
    }
    pub fn flies(&self) -> bool {
        self.has(Gift::Wings)
    }
    /// What it leaves: a part of what it had learned, or of its body.
    pub fn part(&self) -> Gift {
        self.gift.unwrap_or(self.body.gift())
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

/// Somebody who died tonight, and how.
pub type Death = (Hunter, Way);

/// A child, or somebody who came over the ridge when nobody was left to have one.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Birth {
    pub cub: Hunter,
    pub mother: Option<Hunter>,
    pub father: Option<Hunter>,
    /// Whose place it takes, and the death it has learned from.
    pub why: Option<Death>,
}
/// What the wood did after a hunt.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Dusk {
    pub dead: Vec<Death>,
    /// Whoever lived: before and after.
    pub grown: Vec<(Hunter, Hunter)>,
    pub born: Vec<Birth>,
    /// You fell.
    pub fell: bool,
}
impl Dusk {
    /// Everybody who hunts you next.
    pub fn pack(&self) -> Vec<Hunter> {
        self.grown.iter().map(|g| g.1.clone()).chain(self.born.iter().map(|b| b.cub.clone())).collect()
    }
}
/// One night in the wood. Whoever lives grows older, and every dead one leaves its place to a child that knows how it died.
/// `room` is how many the wood feeds next. The night you fall is a feast: nobody grows older, so that one fall doesn't bring the next.
pub fn night(alive: Vec<Hunter>, dead: Vec<Death>, fell: bool, room: usize, next: &mut u32, rng: &mut Dice) -> Dusk {
    let mut dusk = Dusk { dead, fell, ..Default::default() };
    for was in alive {
        let now = Hunter { age: was.age + !fell as i32, ..was.clone() };
        dusk.grown.push((was, now));
    }
    let mut births = vec![0; dusk.grown.len()];
    for i in 0..room.saturating_sub(dusk.grown.len()) {
        let why = dusk.dead.get(i).cloned();
        let lesson = why.as_ref().map(|d| d.1.gift());
        *next += 1;
        let many = |b: Body| dusk.grown.iter().filter(|g| g.1.body == b).count() + dusk.born.iter().filter(|o| o.cub.body == b).count();
        let full = |b: Body| many(b) >= (room * SHARE.0 / SHARE.1).max(1);
        // The oldest has children first, then everybody in turn. But whoever was born knowing it can teach a child nothing new.
        let pick = |not: Option<usize>, births: &[i32], fit: &dyn Fn(&Hunter) -> bool| {
            (0..dusk.grown.len()).filter(|&k| Some(k) != not).min_by_key(|&k| (!fit(&dusk.grown[k].1), births[k], -dusk.grown[k].1.age, k))
        };
        let mother = pick(None, &births, &|h| !full(h.body) && Some(h.body.gift()) != lesson).filter(|&k| !full(dusk.grown[k].1.body));
        let birth = if let (Some(a), Some(lesson)) = (mother, lesson) {
            let b = pick(Some(a), &births, &|h| h.body != dusk.grown[a].1.body);
            births[a] += 1;
            let (mother, father) = (dusk.grown[a].1.clone(), b.map(|b| dusk.grown[b].1.clone()));
            let mut cub = Hunter { parents: Some((mother.id, father.as_ref().map_or(mother.id, |f| f.id))), ..Hunter::new(*next, mother.body, Some(lesson)) };
            // It was born knowing the answer, so it is born ahead.
            cub.age = cub.gift.is_none() as i32;
            // What its mother had learned, it knows too.
            let hers = mother.gift.filter(|&g| Some(g) != cub.gift && g != cub.body.gift());
            if cub.gift.is_none() { cub.gift = hers } else { cub.second = hers }
            Birth { cub, mother: Some(mother), father, why }
        } else {
            // Nobody is left to have it: the dead one's own cub takes its place. Else, or when its kind has its share, somebody comes over the ridge, new blood if there is any.
            // Once the wood is thick, whoever comes to an empty one is grown.
            let own = why.as_ref().map(|d| d.0.body).filter(|&b| Some(b.gift()) != lesson && !full(b));
            let mut bodies: Vec<Body> = if let Some(b) = own { vec![b] } else { BODIES.into_iter().filter(|&b| Some(b.gift()) != lesson && many(b) == 0).collect() };
            if bodies.is_empty() { bodies = BODIES.into_iter().filter(|&b| Some(b.gift()) != lesson && !full(b)).collect() }
            let mut cub = Hunter::new(*next, bodies[rng.pick(bodies.len())], lesson);
            cub.age = (dusk.grown.is_empty() && room > 5) as i32;
            Birth { cub, mother: None, father: None, why }
        };
        dusk.born.push(birth);
    }
    dusk
}
