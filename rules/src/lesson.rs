//! Seven small boards to learn on, by the real rules. An old hunter says what to try and why it worked. Only who stands where, and how much HP is left, is set.
use crate::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lesson {
    Turn,
    Signs,
    Ground,
    Kin,
    Thrice,
    Half,
    Edge,
}
pub const LESSONS: &[Lesson] = &[Lesson::Turn, Lesson::Signs, Lesson::Ground, Lesson::Kin, Lesson::Thrice, Lesson::Half, Lesson::Edge];

/// One order of yours, and what it shows.
pub struct Step {
    /// A new board. Without one the last goes on.
    pub board: Option<Fight>,
    /// Who should do what: from where, if that matters, and with which skill on whom. Nobody: the round ends.
    pub order: Option<(u32, Option<Hex>, Option<(usize, u32)>)>,
    /// So that it comes out as it is told.
    pub dice: u64,
    pub say: String,
    /// It went as it should: why it did.
    pub why: String,
    /// It didn't.
    pub no: &'static str,
    goal: fn(&Fight, &[Event]) -> bool,
}
impl Step {
    /// Whether that is what this step wanted to show. `ev` is everything since the order was given.
    pub fn met(&self, f: &Fight, ev: &[Event]) -> bool {
        (self.goal)(f, ev)
    }
}

pub const WREN: u32 = FOLK + 1;
pub const BRAM: u32 = FOLK + 2;
pub const HAZEL: u32 = FOLK + 3;
/// The first beast on the board, and the second.
const ONE: u32 = 1;
const TWO: u32 = 2;

