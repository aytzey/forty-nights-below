//! The night after a hunt, as a small play in front of the great tree. Whoever you left alive grows up. Then the dead turn to light and go into a mother,
//! or into the tree when nobody is left, and at the same place a cub gets up that knows what you did last. In the end you see who hunts you next.
use crate::{battle::*, game::*, pages::{figure, ground_shadow, told}, paint::*, show::*, sound::{Mood, voice}, village::{drift, head}};
use crate::kit::*;
use nights_rules::*;

/// One moment of the night.
pub enum Beat<'a> {
    /// You fell. Who did it, and what it became.
    Fell,
    /// Whoever lived, before and after.
    Grow(Vec<&'a (Hunter, Hunter)>),
    /// Everybody whose death teaches the same, with the child that takes each place.
    Learn(Way, Vec<&'a Birth>),
    /// Everybody who hunts you next, and what you bring home.
    Pack,
}
/// Seconds a moment takes, and all of them together. A long list is told faster.
pub const LONG: f32 = 3.5;
const ALL: f32 = 10.;
/// When the dead turn to light, when it arrives, when the children stand, when they show what they know.
const FLY: f32 = 0.75;
const IN: f32 = 1.2;
const STAND: f32 = 1.8;
pub const SHOW: f32 = 1.9;
/// When whoever lived turns into somebody bigger, and when all of them come a step closer.
const BLOOM: f32 = 1.2;
const CLOSER: f32 = 2.6;

pub fn beats(d: &Dusk) -> Vec<Beat<'_>> {
    let mut all: Vec<Beat> = WAYS.into_iter().filter_map(|w| {
        let born: Vec<&Birth> = d.born.iter().filter(|b| b.why.as_ref().is_some_and(|y| y.1 == w)).collect();
        (!born.is_empty()).then_some(Beat::Learn(w, born))
    }).collect();
    // What happened most is told first.
    all.sort_by_key(|b| std::cmp::Reverse(if let Beat::Learn(_, born) = b { born.len() } else { 0 }));
    let mut grown: Vec<_> = d.grown.iter().collect();
    // Whoever changes before your eyes stands in front.
    grown.sort_by_key(|g| (!changes(g), std::cmp::Reverse(g.1.age)));
    // First the mothers grow up, then they have their children. Whoever was old already has nothing to show.
    if grown.first().is_some_and(|g| changes(g)) { all.insert(0, Beat::Grow(grown)) }
    if d.fell { all.insert(0, Beat::Fell) }
    all.push(Beat::Pack);
    all
}
fn changes((was, now): &(Hunter, Hunter)) -> bool { was.stage() != now.stage() }
pub fn long(moments: usize) -> f32 { (ALL / (moments.max(2) - 1) as f32).min(LONG) }
/// Where a click leads: to the next moment, or home.
pub fn next(d: &Dusk, t: f32) -> Option<f32> {
    let n = beats(d).len();
    let (i, last) = ((t / long(n)) as usize, (n - 1) as f32 * long(n) + 0.001);
    if i + 1 < n { return Some((i + 1) as f32 * long(n) + 0.001) }
    // A click that was meant for the moment before doesn't send you home.
    (t - last < 0.5).then_some(t)
}
/// Sounds of the night and when they are due.
pub fn cues(d: &Dusk) -> Vec<(f32, Cue)> {
    let all = beats(d);
    let one = long(all.len());
    all.iter().enumerate().flat_map(|(i, b)| {
        let due: Vec<(f32, Cue)> = match b {
            Beat::Fell => vec![(0.4, ("plunge", 0.6, 0.8)), (BLOOM - 0.9, ("evolve", 0.9, 0.7)), (BLOOM + 0.8, ("thud", 0.8, 0.7))],
            Beat::Learn(w, born) => {
                let cry = voice(&born[0].cub, Mood::Happy);
                let mut due = vec![
                    (0.16, ([("swish", 0.7, 1.), ("sars", 0.6, 1.), ("slam", 0.7, 1.), ("burn", 0.6, 1.), ("bite", 0.7, 1.), ("slime", 0.6, 1.)][*w as usize])),
                    (FLY, ("ruh", 0.6, 1. + 0.06 * i as f32)), (IN - 0.35, ("evolve", 0.7, 1. + 0.06 * i as f32)),
                    (SHOW + 0.28, [("swish", 0.6, 1.3), ("thud", 0.8, 0.8), ("stone", 0.8, 0.9), ("blaze", 0.6, 1.1), ("wing", 0.7, 0.9), ("slime", 0.7, 0.9)][*w as usize]),
                    (SHOW + 0.85, (cry.0, 0.55, cry.1)),
                ];
                // Its mother answers. And the music makes room for one who knows what its mother learned.
                due.extend(born.iter().find_map(|b| b.mother.as_ref()).map(|m| voice(m, Mood::Call)).map(|c| (SHOW + 1.25, (c.0, 0.4, c.1 * 0.9))));
                if born.iter().any(|b| b.cub.second.is_some()) { due.push((IN, ("born", 0.6, 1.))) }
                due
            }
            Beat::Grow(them) => {
                let cry = voice(&them[0].1, Mood::Call);
                vec![(BLOOM - 0.9, ("evolve", 1., 0.8)), (CLOSER + 0.12, ("thud", 0.9, 0.6)), (CLOSER + 0.2, (cry.0, 0.6, cry.1 * 0.9))]
            }
            Beat::Pack => vec![(0.1, ("long-bell", 0.5, 1.))],
        };
        due.into_iter().map(move |(t, c)| (i as f32 * one + t * one / LONG, c))
    }).collect()
}

