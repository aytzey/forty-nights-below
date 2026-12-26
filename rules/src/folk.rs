//! Who lives up there, what they call out when you come home, and the story.
use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Folk {
    Edda,
    Orrin,
    Tamsin,
    Bly,
}
pub const FOLK: [Folk; 4] = [Folk::Edda, Folk::Orrin, Folk::Tamsin, Folk::Bly];
impl Folk {
    pub fn name(self) -> &'static str {
        ["Edda", "Orrin", "Tamsin", "Bly"][self as usize]
    }
}
/// What two of them call out tonight, and which lines have been said this winter.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct People {
    pub calls: Vec<(Folk, String)>,
    said: Vec<usize>,
}

/// Mina's diary: a painting, the night and what she wrote. The last page is read at the Heart.
pub const PAGES: [(&str, &str, &str); 8] = [
    ("story-5", "Night 3", "They aren't wild. They stop when I ring. A fox cub sleeps on my coat, and nobody has bitten me yet."),
    ("story-5", "Night 6", "I pushed a boar off a ledge today. Tonight there was a new cub at the tree, and it was heavy as a stone. Nobody will push that one."),
    ("story-6", "Night 9", "I climbed along the antler from below. It is full of our nails. Where we hammered them in, it cries. That is what we call amber."),
    ("story-3", "Night 14", "The Hart isn't asleep, and it isn't dying. It goes down by itself. A little every night, so that we don't notice."),
    ("story-6", "Night 19", "Every one that dies tells the tree what I did to it. In the morning there is a child that knows. The wood isn't cruel. It only listens."),
    ("story-5", "Night 23", "I ran from a fast one all week. Now there are five of them. What I leave alone grows up and has children."),
    ("story-7", "Night 28", "Now I know why the Hart goes down. It has young, and it hides them from us. I put my bell away."),
    ("story-7", "Night 33", "It knows everything its children learned. If you read this: whatever you did most, it will be ready for."),
];
/// How it all begins: a painting, its name and what happened.
pub const STORY: [(&str, &str, &str); 4] = [
    ("story-1", "Home", "This is home. Our village stands on the antlers of the White Hart. It sleeps through every winter."),
    ("story-2", "Mina", "Every evening Mina rings the bell for it, so that it doesn't forget who lives up here."),
    ("story-3", "The silent bell", "Then one evening the bell made no sound. Mina went down to see why, and she hasn't come back."),
    ("story-4", "Forty nights", "Since then the Hart sinks deeper every night. In forty nights the dark reaches our doors. Somebody has to go after her."),
];
/// Who stands at the top of the stairs when you leave, what they do up here, and what they have to say.
pub const FAREWELL: [(Folk, &str, &str); 4] = [
    (Folk::Edda, "looks after the bell tower", "Mina left her notebook on my table. She wrote down how they hunt, and how they learn. Take it, and bring her home."),
    (Folk::Orrin, "the smith", "Bring me what you find down there. I'll hammer it into something that keeps you alive."),
    (Folk::Tamsin, "buys and sells", "Amber buys most things up here, but no new pair of hands. So bring both of yours back."),
    (Folk::Bly, "minds the beasts", "Mina's own beast is going with you. I told it to look after you, and it looked at me as if it knew."),
];

/// Mina's own beast. It wears her scarf, and it looks after you until you find her.
pub fn minas(seed: u64, next: &mut u32) -> Hunter {
    *next += 1;
    let body = [Body::Fox, Body::Newt, Body::Toad][(seed % 3) as usize];
    Hunter { parents: Some((0, 0)), ..Hunter::new(*next, body, None) }
}
impl Hunter {
    /// It wears the scarf.
    pub fn minas(&self) -> bool {
        self.parents == Some((0, 0))
    }
}