/// A hex of a lesson's board. The rows go down by an even number, or their neighbours would be others.
const fn at(x: i32, y: i32) -> Hex {
    Hex(x + 2, y + 2)
}
/// A board of letters: A, W and H are Wren, Bram and Hazel. f s m b t n are young beasts, F S M B T N grown ones, numbered as they are read. # rock, ~ water, ^ thorns, o a pit.
/// The board shows the middle of the field.
fn board(rows: [&str; 5], place: usize) -> Fight {
    let mut b = Board { tiles: vec![Tile::Ground; CELLS], start: at(0, 2), shape: 0, place, view: 0 };
    let (mut party, mut pack, mut spots) = (vec![], vec![], vec![]);
    for (y, row) in rows.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            let h = at(x as i32, y as i32);
            b.tiles[h.idx()] = match c { '#' => Tile::Rock, '~' => Tile::Water, '^' => Tile::Thorn, 'o' => Tile::Pit, _ => Tile::Ground };
            if let Some(k) = "AWH".find(c) {
                let mut p = Person::new(FOLK + 1 + k as u32, k as u8, CLASSES[k], 0, &mut Dice(1));
                (p.nature, p.flaw) = (Nature::Brave, Quirk::SweetTooth);
                for (i, s) in FIRST[k].into_iter().enumerate() { p.skills[i] = Some(s) }
                p.hp = p.max_hp();
                party.push(p);
                spots.push((p.id, h));
            } else if let Some(k) = "fsmbtn".find(c.to_ascii_lowercase()) {
                let id = pack.len() as u32 + 1;
                pack.push(Beast { age: if c.is_uppercase() { GROWN } else { 0 }, ..Beast::new(id, BODIES[k]) });
                spots.push((id, h));
            }
        }
    }
    let (mut f, _) = Fight::new(Cast { board: b, party, pack, elder: None, stakes: 0, extra: 24, seen: 0, gentle: true, drowsy: vec![] }, &mut Dice(1));
    for u in &mut f.units {
        u.at = spots.iter().find(|a| a.0 == u.id).unwrap().1;
        // Only one lesson is about what they do at half their HP.
        u.asked = !u.man();
    }
    f
}
/// The same with somebody changed, and the first round begun.
fn set(mut f: Fight, change: &[(u32, fn(&mut Figure))]) -> Option<Fight> {
    for (id, how) in change { how(f.units.iter_mut().find(|u| u.id == *id).unwrap()) }
    f.open();
    Some(f)
}
fn hurt(ev: &[Event], whom: u32) -> bool {
    ev.iter().any(|e| matches!(e, Event::Hurt { id, .. } if *id == whom))
}
fn hurt_by(ev: &[Event], who: u32) -> bool {
    ev.iter().any(|e| matches!(e, Event::Hurt { by: Some(b), .. } if *b == who))
}
fn thrice(ev: &[Event], who: u32) -> bool {
    ev.iter().any(|e| matches!(e, Event::Hurt { by: Some(b), crit: true, .. } if *b == who))
}
impl Lesson {
    pub fn name(self) -> &'static str {
        ["Your turn", "What they are about to do", "The ground does the work", "Let them hit each other", "Three times as much", "Half its HP", "The Edge and fear"][self as usize]
    }
    /// What it is about.
    pub fn text(self) -> &'static str {
        [
            "Pick one, walk, hit. Each of yours once, in any order.",
            "Read the sign over a beast, and stand somewhere else.",
            "Push them into thorns, rocks, water, pits and each other.",
            "The Boar runs into the first in its way. Let that be its friend.",
            "On a beast that is pinned, asleep or in the water.",
            "It runs or it changes. And if it gets away, it has learnt.",
            "0 HP isn't dead yet. Ten fear isn't the end either.",
        ][self as usize]
    }
    pub fn steps(self) -> Vec<Step> {
        let step = |board, order, say: &str, why: String, no, goal| Step { board, order, dice: 1, say: say.into(), why, no, goal };
        // At half its HP, and what comes next is not decided.
        const HALF: fn(&mut Figure) = |u| (u.hp, u.asked) = (u.max / 2 + 1, false);
        match self {
            Lesson::Turn => vec![
                step(
                    set(board(["", ".W......", ".....b..", ".A......", ""], 0), &[]), Some((BRAM, Some(at(4, 1)), Some((0, ONE)))),
                    "I'm Edda. I hunted down there until my knees gave up. In a round each of yours gets one order: walk, then do one thing.",
                    "He walked and he hit, and that was his order. His hammer also pushes.".into(),
                    "Bram didn't hit the Boar.", |_, ev| hurt_by(ev, BRAM),
                ),
                step(
                    None, Some((WREN, None, Some((0, ONE)))),
                    "Now Wren. Her bow reaches 5 hexes, but never a neighbour. She can shoot from where she is.",
                    "All of yours had their order, so it was the Boar's turn. That is a round: first yours, in any order you like, then theirs.".into(),
                    "Wren didn't hit the Boar.", |f, ev| hurt_by(ev, WREN) && f.round > 1,
                ),
            ],
            Lesson::Signs => vec![
                step(
                    set(board(["", "...H...B", "", "", "...W..S."], 0), &[]), Some((HAZEL, Some(at(1, 1)), None)),
                    "The sign over a beast says what it will do. The Boar is first. It wants whoever stands in a straight line with it: that is Hazel. Walk her out of reach.",
                    "Now its sign says it only walks. A sign is right as long as everybody stands still, and it changes as soon as you do.".into(),
                    "The Boar still reaches somebody. Walk Hazel farther away.", |f, _| f.signs().iter().all(|s| s.id != ONE || !matches!(s.does, Does::Hits { .. })),
                ),
                step(
                    None, Some((BRAM, Some(at(1, 3)), None)),
                    "The Shellback is second. It wants whoever is nearest: that is Bram. It walks 3 hexes and then hits a neighbour, so 5 hexes away he is safe.",
                    "They both came closer, and nobody lost a thing.".into(),
                    "Somebody was still in reach.", |f, ev| f.round > 1 && !hurt(ev, BRAM) && !hurt(ev, HAZEL),
                ),
            ],
            Lesson::Ground => vec![
                step(
                    set(board(["", "....W...", "....t^..", "", ""], 0), &[]), Some((BRAM, Some(at(3, 2)), Some((0, ONE)))),
                    "Bram's hammer pushes 1 hex, straight away from him. There are thorns beside that Toad. So it matters where he stands.",
                    format!("Thorns take {SLAM} HP from a beast and only {SCRAPE} from one of yours. That is more than Bram's arm can do."),
                    "It didn't land in the thorns. Toad in the middle, Bram on one side, thorns on the other.", |_, ev| ev.iter().any(|e| matches!(e, Event::Hurt { by: None, much: SLAM, .. })),
                ),
                step(
                    set(board(["", "", "...W.nt.", "", ""], 0), &[]), Some((BRAM, None, Some((0, ONE)))),
                    "No thorns this time. But another one stands right behind it.",
                    format!("Whoever is pushed into somebody loses {SLAM} HP, and whoever they run into loses {SLAM} too. A rock or the border of the field does the same."),
                    "They didn't run into each other. Push the Newt straight at the Toad.", |_, ev| ev.iter().any(|e| matches!(e, Event::Shove(_, _, Crash::Body(_), _))),
                ),
                step(
                    set(board(["", "", "..W.bo..", "", ""], 3), &[]), Some((BRAM, None, Some((0, ONE)))),
                    "And that is a pit.",
                    "A beast in a pit is dead, however much HP it had. One of yours would climb out again with 0 HP.".into(),
                    "It still stands. Push it straight into the pit.", |_, ev| ev.iter().any(|e| matches!(e, Event::Die(_))),
                ),
            ],
            Lesson::Kin => vec![
                step(
                    set(board(["", ".H......", "....t..B", "", ""], 0), &[]), Some((HAZEL, Some(at(1, 2)), None)),
                    "A grown Boar runs straight at whoever it wants and hits the first body in its way. It doesn't care whose. So let it run into the Toad.",
                    "A beast that hits its own kind always does three times as much: that was the red number on the Toad. And it was a trick of yours, and we call it Goad. There are twelve, and my book has them all.".into(),
                    "The Toad wasn't in its way. Boar, Toad, Hazel, all on one straight line.", |_, ev| ev.iter().any(|e| matches!(e, Event::Ruse(Ruse::Goad, _))),
                ),
            ],
            Lesson::Thrice => vec![
                step(
                    set(board(["", "", ".H..T...", "A.......", ""], 1), &[]), Some((HAZEL, None, Some((2, ONE)))),
                    "Hazel can put a beast to sleep. The dust is her third skill.",
                    "It sleeps until something hurts it, 2 turns at most.".into(),
                    "The Toad isn't asleep.", |_, ev| ev.iter().any(|e| matches!(e, Event::Asleep(ONE))),
                ),
                step(
                    None, Some((WREN, None, Some((0, ONE)))),
                    "Now let Wren shoot it.",
                    "A hit on a beast that sleeps does three times as much. We call that critical. It woke up from it, so you only get one.".into(),
                    "Wren didn't hit it in its sleep.", |_, ev| thrice(ev, WREN),
                ),
                step(
                    set(board(["", "", ".W..B~..", ".A......", ""], 1), &[]), Some((WREN, None, Some((1, ONE)))),
                    "Another way. Wren's second skill pins a beast to the ground.",
                    "It can't walk in its next turn, and until then every hit on it does three times as much, not only the first.".into(),
                    "The Boar isn't pinned.", |_, ev| ev.iter().any(|e| matches!(e, Event::Pinned(ONE))),
                ),
                step(
                    None, Some((BRAM, None, Some((0, ONE)))),
                    "Now Bram's hammer. There is water behind it.",
                    format!("Three times the hammer, and {SLAM} HP for the fall. In the water it loses 2 turns, and every hit on it there is critical too."),
                    "It isn't in the water. Push it straight in.", |_, ev| thrice(ev, BRAM) && ev.iter().any(|e| matches!(e, Event::Shove(_, _, Crash::Water, _))),
                ),
            ],
            Lesson::Half => vec![
                Step { dice: 2, ..step(
                    set(board(["", "", "...A..b.", "..W.t...", ""], 0), &[(ONE, HALF), (TWO, HALF)]), Some((WREN, None, Some((0, ONE)))),
                    "Half their HP is the line in the middle of the bar. This Boar is almost there.",
                    format!("Below half a beast runs away, {}.", often(FLIGHT)),
                    "Wren didn't hit the Boar.", |_, ev| ev.iter().any(|e| matches!(e, Event::Runs(ONE))),
                ) },
                Step { dice: 0, ..step(
                    None, Some((BRAM, None, Some((0, TWO)))),
                    "Now the Toad.",
                    "Or it stays, and something wild grows on it. That frightens your people: the purple dots are their fear.".into(),
                    "Bram didn't hit the Toad.", |f, ev| ev.iter().any(|e| matches!(e, Event::Changes(TWO, _))) && f.round > 1,
                ) },
                step(
                    None, None,
                    "Now the Boar. It is at the border and leaves at its next turn. Let it go, this once.",
                    format!("The Boar got away, and one night it comes back. An arrow hurt it, so by then it has learnt the answer to arrows: {}. Only the dead learn nothing.", Way::Arrow.answer().text()),
                    "This time it should get away.", |_, ev| ev.iter().any(|e| matches!(e, Event::Gone(ONE))),
                ),
            ],
            Lesson::Edge => vec![
                step(
                    set(board(["", "", "...H..f.", ".W......", ""], 0), &[(HAZEL, |u| u.hp = 2), (ONE, |u| u.hp = 3)]), None,
                    "Hazel has 2 HP left, and nobody outruns a Fox. End the round and see what happens.",
                    format!("At 0 HP she isn't dead. She stands on the Edge: from now on every hit kills her {}, until somebody heals her. And everybody who saw it gets {DREAD} fear, the purple dots.", often(DEATH)),
                    "End the round, just this once.", |_, ev| ev.iter().any(|e| matches!(e, Event::Edge(HAZEL))),
                ),
                step(
                    None, Some((HAZEL, None, Some((0, ONE)))),
                    "She can still do everything she could before. The Fox is almost dead too, so hit it first.",
                    format!("A kill takes 1 fear from whoever did it. At {TERROR} fear they break: until the next fire they don't always do what you say. Or, {}, they rise above it and are stronger than before.", often(RISES)),
                    "Hazel didn't hit the Fox.", |_, ev| ev.iter().any(|e| matches!(e, Event::Die(ONE))),
                ),
            ],
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// The order as the page would give it: from the best place if none is named.
    fn give(f: &mut Fight, s: &Step) -> Vec<Event> {
        let Some((who, to, skill)) = s.order else {
            let (round, mut ev) = (f.round, vec![]);
            while f.round == round && let Next::You(id) = f.next() { let at = f.find(id).unwrap().at; ev.extend(f.act(Act::Do(at, None)).unwrap()) }
            return ev;
        };
        assert!(f.pick(who), "{who} can't act");
        let skill = skill.map(|(slot, on)| (slot, f.find(on).unwrap().at));
        let to = to.unwrap_or_else(|| skill.and_then(|(slot, at)| f.stand(slot, at, None)).unwrap());
        f.act(Act::Do(to, skill)).unwrap()
    }
    #[test]
    fn every_lesson_shows_what_it_says() {
        for &l in LESSONS {
            let mut f = None;
            for (n, mut s) in l.steps().into_iter().enumerate() {
                if let Some(b) = s.board.take() { f = Some(b) }
                let f = f.as_mut().unwrap();
                f.reseed(s.dice);
                assert!(!s.met(f, &[]) || s.order.is_none(), "{l:?} {n} is over before it begins");
                // Whoever does nothing has not done it.
                if s.order.is_some() {
                    let (mut idle, mut ev) = (f.clone(), vec![]);
                    let round = idle.round;
                    while idle.round == round { ev.extend(match idle.next() { Next::You(id) => { let at = idle.find(id).unwrap().at; idle.act(Act::Do(at, None)).unwrap() } _ => idle.step() }) }
                    assert!(!s.met(&idle, &ev), "{l:?} {n} is done by doing nothing");
                }
                let mut ev = give(f, &s);
                while !s.met(f, &ev) && let Next::Other(_) = f.next() { ev.extend(f.step()) }
                assert!(s.met(f, &ev), "{l:?} {n}: {ev:#?}");
            }
        }
    }
}