/// The way somebody died, as a round picture.
pub fn emblem(p: &mut Canvas, w: Way, x: f32, y: f32, s: f32, a: f32) {
    let k = w as usize;
    let c = vec2(128. + 256. * (k % 3) as f32, 128. + 256. * (k / 3) as f32);
    p.stamp("ui/ways", Some(Rect::from_center_size(c, Vec2::splat(255.))), x, y, s, s, 0., WHITE, a);
}
/// The colour of the light that a way of dying leaves.
fn hue(w: Way) -> u32 {
    [0x7fe8d8, 0xff7a62, 0xf4b84a, 0xff8a3c, 0xc48aff, 0xa6e04c][w as usize]
}
/// Numbers as you say them.
pub fn count(n: usize) -> &'static str {
    ["None", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten", "Eleven", "Twelve", "Thirteen", "Fourteen", "Fifteen", "Sixteen"].get(n).copied().unwrap_or("Many")
}
/// Whether you have a skill that kills this way.
fn yours(run: &Run, w: Way) -> bool {
    run.hero.skills(None).iter().any(|k| k.way() == w && (k.damage() > 0 || w == Way::Slam))
}
/// What happened. Always the same words, so that you learn them.
fn cause(run: &Run, w: Way, born: &[&Birth]) -> String {
    let who = match born { [one] => one.why.as_ref().map_or(String::new(), |y| y.0.name.clone()), all => count(all.len()).into() };
    if w == Way::Kin { return if born.len() == 1 { format!("Another beast killed {who}") } else { format!("Beasts killed {} of their own", who.to_lowercase()) } }
    let how = ["shot", "struck down", "slammed", "burnt", "", "poisoned"][w as usize];
    if yours(run, w) { format!("You {how} {}", if born.len() == 1 { who } else { who.to_lowercase() }) } else { format!("{who} {} {how}", if born.len() == 1 { "was" } else { "were" }) }
}
/// What comes of it, and whose child it is.
fn answer(g: Gift, born: &[&Birth]) -> String {
    let (one, all) = (["is swift", "has a shell", "has wings", "has tusks", "spits venom", "carries fire"][g as usize], HAVE[g as usize]);
    let mothers: Vec<u32> = born.iter().filter_map(|b| b.mother.as_ref()).map(|m| m.id).collect();
    match born {
        [Birth { mother: Some(m), .. }] => format!("so {}'s cub {one}", m.name),
        [b] if b.why.as_ref().is_some_and(|y| y.0.body == b.cub.body) => format!("so its cub {one}"),
        [_] => format!("so the next one {one}"),
        [Birth { mother: Some(m), .. }, ..] if mothers.len() == born.len() && mothers.iter().all(|&i| i == m.id) => format!("so {}'s cubs {all}", m.name),
        _ => format!("so {} cubs {all}", count(born.len()).to_lowercase()),
    }
}
/// What the answer means for you, and what a single child has from its mother.
fn known(g: Gift, born: &[&Birth]) -> String {
    let [b] = born else { return g.text().into() };
    let hers = b.cub.learned().find(|&q| q != g).filter(|_| b.mother.is_some());
    let hers = hers.map_or(String::new(), |q| format!("It has her {} too. ", ["swift legs", "shell", "wings", "tusks", "venom", "fire"][q as usize]));
    hers + if g == b.cub.body.gift() && b.mother.is_some() { "It knew that before it was born, so it comes grown." } else { g.text() }
}
/// What a pack with this trait is like.
pub const HAVE: [&str; 6] = ["are swift", "have shells", "have wings", "have tusks", "spit venom", "carry fire"];
// ---- the clearing

/// The hollow of the great tree on the page, and the ground before it.
const HOLLOW: Vec2 = vec2(809., 284.);
const DOOR: Vec2 = vec2(809., 338.);
/// The small hollows between its roots.
const HOLES: [Vec2; 8] = [vec2(101., 317.), vec2(265., 311.), vec2(440., 292.), vec2(515., 310.), vec2(973., 320.), vec2(1130., 312.), vec2(1358., 318.), vec2(1528., 319.)];
/// How large things are that stand at `y` of the clearing.
fn deep(y: f32) -> f32 { (y - 60.) / 640. }
/// Everybody is painted larger here than on the board.
const BIG: f32 = 1.85;
fn stand(p: &Canvas, g: &Game, h: &Hunter, at: Vec2, face: f32) -> Puppet {
    let (sheet, size) = wear(h, p.art);
    figure(sheet, at.x, at.y, size * BIG * deep(at.y), face, g.now)
}
/// Places for `n` in front of the tree, a step to and fro.
fn place(i: usize, n: usize) -> Vec2 {
    let gap = (1240. / n as f32).min(330.);
    vec2(800. + (i as f32 - (n - 1) as f32 * 0.5) * gap, if n == 1 { 676. } else { 640. + (i % 2) as f32 * 52. })
}
/// Everybody of one moment: mothers behind, and before each of them the places of her children. Whoever has none stands alone.
struct Family<'a> {
    mothers: Vec<(&'a Hunter, Vec2)>,
    /// The child, its place, and the number of its mother.
    cubs: Vec<(&'a Birth, Vec2, Option<usize>)>,
    /// How large they are painted: the more, the smaller.
    size: f32,
}
fn family<'a>(born: &[&'a Birth]) -> Family<'a> {
    let mut mothers: Vec<&Hunter> = vec![];
    for m in born.iter().filter_map(|b| b.mother.as_ref()) { if !mothers.iter().any(|o| o.id == m.id) { mothers.push(m) } }
    let of = |b: &Birth| b.mother.as_ref().and_then(|m| mothers.iter().position(|o| o.id == m.id));
    let kids: Vec<Vec<&Birth>> = (0..mothers.len()).map(|k| born.iter().copied().filter(|b| of(b) == Some(k)).collect()).collect();
    let alone: Vec<&Birth> = born.iter().copied().filter(|b| b.mother.is_none()).collect();
    // A mother with one child stands beside it, with more of them behind them.
    let wide = |n: usize| if n == 1 { 1.75 } else { n as f32 + 0.1 };
    let gap = (1360. / (kids.iter().map(|k| wide(k.len()) + 0.12).sum::<f32>() + alone.len() as f32 - 0.12 * alone.is_empty() as i32 as f32)).min(330.);
    let mut x = 800. - (kids.iter().map(|k| wide(k.len()) + 0.12).sum::<f32>() + alone.len() as f32 - 0.12 * alone.is_empty() as i32 as f32) * gap * 0.5;
    let mut f = Family { mothers: vec![], cubs: vec![], size: (gap / 300.).clamp(0.5, 1.) };
    for (k, all) in kids.iter().enumerate() {
        let one = all.len() == 1;
        f.mothers.push((mothers[k], vec2(x + gap * if one { 0.6 } else { wide(all.len()) * 0.5 }, if one { 600. } else { 562. })));
        for (i, b) in all.iter().enumerate() { f.cubs.push((b, vec2(x + gap * if one { 1.3 } else { 0.55 + i as f32 }, 690.), Some(k))) }
        x += (wide(all.len()) + 0.12) * gap;
    }
    for (i, b) in alone.iter().enumerate() { f.cubs.push((b, vec2(x + gap * (0.5 + i as f32), if born.len() == 1 { 684. } else { 646. + (i % 2) as f32 * 48. }), None)) }
    f
}
/// The ground trembles for a moment after `at`.
fn jolt(t: f32, at: f32) -> f32 { if t < at { 0. } else { (-(t - at) * 14.).exp() } }

