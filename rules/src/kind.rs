//! Who and what there is: people, beasts, what grows on them, and the words for all of it. No rules here.
use crate::*;
use serde::{Deserialize, Serialize};

/// A closed list of things, each known by its place in it.
macro_rules! kinds {
    ($(#[$m:meta])* $name:ident, $all:ident: $($v:ident),+ $(,)?) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        pub enum $name { $($v),+ }
        pub const $all: &[$name] = &[$($name::$v),+];
    };
}

kinds!(/// The body decides how a beast fights and what it leaves behind.
    Body, BODIES: Fox, Shell, Moth, Boar, Toad, Newt);
kinds!(/// What a beast can have learnt from you, and the first thing every body is born with. In the order of `Body`'s own.
    Gift, GIFTS: Swift, Shell, Wings, Tusks, Venom, Ember);
kinds!(/// How somebody loses HP.
    Way, WAYS: Arrow, Blow, Push, Fire, Poison, Kin);
kinds!(/// What grows for no reason.
    Wild, WILDS: TwoHeaded, Giant, Golden, Swollen, TwoHearted, Leeching, Glass, Moonmad);
kinds!(Class, CLASSES: Archer, Warden, Witch);
kinds!(Nature, NATURES: Coward, Hothead, Joker, Loyal, Greedy, Stubborn, Brave);
kinds!(/// What makes somebody different: six marks one earns, the weightiest first, then seven flaws one is born with.
    Quirk, QUIRKS: OtherHalf, Grudge, Hums, LuckyCoin, BigHands, Poacher,
    Sleepwalker, TooTall, OldWound, SweetTooth, WeakLungs, Superstitious, LightSleeper);
kinds!(/// Where on a person a part of a beast can grow.
    Place, PLACES: Head, Eyes, Back, Arm, Leg, Tail);
kinds!(/// Six for each class, the first of each is the one everybody of it has.
    Skill, SKILLS: Shoot, Pin, Watch, Volley, FireArrow, RopeArrow,
    Hammer, Heave, Roar, Stomp, Brace, Drag,
    Moonfire, Blaze, Dust, Switch, Frost, Hex);
kinds!(/// What a grown beast of each body can do besides biting.
    Trick, TRICKS: Pounce, Quake, Dust, Charge, Tongue, Blaze);
kinds!(/// What yours can do with all of it. Named when it has happened.
    Ruse, RUSES: Landslide, Goad, Avalanche, Backfire, Lullaby, Domino, Pyre, Undertow, Sleepwalk, SittingDuck, Feint, Ambush);
kinds!(/// What can stand at home. Each fallen Elder mends one, each lost expedition ruins the last.
    House, HOUSES: Den, Market, Forge, Tower);

impl Body {
    /// What every one of them is born with.
    pub fn gift(self) -> Gift {
        match self {
            Body::Fox => Gift::Swift,
            Body::Shell => Gift::Shell,
            Body::Moth => Gift::Wings,
            Body::Boar => Gift::Tusks,
            Body::Toad => Gift::Venom,
            Body::Newt => Gift::Ember,
        }
    }
    pub fn name(self) -> &'static str {
        ["Fox", "Shellback", "Moth", "Boar", "Toad", "Newt"][self as usize]
    }
    pub fn trick(self) -> Trick {
        TRICKS[self as usize]
    }
    /// HP, damage from and to, speed, steps, reach.
    pub fn base(self) -> (i32, i32, i32, i32, i32, i32) {
        match self {
            Body::Fox => (15, 2, 3, 8, 5, 1),
            Body::Shell => (21, 3, 5, 1, 3, 1),
            Body::Moth => (13, 1, 2, 6, 4, 4),
            Body::Boar => (19, 2, 4, 4, 4, 1),
            Body::Toad => (19, 1, 3, 2, 3, 4),
            Body::Newt => (18, 2, 3, 5, 4, 1),
        }
    }
    pub fn way(self) -> Way {
        if matches!(self, Body::Moth | Body::Toad) { Way::Arrow } else { Way::Blow }
    }
    /// Whom it goes for.
    pub fn wants(self) -> &'static str {
        ["Wants the weakest", "Wants the nearest", "Wants the most afraid", "Wants whoever stands in line", "Wants whoever stands alone", "Wants whoever stands with friends"][self as usize]
    }
    /// How yours can use all that.
    pub fn against(self) -> &'static str {
        [
            "It lands beside the one with the least HP. Then it is close: push it where you like",
            "The quake hits beasts too. Stand where its friends stand beside it",
            "The dust takes in beasts too. Let the most afraid of yours stand near them",
            "It runs into the first in its way, whoever that is. Put another beast there",
            "The tongue takes the first in its way, a beast too. Or stand together: it likes that least",
            "The line burns beasts too. Stand so that one of them is in it",
        ][self as usize]
    }
}
impl Trick {
    pub fn name(self) -> &'static str {
        ["Pounce", "Quake", "Dust", "Charge", "Tongue", "Blaze"][self as usize]
    }
    pub fn text(self) -> &'static str {
        [
            "Leaps 6 hexes over anything and bites harder",
            "Hits everybody beside it and pushes them",
            "Puts somebody to sleep, and beasts within 2 hexes of them",
            "Runs straight at the first in its way. Hits harder, pushes",
            "Pulls the first in its way to its side and bites",
            "Three hexes in a line burn",
        ][self as usize]
    }
}
impl Gift {
    /// The body that is born with it.
    pub fn body(self) -> Body {
        [Body::Fox, Body::Shell, Body::Moth, Body::Boar, Body::Toad, Body::Newt][self as usize]
    }
    pub fn name(self) -> &'static str {
        ["Swift", "Shelled", "Winged", "Tusked", "Venomous", "Fiery"][self as usize]
    }
    pub fn text(self) -> &'static str {
        ["2 more steps. Arrows do only half and don't stop it", "Takes half damage from blows", "Flies over all but rock. Can't be pushed while awake", "Hits 1 harder, pushes 1. Takes half from other beasts", "Its bite poisons. Poison can't hurt it", "Its bite burns. Takes half damage from fire"][self as usize]
    }
}
impl Way {
    /// What the wood grows against it.
    pub fn answer(self) -> Gift {
        [Gift::Swift, Gift::Shell, Gift::Wings, Gift::Ember, Gift::Venom, Gift::Tusks][self as usize]
    }
    pub fn name(self) -> &'static str {
        ["Arrows", "Blows", "Pushes", "Fire", "Poison", "Its own kind"][self as usize]
    }
}
impl Ruse {
    pub fn name(self) -> &'static str {
        ["Landslide", "Goad", "Avalanche", "Backfire", "Lullaby", "Domino", "Pyre", "Undertow", "Sleepwalk", "Sitting Duck", "Feint", "Ambush"][self as usize]
    }
    /// How it is done.
    pub fn text(self) -> &'static str {
        [
            "Push, pull or throw a beast into a pit.",
            "Get another beast into the way when the Boar charges.",
            "Stand so that a Shellback has a friend beside it when it makes its quake.",
            "Get another beast into the line that the Newt sets on fire.",
            "Let the Moth dust one of yours while another beast is within 2 hexes of them.",
            "Push a beast into a second one, and that one into a third. Two will do if the last one falls.",
            "Push or pull a beast through fire.",
            "Hit a beast that is in the water.",
            "Put a beast to sleep, then push it into the water or a pit.",
            "Pin a beast and hit it twice before its next turn, until half its HP is gone.",
            "Stand where a beast can only get to you through thorns.",
            "Let somebody watch. Their shot must stop a beast on the way to its trick.",
        ][self as usize]
    }
}
impl House {
    pub fn name(self) -> &'static str {
        ["Den", "Market", "Forge", "Tower"][self as usize]
    }
    /// Who lives there.
    pub fn who(self) -> &'static str {
        ["Bly", "Tamsin", "Orrin", "Edda"][self as usize]
    }
    /// What it does while it stands.
    pub fn text(self) -> &'static str {
        ["Six people live here instead of four", "Every evening three beast parts lie there, one is yours", "Before every fight: one hex of thorns, where you want it", "From home you see room one and both doors behind it"][self as usize]
    }
}
impl Wild {
    pub fn name(self) -> &'static str {
        ["Two-headed", "Giant", "Golden", "Swollen", "Two-hearted", "Leeching", "Glass", "Moonmad"][self as usize]
    }
    pub fn text(self) -> &'static str {
        [
            "Bites twice, two different people if it can",
            "8 more HP, 1 more damage, 1 step less",
            "Runs when first hurt. Leaves three parts",
            "Bursts when it falls: 4 to all beside it",
            "Falls once, and gets up with half its HP",
            "Heals half of what it bites",
            "Hits twice as hard, and is hit twice as hard",
            "2 more damage. Bites whoever is nearest, friend or not",
        ][self as usize]
    }
}
impl Class {
    pub fn name(self) -> &'static str {
        ["Archer", "Warden", "Witch"][self as usize]
    }
    /// HP, damage from and to, steps, reach.
    pub fn base(self) -> (i32, i32, i32, i32, i32) {
        [(20, 3, 5, 4, 5), (37, 3, 6, 4, 1), (29, 3, 5, 4, 5)][self as usize]
    }
    pub fn skills(self) -> &'static [Skill] {
        &SKILLS[self as usize * 6..][..6]
    }
}
impl Nature {
    pub fn name(self) -> &'static str {
        ["Coward", "Hothead", "Joker", "Loyal", "Greedy", "Stubborn", "Brave"][self as usize]
    }
    /// Every day.
    pub fn text(self) -> &'static str {
        ["1 more step", "1 more damage to a neighbour", "When they kill, everybody loses 1 fear", "Takes the hit for a neighbour on the Edge", "One more part when nobody got away", "The first 2 fear of a fight don't count", "At 10 fear, rises 2 times in 3"][self as usize]
    }
    /// And when they break.
    pub fn broken(self) -> &'static str {
        ["Runs from the beasts", "Strikes whoever is nearest, friend or not", "Laughs. Everybody gets 1 fear", "Walks to the weakest friend and stands there", "Counts coins and does nothing", "Does nothing at all", "Does nothing"][self as usize]
    }
}
impl Quirk {
    /// Earned, not born with.
    pub fn mark(self) -> bool {
        (self as usize) < 6
    }
    /// What earns it. Nothing for a flaw.
    pub fn how(self) -> Option<&'static str> {
        ["coming home from a lost fight", "going down to a beast that got away", "rising above their fear", "winning a fight on the Edge", "a kill with a push", "a kill of one that ran"].get(self as usize).copied()
    }
    pub fn name(self) -> &'static str {
        [
            "The Other Half", "Holds a Grudge", "Hums", "Lucky Coin", "Big Hands", "Poacher",
            "Sleepwalker", "Too Tall", "Old Wound", "Sweet Tooth", "Weak Lungs", "Superstitious", "Light Sleeper",
        ][self as usize]
    }
    pub fn text(self) -> &'static str {
        [
            "3 more damage while a friend is down or on the Edge",
            "Double damage to whatever got away once",
            "Friends beside them lose 1 fear a turn",
            "The first hit on the Edge never brings them down",
            "Pushes go 1 hex farther",
            "Double damage to whatever runs",
            "You can't choose where they start",
            "Moths and toads hit them for 1 more",
            "4 HP less",
            "At the fire the others heal 3 less",
            "1 step less",
            "Gets 1 fear for each wild beast in a fight",
            "Nothing puts them to sleep. Heals 4 less at the fire",
        ][self as usize]
    }
}
impl Place {
    pub fn name(self) -> &'static str {
        ["Head", "Eyes", "Back", "Arm", "Leg", "Tail"][self as usize]
    }
}
/// A part of a beast that a person can wear.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Part(pub Body, pub Place);
impl Part {
    pub fn all() -> impl Iterator<Item = Part> {
        BODIES.iter().flat_map(|&b| PLACES.iter().map(move |&p| Part(b, p)))
    }
    /// 0 to 35.
    pub fn number(self) -> usize {
        self.0 as usize * 6 + self.1 as usize
    }
    pub fn name(self) -> &'static str {
        [
            ["Fox Ears", "Fox Eyes", "Fox Mane", "Fox Claw", "Fox Paws", "Fox Tail"],
            ["Shell Cap", "Shell Eyes", "Shell Plate", "Shell Fist", "Shell Feet", "Shell Club"],
            ["Moth Feelers", "Moth Eyes", "Moth Wings", "Moth Hand", "Moth Feet", "Moth Tail"],
            ["Boar Tusks", "Boar Eyes", "Boar Bristles", "Boar Fist", "Boar Hooves", "Boar Tail"],
            ["Toad Mouth", "Toad Eyes", "Toad Glands", "Toad Tongue", "Toad Legs", "Tadpole Tail"],
            ["Newt Crest", "Newt Eyes", "Newt Scales", "Newt Hand", "Newt Feet", "Newt Tail"],
        ][self.0 as usize][self.1 as usize]
    }
    pub fn text(self) -> &'static str {
        [
            ["Your first hit each fight is critical", "Below half HP: 3 more damage", "After a kill, all heal 1 and lose 1 fear", "After a kill, act again", "After a kill, walk again. Your skills are ready", "Walk 2 hexes: your hit burns"],
            ["The first hit each fight does only 1", "Walk 1 hex at most: 2 more damage, 1 farther", "Walk 2 at most: you and neighbours take half", "First bite each round: hit back for 2", "Nothing moves you", "First hit each round: 2 to all beside you"],
            ["A friend is hit: the next hit on you does half", "Critical hits put it and all within 2 to sleep", "Fly over all but rock, 1 hex farther", "Whoever you hit bites for half next turn", "When you are hit, flutter 1 hex away", "Asleep, pinned or wet: hits do four times, not three"],
            ["Your hits push 1", "4 more on whoever hurt you last", "Whoever bites you is pushed 2", "Whoever you push or pull loses 8", "Walk 2 in a line: hit 2 harder and push 2 more", "After a push or pull, hit 4 harder next round"],
            ["Your hits pull 1", "Your hits on poisoned ones are critical", "Whoever bites you is poisoned", "Whoever you push or pull is poisoned", "When poison hurts, everybody's skills are ready", "When poison hurts, everybody heals 2"],
            ["Your hits set on fire", "Burning ones take double from all, and burn a turn longer", "Fire can't hurt you, whoever lit it", "Burning beasts burst when they fall: 8 to all others", "Beasts you walk past burn", "1 hex slower. Once: lose this, not your life"],
        ][self.0 as usize][self.1 as usize]
    }
}

