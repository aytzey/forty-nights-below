//! The people on the antlers: what they think of you, what they tell you, and what they call out when you come home.
use crate::*;
use serde::{Deserialize, Serialize};

/// Mina's own beast, by its body. No other beast has one of these names.
pub const CUBS: [&str; 6] = ["Crumb", "Dumpling", "Lint", "Truffle", "Puddle", "Match"];
impl Hunter {
    /// It wears Mina's scarf.
    pub fn minas(&self) -> bool {
        CUBS.get(self.body as usize).is_some_and(|n| *n == self.name)
    }
}
impl Item {
    /// It comes from her chest. Nobody takes it from you.
    pub fn minas(&self) -> bool {
        self.name.starts_with("Mina's ")
    }
}
/// Mina's beast this winter. It knew her before it knew you.
pub(crate) fn minas(seed: u64, next: &mut u32) -> Hunter {
    let body = BODIES[Dice(seed ^ 0x6d69_6e61).pick(6)];
    Hunter { name: CUBS[body as usize].into(), known: true, ..wild(1, next, &mut Dice(seed), &[body]) }
}

/// What has happened since you last sat at home. People talk about it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Since {
    pub valleys: i32,
    /// Who brought you down.
    pub foe: Option<Hunter>,
    pub spared: Vec<Hunter>,
    pub finished: Vec<Hunter>,
    /// The Elder you met, and whether you let it live.
    pub elder: Option<(Hunter, bool)>,
    /// Born of parents you chose, and its mother's name.
    pub child: Option<(Hunter, String)>,
    /// Somebody new came home with you.
    pub kin: Option<Hunter>,
    pub tale: Option<(Tale, usize)>,
    pub goal: Option<Goal>,
    pub failed: bool,
    pub tinker: bool,
    pub page: bool,
    /// Chests you left standing.
    pub left: usize,
    /// Amber you brought, and whether a sack was lost.
    pub took: i32,
    pub lost: bool,
    pub limps: bool,
    pub built: Option<House>,
    pub slept: bool,
}
/// How the last winter went.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Last {
    pub hero: Class,
    pub night: i32,
    pub won: bool,
    pub mercy: bool,
    /// It ended before the Hart.
    pub hart: bool,
    pub beast: Option<String>,
}
/// What stays in people's heads from one winter to the next.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Past {
    /// Lines you have heard, by their mark.
    pub said: Vec<u32>,
    /// How far everybody has told you their story, 0 to 3. The end is asked again every winter.
    pub heard: [u8; 4],
    /// What you said to each of them at the end, 1 or 2.
    pub ends: [u8; 4],
    pub last: Option<Last>,
}
/// Everybody at home, and how you stand with them.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct People {
    /// 0 to 3.
    pub trust: [u8; 4],
    /// Whose trust you have earned with a deed since you last set out.
    pub deed: [bool; 4],
    /// How each story ended this winter, 1 or 2.
    pub vow: [u8; 4],
    /// Somebody has told you something tonight. One story a night.
    pub told: bool,
    /// The small wishes of the first evenings, one after the other. 0 when they are over.
    pub wish: u8,
    /// Three things in Mina's chest.
    pub chest: Vec<Item>,
    /// Her beast is out on its first errand.
    pub dig: bool,
    /// Orrin's first piece costs nothing.
    pub gift: bool,
    /// The big one Bly hides, and whether you sent it away.
    pub straw: Option<(Hunter, bool)>,
    /// Who calls out to you when you come up, and the mark of what everybody has to say.
    pub calls: Vec<Folk>,
    pub marks: Vec<u32>,
    pub since: Since,
    pub past: Past,
}
/// What an answer brings you. You see it before you give it.
#[derive(Clone, Debug, PartialEq)]
pub enum Gives {
    Trust,
    Amber(i32),
    Tool(Tool),
    Parts(Gift, i32),
    Item(Item),
    /// A beast that will help you once.
    Friend,
    /// Something that lasts until this winter ends.
    Vow(&'static str),
}
impl Gives {
    pub fn text(&self, f: Folk) -> String {
        match self {
            Gives::Trust => format!("{} trusts you more.", f.name()),
            Gives::Amber(n) => format!("{n} amber."),
            Gives::Tool(t) => { let one = t.one(); format!("{}{}.", one[..1].to_uppercase(), &one[1..]) }
            Gives::Parts(g, n) => format!("{n} x {}.", part_name(*g).to_lowercase()),
            Gives::Item(i) => format!("{}.", i.name),
            Gives::Friend => "It will help you once.".into(),
            Gives::Vow(s) => s.to_string(),
        }
    }
}
pub struct Chapter {
    pub says: Vec<String>,
    /// What you can answer, what it brings, and what they say to that.
    pub ways: [(&'static str, Gives, &'static str); 2],
}
/// What makes each of them trust you, besides filling what they ask for.
pub const LIKES: [&str; 4] = [
    "Edda trusts whoever brings her a page of Mina's.",
    "Orrin trusts whoever builds.",
    "Tamsin trusts whoever buys.",
    "Bly trusts whoever spares two on one trip.",
];
/// The lasting end of every story, by what you say.
pub const VOWS: [[&str; 2]; 4] = [
    ["The bell rings: the dark comes a turn later.", "It waits for you: a fall costs one night."],
    ["The nails are out: the Hart won't shake its crown.", "His fire goes with you: a fire pot on every trip."],
    ["The Hart rises: you get 3 nights back.", "Whenever you come home, one thing off her shelf is free."],
    ["Bly sits up with them: your beasts never limp.", "It comes home with you: grown, with two gifts."],
];
/// What Mina's beast digs up for you on its first errand.
pub const DIG: i32 = 30;

impl Run {
    pub fn vow(&self, f: Folk) -> u8 {
        self.folk.vow[f as usize]
    }
    /// Mina's beast, wherever it is.
    pub fn minas(&self) -> Option<&Hunter> {
        self.beast.iter().chain(&self.other).map(|b| &b.0).chain(self.home.den.iter().map(|k| &k.h)).chain(self.home.away.iter().map(|a| &a.h)).find(|h| h.minas())
    }
    pub(crate) fn trust(&mut self, f: Folk) {
        let t = &mut self.folk.trust[f as usize];
        *t = (*t + 1).min(3);
    }
    /// Something they like. It counts once between two trips.
    pub(crate) fn deed(&mut self, f: Folk) {
        if !std::mem::replace(&mut self.folk.deed[f as usize], true) { self.trust(f) }
    }
    /// The next part of somebody's story, if they are ready to tell it.
    pub fn scene(&self, f: Folk) -> Option<Chapter> {
        let (n, i) = (self.folk.past.heard[f as usize], f as usize);
        // The first evening is for the wishes. Whoever lets them wait gets to hear the stories all the same.
        if self.folk.told || self.folk.wish > 0 && self.home.visits < 3 || !matches!(self.stage, Stage::Home) || self.folk.trust[i] < n || n > 2 && self.vow(f) > 0 { return None; }
        let again = n > 2 && self.folk.past.ends[i] > 0;
        let made = |slot, line: Line, name: &str, past: &str| Item { name: name.into(), slot, blood: GIFTS[(self.seed % 6) as usize], power: 2, lines: vec![(line, line.size(2)), (Line::Health, Line::Health.size(1))], past: past.into() };
        let vow = |k: usize| Gives::Vow(VOWS[i][k]);
        let (says, ways): (&[&str], _) = match (f, n) {
            (Folk::Edda, 0) => (
                &["You keep looking up at my tower. Everybody does.", "Mina rang that bell from the day she could reach the rope. I'm old. I'd like somebody to know where my teeth are, and the cakes, and one other thing."],
                [("What other thing?", Gives::Trust, "Not tonight. But it's good to be asked."),
                 ("Where are the cakes?", Gives::Tool(Tool::Cake), "Behind the flour. Take one. They're from last winter.")],
            ),
            (Folk::Edda, 1) => (
                &["My grandfather wrote on the first beam of this village. He told me never to read it. So I dusted it for seventy years.", "Now I want to know, and my eyes are gone. Read it to me. Slowly."],
                [("\"It carried us because we asked. We never asked again.\"", Gives::Trust, "So he knew. And he let us hammer on. Thank you. It's better to hear it than to guess."),
                 ("\"All is well. Love, Grandfather.\"", Gives::Amber(20), "He never wrote a kind word in his life. But you read nicely. Here, for the trouble.")],
            ),
            (Folk::Edda, 2) => (
                &["The night before the bell fell silent, Mina coughed until morning. So I climbed up and took the clapper out. One night's sleep. That's all I wanted for her.", "She woke up, heard nothing, and went down to see why. It's under my pillow. I haven't slept on it once."],
                [("You wanted her to sleep. That's no crime.", Gives::Trust, "No. It's only the worst thing I ever did."),
                 ("You should have told us.", Gives::Item(made(Slot::Charm, Line::Lamp, "Edda's Bell Rope", "Edda kept it round her wrist.")), "I should. Take the rope, then. I can't look at it.")],
            ),
            (Folk::Edda, _) => (
                if again { &["Another winter, and the clapper's back under my pillow. Don't ask me how.", "Same question. You know both answers by now."] }
                else { &["Here it is. Heavier than I remembered. Or I'm lighter.", "I could hang it back. Or somebody goes to its ear and simply asks, the way he did. Whatever you say, I'll climb up with you."] },
                [("Hang it back. Ring.", vow(0), "Hear that? That's my girl's bell. She'll know we're up."),
                 ("Leave it. We'll ask.", vow(1), "It breathed. Did you feel it? Seventy years, and nobody asked.")],
            ),
            (Folk::Orrin, 0) => (
                &["Four thousand one hundred and twelve. That's how many nails hold us up here. I made every one.", "I don't sleep, so I count them. One of them sings when the wind's wrong. Hold the lamp for me?"],
                [("Hold the lamp.", Gives::Trust, "Left of the stair. There. It isn't singing. It's wet."),
                 ("I leave at dawn. Any oil to spare?", Gives::Tool(Tool::Oil), "Always. It's for lamps. Don't drink it.")],
            ),
            (Folk::Orrin, 1) => (
                &["I pulled it. Just the one. Look: amber, all along it, warm as soup.", "Tamsin pays good money for what sits on my nails. Tell me that's a coincidence."],
                [("It cries where we hammered.", Gives::Trust, "I thought so. I've thought so for eleven years. I needed somebody else to say it."),
                 ("I'll take that amber, then.", Gives::Amber(25), "Take it. I don't want it in my shop.")],
            ),
            (Folk::Orrin, 2) => (
                &["I pulled twelve more last night. Then the floor under my bed came down. I was in the bed.", "So that's how it is. They hurt it, and they hold us. And they're good nails. That's the worst of it."],
                [("They are good nails. You didn't know.", Gives::Trust, "No. But I didn't ask either. Hand me that rope."),
                 ("Then make something better of them.", Gives::Item(made(Slot::Hand, Line::Slam, "Twelve Old Nails", "Orrin pulled them himself.")), "Twelve nails, one glove. Hit somebody who deserves it.")],
            ),
            (Folk::Orrin, _) => (
                if again { &["Four thousand one hundred and twelve again. I hammered them all back in spring. I know.", "So. Ropes, or nails? You've seen both."] }
                else { &["I've got rope for every house now. We'd hang here like washing, but we'd hang.", "Or the nails stay in, and I keep my fire going for you. You're the one who goes down there. Say it."] },
                [("Pull them. All of them.", vow(0), "Four thousand one hundred and eleven. One I'm keeping. A man needs something to count."),
                 ("Keep them. I need your fire.", vow(1), "Then take it with you. A pot of it, every trip. And don't tell me how I sleep.")],
            ),
            (Folk::Tamsin, 0) => (
                &["You've seen the cart behind my stall. Packed, greased, ready to go. It's been ready for nine years.", "Go where? Down? Ask me something easier."],
                [("Why nine years?", Gives::Trust, "My brother went down to sell one kettle. He said he'd be back for me."),
                 ("What's in it?", Gives::Tool(Tool::Smoke), "Samples. Here. Now you haven't seen it.")],
            ),
            (Folk::Tamsin, 1) => (
                &["This is what the village owes me. Edda, eleven years of flour. Orrin, iron. Bly, one coat button.", "I write it all down. I never ask for it. If you tell anybody, I'll put you in it."],
                [("Why write it down, then?", Gives::Trust, "So that somebody knows who had what. Who sat at whose table. If we go under, that's us, in ink."),
                 ("You owe me something too.", Gives::Amber(25), "Cheek. I like it. It's going in the book.")],
            ),
            (Folk::Tamsin, 2) => (
                &["Mind the step. My cellar. Nine barrels of amber, and at night they hum. I've told everybody it's the wind.", "My grandmother hummed like that. Over a child that wouldn't stop crying."],
                [("Then you know what it is.", Gives::Trust, "Tears. I've sold them by the pound, and I gave change."),
                 ("It's amber. Sell it.", Gives::Amber(40), "That's what I said too, the first year. Here's your share.")],
            ),
            (Folk::Tamsin, _) => (
                if again { &["Nine barrels. They fill up again, you know. That's rather the point.", "Same choice as last time. I've already got my sleeves up."] }
                else { &["Nine barrels. I could pour them back where they came from.", "Or I spend it, every drop, on the people in my book. I've done the sums for both. They don't help."] },
                [("Pour it back.", vow(0), "Look at me. The richest woman on an antler, emptying buckets."),
                 ("Spend it here.", vow(1), "One thing off the shelf, every time you come up. Free. Write that down, I'll never say it again.")],
            ),
            (Folk::Bly, 0) => (
                &["This isn't my coat. It's Jory's. He's my brother. He went down three winters ago.", "I'm growing into it, so that it fits when he's back. Wait. Then it won't fit him."],
                [("Keep it warm for him.", Gives::Trust, "I do. I sleep in it. It's nearly all me now, the smell, but the collar's still him."),
                 ("What's in the pockets?", Gives::Tool(Tool::Bait), "String, a button, and what hares like. You can have what hares like.")],
            ),
            (Folk::Bly, 1) => (
                &["It's nothing. Somebody bit me. It was my fault, I put my hand where it was sleeping.", "Don't tell Edda. She'll say they're wild. They aren't. Nobody asks them, that's all."],
                [("Show me how you hold out your hand.", Gives::Trust, "Low. And you look at the floor. And then you wait. Nobody ever waits."),
                 ("Did it leave you anything?", Gives::Parts(Gift::Tusks, 2), "Two teeth! You can have them. I've got the holes.")],
            ),
            (Folk::Bly, 2) => (
                &["Promise first. There's one under the straw, right at the back. A big one. It came up the stairs all by itself.", "It's hurt, and it's hiding. From you, I think. You smell like where it got hurt."],
                [("Then I'll sit with it tonight.", Gives::Trust, "You're too close. A bit back. There. Now wait."),
                 ("It can't stay here.", Gives::Friend, "Then I'll tell it who let it go. It'll remember. They do.")],
            ),
            (Folk::Bly, _) => (
                if again { &["It's back! The one from under the straw. It walked right in and lay down.", "I asked it what it wants. It looked at you."] }
                else if self.folk.straw.as_ref().is_some_and(|s| s.1) { &["It came back. The one you sent away. All the stairs again, and into my bed. It wears a rag round its neck. That's the lining of this coat.", "So Jory wasn't alone down there. It was with him. All the way, I think. Isn't that good?"] }
                else { &["The one from under the straw came to my bed tonight. It wears a rag round its neck. That's the lining of this coat.", "So Jory wasn't alone down there. It was with him. All the way, I think. Isn't that good?"] },
                [("It should stay with you.", vow(0), "We'll sit up with yours, it and me. Nobody's going to limp here."),
                 ("Ask it to come with me.", vow(1), "It says yes. That was a yes. Bring it back sometimes?")],
            ),
        };
        Some(Chapter { says: says.iter().map(|s| s.to_string()).collect(), ways })
    }
    pub fn answer(&mut self, f: Folk, i: usize) {
        let Some(s) = self.scene(f) else { return };
        let Some((_, gives, _)) = s.ways.into_iter().nth(i) else { return };
        self.folk.told = true;
        if f == Folk::Bly && self.folk.past.heard[3] == 2 { self.folk.straw = Some((self.hidden(), i == 1)) }
        let heard = &mut self.folk.past.heard[f as usize];
        *heard = (*heard + 1).min(3);
        match gives {
            Gives::Trust => self.trust(f),
            Gives::Amber(n) => self.home.amber += n,
            Gives::Tool(t) => self.pocket(t),
            Gives::Parts(g, n) => self.home.parts[g as usize] += n,
            Gives::Item(item) => self.home.stash.push(item),
            Gives::Friend => {
                let h = self.folk.straw.as_ref().unwrap().0.clone();
                self.echo(Echo { twist: Twist::Friend, why: format!("Bly told {} who let it go.", h.name), who: Some(h) });
            }
            Gives::Vow(_) => {
                (self.folk.vow[f as usize], self.folk.past.ends[f as usize]) = (i as u8 + 1, i as u8 + 1);
                match (f, i) {
                    (Folk::Tamsin, 0) => {
                        self.rewind();
                        self.home.trips.clear();
                        self.offers_below();
                    }
                    (Folk::Tamsin, _) => {
                        self.home.treat = true;
                    }
                    (Folk::Bly, _) => {
                        // It is up here now, so it waits for you nowhere else.
                        let h = self.folk.straw.take().map_or_else(|| self.hidden(), |s| s.0);
                        let waits = |e: &Echo| e.who.as_ref().is_some_and(|w| w.id == h.id);
                        self.echoes.retain(|e| !waits(e));
                        self.home.trips.iter_mut().flat_map(|t| &mut t.stops).filter(|s| s.echo.as_ref().is_some_and(waits)).for_each(|s| s.echo = None);
                        if i == 1 {
                            self.root(vec![h.blood()]);
                            // It sleeps in Bly's bed, however full the Den is.
                            self.take_in(Hunter { level: h.level.max(self.tier()), ..h });
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    /// The big one under Bly's straw.
    fn hidden(&mut self) -> Hunter {
        let mut h = wild(self.tier().max(GROWN), &mut self.next, &mut self.rng, &BODIES);
        let mut more: Vec<Gift> = GIFTS.into_iter().filter(|&g| g != h.body.gift()).collect();
        self.rng.shuffle(&mut more);
        (h.gift, h.second, h.known) = (Some(more[0]), Some(more[1]), true);
        self.tree.push(h.clone());
        h
    }

    // ---- the first evenings

    /// Mina's chest: one thing for the hand, one for the back, one for the neck.
    pub(crate) fn unlock(&mut self) {
        let mut rng = Dice(self.seed ^ 0x6368_6573);
        let first = rng.pick(6);
        let pools = [
            (Slot::Hand, "Climbing Gloves", [[Line::Reach, Line::Opener], [Line::Slam, Line::Punish], [Line::Punish, Line::Opener]]),
            (Slot::Coat, "Winter Coat", [[Line::Guard, Line::Health], [Line::Skin, Line::Soles], [Line::Feast, Line::Health]]),
            (Slot::Charm, "Whistle", [[Line::Haste, Line::Feast], [Line::Lamp, Line::Fang], [Line::Fang, Line::Nurse]]),
        ];
        self.folk.chest = pools.into_iter().enumerate().map(|(i, (slot, name, lines))| Item {
            name: format!("Mina's {name}"), slot, blood: GIFTS[(first + i) % 6], power: 1,
            lines: lines[rng.pick(3)].map(|l| (l, l.size(1))).to_vec(), past: "She left it behind so that it wouldn't get wet.".into(),
        }).collect();
    }
    /// One of the three is yours, and you put it on. The others stay hers.
    pub fn unpack_chest(&mut self, i: usize) {
        if self.folk.wish != 1 || i >= self.folk.chest.len() { return; }
        let item = self.folk.chest.swap_remove(i);
        self.folk.chest.clear();
        self.home.stash.extend(self.hero.dress(item));
        self.folk.wish = 2;
    }
    /// Whose wish it is now, and whether it can be done.
    pub fn wish(&self) -> Option<(Folk, bool)> {
        match self.folk.wish {
            1 => Some((Folk::Edda, true)),
            2 => Some((Folk::Bly, !self.folk.dig && self.home.away.iter().all(|a| !a.h.minas()))),
            3 => Some((Folk::Orrin, self.home.amber >= BUILD[0])),
            4 => Some((Folk::Tamsin, true)),
            5 => Some((Folk::Orrin, true)),
            _ => None,
        }
    }
    /// Mina's beast knows where the amber lies. One night, and nothing bites there.
    pub fn send_cub(&mut self) {
        if self.folk.wish != 2 || self.folk.dig { return; }
        let hers = |b: &Option<(Hunter, bool)>| b.as_ref().is_some_and(|b| b.0.minas());
        let cub = match () {
            _ if hers(&self.beast) => self.beast.take().map(|b| b.0),
            _ if hers(&self.other) => self.other.take().map(|b| b.0),
            _ => self.home.den.iter().position(|k| k.h.minas()).map(|i| self.home.den.remove(i).h),
        };
        let Some(h) = cub else { return };
        let errand = Errand { job: Job::Amber, land: 0, nights: 1, risk: 0, likes: h.body.gift() };
        self.home.away.push(Away { h, errand, back: self.night + 1 });
        self.folk.dig = true;
    }
    /// It is back from there, with the amber in its mouth.
    pub(crate) fn dug(&mut self, h: Hunter) {
        self.folk.dig = false;
        self.home.amber += DIG;
        self.home.tidings.push(Tiding { who: Some(h.clone()), text: format!("{} dug up {DIG} amber, and mud.", h.name), got: None, good: true });
        self.note(h.id, Deed::Dug(DIG, 0));
        if self.beast.is_none() { self.beast = Some((h, false)) } else { self.home.den.push(Kin { h, tired: 0 }) }
        self.trust(Folk::Bly);
        self.folk.wish = if self.home.level(House::Forge) > 0 { 4 } else { 3 };
    }
    /// Which parts Tamsin bought and can't get rid of.
    pub fn leftover(&self) -> Gift {
        let cub = self.minas().map(|h| h.body.gift());
        (0..6).map(|i| GIFTS[(self.seed as usize / 6 + i) % 6]).find(|g| Some(*g) != cub).unwrap()
    }
    /// Tamsin's two parts, and Orrin will work them for nothing.
    pub fn take_leftover(&mut self) {
        if self.folk.wish != 4 { return; }
        self.home.parts[self.leftover() as usize] += 2;
        (self.folk.wish, self.folk.gift) = (5, true);
        self.trust(Folk::Tamsin);
    }

    // ---- what they call out

    /// A fight is over: this is what there is to tell about it.
    pub(crate) fn recall(&mut self, f: &Fight, o: Outcome) {
        let s = &mut self.folk.since;
        s.valleys += 1;
        s.spared.extend(f.spared.iter().filter(|h| h.body != Body::Hart).cloned());
        s.finished.extend(f.finished.iter().cloned());
        s.left += if o == Outcome::Goal { f.chests.len() } else { 0 };
        s.failed = o == Outcome::Failed;
        s.foe = f.last.filter(|_| o == Outcome::Dead).and_then(|id| f.unit(id)).map(|u| u.hunter.clone());
        s.lost = o == Outcome::Dead && !self.sack.empty();
        if o == Outcome::Goal { s.goal = Some(f.board.goal) }
        if f.board.goal == Goal::Elder && o == Outcome::Goal {
            s.elder = f.first.and_then(|id| f.spared.iter().map(|h| (h, true)).chain(f.finished.iter().map(|h| (h, false))).find(|h| h.0.id == id)).map(|(h, kind)| (h.clone(), kind));
        }
        if s.spared.len() > 1 { self.deed(Folk::Bly) }
    }
    /// Everybody thinks of something to say, and the two with the most to tell call it out.
    pub(crate) fn call_out(&mut self) {
        let mut rng = Dice(self.seed ^ (self.home.visits as u64) << 20 ^ self.night as u64);
        let mut all: Vec<(Folk, u8, u32, String)> = vec![];
        for f in FOLK {
            let fit: Vec<&Line_> = LINES.iter().filter(|l| l.0 == f && l.2(self)).collect();
            // Nothing is said twice until everything that fits has been said.
            let mut new: Vec<&Line_> = fit.iter().copied().filter(|l| !self.folk.past.said.contains(&line_mark(l.3))).collect();
            if new.is_empty() {
                let old: Vec<u32> = fit.iter().map(|l| line_mark(l.3)).collect();
                self.folk.past.said.retain(|m| !old.contains(m));
                new = fit;
            }
            let top = new.iter().map(|l| l.1).max().unwrap_or(0);
            new.retain(|l| l.1 == top);
            let l = new[rng.pick(new.len())];
            all.push((f, l.1, line_mark(l.3), self.fill(l.3)));
        }
        self.home.talk = all.iter().map(|l| l.3.clone()).collect();
        self.folk.marks = all.iter().map(|l| l.2).collect();
        rng.shuffle(&mut all);
        all.sort_by_key(|l| std::cmp::Reverse(l.1));
        self.folk.calls = all.iter().take(if self.folk.since.slept { 1 } else { 2 }).map(|l| l.0).collect();
        if self.folk.wish == 1 && self.home.visits == 1 && !self.folk.since.slept && let Some(cub) = self.minas().map(|h| h.name.clone()) {
            // The first evening belongs to the scarf.
            let fell = self.folk.since.foe.is_some();
            self.home.talk[0] = if fell { format!("{cub} dragged you up here. Every step, I heard it. And that's Mina's scarf.") } else { "That's Mina's scarf. I knitted it. Where did you find this one?".into() };
            self.folk.marks[0] = 0;
            self.folk.calls = vec![Folk::Edda];
        }
        for f in self.folk.calls.clone() { self.hear(f) }
        self.folk.since.built = None;
    }
    /// You have heard what somebody had to say.
    pub fn hear(&mut self, f: Folk) {
        if let Some(&m) = self.folk.marks.get(f as usize) && !self.folk.past.said.contains(&m) { self.folk.past.said.push(m) }
    }
    /// This winter is over, one way or the other.
    pub fn remember(&mut self) {
        let end = matches!(self.stage, Stage::End(_));
        self.folk.past.last = Some(Last {
            hero: self.hero.class, night: self.night, won: matches!(self.stage, Stage::End(true)), mercy: self.mercy, hart: end,
            beast: self.beast.as_ref().map(|b| &b.0).or(self.home.den.first().map(|k| &k.h)).filter(|h| !h.minas()).map(|h| h.name.clone()),
        });
    }
    fn fill(&self, text: &str) -> String {
        if !text.contains('{') { return text.into(); }
        let (s, h) = (&self.folk.since, &self.home);
        let name = |h: Option<&Hunter>| h.map_or(String::new(), |h| h.name.clone());
        let a = |h: Option<&Hunter>| h.map_or(String::new(), |h| format!("{} {}", if h.body == Body::Fox { "an" } else { "a" }, h.body.name().to_lowercase()));
        let part = |i: usize| part_name(GIFTS[i]).to_lowercase();
        let moods = || (0..6).map(|i| (h.mood[i], i));
        let last = self.folk.past.last.as_ref();
        let n = match () { _ if text.contains("{eve}") => self.eve() - self.night, _ if text.contains("{fallen}") => s.finished.len() as i32, _ if text.contains("{falls}") => self.falls, _ => 0 };
        let words = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
        let word = words.get(n as usize).map_or(n.to_string(), |w| w.to_string());
        let hero = |c: Class| ["Lal", "Boran", "Saye"][c as usize];
        let worn = self.hero.worn.iter().flatten().max_by_key(|i| i.worth());
        let mut out = text.replace("your {item}", "{item}");
        for (key, value) in [
            ("{foe}", name(s.foe.as_ref())), ("{akind}", a(s.foe.as_ref())), ("{item}", s.foe.as_ref().and_then(|_| self.stolen()).map_or(String::new(), |i| yours(&i))),
            ("{spared}", name(s.spared.last())), ("{finished}", name(s.finished.last())), ("{elder}", name(s.elder.as_ref().map(|e| &e.0))),
            ("{child}", name(s.child.as_ref().map(|c| &c.0))), ("{mother}", s.child.as_ref().map_or(String::new(), |c| c.1.clone())), ("{little}", s.child.as_ref().map_or(String::new(), |c| format!("a little {}", c.0.body.name().to_lowercase()))),
            ("{kin}", name(s.kin.as_ref())), ("{beast}", name(pet(self))), ("{cub}", name(self.minas())),
            ("{away}", name(h.away.first().map(|a| &a.h))), ("{caught}", name(h.caught.first().map(|c| &c.0))), ("{land}", h.caught.first().map_or(String::new(), |c| LANDS[c.1].replace("The ", "the "))),
            ("{low}", part(moods().min().unwrap().1)), ("{high}", part(moods().max().unwrap().1)),
            ("{blood}", self.hero.set().map_or(String::new(), |s| part(s.0 as usize))), ("{worn}", worn.map_or(String::new(), |i| i.name.clone())),
            ("{two}", h.parts.iter().position(|&n| n > 1).map_or(String::new(), part)),
            ("{took}", s.took.to_string()), ("{amber}", h.amber.to_string()), ("{left}", (NIGHTS - self.night).to_string()),
            ("{eve}", word.clone()), ("{fallen}", word.clone()), ("{falls}", word),
            ("{last}", last.map_or(String::new(), |l| hero(l.hero).into())), ("{lastnight}", last.map_or(String::new(), |l| l.night.to_string())), ("{lastbeast}", last.and_then(|l| l.beast.clone()).unwrap_or_default()),
        ] { out = out.replace(key, &value) }
        // A number may open a sentence.
        let mut c = out.chars();
        c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
    }
    /// What of yours the one that beat you wears now.
    fn stolen(&self) -> Option<String> {
        let id = self.folk.since.foe.as_ref()?.id;
        self.echoes.iter().filter_map(|e| e.who.as_ref()).find(|w| w.id == id).and_then(|w| Some(w.loot.as_ref()?.name.clone()))
    }
}
/// The beast you are seen with.
fn pet(r: &Run) -> Option<&Hunter> {
    r.beast.as_ref().map(|b| &b.0).or(r.home.den.first().map(|k| &k.h))
}
/// A beast of this body that has lived here long enough to have done something.
fn has(r: &Run, b: Body) -> bool {
    settled(r) && pet(r).is_some_and(|h| h.body == b && r.folk.since.kin.as_ref().is_none_or(|k| k.id != h.id))
}
/// You have slept here before.
fn settled(r: &Run) -> bool {
    r.home.visits > 1 || r.folk.since.slept
}
/// Mina's beast is at home, and people have had time to get to know it.
fn cub(r: &Run) -> bool {
    settled(r) && r.minas().is_some_and(|c| r.home.away.iter().all(|a| a.h.id != c.id))
}
/// Last winter ended like this, for you or for somebody else.
fn last(r: &Run, won: bool, you: bool) -> bool {
    r.folk.past.last.as_ref().is_some_and(|l| l.won == won && (l.hero == r.hero.class) == you)
}
/// A line's own mark, the same in every version that still has the line.
pub fn line_mark(text: &str) -> u32 {
    text.bytes().fold(0x811c_9dc5, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193))
}

/// Who says it, how much it is about today, when it fits, and the line. The most fitting new one wins.
type Line_ = (Folk, u8, fn(&Run) -> bool, &'static str);
const E: Folk = Folk::Edda;
const O: Folk = Folk::Orrin;
const T: Folk = Folk::Tamsin;
const B: Folk = Folk::Bly;
pub const LINES: &[Line_] = &[
    // ---- Edda hears everything and sees nearly nothing.
    (E, 8, |r| r.folk.since.foe.is_some(), "{foe}, was it? I'll keep the name for you."),
    (E, 7, |r| r.folk.since.foe.is_some(), "Down is easy. My knees could do it. Eat something."),
    (E, 7, |r| r.folk.since.foe.is_some(), "You fell, you stood up, you climbed. Two out of three are good."),
    (E, 7, |r| r.folk.since.foe.is_some(), "You smell of snow and {akind}. Sit, before you fall again."),
    (E, 8, |r| r.folk.since.foe.is_some() && r.falls > 2, "You've fallen {falls} times. It sank a little every time. I felt it."),
    (E, 9, |r| r.folk.since.elder.as_ref().is_some_and(|e| e.1), "You let {elder} live. My grandfather never told a story like that."),
    (E, 9, |r| r.folk.since.elder.as_ref().is_some_and(|e| !e.1), "{elder} is quiet now. I used to hear it through the floor."),
    (E, 9, |r| r.folk.since.page, "That's her page. Read it to me again. Slower."),
    (E, 9, |r| r.folk.since.page, "That's her writing. I can feel where she pressed too hard."),
    (E, 9, |r| r.folk.since.page && r.pages > 3, "She was always a better writer than a cook. Read on."),
    (E, 7, |r| r.folk.since.child.is_some(), "{child}, child of {mother}. Somebody should write these things down."),
    (E, 6, |r| r.folk.since.child.is_some(), "A little one was born tonight? Then not everything is going down."),
    (E, 6, |r| r.folk.since.kin.is_some(), "There's a new one breathing in the Den. Quick and light."),
    (E, 5, |r| r.folk.since.spared.len() == 1, "You let {spared} go. I'd have given it a biscuit too."),
    (E, 6, |r| r.folk.since.spared.len() > 1, "They sing differently when you've been kind down there. Listen."),
    (E, 6, |r| r.folk.since.finished.len() > 1 && r.folk.since.spared.is_empty(), "Red sleeves. My grandfather came home like that."),
    (E, 7, |r| r.folk.since.finished.len() > 2, "How many? No, don't say it. I can hear it in your step."),
    (E, 6, |r| r.folk.since.limps && r.beast.is_some(), "{beast} sounds lopsided on the stairs. Let it sleep in."),
    (E, 5, |r| r.folk.since.took > 40, "Your sack clinks. When I was a girl, sacks had bread in them."),
    (E, 5, |r| r.folk.since.took == 0 && r.folk.since.valleys > 0 && r.folk.since.foe.is_none(), "Nothing in the sack? Then you've both hands free. Here's the broom."),
    (E, 6, |r| r.folk.since.goal == Some(Goal::Lanterns), "Lanterns below? I thought my eyes were coming back."),
    (E, 6, |r| r.folk.since.goal == Some(Goal::Seed), "A Sunseed. My mother had one on the sill. It hummed."),
    (E, 6, |r| r.folk.since.goal == Some(Goal::Flight), "You ran from the dark? Good. I never trust people who don't."),
    (E, 7, |r| r.folk.since.built == Some(House::Tower), "You mended my stairs. Now I've no excuse not to climb them."),
    (E, 6, |r| r.eve() - r.night < 3 && r.elders < 3, "Something old is climbing. I feel it in the floorboards."),
    (E, 5, |r| r.eve() - r.night < 4 && r.elders < 3, "My tea has rings in it. Something heavy walks below."),
    (E, 8, |r| r.elders > 2 && r.night > 34, "It's nearly at the door. If you see Mina, she's to wear a hat."),
    (E, 4, |r| r.night > 25, "{left} nights. I've had soups that took longer."),
    (E, 3, |r| r.night > 8, "{left} nights until the dark is at my door. I've swept the step."),
    (E, 5, |r| r.folk.since.slept, "You snore like Mina. It was nice to hear through the wall."),
    (E, 4, |r| r.folk.since.slept, "You slept in. The broom and I let you."),
    (E, 4, cub, "{cub} won't give me that scarf to wash. Quite right."),
    (E, 3, |r| r.hero.class == Class::Lal, "Lal, I can hear the hole in your coat. Leave it on my chair."),
    (E, 3, |r| r.hero.class == Class::Boran, "Boran, duck. No, the other beam. Never mind."),
    (E, 3, |r| r.hero.class == Class::Saye, "Saye! You walk so softly. I nearly swept you up."),
    (E, 7, |r| r.vow(E) == 1, "Hear it? Every evening, just before supper. That's my girl's bell."),
    (E, 7, |r| r.vow(E) == 2, "I asked it again today. It breathed out. That's a yes, I think."),
    (E, 7, |r| r.folk.past.last.as_ref().is_some_and(|l| l.won && l.mercy), "Last winter it walked, and my cups fell off the shelf. Worth every cup."),
    (E, 7, |r| last(r, true, false) && r.folk.past.last.as_ref().is_some_and(|l| !l.mercy), "Last winter {last} brought the sun back. It's very quiet since."),
    (E, 7, |r| last(r, true, true) && r.folk.past.last.as_ref().is_some_and(|l| !l.mercy), "You brought the sun back last winter. It's very quiet since."),
    (E, 7, |r| last(r, false, false) && r.folk.past.last.as_ref().is_some_and(|l| l.hart), "Last winter {last} got all the way to the Hart. So it can be done."),
    (E, 7, |r| last(r, false, true) && r.folk.past.last.as_ref().is_some_and(|l| l.hart), "Last winter you got all the way to the Hart. You know the way now."),
    (E, 6, |r| r.folk.past.last.as_ref().is_some_and(|l| !l.won && !l.hart), "Last winter ended on night {lastnight}. Make it one more, will you?"),
    (E, 1, |_| true, "You came back. That's my favourite thing people do."),
    (E, 1, |_| true, "I put a candle in Mina's window. Don't tell Tamsin what it cost."),
    (E, 1, |_| true, "If you're hungry, there's soup. If you're not, there's soup."),
    (E, 1, |_| true, "Ninety-one winters, and my feet are still cold."),
    (E, 1, |_| true, "I sweep the snow down, and it comes back up. We're old friends."),
    // ---- Orrin counts, mends and doesn't sleep.
    (O, 8, |r| r.folk.since.foe.is_some(), "{foe} did that? Show me the dent. No, turn round."),
    (O, 7, |r| r.folk.since.foe.is_some(), "Hold still. That's the work of {akind}. Sloppy, but deep."),
    (O, 7, |r| r.folk.since.foe.is_some(), "On your feet again? Good iron bends."),
    (O, 9, |r| r.stolen().is_some(), "It took your {item}? I take that personally."),
    (O, 8, |r| r.folk.since.foe.is_some() && r.falls > 2, "That's {falls} falls. I hammer out dents for a living. Come here."),
    (O, 9, |r| r.folk.since.elder.is_some() && r.vow(O) != 1, "{elder} went down? The nails shivered. All of them."),
    (O, 8, |r| r.folk.since.elder.as_ref().is_some_and(|e| !e.1), "I'd have liked a tooth of that Elder. For Edda's bread knife."),
    (O, 7, |r| r.hero.set().is_some_and(|s| s.1 > 2), "Three of one blood. I've got goosebumps, and I stand at a fire."),
    (O, 5, |r| r.hero.set().is_some_and(|s| s.1 == 2), "Two pieces of {blood}. Now your weapon has it too."),
    (O, 3, |r| r.hero.set().is_none() && r.hero.worn.iter().flatten().count() > 1, "Wear two of the same blood, and your weapon learns from it."),
    (O, 4, |r| r.hero.worn.iter().flatten().any(|i| i.name.starts_with("Mina's")), "I put the buttons on that for Mina. It suits you. It suited her more."),
    (O, 5, |r| r.hero.worn.iter().all(Option::is_none), "You go down there in that? A shirt and good intentions?"),
    (O, 6, |r| r.home.level(House::Forge) > 0 && r.home.parts.iter().any(|&n| n > 1), "Two of one kind: {two}. I can hear them rubbing. Bring them here."),
    (O, 4, |r| r.home.level(House::Forge) == 0, "I hammer on a tree stump. A stump. Look at it."),
    (O, 5, |r| r.home.level(House::Forge) == 0 && r.home.amber >= BUILD[0], "Get me a roof and a fire, and I'll make you anything."),
    (O, 7, |r| r.folk.since.built == Some(House::Forge), "The new roof holds. I slept under it. Well, I lay under it."),
    (O, 6, |r| r.folk.since.built.is_some_and(|h| h != House::Forge) && r.vow(O) != 1, "New boards, forty nails. I know every one by its first name."),
    (O, 6, |r| r.folk.since.finished.len() > 1, "{fallen} of them? Then you've parts for me."),
    (O, 5, |r| r.folk.since.finished.len() == 1, "You finished {finished}. Somebody has to do the ugly jobs."),
    (O, 5, |r| r.folk.since.spared.len() == 1, "You let {spared} walk. I make knives, you know. For cutting."),
    (O, 6, |r| r.folk.since.spared.len() > 1 && r.folk.since.finished.is_empty(), "Nothing for my workbench again. Kind people will ruin me."),
    (O, 6, |r| r.folk.since.left > 0, "You left a chest standing down there. I'll lie awake over it."),
    (O, 6, |r| r.folk.since.failed, "It got away from you? I've bent a thousand nails. Go on."),
    (O, 7, |r| r.folk.since.goal == Some(Goal::Stones), "They broke the stones for you? Clever. Bad for the stones."),
    (O, 7, |r| r.folk.since.goal == Some(Goal::Fire), "You kept a fire going down there. That's harder than it looks."),
    (O, 7, |r| r.folk.since.goal == Some(Goal::Lanterns), "The old lanterns burn again? My father made those hooks."),
    (O, 7, |r| r.folk.since.goal == Some(Goal::Flight), "You outran the dark. I'd have stood there arguing with it."),
    (O, 7, |r| r.folk.since.goal == Some(Goal::Cage), "Trapper's cage? Bad welds, every one. I'm glad you broke it."),
    (O, 4, |r| r.folk.since.slept && pet(r).is_some(), "{beast} sat by my fire all evening. It snores in time."),
    (O, 5, |r| has(r, Body::Newt), "{beast} lit my pipe. I hadn't asked. Keep it."),
    (O, 5, |r| has(r, Body::Boar), "{beast} leaned on my wall. I've got a second door now."),
    (O, 5, |r| has(r, Body::Shell), "I knocked on {beast}. Good work, that shell. No seams."),
    (O, 5, |r| has(r, Body::Fox), "{beast} stole my left glove. Tell it there's a right one."),
    (O, 4, cub, "{cub} sang along with my anvil. In tune, too."),
    (O, 5, |r| r.eve() - r.night < 4 && r.elders < 3, "An Elder in {eve} nights. Wear everything you've got."),
    (O, 4, |r| r.night > 20, "Cold enough to split steel. Keep your hands moving."),
    (O, 3, |r| r.hero.class == Class::Lal, "Lal, your bow creaks. Let me at it before it tells on you."),
    (O, 3, |r| r.hero.class == Class::Boran, "Boran. That hammer wants oil. So do you."),
    (O, 3, |r| r.hero.class == Class::Saye, "Saye, your hands are smoking again. Not near the coal dust."),
    (O, 7, |r| r.vow(O) == 1, "Ropes creak. Nails just stood there. I'm getting used to it."),
    (O, 7, |r| r.vow(O) == 2, "My fire's yours. Don't thank me, it makes me hammer crooked."),
    (O, 7, |r| r.folk.past.last.as_ref().is_some_and(|l| l.won), "We won last winter. I hung up a horseshoe. No horse, but still."),
    (O, 6, |r| last(r, false, false), "{last} took my best blade down last winter. Night {lastnight}. Good blade."),
    (O, 6, |r| last(r, false, true), "You took my best blade down last winter. Night {lastnight}. Good blade."),
    (O, 1, |r| r.vow(O) != 1, "Four thousand one hundred and twelve. Don't ask."),
    (O, 1, |r| r.vow(O) == 1, "One. I've counted twice. It doesn't take long any more."),
    (O, 1, |_| true, "I don't sleep. It's quieter, and the iron's warm."),
    (O, 1, |_| true, "Something's wet under the boards again. It isn't rain."),
    (O, 1, |_| true, "If it squeaks, oil it. If it growls, ask Bly."),
    // ---- Tamsin writes it all down.
    (T, 9, |r| r.folk.since.lost && r.folk.since.foe.is_some(), "You lost the whole sack? I need to sit down."),
    (T, 8, |r| r.stolen().is_some(), "{foe} wears your {item} now. Is it selling?"),
    (T, 7, |r| r.folk.since.foe.is_some(), "I'd put you down as dead. I'll rub it out."),
    (T, 7, |r| r.folk.since.foe.is_some(), "Falling is free. It's the rest that costs."),
    (T, 7, |r| r.folk.since.foe.is_some(), "Beaten by {akind}. I'll say it was two of them, if anybody asks."),
    (T, 6, |r| r.folk.since.took > 40, "{took} amber? Walk slower. Let me look at it."),
    (T, 4, |r| (1..15).contains(&r.folk.since.took), "{took} amber. We've both had better weeks."),
    (T, 5, |r| r.home.amber > 120, "You look heavy. Let me help you with that amber."),
    (T, 4, |r| r.home.amber < 10, "You've got {amber} amber. I've had more in my shoe."),
    (T, 6, |r| r.home.mood.iter().any(|&m| m < 0), "No more {low}! I could paper the village with it."),
    (T, 3, |r| r.home.mood.iter().any(|&m| m > 1), "Everybody asks for {high} this week. Don't ask me why."),
    (T, 8, |r| r.folk.since.tinker, "You met the Tinker? Did he have a kettle with him?"),
    (T, 7, |r| r.folk.since.tinker, "Is he well, the Tinker? His prices, I mean. Are his prices well."),
    (T, 4, |r| r.hero.worn.iter().flatten().any(|i| i.worth() > 40), "That {worn}. What would you say to... no. It suits you."),
    (T, 5, |r| r.folk.since.spared.len() == 1, "You let {spared} go? That was a perfectly good coat."),
    (T, 5, |r| r.spared > 6, "The ones you let go bring me berries. I paid them. Don't laugh."),
    (T, 5, |r| r.folk.since.finished.len() == 1, "{finished}, finished. I don't judge. I buy."),
    (T, 6, |r| r.folk.since.finished.len() > 2, "{fallen} finished. That's a good week for me. I don't feel good."),
    (T, 7, |r| r.folk.since.left > 0, "You left a chest? A whole chest? With a lid?"),
    (T, 6, |r| r.home.stash.len() > 7, "Your chest won't close. I've got a chair, and plenty of time."),
    (T, 4, |r| !r.home.away.is_empty(), "{away} took my good rope along. I've written it down."),
    (T, 5, |r| !r.home.away.is_empty(), "Bly says goodnight to {away}. It isn't even here."),
    (T, 6, |r| r.folk.since.child.is_some(), "{little}, just like that? They eat, you know."),
    (T, 6, |r| r.folk.since.kin.is_some(), "Another mouth in the Den. What does {kin} pay in?"),
    (T, 8, |r| r.folk.since.elder.is_some(), "They'll sing about you and {elder}. I sell the song sheets."),
    (T, 5, |r| r.eve() - r.night < 4 && r.elders < 3, "An Elder in {eve} nights. Pay your debts first, will you?"),
    (T, 7, |r| r.folk.since.goal == Some(Goal::Seed), "A Sunseed, and you didn't even ask what I'd pay."),
    (T, 6, |r| r.folk.since.goal == Some(Goal::Lanterns), "Lanterns, all night, for nobody? Who pays for the oil?"),
    (T, 7, |r| matches!(r.folk.since.tale, Some((Tale::Cloak, 0))), "You took a dead man's sword? I'll need to see it. For the book."),
    (T, 4, |r| r.night > 20, "{left} nights left. I've stopped giving credit."),
    (T, 5, |r| r.folk.since.slept, "You slept all night? Some of us count in the dark."),
    (T, 7, |r| r.folk.since.built == Some(House::Market), "New shelves! I walked round them all night. Twice."),
    (T, 5, |r| r.folk.since.built.is_some_and(|h| h != House::Market), "You build, I pay for nails, Orrin counts them. That's a village."),
    (T, 4, cub, "I offered {cub} a button for the scarf. It ate the button."),
    (T, 5, |r| has(r, Body::Toad), "{beast} sat on my scales. It was honest about it."),
    (T, 5, |r| has(r, Body::Moth), "{beast} ate a hole in my best cloth. I sell it as lace."),
    (T, 3, |r| r.hero.class == Class::Lal, "Lal, you still owe me for the rope. Take your time."),
    (T, 3, |r| r.hero.class == Class::Boran, "Boran. If you sit on my stool again, you've bought it."),
    (T, 3, |r| r.hero.class == Class::Saye, "Saye, you never haggle. It worries me."),
    (T, 7, |r| r.vow(T) == 1, "My cellar's empty. I sleep like a stone. Don't tell anybody."),
    (T, 7, |r| r.vow(T) == 2, "One thing off the shelf, free. I say it with my teeth together."),
    (T, 7, |r| r.folk.past.last.as_ref().is_some_and(|l| l.won), "Last winter ended well. Terrible for business."),
    (T, 6, |r| last(r, false, false), "{last} left a debt here last winter. You've got honest eyes."),
    (T, 6, |r| last(r, false, true), "You still owe me from last winter. I've kept the page open."),
    (T, 1, |_| true, "Everything has a price. Most things have two."),
    (T, 1, |r| r.folk.past.heard[2] < 1, "The cart's only packed because I like it tidy."),
    (T, 1, |_| true, "Buy something. It's warmer than standing there."),
    (T, 1, |r| r.folk.past.heard[2] < 3, "That hum? That's the wind. In my cellar. It's wind."),
    // ---- Bly is ten and knows all their names.
    (B, 8, |r| r.folk.since.foe.is_some() && r.beast.is_some(), "{beast} pulled you by the collar. I saw it. All the stairs!"),
    (B, 7, |r| r.folk.since.foe.is_some(), "You're back! You look terrible! Does it hurt? Can I see?"),
    (B, 7, |r| r.folk.since.foe.is_some(), "{foe} isn't bad. It was scared of you. You're big."),
    (B, 7, |r| r.folk.since.foe.is_some(), "I'd have come to get you. Edda sat on my coat."),
    (B, 7, |r| !r.folk.since.spared.is_empty(), "You let {spared} go! I knew you would. I told everybody."),
    (B, 7, |r| !r.folk.since.spared.is_empty(), "Did {spared} look back? They look back if they mean it."),
    (B, 6, |r| r.folk.since.spared.len() > 1, "They tell each other, you know. About you. They really do."),
    (B, 7, |r| r.folk.since.finished.len() == 1, "You finished {finished}? It had a name."),
    (B, 8, |r| r.folk.since.finished.len() > 2 && r.folk.since.spared.is_empty(), "I don't want to hear it today. I'm feeding them."),
    (B, 9, |r| r.folk.since.elder.as_ref().is_some_and(|e| e.1), "You let an Elder go? I can't feel my legs. That's good!"),
    (B, 8, |r| r.folk.since.elder.is_some(), "Was {elder} as big as the tower? Don't tell me. Tell me!"),
    (B, 9, |r| r.folk.since.child.is_some(), "{child}! Who thought of that name? It's perfect."),
    (B, 8, |r| r.folk.since.child.is_some(), "{child} has {mother}'s ears. Look, I drew it."),
    (B, 8, |r| r.folk.since.kin.is_some(), "{kin} sniffed my hand! It's going to sleep by the door."),
    (B, 8, |r| r.folk.since.goal == Some(Goal::Cage), "You opened a cage! Is it hungry? I've got half a turnip."),
    (B, 9, |r| matches!(r.folk.since.tale, Some((Tale::Cloak, _))), "That cloak down there. Was it long? Did it have a patch?"),
    (B, 8, |r| matches!(r.folk.since.tale, Some((Tale::Snare, 0))), "You cut it down. I'd have cried. I'm crying now. It's fine."),
    (B, 8, |r| matches!(r.folk.since.tale, Some((Tale::Truce, _))), "They sat together and nobody bit anybody? I want to see that."),
    (B, 8, |r| r.folk.since.page, "Mina let me ring once. The rope took me with it."),
    (B, 8, |r| !r.home.caught.is_empty(), "{caught} is still in {land}. You'll get it out, won't you?"),
    (B, 6, |r| r.folk.since.limps && r.beast.is_some(), "{beast} is limping. Give it to me. I've got straw."),
    (B, 5, |r| !r.home.away.is_empty(), "I leave a light on for {away} every night."),
    (B, 4, |r| !r.home.away.is_empty(), "{away} will be back soon. I've counted. Twice."),
    (B, 4, |r| r.home.den.is_empty() && r.home.away.is_empty(), "The Den is so empty. Bring somebody home, please."),
    (B, 6, |r| r.home.full() && r.home.den.len() > 2, "The Den's full! They sleep in a heap. It's the best heap."),
    (B, 5, |r| r.home.den.len() > 3, "There are so many now. I've given up my blanket. Both."),
    (B, 7, |r| r.folk.since.built == Some(House::Den), "More straw! More beds! I've slept in all of them."),
    (B, 5, |r| r.folk.since.slept && pet(r).is_some(), "{beast} slept on my feet. I didn't move all night."),
    (B, 5, |r| has(r, Body::Fox), "{beast} stole my sock. I stole it back. We're friends."),
    (B, 5, |r| has(r, Body::Shell), "I painted a star on {beast}. Under the moss. It's secret."),
    (B, 5, |r| has(r, Body::Moth), "{beast} and my moth had a staring contest. We lost."),
    (B, 5, |r| has(r, Body::Boar), "I rode {beast}! For three steps. Then I didn't."),
    (B, 5, |r| has(r, Body::Toad), "{beast} ate my soup. And the spoon."),
    (B, 5, |r| has(r, Body::Newt), "{beast} dried my socks! They're only a bit burnt."),
    (B, 4, cub, "{cub} sits on the top stair every evening and looks down."),
    (B, 5, |r| r.folk.since.slept, "You're still here! Good. Nobody tells me when people leave."),
    (B, 3, |r| r.hero.class == Class::Lal, "Lal, shoot the icicle again. Please. Just one."),
    (B, 3, |r| r.hero.class == Class::Boran, "Boran let me hold the hammer. I fell over. Twice."),
    (B, 3, |r| r.hero.class == Class::Saye, "Saye knows where they all sleep. She won't tell. I asked."),
    (B, 7, |r| r.vow(B) == 1, "It slept on my feet, and yours slept on it. I can't feel my feet."),
    (B, 7, |r| r.vow(B) == 2, "Is it being good? Tell it I said goodnight. Say it slowly."),
    (B, 7, |r| r.folk.past.last.as_ref().is_some_and(|l| l.beast.is_some()), "{lastbeast} came by. From last winter! It's got so fat!"),
    (B, 8, |r| r.folk.past.last.as_ref().is_some_and(|l| l.won && l.mercy), "The Hart looked at me last winter. Me! With a whole eye."),
    (B, 1, |_| true, "This coat isn't mine. It's Jory's. I'm only keeping it warm."),
    (B, 1, |_| true, "I counted everybody's breaths. Everybody's breathing."),
    (B, 1, |_| true, "If you sit still long enough, everything comes to you. Except bread."),
    (B, 1, |_| true, "I'm not cold. This is just how my teeth are."),
];