pub fn draw(p: &mut Canvas, g: &Game, d: &Dusk) {
    let Some(run) = g.run() else { return };
    let all = beats(d);
    let one = long(all.len());
    let i = ((g.t / one) as usize).min(all.len() - 1);
    let last = i + 1 == all.len();
    // The last moment waits for you, so its clock is the one on the wall.
    let t = (g.t - i as f32 * one) * if last { 1. } else { LONG / one };
    // How brightly the hollow burns, how dark the rest is, how hard the ground shakes.
    let (fire, room, shake) = match &all[i] {
        Beat::Fell => (0.3, vec3(0.3, 0.32, 0.56), jolt(t, 0.4) + 1.4 * jolt(t, BLOOM + 0.8)),
        Beat::Learn(w, born) => {
            let tree = if born.iter().all(|b| b.mother.is_some()) { 0.3 } else { 1.1 };
            let shown = match w { Way::Strike => jolt(t, SHOW + 0.32), Way::Slam => jolt(t, SHOW + 0.28), _ => 0. };
            (0.7 + tree * span(t, FLY, IN - FLY) * (1. - 0.75 * span(t, IN + 0.1, 0.8)), vec3(0.8, 0.88, 1.18), jolt(t, 0.18) + 0.7 * jolt(t, IN) + shown)
        }
        Beat::Grow(_) => (0.5 - 0.3 * span(t, CLOSER - 0.1, 0.3), vec3(0.6, 0.68, 1.05) * (1. - 0.5 * span(t, CLOSER - 0.1, 0.3)), 1.3 * jolt(t, CLOSER + 0.12)),
        Beat::Pack => (0.8, vec3(0.86, 0.92, 1.18), 0.),
    };
    // The fewer they are, the closer the eye goes.
    let near = |n: usize| [0.3, 0.3, 0.17, 0.08].get(n).copied().unwrap_or(0.);
    let push = match &all[i] {
        Beat::Learn(_, born) => near(born.len()) * if born.iter().any(|b| b.mother.is_some()) { 0.7 } else { 1. } + 0.05 * span(t, 0., IN) - 0.03 * span(t, IN, 0.7),
        Beat::Grow(them) => near(them.len()) * 0.7 + 0.04 * span(t, 0., CLOSER) + 0.12 * span(t, CLOSER, 0.18),
        Beat::Fell => 0.12 + 0.08 * span(t, 0., LONG),
        Beat::Pack => 0.,
    };
    p.lens = (vec2(805., if matches!(all[i], Beat::Grow(_)) { 690. } else { 650. }), 1. + push);
    if !g.save.still { p.off = vec2((g.now * 91.).sin(), (g.now * 77.).cos()) * 7. * shake }
    clearing(p, g, fire, room, if matches!(all[i], Beat::Fell) { 0xff7a4c } else { 0xffc46a });
    let mut say = vec![];
    let mut born_at = None;
    match &all[i] {
        Beat::Fell => fell(p, g, run, d, t, &mut say),
        Beat::Learn(w, born) => born_at = Some(learn(p, g, *w, born, t, &mut say)),
        Beat::Grow(them) => grow(p, g, them, t),
        Beat::Pack => pack(p, g, run, d, t),
    }
    // What people read keeps still.
    (p.lens.1, p.off) = (1., Vec2::ZERO);
    // Between two moments the light goes down and up again, as on a stage.
    let dip = if i > 0 { 1. - span(t, 0., 0.16) } else { 0. } + if last { 0. } else { span(t, LONG - 0.12, 0.12) };
    p.rect(800., 450., 5000., 3000., INK, 0.9 * dip);
    for s in say { plate(p, s) }
    p.glyph(Icon::ShadeBottom, 800., 800., 5000., 230., INK, 0.88);
    match &all[i] {
        Beat::Fell => fell_words(p, run, t),
        Beat::Learn(w, born) => {
            let gift = w.gift();
            // The answer flies from the child to the place where you read it.
            let from = born_at.unwrap_or(HOLLOW);
            chain(p, 796., |p, x, y, s, a| emblem(p, *w, x, y, s, a), &cause(run, *w, born), span(t, 0.1, 0.25),
                |p, x, y, s, a| { let k = ease((t - STAND) / 0.4); let at = from.lerp(vec2(x, y), k); let s = s * (1.6 - 0.6 * k) * span(t, STAND - 0.15, 0.2); if a >= 0. && s > 1. { p.glow(at.x, at.y, s * 2.6, GOLD, 0.5 * (1. - k)); p.badge(gift_icon(gift), at.x, at.y, s, WHITE) } },
                &answer(gift, born), span(t, STAND + 0.05, 0.25));
            p.whisper(800., 853., 23., MILK, span(t, STAND + 0.3, 0.3), known(gift, born));
        }
        Beat::Grow(them) => {
            let big = match them[..] { [one] => format!("You left {} alive", one.0.name), _ => format!("You left {} alive", count(them.len()).to_lowercase()) };
            p.whisper(800., 796., 50., CORAL, span(t, 0.1, 0.3), big);
            p.whisper(800., 848., 24., MILK, span(t, BLOOM, 0.3), if them.len() == 1 { "It grows up, and it has children." } else { "They grow up, and they have children." });
        }
        Beat::Pack => pack_words(p, run, t),
    }
    if !last {
        p.hot = Some(Cmd::Next);
        for k in 0..all.len() { p.glyph(Icon::Dot, 800. + (k as f32 - (all.len() - 1) as f32 * 0.5) * 22., 888., 8., 8., if k == i { GOLD } else { 0x5b6871 }, 1.) }
    }
}
/// The great tree at night, with everybody in its light.
pub fn clearing(p: &mut Canvas, g: &Game, fire: f32, room: Vec3, c: u32) {
    p.backdrop("fields/wood", 0., WHITE);
    let flick = 1. + 0.04 * (g.now * 8.3).sin() + 0.03 * (g.now * 13.1).sin();
    let mut lamps = vec![(vec2(DOOR.x, DOOR.y + 60.), 980., 1.15 * fire * flick, c), (HOLLOW, 260., 0.9 * fire * flick, c)];
    lamps.extend(HOLES.into_iter().enumerate().map(|(i, h)| (h, 150., (0.25 + 0.6 * fire) * (1. + 0.2 * (g.now * 2.1 + i as f32 * 1.7).sin()), c)));
    let light = Light { room, sun: 0., lamps, beam: vec3(0.5, 0.8, 1.3), shine: 0.12, sky: -999., grade: 0.25 };
    p.light(&light);
    p.shine("gen/glow", HOLLOW + vec2(0., 20.), 420. * flick, 330. * flick, 0., c, 0.3 * fire);
    for i in 0..22 {
        let k = (g.now * (0.02 + 0.015 * (i % 3) as f32) + i as f32 * 0.618).fract();
        p.glow((i as f32 * 127.) % 1600. + (g.now * 0.4 + i as f32).sin() * 40., 860. - k * 700., 9. + (i % 4) as f32 * 4., 0x9fe8ff, 0.7 * (k * 3.14).sin());
    }
    p.vignette(0.45);
    p.hour = Some(light);
}
/// A picture and what happened, an arrow, a picture and what came of it. The pictures alone say it too.
#[expect(clippy::too_many_arguments)]
fn chain(p: &mut Canvas, y: f32, first: impl Fn(&mut Canvas, f32, f32, f32, f32), why: &str, a: f32, second: impl Fn(&mut Canvas, f32, f32, f32, f32), then: &str, b: f32) {
    const PX: f32 = 36.;
    const PIC: f32 = 84.;
    let [w, v] = [why, then].map(|s| p.art.letters.line(2, PX, s).wide);
    // The first half stands alone in the middle until there is a second.
    let mut x = 800. - (w + PIC + 18. + (v + PIC + 118.) * ease(b * 2.)) * 0.5;
    first(p, x + PIC * 0.5, y, PIC * (1. + 0.8 * (1. - a)), a);
    x += PIC + 18.;
    p.whisper(x + w * 0.5, y, PX, BONE, a, why);
    x += w + 50.;
    p.arrow(x, y + 2., 32., 0., GOLD, b);
    x += 50.;
    second(p, x + PIC * 0.5, y, PIC, b);
    p.whisper(x + PIC + 18. + v * 0.5, y, PX, GOLD, b, then);
}
/// A name under somebody, or over her, and what it has learned. Every sign has its own size, so that it can pop up.
struct Plate {
    at: Vec2,
    c: u32,
    a: f32,
    name: String,
    gifts: Vec<(Gift, f32)>,
}
const SIGN: f32 = 32.;
/// Where sign `i` of a plate is.
fn sign(p: &mut Canvas, s: &Plate, i: usize) -> Vec2 {
    let wide = p.art.letters.line(2, 23., &s.name).wide;
    s.at + vec2((wide - s.gifts.len() as f32 * (SIGN + 8.)) * 0.5 + 6. + (i as f32 + 0.5) * (SIGN + 8.), 0.)
}
fn plate(p: &mut Canvas, s: Plate) {
    if s.a < 0.02 { return }
    let dark = 90. + s.name.len() as f32 * 13. + s.gifts.len() as f32 * 44.;
    for _ in 0..2 { p.pic("gen/glow", s.at.x, s.at.y, dark * 1.7, 96., 0x030a12, 0.85 * s.a) }
    p.whisper(s.at.x - s.gifts.len() as f32 * (SIGN + 8.) * 0.5, s.at.y, 23., s.c, s.a, &s.name);
    for i in 0..s.gifts.len() {
        let ((g, k), at) = (s.gifts[i], sign(p, &s, i));
        if k > 0.05 && s.a > 0.5 { p.badge(gift_icon(g), at.x, at.y, SIGN * k, WHITE) }
    }
}
type Words = Vec<Plate>;
/// What somebody throws on the ground here.
fn shadow(p: &mut Canvas, f: &Puppet, a: f32) {
    ground_shadow(p, f.x, f.y, f.h * 0.6, a);
    let lamp = p.falls(vec2(f.x, f.y)).map_or(f.lamp, |l| l.1);
    p.shade(&Puppet { lamp, ..f.clone() }, f.y - 3., 0.42 * a);
}

