//! The small pictures of things that have no body: skills, natures, quirks, wild things, answers, conditions.
use nights_rules::*;

fn file(name: &str) -> String {
    format!("icons/{}", name.to_lowercase().replace(' ', "-").replace("'s", ""))
}
pub fn skill(s: Skill) -> String { file(s.name()) }
pub fn trick(t: Trick) -> String { file(t.name()) }
pub fn nature(n: Nature) -> String { file(&format!("nature-{}", n.name())) }
pub fn quirk(q: Quirk) -> String {
    file(["quirk-left-handed", "quirk-night-eyes", "quirk-big-hands", "quirk-lucky-coin", "quirk-grudge", "quirk-poacher", "quirk-hums", "quirk-last-of-nine", "quirk-sleepwalker", "quirk-too-tall", "quirk-old-wound", "quirk-sweet-tooth", "quirk-bell-deaf", "quirk-weak-lungs", "quirk-superstitious", "quirk-light-sleeper"][q as usize])
}
pub fn wild(w: Wild) -> String { file(&format!("wild-{}", w.name())) }
pub fn gift(g: Gift) -> String { file(["swift", "shell", "wings", "tusks", "venom", "ember"][g as usize]) }
/// Conditions: asleep, pinned, poisoned, burning, marked, hexed, frozen.
pub fn is(name: &str) -> String { format!("icons/is-{name}") }

#[test]
fn every_icon_is_painted() {
    let all = SKILLS.iter().map(|&s| skill(s)).chain(TRICKS.iter().map(|&t| trick(t))).chain(NATURES.iter().map(|&n| nature(n))).chain(QUIRKS.iter().map(|&q| quirk(q))).chain(WILDS.iter().map(|&w| wild(w))).chain(GIFTS.iter().map(|&g| gift(g)))
        .chain(["asleep", "pinned", "poisoned", "burning", "marked", "hexed", "frozen"].map(is)).chain(["runs", "light", "fear", "wait"].map(|n| format!("icons/{n}")));
    let missing: Vec<String> = all.filter(|n| !crate::assets().join(format!("{n}.png")).exists()).collect();
    assert!(missing.is_empty(), "{missing:?}");
}