kinds!(/// What one thing does and another waits for. Parts and skills go together by it.
    Tie, TIES: Fire, Poison, Held, Critical, Push, Many, Pain, Still);
impl Tie {
    /// Lies on a beast, so that a friend can make use of it.
    pub fn shared(self) -> bool {
        matches!(self, Tie::Fire | Tie::Poison | Tie::Held)
    }
}
impl Part {
    pub fn makes(self) -> Option<Tie> {
        use Tie::*;
        [
            [Some(Critical), None, None, None, None, Some(Fire)],
            [None; 6],
            [None, Some(Held), None, None, None, None],
            [Some(Push), None, Some(Push), None, Some(Push), None],
            [Some(Push), Some(Critical), Some(Poison), Some(Poison), None, None],
            [Some(Fire), None, None, None, Some(Fire), None],
        ][self.0 as usize][self.1 as usize]
    }
    pub fn wants(self) -> Option<Tie> {
        use Tie::*;
        [
            [None, Some(Pain), None, None, None, None],
            [None, Some(Still), Some(Still), Some(Pain), None, Some(Pain)],
            [None, Some(Critical), None, Some(Many), None, Some(Held)],
            [None, Some(Pain), Some(Pain), Some(Push), None, Some(Push)],
            [None, Some(Poison), Some(Pain), Some(Push), Some(Poison), Some(Poison)],
            [None, Some(Fire), Some(Fire), Some(Fire), None, None],
        ][self.0 as usize][self.1 as usize]
    }
}

