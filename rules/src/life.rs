//! Who they are to you: what every hunter lived through, the hearts it has for you, and what it says about it.
use crate::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A beast can have this many hearts for you, and there is no other number.
pub const HEARTS: u8 = 3;
/// The White Hart keeps its own counsel.
const HART: u32 = u32::MAX;

/// One thing that really happened. A place is a number for `at` and `from`, somebody else is an id.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Deed {
    /// Came along from the winter before.
    With,
    /// Nights came back: from here on its page counts them a second time.
    Back(i32),
    /// Mina's own beast, in the first valley.
    Scarf,
    Met(usize),
    /// Met beside the road, and a deal was made.
    Path(usize),
    Helped,
    /// Of whom, and whether you chose them.
    Born(u32, u32, bool),
    /// HP it took from you in one valley.
    Bit(i32),
    Felled(usize),
    Took(String),
    Returned(String),
    Spared,
    Taught(Skill),
    Finished(usize),
    /// You finished somebody of its family: who, what that one was to it, and whether it stood there.
    Grief(u32, String, bool),
    /// You let somebody of its family go in front of it.
    Grace(u32, String),
    Ate(bool),
    Grown(usize),
    Led(usize),
    Crowned,
    Hunted(usize),
    /// It came to help you.
    Came(usize),
    Freed(usize),
    Snare(usize),
    Watched(Skill),
    Walks,
    Home,
    NoBed,
    Won(Goal, usize),
    Beside(u32, usize),
    Fell(usize),
    /// It took the blow of this hunter for you.
    Shield(u32),
    Dug(i32, usize),
    Found(String, usize),
    Brought(Gift, usize),
    Marked(usize),
    Stalked,
    Stole(String),
    Late(usize),
    Mouth(Tool),
    Limped(usize),
    Caged(usize),
    /// Nights it waited for you in a cage, in vain or not.
    Left(i32),
    Rescued(i32, usize),
    /// It had no heart for you: where it went, and whether it did the work first.
    Strayed(usize, bool),
    /// Somebody else had an errand in the same place.
    Shared(u32, usize),
    Pet,
    Passed(u32),
    Given(Folk),
    LetGo,
    Trained,
    Gifted(Gift),
    /// A child, and with whom.
    Child(u32, u32),
    /// It stood with the Hart on the last night.
    Stood,
    Down,
    /// The big one under Bly's straw: it came home with you, or Bly told it who let it go.
    Straw(bool),
    /// Only Mina's beast has these.
    Hers(Hers),
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Life {
    pub bond: u8,
    /// What happened, each with its night.
    pub deeds: Vec<(i32, Deed)>,
}
/// Somebody says something.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Word {
    pub who: u32,
    pub text: String,
    /// Its place in `SAYINGS`: no line is said twice in a winter.
    pub line: usize,
    pub turn: i32,
}
/// Everything the winter remembers about its beasts.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Lore {
    pub lives: BTreeMap<u32, Life>,
    /// Lines that have been used up.
    pub said: Vec<usize>,
    /// What is being said in this turn of the fight.
    pub word: Option<Word>,
    /// Who spoke last, and in which turn.
    pub spoke: Option<(u32, i32)>,
    /// What those on their knees have to say.
    pub pleas: Vec<Word>,
    /// What Bly tells you about tonight.
    pub evening: Vec<String>,
    /// Who won a valley with you on this trip.
    pub side: Vec<u32>,
    /// Somebody has already thrown itself in front of you on this trip.
    pub braved: bool,
    /// You have petted somebody tonight.
    pub petted: bool,
    /// Who came home with you from the last trip.
    pub walked: Vec<u32>,
    /// The night you went down without Mina's beast, or 0.
    pub waits: i32,
}
/// A life worth remembering, on its stone in the Grove.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stone {
    pub name: String,
    pub blood: Blood,
    pub line: String,
    pub scar: bool,
    /// What kind of sentence it is, so that two winters don't say the same.
    #[serde(default)]
    pub kind: usize,
}

