//! The small pictures of things that have no body: skills, natures, quirks, wild things, answers, conditions.
use nights_rules::*;

fn file(name: &str) -> String {
    format!("icons/{}", name.to_lowercase().replace(' ', "-").replace("'s", ""))
}
pub fn skill(s: Skill) -> String { file(s.name()) }
pub fn trick(t: Trick) -> String { file(t.name()) }
pub fn nature(n: Nature) -> String { file(&format!("nature-{}", n.name())) }
pub fn quirk(q: Quirk) -> String {
    file(["quirk-other-half", "quirk-grudge", "quirk-hums", "quirk-lucky-coin", "quirk-big-hands", "quirk-poacher", "quirk-sleepwalker", "quirk-too-tall", "quirk-old-wound", "quirk-sweet-tooth", "quirk-weak-lungs", "quirk-superstitious", "quirk-light-sleeper"][q as usize])
}
pub fn wild(w: Wild) -> String { file(&format!("wild-{}", w.name())) }
pub fn gift(g: Gift) -> String { file(["swift", "shell", "wings", "tusks", "venom", "ember"][g as usize]) }
/// The twelve tricks he can find.
pub fn ruse(r: Ruse) -> String { file(r.name()) }
/// Conditions: asleep, pinned, poisoned, burning, hexed, frozen.
pub fn is(name: &str) -> String { format!("icons/is-{name}") }

#[test]
fn every_icon_is_painted() {
    let all = SKILLS.iter().map(|&s| skill(s)).chain(TRICKS.iter().map(|&t| trick(t))).chain(NATURES.iter().map(|&n| nature(n))).chain(QUIRKS.iter().map(|&q| quirk(q))).chain(WILDS.iter().map(|&w| wild(w))).chain(GIFTS.iter().map(|&g| gift(g))).chain(RUSES.iter().map(|&r| ruse(r)))
        .chain(["asleep", "pinned", "poisoned", "burning", "hexed", "weak", "frozen"].map(is)).chain(["runs", "fear"].map(|n| format!("icons/{n}")));
    let missing: Vec<String> = all.filter(|n| !crate::assets().join(format!("{n}.png")).exists()).collect();
    assert!(missing.is_empty(), "{missing:?}");
}
/// The same for those that a page calls by the name of their file.
#[test]
fn every_picture_a_page_names_is_there() {
    let mut files: Vec<_> = ["src", "src/battle", "src/show"].iter().flat_map(|d| std::fs::read_dir(d).unwrap()).map(|f| f.unwrap().path()).collect();
    files.retain(|f| f.extension().is_some_and(|e| e == "rs"));
    let (mut seen, mut missing) = (0, vec![]);
    for text in files.iter().map(|f| std::fs::read_to_string(f).unwrap()) {
        for (before, folder) in [("\"icons/", "icons"), ("badge(\"", "icons"), ("\"goods/", "goods"), ("\"ui/", "ui"), ("\"props/", "props")] {
            for name in text.split(before).skip(1).filter_map(|t| t.split('"').next()).filter(|n| !n.is_empty() && !n.contains('{')) {
                seen += 1;
                if !crate::assets().join(format!("{folder}/{name}.png")).exists() { missing.push(format!("{folder}/{name}")) }
            }
        }
    }
    assert!(seen > 60 && missing.is_empty(), "{seen} {missing:?}");
}