/// What a skill can be pointed at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aim {
    Foe,
    /// Anybody but oneself.
    Anybody,
    /// Nobody. It happens where one stands.
    Me,
    /// A hex beside one, and on from there.
    Line,
}
impl Skill {
    pub fn class(self) -> Class {
        CLASSES[self as usize / 6]
    }
    pub fn name(self) -> &'static str {
        [
            "Shoot", "Pin", "Watch", "Volley", "Fire Arrow", "Rope Arrow",
            "Hammer", "Heave", "Roar", "Stomp", "Brace", "Drag",
            "Moonfire", "Blaze", "Dust", "Switch", "Frost", "Hex",
        ][self as usize]
    }
    /// What it does besides its damage.
    pub fn text(self) -> &'static str {
        [
            "Not at a neighbour",
            "It can't walk next turn, and every hit on it is critical",
            "Shoots the first beast to come near. Critical, and stops it",
            "Hits it and every beast beside it",
            "Sets it on fire",
            "Pulls it up to 4 hexes towards you",
            "Pushes it 1 hex away",
            "Throws a neighbour 2 hexes over your shoulder",
            "Beasts within 4 hexes go for you, and bite for half",
            "Hits every beast beside you and pushes each 1 hex",
            "Hits on you do half. Next turn you hit 3 harder",
            "Pulls somebody to your side",
            "Does 2 to everybody beside it as well, friends too",
            "Sets three hexes in a line on fire, friends too",
            "It sleeps 2 turns, or until a hit. That hit is critical",
            "You trade places. A beast can't walk next turn",
            "Pushes it 1 hex away. The ground there turns to ice",
            "Poisons it, and every hit on it does 2 more for 2 rounds",
        ][self as usize]
    }
    pub fn makes(self) -> &'static [Tie] {
        use {Skill::*, Tie};
        match self {
            Pin | Dust | Switch => &[Tie::Held, Tie::Critical],
            Volley | Moonfire => &[Tie::Many],
            Hex => &[Tie::Poison],
            FireArrow => &[Tie::Fire],
            Blaze => &[Tie::Fire, Tie::Many],
            Hammer | Heave | Frost | RopeArrow | Drag => &[Tie::Push],
            Stomp => &[Tie::Push, Tie::Many],
            Roar | Brace => &[Tie::Pain],
            Watch => &[Tie::Still],
            _ => &[],
        }
    }
    /// Turns until it can be used again.
    pub fn rest(self) -> i32 {
        [0, 3, 3, 2, 2, 2, 0, 2, 3, 3, 2, 2, 0, 3, 2, 2, 2, 3][self as usize]
    }
    pub fn aim(self) -> Aim {
        use Skill::*;
        match self {
            Watch | Roar | Stomp | Brace => Aim::Me,
            Heave | Drag | Switch => Aim::Anybody,
            Blaze => Aim::Line,
            _ => Aim::Foe,
        }
    }
    /// How near and how far.
    pub fn reach(self) -> (i32, i32) {
        [
            (2, 5), (2, 4), (0, 0), (2, 5), (2, 5), (2, 5),
            (1, 1), (1, 1), (0, 0), (0, 0), (0, 0), (2, 4),
            (1, 5), (1, 1), (1, 4), (1, 5), (1, 5), (1, 5),
        ][self as usize]
    }
    pub fn way(self) -> Way {
        use Skill::*;
        match self {
            Shoot | Pin | Watch | Volley | RopeArrow | Frost => Way::Arrow,
            FireArrow | Moonfire | Blaze => Way::Fire,
            Heave | Drag => Way::Push,
            _ => Way::Blow,
        }
    }
    /// Its damage, for somebody whose own is `lo` to `hi`. Nothing for a skill that doesn't hurt.
    pub fn harm(self, lo: i32, hi: i32) -> Option<(i32, i32)> {
        use Skill::*;
        let (a, b) = match self {
            Shoot | Hammer | Moonfire | FireArrow => (lo, hi),
            Stomp => (lo, hi - 1),
            Volley | Watch => (lo + 1, hi + 1),
            Heave => (FIST, FIST),
            Blaze => (lo + 2, lo + 2),
            Pin | Frost => (lo - 1, hi - 1),
            RopeArrow => (lo - 1, lo),
            Drag => (lo - 1, lo - 1),
            _ => return None,
        };
        Some((a.max(1), b.max(a).max(1)))
    }
}

