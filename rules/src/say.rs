//! What beasts say in a fight, and what Bly tells about them in the evening. Every line has to be true.
use crate::*;

/// The moment somebody opens its mouth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    /// A hunter sees you step into the valley.
    See,
    /// It hurt you.
    Bite,
    /// You hurt it.
    Ow,
    Soft,
    Slam,
    Wet,
    Dazed,
    /// Another hunter hit it.
    Crossed,
    Oops,
    /// Your beast hit it.
    Mauled,
    /// You finished somebody else, or let them go.
    End,
    Mercy,
    Alone,
    Ate,
    Dark,
    Low,
    Kneel,
    /// Your beast: at the start, in the thick of it, and when it watches your verdicts.
    Mine,
    MineHit,
    MineDown,
    MineHurt,
    MineLow,
    MineEnd,
    MineMercy,
    MineAte,
    /// Somebody who came to help.
    Guest,
    /// Somebody steps out of the cage.
    Out,
}
use When::*;

/// Who speaks, and about whom.
pub struct Moment<'a> {
    run: &'a Run,
    f: &'a Fight,
    me: &'a Hunter,
    life: &'a Life,
    other: Option<&'a Hunter>,
}
type Ask = fn(&Moment) -> bool;

const ANY: Ask = |_| true;
const ONCE: Ask = |c| c.life.spared() == 1;
const AGAIN: Ask = |c| c.life.spared() > 1;
const SPARED: Ask = |c| c.life.spared() > 0;
const FELLED: Ask = |c| c.life.has(|d| matches!(d, Deed::Felled(_)));
const LEFT: Ask = |c| c.life.has(|d| matches!(d, Deed::Left(_)));
const STRAYED: Ask = |c| c.life.has(|d| matches!(d, Deed::Strayed(_)));
const HOUSED: Ask = |c| c.life.has(|d| *d == Deed::Home);
const CHOSEN: Ask = |c| matches!(c.life.deeds.first(), Some((_, Deed::Born(_, _, true))));
const COAT: Ask = |c| c.loot(Slot::Coat);
const HAND: Ask = |c| c.loot(Slot::Hand);
const RELATED: Ask = |c| c.other.is_some_and(|o| kin(c.me, o).is_some());
const BRAVE: Ask = |c| temper(c.me) == Temper::Brave;
const GREEDY: Ask = |c| temper(c.me) == Temper::Greedy;
const SLY: Ask = |c| temper(c.me) == Temper::Sly;
const RESTLESS: Ask = |c| temper(c.me) == Temper::Restless;
const CURIOUS: Ask = |c| temper(c.me) == Temper::Curious;
const GREW: Ask = |c| matches!(c.life.deeds.last(), Some((_, Deed::Ate(true))));

