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

/// Something that could be said now, and how much it would be worth.
struct Said {
    worth: i32,
    /// How long ago you heard it in another winter. The smallest number is the oldest.
    ago: usize,
    w: Word,
}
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
const STRAYED: Ask = |c| c.life.has(|d| matches!(d, Deed::Strayed(..)));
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
const LAL: Ask = |c| c.run.hero.class == Class::Lal && c.life.spared() > 0;
const BORAN: Ask = |c| c.run.hero.class == Class::Boran && c.life.spared() > 0;
const SAYE: Ask = |c| c.run.hero.class == Class::Saye && c.life.spared() > 0;
const LATE: Ask = |c| c.run.night > 30;
const OLD: Ask = |c| c.life.has(|d| matches!(d, Deed::Grown(2)));
/// Mina's own beast, and from its second valley on.
const HERS: Ask = |c| c.me.minas();
const HERS_LATER: Ask = |c| c.me.minas() && c.run.valleys > 0;
const DRAGGED: Ask = |c| c.life.has(|d| *d == Deed::Hers(Hers::Dragged));
/// It hunted Mina's beast in the first valley, and here it stands again.
const SCARF: Ask = |c| matches!(c.life.deeds.first(), Some((1, Deed::Met(0)))) && c.f.units.iter().any(|u| u.friend && u.up() && u.hunter.minas());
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
    (See, 3, SCARF, "The one with the scarf got away from us once."),
    (See, 3, SCARF, "Still wearing that scarf, I see."),
    (See, 3, ANY, "You let {graced} go. So I'll be quick."),
    (See, 3, ANY, "{kid} is watching. I can't lose tonight."),
    (See, 2, |c| matches!(c.life.deeds.first(), Some((n, Deed::Met(p))) if *n < c.run.night && *p == c.run.here()), "Same place, you and me. Remember?"),
    (See, 2, OLD, "You let me get old. That was your mistake."),
    (See, 2, |c| LATE(c) && c.life.spared() > 0, "{left} nights left. I'm in no hurry."),
    (See, 2, |c| c.life.spared() > 0 && c.f.board.goal != Goal::Elder && c.run.eve() - c.run.night == 1, "Tomorrow you meet the old one. Save something."),
    (See, 2, LAL, "I kept one of your arrows."),
    (See, 2, BORAN, "My ribs remember that hammer."),
    (See, 2, SAYE, "I dreamed of that light of yours. Badly."),
    (See, 2, |c| c.f.units.iter().any(|u| u.friend && u.hunter.body == c.me.body && kin(c.me, &u.hunter).is_none()), "You've got one like me. Does it bite?"),
    (See, 2, |c| c.f.plays(Scene::Wind), "Hold on to something."),
    (See, 2, |c| c.f.plays(Scene::Herd), "Hear that? They're coming through again."),
    (See, 2, |c| c.f.plays(Scene::Sleeper), "Don't wake it. We don't, either."),
    (See, 2, |c| c.f.plays(Scene::Packs), "Them or us. Pick a side."),
    (See, 2, |c| c.f.plays(Scene::Duel), "Just you and me. I asked for that."),
    (See, 1, BRAVE, "I asked to go first."),
    (See, 1, SLY, "You walked past me twice already."),
    (See, 1, RESTLESS, "Finally."),
    (See, 1, CURIOUS, "Is it true you live on a horn?"),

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
    (Bite, 3, ANY, "That was a small one. For {graced}."),
    (Bite, 2, ANY, "You learned {skill} from me. Learn this."),
    (Bite, 2, |c| c.life.has(|d| matches!(d, Deed::Grown(_))), "I used to be smaller. So did my teeth."),
    (Bite, 2, SCARF, "That's for the night with the scarf."),

    (Ow, 2, ONCE, "So that's how it is now."),
    (Ow, 2, ONCE, "You were kinder on night {night}."),
    (Ow, 2, AGAIN, "Let me go, hit me, let me go."),
    (Ow, 3, COAT, "Careful. That's your {thing}."),
    (Ow, 2, FELLED, "That's fair."),
    (Ow, 2, CHOSEN, "You wanted me born. And now?"),
    (Ow, 3, LEFT, "The cage was softer."),
    (Ow, 3, HOUSED, "You never hit me at home."),
    (Ow, 2, OLD, "I've got thicker skin now."),
    (Ow, 2, |c| LAL(c), "The same arrow. The same place."),
    (Ow, 2, |c| BORAN(c), "That hammer hasn't got any lighter."),
    (Ow, 2, |c| SAYE(c), "I knew you'd do that. It didn't help."),
    (Ow, 1, BRAVE, "Again."),
    (Ow, 1, GREEDY, "You'll pay for that. In amber."),
    (Ow, 1, SLY, "You missed the important part."),
    (Ow, 1, CURIOUS, "How did you do that?"),
    (Ow, 1, RESTLESS, "Do that while I'm running."),
    (Soft, 2, SPARED, "You remember where I'm soft."),
    (Slam, 2, AGAIN, "You and your rocks. Every time."),
    (Slam, 1, ANY, "I saw that rock too late."),
    (Wet, 1, ANY, "It's cold in there."),
    (Wet, 2, SPARED, "In the water? Really?"),
    (Dazed, 1, ANY, "How many of you are there?"),
    (Dazed, 1, ANY, "Which one of you do I bite?"),

    (Crossed, 3, RELATED, "{x}. I'm your {iam}."),
    (Crossed, 1, ANY, "Look where you bite, {x}."),
    (Crossed, 1, ANY, "{x}. We talked about this."),
    (Crossed, 2, SPARED, "{x}, you were supposed to bite that one."),
    (Oops, 3, RELATED, "Sorry, {x}. You were in front."),
    (Oops, 1, ANY, "I wasn't aiming at you, {x}."),
    (Mauled, 3, RELATED, "{x}. It's me."),
    (Mauled, 2, |c| c.other.is_some_and(|o| matches!(c.run.life(o.id).deeds.first(), Some((_, Deed::Met(_))))), "You used to hunt with us, {x}."),
    (Mauled, 1, ANY, "Call off your {body}."),

    (End, 3, RELATED, "That was my {kin}."),
    (End, 3, RELATED, "{x}. Get up, {x}."),
    (End, 3, RELATED, "I'll remember this night."),
    (End, 2, SPARED, "You didn't do that to me."),
    (End, 1, ANY, "So it's true about you."),
    (End, 3, ANY, "You let {graced} go. Why not {x}?"),
    (End, 2, FELLED, "I should have finished you that night."),
    (Mercy, 3, ANY, "Now you let them go. {dead} had no such luck."),
    (Mercy, 3, RELATED, "You let {x} go. I saw it."),
    (Mercy, 2, SPARED, "You did that with me, too."),
    (Mercy, 1, ANY, "Run, {x}."),
    (Mercy, 1, ANY, "Is that a trick?"),
    (Alone, 2, SPARED, "They're gone. You know me, at least."),
    (Alone, 1, ANY, "Just us, then."),
    (Alone, 2, FELLED, "I beat you once. I can do it again."),
    (Ate, 2, GREW, "Look at me now."),
    (Ate, 1, ANY, "Tasted like moonlight."),
    (Ate, 1, ANY, "You wanted that one."),
    (Dark, 2, SPARED, "It's late. Go home."),
    (Dark, 1, ANY, "It's dark. We can see. Can you?"),
    (Low, 3, FELLED, "This is how it went last time."),
    (Low, 2, SPARED, "Go home. I mean it."),
    (Low, 3, SPARED, "Lie down. I'd let you go."),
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
    (Kneel, 3, ANY, "You let {graced} go. I'd like the same."),
    (Kneel, 3, FELLED, "I let you get up again, you know."),
    (Kneel, 3, |c| c.crowned() && c.f.board.goal == Goal::Elder, "Take the crown. It's heavy."),
    (Kneel, 3, SCARF, "Tell the one with the scarf we're sorry."),
    (Kneel, 2, |c| c.crowned() && c.f.board.goal == Goal::Alpha, "They're all looking. Make it quick."),
    (Kneel, 2, |c| c.life.has(|d| matches!(d, Deed::Hunted(_))), "I came all this way. For this."),
    (Kneel, 2, OLD, "I'm old. It won't take long."),
    (Kneel, 2, LATE, "It's nearly over anyway."),
    (Kneel, 2, |c| matches!(c.life.deeds.first(), Some((_, Deed::Born(_, _, false)))), "Nobody asked you before I was born."),
    (Kneel, 2, LAL, "One more arrow, then?"),
    (Kneel, 2, BORAN, "Put that hammer down first."),
    (Kneel, 2, SAYE, "No light this time. Please."),
    (Kneel, 1, |c| c.run.here() == 1, "My feet are wet. Hurry up."),
    (Kneel, 1, |c| c.run.here() == 2, "The snow's nice. I'll stay down here."),
    (Kneel, 1, |c| c.run.here() == 3, "At least it wasn't the edge."),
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
    (Kneel, 1, ANY, "Get it over with."),
    (Kneel, 1, ANY, "I'm so tired."),

    (Mine, 3, |c| c.f.brave.contains(&c.me.id) && c.life.scar(), "Stay close. I'd do it again."),
    (Mine, 3, |c| c.f.board.goal == Goal::Cage && c.life.has(|d| matches!(d, Deed::Freed(_) | Deed::Rescued(..))), "I know that sound. A cage."),
    (Mine, 3, ANY, "That's {foe}. My {foerel}."),
    (Mine, 3, ANY, "Do we have to? That's {foe}."),
    (Mine, 2, |c| c.life.has(|d| matches!(d, Deed::Rescued(..))), "No cages today, please."),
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
    (Mine, 3, |c| c.life.has(|d| *d == Deed::With), "I remember this from another winter."),
    (Mine, 3, ANY, "That {found} on you. I dragged it home."),
    (Mine, 3, |c| c.life.has(|d| matches!(d, Deed::Passed(_))), "You took me this time. Good."),
    (Mine, 3, |c| LATE(c) && c.life.bond == HEARTS, "Whatever's down there, I'm coming."),
    (Mine, 3, |c| c.life.has(|d| *d == Deed::Straw(true)), "Bly said to look after you."),
    (Mine, 2, |c| c.life.has(|d| matches!(d, Deed::Snare(_))), "No ropes here. I looked."),
    (Mine, 2, |c| c.life.has(|d| *d == Deed::Trained), "Like by the fire? Like by the fire."),
    (Mine, 2, |c| c.life.has(|d| *d == Deed::Pet), "Your hand still smells of straw."),
    (Mine, 2, |c| c.life.has(|d| matches!(d, Deed::Fell(_))), "I'm staying on my feet today."),
    (Mine, 2, ANY, "I've got {gift} now. Watch."),
    (Mine, 2, |c| c.f.board.goal == Goal::Fire, "I'll watch the fire. You watch them."),
    (Mine, 2, |c| c.f.board.goal == Goal::Flight, "When it comes, run. I'll be behind you."),
    (Mine, 2, |c| c.f.board.goal == Goal::Stones, "They have to hit the stones. Not us."),
    (Mine, 2, |c| c.f.board.goal == Goal::Seed, "Is that a piece of the sun?"),
    (Mine, 2, |c| c.f.board.goal == Goal::Lanterns, "Three lamps. I can count to three."),
    // Mina's beast: from the first night to the last.
    (Mine, 3, |c| HERS(c) && c.run.valleys == 0, "The scarf isn't mine. Careful with it."),
    (Mine, 3, |c| HERS(c) && c.run.valleys == 0, "You smell of the stairs. So did she."),
    (Mine, 3, |c| HERS(c) && c.run.valleys == 0, "They want the scarf. They can't have it."),
    (Mine, 3, |c| HERS_LATER(c) && c.run.here() == 0, "She hummed all the way through here."),
    (Mine, 3, |c| HERS_LATER(c) && c.run.here() == 1, "Her boots got wet here. She laughed."),
    (Mine, 3, |c| HERS_LATER(c) && c.run.here() == 2, "She was cold here. I lay on her feet."),
    (Mine, 3, |c| HERS_LATER(c) && c.run.here() == 3, "She sat here and looked down for a long time."),
    (Mine, 3, |c| HERS(c) && c.run.trip.as_ref().is_some_and(|t| matches!(t.prize, Prize::Page)), "There's paper ahead. I can smell it."),
    (Mine, 3, |c| HERS(c) && c.life.has(|d| matches!(d, Deed::Hers(Hers::Page(..)))), "I know her writing now. It leans."),
    (Mine, 3, |c| HERS(c) && c.life.has(|d| matches!(d, Deed::Hers(Hers::Waited(_)))), "I waited on the stairs. This is better."),
    (Mine, 3, |c| HERS_LATER(c) && DRAGGED(c), "No falling today. You're heavy."),
    (Mine, 3, |c| HERS(c) && c.life.has(|d| *d == Deed::Grown(1)), "Did the scarf get smaller?"),
    (Mine, 3, |c| HERS(c) && OLD(c), "I'm old now. She won't know me."),
    (Mine, 3, |c| HERS(c) && LATE(c), "It isn't far now. Everything smells of bells."),
    (Mine, 3, |c| HERS(c) && c.f.board.goal == Goal::Elder, "We went past this one at night. On tiptoe."),
    (Mine, 3, |c| HERS(c) && c.f.board.goal == Goal::Hart, "She's here. I'm not guessing."),
    (Mine, 3, |c| HERS(c) && c.f.board.goal == Goal::Hart, "This is where she sent me back."),
    (MineHurt, 3, HERS, "Mind the scarf."),
    (MineHurt, 2, |c| HERS(c) && c.life.bond > 1, "She'd have blown on that."),
    (MineDown, 2, HERS, "Don't tell Edda."),
    (MineLow, 3, |c| HERS(c) && DRAGGED(c), "I dragged you once. Once was enough."),
    (MineLow, 3, |c| HERS(c) && !DRAGGED(c), "If you lie down, I have to carry you."),
    (MineEnd, 3, |c| HERS(c) && c.run.pages > 1, "Mina let the hurt ones go."),
    (MineEnd, 2, HERS, "She's going to ask me about this."),
    (MineMercy, 3, |c| HERS(c) && c.run.pages > 1, "That's how she did it."),
    (MineMercy, 2, HERS, "She'd like you."),
    (MineAte, 3, HERS, "She always shared hers. Sorry."),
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
    (MineHurt, 2, |c| c.life.bond == HEARTS, "Worth it."),
    (MineHurt, 1, GREEDY, "That costs extra."),
    (MineDown, 1, BRAVE, "Next."),
    (MineLow, 3, |c| c.f.brave.contains(&c.me.id), "If it comes to that, I'm in front."),
    (MineLow, 2, |c| c.life.bond > 1, "You're limping. I can hear it."),
    (MineLow, 1, ANY, "Can we go home soon?"),
    (MineEnd, 3, RELATED, "You knew that was my {kin}."),
    (MineEnd, 3, RELATED, "I need a moment."),
    (MineEnd, 3, SPARED, "That could have been me."),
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
    (Guest, 3, |c| c.life.has(|d| *d == Deed::Straw(false)), "The boy in the big coat sent me."),
    (Guest, 2, GREEDY, "I was near. Is there anything to eat?"),
    (Guest, 2, RESTLESS, "I ran the whole way."),
    (Guest, 2, SLY, "They haven't seen me yet."),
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
            "graced" => deed(|d| matches!(d, Deed::Grace(..))).map(|d| if let Deed::Grace(x, _) = d.1 { name(x) } else { String::new() }),
            // A child of the speaker on the other side of the board.
            "kid" => self.f.units.iter().map(|u| (u, &u.hunter)).find(|(u, h)| u.foe() && u.up() && h.parents.is_some_and(|p| p.0 == self.me.id || p.1 == self.me.id)).map(|(_, h)| h.name.clone()),
            "left" => Some(count(NIGHTS - self.run.night)),
            "gift" => deed(|d| matches!(d, Deed::Gifted(_))).map(|d| if let Deed::Gifted(g) = d.1 { gift_word(g).into() } else { String::new() }),
            "found" => self.f.hero.worn.iter().flatten().find(|i| i.past.starts_with(&format!("{} carried", self.me.name))).map(|i| last_word(&i.name)),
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
            "parent" => self.me.parents.and_then(|p| [p.0, p.1].into_iter().find(|&i| self.run.life(i).spared() > 0 && !self.run.life(i).has(|d| matches!(d, Deed::Finished(_))))).and_then(|i| self.run.tree.iter().find(|h| h.id == i)).and_then(|h| kin(self.me, h)).map(Into::into),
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
            for (line, (_, tier, ask, raw)) in SAYINGS.iter().enumerate().filter(|(i, s)| s.0 == when && !self.lore.said.contains(i)) {
                if *tier == 3 && when == Kneel && !self.knows(&u.hunter) { continue }
                if ask(&c) && let Some(text) = c.fill(raw) {
                    // What you know from another winter waits behind everything new, the longest ago first.
                    let heard = self.folk.past.said.iter().position(|m| *m == line_mark(raw));
                    let w = Said { worth: 2 * *tier as i32 - if heard.is_some() { 3 } else { 0 }, ago: heard.unwrap_or(0), w: Word { who: id, text, line, turn } };
                    if when == Kneel { pleas.push(w) } else if w.worth > 0 { words.push(w) }
                }
            }
        }
        // Its own dice: what is said never changes what happens.
        let mut d = Dice(self.seed ^ (self.valleys as u64 * 7919 + turn as u64 * 131 + f.kneeling.len() as u64));
        // At the start it is your own or the others, not whoever has more to say.
        let mine = |w: &Said| f.unit(w.w.who).is_some_and(|u| u.friend);
        if ev.is_none() {
            let own = d.pick(2) == 0;
            if words.iter().any(|w| mine(w) == own) { words.retain(|w| mine(w) == own) }
        }
        // Whoever talks all the time says nothing. A turn of silence after every line, two before the same one speaks again.
        if let Some((who, last)) = self.lore.spoke { words.retain(|w| turn > last + if w.w.who == who { 2 } else { (w.worth < 6) as i32 }) }
        // What anybody could say only now and then, and what is close to its heart nearly always.
        let dare = d.pick(6) as i32;
        words.retain(|w| w.worth > dare);
        let shy = d.pick(3) > 0;
        let mut choose = |mut all: Vec<Said>| {
            let top = all.iter().map(|w| w.worth).max()?;
            all.retain(|w| w.worth == top);
            let first = all.iter().map(|w| w.ago).min()?;
            all.retain(|w| w.ago == first);
            Some(all.swap_remove(d.pick(all.len())).w)
        };
        let word = choose(words);
        let mut own = vec![];
        while let Some(id) = pleas.first().map(|p| p.w.who) {
            let (mine, rest): (Vec<_>, Vec<_>) = pleas.into_iter().partition(|p| p.w.who == id);
            own.extend(choose(mine).filter(|w| !shy || SAYINGS[w.line].1 > 1));
            pleas = rest.into_iter().filter(|p| own.iter().all(|o: &Word| o.line != p.w.line)).collect();
        }
        for w in word.iter().chain(&own) {
            self.lore.said.push(w.line);
            self.folk.past.heard_again(line_mark(SAYINGS[w.line].3));
        }
        if let Some(w) = &word { self.lore.spoke = Some((w.who, turn)) }
        self.lore.word = word.or(self.lore.word.take());
        let Stage::Fight(f) = &self.stage else { return };
        self.lore.pleas.retain(|p| f.kneeling.contains(&p.who));
        self.lore.pleas.extend(own);
    }
    /// A new winter begins with what the last ones left in your head. The first words of it are chosen anew.
    pub fn inherit(&mut self, past: Past) {
        self.folk.past = past;
        self.lore.said.clear();
        (self.lore.word, self.lore.spoke) = (None, None);
        self.speak(None);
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
        // What Bly has told you in another winter waits, the longest ago first.
        let heard = |l: &(usize, u8, String)| self.folk.past.said.iter().position(|m| *m == l.0 as u32);
        all.sort_by_key(|l| (heard(l).map_or(-2 * l.1 as i32, |_| 3 - 2 * l.1 as i32), heard(l)));
        // Two lines are never about the same thing.
        let mut lines: Vec<(usize, u8, String)> = vec![];
        for l in all {
            if lines.len() < 2 && lines.iter().all(|o| o.1 != l.1) { lines.push(l) }
        }
        for l in &lines {
            self.lore.said.push(l.0);
            self.folk.past.heard_again(l.0 as u32);
        }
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
        let lost = self.lore.lives.iter().find(|l| l.1.deeds.iter().any(|d| d.0 + 4 > night && matches!(d.1, Deed::Left(_) | Deed::Strayed(..)))).map(|l| name(*l.0));
        add(7, lost.as_ref().map(|x| format!("Nobody talks about {x}. Everybody thinks of it.")));
        add(7, lost.as_ref().map(|x| format!("I still put out food for {x}. I know.")));
        let grief = den.iter().find_map(|h| life(h).deeds.iter().rev().find_map(|d| match &d.1 { Deed::Grief(x, r, there) if d.0 + 5 > night => Some((h.name.clone(), name(*x), r.clone(), *there)), _ => None }));
        add(6, grief.as_ref().map(|(a, x, ..)| format!("{a} was up all night. It was about {x}, I think.")));
        add(6, grief.as_ref().filter(|g| !g.3).map(|(a, _, r, _)| format!("Does {a} know it was you? About its {r}?")));
        add(6, grief.as_ref().filter(|g| g.3).map(|(a, _, r, _)| format!("{a} told me about its {r}. Not in words.")));
        let sore = self.home.den.iter().find(|k| k.tired > night).map(|k| &k.h);
        add(5, line(sore, "{a} is still limping. It won't let me look."));
        add(5, line(sore, "{a} sleeps with one leg up. I made it soup."));
        // Hearts.
        let cold = one(&|h| self.strays(h.id));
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
        // Mina's own.
        let hers = one(&|h| h.minas()).or(self.beast.iter().chain(&self.other).map(|b| &b.0).find(|h| h.minas()));
        let ago = |n: i32, f: fn(&Hers) -> bool| hers.filter(|h| life(h).deeds.iter().any(|d| d.0 + n > night && matches!(&d.1, Deed::Hers(x) if f(x))));
        add(6, line(ago(2, |x| matches!(x, Hers::Page(..))), "{a} slept on Mina's page. I let it."));
        add(6, line(ago(2, |x| matches!(x, Hers::Waited(_))), "{a} sat on the stairs till you were back. I brought it soup."));
        add(6, line(ago(3, |x| *x == Hers::Dragged), "{a} won't leave your door. It thinks you'll fall again."));
        add(6, line(ago(4, |x| *x == Hers::Vow(Folk::Edda)), "The bell rang, and {a} ran up. It came down very slowly."));
        add(7, line(hers.filter(|_| self.eve() == NIGHTS && night == NIGHTS - 1), "{a} gave me the scarf to hold. Then it wanted it back."));
        add(5, line(hers.filter(|_| night > 30), "{a} sleeps with its head on the floor now. It's listening."));
        add(5, line(hers.filter(|h| h.stage() > 0), "{a} still tries to fit in the small basket."));
        add(4, line(hers, "I said Mina's name by accident. {a} looked behind the door."));
        add(4, line(hers, "{a} put its nose under Mina's door and left it there."));
        add(4, line(hers, "{a} holds the scarf in its mouth when it sleeps."));
        add(4, line(hers.filter(|_| den.len() > 1), "{a} showed the others where Mina used to sit."));
        add(4, line(hers, "Edda gives {a} the crusts. It pretends they're for me."));
        add(4, line(hers, "I asked {a} where Mina is. It lay down facing the stairs."));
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