/// "in the Hollow", with the Elder's den and the Heart after the four lands.
pub fn at(p: usize) -> &'static str {
    ["in the Hollow", "in the Grotto", "in the Frost", "on the Brink", "in the Elder's den", "at the Heart"][p.min(5)]
}
pub fn from(p: usize) -> &'static str {
    ["the Hollow", "the Grotto", "the Frost", "the Brink", "the Elder's den", "the Heart"][p.min(5)]
}
fn she(id: u32) -> bool {
    id % 2 == 0
}
/// What `b` is to `a`.
pub fn kin(a: &Hunter, b: &Hunter) -> Option<&'static str> {
    let of = |x: &Hunter, y: &Hunter| x.parents.is_some_and(|p| p.0 == y.id || p.1 == y.id);
    let near = || a.parents.zip(b.parents).is_some_and(|(p, q)| [p.0, p.1].iter().any(|i| *i == q.0 || *i == q.1));
    let i = !she(b.id) as usize;
    match () {
        _ if a.id == b.id => None,
        _ if of(a, b) => Some(["mother", "father"][i]),
        _ if of(b, a) => Some(["daughter", "son"][i]),
        _ if near() => Some(["sister", "brother"][i]),
        _ => None,
    }
}
/// A piece without the name of its magic: "Foxfur Gloves".
pub fn plain(item: &str) -> &str {
    let own = item.rsplit_once("'s ").map_or(item, |s| s.1);
    own.split(" of ").next().unwrap_or(own)
}
fn who(id: u32) -> String {
    if id == HART { "the White Hart".into() } else { name(id) }
}
/// A piece the way you would say it: "the Foxfur Gloves", "Orrin's hammer".
fn the(item: &str) -> String {
    if item.contains("'s ") || item.starts_with("Twelve") { item.into() } else { format!("the {item}") }
}
fn few(n: usize) -> String {
    ["none", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"].get(n).map_or(n.to_string(), |w| w.to_string())
}
fn times(n: usize) -> String {
    match n { 1 => "once".into(), 2 => "twice".into(), 3 => "three times".into(), 4 => "four times".into(), _ => format!("{n} times") }
}

impl Deed {
    /// Every way to tell it. `id` is whose life it is.
    pub fn ways(&self, id: u32) -> Vec<String> {
        let all = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        match self {
            Deed::With => all(&["It came with you. Its blood is from an older winter.", "It waited at the way down, as if you'd agreed on it."]),
            Deed::Back(n) => vec![format!("{} nights came back. It never noticed.", cap(&few(*n as usize)))],
            Deed::Scarf => all(&["It wore Mina's scarf, and the pack was hunting it.", "You found it in Mina's scarf. It knew the way up."]),
            Deed::Met(p) => vec![format!("You first met {}.", at(*p)), format!("It stood in your way {}.", at(*p)), format!("It came out of the dark {}.", at(*p)), format!("{}: a new pair of eyes.", cap(at(*p)))],
            Deed::Path(p) => vec![format!("You met beside the road {}.", at(*p)), format!("It sat by the road {}, and you stopped.", at(*p))],
            Deed::Helped => all(&["You did it a favour. It promised you one.", "It said it owes you a fight."]),
            Deed::Born(a, b, true) => vec![format!("Born of {} and {}. You chose them.", who(*a), who(*b)), format!("The child of {} and {}, as you wanted.", who(*a), who(*b)), format!("{} and {} had it. That was your idea.", who(*a), who(*b))],
            Deed::Born(a, b, false) => vec![format!("Born of {} and {}. Nobody asked you.", who(*a), who(*b)), format!("{} and {} had it while you slept.", who(*a), who(*b)), format!("One morning {} and {} were three.", who(*a), who(*b))],
            Deed::Bit(n) => vec![format!("It hurt you. {n} HP."), format!("It cost you {n} HP."), format!("It left its mark on you: {n} HP.")],
            Deed::Felled(p) => vec![format!("It brought you down {}.", at(*p)), format!("You fell {}, and it stood over you.", at(*p)), format!("It won {}. You woke up outside.", at(*p))],
            Deed::Took(i) => vec![format!("It took your {i}."), format!("It left with your {i}."), format!("It liked your {i}, and kept it.")],
            Deed::Returned(i) => vec![format!("You took your {i} back."), format!("It had to give your {i} back.")],
            Deed::Spared => all(&["It knelt, and you let it go.", "You could have finished it. You didn't.", "You put your weapon away, and it ran."]),
            Deed::Taught(s) => vec![format!("You learned {} from it.", s.name()), format!("Your {} is its {}.", s.name(), s.name())],
            Deed::Finished(p) => vec![format!("You finished it {}.", at(*p)), format!("It knelt {}, and you finished it.", at(*p)), format!("Its life ended {}. You ended it.", at(*p))],
            Deed::Grief(x, rel, true) => vec![format!("You finished its {rel}, {}. It was there.", who(*x)), format!("It saw you finish {}, its {rel}.", who(*x))],
            Deed::Grief(x, rel, false) => vec![format!("You finished its {rel}, {}.", who(*x)), format!("Its {rel} {} didn't come home. That was you.", who(*x))],
            Deed::Grace(x, rel) => vec![format!("You let its {rel} {} go. It saw that.", who(*x)), format!("It watched you spare {}, its {rel}.", who(*x))],
            Deed::Ate(false) => all(&["It ate a moon-hare.", "It caught a hare before you did."]),
            Deed::Ate(true) => all(&["It ate a moon-hare and grew a whole age.", "One hare, and it was twice the beast."]),
            Deed::Grown(1) => all(&["It grew up.", "It isn't small any more."]),
            Deed::Grown(_) => all(&["It is old now, and knows every trick.", "Its back turned grey. It got no slower."]),
            Deed::Led(p) => vec![format!("It led the pack {}.", at(*p)), format!("{}, the others followed it.", cap(at(*p)))],
            Deed::Crowned => all(&["The pack had made it their Elder.", "It wore an Elder's crown, and waited for you."]),
            Deed::Hunted(p) => vec![format!("It came looking for you {}.", at(*p)), format!("It waited for you {}. It had a reason.", at(*p))],
            Deed::Came(p) => vec![format!("It came to help you {}.", at(*p)), format!("It stood beside you {}. You hadn't called.", at(*p))],
            Deed::Freed(p) => vec![format!("You opened its cage {}.", at(*p)), format!("It sat in a cage {}. Then you came.", at(*p))],
            Deed::Snare(p) => vec![format!("It hung in a snare {}. You cut it down.", at(*p))],
            Deed::Watched(s) => vec![format!("You watched it in a snare, and learned {}.", s.name())],
            Deed::Walks => all(&["It walks with you now.", "From here on it walked beside you."]),
            Deed::Home => all(&["It got a bed in the Den.", "You brought it home to the Den.", "Bly made it a bed of straw."]),
            Deed::NoBed => all(&["There was no bed for it. It stayed below.", "The Den was full, so it waited outside."]),
            Deed::Won(g, p) => {
                let a = at(*p);
                match g {
                    Goal::Seed => vec![format!("Together you brought a Sunseed out of {}.", from(*p)), format!("The Sunseed left {} with the two of you.", from(*p))],
                    Goal::Lanterns => vec![format!("Together you lit the lanterns {a}."), format!("Three lanterns burned {a}. It stayed till the last.")],
                    Goal::Fire => vec![format!("Together you kept a fire alive {a}."), format!("The fire {a} didn't go out. It was there.")],
                    Goal::Stones => vec![format!("The three stones {a} fell. It was there."), format!("Together you broke the stones {a}.")],
                    Goal::Flight => vec![format!("You outran the dark together {a}."), format!("It ran beside you {a}, and the dark came second.")],
                    Goal::Cage => vec![format!("It was there when you opened the cage {a}."), format!("Together you opened a cage {a}.")],
                    Goal::Elder => vec!["It stood beside you against an Elder.".into(), "You faced the Elder together.".into()],
                    Goal::Hart => vec!["It was there when the Hart woke.".into()],
                    Goal::Alpha => vec![format!("Together you beat the Alpha {a}."), format!("{}, their leader knelt to you both.", cap(a))],
                }
            }
            Deed::Beside(x, p) => vec![format!("It fought next to {} {}.", who(*x), at(*p)), format!("{} and it had each other's back {}.", who(*x), at(*p))],
            Deed::Fell(p) => vec![format!("It went down {} and limped out.", at(*p)), format!("It couldn't go on {}.", at(*p)), format!("You let it go down {}.", at(*p))],
            Deed::Shield(x) => vec![format!("It threw itself between you and {}.", who(*x)), format!("It took the blow {} meant for you.", who(*x)), format!("{} would have had you. It stood in the way.", cap(&who(*x)))],
            Deed::Dug(n, p) => vec![format!("It dug up {n} amber {}.", at(*p)), format!("It came home from {} dirty, with {n} amber.", from(*p))],
            Deed::Found(i, p) => vec![format!("It brought you {} from {}.", the(i), from(*p)), format!("It dragged {} all the way from {}.", the(i), from(*p))],
            Deed::Brought(g, p) => vec![format!("It brought some {} from {}.", part_name(*g).to_lowercase(), from(*p)), format!("It came home from {} with some {}.", from(*p), part_name(*g).to_lowercase())],
            Deed::Marked(p) => vec![format!("It marked a way through {}.", from(*p)), format!("It left its scent all over {} for you.", from(*p))],
            Deed::Stalked => all(&["It watched an Elder sleep, and told you.", "It found out where the Elder hurts."]),
            Deed::Stole(i) => vec![format!("It stole your {i} back."), format!("It fetched your {i}. Nobody saw it.")],
            Deed::Late(p) => vec![format!("It came too late {}, and was sorry.", at(*p))],
            Deed::Mouth(t) => vec![format!("It came home with {} in its mouth.", t.one())],
            Deed::Limped(p) => vec![format!("It came home from {} limping, with nothing.", from(*p)), format!("Something {} was stronger than it.", at(*p))],
            Deed::Caged(p) => vec![format!("It didn't come back from {}. They caged it.", from(*p)), format!("They caught it {} on your errand.", at(*p))],
            Deed::Left(n) => vec![format!("It waited {n} nights in the cage. You didn't come."), format!("{n} nights in a cage. Then it stopped waiting.")],
            Deed::Rescued(n, p) => vec![format!("It sat {n} night{} in a cage {}. You came.", s(*n), at(*p)), format!("You got it out {}, after {n} night{}.", at(*p), s(*n))],
            Deed::Strayed(p, true) => vec![format!("It did your errand {}, and didn't come home.", at(*p))],
            Deed::Strayed(p, false) => vec![format!("It went to {} for you, and kept walking.", from(*p)), format!("It had no heart for you, and stayed {}.", at(*p))],
            Deed::Shared(x, p) => vec![format!("{} had work {} too. They get on.", who(*x), at(*p))],
            Deed::Pet => all(&["It let you touch it.", "You sat with it until it slept.", "It fell asleep on your boots."]),
            Deed::Passed(x) => vec![format!("You took {} along instead.", who(*x)), format!("It watched you leave with {}.", who(*x))],
            Deed::Given(f) => vec![format!("{} asked for company. It lives there now.", f.name()), format!("You gave it to {}.", f.name())],
            Deed::LetGo => all(&["You opened the Den, and it went.", "You sent it back to the wild."]),
            Deed::Trained => all(&["You trained together by a fire.", "You taught it something by a fire."]),
            Deed::Gifted(g) => vec![format!("It sat down with strangers, and got {}.", gift_word(*g))],
            Deed::Child(c, x) => vec![format!("It had a child with {}: {}.", who(*x), who(*c)), format!("{} is its child, with {}.", who(*c), who(*x))],
            Deed::Stood => all(&["On the last night it stood with the Hart.", "It stood beside the White Hart, against you."]),
            Deed::Down => all(&["It went all the way down with you.", "It was with you at the Heart."]),
            Deed::Straw(true) => all(&["It hid under Bly's straw. It came out for you.", "It wears a rag of Jory's coat. Bly let it go with you."]),
            Deed::Straw(false) => all(&["It hid under Bly's straw, until Bly told it about you."]),
            Deed::Hers(h) => h.ways(),
        }
        .into_iter().map(|t| if id == HART { String::new() } else { t }).collect()
    }
    /// How much it matters, when a page or a stone has no room for everything.
    pub fn weight(&self) -> i32 {
        match self {
            Deed::Shield(_) => 10,
            Deed::Back(_) => 0,
            Deed::Rescued(..) | Deed::Finished(_) | Deed::Left(_) | Deed::Born(..) | Deed::With | Deed::Scarf | Deed::Straw(_) => 8,
            Deed::Hers(h) => h.weight(),
            Deed::Felled(_) | Deed::Crowned | Deed::Strayed(..) | Deed::Grief(_, _, true) | Deed::Freed(_) | Deed::Snare(_) | Deed::Given(_) | Deed::LetGo | Deed::Down => 7,
            Deed::Spared | Deed::Came(_) | Deed::Stole(_) | Deed::Caged(_) | Deed::Stood | Deed::Took(_) | Deed::Child(..) | Deed::Grief(..) | Deed::Path(_) => 6,
            Deed::Met(_) | Deed::Home | Deed::Hunted(_) | Deed::Grace(..) | Deed::Stalked | Deed::Won(Goal::Elder, _) | Deed::Watched(_) | Deed::Gifted(_) | Deed::NoBed => 5,
            Deed::Fell(_) | Deed::Returned(_) | Deed::Found(..) | Deed::Pet | Deed::Walks | Deed::Ate(true) | Deed::Helped => 4,
            Deed::Won(..) | Deed::Limped(_) | Deed::Marked(_) | Deed::Passed(_) | Deed::Beside(..) | Deed::Late(_) | Deed::Mouth(_) | Deed::Trained => 3,
            Deed::Dug(..) | Deed::Brought(..) | Deed::Led(_) | Deed::Taught(_) | Deed::Grown(_) | Deed::Shared(..) => 2,
            Deed::Bit(_) | Deed::Ate(false) => 1,
        }
    }
}
fn s(n: i32) -> &'static str {
    if n == 1 { "" } else { "s" }
}
fn cap(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}
pub(crate) fn gift_word(g: Gift) -> &'static str {
    ["quick feet", "a shell", "wings", "tusks", "venom", "a fire inside"][g as usize]
}
/// One entry of a life in words. The same entry always reads the same.
pub fn tell(id: u32, night: i32, d: &Deed) -> String {
    one_of(d.ways(id), id, night, d)
}
fn one_of(mut ways: Vec<String>, id: u32, night: i32, d: &Deed) -> String {
    let i = Dice(id as u64 * 977 + night as u64 * 31 + d.weight() as u64).pick(ways.len());
    ways.swap_remove(i)
}