/// When, how personal it is, what must be true, and the line. A line whose blanks can't be filled is not said.
pub const SAYINGS: &[(When, u8, Ask, &str)] = &[
    (See, 3, ANY, "{dead} was my {rel}."),
    (See, 3, ANY, "You finished {dead}. I counted the nights."),
    (See, 3, ANY, "Say the name. {dead}."),
    (See, 3, LEFT, "{waited} nights I waited in that cage."),
    (See, 3, LEFT, "You knew where the cage was."),
    (See, 3, STRAYED, "I ran your errand. That was enough."),
    (See, 3, STRAYED, "Your Den was warm. You weren't."),
    (See, 3, COAT, "Nice {thing}, isn't it?"),
    (See, 3, COAT, "I've slept in your {thing}."),
    (See, 3, ANY, "I have your {item}. Come and get it."),
    (See, 3, FELLED, "You got up again."),
    (See, 3, FELLED, "I remember how you fell."),
    (See, 3, FELLED, "Back so soon?"),
    (See, 3, |c| c.life.has(|d| matches!(d, Deed::Hunted(_))), "I came a long way for this."),
    (See, 3, ANY, "{yours}? What are you doing with them?"),
    (See, 3, ANY, "You walk with my {be}."),
    (See, 2, ONCE, "You let me go. I never asked why."),
    (See, 2, ONCE, "You again. I still owe you nothing."),
    (See, 2, ONCE, "Night {night}. I haven't forgotten."),
    (See, 2, AGAIN, "You've let me go {times}. Make up your mind."),
    (See, 2, AGAIN, "We keep meeting like this."),
    (See, 3, |c| c.f.board.goal == Goal::Elder && c.crowned() && c.life.spared() > 0, "They made me Elder. That was your doing."),
    (See, 2, |c| c.f.board.goal == Goal::Alpha && c.crowned() && c.life.spared() > 0, "They follow me now. Look."),
    (See, 2, ANY, "My {parent} says you're not so bad."),
    (See, 2, CHOSEN, "You picked my parents. I wanted to see you."),
    (See, 1, |c| matches!(c.life.deeds.first(), Some((_, Deed::Born(_, _, false)))), "I was born down here. You weren't."),
    (See, 2, |c| c.life.deeds.iter().any(|d| d.0 < c.run.night && matches!(d.1, Deed::Bit(_))), "Does it still hurt where I hit you?"),
    (See, 2, ANY, "That {skill} of yours is mine."),
    (See, 2, |c| c.life.has(|d| matches!(d, Deed::Grown(_))), "I've grown since. Look."),
    (See, 2, ANY, "{near} is my {nearrel}. We hunt together."),
    (See, 1, ANY, "Didn't we meet {place}?"),
    (See, 1, ANY, "I know your smell."),
    (See, 1, ANY, "Your {gear} used to be somebody."),
    (See, 1, |c| c.run.falls > 2, "I hear you fall down a lot."),
    (See, 1, |c| c.run.spared > 9 && c.life.spared() == 0, "They say you let people go. Is it true?"),
    (See, 1, |c| c.run.finished > 9, "They tell the young ones about you."),

    (Bite, 3, ANY, "That's for {dead}."),
    (Bite, 3, |c| c.life.has(|d| matches!(d, Deed::Left(_) | Deed::Caged(_))), "That's for the cage."),
    (Bite, 3, HAND, "Your own {item}. How does it feel?"),
    (Bite, 2, FELLED, "Same as last time."),
    (Bite, 2, ONCE, "Sorry. Habit."),
    (Bite, 2, AGAIN, "You keep letting me do this."),
    (Bite, 3, HOUSED, "You fed me well. Thanks."),
    (Bite, 2, ANY, "Don't tell my {parent}."),
    (Bite, 2, |c| c.life.deeds.iter().any(|d| d.0 < c.run.night && matches!(d.1, Deed::Bit(_))), "I know where you're soft."),
    (Bite, 1, SLY, "You saw that coming. And still."),
    (Bite, 1, BRAVE, "Stand still. It's quicker."),
    (Bite, 1, GREEDY, "That one was mine. So is the next."),
    (Bite, 1, RESTLESS, "Too slow."),
    (Bite, 1, CURIOUS, "So that's what you sound like."),

    (Ow, 2, ONCE, "So that's how it is now."),
    (Ow, 2, ONCE, "You were kinder on night {night}."),
    (Ow, 2, AGAIN, "Let me go, hit me, let me go."),
    (Ow, 3, COAT, "Careful. That's your {thing}."),
    (Ow, 2, FELLED, "That's fair."),
    (Ow, 2, CHOSEN, "You wanted me born. And now?"),
    (Ow, 3, LEFT, "The cage was softer."),
    (Ow, 3, HOUSED, "You never hit me at home."),
    (Ow, 1, ANY, "I felt that."),
    (Soft, 1, ANY, "Not the soft side."),
    (Slam, 1, ANY, "I saw that rock too late."),
    (Wet, 1, ANY, "It's cold in there."),
    (Wet, 2, SPARED, "In the water? Really?"),
    (Dazed, 1, ANY, "How many of you are there?"),
    (Dazed, 1, ANY, "Which one of you do I bite?"),

    (Crossed, 3, RELATED, "{x}. I'm your {iam}."),
    (Crossed, 1, ANY, "Look where you bite, {x}."),
    (Crossed, 1, ANY, "{x}. We talked about this."),
    (Oops, 1, ANY, "I wasn't aiming at you, {x}."),
    (Mauled, 3, RELATED, "{x}. It's me."),
    (Mauled, 2, |c| c.other.is_some_and(|o| matches!(c.run.life(o.id).deeds.first(), Some((_, Deed::Met(_))))), "You used to hunt with us, {x}."),
    (Mauled, 1, ANY, "Call off your {body}."),

    (End, 3, RELATED, "That was my {kin}."),
    (End, 3, RELATED, "{x}. Get up, {x}."),
    (End, 3, RELATED, "I'll remember this night."),
    (End, 2, SPARED, "You didn't do that to me."),
    (End, 1, ANY, "So it's true about you."),
    (Mercy, 3, RELATED, "You let {x} go. I saw it."),
    (Mercy, 2, SPARED, "You did that with me, too."),
    (Mercy, 1, ANY, "Run, {x}."),
    (Mercy, 1, ANY, "Is that a trick?"),
    (Alone, 2, SPARED, "They're gone. You know me, at least."),
    (Alone, 1, ANY, "Just us, then."),
    (Ate, 2, GREW, "Look at me now."),
    (Ate, 1, ANY, "Tasted like moonlight."),
    (Ate, 1, ANY, "You wanted that one."),
    (Dark, 2, SPARED, "It's late. Go home."),
    (Dark, 1, ANY, "It's dark. We can see. Can you?"),
    (Low, 3, FELLED, "This is how it went last time."),
    (Low, 2, SPARED, "Go home. I mean it."),
    (Low, 3, |c| c.life.has(|d| matches!(d, Deed::Grief(_, _, true))), "{dead} looked like that, at the end."),
    (Low, 1, ANY, "You don't look well."),
    (Low, 1, ANY, "Sit down before you fall."),

    (Kneel, 3, ANY, "Go on. Like {dead}."),
    (Kneel, 3, ANY, "Does {yours} eat enough?"),
    (Kneel, 3, ANY, "{yours}, look away."),
    (Kneel, 3, LEFT, "You're late."),
    (Kneel, 3, STRAYED, "Is my bed still there?"),
    (Kneel, 3, COAT, "Take your {thing}. It scratched anyway."),
    (Kneel, 3, ANY, "I only borrowed the {item}."),
    (Kneel, 2, FELLED, "I'd do it again."),
    (Kneel, 2, FELLED, "We're even, then."),
    (Kneel, 2, ONCE, "You know how this goes."),
    (Kneel, 2, ONCE, "Same again?"),
    (Kneel, 2, |c| c.life.spared() == 2, "Third time."),
    (Kneel, 2, |c| c.life.spared() > 2, "I've stopped being afraid of this part."),
    (Kneel, 3, ANY, "{young} is still small."),
    (Kneel, 2, CHOSEN, "You picked my parents. And now this."),
    (Kneel, 2, ANY, "My {parent} said you might not."),
    (Kneel, 3, |c| c.life.has(|d| *d == Deed::Helped), "You did me a favour once."),
    (Kneel, 1, BRAVE, "I'm not afraid of you."),
    (Kneel, 1, BRAVE, "Look at me when you do it."),
    (Kneel, 1, GREEDY, "I have amber. Somewhere."),
    (Kneel, 1, GREEDY, "I can pay. Not today."),
    (Kneel, 1, SLY, "Look, behind you."),
    (Kneel, 1, SLY, "I wasn't even trying."),
    (Kneel, 1, RESTLESS, "My legs won't. They always do."),
    (Kneel, 1, RESTLESS, "I'd rather be running."),
    (Kneel, 1, CURIOUS, "What happens if you don't?"),
    (Kneel, 1, CURIOUS, "What's it like up there?"),
    (Kneel, 1, ANY, "Well."),
    (Kneel, 1, ANY, "Get it over with."),
    (Kneel, 1, ANY, "I'm so tired."),

    (Mine, 3, |c| c.f.brave.contains(&c.me.id) && c.life.scar(), "Stay close. I'd do it again."),
    (Mine, 3, |c| c.f.board.goal == Goal::Cage && c.life.has(|d| matches!(d, Deed::Freed(_) | Deed::Rescued(..))), "I know that sound. A cage."),
    (Mine, 3, ANY, "That's {foe}. My {foerel}."),
    (Mine, 3, ANY, "Do we have to? That's {foe}."),
    (Mine, 2, |c| c.life.has(|d| matches!(d, Deed::Rescued(..))), "No cages today, please."),
    (Mine, 2, |c| !c.life.has(|d| matches!(d, Deed::Won(..))), "What do we do with them?"),
    (Mine, 2, |c| matches!(c.life.deeds.first(), Some((_, Deed::Met(p))) if *p == c.run.here()), "This is where we met."),
    (Mine, 2, |c| c.life.has(|d| matches!(d, Deed::Bit(_))), "I used to stand on the other side."),
    (Mine, 2, |c| c.run.beast.iter().chain(&c.run.other).any(|b| b.0.id == c.me.id && b.1), "I can walk. Mostly."),
    (Mine, 2, |c| c.life.bond == 0, "I'm only here for the walk."),
    (Mine, 2, |c| c.other.is_some_and(|o| c.run.tie(c.me.id, o.id) == Some(Tie::Friend)), "{x} knows what to do. So do I."),
    (Mine, 3, |c| c.other.is_some_and(|o| c.run.tie(c.me.id, o.id) == Some(Tie::Rival)), "Did {x} have to come?"),
    (Mine, 2, |c| c.f.board.goal == Goal::Elder, "That one is old. Go slowly."),
    (Mine, 3, |c| c.f.board.goal == Goal::Hart, "So that's who carries us."),
    (Mine, 2, |c| c.life.count(|d| matches!(d, Deed::Won(..))) == 5, "Five valleys, you and I."),
    (Mine, 2, |c| c.life.count(|d| matches!(d, Deed::Won(..))) == 10, "Ten valleys. We're good at this."),
    (Mine, 2, ANY, "{cub} is waiting at home."),
    (Mine, 1, |c| temper(c.me) == Temper::Greedy && !c.f.chests.is_empty(), "I smell amber."),
    (Mine, 1, RESTLESS, "Can we go? We can go."),
    (Mine, 1, CURIOUS, "What's that? And that?"),
    (Mine, 1, SLY, "I know a way round."),
    (Mine, 1, BRAVE, "Me first."),
    (Mine, 1, |c| c.life.bond == HEARTS, "I'm here."),
    (MineHit, 3, RELATED, "Sorry, {x}."),
    (MineDown, 1, ANY, "That one was mine."),
    (MineDown, 1, GREEDY, "Does it have anything on it?"),
    (MineHurt, 2, |c| c.life.has(|d| matches!(d, Deed::Fell(_) | Deed::Shield(_))), "I've had worse."),
    (MineHurt, 1, ANY, "It's nothing."),
    (MineLow, 3, |c| c.f.brave.contains(&c.me.id), "If it comes to that, I'm in front."),
    (MineLow, 2, |c| c.life.bond > 1, "You're limping. I can hear it."),
    (MineLow, 1, ANY, "Can we go home soon?"),
    (MineEnd, 3, RELATED, "You knew that was my {kin}."),
    (MineEnd, 3, RELATED, "I need a moment."),
    (MineEnd, 1, ANY, "You didn't have to."),
    (MineMercy, 3, RELATED, "Thank you."),
    (MineMercy, 3, RELATED, "{x} will remember that."),
    (MineMercy, 2, SPARED, "That's how I started."),
    (MineMercy, 1, ANY, "It'll come back, you know."),
    (MineAte, 2, GREW, "Look how big I am."),
    (MineAte, 1, ANY, "It was just standing there."),
    (Guest, 3, |c| c.life.has(|d| *d == Deed::LetGo), "The door was open. So I came back."),
    (Guest, 3, |c| c.life.has(|d| *d == Deed::NoBed), "Is there a bed now?"),
    (Guest, 3, |c| c.life.has(|d| *d == Deed::Helped), "You helped me. Which one first?"),
    (Guest, 3, SPARED, "You let me go. So I'm here."),
    (Guest, 2, |c| c.life.count(|d| matches!(d, Deed::Came(_))) > 1, "Again. You'll owe me."),
    (Guest, 2, ANY, "I owe you one. This is it."),
    (Out, 3, ANY, "{jail} nights. But you came."),
    (Out, 3, |c| c.life.has(|d| matches!(d, Deed::Caged(_))), "I knew it'd be you."),
    (Out, 1, ANY, "Who are you?"),
    (Out, 1, ANY, "It's bright out here."),
    (Out, 1, ANY, "Took you long enough."),
];