type Say = (Folk, u8, fn(&Run) -> bool, &'static str);
const E: Folk = Folk::Edda;
const O: Folk = Folk::Orrin;
const T: Folk = Folk::Tamsin;
const B: Folk = Folk::Bly;
fn fell(r: &Run) -> bool {
    r.spoils.outcome == Some(Outcome::Dead)
}
fn won(r: &Run, g: Goal) -> bool {
    r.spoils.outcome == Some(Outcome::Goal) && r.road.as_ref().is_some_and(|x| x.goal == g)
}
/// Somebody was born tonight who knows it.
fn taught(r: &Run, g: Gift) -> bool {
    r.wood.iter().any(|h| h.age == 0 && h.gift == Some(g))
}
/// Page `n` of the diary turned up tonight.
fn read(r: &Run, n: usize) -> bool {
    r.pages == n && !fell(r) && PAGE_HUNTS.contains(&(r.hunt - 1))
}
/// Who says it, how much it is about today, when it fits, and the line. The most fitting new one wins.
const LINES: &[Say] = &[
    (E, 8, |r| fell(r) && r.killer.is_some(), "{killer}, was it? I'll keep the name for you."),
    (E, 7, fell, "Down is easy. My knees could do it. Eat something."),
    (E, 9, |r| won(r, Goal::Elder), "It's quiet below now. I used to hear that one through the floor."),
    (E, 9, |r| read(r, 1), "You found a page of Mina's? Read it to me. Slowly. She always wrote too fast."),
    (E, 9, |r| read(r, 4), "It isn't asleep? And I've whispered on these stairs for ninety-one winters."),
    (E, 9, |r| read(r, 7), "She put the bell away herself? Then she meant it. She never could keep quiet."),
    (E, 9, |r| r.hunt == HUNTS, "It's at the door. If you see Mina, she's to wear a hat."),
    (E, 8, |r| r.until() == 0 && r.hunt < HUNTS, "Something old is climbing. I feel it in the floorboards."),
    (E, 7, |r| !fell(r) && r.hero.hp * 2 < r.hero.max_hp, "Sit down before you fall down. Soup first. Heroes later."),
    (E, 6, |r| r.until() == 1 && r.hunt < HUNTS, "My tea has rings in it. Something heavy walks below."),
    (E, 6, |r| taught(r, Gift::Swift), "Quick little feet down there. That comes of shooting. Hit those up close."),
    (E, 6, |r| taught(r, Gift::Ember), "You burnt one, and its child drinks fire. Orrin is the same with my soup."),
    (E, 5, |r| r.hunt == 2, "Home for supper after your first hunt. Mina always was, too. Until she wasn't."),
    (E, 5, |r| won(r, Goal::Lanterns), "Lanterns below? I thought my eyes were coming back."),
    (E, 4, |r| r.hunt > 12, "{left} nights. I've had soups that took longer."),
    (E, 3, |r| r.hero.class == Class::Lal, "Lal, I can hear the hole in your coat. Leave it on my chair."),
    (E, 3, |r| r.hero.class == Class::Boran, "Boran, duck. No, the other beam. Never mind."),
    (E, 3, |r| r.hero.class == Class::Saye, "Saye! You walk so softly. I nearly swept you up."),
    (E, 1, |_| true, "You came back. That's my favourite thing people do."),
    (E, 1, |_| true, "I put a candle in Mina's window. Don't tell Tamsin what it cost."),
    (E, 1, |_| true, "If you're hungry, there's soup. If you're not, there's soup."),
    (E, 1, |_| true, "Ninety-one winters, and my feet are still cold."),
    (E, 1, |_| true, "I sweep the snow down, and it comes back up. We're old friends."),
    (O, 8, |r| fell(r) && r.killer.is_some(), "{killer} did that? Show me the dent. No, turn round."),
    (O, 7, fell, "On your feet again? Good iron bends."),
    (O, 9, |r| won(r, Goal::Elder), "The nails shivered when it fell. All four thousand of them."),
    (O, 8, |r| read(r, 2), "She pushed a boar off a ledge? Mina? She says sorry to chairs."),
    (O, 9, |r| read(r, 3), "My nails make it cry? All of them? I need to sit down."),
    (O, 8, |r| read(r, 7), "Young ones, under our floor? And I've been hammering all day."),
    (O, 7, |r| GIFTS.iter().any(|&g| r.camp.parts[g as usize] >= PIECE), "Three {ready}s! Come in, that's something to wear."),
    (O, 6, |r| r.hunt > 2 && r.hero.worn.iter().all(Option::is_none), "You go down there in that? A shirt and good intentions?"),
    (O, 6, |r| taught(r, Gift::Tusks), "They grow spines against hard blows now. So don't hit those. Use fire."),
    (O, 6, |r| taught(r, Gift::Ember), "Burn them, and their young drink fire. Throw those into something."),
    (O, 5, |r| r.hero.worn.iter().any(Option::is_some), "It fits you. Don't thank me, thank whoever grew it."),
    (O, 4, |r| r.hunt < 6, "Want tusks? Strike somebody down, and wait. The wood grows what you ask for."),
    (O, 1, |_| true, "Four thousand one hundred and twelve nails hold us up here. I made every one."),
    (O, 1, |_| true, "I don't sleep. Somebody has to listen to the nails."),
    (O, 1, |_| true, "Warm your hands. The fire's free. The rest isn't."),
    (O, 1, |_| true, "I put the buttons on that coat for Mina. She never closed them either."),
    (T, 8, |r| fell(r) && r.killer.is_some(), "{killer} has tasted you now. I'd look out for that one."),
    (T, 7, fell, "I didn't sell your things. I only looked at them."),
    (T, 9, |r| won(r, Goal::Elder), "You beat that old thing? I had amber on it. Not on you, sorry."),
    (T, 9, |r| read(r, 3), "So amber is what it cries. And I've been weighing it. Don't look at me."),
    (T, 6, |r| r.camp.amber > 60, "I can hear your pockets from here. Come closer."),
    (T, 6, |r| r.hunt == 2, "You're back! With both hands! Orrin owes me two amber."),
    (T, 6, |r| taught(r, Gift::Wings), "They hit each other, and their young learn to fly over it. Shoot those."),
    (T, 6, |r| taught(r, Gift::Venom), "Careless with the poison, were we? Now they carry their own. Stand well back."),
    (T, 5, |r| won(r, Goal::Alpha), "It wore a crown, and you left it lying there? No, no. I'm quite calm."),
    (T, 5, |r| r.camp.amber < 10, "No amber? Looking is free. Touching isn't."),
    (T, 5, |r| won(r, Goal::Stones), "You let them break those stones for you? I should hire you."),
    (T, 4, |r| r.hunt > 2, "A snare for a weak one, a fire pot for many. That's all I know about war."),
    (T, 1, |_| true, "The cart behind my stall? Packed for nine years. Don't ask."),
    (T, 1, |_| true, "I write down who owes me. It's a long book, and I like all of you."),
    (T, 1, |_| true, "Everything's for sale. Except the cat. There is no cat."),
    (T, 1, |_| true, "It hums at night, my amber. I tell people it's the wind."),
    (B, 8, |r| r.killer.is_some() && fell(r), "{killer} didn't mean it. I think. I drew it with smaller teeth."),
    (B, 8, |r| !r.spoils.kin.is_empty(), "{kin} is sleeping under my bed. Is that allowed? It's too late anyway."),
    (B, 8, |r| read(r, 1), "A little one slept on Mina's coat? I'm never allowed one on the bed."),
    (B, 9, |r| read(r, 5), "It only listens? Nobody up here does that."),
    (B, 9, |r| read(r, 6), "Five of them, because she ran from one? I'd have run, too."),
    (B, 7, |r| r.beasts.iter().any(|b| b.1), "{beast} limps. I'll sit up with it. It snores."),
    (B, 9, |r| won(r, Goal::Elder), "Was it very old? Did it say anything?"),
    (B, 7, |r| matches!(oldest(r), Some(h) if h.stage() == 2), "{old} is still out there, and it's old now. The old ones have children first."),
    (B, 6, |r| taught(r, Gift::Shell), "You threw one about? Its child sits down now and won't be moved. I do that, too."),
    (B, 6, |r| taught(r, Gift::Tusks), "You hit one, and its child is all spikes. I'd be all spikes, too."),
    (B, 5, |r| r.hunt == 2, "Did {beast} behave? It only bites people it likes. Mina has nine marks."),
    (B, 5, |r| r.hunt > 2 && oldest(r).is_some_and(|h| h.stage() == 1), "{old} is all grown up. They do that when you let them."),
    (B, 5, |r| !r.camp.chores.is_empty(), "Yours went out and came back with something. I got half a biscuit."),
    (B, 4, |r| r.beasts.iter().any(|b| b.0.minas()), "{beast} still smells of Mina. I checked."),
    (B, 3, |r| r.hunt > 2, "I drew all of them on my wall. I need a bigger wall."),
    (B, 1, |_| true, "This isn't my coat. It's Jory's. I'm growing into it for him."),
    (B, 1, |_| true, "You hold out your hand, low, and you look at the floor. Then you wait."),
    (B, 1, |_| true, "I had a snail. It left. Not very fast."),
    (B, 1, |_| true, "If you find a feather, I'd like it. I have eleven."),
];
fn oldest(r: &Run) -> Option<&Hunter> {
    r.wood.iter().max_by_key(|h| (h.age, std::cmp::Reverse(h.id)))
}
impl Run {
    /// Everybody thinks of something to say, and the two with the most to tell call it out.
    pub(crate) fn gather(&mut self) {
        let mut rng = Dice(self.seed ^ (self.hunt as u64) << 20);
        let mut all: Vec<(u8, u64, Folk, usize)> = vec![];
        for f in FOLK {
            let mut fit: Vec<usize> = (0..LINES.len()).filter(|&i| LINES[i].0 == f && LINES[i].2(self) && !self.folk.said.contains(&i)).collect();
            let top = fit.iter().map(|&i| LINES[i].1).max().unwrap_or(0);
            fit.retain(|&i| LINES[i].1 == top);
            if !fit.is_empty() { all.push((top, rng.draw(), f, fit[rng.pick(fit.len())])) }
        }
        all.sort_by_key(|l| (std::cmp::Reverse(l.0), l.1));
        all.truncate(2);
        self.folk.said.extend(all.iter().map(|l| l.3));
        self.folk.calls = all.into_iter().map(|(_, _, f, i)| (f, self.fill(LINES[i].3))).collect();
    }
    fn fill(&self, line: &str) -> String {
        let name = |h: Option<&Hunter>| h.map_or(String::new(), |h| h.name.clone());
        let ready = GIFTS.into_iter().find(|&g| self.camp.parts[g as usize] >= PIECE).map_or("", Gift::part);
        [("{killer}", name(self.killer.as_ref())), ("{kin}", name(self.spoils.kin.first())), ("{old}", name(oldest(self))), ("{ready}", ready.to_lowercase()), ("{left}", (NIGHTS + 1 - self.night()).to_string()),
         ("{beast}", name(self.beasts.iter().find(|b| b.1).or(self.beasts.first()).map(|b| &b.0)))]
            .into_iter().fold(line.to_string(), |s, (k, v)| s.replace(k, &v))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A bubble holds four short lines, nobody up here talks in numbers of the game, and nothing stays unfilled.
    #[test]
    fn everybody_speaks_plainly() {
        let told = PAGES.iter().map(|p| p.2).chain(STORY.iter().map(|s| s.2)).chain(FAREWELL.iter().map(|f| f.2));
        for text in LINES.iter().map(|l| l.3).chain(told) {
            assert!(!text.replace("inety-one", "").contains(['-', '\u{2013}', '\u{2014}']), "{text}");
            assert!(!text.split(|c: char| !c.is_alphanumeric()).any(|w| ["AP", "HP", "blade", "firepot"].contains(&w)), "{text}");
        }
        for class in CLASSES {
            for seed in 0..40 {
                let mut run = Run::new(class, seed);
                for l in LINES {
                    let text = run.fill(l.3);
                    assert!(text.len() < 90 && !(l.3.contains("{beast}") && text.contains('{')), "{text}");
                }
                // The first evening: two of them, and both have something to say about it.
                run.hunt = 2;
                run.gather();
                assert_eq!(run.folk.calls.len(), 2);
                assert!(run.folk.said.iter().all(|&i| LINES[i].1 > 3));
            }
        }
    }
}
