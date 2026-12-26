use crate::*;
use serde::{Deserialize, Serialize};

/// Where a piece is worn, and so what its trait works on: your attack, yourself, your other skills.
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
    pub fn works_on(self) -> &'static str {
        ["Your attack", "You", "Your other skills"][self as usize]
    }
}
/// A piece of gear is a trait of the wood, worn by you.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub slot: Slot,
    pub gift: Gift,
}
/// Parts of a kind that a piece is made of.
pub const PIECE: i32 = 3;
pub const ITEM_WORTH: i32 = 30;
/// What Tamsin gives you for a part. A piece brings no more than the parts it is made of.
pub const PART_WORTH: i32 = 2;
impl Item {
    pub fn all() -> impl Iterator<Item = Item> {
        GIFTS.into_iter().flat_map(|gift| SLOTS.into_iter().map(move |slot| Item { slot, gift }))
    }
    pub fn name(&self) -> String {
        let stuff = ["Foxtail", "Shell", "Mothwing", "Boartusk", "Toadskin", "Newtscale"][self.gift as usize];
        format!("{stuff} {}", ["Gloves", "Coat", "Charm"][self.slot as usize])
    }
    pub fn text(&self) -> String {
        match self.slot {
            Slot::Coat => format!("{}.", self.gift.worn()),
            s => { let v = self.gift.graft(); format!("{}: {}{}.", s.works_on(), v[..1].to_lowercase(), &v[1..]) }
        }
    }
}
/// Used up in a fight, for no action points.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tool {
    Cake,
    Salt,
    Smoke,
    Firepot,
    Snare,
}
pub const TOOLS: [Tool; 5] = [Tool::Cake, Tool::Salt, Tool::Smoke, Tool::Firepot, Tool::Snare];
/// Pockets for them.
pub const POCKETS: usize = 3;
/// How far you can throw one.
pub const THROW: i32 = 4;
/// A snare holds whoever has no more HP than this.
pub const SNARE: i32 = 3;
impl Tool {
    pub fn name(self) -> &'static str {
        ["Honey cake", "Moon salt", "Smoke jar", "Fire pot", "Snare"][self as usize]
    }
    /// The way you would say it.
    pub fn one(self) -> &'static str {
        ["a honey cake", "some moon salt", "a smoke jar", "a fire pot", "a snare"][self as usize]
    }
    pub fn text(self) -> &'static str {
        [
            "Heals 5.",
            "2 more AP this turn.",
            "Stuns a beast and everyone beside it.",
            "Sets a hex and all around it on fire.",
            "Catches a beast with 3 HP or less. It is yours.",
        ][self as usize]
    }
    pub fn worth(self) -> i32 {
        [12, 14, 14, 16, 24][self as usize]
    }
    /// Whether it wants a hex.
    pub fn thrown(self) -> bool {
        matches!(self, Tool::Smoke | Tool::Firepot | Tool::Snare)
    }
}