fn count(n: i32) -> String {
    ["No", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten"].get(n as usize).map_or(n.to_string(), |s| s.to_string())
}
fn last_word(item: &str) -> String {
    plain(item).rsplit(' ').next().unwrap_or("").to_lowercase()
}
impl Moment<'_> {
    fn loot(&self, s: Slot) -> bool {
        self.me.loot.as_ref().is_some_and(|i| i.slot == s)
    }
    fn crowned(&self) -> bool {
        self.f.unit(self.me.id).is_some_and(|u| u.crowned)
    }
    /// Family of the speaker on this board, on one side or the other.
    fn close(&self, friend: bool) -> Option<(String, &'static str)> {
        self.f.units.iter().filter(|u| u.up() && u.friend == friend).find_map(|u| kin(self.me, &u.hunter).map(|k| (u.hunter.name.clone(), k)))
    }
    fn blank(&self, key: &str) -> Option<String> {
        let deed = |f: fn(&Deed) -> bool| self.life.deeds.iter().rev().find(|d| f(&d.1));
        let grief = || deed(|d| matches!(d, Deed::Grief(..)));
        match key {
            "x" => self.other.map(|o| o.name.clone()),
            "kin" => self.other.and_then(|o| kin(self.me, o)).map(Into::into),
            "iam" => self.other.and_then(|o| kin(o, self.me)).map(Into::into),
            "body" => self.other.map(|o| o.body.name().to_lowercase()),
            "dead" => grief().map(|d| if let Deed::Grief(x, ..) = d.1 { name(x) } else { String::new() }),
            "rel" => grief().map(|d| if let Deed::Grief(_, r, _) = &d.1 { r.clone() } else { String::new() }),
            "waited" => deed(|d| matches!(d, Deed::Left(_))).map(|d| if let Deed::Left(n) = d.1 { count(n) } else { String::new() }),
            "jail" => deed(|d| matches!(d, Deed::Caged(_))).filter(|_| self.run.home.caught.iter().any(|c| c.0.id == self.me.id)).map(|d| self.run.night - d.0).filter(|n| *n > 1).map(count),
            "night" => deed(|d| *d == Deed::Spared).map(|d| d.0.to_string()),
            "times" => Some(match self.life.spared() { 2 => "twice".into(), n => format!("{} times", count(n as i32).to_lowercase()) }),
            "item" => self.me.loot.as_ref().map(|i| plain(&i.name).to_string()),
            "thing" => self.me.loot.as_ref().map(|i| last_word(&i.name)),
            "yours" => self.close(true).map(|c| c.0),
            "be" => self.close(true).map(|c| c.1.into()),
            "foe" | "near" => self.close(false).map(|c| c.0),
            "foerel" | "nearrel" => self.close(false).map(|c| c.1.into()),
            "parent" => self.me.parents.and_then(|p| [p.0, p.1].into_iter().find(|&i| self.run.life(i).spared() > 0)).and_then(|i| self.run.tree.iter().find(|h| h.id == i)).and_then(|h| kin(self.me, h)).map(Into::into),
            "skill" => deed(|d| matches!(d, Deed::Taught(_))).and_then(|d| if let Deed::Taught(s) = d.1 { Some(s) } else { None }).filter(|s| self.f.hero.learned.iter().any(|l| l.skill == *s)).map(|s| s.name().to_lowercase()),
            "place" => match self.life.deeds.first() { Some((n, Deed::Met(p))) if *n < self.run.night => Some(at(*p).into()), _ => None },
            "gear" => self.f.hero.worn.iter().flatten().find(|i| i.blood == self.me.body.gift()).map(|i| last_word(&i.name)),
            "young" => self.run.pack.iter().find(|h| h.stage() == 0 && h.parents.is_some_and(|p| p.0 == self.me.id || p.1 == self.me.id) && self.f.finished.iter().all(|x| x.id != h.id)).map(|h| h.name.clone()),
            "cub" => self.run.home.den.iter().map(|k| &k.h).find(|h| h.parents.is_some_and(|p| p.0 == self.me.id || p.1 == self.me.id)).map(|h| h.name.clone()),
            _ => None,
        }
    }
    /// The line with its blanks filled in, or nothing if one of them has no answer.
    fn fill(&self, text: &str) -> Option<String> {
        let mut out = String::new();
        let mut parts = text.split('{');
        out += parts.next()?;
        for p in parts {
            let (key, rest) = p.split_once('}')?;
            out += &self.blank(key)?;
            out += rest;
        }
        Some(out)
    }
}