/// Somebody who goes down.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Person {
    pub id: u32,
    /// Its place in `PEOPLE`.
    pub name: u8,
    pub class: Class,
    /// 0 to 2: which of the painted ones of this class.
    pub look: u8,
    pub nature: Nature,
    /// One for life: the first thing that happened to them.
    pub mark: Option<Quirk>,
    pub flaw: Quirk,
    /// The first is always the first of the class. The fourth comes with the first camp.
    pub skills: [Option<Skill>; 4],
    pub parts: [Option<Body>; 6],
    pub hp: i32,
    pub fear: i32,
    pub broken: bool,
    /// Went down, and what hurt them last. 4 HP less until they stay home for one expedition.
    pub wound: Option<Way>,
    pub dead: bool,
    /// Expeditions they have come back from, and beasts they have killed.
    pub trips: u8,
    pub kills: u16,
    /// In how many fights they did each ruse, in the order of `RUSES`.
    pub ruses: [u8; 12],
    /// The one they are called by: `second`.
    pub nick: Option<Ruse>,
}
pub const PEOPLE: [&str; 27] = [
    "Wren", "Bram", "Hazel", "Ansel", "Berta", "Corin", "Dorrit", "Emmet", "Freya", "Gil", "Hilde", "Isolde", "Jory", "Kit", "Lotte", "Milo", "Nora", "Osric",
    "Petra", "Quint", "Runa", "Selma", "Tilda", "Ulric", "Viola", "Wyn", "Yorick",
];
/// Whether a name goes with the face painted for a look. Kit and Wyn go with every one.
pub fn suits(name: u8, class: Class, look: u8) -> bool {
    let man = matches!((class, look), (Class::Archer, 1) | (Class::Warden, 0 | 2) | (Class::Witch, 2));
    match PEOPLE[name as usize] {
        "Kit" | "Wyn" => true,
        "Bram" | "Ansel" | "Corin" | "Emmet" | "Gil" | "Jory" | "Milo" | "Osric" | "Quint" | "Ulric" | "Yorick" => man,
        _ => !man,
    }
}
impl Person {
    pub fn new(id: u32, name: u8, class: Class, look: u8, rng: &mut Dice) -> Self {
        let mut free: Vec<Skill> = class.skills()[1..].to_vec();
        rng.shuffle(&mut free);
        free.truncate(2);
        free.sort();
        let mut p = Self {
            id, name, class, look, nature: NATURES[rng.pick(7)], mark: None, flaw: QUIRKS[6 + rng.pick(7)], skills: [Some(class.skills()[0]), Some(free[0]), Some(free[1]), None],
            parts: [None; 6], hp: 0, fear: 0, broken: false, wound: None, dead: false, trips: 0, kills: 0, ruses: [0; 12], nick: None,
        };
        p.hp = p.max_hp();
        p
    }
    pub fn name(&self) -> &'static str {
        PEOPLE[self.name as usize % PEOPLE.len()]
    }
    /// The ruse they have done most, twice at least. It changes only when another one gets ahead.
    pub fn second(&self) -> Option<Ruse> {
        self.nick
    }
    /// "Bram", and later "Bram Landslide".
    pub fn called(&self) -> String {
        self.second().map_or(self.name().into(), |r| format!("{} {}", self.name(), r.name()))
    }
    /// They have done this one in a fight.
    pub fn did(&mut self, r: Ruse) {
        let n = &mut self.ruses[r as usize];
        *n = n.saturating_add(1);
        let n = *n;
        if n > 1 && self.nick.is_none_or(|o| n > self.ruses[o as usize]) { self.nick = Some(r) }
    }
    pub fn max_hp(&self) -> i32 {
        self.class.base().0 - 4 * (self.is(Quirk::OldWound) as i32 + self.wound.is_some() as i32)
    }
    pub fn is(&self, q: Quirk) -> bool {
        self.mark == Some(q) || self.flaw == q
    }
    pub fn has(&self, p: Part) -> bool {
        self.parts[p.1 as usize] == Some(p.0)
    }
    pub fn worn(&self) -> impl Iterator<Item = Part> + use<> {
        let all = self.parts;
        PLACES.iter().filter_map(move |&p| all[p as usize].map(|b| Part(b, p)))
    }
}