// ---- its moments

/// The dead lie where they fell, with the sign of what you did to them. They turn to light and go into a mother, or into the tree when nobody is left,
/// and at the same place their child gets up. Returns where the first one is on the page.
fn learn(p: &mut Canvas, g: &Game, w: Way, born: &[&Birth], t: f32, say: &mut Words) -> Vec2 {
    let (c, all) = (hue(w), family(born));
    let heads: Vec<Vec2> = all.mothers.iter().map(|(m, at)| *at - vec2(0., 0.4 * wear(m, p.art).1 * BIG * all.size * deep(at.y))).collect();
    for (k, (m, at)) in all.mothers.iter().enumerate() {
        let kids: Vec<&Vec2> = all.cubs.iter().filter(|q| q.2 == Some(k)).map(|q| &q.1).collect();
        let mut f = stand(p, g, m, *at, if kids[0].x >= at.x - 10. || kids.len() > 1 { 1. } else { -1. });
        f.h *= all.size;
        f.fade = span(t, 0., 0.15);
        // She takes it in, and calls.
        let lit = span(t, IN - 0.06, 0.1) * (1. - span(t, IN + 0.1, 0.5));
        (f.flash, f.glow) = ((blend(c, WHITE, 0.6), 0.75 * lit), (blend(c, GOLD, 0.5), span(t, IN - 0.1, 0.1) * (1. - 0.7 * span(t, STAND, 0.6))));
        scene(&mut f, false, t, &[(-9., 0.1, Pose::Rest), (IN, 0.14, Pose::Call), (IN + 0.6, 0.2, Pose::Rest)]);
        f.squash = thump(t - IN, 0.1);
        shadow(p, &f, f.fade);
        if lit > 0. { p.shine("gen/glow", heads[k], f.h * 1.9, f.h * 1.7, 0., blend(c, 0xfff0c0, 0.5), 0.55 * lit) }
        dressed(p, &f, m, false);
        let over = p.place(at.x, at.y - f.h * head(m)) - vec2(0., 20.);
        say.push(Plate { at: over, c: 0xd8e2ea, a: f.fade, name: m.name.clone(), gifts: m.gift.map(|q| (q, 1. + 0.5 * (span(t, STAND - 0.1, 0.15) - span(t, STAND + 0.1, 0.2)))).into_iter().collect() });
    }
    let n = all.cubs.len();
    for (i, (b, at, mum)) in all.cubs.iter().enumerate() {
        let Some((dead, _)) = &b.why else { continue };
        let go = FLY + 0.03 * i as f32;
        let k = span(t, go - 0.2, 0.3);
        let mut f = stand(p, g, dead, *at, if at.x < 800. { 1. } else { -1. });
        f.h *= all.size;
        let high = f.h * 0.42;
        if k < 1. {
            // It turns to light before it leaves the ground.
            (f.now, f.was) = (Pose::Down.frame(false), Pose::Down.frame(false));
            (f.grey, f.tint, f.flash, f.glow) = (0.6, 0xc4ced8, (blend(c, WHITE, 0.5), k), (c, k));
            (f.fade, f.squash) = (span(t, 0., 0.12) * (1. - span(k, 0.6, 0.4)), 1. + 0.3 * k * k);
            shadow(p, &f, f.fade);
            dressed(p, &f, dead, false);
            say.push(Plate { at: p.place(at.x, at.y + 28.), c: 0xb4c0c8, a: span(t, 0., 0.12) * (1. - k), name: dead.name.clone(), gifts: vec![] });
        }
        let (from, to) = (*at - vec2(0., high), mum.map_or(HOLLOW, |m| heads[m]));
        let bend = from.lerp(to, 0.5) - vec2(0., 190.);
        let path = |s: f32| from.lerp(bend, s).lerp(bend.lerp(to, s), s);
        let long = IN - FLY + 0.02;
        for j in 0..8 {
            let s = ((t - go - 0.018 * j as f32) / long).clamp(0., 1.).powf(1.4);
            if t < go || s >= 1. { continue }
            let (q, size) = (path(s), (210. - 80. * s) * (1. - j as f32 * 0.1) * all.size);
            p.shine("gen/glow", q, size, size, 0., c, 0.8 - 0.08 * j as f32);
            if j < 2 { p.shine("gen/glow", q, size * 0.5, size * 0.5, 0., 0xfff6e0, 1.) }
        }
        // What you did comes down on it like a seal, and goes with it.
        let (down, away) = (span(t, 0.04 + 0.03 * i as f32, 0.14), ((t - go) / long).clamp(0., 1.).powf(1.4));
        if away < 1. {
            let (q, hit) = (path(away), ((t - 0.17 - 0.03 * i as f32) / 0.3).clamp(0., 1.));
            let size = 150. * all.size;
            if hit > 0. && hit < 1. { burst(p, 2, q, size * (2.1 + 0.8 * hit), 1. - hit) }
            emblem(p, w, q.x, q.y, size * (2.2 - 1.2 * down) * (1. - 0.6 * away), down);
        }
    }
    // The tree has understood.
    let ring = ((t - IN) / 0.55).clamp(0., 1.);
    if t > IN && ring < 1. && all.mothers.is_empty() {
        p.pic("gen/wave", DOOR.x, DOOR.y + 40. * ring, 300. + 1700. * ring, 60. + 420. * ring, blend(c, GOLD, 0.5), 0.9 * (1. - ring));
        p.shine("gen/glow", HOLLOW, 500. + 700. * ring, 420. + 500. * ring, 0., blend(c, 0xfff0c0, 0.6), 0.75 * (1. - ring));
    }
    let first = all.cubs[0].1;
    let first = p.place(first.x, first.y - 110. * all.size);
    if t < IN { return first }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| all.cubs[a].1.y.total_cmp(&all.cubs[b].1.y));
    for i in order {
        let (b, to, mum) = &all.cubs[i];
        let (cub, late) = (&b.cub, 0.04 * i as f32);
        let from = mum.map_or(DOOR, |m| all.mothers[m].1 + vec2(0., 2.));
        let k = ((t - IN - late) / (STAND - IN - late)).clamp(0., 1.);
        let face = if mum.is_some() || to.x < 800. { 1. } else { -1. };
        // What comes towards you is far away for long and then suddenly here.
        let near = if mum.is_some() { ease(k) } else { k * k * (1.6 - 0.6 * k) };
        let mut f = stand(p, g, cub, from.lerp(*to, near), if k < 1. && to.x < from.x - 40. { -1. } else if k < 1. { 1. } else { face });
        // A child is smaller than its mother.
        f.h *= all.size * if mum.is_some() { 0.86 } else { 1. };
        if k < 1. {
            walk(&mut f, Some(cub.body), 4. * k);
            (f.flash, f.glow) = ((0xffe6b0, 0.95 * (1. - span(k, 0.35, 0.5))), (GOLD, 1.));
            f.fade = span(k, 0., 0.12);
            shadow(p, &f, f.fade);
            dressed(p, &f, cub, false);
        } else {
            f.squash = thump(t - STAND, 0.12);
            f.glow = (GOLD, 0.6 * (1. - span(t, SHOW, 0.8)));
            prove(p, cub, w.gift(), f, t - SHOW - 0.05 * i as f32, face);
        }
        // Its name, the new answer, and hers, which comes over from her plate.
        let (new, a) = (w.gift(), span(t, STAND, 0.15));
        let hers = cub.learned().find(|&q| q != new).filter(|_| mum.is_some());
        let (pop, fly) = (span(t, STAND, 0.12) + 0.8 * (span(t, STAND, 0.1) - span(t, STAND + 0.1, 0.2)), ease((t - STAND - 0.1) / 0.4));
        let mut s = Plate { at: p.place(to.x, to.y + 28.).min(vec2(9999., 728.)), c: BONE, a, name: cub.name.clone(), gifts: vec![(new, pop)] };
        if let Some(q) = hers {
            s.gifts.push((q, (fly >= 1.) as i32 as f32));
            if fly < 1. && t > STAND + 0.1 && let Some(k) = say.iter().position(|o| o.gifts.iter().any(|x| x.0 == q) && mum.is_some_and(|m| o.name == all.mothers[m].0.name)) {
                let (a, b) = (sign(p, &say[k], 0), sign(p, &s, 1));
                let at = a.lerp(b, fly) - vec2(0., 60. * (fly * std::f32::consts::PI).sin());
                say.push(Plate { at: at - vec2(6., 0.), c: BONE, a: 1., name: String::new(), gifts: vec![(q, 1.5 - 0.5 * fly)] });
            }
        }
        say.push(s);
    }
    first
}
/// One of the large painted blows.
fn burst(p: &mut Canvas, i: usize, at: Vec2, w: f32, a: f32) {
    let corner = vec2((i % 3) as f32, (i / 3) as f32) * 512.;
    p.stamp("ui/fx-big", Some(Rect::from_corners(corner + 2., corner + 510.)), at.x, at.y, w, w, 0., WHITE, a);
}
/// Somebody shows what it was born with, `t` seconds after it has found its place. `side` is where it looks.
pub fn prove(p: &mut Canvas, h: &Hunter, gift: Gift, mut f: Puppet, t: f32, side: f32) {
    let (at, k) = (vec2(f.x, f.y), f.h / 320.);
    let calls = |f: &mut Puppet, from: f32| scene(f, false, t, &[(-9., 0.1, Pose::Rest), (from, 0.14, Pose::Call), (from + 0.45, 0.2, Pose::Rest)]);
    let over = |from: f32, len: f32| ((t - from) / len).clamp(0., 1.);
    let shadow = |p: &mut Canvas, f: &Puppet, a: f32| shadow(p, &Puppet { y: at.y, h: f.h * (0.7 + 0.3 * a), ..f.clone() }, a);
    match gift {
        Gift::Swift => {
            // There, back and here again before you have seen it go.
            let dash = |t: f32| (ease(t / 0.16) - 1.7 * ease((t - 0.24) / 0.2) + 0.7 * ease((t - 0.54) / 0.14)) * 280. * k * side;
            let (now, fast) = (dash(t), (dash(t + 0.008) - dash(t - 0.008)) / 0.016);
            for (when, from) in [(0., 0.), (0.24, dash(0.2)), (0.54, dash(0.5))] {
                let q = over(when, 0.4);
                if t > when && q < 1. { p.piece(fx::DUST, at.x + from, at.y - 18. * k, (90. + 90. * q) * k, (56. + 40. * q) * k, 0., WHITE, 0.9 * (1. - q)) }
            }
            calls(&mut f, 0.85);
            if fast.abs() > 200. {
                f.face = fast.signum();
                (f.now, f.was, f.mix) = (Pose::Push.frame(false), Pose::Push.frame(false), 1.);
                (f.lean, f.squash) = (0.1 * f.face, 0.94);
                for j in (1..5).rev() { p.puppet(&Puppet { x: at.x + dash(t - 0.022 * j as f32), fade: 0.42 - 0.08 * j as f32, flash: (0xbfeaff, 0.6), glow: (WHITE, 0.), ..f.clone() }) }
            }
            f.x += now;
            shadow(p, &f, 1.);
            dressed(p, &f, h, false);
        }
        Gift::Shell => {
            // A rock falls on it. The rock breaks off, and it does not even look up.
            const HIT: f32 = 0.28;
            let back = at - vec2(0., 175. * k);
            f.squash *= thump(t - HIT, 0.3);
            calls(&mut f, 0.95);
            shadow(p, &f, 1.);
            dressed(p, &f, h, false);
            let (fall, off) = (over(0.02, HIT - 0.02), over(HIT, 0.55));
            let q = if t < HIT { back - vec2(-60. * (1. - fall), 620. * (1. - fall * fall)) } else { back + vec2(230. * off * -side, -170. * off + 420. * off * off) * k };
            if t > 0.02 && off < 1. { p.stamp("fields/hollow-rock", None, q.x, q.y - 26. * k, 170. * k, 87. * k, fall * 0.4 - off * 5. * side, WHITE, 1. - span(off, 0.75, 0.25)) }
            let hit = over(HIT, 0.22);
            if t > HIT && hit < 1. { burst(p, 2, back, (240. + 90. * hit) * k, 1. - hit * hit) }
            let dust = over(HIT, 0.5);
            if t > HIT && dust < 1. { for s in [-1., 1.] { p.piece(fx::DUST, at.x + s * (90. + 60. * dust) * k, at.y - 14. * k, 110. * k, 60. * k, 0., WHITE, 0.8 * (1. - dust)) } }
        }
        Gift::Wings => {
            let up = ease(t / 0.55) * (1. - 0.12 * (t * 5.).sin());
            let dust = over(0.05, 0.5);
            if t > 0.05 && dust < 1. { for s in [-1., 1.] { p.piece(fx::DUST, at.x + s * (60. + 130. * dust) * k, at.y - 14. * k, (80. + 60. * dust) * k, 52. * k, 0., WHITE, 0.8 * (1. - dust)) } }
            // Every beat of the wings lifts it a little.
            let beat = (t * 13.).sin();
            f.y -= 130. * k * up;
            f.lean = -0.08 * side * (1. - ease((t - 0.3) / 0.4)) * up;
            f.squash = 1. + 0.05 * beat * up;
            f.drag = vec2(0., 34. * beat) * up;
            scene(&mut f, false, t, &[(-9., 0.1, Pose::Rest), (0., 0.1, Pose::Tuck), (0.12, 0.12, Pose::Push), (0.6, 0.2, Pose::Call), (1.1, 0.2, Pose::Tuck)]);
            shadow(p, &f, 1. - 0.45 * up);
            dressed(p, &f, h, false);
        }
        Gift::Tusks => {
            // It stamps twice, and the ground remembers.
            let foot = at + vec2(96. * side, -6.) * k;
            let first = over(0.32, 0.4);
            if t > 0.32 { p.piece(fx::CRACK, foot.x, foot.y, 200. * k, 78. * k, 0., WHITE, 1. - span(t, 1.2, 0.3)) }
            let push = ease((t - 0.2) / 0.12) * (1. - ease((t - 0.62) / 0.25));
            f.x += 44. * k * push * side - 16. * k * side * span(t, 0., 0.2) * (1. - push);
            f.squash = thump(t - 0.32, 0.2);
            scene(&mut f, false, t, &[(-9., 0.1, Pose::Rest), (0., 0.16, Pose::Wind), (0.27, 0.05, Pose::Hit), (0.75, 0.2, Pose::Rest), (0.95, 0.14, Pose::Call)]);
            shadow(p, &f, 1.);
            dressed(p, &f, h, false);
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
            dressed(p, &f, h, false);
        }
        Gift::Ember => {
            let up = ease((t - 0.05) / 0.25) * (1. - 0.25 * span(t, 0.9, 0.5));
            p.shine("gen/glow", at - vec2(0., 70. * k), 460. * k * up, 400. * k * up, 0., 0xff8a3c, 0.5);
            let flame = |p: &mut Canvas, x: f32, y: f32, h: f32, n: f32| if h > 1. { p.puppet(&Puppet { sheet: "props/flame".into(), x, y, h, sway: (t * 9. + n).sin() * 0.16, squash: 1. + 0.12 * (t * 21. + n * 2.).sin(), ..default() }) };
            flame(p, at.x, at.y - 16. * k, 120. * k * up, side);
            scene(&mut f, false, t, &[(-9., 0.1, Pose::Rest), (0., 0.14, Pose::Tuck), (0.2, 0.12, Pose::Call), (0.95, 0.2, Pose::Rest)]);
            f.glow = (0xff9a3c, up);
            shadow(p, &f, 1.);
            dressed(p, &f, h, false);
            flame(p, at.x - 40. * k, at.y + 14. * k, 74. * k * up, 2.);
            flame(p, at.x + 60. * k, at.y + 16. * k, 66. * k * up, 4.);
            for j in 0..7 {
                let (a, b) = ((j as f32 * 0.618).fract(), (t * 0.9 + j as f32 * 0.37).fract());
                p.piece(fx::EMBER, at.x + ((a - 0.5) * 230. + 20. * (t * 5. + a * 9.).sin()) * k, at.y - (30. + 250. * b) * k, 44. * k * (1. - 0.5 * b), 44. * k * (1. - 0.5 * b), 0., WHITE, up * (b * 6.).min(1.) * (1. - b));
            }
        }
    }
}
/// Whoever got away is older tomorrow, and comes a step closer.
fn grow(p: &mut Canvas, g: &Game, them: &[&(Hunter, Hunter)], t: f32) {
    let (front, back) = them.split_at(them.len().min(5));
    // Behind them stand the others. You see that they are many.
    for (i, pair) in back.iter().enumerate() {
        let mut f = stand(p, g, &pair.1, vec2(800. + (i as f32 - (back.len() - 1) as f32 * 0.5) * (1200. / back.len() as f32).min(210.), 478. + (i % 2) as f32 * 20.), if i * 2 < back.len() { 1. } else { -1. });
        (f.tint, f.fade) = (blend(0x3a4860, 0x232c3c, span(t, CLOSER, 0.3)), span(t, 0.1 + 0.04 * i as f32, 0.3));
        if t > CLOSER { f.glow = (CORAL, 0.7 * span(t, CLOSER, 0.2)) }
        ground_shadow(p, f.x, f.y - 4., f.h * 0.5, f.fade);
        dressed(p, &f, &pair.1, false);
    }
    let n = front.len();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| place(a, n).y.total_cmp(&place(b, n).y));
    let step = span(t, CLOSER, 0.16);
    for i in order {
        let (was, now) = front[i];
        let at = place(i, n) + vec2(0., 16. * step);
        let bloom = t - BLOOM - 0.13 * i as f32;
        let mut f = stand(p, g, was, at, if n == 1 || at.x < 800. { 1. } else { -1. });
        let whole = deep(at.y) * BIG;
        // A shape in the dark until its hour comes.
        f.tint = blend(0x44536e, WHITE, span(bloom, -0.7, 0.4));
        if changes(front[i]) {
            let k = span(bloom, -0.12, 0.7);
            p.glow(at.x, at.y - 90., 620. * k, 0xffb090, 0.5 * (1. - 0.6 * k));
            if bloom > -0.12 && k < 1. { p.piece(fx::WHIRL, at.x, at.y - 40., 220. + 440. * k, 150. + 230. * k, 0., WHITE, 1. - span(bloom, 0.3, 0.4)) }
            let [old, new] = [was, now].map(|h| wear(h, p.art)).map(|(s, h)| (s, h * whole));
            evolve(&mut f, old, new, bloom);
            f.glow.1 *= span(bloom, -0.7, 0.4);
            // You still see who it is through the light.
            f.flash = (0xffe4b8, f.flash.1 * 0.84);
        }
        f.h *= 1. + 0.14 * step;
        if t > CLOSER {
            scene(&mut f, false, t - CLOSER, &[(-9., 0.1, Pose::Rest), (0., 0.1, Pose::Wind)]);
            f.squash = thump(t - CLOSER - 0.12, 0.14);
            (f.glow, f.tint) = ((CORAL, step), blend(WHITE, 0x9aa6bc, step));
        }
        f.fade = span(t, 0., 0.25);
        ground_shadow(p, at.x, at.y - 4., f.h * 0.55, f.fade);
        p.puppet(&f);
    }
    // Their names, and how much more it takes to kill them now. Words keep still.
    let lens = p.lens;
    for (i, (was, now)) in front.iter().enumerate() {
        let (a, bloom) = (span(t, 0., 0.25), t - BLOOM - 0.13 * i as f32);
        let at = place(i, n) + vec2(0., 16. * step);
        p.lens = lens;
        let foot = p.place(at.x, at.y + 26.);
        p.lens.1 = 1.;
        let (hp, more) = (if bloom > 0. { now.max_hp() } else { was.max_hp() }, now.max_hp() > was.max_hp());
        let new = now.gift.filter(|_| was.gift != now.gift && bloom > 0.);
        let wide = p.art.letters.line(2, 21., &now.name).wide;
        let x = foot.x - (wide + if more { 52. } else { 0. } + if new.is_some() { 36. } else { 0. }) * 0.5;
        p.whisper(x + wide * 0.5, foot.y, 21., BONE, a, &now.name);
        if more {
            let pop = if bloom > 0. { 1. + 0.9 * (1. - (bloom / 0.25).min(1.)) } else { 1. };
            p.pic("ui/heart", x + wide + 22., foot.y + 1., 25. * pop, 22. * pop, WHITE, a);
            p.whisper(x + wide + 46., foot.y, 22. * pop, if bloom > 0. { CORAL } else { MILK }, a, hp);
        }
        if let Some(q) = new { p.badge(gift_icon(q), x + wide + if more { 78. } else { 24. }, foot.y, 26. * span(bloom, 0.1, 0.2), WHITE) }
    }
}
/// You lie there, and whoever did it stands over you and grows.
fn fell(p: &mut Canvas, g: &Game, run: &Run, d: &Dusk, t: f32, say: &mut Words) {
    let at = vec2(1010., 664.);
    if let Some((was, now)) = run.killer.as_ref().and_then(|k| Some((k, &d.grown.iter().find(|x| x.0.id == k.id)?.1))) {
        let bloom = t - BLOOM;
        let whole = deep(at.y) * BIG * 1.4;
        let [old, new] = [was, now].map(|h| wear(h, p.art)).map(|(s, h)| (s, h * whole));
        let mut f = figure(old.0.clone(), at.x, at.y, old.1, -1., g.now);
        f.tint = blend(0x3a4458, WHITE, span(bloom, -0.7, 0.4));
        if changes(&(was.clone(), now.clone())) {
            p.glow(at.x, at.y - 120., 760. * span(bloom, -0.12, 0.7), 0xff7a4c, 0.4);
            evolve(&mut f, old, new, bloom);
        }
        if bloom > 0.7 {
            scene(&mut f, false, bloom - 0.7, &[(-9., 0.1, Pose::Rest), (0., 0.12, Pose::Wind), (0.12, 0.06, Pose::Call)]);
            f.squash = thump(bloom - 0.8, 0.14);
            f.glow = (CORAL, 0.9);
        }
        f.fade = span(t, 0.1, 0.3);
        ground_shadow(p, at.x, at.y - 4., f.h * 0.55, f.fade);
        p.puppet(&f);
        say.push(Plate { at: p.place(at.x, at.y + 30.), c: CORAL, a: f.fade, name: format!("{}, {}", now.name, title(if bloom > 0. { now } else { was }).to_lowercase()), gifts: vec![] });
    }
    let you = vec2(if run.killer.is_some() { 560. } else { 780. }, 706.);
    let mut f = figure(hero_sheet(run.hero.class), you.x, you.y, 222. * BIG * deep(you.y), 1., 0.);
    scene(&mut f, true, t, &[(-9., 0.1, Pose::Hurt), (0.1, 0.3, Pose::Down)]);
    f.tint = 0xa8b4cc;
    ground_shadow(p, you.x, you.y - 4., 260., 1.);
    p.puppet(&f);
}
fn fell_words(p: &mut Canvas, run: &Run, t: f32) {
    // Three hearts for a winter. This one breaks now.
    for i in 0..FALLS {
        let (x, now) = (800. + (i - 1) as f32 * 84., i == run.falls - 1);
        let broken = i < run.falls - 1 || now && t > 0.4;
        let pop = if now && t > 0.4 { 1. + 0.9 * jolt(t, 0.4) } else { 1. };
        if now && t > 0.4 { p.glow(x, 84., 260. * pop, CORAL, 0.6 * (1. - span(t, 0.5, 1.4))) }
        p.pic(if broken { "ui/heart-broken" } else { "ui/heart" }, x, 84., 70. * pop, 62. * pop, WHITE, 1.);
    }
    p.whisper(800., 796., 50., CORAL, span(t, 0.1, 0.3), run.killer.as_ref().map_or("The dark took you".into(), |k| format!("{} brought you down", k.name)));
    let left = FALLS - run.falls;
    p.whisper(800., 850., 24., MILK, span(t, BLOOM, 0.3), format!("{} and the winter is over.", if left > 1 { "Two more falls" } else { "One more fall" }));
}
/// The trait most of a pack has, and how many have it.
pub fn most(pack: &[&Hunter]) -> Option<(Gift, usize)> {
    // Among equals the one they have learned counts more than the one they always had.
    let of = |g: Gift| (pack.iter().filter(|h| h.has(g)).count(), pack.iter().filter(|h| h.gift == Some(g) || h.second == Some(g)).count());
    GIFTS.into_iter().max_by_key(|&g| (of(g), std::cmp::Reverse(g))).map(|g| (g, of(g).0)).filter(|m| m.1 > 0)
}
/// Where `n` stand for a picture, the most important one first: how far apart, and for everybody how far from the middle and whether behind.
/// `lone` places in the middle of the front stay free.
pub fn portrait(n: usize, lone: f32, wide: f32, apart: f32) -> (f32, Vec<(f32, bool)>) {
    let front = if n > 5 { n.div_ceil(2) } else { n };
    let front = if lone > 0. { front - front % 2 } else { front };
    let back = n - front;
    let gap = (wide / (front as f32 + lone).max(back as f32 + 0.5)).min(apart);
    (gap, (0..n).map(|i| {
        let (behind, m, k) = if i < front { (false, front, i) } else { (true, back, i - front) };
        // From the middle outwards, one to the right, one to the left.
        let k = if k % 2 == 1 { (m - 1) / 2 + k.div_ceil(2) } else { (m - 1) / 2 - k / 2 };
        let x = k as f32 - (m - 1) as f32 * 0.5;
        // Whoever stands behind looks through a gap.
        ((x + if !behind { lone * if k * 2 < m { -0.5 } else { 0.5 } } else if m as f32 == front as f32 + lone { 0.5 } else { 0. }) * gap, behind)
    }).collect())
}
/// What the night comes to: everybody who hunts you next stands for a picture, the old ones in front. Then all who share a trait step forward.
fn pack(p: &mut Canvas, g: &Game, run: &Run, d: &Dusk, t: f32) {
    let mut all: Vec<&Hunter> = run.wood.iter().collect();
    all.sort_by_key(|h| (std::cmp::Reverse(h.age), h.id));
    let top = most(&all).map(|m| m.0);
    let heir = run.heir().filter(|_| run.elder());
    if let Some(e) = &heir { all.retain(|h| h.id != e.id) }
    // The next Elder stands in the middle, and nobody comes near.
    let (gap, at) = portrait(all.len(), if heir.is_some() { 2. } else { 0. }, 1400., 310.);
    let mut spots: Vec<(&Hunter, Vec2, f32)> = all.into_iter().zip(at).enumerate().rev().map(|(i, (h, (x, behind)))| (h, vec2(800. + x, if behind { 520. } else { 668. + (i % 2) as f32 * 14. }), if behind { 0.74 } else { 1. })).collect();
    if let Some(e) = &heir { spots.push((e, vec2(800., 696.), 1.5)) }
    let mut seen = None;
    for (i, (h, at, k)) in spots.into_iter().enumerate() {
        let crowned = heir.as_ref().is_some_and(|e| e.id == h.id);
        // Whoever has come over the ridge comes last.
        let new = d.born.iter().any(|b| b.cub.id == h.id && b.why.is_none());
        let come = if new { span(t, 0.5, 0.9) } else { span(t, 0.03 * i as f32, 0.3) };
        let (sheet, size) = wear(h, p.art);
        let tall = (size * 1.45).min(gap * 1.12) * k;
        let mut f = figure(sheet, at.x, at.y, tall, if at.x <= 800. { 1. } else { -1. }, g.now);
        if new && come < 1. { f.x += (1750. - at.x) * (1. - come); f.face = -1.; walk(&mut f, Some(h.body), 5. * come) } else { f.fade = come }
        let step = span(t, 1.2, 0.35);
        if top.is_some_and(|g| h.has(g)) {
            f.y += 22. * step;
            f.h *= 1. + 0.05 * step;
            scene(&mut f, false, t - 1.2 - 0.03 * i as f32, &[(-9., 0.1, Pose::Rest), (0., 0.14, Pose::Call), (0.5, 0.2, Pose::Rest)]);
            f.glow = (GOLD, 0.8 * step);
        } else if !crowned { f.tint = blend(WHITE, 0x7f8ca4, step) }
        if crowned { f.glow = (GOLD, 0.9) }
        shadow(p, &f, f.fade);
        if p.inside(at.x, at.y - f.h * head(h) * 0.5, gap * 0.8, f.h * head(h)) { seen = Some((h.name.clone(), told(h))); (f.glow, f.tint) = ((BONE, 1.), WHITE) }
        dressed(p, &f, h, crowned);
    }
    p.tip = seen;
}
fn pack_words(p: &mut Canvas, run: &Run, t: f32) {
    if let Some(d) = drift(run, &run.wood.iter().collect::<Vec<_>>()) {
        // What to bring if there is something, or what to leave at home.
        let (c, (way, then)) = match (&d.soft, &d.hard) { (Some(s), _) => (GOLD, s), (_, Some(h)) => (CORAL, h), _ => (GOLD, &(Way::Kin, String::new())) };
        chain(p, 754., |p, x, y, s, a| if a > 0. { p.badge(gift_icon(d.gift), x, y, s * 0.9 * a, WHITE) }, &d.now, span(t, 0.3, 0.3), |p, x, y, s, a| if !then.is_empty() { emblem(p, *way, x, y, s, a) }, then, span(t, 1.3, 0.3));
        if c == GOLD && let Some((_, no)) = &d.hard { p.whisper(800., 806., 23., CORAL, span(t, 1.9, 0.3), no) }
    }
    spoils(p, run, t);
    p.button(800., 862., 300., 60., "Go home", Cmd::Next, true);
    if run.elder() && let Some(h) = run.heir() { p.whisper(1190., 860., 22., GOLD, span(t, 1.4, 0.3), format!("{} leads them next, an Elder", h.name)) }
}
/// What is in your sack, in one row.
fn spoils(p: &mut Canvas, run: &Run, t: f32) {
    let s = &run.spoils;
    let mut row: Vec<(String, String)> = vec![];
    if s.xp > 0 { row.push((String::new(), format!("{} XP", s.xp))) }
    if s.amber > 0 { row.push(("goods/amber".into(), s.amber.to_string())) }
    for (i, n) in s.parts.into_iter().enumerate().filter(|x| x.1 > 0) { row.push((format!("goods/part-{i}"), n.to_string())) }
    match &s.prize {
        Some(Prize::Good(x)) => row.push((crate::village::good_pic(x), x.name())),
        Some(Prize::Heart(n)) => row.push(("ui/heart".into(), format!("{n} max HP"))),
        _ => {}
    }
    for h in &s.kin { row.push(("icons/beast".into(), format!("{} is yours", h.name))) }
    // A full den sends its oldest sleeper home.
    for h in &s.freed { row.push(("goods/snare".into(), format!("{} went back to the wood", h.name))) }
    if row.is_empty() { return }
    p.glyph(Icon::ShadeTop, 800., 60., 5000., 170., INK, 0.8);
    // A long list is written smaller.
    let long: f32 = row.iter().map(|r| 92. + p.art.letters.line(0, 23., &r.1).wide).sum();
    let (k, pic) = ((1480. / long).min(1.), 46.);
    let (px, pic) = (23. * k, pic * k);
    let wide: Vec<f32> = row.iter().map(|r| pic + 12. + p.art.letters.line(0, px, &r.1).wide + 34. * k).collect();
    let mut x = 800. - (wide.iter().sum::<f32>() - 34. * k) * 0.5;
    for (i, ((what, text), w)) in row.iter().zip(wide).enumerate() {
        let a = span(t, 0.3 + 0.08 * i as f32, 0.2);
        if what.is_empty() { p.glow(x + pic * 0.5, 48., 80. * a, GOLD, 1.); p.glyph(Icon::Dot, x + pic * 0.5, 48., 20. * a, 20. * a, GOLD, 1.) } else { p.pic(what, x + pic * 0.5, 48., pic * a, pic * a, WHITE, a) }
        p.whisper_left(x + pic + 12., 48., px, BONE, a, text);
        x += w;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// However much happened, clicks alone lead through every moment, and waiting takes no longer than 12 seconds.
    #[test]
    fn everybody_has_a_place_in_the_portrait() {
        for n in 1..=14 { for lone in [0., 2.] {
            let (gap, at) = portrait(n, lone, 1400., 310.);
            assert_eq!(at.len(), n);
            for (i, a) in at.iter().enumerate() {
                assert!(a.0.abs() <= 760., "{n} {lone}: {at:?}");
                assert!(at[..i].iter().all(|b| b.1 != a.1 || (a.0 - b.0).abs() > gap * 0.99), "{n} {lone}: {at:?}");
                // Nobody stands in the Elder's place.
                assert!(lone == 0. || a.1 || a.0.abs() > gap * 0.9, "{n}: {at:?}");
            }
        } }
    }
    #[test]
    fn a_night_is_short_and_every_click_leads_on() {
        let mut dusk = Dusk { fell: true, dead: WAYS.into_iter().zip(1..).map(|(w, n)| (Hunter::new(n, Body::Boar, None), w)).collect(), ..Default::default() };
        dusk.born = dusk.dead.iter().map(|d| Birth { cub: Hunter::new(d.0.id + 9, Body::Fox, Some(d.1.gift())), mother: None, father: None, why: Some(d.clone()) }).collect();
        let old = Hunter::new(30, Body::Toad, None);
        dusk.grown = vec![(old.clone(), Hunter { age: 1, ..old.clone() })];
        let (mut t, mut clicks) = (0., 0);
        while let Some(to) = next(&dusk, t) {
            t = if to > t { to } else { t + 1. };
            clicks += 1;
            assert!(clicks < 20 && t < ALL + 2.);
        }
        assert_eq!(beats(&dusk).len(), 9);
        assert!(cues(&dusk).iter().all(|c| c.0 < ALL + 4.));
    }
}