impl Run {
    /// Whether this hunter has any reason to talk to you.
    fn knows(&self, h: &Hunter) -> bool {
        h.parents.is_some() || self.life(h.id).deeds.iter().any(|d| d.0 < self.night)
    }
    /// Somebody may say something about what just happened. `None` is the moment you arrive.
    pub(crate) fn speak(&mut self, ev: Option<&[Event]>) {
        let Stage::Fight(f) = &self.stage else { return };
        let turn = f.turn;
        if self.lore.word.as_ref().is_some_and(|w| w.turn != turn) { self.lore.word = None }
        let Stage::Fight(f) = &self.stage else { return };
        let moments = self.moments(f, ev);
        let (mut words, mut pleas) = (vec![], vec![]);
        for (when, id, other) in moments {
            let Some(u) = f.unit(id) else { continue };
            let talks = if when == Kneel { !u.up() } else { u.up() && f.over.is_none() && self.lore.word.is_none() && (u.friend || self.knows(&u.hunter)) };
            if !talks || u.hunter.body == Body::Hart { continue }
            let other = other.and_then(|o| self.tree.iter().rev().find(|h| h.id == o));
            let c = Moment { run: self, f, me: &u.hunter, life: self.life(id), other };
            for (line, (_, tier, ask, text)) in SAYINGS.iter().enumerate().filter(|(i, s)| s.0 == when && !self.lore.said.contains(i)) {
                if *tier == 3 && when == Kneel && !self.knows(&u.hunter) { continue }
                if ask(&c) && let Some(text) = c.fill(text) {
                    let w = Word { who: id, text, line, turn };
                    if when == Kneel { pleas.push((*tier, w)) } else { words.push((*tier, w)) }
                }
            }
        }
        // Its own dice: what is said never changes what happens.
        let mut d = Dice(self.seed ^ (self.valleys as u64 * 7919 + turn as u64 * 131 + f.kneeling.len() as u64));
        // At the start your own have as much to say as the others.
        let mine = |w: &(u8, Word)| f.unit(w.1.who).is_some_and(|u| u.friend);
        if ev.is_none() && words.iter().any(mine) && d.pick(2) == 0 { words.retain(mine) }
        // Small talk only now and then.
        let quiet = d.pick(3) > 0;
        let mut choose = |mut all: Vec<(u8, Word)>, quiet: bool| {
            let top = all.iter().map(|w| w.0).max()?;
            all.retain(|w| w.0 == top);
            (top > 1 || !quiet).then(|| all.swap_remove(d.pick(all.len())).1)
        };
        let word = choose(words, quiet);
        let mut own = vec![];
        while let Some(id) = pleas.first().map(|p| p.1.who) {
            let (mine, rest): (Vec<_>, Vec<_>) = pleas.into_iter().partition(|p| p.1.who == id);
            own.extend(choose(mine, quiet));
            pleas = rest.into_iter().filter(|p| own.iter().all(|o: &Word| o.line != p.1.line)).collect();
        }
        self.lore.said.extend(word.iter().chain(&own).map(|w| w.line));
        self.lore.word = word.or(self.lore.word.take());
        let Stage::Fight(f) = &self.stage else { return };
        self.lore.pleas.retain(|p| f.kneeling.contains(&p.who));
        self.lore.pleas.extend(own);
    }
    /// Who could have something to say about these events.
    fn moments(&self, f: &Fight, ev: Option<&[Event]>) -> Vec<(When, u32, Option<u32>)> {
        let own: Vec<u32> = self.beast.iter().chain(&self.other).map(|b| b.0.id).filter(|&i| f.unit(i).is_some()).collect();
        let foes: Vec<u32> = f.units.iter().filter(|u| u.foe()).map(Unit::id).collect();
        let friend = |id: u32| f.units.iter().any(|u| u.friend && u.id() == id);
        let mut all = vec![];
        let Some(ev) = ev else {
            all.extend(foes.iter().map(|&i| (See, i, None)));
            for u in f.units.iter().filter(|u| u.friend) {
                let i = u.id();
                if own.contains(&i) { all.push((Mine, i, own.iter().copied().find(|&o| o != i))) } else { all.push((Guest, i, None)) }
            }
            return all;
        };
        // Whose blow is landing.
        let mut by = None;
        for e in ev {
            match *e {
                Event::Strike(Who::Unit(id), ..) | Event::Cast(Who::Unit(id), ..) => by = Some(id),
                Event::Strike(..) | Event::Cast(..) | Event::Poison(_) | Event::Burst(_) | Event::Swallow(_) | Event::Dark(_) | Event::Tool(..) | Event::Burn(_) => by = None,
                Event::Hurt(Who::Hero, n) if n > 0 => if let Some(b) = by.filter(|&b| !friend(b)) { all.push((Bite, b, None)) },
                Event::Hurt(Who::Unit(id), _) => match by.filter(|&b| b != id) {
                    Some(b) if friend(b) && !friend(id) => all.extend([(Mauled, id, Some(b)), (MineHit, b, Some(id))]),
                    Some(b) if !friend(b) && !friend(id) => all.extend([(Crossed, id, Some(b)), (Oops, b, Some(id))]),
                    _ if friend(id) => all.push((MineHurt, id, None)),
                    None if ev.iter().all(|e| !matches!(e, Event::Turn(_))) => all.push((Ow, id, None)),
                    _ => {}
                },
                Event::Bare(id) => all.push((Soft, id, None)),
                Event::Shove(Who::Unit(id), _, _, Crash::Solid) => all.push((Slam, id, None)),
                Event::Shove(Who::Unit(id), _, _, Crash::Water) if f.unit(id).is_some_and(|u| !u.hunter.flies()) => all.push((Wet, id, None)),
                Event::Daze(id) => all.push((Dazed, id, None)),
                Event::Kneel(id) => {
                    all.push((Kneel, id, None));
                    if let Some(b) = by.filter(|&b| friend(b)) { all.push((MineDown, b, Some(id))) }
                }
                Event::Eat(id, ..) => all.push((if friend(id) { MineAte } else { Ate }, id, None)),
                Event::Finished(id, _) => all.extend(foes.iter().map(|&i| (End, i, Some(id))).chain(own.iter().map(|&i| (MineEnd, i, Some(id))))),
                Event::Spared(id, _) => all.extend(foes.iter().map(|&i| (Mercy, i, Some(id))).chain(own.iter().map(|&i| (MineMercy, i, Some(id))))),
                Event::Free(id, _) => all.push((Out, id, None)),
                _ => {}
            }
        }
        if ev.iter().any(|e| matches!(e, Event::Dark(_))) { all.extend(foes.iter().map(|&i| (Dark, i, None))) }
        if ev.iter().any(|e| matches!(e, Event::Finished(..) | Event::Spared(..))) && let [last] = foes[..] && f.kneeling.is_empty() { all.push((Alone, last, None)) }
        if ev.iter().any(|e| matches!(e, Event::Turn(_))) && f.hero.hp * 4 <= f.hero.max_hp {
            all.extend(foes.iter().map(|&i| (Low, i, None)).chain(own.iter().map(|&i| (MineLow, i, None))));
        }
        all
    }
}

