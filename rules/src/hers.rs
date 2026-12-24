//! What only Mina's beast lives through: her smell, her pages, the stairs, and the Hart.
use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Hers {
    /// You fell, and it brought you home.
    Dragged,
    /// Edda opened Mina's chest.
    Chest,
    /// A page of the diary, and whether it was with you when you found it.
    Page(usize, bool),
    /// Its first valley with you in a land that she has been through.
    Trace(usize),
    /// So many nights it waited for you at the stairs.
    Waited(i32),
    /// Somebody's story ended, and it was there.
    Vow(Folk),
    /// The night you left for the Heart: with it, or not.
    Last(bool),
    /// How the winter ended: whether you won, whether the Hart walked home, and whether it was beside you.
    End(bool, bool, bool),
}
impl Hers {
    pub(crate) fn ways(self) -> Vec<String> {
        let all = |v: &[&str]| v.iter().map(|s| s.to_string()).collect();
        match self {
            Hers::Dragged => all(&["You fell, and it dragged you up every single stair.", "It had you by the collar, all the way up.", "It pulled you home. It's stronger than it looks."]),
            Hers::Chest => all(&["It climbed into Mina's empty chest and fell asleep.", "When Edda opened Mina's chest, it put its head in first."]),
            Hers::Page(i, true) => all(&[[
                "You found her page about the coat. It lay down on it.",
                "She'd had berries over this page. It licked it.",
                "It growled at her page about the nails.",
                "You read her page aloud. It lay flat and listened to the ground.",
                "It wanted to hear her page about asking. Twice.",
                "One corner of her page was wet. It licked that corner.",
                "It had her page in its mouth, and wouldn't give it up.",
                "You read it her last page. It looked at you for a long time.",
            ][i.min(7)]]),
            Hers::Page(_, false) => all(&["You brought home a page of hers. It slept on it.", "It smelled her page before you had shown it to anybody."]),
            Hers::Trace(p) => all(&[
                ["In the Hollow it found one of her footprints.", "It stopped in the Hollow, right where she had stopped."],
                ["The Grotto still smelled of her. It hurried.", "In the Grotto it drank where she had drunk."],
                ["It sniffed at every drift in the Frost. She'd come this way.", "In the Frost it walked ahead. It knew the way."],
                ["On the Brink it looked over the edge for a long time.", "She'd been on the Brink. It wouldn't let you near the edge."],
            ][p.min(3)]),
            Hers::Waited(n) => vec![format!("It sat on the top stair for {n} nights, until you came."), format!("It waited {n} nights on the top stair. It wouldn't come in.")],
            Hers::Vow(Folk::Edda) => all(&["The bell rang again. It ran to see who was ringing.", "The bell rang, and it was up the tower before Edda."]),
            Hers::Vow(Folk::Orrin) => all(&["The night the nails came out, it slept like a stone."]),
            Hers::Vow(Folk::Tamsin) => all(&["Tamsin poured the amber back. It sat beside her till it was done."]),
            Hers::Vow(Folk::Bly) => all(&["The big one from under the straw sniffed at its scarf."]),
            Hers::Last(true) => all(&["At the last stair it looked back once. Then it went first."]),
            Hers::Last(false) => all(&["It came with you to the last stair, and no farther."]),
            Hers::End(true, true, true) => all(&["The Hart bent down and smelled her scarf.", "Mina knelt down, and it put its head under her chin."]),
            Hers::End(true, true, false) => all(&["It heard Mina's bell before anybody else did."]),
            Hers::End(true, false, true) => all(&["It found Mina before you did. It knocked her over."]),
            Hers::End(true, false, false) => all(&["It saw you and Mina on the stairs. It ran past you."]),
            Hers::End(false, _, true) => all(&["You fell at the Heart. It lay down beside you."]),
            Hers::End(false, _, false) => all(&["It sat on the top stair. Nobody came up."]),
        }
    }
    pub(crate) fn weight(self) -> i32 {
        match self {
            Hers::End(..) => 10,
            Hers::Last(_) => 9,
            Hers::Dragged | Hers::Vow(_) => 7,
            Hers::Page(..) => 6,
            Hers::Trace(_) | Hers::Waited(_) => 5,
            Hers::Chest => 4,
        }
    }
}
impl Deed {
    /// What happens to every beast, the way it reads on her beast's page. Empty where it is the same.
    pub(crate) fn hers(&self) -> Vec<String> {
        let all = |v: &[&str]| v.iter().map(|s| s.to_string()).collect();
        match self {
            Deed::Home => all(&["It took the bed by the door, where you can see the stairs."]),
            Deed::Walks => all(&["It went down with you again, nose first."]),
            Deed::Passed(x) => vec![format!("It sat on the last stair and watched you leave with {}.", name(*x))],
            Deed::Pet => all(&["It let you touch the scarf. Nobody else may.", "You scratched it under the scarf. It fell asleep."]),
            Deed::Ate(true) => all(&["It ate a moon-hare, and the scarf got tight."]),
            Deed::Grown(1) => all(&["It grew up. The scarf still goes round twice."]),
            Deed::Grown(_) => all(&["It is old now. The scarf goes round once."]),
            Deed::Shield(x) => vec![format!("{} wanted you. It had lost one of you already.", if *x == u32::MAX { "The White Hart".into() } else { name(*x) })],
            Deed::Fell(p) => vec![format!("It went down {}, and found the stairs by itself.", at(*p))],
            Deed::Limped(p) => vec![format!("It came home from {} on three legs. It always comes home.", from(*p))],
            Deed::Down => all(&["It went all the way down with you. It knew the way."]),
            _ => vec![],
        }
    }
}
impl Run {
    /// Something for the page of Mina's beast, if it is there to see it.
    pub(crate) fn hers(&mut self, what: Hers) {
        if let Some(id) = self.minas().map(|h| h.id).filter(|&id| self.home.away.iter().all(|a| a.h.id != id)) { self.note(id, Deed::Hers(what)) }
    }
    /// Whether it walks with you.
    pub fn led(&self) -> bool {
        self.beast.iter().chain(&self.other).any(|b| b.0.minas())
    }
    /// It sits at home and could have come along.
    pub(crate) fn stays(&self) -> bool {
        self.home.den.iter().any(|k| k.h.minas())
    }
    /// Its last line, once the winter is over.
    pub fn epilogue(&self) -> Option<(&Hunter, String)> {
        let h = self.minas()?;
        let (n, d) = self.life(h.id).deeds.last().filter(|d| matches!(d.1, Deed::Hers(Hers::End(..))))?;
        Some((h, tell(h.id, *n, d)))
    }
}
