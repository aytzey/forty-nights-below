//! What is said at the fire. Who says it depends on their nature, their quirks, what has grown on them and what has happened.
use nights_rules::*;

/// When somebody can say it, and what. `{o}` is somebody who sits with them, `{e}` the Elder, `{d}` whoever died last.
type Say = (fn(&Run, &Person) -> bool, &'static str);
fn died(r: &Run) -> bool { r.graves.last().is_some_and(|g| g.1 == r.trip) }
fn has(q: &Person, b: Body, p: Place) -> bool { q.has(Part(b, p)) }
fn low(q: &Person) -> bool { q.hp * 3 <= q.max_hp() }

/// What has happened today comes first.
const NEWS: &[Say] = &[
    (|r, _| died(r), "{d} had the bread."),
    (|r, _| died(r), "Leave {d}'s blanket where it is."),
    (|r, q| died(r) && q.nature == Nature::Joker, "{d} still owes me a drink. Typical."),
    (|_, q| low(q), "I saw my grandmother. She said not yet."),
    (|_, q| low(q) && q.nature == Nature::Joker, "Good news. I have found out where my ribs are."),
    (|_, q| low(q) && q.nature == Nature::Stubborn, "It's a scratch. It's several."),
    (|_, q| q.broken, "I'm fine. Stop asking. I'm fine."),
    (|_, q| q.fear >= 7, "Did you hear that? No? Good. Me neither."),
    (|r, _| r.fled > r.kills, "They run so well because we teach them."),
    (|r, _| r.fled <= 1 && r.kills > 5, "Hardly one got away today. I don't trust it."),
    (|r, _| r.light == 0, "The lantern is out. I liked it better when I could see what I'm afraid of."),
    (|r, q| r.herd.iter().any(|b| b.killed == Some(q.name)), "I dreamt I was dead. It was mostly waiting."),
    (|_, q| q.trips > 1, "There are more steps every time. I count them."),
];
const PARTS: &[Say] = &[
    (|_, q| has(q, Body::Boar, Place::Arm), "The arm wants to dig. I let it, in the evenings."),
    (|_, q| has(q, Body::Boar, Place::Head), "I can't drink from a cup any more."),
    (|_, q| q.parts[Place::Tail as usize].is_some(), "Don't step on the tail. I feel everything."),
    (|_, q| q.parts[Place::Eyes as usize].is_some(), "I can see your heart beat, {o}. It's a little off."),
    (|_, q| has(q, Body::Toad, Place::Arm), "I caught a fly today. We won't speak of it."),
    (|_, q| has(q, Body::Toad, Place::Head), "Everything tastes of pond now. Even the bread."),
    (|_, q| has(q, Body::Moth, Place::Back), "I dreamt of a candle again."),
    (|_, q| q.parts[Place::Back as usize] == Some(Body::Moth), "I could fly home. I won't. But I could."),
    (|_, q| has(q, Body::Fox, Place::Head), "Two owls and a mouse. The mouse is losing."),
    (|_, q| q.parts[Place::Back as usize] == Some(Body::Shell), "I could pull my head in. I've thought about it."),
    (|_, q| q.parts.iter().any(|b| *b == Some(Body::Newt)), "Come closer, {o}. Part of me is warm."),
    (|_, q| q.worn().count() > 2, "My mother won't know me. The dog will."),
    (|r, q| q.worn().count() == 0 && r.alive().any(|o| o.id != q.id && o.worn().count() > 1), "How much of you is still you, {o}?"),
];
const SELVES: &[Say] = &[
    (|_, q| q.nature == Nature::Coward, "I've counted the ways out. There is one. It's behind us."),
    (|_, q| q.nature == Nature::Hothead, "What are we waiting for? They are right there."),
    (|_, q| q.nature == Nature::Joker, "A boar, a toad and a moth walk into a wood. We were there."),
    (|_, q| q.nature == Nature::Loyal, "I'm here, {o}. Where else would I be?"),
    (|_, q| q.nature == Nature::Greedy, "If you don't want that bread, {o}, I know somebody."),
    (|_, q| q.nature == Nature::Stubborn, "We go on. That was never the question."),
    (|_, q| q.nature == Nature::Brave, "My legs shake too. They are only quiet about it."),
    (|_, q| q.good == Quirk::Hums, "Hm, hm, hmm. Sorry. Was I doing it again?"),
    (|_, q| q.good == Quirk::LastOfNine, "We were nine at home. Mother still cooks for ten."),
    (|_, q| q.good == Quirk::Grudge, "{e} owes me a night's sleep."),
    (|_, q| q.good == Quirk::LuckyCoin, "Heads, we live. Best of three, then."),
    (|_, q| q.good == Quirk::Poacher, "Father would have sold this whole wood by now."),
    (|_, q| q.good == Quirk::NightEyes, "There's something behind you, {o}. No, don't turn round."),
    (|_, q| q.good == Quirk::BigHands, "I broke the cup. And the other cup."),
    (|_, q| q.flaw == Quirk::Superstitious, "Thirteen mushrooms. Don't step on the last one."),
    (|_, q| q.flaw == Quirk::BellDeaf, "What? No, I'm not cold."),
    (|_, q| q.flaw == Quirk::SweetTooth, "Who ate the honey? I mean, somebody ate the honey."),
    (|_, q| q.flaw == Quirk::LightSleeper, "I'll watch. I'd be awake anyway."),
    (|_, q| q.flaw == Quirk::Sleepwalker, "If I go for a walk tonight, turn me round."),
    (|_, q| q.flaw == Quirk::OldWound, "My knee says rain. My knee is never wrong."),
    (|_, q| q.flaw == Quirk::TooTall, "Every branch down here knows my forehead."),
    (|_, q| q.flaw == Quirk::WeakLungs, "One moment. No. One more moment."),
];
fn told(run: &Run, q: &Person, line: &str) -> String {
    let other = run.alive().find(|o| o.id != q.id).map_or("", |o| o.name());
    let elder = run.herd.iter().find(|b| b.id == run.elder).map(|b| b.name()).unwrap_or_default();
    line.replace("{o}", other).replace("{e}", &elder).replace("{d}", run.graves.last().map_or("", |g| g.0.name()))
}
/// What somebody says who goes down for the first time.
pub fn first(run: &Run, q: &Person) -> String {
    let fits: Vec<&str> = SELVES.iter().filter(|s| s.0(run, q)).map(|s| s.1).collect();
    told(run, q, fits[q.id as usize % fits.len()])
}
/// Two of them say something, and the same all evening. Whoever sits alone talks once.
pub fn evening(run: &Run) -> Vec<(u32, String)> {
    let mut dice = Dice(run.dice.0 ^ 0xf13e);
    let mut who: Vec<&Person> = run.alive().collect();
    dice.shuffle(&mut who);
    let alone = who.len() < 2;
    let mut said: Vec<(u32, String)> = vec![];
    // The first speaks of today or of what has grown, if there is something to say. The second is only themselves.
    for tables in [&[NEWS, PARTS, SELVES][..], &[PARTS, SELVES]] {
        let one = tables.iter().find_map(|t| {
            let fits: Vec<(&Person, &str)> = who.iter().filter(|q| said.iter().all(|s| s.0 != q.id)).flat_map(|q| t.iter().filter(|s| s.0(run, q) && !(alone && s.1.contains("{o}"))).map(|s| (*q, s.1))).collect();
            (!fits.is_empty()).then(|| fits[dice.pick(fits.len())])
        });
        if let Some((q, line)) = one { said.push((q.id, told(run, q, line))) }
    }
    said
}

#[test]
fn somebody_always_has_something_to_say() {
    for seed in 0..300 {
        let mut run = Run::new(seed);
        for alive in (1..4).rev() {
            for q in run.people.iter_mut().skip(alive) { q.dead = true }
            let said = evening(&run);
            assert_eq!(said.len(), alive.min(2), "seed {seed}, {alive} alive");
            assert!(said.iter().all(|s| run.alive().any(|q| q.id == s.0) && !s.1.contains('{') && !s.1.contains(", .") && !s.1.contains(" ,")), "{said:?}");
        }
    }
}