impl Life {
    pub fn has(&self, f: impl Fn(&Deed) -> bool) -> bool {
        self.deeds.iter().any(|d| f(&d.1))
    }
    pub fn count(&self, f: impl Fn(&Deed) -> bool) -> usize {
        self.deeds.iter().filter(|d| f(&d.1)).count()
    }
    fn last(&self, f: impl Fn(&Deed) -> bool) -> Option<&(i32, Deed)> {
        self.deeds.iter().rev().find(|d| f(&d.1))
    }
    /// It took a blow for you. That stays.
    pub fn scar(&self) -> bool {
        self.has(|d| matches!(d, Deed::Shield(_)))
    }
    pub fn spared(&self) -> usize {
        self.count(|d| *d == Deed::Spared)
    }
}
static NOBODY: Life = Life { bond: 0, deeds: vec![] };

/// How two beasts of yours get on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tie {
    Kin,
    Friend,
    /// One of them had to stay at home for the other.
    Rival,
}

// ---- what is written down, and when

impl Run {
    pub fn life(&self, id: u32) -> &Life {
        self.lore.lives.get(&id).unwrap_or(&NOBODY)
    }
    pub fn bond(&self, id: u32) -> u8 {
        self.life(id).bond
    }
    pub(crate) fn note(&mut self, id: u32, d: Deed) {
        if id != HART {
            self.lore.lives.entry(id).or_default().deeds.push((self.night, d));
        }
    }
    pub(crate) fn warm(&mut self, id: u32, by: i32) {
        if id != HART {
            let l = self.lore.lives.entry(id).or_default();
            l.bond = (l.bond as i32 + by).clamp(0, HEARTS as i32) as u8;
        }
    }
    /// Nobody comes to live with you without a heart.
    pub(crate) fn tame(&mut self, id: u32) {
        if self.bond(id) == 0 && !self.life(id).has(|d| matches!(d, Deed::Walks | Deed::Home)) { self.warm(id, 1) }
    }
    /// Where you are, as a place in a life.
    pub(crate) fn here(&self) -> usize {
        match self.fight().map(|f| f.board.goal) {
            Some(Goal::Elder) => 4,
            Some(Goal::Hart) => 5,
            _ => self.trip.as_ref().map_or(0, |t| t.land),
        }
    }
    /// Everybody as they are now: with you, at home, away, caught, or below.
    pub fn alive(&self) -> impl Iterator<Item = &Hunter> {
        self.mine().chain(self.home.caught.iter().map(|c| &c.0)).chain(&self.pack).chain(self.echoes.iter().filter_map(|e| e.who.as_ref()))
    }
    /// Your beasts: those that walk with you first, then the Den, then whoever is on an errand.
    pub fn mine(&self) -> impl Iterator<Item = &Hunter> {
        self.beast.iter().chain(&self.other).map(|b| &b.0).chain(self.home.den.iter().map(|k| &k.h)).chain(self.home.away.iter().map(|a| &a.h))
    }
    /// Anybody you have ever heard of, as they are now or were last.
    pub fn known(&self, id: u32) -> Option<&Hunter> {
        self.fight().and_then(|f| f.unit(id)).map(|u| &u.hunter).or_else(|| self.alive().chain(self.tree.iter().rev()).find(|h| h.id == id))
    }
    /// The valley is entered: who stands there?
    pub(crate) fn greet(&mut self, hunts: Option<u32>) {
        let p = self.here();
        let Stage::Fight(f) = &self.stage else { return };
        let goal = f.board.goal;
        let all: Vec<(u32, bool, bool)> = f.units.iter().map(|u| (u.id(), u.friend, u.crowned)).collect();
        let own: Vec<u32> = self.beast.iter().chain(&self.other).map(|b| b.0.id).collect();
        let brave = if self.lore.braved { vec![] } else { own.iter().copied().filter(|&id| self.bond(id) == HEARTS).collect() };
        for (id, friend, crowned) in all {
            match goal {
                _ if friend => if !own.contains(&id) { self.note(id, Deed::Came(p)) },
                Goal::Hart => self.note(id, Deed::Stood),
                _ => {
                    if self.life(id).deeds.is_empty() { self.note(id, Deed::Met(p)) }
                    if crowned { self.note(id, if goal == Goal::Elder { Deed::Crowned } else { Deed::Led(p) }) }
                    if hunts == Some(id) { self.note(id, Deed::Hunted(p)) }
                }
            }
        }
        // What she left there it finds the first time it walks through a land with you.
        let new = |run: &Run, id: u32| run.valleys > 0 && p < 4 && !run.life(id).has(|d| *d == Deed::Hers(Hers::Trace(p)));
        if self.fight().is_some_and(|f| f.units.iter().any(|u| u.friend && u.hunter.minas() && new(self, u.id()))) { self.hers(Hers::Trace(p)) }
        if let Stage::Fight(f) = &mut self.stage { f.brave = brave }
        (self.lore.word, self.lore.pleas, self.lore.spoke) = (None, vec![], None);
        self.speak(None);
    }
    /// What an action did to those who live through it.
    pub(crate) fn witness(&mut self, ev: &[Event]) {
        let (p, last) = (self.here(), self.here() == 5);
        for e in ev {
            match *e {
                Event::Eat(id, _, grew) => self.note(id, Deed::Ate(grew)),
                Event::Kneel(id) => {
                    let n = self.fight().and_then(|f| f.unit(id)).map_or(0, |u| u.hunter.glory);
                    if n > 0 { self.note(id, Deed::Bit(n)) }
                }
                // On the last night the others only slip away.
                Event::Spared(id, got) if !last => {
                    self.note(id, Deed::Spared);
                    self.warm(id, 1);
                    if let Some(k) = got { self.note(id, Deed::Taught(k.skill)) }
                    for (o, rel, _, there) in self.family(id) {
                        if there { self.note(o, Deed::Grace(id, rel.into())) }
                    }
                }
                Event::Finished(id, _) => {
                    self.note(id, Deed::Finished(p));
                    for (o, rel, mine, there) in self.family(id) {
                        self.note(o, Deed::Grief(id, rel.into(), there));
                        if mine && there {
                            self.warm(o, -1);
                            if let Stage::Fight(f) = &mut self.stage { f.brave.retain(|b| *b != o) }
                        }
                    }
                }
                Event::Shield(id, by) => {
                    self.note(id, Deed::Shield(by));
                    self.lore.braved = true;
                }
                Event::Fell(id) if !ev.iter().any(|e| matches!(e, Event::Shield(i, _) if *i == id)) => {
                    self.note(id, Deed::Fell(p));
                    self.warm(id, -1);
                }
                _ => {}
            }
        }
        self.speak(Some(ev));
    }
    /// Its family among the living: who, what `id` is to them, whether they are yours, and whether they stand here.
    fn family(&self, id: u32) -> Vec<(u32, &'static str, bool, bool)> {
        let Some(h) = self.tree.iter().find(|h| h.id == id) else { return vec![] };
        let here = |i: u32| self.fight().and_then(|f| f.unit(i)).map(|u| u.friend);
        let gone = |i: u32| self.fight().is_some_and(|f| f.finished.iter().any(|h| h.id == i));
        let mut all: Vec<(u32, &'static str, bool, bool)> = vec![];
        for o in self.alive().chain(self.fight().iter().flat_map(|f| f.units.iter().map(|u| &u.hunter).chain(&f.spared))) {
            if let Some(rel) = kin(o, h).filter(|_| !gone(o.id) && all.iter().all(|a| a.0 != o.id)) {
                let there = here(o.id);
                all.push((o.id, rel, there == Some(true) || self.mine().any(|m| m.id == o.id), there.is_some()));
            }
        }
        all
    }
    /// Beasts of yours that would have to watch you finish this one.
    pub fn mourners(&self, id: u32) -> Vec<(u32, &'static str)> {
        self.family(id).into_iter().filter(|f| f.2 && f.3).map(|f| (f.0, f.1)).collect()
    }
    /// The valley is decided. `f` is the fight as it ended.
    pub(crate) fn reckon(&mut self, f: &Fight, o: Outcome) {
        let p = self.here();
        for u in f.units.iter().filter(|u| u.foe() && u.hunter.glory > 0) { self.note(u.id(), Deed::Bit(u.hunter.glory)) }
        if o == Outcome::Dead { self.lore.side.clear() }
        if o != Outcome::Goal { return }
        let own: Vec<u32> = f.units.iter().filter(|u| u.friend).map(Unit::id).collect();
        for &id in &own {
            let guest = self.life(id).deeds.iter().any(|d| d.0 == self.night && matches!(d.1, Deed::Came(_)));
            let mine = self.beast.iter().chain(&self.other).any(|b| b.0.id == id);
            if !mine && !guest {
                // Whoever stepped out of the cage.
                let caught = self.home.caught.iter().any(|c| c.0.id == id);
                let since = self.life(id).last(|d| matches!(d, Deed::Caged(_))).map(|d| (self.night - d.0).max(1));
                match since.filter(|_| caught) {
                    Some(n) => self.note(id, Deed::Rescued(n, p)),
                    None => { self.tame(id); self.note(id, Deed::Freed(p)) }
                }
                self.warm(id, 1);
            } else {
                self.note(id, if p == 5 { Deed::Down } else { Deed::Won(f.board.goal, p) });
                if mine && !self.lore.side.contains(&id) { self.lore.side.push(id) }
            }
            for &x in own.iter().filter(|&&x| x != id) { self.note(id, Deed::Beside(x, p)) }
        }
    }
    /// Home from a trip: whoever won a valley with you and still stands has a heart more for you.
    pub(crate) fn return_together(&mut self) {
        let fit: Vec<u32> = self.beast.iter().chain(&self.other).filter(|b| !b.1).map(|b| b.0.id).collect();
        for id in std::mem::take(&mut self.lore.side) {
            if fit.contains(&id) { self.warm(id, 1) }
        }
        self.lore.braved = false;
    }
    /// Back in the village: who came up with you, and who sat on the stairs.
    pub(crate) fn come_in(&mut self) {
        self.lore.walked = self.beast.iter().chain(&self.other).map(|b| b.0.id).collect();
        let n = self.night - std::mem::take(&mut self.lore.waits);
        if self.stays() {
            let id = self.minas().unwrap().id;
            if n < self.night && n > self.life(id).deeds.iter().filter_map(|d| if let Deed::Hers(Hers::Waited(n)) = d.1 { Some(n) } else { None }).max().unwrap_or(1) { self.hers(Hers::Waited(n)) }
            if self.folk.since.page { self.hers(Hers::Page(self.pages - 1, false)) }
        }
    }
    /// You go down the stairs: only now is it settled who comes along and who has to watch.
    pub(crate) fn set_off(&mut self) {
        let with = self.beast.iter().chain(&self.other).map(|b| b.0.id);
        let new: Vec<u32> = with.filter(|i| !self.lore.walked.contains(i)).collect();
        for &id in &new {
            if !self.life(id).has(|d| *d == Deed::Walks) { self.note(id, Deed::Walks) }
        }
        for id in std::mem::take(&mut self.lore.walked) {
            if let Some(&x) = new.first() && self.home.den.iter().any(|k| k.h.id == id && k.tired <= self.night) { self.note(id, Deed::Passed(x)) }
        }
        self.lore.waits = if self.stays() { self.night } else { 0 };
        if self.trip.as_ref().is_some_and(|t| t.stops[0].goal == Goal::Hart) { self.hers(Hers::Last(self.led())) }
    }
    /// Every night you have time for one of them. It gets a heart.
    pub fn pet(&mut self, id: u32) -> bool {
        let near = self.beast.iter().chain(&self.other).any(|b| b.0.id == id) || self.home.den.iter().any(|k| k.h.id == id);
        if !matches!(self.stage, Stage::Home) || self.lore.petted || !near || self.bond(id) >= HEARTS { return false; }
        self.lore.petted = true;
        self.warm(id, 1);
        if !self.life(id).has(|d| *d == Deed::Pet) { self.note(id, Deed::Pet) }
        true
    }
    /// It has no heart for you: it does the work, or not, and never comes home. The pack takes it in.
    pub(crate) fn stray(&mut self, h: Hunter, land: usize, fine: bool) {
        self.note(h.id, Deed::Strayed(land, fine));
        let how = if fine { "was gone again before anybody saw it" } else { "didn't come home" };
        self.home.tidings.push(Tiding { who: Some(h.clone()), text: format!("{} {how}. It hunts with them now.", h.name), got: None, good: false });
        if self.pack.len() >= room(self.depth()) { self.pack.pop(); }
        self.pack.insert(0, h);
    }
    pub fn tie(&self, a: u32, b: u32) -> Option<Tie> {
        let of = |id: u32| self.tree.iter().rev().find(|h| h.id == id);
        let (la, lb) = (self.life(a), self.life(b));
        let met = |l: &Life, x: u32| l.has(|d| matches!(d, Deed::Beside(o, _) | Deed::Shared(o, _) if *o == x));
        match () {
            _ if of(a).zip(of(b)).is_some_and(|(a, b)| kin(a, b).is_some()) => Some(Tie::Kin),
            _ if met(la, b) => Some(Tie::Friend),
            _ if la.has(|d| *d == Deed::Passed(b)) || lb.has(|d| *d == Deed::Passed(a)) => Some(Tie::Rival),
            _ => None,
        }
    }

    // ---- how it reads

    /// Where it is now, and how it is.
    pub fn now(&self, id: u32) -> String {
        let l = self.life(id);
        let left = |n: i32| format!("{n} night{}", s(n));
        if let Some((n, _)) = l.last(|d| matches!(d, Deed::Finished(_))) { return format!("Gone since night {n}.") }
        let hers = self.known(id).is_some_and(Hunter::minas);
        if self.beast.iter().chain(&self.other).any(|b| b.0.id == id) { return if hers { "Walks one step ahead of you." } else { "Walks with you." }.into() }
        // On the board you can see where it is.
        if let Some(u) = self.fight().and_then(|f| f.unit(id)) { return if u.friend { "Stands beside you." } else if u.up() { "Stands against you." } else { "Kneels before you." }.into() }
        if let Some(k) = self.home.den.iter().find(|k| k.h.id == id) {
            if hers && k.tired <= self.night { return if self.eve() == NIGHTS && self.night == NIGHTS - 1 { "Sits by the last stair. It knows what night it is." } else { "Sits on the top stair and looks down." }.into() }
            return if k.tired > self.night { format!("In bed for {} more.", left(k.tired - self.night)) } else { "Sleeps in the Den.".into() };
        }
        if let Some(a) = self.home.away.iter().find(|a| a.h.id == id) { return format!("Out {}, back in {}.", at(a.errand.land), left((a.back - self.night).max(1))) }
        if let Some(c) = self.home.caught.iter().find(|c| c.0.id == id) { return format!("In a cage {}. {} left.", at(c.1), cap(&left((c.2 - self.night).max(0)))) }
        if let Some((_, Deed::Given(f))) = l.last(|d| matches!(d, Deed::Given(_))) { return format!("Lives with {}.", f.name()) }
        if self.pack.iter().any(|h| h.id == id) { return "Hunts with the pack.".into() }
        if self.echoes.iter().any(|e| e.twist == Twist::Friend && e.who.as_ref().is_some_and(|w| w.id == id)) { return "Waits for you below.".into() }
        "Somewhere below.".into()
    }
    /// Its life in sentences, the oldest first, `room` of them at most. One night can hold several.
    pub fn story(&self, id: u32, room: usize) -> Vec<(i32, String)> {
        let l = self.life(id);
        let hers = self.known(id).is_some_and(Hunter::minas);
        let back = |i: &usize| matches!(l.deeds[*i].1, Deed::Back(_));
        // One hare is a story, ten are a habit.
        let hare = |i: usize| matches!(l.deeds[i].1, Deed::Ate(_));
        let first = (0..l.deeds.len()).find(|&i| hare(i));
        let (turns, mut best): (Vec<usize>, Vec<usize>) = (0..l.deeds.len()).filter(|&i| !hare(i) || Some(i) == first).partition(back);
        // The first line and the last one always stay.
        best.sort_by_key(|&i| (i > 0, -l.deeds[i].1.weight() - 4 * (i + 1 == l.deeds.len()) as i32, std::cmp::Reverse(i)));
        best.truncate(room.saturating_sub(turns.len()));
        // The nights only need a word where the page would run backwards.
        best.extend(turns.into_iter().filter(|t| best.iter().any(|i| i < t && l.deeds[*i].0 > l.deeds[*t].0) && best.iter().any(|i| i > t)).collect::<Vec<_>>());
        best.sort();
        let mut told: Vec<_> = best.into_iter().map(|i| {
            let (night, d) = &l.deeds[i];
            let own = if hers { d.hers() } else { vec![] };
            (*night, if own.is_empty() { tell(id, *night, d) } else { one_of(own, id, *night, d) })
        }).collect();
        told.dedup();
        told
    }
    /// Who it is to you, now that it kneels: two sentences at most.
    pub fn who(&self, id: u32) -> Vec<String> {
        let Some(h) = self.fight().and_then(|f| f.unit(id)).map(|u| &u.hunter) else { return vec![] };
        if id == HART { return vec![] }
        let l = self.life(id);
        let mut all: Vec<String> = vec![];
        let f = self.fight().unwrap();
        for u in f.units.iter().filter(|u| u.friend) {
            if let Some(rel) = kin(&u.hunter, h) { all.push(format!("It is {}'s {rel}. {} is watching.", u.hunter.name, u.hunter.name)) }
        }
        if let Some((_, Deed::Left(n))) = l.last(|d| matches!(d, Deed::Left(_))) { all.push(format!("It waited {n} nights in a cage for you.")) }
        if let Some((n, _)) = l.last(|d| matches!(d, Deed::Strayed(..))) { all.push(format!("It slept in your Den until night {n}.")) }
        if let Some(i) = &h.loot { all.push(format!("It wears your {}.", plain(&i.name))) }
        if let Some((n, _)) = l.last(|d| matches!(d, Deed::Felled(_))) { all.push(format!("It brought you down on night {n}.")) }
        match l.spared() {
            0 => {}
            1 => all.push(format!("You let it go on night {}.", l.last(|d| *d == Deed::Spared).unwrap().0)),
            n => all.push(format!("You have let it go {}.", times(n))),
        }
        if let Some((_, Deed::Grief(x, rel, _))) = l.last(|d| matches!(d, Deed::Grief(..))) { all.push(format!("You finished its {rel}, {}.", who(*x))) }
        if let Some((rel, m)) = self.home.den.iter().find_map(|k| kin(h, &k.h).zip(Some(&k.h.name))) { all.push(format!("Its {rel} {m} sleeps in your Den.")) }
        if let Some((_, Deed::Child(c, _))) = l.last(|d| matches!(d, Deed::Child(c, _) if self.pack.iter().any(|h| h.id == *c) && !f.finished.iter().any(|h| h.id == *c))) { all.push(format!("It has a child: {}.", who(*c))) }
        match l.deeds.first() {
            Some((_, Deed::Born(a, b, true))) => all.push(format!("You chose its parents, {} and {}.", who(*a), who(*b))),
            Some((_, Deed::Born(a, b, false))) => all.push(format!("Its parents are {} and {}.", who(*a), who(*b))),
            Some((n, Deed::Straw(_))) => all.push(format!("Bly hid it under the straw until night {n}.")),
            Some((n, Deed::Met(p))) if *n < self.night || l.has(|d| matches!(d, Deed::Back(_))) => all.push(format!("You met on night {n}, {}.", at(*p))),
            _ => {}
        }
        if all.is_empty() {
            all.push("You've never met before.".into());
            if f.board.goal == Goal::Elder && f.unit(id).is_some_and(|u| u.crowned) { all.push("The others followed it all the same.".into()) }
        }
        if all.len() < 2 && h.glory > 0 { all.push(format!("It took {} HP from you tonight.", h.glory)) }
        all.truncate(2);
        all
    }
    /// The three best lives of this winter. `old` are the stones that stand already.
    pub fn stones(&self, old: &[Stone]) -> Vec<Stone> {
        // Many different things make a life, not one thing ten times.
        let worth = |l: &Life| {
            let kind = |i: usize| std::mem::discriminant(&l.deeds[i].1);
            (0..l.deeds.len()).filter(|&i| (0..i).all(|j| kind(j) != kind(i))).map(|i| (l.deeds[i].1.weight() - 2).max(0).pow(2)).sum::<i32>() + 8 * l.bond as i32
        };
        // Mina's beast is there every winter. It gets a stone for what no other could have done.
        let great = |l: &Life| l.scar() || l.has(|d| matches!(d, Deed::Hers(Hers::End(_, _, true))));
        let mut all: Vec<(&u32, &Life)> = self.lore.lives.iter().filter(|l| l.1.deeds.len() > 2 && (l.1.deeds[0].1 != Deed::Scarf || great(l.1))).collect();
        all.sort_by_key(|l| (-worth(l.1), *l.0));
        let mut out: Vec<Stone> = vec![];
        for (id, l) in all {
            let Some(h) = self.alive().chain(self.tree.iter().rev()).find(|h| h.id == *id) else { continue };
            let lines = self.epitaphs(*id, l);
            // Side by side they don't say the same thing, and not what the last two winters said either.
            let new = |n: usize| lines.iter().find(|t| out.iter().chain(old.iter().rev().take(n)).all(|o| o.kind != t.0));
            let (kind, line) = new(6).or(new(3)).or(new(0)).unwrap_or(&lines[0]).clone();
            out.push(Stone { name: h.name.clone(), blood: h.blood(), line, scar: l.scar(), kind });
            if out.len() == 3 { break }
        }
        out
    }
    /// What could stand on its stone, by kind, the rarest first.
    fn epitaphs(&self, id: u32, l: &Life) -> Vec<(usize, String)> {
        let mut all: Vec<(usize, String)> = vec![];
        let mut kind = 0;
        let mut add = |t: Option<String>| {
            kind += 1;
            all.extend(t.map(|t| (kind, t)));
        };
        let find = |f: fn(&Deed) -> bool| l.last(f);
        let mine = self.mine().any(|h| h.id == id);
        let last = |f: fn(&Deed) -> bool, how: &dyn Fn(i32, &Deed) -> String| l.last(f).map(|d| how(d.0, &d.1));
        let won = l.count(|d| matches!(d, Deed::Won(..)));
        let young: Vec<String> = l.deeds.iter().filter_map(|d| if let Deed::Child(c, _) = d.1 { Some(name(c)) } else { None }).collect();
        let hers = l.has(|d| *d == Deed::Scarf);
        add(find(|d| matches!(d, Deed::Hers(Hers::End(_, _, true)))).map(|d| if let Deed::Hers(Hers::End(true, ..)) = d.1 { "It wore her scarf to the Heart, and home again.".into() } else { "It wore her scarf to the Heart, and stayed with you.".into() }));
        add(last(|d| matches!(d, Deed::Shield(_)), &|n, d| if hers { "It had lost Mina. It wouldn't lose you.".into() } else if let Deed::Shield(x) = d { format!("It stood between you and {} on night {n}.", who(*x)) } else { String::new() }));
        add(last(|d| matches!(d, Deed::Rescued(..)), &|_, d| if let Deed::Rescued(n, p) = d { format!("It waited {n} night{} in a cage {}. You came.", s(*n), at(*p)) } else { String::new() }));
        add(last(|d| matches!(d, Deed::Left(_)), &|_, d| if let Deed::Left(n) = d { format!("It waited {n} nights in a cage. Nobody came.") } else { String::new() }));
        add(last(|d| matches!(d, Deed::Grief(_, _, true)), &|_, d| if let Deed::Grief(x, rel, _) = d { format!("It saw you finish its {rel} {}, and stayed.", who(*x)) } else { String::new() }).filter(|_| mine));
        add(last(|d| matches!(d, Deed::Straw(true)), &|_, _| "It hid from everybody but Bly, and then from nobody.".into()));
        add(last(|d| matches!(d, Deed::Stole(_)), &|_, d| if let Deed::Stole(i) = d { format!("It stole your {i} back.") } else { String::new() }));
        add(last(|d| matches!(d, Deed::Took(_)), &|_, d| if let Deed::Took(i) = d { format!("It wore your {i} to the end.") } else { String::new() }).filter(|_| !l.has(|d| matches!(d, Deed::Returned(_)))));
        add(last(|d| matches!(d, Deed::Won(Goal::Elder, _)), &|n, _| format!("It stood beside you against the Elder of night {n}.")));
        add(last(|d| matches!(d, Deed::Crowned), &|n, _| format!("You let it go. It was the Elder of night {n}.")).filter(|_| l.spared() > 0));
        add((l.spared() > 0).then(|| last(|d| matches!(d, Deed::Felled(_)), &|n, _| format!("It brought you down on night {n}. You let it go."))).flatten());
        add((young.len() > 1).then(|| format!("{} of {}.", if she(id) { "Mother" } else { "Father" }, match &young[..] { [a, b] => format!("{a} and {b}"), [a, b, c] => format!("{a}, {b} and {c}"), all => format!("{}, {} the last", few(all.len()), all[all.len() - 1]) })));
        add((won > 2).then(|| format!("{} valleys at your side.", cap(&few(won)))));
        add(last(|d| matches!(d, Deed::Found(..)), &|_, d| if let Deed::Found(i, p) = d { format!("It dragged {} home from {}.", the(i), from(*p)) } else { String::new() }));
        add(last(|d| matches!(d, Deed::Strayed(..)), &|n, _| format!("It left on night {n}, and didn't look back.")));
        add(last(|d| matches!(d, Deed::Stood), &|_, _| "On the last night it stood with the Hart.".into()));
        add(last(|d| matches!(d, Deed::Came(_)), &|n, _| format!("It came to help you on night {n}.")));
        add(last(|d| matches!(d, Deed::Given(_)), &|_, d| if let Deed::Given(f) = d { format!("It keeps {} company.", f.name()) } else { String::new() }));
        add(last(|d| matches!(d, Deed::Freed(_) | Deed::Snare(_)), &|n, _| format!("You found it caught on night {n}, and set it free.")));
        add(l.deeds.first().and_then(|d| if let Deed::Born(a, b, true) = d.1 { Some(format!("Child of {} and {}. You chose them.", who(a), who(b))) } else { None }));
        add((l.spared() > 1).then(|| format!("You let it go {}.", times(l.spared()))));
        add(last(|d| matches!(d, Deed::Felled(_)), &|n, _| format!("It brought you down on night {n}.")));
        add(last(|d| matches!(d, Deed::Finished(_)), &|n, _| format!("It fought you until night {n}.")));
        add(last(|d| *d == Deed::Home, &|n, _| format!("It slept in your Den from night {n}.")));
        add(Some(format!("It was there from night {}.", l.deeds[0].0)));
        all
    }
}