/// Where a beast was since the last night.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Today {
    Unmet,
    /// You fought it and it got away.
    Away,
    /// You saw it and took the other way.
    Passed,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Beast {
    pub id: u32,
    pub body: Body,
    /// What it has learnt, besides what its body is born with.
    pub gift: Option<Gift>,
    pub wild: Option<Wild>,
    /// Nights it has lived.
    pub age: i32,
    /// How often it got away from you. Whoever did has a name.
    pub away: u8,
    pub today: Today,
    /// HP it lost to you since the last night, by way.
    pub hurt: [i32; 6],
    pub mother: Option<u32>,
    /// The last of your people it has killed, by the number of the name.
    pub killed: Option<u8>,
    /// It leads the wood and wears the crown.
    pub elder: bool,
    /// What you did to it on the last day it got away: it carries the mark.
    pub scar: Option<Way>,
}
/// Nights until a beast is grown, and until it is old.
pub const GROWN: i32 = 1;
pub const OLD: i32 = 3;
impl Beast {
    pub fn new(id: u32, body: Body) -> Self {
        Self { id, body, gift: None, wild: None, age: 0, away: 0, today: Today::Unmet, hurt: [0; 6], mother: None, killed: None, elder: false, scar: None }
    }
    /// 0 young, 1 grown, 2 old.
    pub fn stage(&self) -> usize {
        (self.age >= GROWN) as usize + (self.age >= OLD) as usize
    }
    pub fn has(&self, g: Gift) -> bool {
        self.body.gift() == g || self.gift == Some(g)
    }
    /// Only whoever got away or has killed has one.
    pub fn named(&self) -> bool {
        self.away > 0 || self.killed.is_some()
    }
    pub fn name(&self) -> String {
        name(self.id)
    }
    /// "Two-headed Swift Boar".
    pub fn kind(&self) -> String {
        let words = [self.wild.map(Wild::name), self.gift.map(Gift::name), Some(self.body.name())];
        words.into_iter().flatten().collect::<Vec<_>>().join(" ")
    }
    /// The way it was hurt most.
    pub fn sore(&self) -> Option<Way> {
        WAYS.iter().copied().filter(|&w| self.hurt[w as usize] > 0).max_by_key(|&w| (self.hurt[w as usize], std::cmp::Reverse(w)))
    }
}
const NAMES: [&str; 60] = [
    "Pip", "Bramble", "Soot", "Honey", "Wisp", "Brindle", "Oat", "Vesper", "Reed", "Tansy", "Flint", "Moss", "Juniper", "Ash", "Pebble",
    "Dusk", "Fern", "Bean", "Thistle", "Fennel", "Clover", "Ember", "Hush", "Sorrel", "Beetle", "Dawn", "Nettle", "Briar", "Marrow", "Tuck",
    "Sloe", "Grit", "Willow", "Smoke", "Plum", "Burr", "Lark", "Gale", "Rust", "Ivy", "Onyx", "Peat", "Sedge", "Quill", "Tarn", "Umber",
    "Vetch", "Marl", "Yarrow", "Zinnia", "Cinder", "Drift", "Elm", "Frost", "Gorse", "Heath", "Inky", "Jute", "Kelp", "Loam",
];
pub fn name(id: u32) -> String {
    let n = NAMES[id as usize % NAMES.len()];
    match id as usize / NAMES.len() {
        0 => n.into(),
        k => format!("{n} {}", ["II", "III", "IV", "V"][(k - 1).min(3)]),
    }
}
/// The ids of people begin here, those of beasts below.
pub const FOLK: u32 = 1_000_000;
