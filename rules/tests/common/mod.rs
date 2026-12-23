//! What the tests share: a plain hunter, every legal act, and what must hold after any of them.
#![allow(dead_code)]
use nights_rules::*;

pub fn hunter(id: u32, body: Body, level: i32) -> Hunter {
    Hunter { id, name: name(id), body, gift: None, second: None, level, parents: None, known: false, felled: 0, glory: 0, fed: 0, loot: None }
}
/// Attacks count three times, or random play would mostly walk.
pub fn acts(f: &Fight) -> Vec<Act> {
    if !f.kneeling.is_empty() {
        return vec![Act::Finish, Act::Spare(0), Act::Spare(1), Act::Spare(KEEP)];
    }
    let mut all: Vec<Act> = f.reach().into_iter().map(|r| Act::Walk(r.0)).collect();
    for i in (0..f.skills().len()).filter(|&i| f.ready(i)) {
        let t: Vec<_> = f.targets(i).into_iter().map(|t| Act::Use(i, t)).collect();
        (0..3).for_each(|_| all.extend(&t));
    }
    for u in f.units.iter().filter(|u| u.friend) {
        all.extend(f.sends(u.id()).into_iter().map(|h| Act::Send(u.id(), h)));
    }
    for i in 0..f.hero.tools.len() {
        all.extend(f.throws(i).into_iter().map(|h| Act::Tool(i, h)));
    }
    all.push(Act::End);
    all
}
pub fn holds(f: &Fight, why: &str) {
    let up: Vec<_> = f.units.iter().filter(|u| u.up()).collect();
    for (i, u) in up.iter().enumerate() {
        // The last step of a valley can end among your own.
        assert!(u.at.valid() && (u.at != f.at || u.friend && f.over.is_some()) && !f.hares.contains(&u.at), "{why}: {:?} stands on somebody", u.hunter.body);
        assert!(up[..i].iter().all(|o| o.at != u.at), "{why}: two hunters on {:?}", u.at);
    }
    assert!(f.units.iter().all(|u| (0..=u.max_hp).contains(&u.hp)) && (0..=f.hero.max_hp).contains(&f.hero.hp), "{why}: HP out of bounds");
    assert!(f.hares.len() < 6 && (1..f.hares.len()).all(|i| !f.hares[..i].contains(&f.hares[i])) && !f.hares.contains(&f.at), "{why}: hares {:?}", f.hares);
    let ground = f.board.tile(f.at);
    assert!(!matches!(ground, Tile::Rock | Tile::Pit) && f.ap >= 0 && f.block >= 0, "{why}: on {ground:?}, {} AP, block {}", f.ap, f.block);
}
/// The forecast shows exactly the night that came: every event, and every last field of the state.
pub fn foretold(told: &Forecast, ev: &[Event], f: &Fight, why: &str) {
    assert_eq!(told.events, ev, "{why}");
    assert!(serde_json::to_string(&told.after).unwrap() == serde_json::to_string(f).unwrap(), "{why}: another state");
}
