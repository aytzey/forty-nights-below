//! The wood's turn, as a small play under the great tree. First the Elder, which learns what hurt the wood most. Whoever got away comes in hurt, and leaves with the answer to what hurt it.
//! Then those behind the door you did not take, then the young and what they have from whom, and in the end the whole wood that waits for you.
//! What hurt them most hangs over all of it.
use crate::{card, dress::*, game::*, kit::*, pages::{figure, ground_shadow}, paint::*, show::*, sound::{Mood, voice}};
use nights_rules::*;

/// One moment of the night.
pub enum Beat<'a> {
    /// The Elder, before and after. It learns without having been there. Or whoever leads from now on.
    Leads((Beast, Beast)),
    /// It got away. Before and after.
    Learns((Beast, Beast)),
    /// The others who did, when there are too many to look at each.
    Others(Vec<&'a (Beast, Beast)>),
    /// They stood behind a door you did not take.
    Left(Vec<&'a (Beast, Beast)>),
    /// One of the young, with both its parents.
    Child(&'a Birth),
    /// All the other young.
    Litter(Vec<&'a Birth>),
    Came(&'a [Beast]),
    /// The whole wood. It waits for you.
    Wood,
}
/// The longest a night plays by itself. When more happens, it is told faster.
const ALL: f32 = 22.;
/// When somebody who comes in stands, when it turns into somebody else, and when it shows what it can do now.
const IN: f32 = 0.6;
const BLOOM: f32 = 1.3;
const SHOW: f32 = 1.95;
/// When a child stands between its parents.
const BORN: f32 = 1.05;

/// Long enough to read its last line, which comes about two seconds in. A click leads on at once.
fn long(b: &Beat) -> f32 {
    match b { Beat::Leads(_) | Beat::Learns(_) => 4.4, Beat::Others(_) => 4., Beat::Left(_) => 4.2, Beat::Child(_) => 3.8, Beat::Litter(_) => 3.6, Beat::Came(_) => 2.6, Beat::Wood => 0. }
}
/// The one that leads the wood, before and after this night.
fn elder(run: &Run, d: &Dusk) -> Option<(Beast, Beast)> {
    let now = *run.herd.iter().find(|b| b.id == run.elder)?;
    // As you met it, or at the camp as it was when you went down.
    let was = d.grown.iter().find(|g| g.1.id == now.id).map(|g| g.0).or(run.led.filter(|b| b.id == now.id && run.layer > CAMP));
    let was = was.unwrap_or(Beast { elder: run.led.is_none_or(|b| b.id == now.id), ..now });
    if !was.elder { return Some((was, now)) }
    // Whatever it went through itself, it thinks about what hurt the wood.
    let mut hurt = [0; 6];
    if let Some(w) = d.lesson { hurt[w as usize] = 1 }
    Some((Beast { hurt, ..was }, now))
}
pub fn beats<'a>(run: &Run, d: &'a Dusk) -> Vec<Beat<'a>> {
    let (away, left): (Vec<_>, Vec<_>) = d.grown.iter().filter(|g| g.0.id != run.elder).partition(|g| g.0.today == Today::Away);
    // Whoever learnt something comes first. With many, two of them stand for all.
    let mut away: Vec<&(Beast, Beast)> = away;
    away.sort_by_key(|g| g.0.gift == g.1.gift);
    let rest = if away.len() > 3 { away.split_off(2) } else { vec![] };
    let mut all: Vec<Beat> = elder(run, d).map(Beat::Leads).into_iter().chain(away.into_iter().map(|g| Beat::Learns(*g))).collect();
    if !rest.is_empty() { all.push(Beat::Others(rest)) }
    if !left.is_empty() { all.push(Beat::Left(left)) }
    let mut born: Vec<&Birth> = d.born.iter().collect();
    // The one that has most from its parents, best of all from one you know.
    born.sort_by_key(|b| std::cmp::Reverse(traits(b).iter().map(|t| 2 + t.from.is_some() as usize).sum::<usize>() * 2 + b.mother.named() as usize));
    if let Some((first, rest)) = born.split_first() {
        all.push(Beat::Child(first));
        if !rest.is_empty() { all.push(Beat::Litter(rest.to_vec())) }
    }
    if !d.came.is_empty() { all.push(Beat::Came(&d.came)) }
    all.push(Beat::Wood);
    all
}
/// When each moment begins, and how much faster than written it is played.
fn clock(all: &[Beat]) -> (Vec<f32>, f32) {
    let pace = (all.iter().map(long).sum::<f32>() / ALL).max(1.);
    let mut t = 0.;
    (all.iter().map(|b| { let at = t; t += long(b) / pace; at }).collect(), pace)
}
/// Where a click leads: to the next moment. Nowhere: the night is over.
pub fn next(run: &Run, d: &Dusk, t: f32) -> Option<f32> {
    let (from, _) = clock(&beats(run, d));
    if let Some(&at) = from.iter().find(|&&at| at > t) { return Some(at + 0.001) }
    // A click that was meant for the moment before doesn't send you on.
    (t - from[from.len() - 1] < 0.5 && from.len() > 1).then_some(t)
}
/// Sounds of the night and when they are due.
pub fn cues(run: &Run, d: &Dusk) -> Vec<(f32, Cue)> {
    let all = beats(run, d);
    let (from, pace) = clock(&all);
    let cry = |b: &Beast, m: Mood, loud: f32| { let c = voice(b, m); (c.0, loud, c.1) };
    let shown = |b: &Beast, loud: f32| if b.wild == Some(Wild::Moonmad) { ("howl", loud, 1.) } else { cry(b, Mood::Call, loud) };
    all.iter().zip(from).flat_map(|(b, from)| {
        let due: Vec<(f32, Cue)> = match b {
            Beat::Leads((was, now)) | Beat::Learns((was, now)) => {
                let mut due = vec![(0.12, cry(was, if now.elder { Mood::Call } else { Mood::Hurt }, 0.5)), (BLOOM - 0.9, ("evolve", 0.9, 0.9)), (SHOW + 0.95, shown(now, 0.6))];
                if let Some(w) = was.sore() { due.push((IN + 0.02, hurts(w))) }
                if now.gift != was.gift && let Some(g) = now.gift { due.push((SHOW + 0.28, shows(g))) }
                due
            }
            Beat::Others(them) | Beat::Left(them) => vec![(0.05, ("leave", if matches!(b, Beat::Left(_)) { 0.6 } else { 0. }, 0.8)), (BLOOM - 0.9, ("evolve", 0.9, 0.8)), (BLOOM + 0.6, shown(&them[0].1, 0.5))],
            Beat::Child(b) => vec![(0.4, cry(&b.mother, Mood::Call, 0.4)), (BORN - 0.1, ("born", 0.6, 1.)), (BORN + 0.8, cry(&b.cub, Mood::Happy, 0.6))],
            Beat::Litter(all) => all.iter().enumerate().map(|(i, b)| (0.2 + pop(i, all.len()), cry(&b.cub, Mood::Happy, 0.35))).collect(),
            Beat::Came(all) => vec![(0.1, ("step", 0.6, 0.8)), (0.5, ("step", 0.6, 0.8)), (0.8, cry(&all[0], Mood::Call, 0.4))],
            Beat::Wood => vec![(0.1, ("long-bell", 0.5, 1.)), (STEP + 0.1, ("thud", 0.7, 0.6))],
        };
        due.into_iter().filter(|c| c.1.1 > 0.).map(move |(t, c)| (from + t / pace, c))
    }).collect()
}
fn hurts(w: Way) -> Cue {
    [("swish", 0.7, 1.), ("slam", 0.7, 1.), ("thud", 0.8, 1.), ("burn", 0.6, 1.), ("slime", 0.6, 1.), ("bite", 0.7, 0.9)][w as usize]
}
fn shows(g: Gift) -> Cue {
    [("swish", 0.7, 1.3), ("stone", 0.8, 0.9), ("wing", 0.7, 0.9), ("thud", 0.8, 0.8), ("slime", 0.7, 0.9), ("blaze", 0.6, 1.1)][g as usize]
}

// ---- words

/// Numbers as you say them.
pub fn count(n: usize) -> &'static str {
    ["None", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten", "Eleven", "Twelve", "Thirteen", "Fourteen", "Fifteen", "Sixteen", "Seventeen", "Eighteen", "Nineteen", "Twenty"].get(n).copied().unwrap_or("Many")
}
/// What one with this answer is like, and what many are like.
const IS: [&str; 6] = ["is swift", "has a shell", "has wings", "has tusks", "is venomous", "burns"];
const ARE: [&str; 6] = ["are swift", "have shells", "have wings", "have tusks", "are venomous", "burn"];
/// The same as a thing you can have from your mother.
pub const THING: [&str; 6] = ["Swift legs", "A shell", "Wings", "Tusks", "Venom", "Fire"];
const ODD: [&str; 8] = ["Two heads", "Giant", "Golden", "Swollen", "Two hearts", "Leeching", "Made of glass", "Moonmad"];

/// What somebody is called when you talk about it: by its name, if you know each other.
pub fn called(b: &Beast) -> String {
    if b.named() { return b.name() }
    let kind = b.kind();
    format!("{} {kind}", if kind.starts_with(['A', 'E', 'I', 'O', 'U']) { "an" } else { "a" })
}
pub fn capital(s: &str) -> String {
    s[..1].to_uppercase() + &s[1..]
}
/// What you did to it, and what it makes of that. Always the same words, so that you learn them.
fn lesson(was: &Beast, now: &Beast) -> (String, String, String) {
    let Some(w) = was.sore() else { return (format!("{} got away unhurt", was.name()), "it only grew".into(), "It saw how you fight.".into()) };
    let why = format!("{} hurt {}", w.name(), was.name());
    let g = w.answer();
    if was.has(g) { return (why, format!("it {} already", IS[g as usize]), "That hurts it half as much. It is why it is still alive.".into()) }
    (why, format!("now it {}", IS[g as usize]), format!("{}: {}.{}", g.name(), crate::card::low(g.text()), gave_up(was, now)))
}
/// What you did most, and what the Elder makes of it. `None`: nobody hurt anybody.
fn crowned(run: &Run, d: &Dusk, was: &Beast, now: &Beast) -> (String, String, String) {
    let name = now.name();
    let does = |g: Gift| format!("{}: {}.", g.name(), crate::card::low(g.text()));
    if !was.elder { return (format!("{name} leads the wood now"), now.gift.map_or(format!("a {}", now.kind()), |g| format!("it {}", IS[g as usize])), crate::card::story(now)) }
    let Some(w) = d.lesson else { return ("Nobody hurt the wood".into(), format!("{name} has learnt nothing"), "It has all winter.".into()) };
    let g = w.answer();
    let why = ["You shot most", "You struck most", "You pushed most", "You burnt most", "You poisoned most", "You let them hit each other"][w as usize].into();
    // At home you don't hear when it learnt that, unless you have met it.
    let sure = run.layer > CAMP || now.body.gift() == g || d.grown.iter().any(|b| b.1.id == now.id);
    if was.has(g) { return (why, format!("{name} {}{}", IS[g as usize], if sure { " already" } else { "" }), does(g)) }
    (why, format!("{name} has learnt: {}", g.name()), does(g) + &gave_up(was, now))
}
/// It has room for one.
fn gave_up(was: &Beast, now: &Beast) -> String {
    was.gift.filter(|_| now.gift != was.gift).map_or(String::new(), |g| format!(" It gave up its {} for that.", ["swift legs", "shell", "wings", "tusks", "venom", "fire"][g as usize]))
}
/// Something a child was born with, and which of the two has it: true is the mother.
struct Trait {
    what: String,
    icon: String,
    from: Option<bool>,
}
fn traits(b: &Birth) -> Vec<Trait> {
    let from = |has: &dyn Fn(&Beast) -> bool| if has(&b.mother) { Some(true) } else { b.father.as_ref().filter(|f| has(f)).map(|_| false) };
    let wild = b.cub.wild.map(|w| Trait { what: ODD[w as usize].into(), icon: crate::icon::wild(w), from: from(&|p| p.wild == Some(w)) });
    let gift = b.cub.gift.map(|g| Trait { what: THING[g as usize].into(), icon: crate::icon::gift(g), from: from(&|p| p.has(g)) });
    wild.into_iter().chain(gift).collect()
}
/// "Two heads like its mother, fire like its father."
fn has_from(b: &Birth) -> String {
    let all = traits(b);
    let like = |t: &Trait| match t.from { Some(true) => " like its mother", Some(false) => " like its father", None => "" };
    match &all[..] {
        [] => format!("an ordinary {}, for now", b.cub.body.name().to_lowercase()),
        [t] if t.from.is_none() => format!("{}, and nobody knows why", t.what.to_lowercase()),
        [t] => t.what.to_lowercase() + like(t),
        [a, b, ..] if a.from == b.from => format!("{} and {}{}", a.what, b.what, like(a)).to_lowercase(),
        // What the wild gave it by itself comes last.
        [a, b, ..] if a.from.is_none() => format!("{}{}, {} all its own", b.what, like(b), a.what).to_lowercase(),
        [a, b, ..] => format!("{}{}, {}{}", a.what, like(a), b.what, like(b)).to_lowercase(),
    }
}
/// What the wood has most of now, how many have it, and how many had it the night before.
fn most(run: &Run, d: &Dusk) -> (Gift, usize, usize) {
    let new = |b: &Beast| d.born.iter().any(|x| x.cub.id == b.id) || d.came.iter().any(|x| x.id == b.id);
    let was = |b: &Beast| d.grown.iter().find(|g| g.1.id == b.id).map_or(*b, |g| g.0);
    GIFTS.iter().map(|&g| (g, run.herd.iter().filter(|b| b.has(g)).count(), run.herd.iter().filter(|b| !new(b) && was(b).has(g)).count()))
        // What has become more counts more than what always was there.
        .max_by_key(|&(g, now, had)| (now + 2 * now.saturating_sub(had), std::cmp::Reverse(g))).unwrap()
}
/// Whoever of yours hurts this way, and with what.
fn yours(run: &Run, w: Way) -> Option<String> {
    let who = run.alive().find(|p| p.skills.iter().flatten().any(|s| s.way() == w && s.harm(3, 5).is_some()))?;
    Some(format!("{}'s {}", who.name(), w.name().to_lowercase()))
}
/// What it means for you that most of them have this.
fn means(run: &Run, g: Gift) -> String {
    let half = |w: Way, or: &str| yours(run, w).map_or(or.into(), |y| format!("{y} will only do half"));
    match g {
        Gift::Swift => half(Way::Arrow, "they will be there before you are"),
        Gift::Shell => half(Way::Blow, "blows will only do half"),
        Gift::Ember => half(Way::Fire, "whoever they bite burns"),
        Gift::Wings => "nobody can push them any more".into(),
        Gift::Tusks => "they hit harder, and they push".into(),
        Gift::Venom => "their bite is poison".into(),
    }
}
/// What they have no answer to yet, among the things your people can do.
fn soft(run: &Run, g: Gift) -> Option<String> {
    let all = [Way::Arrow, Way::Blow, Way::Fire].into_iter().filter(|w| w.answer() != g);
    let (n, w, y) = all.filter_map(|w| Some((run.herd.iter().filter(|b| b.has(w.answer())).count(), w, yours(run, w)?))).min_by_key(|x| x.0)?;
    let has = w.answer() as usize;
    (n * 4 < run.herd.len()).then(|| format!("{} {}. {y} will do.", if n > 0 { format!("Only {}", count(n).to_lowercase()) } else { "None".into() }, if n == 1 { IS[has] } else { ARE[has] }))
}

// ---- the clearing

/// The colour of the light that a way of hurting leaves.
fn hue(w: Option<Way>) -> u32 {
    w.map_or(0xffc46a, |w| [0x7fe8d8, 0xff7a62, 0xf4b84a, 0xff8a3c, 0xa6e04c, 0xf2d9b0][w as usize])
}
/// The thing itself, or for nothing a shut door. Hung by its loop at `at`, `s` high.
pub fn thing(p: &mut Canvas, w: Option<Way>, at: Vec2, s: f32, angle: f32, a: f32) {
    let k = w.map_or(5, |w| w as usize);
    let corner = vec2((k % 3) as f32, (k / 3) as f32) * 512.;
    let mid = at + Vec2::from_angle(angle).rotate(vec2(0., s * 0.47));
    // The sheet has no cell for it.
    if w == Some(Way::Kin) { return card::emblem(p, Way::Kin, mid.x, mid.y, s * 0.6, a) }
    p.stamp("props/things", Some(Rect::from_corners(corner + 1., corner + 511.)), mid.x, mid.y, s, s, angle, WHITE, a);
}
/// The hollow of the great tree on the page, the ground before it, and the small hollows between its roots.
const HOLLOW: Vec2 = vec2(809., 284.);
const DOOR: Vec2 = vec2(809., 338.);
const HOLES: [Vec2; 8] = [vec2(101., 317.), vec2(265., 311.), vec2(440., 292.), vec2(515., 310.), vec2(973., 320.), vec2(1130., 312.), vec2(1358., 318.), vec2(1528., 319.)];
/// Where the thing hangs, and how large.
const HOOK: Vec2 = vec2(806., 62.);
const HANGS: f32 = 268.;
/// How large things are that stand at `y` of the clearing.
fn deep(y: f32) -> f32 { (y - 60.) / 640. }
/// Everybody is painted larger here than on the board.
const BIG: f32 = 1.55;
fn stand(p: &Canvas, g: &Game, b: &Beast, at: Vec2, face: f32) -> Puppet {
    let (sheet, size) = wear(&Kind::Beast(*b), p.art);
    figure(sheet, at.x, at.y, size * BIG * deep(at.y), face, g.now)
}
/// The ground trembles for a moment after `at`.
fn jolt(t: f32, at: f32) -> f32 { if t < at { 0. } else { (-(t - at) * 14.).exp() } }

pub fn draw(p: &mut Canvas, g: &Game, d: &Dusk) {
    let Some(run) = g.run() else { return };
    let all = beats(run, d);
    let (from, pace) = clock(&all);
    let i = from.iter().rposition(|&f| f <= g.t).unwrap_or(0);
    let last = i + 1 == all.len();
    // The last moment waits for you, so its clock is the one on the wall.
    let t = (g.t - from[i]) * if last { 1. } else { pace };
    let learnt = |b: &(Beast, Beast)| b.0.gift != b.1.gift;
    // How brightly the hollow burns, how dark the rest is, how hard the ground shakes, how much the thing glows.
    let (fire, room, shake, flare) = match &all[i] {
        Beat::Leads(b) | Beat::Learns(b) => {
            let shown = match b.1.gift { Some(Gift::Shell | Gift::Tusks) if learnt(b) => jolt(t, SHOW + 0.3), _ => 0. };
            (0.5 + 0.4 * span(t, BLOOM - 0.3, 0.3), vec3(0.62, 0.7, 1.05), 0.8 * jolt(t, BLOOM + 0.27) + shown, span(t, IN, 0.3))
        }
        Beat::Others(_) => (0.5, vec3(0.62, 0.7, 1.05), jolt(t, BLOOM + 0.4), span(t, IN, 0.3)),
        Beat::Left(_) => (0.35, vec3(0.6, 0.7, 1.05), jolt(t, BLOOM + 0.4), 0.),
        Beat::Child(_) => (0.8 + 0.6 * jolt(t, BORN), vec3(0.78, 0.84, 1.14), 0.5 * jolt(t, BORN), 0.6),
        Beat::Litter(_) => (0.9, vec3(0.8, 0.88, 1.18), 0., 0.6 + 0.4 * span(t, 1.2, 0.3)),
        Beat::Came(_) => (0.4, vec3(0.55, 0.66, 1.05), 0., 0.),
        Beat::Wood => (0.8, vec3(0.84, 0.9, 1.18), jolt(t, STEP + 0.12), span(t, STEP, 0.3)),
    };
    let push = match &all[i] {
        Beat::Leads(_) | Beat::Learns(_) => 0.05 + 0.05 * span(t, 0., SHOW),
        Beat::Child(_) => 0.03 + 0.05 * span(t, 0., BORN),
        Beat::Wood => 0.,
        _ => 0.03 * span(t, 0., 2.),
    };
    p.lens = (vec2(805., 640.), 1. + push);
    if !g.save.still { p.off = vec2((g.now * 91.).sin(), (g.now * 77.).cos()) * 7. * shake }
    // Over somebody who learns hangs what hurt that one.
    let over = match &all[i] { Beat::Learns(b) => b.0.sore().or(d.lesson), _ => d.lesson };
    clearing(p, g, fire, room, hue(over), flare);
    let swing = 0.045 * (g.now * 0.9).sin() + 0.06 * shake * (g.now * 31.).sin();
    thing(p, over, HOOK, HANGS * (1. + 0.06 * flare), swing, 1.);
    let mut say = vec![];
    match &all[i] {
        Beat::Leads(b) | Beat::Learns(b) => learns(p, g, run, b, t, &mut say),
        Beat::Others(them) | Beat::Left(them) => grow(p, g, them, t, &mut say),
        Beat::Child(b) => child(p, g, b, t, &mut say),
        Beat::Litter(them) => litter(p, g, d, them, t),
        Beat::Came(them) => came(p, g, them, t),
        Beat::Wood => wood(p, g, run, d, t, &mut say),
    }
    // What people read keeps still.
    (p.lens.1, p.off) = (1., Vec2::ZERO);
    // Between two moments the light goes down and up again, as on a stage.
    let dip = if i > 0 { 1. - span(t, 0., 0.16) } else { 0. } + if last { 0. } else { span(t, long(&all[i]) - 0.12, 0.12) };
    p.rect(800., 450., 5000., 3000., INK, 0.9 * dip);
    p.foot(800., 250., 0.92);
    for s in say { plate(p, s) }
    words(p, run, d, &all[i], t);
    if !last {
        p.hot = Some(Cmd::Next);
        for k in 0..all.len() { p.glyph(Icon::Dot, 800. + (k as f32 - (all.len() - 1) as f32 * 0.5) * 22., 886., 8., 8., if k == i { GOLD } else { 0x5b6871 }, 1.) }
    }
}
fn words(p: &mut Canvas, run: &Run, d: &Dusk, b: &Beat, t: f32) {
    let sign = |g: Gift| move |p: &mut Canvas, x: f32, y: f32, s: f32, a: f32| if a > 0. { p.badge(gift_icon(g), x, y, s * 0.9 * a, WHITE) };
    let hung = |w: Option<Way>| move |p: &mut Canvas, x: f32, y: f32, s: f32, a: f32| thing(p, w, vec2(x, y - s * 0.62), s * 1.12, 0., a);
    let (soon, then) = (span(t, 0.12, 0.25), span(t, BLOOM + 0.15, 0.25));
    let under = |p: &mut Canvas, s: &str, a: f32| p.whisper(800., 850., 23., MILK, a, s);
    match b {
        Beat::Leads((was, now)) | Beat::Learns((was, now)) => {
            let (why, so, what) = if now.elder { crowned(run, d, was, now) } else { lesson(was, now) };
            let crown = |p: &mut Canvas, x: f32, y: f32, s: f32, a: f32| if a > 0.5 { p.badge("elder", x, y, s * 0.7, WHITE) };
            match was.sore() {
                _ if now.elder && !was.elder => chain(p, 792., Some(&crown), &why, soon, now.gift.map(sign).as_ref().map(|s| s as _), &so, then),
                Some(w) => chain(p, 792., Some(&hung(Some(w))), &why, soon, Some(&sign(w.answer())), &so, then),
                None => chain(p, 792., None, &why, soon, None, &so, then),
            }
            under(p, &what, span(t, SHOW, 0.3));
        }
        Beat::Others(them) => {
            let n = them.iter().filter(|b| b.0.gift != b.1.gift).count();
            chain(p, 792., None, &format!("{} more got away", count(them.len())), soon, None, &if n > 0 { format!("{} of them learnt from it", count(n).to_lowercase()) } else { "they know you now".into() }, then);
            under(p, "You will meet them again.", span(t, SHOW, 0.3));
        }
        Beat::Left(them) => {
            let n = them.iter().filter(|b| b.0.gift != b.1.gift).count();
            let so = match n { 0 => "they ate, slept and grew".into(), 1 => "one of them has tusks now".into(), n if n == them.len() => "they have tusks now".into(), n => format!("{} of them have tusks now", count(n).to_lowercase()) };
            let (who, tusks) = (if them.len() == 1 { called(&them[0].0) } else { count(them.len()).to_lowercase() }, sign(Gift::Tusks));
            chain(p, 792., Some(&hung(None)), &format!("You left {who} behind a door"), soon, if n > 0 { Some(&tusks) } else { None }, &so, then);
            under(p, "Nobody hurt them. Nobody stopped them either.", span(t, SHOW - 0.2, 0.3));
        }
        Beat::Child(b) => {
            let who = match &b.father { Some(f) => format!("{} and {} have a cub", capital(&called(&b.mother)), called(f)), None => format!("{} has a cub", capital(&called(&b.mother))) };
            p.whisper(800., 786., 36., BONE, soon, who);
            p.whisper(800., 840., 32., GOLD, span(t, BORN + 0.25, 0.3), capital(&has_from(b)) + ".");
        }
        Beat::Litter(all) => {
            let g = d.lesson.map(Way::answer);
            let n = all.iter().filter(|b| g.is_some_and(|g| b.cub.has(g))).count();
            let first = format!("{} more {} born", count(all.len()), if all.len() == 1 { "was" } else { "were" });
            let Some(g) = g.filter(|_| n > 0) else { return chain(p, 792., None, &first, soon, None, if all.len() == 1 { "it hasn't met you yet" } else { "none of them has met you yet" }, then) };
            chain(p, 792., None, &first, soon, Some(&sign(g)), &match all.len() {
                1 => format!("it {} already", IS[g as usize]),
                m if m == n => format!("{} {} already", if n == 2 { "both" } else { "all of them" }, ARE[g as usize]),
                _ => format!("{} of them {} already", count(n).to_lowercase(), if n == 1 { IS } else { ARE }[g as usize]),
            }, then);
            under(p, &format!("{} hurt the wood most, and mothers don't forget.", d.lesson.unwrap().name()), span(t, SHOW - 0.3, 0.3));
        }
        Beat::Came(all) => {
            p.whisper(800., 786., 36., BONE, soon, if all.len() == 1 { "A stranger comes over the ridge".into() } else { format!("{} strangers come over the ridge", count(all.len())) });
            under(p, "There was room.", span(t, 0.6, 0.3));
        }
        Beat::Wood => {
            let (g, n, had) = most(run, d);
            let all = run.herd.len();
            // What of yours it takes the edge off.
            let way = WAYS.iter().copied().find(|w| w.answer() == g && *w != Way::Poison && yours(run, *w).is_some()).map(|w| hung(Some(w)));
            chain(p, 756., Some(&sign(g)), &format!("{} of {} {} now", count(n), count(all).to_lowercase(), if n == 1 { IS } else { ARE }[g as usize]), span(t, 0.3, 0.3), way.as_ref().map(|w| w as _), &means(run, g), span(t, STEP + 0.4, 0.3));
            let was = if had == 0 { "Before this night there were none. ".into() } else if had < n { format!("Before this night it was {}. ", count(had).to_lowercase()) } else { String::new() };
            p.whisper(800., 807., 23., MILK, span(t, STEP + 0.9, 0.3), was + &soft(run, g).unwrap_or_default());
            p.button(800., 859., 270., 58., "Go on", Cmd::Next, true);
        }
    }
}
/// The great tree at night, with everybody in its light.
fn clearing(p: &mut Canvas, g: &Game, fire: f32, room: Vec3, c: u32, flare: f32) {
    p.backdrop("fields/wood", 0., WHITE);
    let warm = 0xffc46a;
    let flick = 1. + 0.04 * (g.now * 8.3).sin() + 0.03 * (g.now * 13.1).sin();
    let mut lamps = vec![(vec2(DOOR.x, DOOR.y + 60.), 980., 1.1 * fire * flick, blend(warm, c, 0.5)), (HOLLOW, 260., 0.8 * fire * flick, warm), (HOOK + vec2(0., 130.), 520., (0.3 + 0.8 * flare) * flick, c)];
    lamps.extend(HOLES.into_iter().enumerate().map(|(i, h)| (h, 150., (0.25 + 0.6 * fire) * (1. + 0.2 * (g.now * 2.1 + i as f32 * 1.7).sin()), warm)));
    let light = Light { room, sun: 0., lamps, beam: vec3(0.5, 0.8, 1.3), shine: 0.12, sky: -999., grade: 0.25 };
    p.light(&light);
    p.shine("gen/glow", HOOK + vec2(0., 135.), 430. * flick, 430. * flick, 0., c, 0.25 + 0.35 * flare);
    for i in 0..22 {
        let k = (g.now * (0.02 + 0.015 * (i % 3) as f32) + i as f32 * 0.618).fract();
        p.glow((i as f32 * 127.) % 1600. + (g.now * 0.4 + i as f32).sin() * 40., 860. - k * 700., 9. + (i % 4) as f32 * 4., 0x9fe8ff, 0.7 * (k * 3.14).sin());
    }
    p.vignette(0.45);
    p.hour = Some(light);
}
/// Something painted at a place, so large, so clear.
type Pic<'a> = Option<&'a dyn Fn(&mut Canvas, f32, f32, f32, f32)>;
/// A picture and what happened, an arrow, a picture and what came of it. The pictures alone say it too.
#[expect(clippy::too_many_arguments)]
fn chain(p: &mut Canvas, y: f32, first: Pic, why: &str, a: f32, second: Pic, then: &str, b: f32) {
    let long = why.len() + then.len();
    let px = if long > 62 { 36. * 62. / long as f32 } else { 36. };
    let [w, v] = [why, then].map(|s| p.art.letters.line(2, px, s).wide);
    let [i, j] = [&first, &second].map(|q| if q.is_some() { 102. } else { 0. });
    // The first half stands alone in the middle until there is a second.
    let mut x = 800. - (w + i + (v + j + 100.) * ease(b * 2.)) * 0.5;
    if let Some(f) = first { f(p, x + 42., y, 84. * (1. + 0.8 * (1. - a)), a) }
    x += i;
    p.whisper(x + w * 0.5, y, px, BONE, a, why);
    x += w + 50.;
    p.arrow(x, y + 2., 32., 0., GOLD, b);
    x += 50.;
    if let Some(f) = second { f(p, x + 42., y, 84., b) }
    p.whisper(x + j + v * 0.5, y, px, GOLD, b, then);
}
/// A name under somebody, and signs beside it. Every sign has its own size, so that it can pop up.
struct Plate {
    at: Vec2,
    c: u32,
    a: f32,
    name: String,
    signs: Vec<(String, f32)>,
}
type Words = Vec<Plate>;
const SIGN: f32 = 34.;
fn plate(p: &mut Canvas, s: Plate) {
    if s.a < 0.02 { return }
    let (all, wide) = (s.signs.len() as f32 * (SIGN + 8.), p.art.letters.line(2, 23., &s.name).wide);
    for _ in 0..2 { p.pic("gen/glow", s.at.x, s.at.y, (90. + wide + all) * 1.6, 96., 0x030a12, 0.85 * s.a) }
    p.whisper(s.at.x - all * 0.5, s.at.y, 23., s.c, s.a, &s.name);
    for (i, (icon, k)) in s.signs.iter().enumerate() {
        let x = s.at.x + (wide - all) * 0.5 + 8. + (i as f32 + 0.5) * (SIGN + 8.);
        if *k > 0.05 && s.a > 0.5 { p.badge(icon.trim_start_matches("icons/"), x, s.at.y, SIGN * k, WHITE) }
    }
}
/// What somebody throws on the ground here.
fn shadow(p: &mut Canvas, f: &Puppet, a: f32) {
    ground_shadow(p, f.x, f.y, f.h * 0.6, a);
    let lamp = p.falls(vec2(f.x, f.y)).map_or(f.lamp, |l| l.1);
    p.shade(&Puppet { lamp, ..f.clone() }, f.y - 3., 0.42 * a);
}

// ---- its moments

/// It limps out of the dark, the thing that hurt it lights up, it turns into somebody else, and then the same thing comes again.
fn learns(p: &mut Canvas, g: &Game, run: &Run, (was, now): &(Beast, Beast), t: f32, say: &mut Words) {
    let (at, leads) = (vec2(800., 676.), was.elder);
    let new = now.gift.filter(|_| now.gift != was.gift);
    let bloom = t - BLOOM;
    let mut f = stand(p, g, was, at, 1.);
    f.h *= 1.12;
    let whole = f.h / wear(&Kind::Beast(*was), p.art).1;
    let k = (t / IN).min(1.);
    if t < IN {
        f.x -= 420. * (1. - ease(k)) * if k < 1. { 1. } else { 0. };
        walk(&mut f, Some(was.body), 2.6 * k);
        // One leg carries less than the others.
        if !leads { (f.y, f.lean) = (f.y + 7. * (k * 19.).sin().max(0.), 0.05 + 0.03 * (k * 19.).sin()) }
        f.fade = span(k, 0., 0.3);
    } else {
        scene(&mut f, false, t - IN, &[(-9., 0.1, Pose::Rest), (0., 0.1, if leads { Pose::Rest } else { Pose::Hurt })]);
    }
    f.tint = blend(0x59688a, WHITE, span(t, 0., IN));
    let kind = Kind::Beast(if bloom < 0. { *was } else { *now });
    let changes = new.is_some() || was.stage() != now.stage();
    if changes && bloom > -0.68 {
        let k = span(bloom, -0.12, 0.7);
        p.glow(at.x, at.y - 120., 760. * k, hue(was.sore()), 0.5 * (1. - 0.6 * k));
        if bloom > -0.12 && k < 1. { p.piece(fx::WHIRL, at.x, at.y - 60., 260. + 520. * k, 180. + 270. * k, 0., WHITE, 1. - span(bloom, 0.3, 0.4)) }
        evolve_kind(&mut f, &Kind::Beast(*was), &Kind::Beast(*now), bloom, p.art);
        f.h *= whole;
        // You still see who it is through the light.
        f.flash = (blend(hue(was.sore()), WHITE, 0.55), f.flash.1 * 0.86);
    }
    // The way that hurt it shows the same weapon once more, and it is ready.
    let proof = new.or(was.sore().map(Way::answer).filter(|&g| was.has(g)));
    if t > SHOW && let Some(gift) = proof {
        prove(p, now, gift, Puppet { squash: 1., drag: Vec2::ZERO, y: at.y, ..f }, t - SHOW, 1.);
    } else {
        if t > SHOW { scene(&mut f, false, t - SHOW, &[(-9., 0.1, Pose::Rest), (0.3, 0.14, Pose::Call), (1., 0.2, Pose::Rest)]) }
        shadow(p, &Puppet { y: at.y, ..f.clone() }, f.fade);
        dressed(p, &f, &kind);
    }
    // What came out of its side flies up to what the wood has learnt. The Elder is the one that takes it from there.
    if let Some(w) = was.sore().filter(|_| changes) {
        let k = ((bloom + 0.1) / 0.55).clamp(0., 1.);
        if k > 0. && k < 1. {
            let (from, to) = (at - vec2(20., 150.), HOOK + vec2(0., 130.));
            let (from, to) = if leads { (to, from) } else { (from, to) };
            let q = from.lerp(to, k * k) + vec2(130. * (k * std::f32::consts::PI).sin(), 0.);
            for j in 0..6 {
                let k = (k - 0.05 * j as f32).max(0.);
                let q = from.lerp(to, k * k) + vec2(130. * (k * std::f32::consts::PI).sin(), 0.);
                p.shine("gen/glow", q, 150. - 18. * j as f32, 150. - 18. * j as f32, 0., hue(Some(w)), 0.7 - 0.1 * j as f32);
            }
            thing(p, Some(w), q - vec2(0., 60.), 120., k * 7., 1. - span(k, 0.8, 0.2));
        }
    }
    let grown = if bloom > 0. { now } else { was };
    let name = if was.id == run.elder { format!("{}, the Elder", was.name()) } else { was.name() };
    let mut signs = vec![];
    if let Some(g) = new { signs.push((crate::icon::gift(g), span(bloom, 0.1, 0.15) + 0.8 * (span(bloom, 0.1, 0.1) - span(bloom, 0.2, 0.25)))) }
    say.push(Plate { at: p.place(at.x, at.y + 36.), c: if was.id == run.elder { GOLD } else { BONE }, a: span(t, 0.3, 0.2), name: format!("{name}, {}", grown.kind().to_lowercase()), signs });
}
/// One of the large painted blows.
fn burst(p: &mut Canvas, i: usize, at: Vec2, w: f32, a: f32) {
    let corner = vec2((i % 3) as f32, (i / 3) as f32) * 512.;
    p.stamp("ui/fx-big", Some(Rect::from_corners(corner + 2., corner + 510.)), at.x, at.y, w, w, 0., WHITE, a);
}
/// What hurt it comes again, `t` seconds after it has changed, and does not hurt it any more. `side` is where it looks.
fn prove(p: &mut Canvas, b: &Beast, gift: Gift, mut f: Puppet, t: f32, side: f32) {
    let kind = Kind::Beast(*b);
    let (at, k) = (vec2(f.x, f.y), f.h / 320.);
    let calls = |f: &mut Puppet, from: f32| scene(f, false, t, &[(-9., 0.1, Pose::Rest), (from, 0.14, Pose::Call), (from + 0.45, 0.2, Pose::Rest)]);
    let over = |from: f32, len: f32| ((t - from) / len).clamp(0., 1.);
    let shadow = |p: &mut Canvas, f: &Puppet, a: f32| shadow(p, &Puppet { y: at.y, h: f.h * (0.7 + 0.3 * a), ..f.clone() }, a);
    match gift {
        Gift::Swift => {
            // The arrow is where it was. It is not.
            let dash = |t: f32| (ease((t - 0.16) / 0.12) - ease((t - 0.62) / 0.2)) * (330. * k).min(350.) * side;
            let (now, fast) = (dash(t), (dash(t + 0.008) - dash(t - 0.008)) / 0.016);
            let shot = over(0.1, 0.22);
            for (when, from) in [(0.16, 0.), (0.62, dash(0.6))] {
                let q = over(when, 0.4);
                if t > when && q < 1. { p.piece(fx::DUST, at.x + from, at.y - 18. * k, (90. + 90. * q) * k, (56. + 40. * q) * k, 0., WHITE, 0.9 * (1. - q)) }
            }
            calls(&mut f, 0.9);
            if fast.abs() > 200. {
                f.face = fast.signum();
                (f.now, f.was, f.mix) = (Pose::Push.frame(false), Pose::Push.frame(false), 1.);
                (f.lean, f.squash) = (0.1 * f.face, 0.94);
                for j in (1..5).rev() { dressed(p, &Puppet { x: at.x + dash(t - 0.022 * j as f32), fade: 0.42 - 0.08 * j as f32, flash: (0xbfeaff, 0.6), glow: (WHITE, 0.), ..f.clone() }, &kind) }
            }
            f.x += now;
            shadow(p, &f, 1.);
            dressed(p, &f, &kind);
            // It comes down steeply and sticks in the ground, and trembles.
            let (from, to) = (at + vec2(-620. * side, -470.), at + vec2(-10. * side, -30. * k));
            if t > 0.1 && t < 1.2 {
                let stuck = if shot >= 1. { 0.09 * (t * 70.).sin() * (-(t - 0.32) * 9.).exp() } else { 0. };
                let q = from.lerp(to, shot);
                let way = to - from;
                p.stamp("props/arrow", None, q.x - way.x * 0.08, q.y - way.y * 0.08, 190. * k, 49. * k, way.to_angle() + stuck, WHITE, 1. - span(t, 1., 0.2));
                if shot < 1. { p.line(q - way * 0.4, q - way * 0.2, 4., 0xfff0c8, 0.4) }
            }
        }
        Gift::Shell => {
            // The hammer falls on it and flies off again. It does not even look up.
            const HIT: f32 = 0.28;
            let back = at - vec2(0., 175. * k);
            f.squash *= thump(t - HIT, 0.3);
            calls(&mut f, 0.95);
            shadow(p, &f, 1.);
            dressed(p, &f, &kind);
            let (fall, off) = (over(0.02, HIT - 0.02), over(HIT, 0.55));
            let q = if t < HIT { back - vec2(-60. * (1. - fall), 620. * (1. - fall * fall)) } else { back + vec2(230. * off * -side, -170. * off + 420. * off * off) * k };
            if t > 0.02 && off < 1. { thing(p, Some(Way::Blow), q - vec2(0., 250. * k), 250. * k, fall * 0.2 - off * 4. * side, 1. - span(off, 0.75, 0.25)) }
            let hit = over(HIT, 0.22);
            if t > HIT && hit < 1. { burst(p, 2, back, (240. + 90. * hit) * k, 1. - hit * hit) }
            let dust = over(HIT, 0.5);
            if t > HIT && dust < 1. { for s in [-1., 1.] { p.piece(fx::DUST, at.x + s * (90. + 60. * dust) * k, at.y - 14. * k, 110. * k, 60. * k, 0., WHITE, 0.8 * (1. - dust)) } }
        }
        Gift::Wings => {
            // The hand comes, and grasps at nothing.
            let up = ease(t / 0.4) * (1. - 0.12 * (t * 5.).sin());
            let dust = over(0.05, 0.5);
            if t > 0.05 && dust < 1. { for s in [-1., 1.] { p.piece(fx::DUST, at.x + s * (60. + 130. * dust) * k, at.y - 14. * k, (80. + 60. * dust) * k, 52. * k, 0., WHITE, 0.8 * (1. - dust)) } }
            // Every beat of the wings lifts it a little.
            let beat = (t * 13.).sin();
            f.y -= (170. * k).min(150.) * up;
            f.lean = -0.08 * side * (1. - ease((t - 0.3) / 0.4)) * up;
            f.squash = 1. + 0.05 * beat * up;
            f.drag = vec2(0., 34. * beat) * up;
            scene(&mut f, false, t, &[(-9., 0.1, Pose::Rest), (0., 0.1, Pose::Tuck), (0.12, 0.12, Pose::Push), (0.6, 0.2, Pose::Call), (1.1, 0.2, Pose::Tuck)]);
            shadow(p, &f, 1. - 0.45 * up);
            let grab = over(0.12, 0.4);
            if grab > 0. && grab < 1. { thing(p, Some(Way::Push), at + vec2(side * (-560. + 900. * grab * grab), -200. * k), 190. * k, 1.2 * side, (1. - span(grab, 0.7, 0.3)) * span(grab, 0., 0.15)) }
            dressed(p, &f, &kind);
        }
        Gift::Tusks => {
            // It stamps, and the ground remembers.
            let foot = at + vec2(96. * side, -6.) * k;
            let first = over(0.32, 0.4);
            if t > 0.32 { p.piece(fx::CRACK, foot.x, foot.y, 200. * k, 78. * k, 0., WHITE, 1. - span(t, 1.2, 0.3)) }
            let push = ease((t - 0.2) / 0.12) * (1. - ease((t - 0.62) / 0.25));
            f.x += 44. * k * push * side - 16. * k * side * span(t, 0., 0.2) * (1. - push);
            f.squash = thump(t - 0.32, 0.2);
            scene(&mut f, false, t, &[(-9., 0.1, Pose::Rest), (0., 0.16, Pose::Wind), (0.27, 0.05, Pose::Hit), (0.75, 0.2, Pose::Rest), (0.95, 0.14, Pose::Call)]);
            shadow(p, &f, 1.);
            dressed(p, &f, &kind);
            if t > 0.32 && first < 1. { burst(p, 5, foot - vec2(0., 34. * k), (230. + 90. * first) * k, 1. - first * first) }
        }
        Gift::Venom => {
            let mouth = at + vec2(110. * side, -150.) * k;
            for (j, far) in [150., 215., 280.].into_iter().enumerate() {
                let (go, to) = (0.28 + 0.05 * j as f32, at + vec2(far * side, 8. - 14. * (j % 2) as f32) * k);
                let (fly, wet) = (over(go, 0.24), over(go + 0.24, 0.5));
                if t > go + 0.24 {
                    p.glyph(Icon::Dot, to.x, to.y, 92. * k * span(wet, 0., 0.3), 24. * k * span(wet, 0., 0.3), 0x5f9a1e, 0.85);
                    p.glow(to.x, to.y - 6. * k, 130. * k, 0xb6f04a, 0.45);
                    if wet < 1. { p.piece(fx::CROWN, to.x, to.y - 28. * k, (60. + 60. * wet) * k, (50. + 40. * wet) * k, 0., 0xc8f04a, 1. - wet) }
                } else if fly > 0. {
                    let q = mouth.lerp(to, fly) - vec2(0., 60. * k * (fly * std::f32::consts::PI).sin());
                    p.glow(q.x, q.y, 90. * k, 0xb6f04a, 0.7);
                    p.piece(fx::DROP, q.x, q.y, 56. * k, 56. * k, side * (1.2 + fly), 0xc8f04a, 1.);
                }
            }
            scene(&mut f, false, t, &[(-9., 0.1, Pose::Rest), (0., 0.16, Pose::Wind), (0.26, 0.05, Pose::Hit), (0.7, 0.2, Pose::Rest), (0.95, 0.14, Pose::Call)]);
            shadow(p, &f, 1.);
            dressed(p, &f, &kind);
        }
        Gift::Ember => {
            // It stands in the fire and likes it.
            let up = ease((t - 0.05) / 0.25) * (1. - 0.25 * span(t, 0.9, 0.5));
            p.shine("gen/glow", at - vec2(0., 70. * k), 460. * k * up, 400. * k * up, 0., 0xff8a3c, 0.5);
            let flame = |p: &mut Canvas, x: f32, y: f32, h: f32, n: f32| if h > 1. { p.puppet(&Puppet { sheet: "props/flame".into(), x, y, h, sway: (t * 9. + n).sin() * 0.16, squash: 1. + 0.12 * (t * 21. + n * 2.).sin(), ..default() }) };
            flame(p, at.x, at.y - 16. * k, 120. * k * up, side);
            scene(&mut f, false, t, &[(-9., 0.1, Pose::Rest), (0., 0.14, Pose::Tuck), (0.2, 0.12, Pose::Call), (0.95, 0.2, Pose::Rest)]);
            f.glow = (0xff9a3c, up);
            shadow(p, &f, 1.);
            dressed(p, &f, &kind);
            flame(p, at.x - 40. * k, at.y + 14. * k, 74. * k * up, 2.);
            flame(p, at.x + 60. * k, at.y + 16. * k, 66. * k * up, 4.);
            for j in 0..7 {
                let (a, b) = ((j as f32 * 0.618).fract(), (t * 0.9 + j as f32 * 0.37).fract());
                p.piece(fx::EMBER, at.x + ((a - 0.5) * 230. + 20. * (t * 5. + a * 9.).sin()) * k, at.y - (30. + 250. * b) * k, 44. * k * (1. - 0.5 * b), 44. * k * (1. - 0.5 * b), 0., WHITE, up * (b * 6.).min(1.) * (1. - b));
            }
        }
    }
}
/// Places for `n` before the tree: up to five in front, the others behind them in the gaps.
fn place(i: usize, n: usize) -> (Vec2, bool) {
    let front = if n > 5 { n.div_ceil(2) } else { n };
    let (k, m, behind) = if i < front { (i, front, false) } else { (i - front, n - front, true) };
    let gap = (1360. / m as f32).min(330.);
    (vec2(800. + (k as f32 - (m - 1) as f32 * 0.5) * gap, if behind { 520. } else { 660. + (k % 2) as f32 * 34. }), behind)
}
/// Several of them grow at the same time.
fn grow(p: &mut Canvas, g: &Game, them: &[&(Beast, Beast)], t: f32, say: &mut Words) {
    let n = them.len();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| place(a, n).0.y.total_cmp(&place(b, n).0.y));
    for i in order {
        let ((was, now), (at, behind)) = (them[i], place(i, n));
        let bloom = t - BLOOM - 0.09 * i as f32;
        let mut f = stand(p, g, was, at, if at.x <= 800. { 1. } else { -1. });
        let (small, whole) = (if n > 3 { 0.86 } else { 1. }, deep(at.y) * BIG);
        f.tint = blend(0x44536e, WHITE, span(bloom, -0.7, 0.4));
        f.fade = span(t, 0.03 * i as f32, 0.25);
        if was.stage() != now.stage() || was.gift != now.gift {
            let k = span(bloom, -0.12, 0.7);
            p.glow(at.x, at.y - 90., 520. * k, 0xffe0a0, 0.4 * (1. - 0.6 * k));
            evolve_kind(&mut f, &Kind::Beast(*was), &Kind::Beast(*now), bloom, p.art);
            f.h *= whole;
            f.glow.1 *= span(bloom, -0.7, 0.4);
            f.flash = (0xffe4b8, f.flash.1 * 0.84);
        } else {
            scene(&mut f, false, bloom, &[(-9., 0.1, Pose::Rest), (0., 0.14, Pose::Call), (0.5, 0.2, Pose::Rest)]);
        }
        f.h *= small;
        shadow(p, &Puppet { y: at.y, ..f.clone() }, f.fade);
        dressed(p, &f, &Kind::Beast(if bloom < 0. { *was } else { *now }));
        // The row behind has no room for names, only for what is new.
        let new = now.gift.filter(|_| was.gift != now.gift);
        let sign = new.map(|g| (crate::icon::gift(g), span(bloom, 0.1, 0.2))).into_iter().collect();
        let spot = if behind { p.place(at.x, at.y - f.h * crown(&Kind::Beast(*now)) - 14.) } else { p.place(at.x, at.y + 28.) };
        let name = if behind { String::new() } else if was.named() { now.name() } else { now.body.name().into() };
        if !behind || bloom > 0.1 && new.is_some() { say.push(Plate { at: spot, c: BONE, a: f.fade, name, signs: sign }) }
    }
}
/// Mother and father, and the light that comes from both of them and gets up on its own feet.
fn child(p: &mut Canvas, g: &Game, b: &Birth, t: f32, say: &mut Words) {
    let (home, all) = (vec2(800., 706.), traits(b));
    let old: Vec<(&Beast, Vec2, bool)> = [Some((&b.mother, vec2(if b.father.is_some() { 440. } else { 540. }, 640.), true)), b.father.as_ref().map(|f| (f, vec2(1160., 640.), false))].into_iter().flatten().collect();
    let c = 0xffe0a0;
    for (o, at, hers) in &old {
        let mut f = stand(p, g, o, *at, if *hers { 1. } else { -1. });
        f.fade = span(t, 0., 0.2);
        // Whoever gave it something lights up with it.
        let gave = all.iter().any(|x| x.from == Some(*hers));
        let lit = if gave { span(t, 0.4, 0.2) * (1. - 0.6 * span(t, BORN + 0.3, 0.5)) } else { 0.3 * span(t, 0.4, 0.2) };
        (f.glow, f.tint) = ((GOLD, lit), blend(WHITE, 0x8d99b0, if gave { 0. } else { span(t, BORN, 0.4) }));
        scene(&mut f, false, t, &[(-9., 0.1, Pose::Rest), (0.4, 0.14, Pose::Call), (BORN + 0.1, 0.2, Pose::Rest)]);
        shadow(p, &f, f.fade);
        dressed(p, &f, &Kind::Beast(**o));
        let signs = all.iter().filter(|x| x.from == Some(*hers)).map(|x| (x.icon.clone(), 1. + 0.5 * (span(t, 0.4, 0.15) - span(t, BORN, 0.2)))).collect();
        say.push(Plate { at: p.place(at.x, at.y + 30.), c: 0xd8e2ea, a: f.fade, name: capital(&called(o)), signs });
        let from = *at - vec2(0., f.h * 0.4);
        for j in 0..8 {
            let s = ((t - 0.5 - 0.02 * j as f32) / (BORN - 0.5)).clamp(0., 1.);
            if s <= 0. || s >= 1. { continue }
            let to = home - vec2(0., 90.);
            let q = from.lerp(to, s * s) - vec2(0., 150. * (s * std::f32::consts::PI).sin());
            p.shine("gen/glow", q, 170. - 14. * j as f32, 170. - 14. * j as f32, 0., c, 0.75 - 0.08 * j as f32);
        }
    }
    let k = t - BORN;
    if k < -0.05 { return }
    let ring = (k / 0.55).clamp(0., 1.);
    if ring < 1. {
        p.pic("gen/wave", home.x, home.y, 160. + 700. * ring, 50. + 190. * ring, c, 0.9 * (1. - ring));
        p.shine("gen/glow", home - vec2(0., 90.), 320. + 420. * ring, 300. + 360. * ring, 0., c, 0.75 * (1. - ring));
    }
    let mut f = stand(p, g, &b.cub, home, 1.);
    f.h *= 1.08 * (0.3 + 0.7 * ease(k / 0.22)) * (1. + 0.12 * (-k.max(0.) * 7.).exp());
    f.squash = thump(k - 0.16, 0.16);
    f.flash = (0xfff0d0, 0.95 * (1. - span(k, 0.08, 0.4)));
    f.glow = (GOLD, 1. - 0.6 * span(k, 0.5, 0.8));
    // It has two of something, or none. Either way it is proud of it.
    scene(&mut f, false, k, &[(-9., 0.1, Pose::Tuck), (0.1, 0.12, Pose::Push), (0.3, 0.2, Pose::Rest), (0.75, 0.14, Pose::Call), (1.3, 0.2, Pose::Rest)]);
    shadow(p, &f, 1.);
    dressed(p, &f, &Kind::Beast(b.cub));
    let signs = all.iter().enumerate().map(|(i, x)| (x.icon.clone(), span(k, 0.3 + 0.15 * i as f32, 0.12) + 0.7 * (span(k, 0.3 + 0.15 * i as f32, 0.1) - span(k, 0.45 + 0.15 * i as f32, 0.2)))).collect();
    say.push(Plate { at: p.place(home.x, home.y + 34.).min(vec2(9999., 742.)), c: GOLD, a: span(k, 0.1, 0.2), name: b.cub.kind(), signs });
}
/// When number `i` of so many young jumps out of the roots.
fn pop(i: usize, n: usize) -> f32 { 0.9 * i as f32 / n.max(4) as f32 }
/// All the other young, one after the other.
fn litter(p: &mut Canvas, g: &Game, d: &Dusk, them: &[&Birth], t: f32) {
    let n = them.len();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| place(a, n).0.y.total_cmp(&place(b, n).0.y));
    let knows = |b: &Birth| d.lesson.map(Way::answer).is_some_and(|g| b.cub.has(g));
    let step = span(t, BLOOM, 0.3);
    for i in order {
        let (b, at) = (them[i], place(i, n).0);
        let k = ((t - 0.12 - pop(i, n)) / 0.4).clamp(0., 1.);
        if k <= 0. { continue }
        let from = vec2(DOOR.x, DOOR.y + 10.);
        let q = from.lerp(at, ease(k));
        let mut f = stand(p, g, &b.cub, q, if at.x <= 800. { 1. } else { -1. });
        f.h *= if n > 3 { 0.95 } else { 1.1 };
        if k < 1. { walk(&mut f, Some(b.cub.body), 3. * k); f.y -= 60. * (k * std::f32::consts::PI).sin(); f.flash = (0xffe6b0, 0.9 * (1. - k)) }
        else { f.squash = thump(t - 0.52 - pop(i, n), 0.16) }
        if knows(b) {
            f.glow = (hue(d.lesson), step);
            scene(&mut f, false, t - BLOOM - 0.04 * i as f32, &[(-9., 0.1, Pose::Rest), (0., 0.14, Pose::Call), (0.5, 0.2, Pose::Rest)]);
        } else { f.tint = blend(WHITE, 0x8d99b0, step) }
        shadow(p, &Puppet { y: q.y, ..f.clone() }, 1.);
        dressed(p, &f, &Kind::Beast(b.cub));
    }
}
/// Strangers walk in from the edge of the page.
fn came(p: &mut Canvas, g: &Game, them: &[Beast], t: f32) {
    for (i, b) in them.iter().enumerate() {
        let to = vec2(800. + (i as f32 - (them.len() - 1) as f32 * 0.5) * (1200. / them.len() as f32).min(330.) + 60., 660. + (i % 2) as f32 * 30.);
        let k = ease((t - 0.1 * i as f32) / 1.1);
        let mut f = stand(p, g, b, vec2(to.x + 800. * (1. - k), to.y), -1.);
        if k < 1. { walk(&mut f, Some(b.body), 5. * k) }
        f.tint = blend(0x3c4a66, WHITE, span(k, 0.5, 0.5));
        shadow(p, &f, 1.);
        dressed(p, &f, &Kind::Beast(*b));
    }
}
/// When all who have the same answer step forward.
const STEP: f32 = 1.1;
/// Where `n` stand for a picture, the most important one first: how far apart, and for everybody how far from the middle and whether behind.
/// The middle of the front stays free for the Elder.
fn portrait(n: usize, wide: f32, apart: f32) -> (f32, Vec<(f32, bool)>) {
    const LONE: f32 = 2.;
    let front = if n > 5 { n.div_ceil(2) } else { n };
    let front = front - front % 2;
    let back = n - front;
    let gap = (wide / (front as f32 + LONE).max(back as f32 + 0.5)).min(apart);
    (gap, (0..n).map(|i| {
        let (behind, m, k) = if i < front { (false, front, i) } else { (true, back, i - front) };
        // From the middle outwards, one to the right, one to the left.
        let k = if k % 2 == 1 { (m - 1) / 2 + k.div_ceil(2) } else { (m - 1) / 2 - k / 2 };
        let x = k as f32 - (m - 1) as f32 * 0.5;
        // Whoever stands behind looks through a gap.
        ((x + if !behind { LONE * if k * 2 < m { -0.5 } else { 0.5 } } else if m as f32 == front as f32 + LONE { 0.5 } else { 0. }) * gap, behind)
    }).collect())
}
/// Everybody who lives down there, the Elder in the middle. Then all who share the answer step forward.
fn wood(p: &mut Canvas, g: &Game, run: &Run, d: &Dusk, t: f32, say: &mut Words) {
    let elder = run.herd.iter().find(|b| b.id == run.elder);
    let mut all: Vec<&Beast> = run.herd.iter().filter(|b| b.id != run.elder).collect();
    all.sort_by_key(|b| (!b.named(), std::cmp::Reverse(b.age), b.id));
    let top = most(run, d).0;
    let (gap, at) = portrait(all.len(), 1440., 300.);
    let mut spots: Vec<(&Beast, Vec2, f32)> = all.into_iter().zip(at).enumerate().rev().map(|(i, (b, (x, behind)))| (b, vec2(800. + x, if behind { 484. } else { 618. + (i % 2) as f32 * 14. }), if behind { 0.8 } else { 1. })).collect();
    if let Some(e) = elder { spots.push((e, vec2(800., 648.), 1.5)) }
    let mut seen = None;
    for (i, (b, at, k)) in spots.into_iter().enumerate() {
        let leads = b.id == run.elder;
        let (sheet, size) = wear(&Kind::Beast(*b), p.art);
        let tall = (size * 1.4).min(gap * 1.25) * k;
        let mut f = figure(sheet, at.x, at.y, tall, if at.x <= 800. { 1. } else { -1. }, g.now);
        f.fade = span(t, 0.03 * i as f32, 0.3);
        let step = span(t, STEP, 0.35);
        if b.has(top) {
            f.y += 20. * step;
            f.h *= 1. + 0.06 * step;
            scene(&mut f, false, t - STEP - 0.03 * i as f32, &[(-9., 0.1, Pose::Rest), (0., 0.14, Pose::Call), (0.5, 0.2, Pose::Rest)]);
            f.glow = (hue(d.lesson), 0.8 * step);
        } else if !leads { f.tint = blend(WHITE, 0x7f8ca4, step) }
        if leads && !b.has(top) { f.glow = (GOLD, 0.7) }
        shadow(p, &f, f.fade);
        if p.inside(at.x, at.y - f.h * crown(&Kind::Beast(*b)) * 0.5, gap * if leads { 1.5 } else { 0.8 }, f.h * crown(&Kind::Beast(*b))) { seen = Some((*b, at.x)); (f.glow, f.tint) = ((BONE, 1.), WHITE) }
        dressed(p, &f, &Kind::Beast(*b));
        if leads {
            say.push(Plate { at: vec2(at.x, at.y + 34.), c: GOLD, a: f.fade, name: format!("{} leads them", b.name()), signs: vec![] });
        }
    }
    if let Some((b, x)) = seen { card::before(p, run, &Kind::Beast(b), if x < 800. { 1400. } else { 200. }) }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Many expeditions with anything that can come of one, without a single fight. Shows every night and every end.
    pub fn woods(mut look: impl FnMut(&Run)) {
        for seed in 0..40 {
            let (mut run, mut dice) = (Run::new(seed), Dice(seed));
            for _ in 0..6 {
                run.go();
                for home in [false, true] {
                    let fate = [Fate::Won, Fate::Lost, Fate::Back][dice.pick(3)];
                    let mut left = vec![];
                    for mut b in std::mem::take(&mut run.herd) {
                        let leads = b.id == run.elder;
                        match dice.pick(4) {
                            0 if !leads => continue,
                            _ if leads && home && fate == Fate::Won => { run.feats.push((run.people[dice.pick(3)].id, Feat::Slew(b))); continue }
                            0 | 1 => {
                                (b.today, b.away) = (Today::Away, b.away + 1);
                                b.hurt[dice.pick(6)] = dice.pick(9) as i32;
                                if dice.pick(4) == 0 { b.killed = Some(run.people[0].name) }
                                if !run.gone.contains(&b.id) { run.gone.push(b.id) }
                            }
                            2 => b.today = Today::Passed,
                            _ => {}
                        }
                        left.push(b);
                    }
                    run.herd = left;
                    run.harm[dice.pick(6)] = dice.pick(30) as i32;
                    if !home {
                        run.stage = Stage::Camp;
                        let q = run.people[0];
                        run.offers = vec![(q.id, [q.class.skills()[4], q.class.skills()[5]])];
                        assert!(run.learn(q.id, q.class.skills()[4]));
                        look(&run);
                        continue;
                    }
                    let by = run.herd.get(dice.pick(20)).copied();
                    for i in 0..3 {
                        let p = &mut run.people[i];
                        (p.hp, p.kills, p.dead) = (1 + dice.pick(p.max_hp() as usize) as i32, p.kills + dice.pick(7) as u16, fate == Fate::Lost && i == 2);
                        if dice.pick(2) == 0 { p.parts[dice.pick(6)] = Some(BODIES[dice.pick(6)]) }
                        let id = p.id;
                        if p.dead { run.graves.push(Grave { who: *p, trip: run.trip, lines: default() }); run.feats.push((id, Feat::Fell(dice.pick(3), by))) }
                        for f in [Feat::Edge, Feat::Edge, Feat::Broke, Feat::Rose] { if dice.pick(4) == 0 { run.feats.push((id, f)) } }
                    }
                    run.layer = if fate == Fate::Back { dice.pick(LAYERS + 1) } else { LAYERS };
                    run.stage = Stage::End(fate);
                    look(&run);
                    run.wake();
                    look(&run);
                    run.wake();
                }
            }
        }
    }
    pub fn sounds(name: &str) -> bool { ["wav", "ogg"].iter().any(|e| std::path::Path::new(&format!("assets/audio/{name}.{e}")).exists()) }
    #[test]
    fn everybody_has_a_place_in_the_portrait() {
        for n in 1..=20 {
            let (gap, at) = portrait(n, 1440., 300.);
            assert_eq!(at.len(), n);
            for (i, a) in at.iter().enumerate() {
                assert!(a.0.abs() <= 760., "{n}: {at:?}");
                assert!(at[..i].iter().all(|b| b.1 != a.1 || (a.0 - b.0).abs() > gap * 0.99), "{n}: {at:?}");
                // Nobody stands in the Elder's place.
                assert!(a.1 || a.0.abs() > gap * 0.9, "{n}: {at:?}");
            }
        }
    }
    /// Whatever happened in it: a night plays 23 seconds at most, clicks alone lead through every moment, and every sentence fits.
    #[test]
    fn a_night_is_short_and_every_click_leads_on() {
        let mut nights = 0;
        woods(|run| {
            let Stage::Night(d) = &run.stage else { return };
            nights += 1;
            let (mut t, mut clicks) = (0.6, 1);
            while let Some(to) = next(run, d, t) { t = if to > t { to } else { t + 0.6 }; clicks += 1; assert!(clicks < 20) }
            assert!(t < ALL + 1.5 && clicks >= beats(run, d).len(), "{t} {clicks}");
            // The Elder's lesson comes first, always.
            let all = beats(run, d);
            let Beat::Leads((was, now)) = &all[0] else { panic!("no Elder") };
            let l = crowned(run, d, was, now);
            assert!(now.id == run.elder && l.0.len() + l.1.len() < 66 && !l.2.is_empty() && l.2.len() < 100, "{l:?}");
            assert!(!was.elder || d.lesson.is_none_or(|w| now.has(w.answer())), "{l:?}");
            for (at, c) in cues(run, d) { assert!(at < ALL + 4. && sounds(c.0), "{at} {}", c.0) }
            for b in &d.grown { let l = lesson(&b.0, &b.1); assert!(l.2.len() < 100, "{}", l.2) }
            for b in &d.born { let l = has_from(b); assert!(!l.is_empty() && l.len() < 70, "{l}") }
            let (g, n, had) = most(run, d);
            assert!(n > 0 && had <= run.herd.len() && means(run, g).len() < 60);
        });
        assert!(nights > 400);
    }
}