/// Numbers for the evening lines, behind those of `SAYINGS`.
const EVENING: usize = 1000;
impl Run {
    /// What Bly has seen in the Den tonight: two things at most, the ones that matter first.
    pub(crate) fn vespers(&mut self) {
        let mut all = self.tonight();
        all.retain(|l| !self.lore.said.contains(&l.0));
        let mut d = Dice(self.seed ^ (self.night as u64 * 401 + self.home.visits as u64));
        d.shuffle(&mut all);
        all.sort_by_key(|l| std::cmp::Reverse(l.1));
        // Two lines are never about the same thing.
        let mut lines: Vec<(usize, u8, String)> = vec![];
        for l in all {
            if lines.len() < 2 && lines.iter().all(|o| o.1 != l.1) { lines.push(l) }
        }
        self.lore.said.extend(lines.iter().map(|l| l.0));
        self.lore.evening = lines.into_iter().map(|l| l.2).collect();
    }
    /// Every line that is true tonight: its number, how much it matters, and its words.
    fn tonight(&self) -> Vec<(usize, u8, String)> {
        let mut all = vec![];
        let mut n = EVENING;
        let mut add = |tier: u8, s: Option<String>| {
            n += 1;
            all.extend(s.map(|s| (n, tier, s)));
        };
        let night = self.night;
        let den: Vec<&Hunter> = self.home.den.iter().map(|k| &k.h).collect();
        let life = |h: &Hunter| self.life(h.id);
        let one = |f: &dyn Fn(&Hunter) -> bool| den.iter().copied().find(|h| f(h));
        let line = |h: Option<&Hunter>, t: &str| h.map(|h| t.replace("{a}", &h.name));
        let pair = |t: Tie| den.iter().enumerate().flat_map(|(i, a)| den[i + 1..].iter().map(move |b| (*a, *b))).find(|(a, b)| self.tie(a.id, b.id) == Some(t));
        let two = |p: Option<(&Hunter, &Hunter)>, t: &str| p.map(|(a, b)| t.replace("{a}", &a.name).replace("{b}", &b.name));
        let lately = |h: &Hunter, f: fn(&Deed) -> bool| life(h).deeds.iter().any(|d| d.0 + 4 > night && f(&d.1));

        // Somebody is missing, hurt or lost.
        let missing = self.home.caught.first().map(|c| &c.0);
        add(7, line(missing, "{a}'s bowl is where it was. I can't move it."));
        add(7, line(missing, "I asked the others about {a}. They looked at the door."));
        let lost = self.lore.lives.iter().find(|l| l.1.deeds.iter().any(|d| d.0 + 4 > night && matches!(d.1, Deed::Left(_) | Deed::Strayed(_)))).map(|l| name(*l.0));
        add(7, lost.as_ref().map(|x| format!("Nobody talks about {x}. Everybody thinks of it.")));
        add(7, lost.as_ref().map(|x| format!("I still put out food for {x}. I know.")));
        let grief = den.iter().find_map(|h| life(h).deeds.iter().rev().find_map(|d| match &d.1 { Deed::Grief(x, r, _) if d.0 + 5 > night => Some((h.name.clone(), name(*x), r.clone())), _ => None }));
        add(6, grief.as_ref().map(|(a, x, _)| format!("{a} was up all night. It was about {x}, I think.")));
        add(6, grief.as_ref().map(|(a, _, r)| format!("Does {a} know it was you? About its {r}?")));
        let sore = self.home.den.iter().find(|k| k.tired > night).map(|k| &k.h);
        add(5, line(sore, "{a} is still limping. It won't let me look."));
        add(5, line(sore, "{a} sleeps with one leg up. I made it soup."));
        // Hearts.
        let cold = one(&|h| self.bond(h.id) == 0);
        add(5, line(cold, "{a} sits with its face to the wall."));
        add(5, line(cold, "{a} didn't look up when you came in. I'm sorry."));
        add(5, line(cold, "If I were {a}, I wouldn't come home either."));
        let warm = one(&|h| self.bond(h.id) == HEARTS);
        add(4, line(warm, "{a} heard you before I did."));
        add(4, line(warm, "{a} sat by the door until you came."));
        add(4, line(warm, "{a} carries your old glove around. Don't ask for it."));
        let scar = one(&|h| life(h).scar());
        add(5, line(scar, "The others let {a} eat first. It's the scar."));
        add(5, line(scar, "{a} shows its scar to everybody. Twice."));
        // Who gets on with whom.
        let kinned = pair(Tie::Kin);
        add(4, two(kinned, "{a} and {b} yawn the same way. No wonder."));
        add(4, two(kinned, "{a} washed {b} for an hour. Family."));
        add(4, two(kinned, "{b} only sleeps when {a} does."));
        let pals = pair(Tie::Friend);
        add(4, two(pals, "{a} and {b} sleep in one heap. I can't count the legs."));
        add(4, two(pals, "{a} kept a warm place for {b}."));
        add(4, two(pals, "{b} snores. {a} doesn't mind."));
        add(4, two(pals, "{a} and {b} steal carrots together. I let them."));
        let cross = pair(Tie::Rival);
        add(4, two(cross, "{a} won't eat next to {b}."));
        add(4, two(cross, "I put a bucket between {a} and {b}. It helps."));
        add(4, two(cross, "{a} and {b} looked at each other all evening. Not nicely."));
        // What they brought.
        add(3, line(one(&|h| lately(h, |d| matches!(d, Deed::Stole(_)))), "{a} looks very pleased with itself. Check your things."));
        add(3, line(one(&|h| lately(h, |d| matches!(d, Deed::Dug(..)))), "{a} has amber dust all over its nose."));
        add(3, line(one(&|h| lately(h, |d| matches!(d, Deed::Stalked))), "{a} hasn't blinked since it saw the Elder."));
        let new = one(&|h| life(h).deeds.iter().any(|d| d.0 + 3 > night && d.1 == Deed::Home));
        add(3, line(new, "{a} is new here. It slept with one eye open."));
        add(3, line(new, "I showed {a} its bed. It chose mine."));
        let rescued = one(&|h| lately(h, |d| matches!(d, Deed::Rescued(..) | Deed::Freed(_))));
        add(3, line(rescued, "{a} won't sleep if I shut the door. So I don't."));
        let given = self.lore.lives.iter().find_map(|l| l.1.deeds.iter().find_map(|d| if let Deed::Given(f) = d.1 { Some((name(*l.0), f)) } else { None })).filter(|g| g.1 != Folk::Bly);
        add(3, given.map(|(x, f)| format!("{} says {x} snores. {}", f.name(), if f == Folk::Orrin { "He sounded happy." } else { "She sounded happy." })));
        let away = self.home.away.first().map(|a| &a.h);
        add(3, away.zip(den.first()).map(|(x, a)| format!("{}'s bed is empty. {} keeps looking at it.", x.name, a.name)));
        add(3, line(away, "I leave the lantern on for {a}."));
        // What they are like.
        let of = |t: Temper| one(&|h| temper(h) == t);
        add(2, line(of(Temper::Greedy), "{a} counted the carrots. Twice."));
        add(2, line(of(Temper::Greedy), "There's something under {a}'s straw. It glows."));
        add(2, line(of(Temper::Sly), "My left boot was gone. {a} looked elsewhere."));
        add(2, line(of(Temper::Sly), "{a} let itself out, and in again. I locked that door."));
        add(2, line(of(Temper::Brave), "{a} sleeps nearest the door. Nobody asked it to."));
        add(2, line(of(Temper::Brave), "{a} growled at the wind until it stopped."));
        add(2, line(of(Temper::Restless), "{a} walked round the Den all night. I counted."));
        add(2, line(of(Temper::Restless), "{a} runs in its sleep. It's fast there, too."));
        add(2, line(of(Temper::Curious), "{a} put its nose into the lantern. It's fine."));
        add(2, line(of(Temper::Curious), "{a} wanted to know what soap is. Now it knows."));
        add(2, (den.len() == 1).then(|| format!("{} is alone in here. It talks to the bucket.", den[0].name)));
        add(2, (den.len() > 3 && cross.is_none()).then(|| "Nobody bit anybody today. I wrote it down.".into()));
        add(1, (!den.is_empty()).then(|| "I read to them. They like the parts with food.".into()));
        add(1, (!den.is_empty()).then(|| "They were quiet tonight. They heard something below.".into()));
        add(1, (!den.is_empty()).then(|| "I sang what Mina used to ring. They all sat up.".into()));
        add(1, den.is_empty().then(|| "It's so quiet. I swept twice.".into()));
        add(1, den.is_empty().then(|| "Empty beds. Bring somebody home, please.".into()));
        all
    }
}
