//! The small pictures of things that have no body: skills, natures, quirks, wild things, answers, conditions.
use nights_rules::*;

fn file(name: &str) -> String {
    format!("icons/{}", name.to_lowercase().replace(' ', "-").replace("'s", ""))
}
pub fn skill(s: Skill) -> String { file(s.name()) }
pub fn trick(t: Trick) -> String { file(t.name()) }
pub fn nature(n: Nature) -> String { file(&format!("nature-{}", n.name())) }
pub fn quirk(q: Quirk) -> String {
    file(["quirk-last-of-nine", "quirk-grudge", "quirk-hums", "quirk-lucky-coin", "quirk-big-hands", "quirk-poacher", "quirk-sleepwalker", "quirk-too-tall", "quirk-old-wound", "quirk-sweet-tooth", "quirk-weak-lungs", "quirk-superstitious", "quirk-light-sleeper"][q as usize])
}
pub fn wild(w: Wild) -> String { file(&format!("wild-{}", w.name())) }
pub fn gift(g: Gift) -> String { file(["swift", "shell", "wings", "tusks", "venom", "ember"][g as usize]) }
/// The twelve tricks he can find, in the order of `Ruse`.
pub fn ruse(r: Ruse) -> String {
    file(["boon-landslide", "boon-goad", "avalanche", "blaze", "boon-nightmare", "boon-domino", "boon-pyre", "undertow", "boon-sleepwalk", "pin", "boon-feint", "watch"][r as usize])
}
/// Conditions: asleep, pinned, poisoned, burning, hexed, frozen.
pub fn is(name: &str) -> String { format!("icons/is-{name}") }

#[test]
fn every_icon_is_painted() {
    let all = SKILLS.iter().map(|&s| skill(s)).chain(TRICKS.iter().map(|&t| trick(t))).chain(NATURES.iter().map(|&n| nature(n))).chain(QUIRKS.iter().map(|&q| quirk(q))).chain(WILDS.iter().map(|&w| wild(w))).chain(GIFTS.iter().map(|&g| gift(g))).chain(RUSES.iter().map(|&r| ruse(r)))
        .chain(["asleep", "pinned", "poisoned", "burning", "hexed", "frozen"].map(is)).chain(["runs", "fear"].map(|n| format!("icons/{n}")));
    let missing: Vec<String> = all.filter(|n| !crate::assets().join(format!("{n}.png")).exists()).collect();
    assert!(missing.is_empty(), "{missing:?}");
}
