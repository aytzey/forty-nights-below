//! The night after a hunt, as a small play in front of the great tree: the dead fly into the hollow as lights, and out come
//! children who know how they died. Then whoever got away grows up, and in the end you see who hunts you next.
use crate::{battle::*, game::*, pages::{figure, ground_shadow, told}, paint::*, show::*, sound::{Mood, voice}};
use crate::kit::*;
use nights_rules::*;

/// One moment of the night.
pub enum Beat<'a> {
    /// You fell. Who did it, and what it became.
    Fell,
    /// Everybody who died one way, and the children in their places.
    Learn(Way, Vec<&'a Birth>, Vec<&'a Hunter>),
    /// Whoever lived, before and after.
    Grow(Vec<&'a (Hunter, Hunter)>),
    /// Everybody who hunts you next, and what you bring home.
    Pack,
}
/// Seconds a moment takes, and all of them together. A long list is told faster.
const LONG: f32 = 3.5;
const ALL: f32 = 12.;
/// When the dead fly, when the tree has them, when the children stand, when they show what they know.
const FLY: f32 = 0.55;
const IN: f32 = 1.05;
const STAND: f32 = 1.75;
const SHOW: f32 = 1.85;
/// When whoever lived turns into somebody bigger, and when all of them come a step closer.
const BLOOM: f32 = 1.2;
const CLOSER: f32 = 2.6;

pub fn beats(d: &Dusk) -> Vec<Beat<'_>> {
    let mut all: Vec<Beat> = WAYS.into_iter().filter_map(|w| {
        let born: Vec<&Birth> = d.born.iter().filter(|b| b.why.as_ref().is_some_and(|y| y.1 == w)).collect();
        (!born.is_empty()).then(|| Beat::Learn(w, born, d.dead.iter().filter(|x| x.1 == w).map(|x| &x.0).collect()))
    }).collect();
    // What happened most is told first.
    all.sort_by_key(|b| if let Beat::Learn(_, _, dead) = b { std::cmp::Reverse(dead.len()) } else { std::cmp::Reverse(0) });
    if d.fell { all.insert(0, Beat::Fell) }
    let mut grown: Vec<_> = d.grown.iter().collect();
    // Whoever changes before your eyes stands in front.
    grown.sort_by_key(|g| (!changes(g), std::cmp::Reverse(g.1.age)));
    if !grown.is_empty() { all.push(Beat::Grow(grown)) }
    all.push(Beat::Pack);
    all
}
fn changes((was, now): &(Hunter, Hunter)) -> bool { was.stage() != now.stage() || was.gift != now.gift }
fn long(moments: usize) -> f32 { (ALL / (moments.max(2) - 1) as f32).min(LONG) }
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
            Beat::Learn(w, born, _) => {
                let cry = voice(&born[0].cub, Mood::Happy);
                vec![
                    (0.16, ([("swish", 0.7, 1.), ("sars", 0.6, 1.), ("slam", 0.7, 1.), ("burn", 0.6, 1.), ("bite", 0.7, 1.), ("slime", 0.6, 1.)][*w as usize])),
                    (FLY, ("ruh", 0.6, 1. + 0.06 * i as f32)), (IN - 0.35, ("evolve", 0.7, 1. + 0.06 * i as f32)),
                    (SHOW + 0.28, [("swish", 0.6, 1.3), ("thud", 0.8, 0.8), ("stone", 0.8, 0.9), ("blaze", 0.6, 1.1), ("wing", 0.7, 0.9), ("slime", 0.7, 0.9)][*w as usize]),
                    (SHOW + 0.85, (cry.0, 0.55, cry.1)),
                ]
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
    if w == Way::Venom { return p.pic("icons/venom", x, y, s * 0.8, s * 0.8, WHITE, a) }
    let c = vec2(128. + 256. * (k % 3) as f32, 128. + 256. * (k / 3) as f32);
    p.stamp("ui/ways", Some(Rect::from_center_size(c, Vec2::splat(255.))), x, y, s, s, 0., WHITE, a);
}
/// The colour of the light that a way of dying leaves.
fn hue(w: Way) -> u32 {
    [0x7fe8d8, 0xff7a62, 0xf4b84a, 0xff8a3c, 0xc48aff, 0xa6e04c][w as usize]
}
/// Numbers as you say them.
pub fn count(n: usize) -> &'static str {
    ["None", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten", "Eleven", "Twelve"].get(n).copied().unwrap_or("All")
}
/// What happened and what the wood makes of it. Always the same words, so that you learn them.
fn cause(w: Way, dead: &[&Hunter]) -> String {
    let how = ["shot", "struck down", "slammed", "burnt", "", "poisoned"][w as usize];
    match (w, dead) {
        (Way::Kin, [one]) => format!("{} was killed by its own", one.name),
        (Way::Kin, all) => format!("{} were killed by their own", count(all.len())),
        (_, [one]) => format!("{} was {how}", one.name),
        (_, all) => format!("{} were {how}", count(all.len())),
    }
}
fn answer(g: Gift) -> &'static str {
    ["so the wood grows swift legs", "so the wood grows shells", "so the wood grows wings", "so the wood grows tusks", "so the wood grows venom", "so the wood grows fire"][g as usize]
}
/// What a pack with this trait is like, how you kill it, and the picture of that.
fn advice(g: Gift) -> (&'static str, &'static str, Way) {
    match g {
        Gift::Swift => ("are swift", "strikes up close hurt them double", Way::Strike),
        Gift::Shell => ("have shells", "their own kind hurts them double", Way::Kin),
        Gift::Wings => ("have wings", "shots hurt them double", Way::Shot),
        Gift::Tusks => ("have tusks", "fire hurts them double", Way::Fire),
        Gift::Venom => ("spit venom", "they burst, so kill them from afar", Way::Shot),
        Gift::Ember => ("carry fire", "slams hurt them double", Way::Slam),
    }
}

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
        Beat::Learn(w, ..) => {
            let shown = match w { Way::Strike => jolt(t, SHOW + 0.32), Way::Slam => jolt(t, SHOW + 0.28), _ => 0. };
            (0.7 + 1.1 * span(t, FLY, IN - FLY) * (1. - 0.75 * span(t, IN + 0.1, 0.8)), vec3(0.8, 0.88, 1.18), jolt(t, 0.18) + 0.7 * jolt(t, IN) + shown)
        }
        Beat::Grow(_) => (0.5 - 0.3 * span(t, CLOSER - 0.1, 0.3), vec3(0.6, 0.68, 1.05) * (1. - 0.5 * span(t, CLOSER - 0.1, 0.3)), 1.3 * jolt(t, CLOSER + 0.12)),
        Beat::Pack => (0.8, vec3(0.86, 0.92, 1.18), 0.),
    };
    // The fewer they are, the closer the eye goes.
    let near = |n: usize| [0.3, 0.3, 0.17, 0.08].get(n).copied().unwrap_or(0.);
    let push = match &all[i] {
        Beat::Learn(_, born, dead) => near(born.len().max(dead.len())) + 0.05 * span(t, 0., IN) - 0.03 * span(t, IN, 0.7),
        Beat::Grow(them) => near(them.len()) * 0.7 + 0.04 * span(t, 0., CLOSER) + 0.12 * span(t, CLOSER, 0.18),
        Beat::Fell => 0.12 + 0.08 * span(t, 0., LONG),
        Beat::Pack => 0.,
    };
    p.lens = (vec2(805., if matches!(all[i], Beat::Grow(_)) { 690. } else { 610. }), 1. + push);
    if !g.save.still { p.off = vec2((g.now * 91.).sin(), (g.now * 77.).cos()) * 7. * shake }
    clearing(p, g, fire, room, if matches!(all[i], Beat::Fell) { 0xff7a4c } else { 0xffc46a });
    let mut say = vec![];
    match &all[i] {
        Beat::Fell => fell(p, g, run, d, t, &mut say),
        Beat::Learn(w, born, dead) => learn(p, g, *w, born, dead, t, &mut say),
        Beat::Grow(them) => grow(p, g, them, t),
        Beat::Pack => pack(p, g, run, d, t),
    }
    // What people read keeps still.
    (p.lens.1, p.off) = (1., Vec2::ZERO);
    // Between two moments the light goes down and up again, as on a stage.
    let dip = if i > 0 { 1. - span(t, 0., 0.16) } else { 0. } + if last { 0. } else { span(t, LONG - 0.12, 0.12) };
    p.rect(800., 450., 5000., 3000., INK, 0.9 * dip);
    for (at, c, a, v) in say { p.whisper(at.x, at.y, 21., c, a, v) }
    p.glyph(Icon::ShadeBottom, 800., 800., 5000., 230., INK, 0.88);
    match &all[i] {
        Beat::Fell => fell_words(p, run, t),
        Beat::Learn(w, _, dead) => {
            let gift = w.gift();
            // The answer flies out of the hollow to the place where you read it.
            chain(p, 800., |p, x, y, s, a| emblem(p, *w, x, y, s, a), &cause(*w, dead), span(t, 0.1, 0.25),
                |p, x, y, s, a| { let k = ease((t - IN - 0.12) / 0.5); let at = HOLLOW.lerp(vec2(x, y), k); let s = s * (1.9 - 0.9 * k) * span(t, IN - 0.1, 0.25); if a >= 0. && s > 1. { p.glow(at.x, at.y, s * 2.6, GOLD, 0.5 * (1. - k)); p.badge(gift_icon(gift), at.x, at.y, s, WHITE) } },
                answer(gift), span(t, IN + 0.5, 0.25));
            p.whisper(800., 856., 22., MILK, span(t, IN + 0.7, 0.3), gift.text());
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
type Words = Vec<(Vec2, u32, f32, String)>;

// ---- its moments

/// The dead lie where they fell, go into the tree as lights, and the children step out of it.
#[expect(clippy::too_many_arguments)]
fn learn(p: &mut Canvas, g: &Game, w: Way, born: &[&Birth], dead: &[&Hunter], t: f32, say: &mut Words) {
    let (c, n) = (hue(w), born.len());
    // Whose children they are: at most two of them stand by.
    let mut near: Vec<&Hunter> = vec![];
    for m in born.iter().filter_map(|b| b.mother.as_ref()) { if near.len() < 2 && !near.iter().any(|o| o.id == m.id) { near.push(m) } }
    for (m, side) in near.into_iter().zip([-1., 1.]) {
        let mut f = stand(p, g, m, vec2(DOOR.x + side * 330., 452.), -side);
        f.fade = span(t, 0., 0.2);
        scene(&mut f, false, t, &[(-9., 0.1, Pose::Rest), (IN + 0.1, 0.16, Pose::Call), (IN + 0.7, 0.2, Pose::Rest)]);
        ground_shadow(p, f.x, f.y - 4., f.h * 0.55, f.fade);
        p.puppet(&f);
    }
    for (i, h) in dead.iter().enumerate() {
        let at = place(i, dead.len());
        let go = FLY + 0.04 * i as f32;
        let k = span(t, go - 0.28, 0.34);
        if k < 1. {
            // It turns to light before it leaves the ground.
            let mut f = stand(p, g, h, at, if i % 2 == 0 { 1. } else { -1. });
            (f.now, f.was) = (Pose::Down.frame(false), Pose::Down.frame(false));
            (f.grey, f.tint, f.flash, f.glow) = (0.7, 0xb8c4d0, (blend(c, WHITE, 0.5), k), (c, k));
            (f.fade, f.squash) = (span(t, 0., 0.12) * (1. - span(k, 0.6, 0.4)), 1. + 0.3 * k * k);
            ground_shadow(p, at.x, at.y - 4., f.h * 0.6, f.fade);
            p.puppet(&f);
            say.push((p.place(at.x, at.y + 28.), 0xc4d0d8, span(t, 0., 0.12) * (1. - k), h.name.clone()));
        }
        let from = at - vec2(0., 60.);
        let bend = vec2(at.x + (at.x - HOLLOW.x) * 0.3 + if i % 2 == 0 { 60. } else { -60. }, 330.);
        for j in 0..8 {
            let s = ((t - go - 0.018 * j as f32) / (IN - FLY + 0.02)).clamp(0., 1.).powf(1.5);
            if t < go || s >= 1. { continue }
            let q = from.lerp(bend, s).lerp(bend.lerp(HOLLOW, s), s);
            let size = (230. - 110. * s) * (1. - j as f32 * 0.1);
            p.shine("gen/glow", q, size, size, 0., c, 0.8 - 0.08 * j as f32);
            if j < 2 { p.shine("gen/glow", q, size * 0.5, size * 0.5, 0., 0xfff6e0, 1.) }
        }
    }
    // The way they died comes down on them like a seal, and goes into the tree with them.
    let (down, away) = (span(t, 0.04, 0.14), ease((t - FLY) / (IN - FLY)));
    if away < 1. {
        let at = vec2(800., 470.).lerp(HOLLOW, away);
        let hit = ((t - 0.17) / 0.3).clamp(0., 1.);
        if t > 0.17 && hit < 1. { burst(p, 2, at, 420. + 160. * hit, 1. - hit) }
        emblem(p, w, at.x, at.y, 200. * (2.2 - 1.2 * down) * (1. - 0.75 * away), down);
    }
    // The tree has understood.
    let ring = ((t - IN) / 0.55).clamp(0., 1.);
    if t > IN && ring < 1. {
        p.pic("gen/wave", DOOR.x, DOOR.y + 40. * ring, 300. + 1700. * ring, 60. + 420. * ring, blend(c, GOLD, 0.5), 0.9 * (1. - ring));
        p.shine("gen/glow", HOLLOW, 500. + 700. * ring, 420. + 500. * ring, 0., blend(c, 0xfff0c0, 0.6), 0.75 * (1. - ring));
    }
    if t < IN { return }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| place(a, n).y.total_cmp(&place(b, n).y));
    for i in order {
        let (cub, to) = (&born[i].cub, place(i, n));
        let k = ((t - IN - 0.05 * i as f32) / (STAND - IN - 0.05 * i as f32)).clamp(0., 1.);
        let face = if n == 1 || to.x < 800. { 1. } else { -1. };
        // What comes towards you is far away for long and then suddenly here.
        let near = k * k * (1.6 - 0.6 * k);
        let mut f = stand(p, g, cub, DOOR.lerp(to, near), if k < 1. { if to.x < 760. { -1. } else { 1. } } else { face });
        if k < 1. {
            walk(&mut f, Some(cub.body), 4. * k);
            (f.flash, f.glow) = ((0xffe6b0, 0.95 * (1. - span(k, 0.35, 0.5))), (GOLD, 1.));
            f.fade = span(k, 0., 0.12);
            ground_shadow(p, f.x, f.y - 4., f.h * 0.55, f.fade);
            p.puppet(&f);
        } else {
            f.squash = thump(t - STAND, 0.12);
            f.glow = (GOLD, 0.6 * (1. - span(t, SHOW, 0.8)));
            prove(p, w.gift(), f, t - SHOW - 0.06 * i as f32, face);
        }
        say.push((p.place(to.x, to.y + 28.), BONE, span(t, STAND, 0.2), cub.name.clone()));
    }
}
/// One of the large painted blows.
fn burst(p: &mut Canvas, i: usize, at: Vec2, w: f32, a: f32) {
    let corner = vec2((i % 3) as f32, (i / 3) as f32) * 512.;
    p.stamp("ui/fx-big", Some(Rect::from_corners(corner + 2., corner + 510.)), at.x, at.y, w, w, 0., WHITE, a);
}
/// Somebody shows what it was born with, `t` seconds after it has found its place. `side` is where it looks.
pub fn prove(p: &mut Canvas, gift: Gift, mut f: Puppet, t: f32, side: f32) {
    let (at, k) = (vec2(f.x, f.y), f.h / 320.);
    let calls = |f: &mut Puppet, from: f32| scene(f, false, t, &[(-9., 0.1, Pose::Rest), (from, 0.14, Pose::Call), (from + 0.45, 0.2, Pose::Rest)]);
    let over = |from: f32, len: f32| ((t - from) / len).clamp(0., 1.);
    let shadow = |p: &mut Canvas, x: f32, a: f32| ground_shadow(p, x, at.y - 4., f.h * 0.55 * a, a);
    match gift {
        Gift::Swift => {
            // There, back and here again before you have seen it go.
            let dash = |t: f32| (ease(t / 0.16) - 1.7 * ease((t - 0.24) / 0.2) + 0.7 * ease((t - 0.54) / 0.14)) * 280. * k * side;
            let (now, fast) = (dash(t), (dash(t + 0.008) - dash(t - 0.008)) / 0.016);
            for (when, from) in [(0., 0.), (0.24, dash(0.2)), (0.54, dash(0.5))] {
                let q = over(when, 0.4);
                if t > when && q < 1. { p.piece(fx::DUST, at.x + from, at.y - 18. * k, (90. + 90. * q) * k, (56. + 40. * q) * k, 0., WHITE, 0.9 * (1. - q)) }
            }
            shadow(p, at.x + now, 1.);
            calls(&mut f, 0.85);
            if fast.abs() > 200. {
                f.face = fast.signum();
                (f.now, f.was, f.mix) = (Pose::Push.frame(false), Pose::Push.frame(false), 1.);
                (f.lean, f.squash) = (0.1 * f.face, 0.94);
                for j in (1..5).rev() { p.puppet(&Puppet { x: at.x + dash(t - 0.022 * j as f32), fade: 0.42 - 0.08 * j as f32, flash: (0xbfeaff, 0.6), glow: (WHITE, 0.), ..f.clone() }) }
            }
            f.x += now;
            p.puppet(&f);
        }
        Gift::Shell => {
            // A rock falls on it. The rock breaks off, and it does not even look up.
            const HIT: f32 = 0.28;
            let back = at - vec2(0., 175. * k);
            f.squash *= thump(t - HIT, 0.3);
            shadow(p, at.x, 1.);
            calls(&mut f, 0.95);
            p.puppet(&f);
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
            shadow(p, at.x, 1. - 0.45 * up);
            let dust = over(0.05, 0.5);
            if t > 0.05 && dust < 1. { for s in [-1., 1.] { p.piece(fx::DUST, at.x + s * (60. + 130. * dust) * k, at.y - 14. * k, (80. + 60. * dust) * k, 52. * k, 0., WHITE, 0.8 * (1. - dust)) } }
            // Every beat of the wings lifts it a little.
            let beat = (t * 13.).sin();
            f.y -= 130. * k * up;
            f.lean = -0.08 * side * (1. - ease((t - 0.3) / 0.4)) * up;
            f.squash = 1. + 0.05 * beat * up;
            f.drag = vec2(0., 34. * beat) * up;
            scene(&mut f, false, t, &[(-9., 0.1, Pose::Rest), (0., 0.1, Pose::Tuck), (0.12, 0.12, Pose::Push), (0.6, 0.2, Pose::Call), (1.1, 0.2, Pose::Tuck)]);
            p.puppet(&f);
        }
        Gift::Tusks => {
            // It stamps twice, and the ground remembers.
            let foot = at + vec2(96. * side, -6.) * k;
            let first = over(0.32, 0.4);
            if t > 0.32 { p.piece(fx::CRACK, foot.x, foot.y, 200. * k, 78. * k, 0., WHITE, 1. - span(t, 1.2, 0.3)) }
            let push = ease((t - 0.2) / 0.12) * (1. - ease((t - 0.62) / 0.25));
            f.x += 44. * k * push * side - 16. * k * side * span(t, 0., 0.2) * (1. - push);
            f.squash = thump(t - 0.32, 0.2);
            shadow(p, f.x, 1.);
            scene(&mut f, false, t, &[(-9., 0.1, Pose::Rest), (0., 0.16, Pose::Wind), (0.27, 0.05, Pose::Hit), (0.75, 0.2, Pose::Rest), (0.95, 0.14, Pose::Call)]);
            p.puppet(&f);
            if t > 0.32 && first < 1. { burst(p, 5, foot - vec2(0., 34. * k), (230. + 90. * first) * k, 1. - first * first) }
        }
        Gift::Venom => {
            let mouth = at + vec2(110. * side, -150.) * k;
            shadow(p, at.x, 1.);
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
            p.puppet(&f);
        }
        Gift::Ember => {
            let up = ease((t - 0.05) / 0.25) * (1. - 0.25 * span(t, 0.9, 0.5));
            shadow(p, at.x, 1.);
            p.shine("gen/glow", at - vec2(0., 70. * k), 460. * k * up, 400. * k * up, 0., 0xff8a3c, 0.5);
            let flame = |p: &mut Canvas, x: f32, y: f32, h: f32, n: f32| if h > 1. { p.puppet(&Puppet { sheet: "props/flame".into(), x, y, h, sway: (t * 9. + n).sin() * 0.16, squash: 1. + 0.12 * (t * 21. + n * 2.).sin(), ..default() }) };
            flame(p, at.x, at.y - 16. * k, 120. * k * up, side);
            scene(&mut f, false, t, &[(-9., 0.1, Pose::Rest), (0., 0.14, Pose::Tuck), (0.2, 0.12, Pose::Call), (0.95, 0.2, Pose::Rest)]);
            f.glow = (0xff9a3c, up);
            p.puppet(&f);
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
        p.puppet(&f);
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
    if let Some((was, now)) = run.killer.as_ref().and_then(|k| d.grown.iter().find(|x| x.0.id == k.id)) {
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
        say.push((p.place(at.x, at.y + 30.), CORAL, f.fade, format!("{}, {}", now.name, title(if bloom > 0. { now } else { was }).to_lowercase())));
    }
    let you = vec2(560., 706.);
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
pub fn most(pack: &[Hunter]) -> Option<(Gift, usize)> {
    // Among equals the one they have learned counts more than the one they always had.
    let of = |g: Gift| (pack.iter().filter(|h| h.has(g)).count(), pack.iter().filter(|h| h.gift == Some(g) || h.second == Some(g)).count());
    GIFTS.into_iter().max_by_key(|&g| (of(g), std::cmp::Reverse(g))).map(|g| (g, of(g).0)).filter(|m| m.1 > 0)
}
/// What the night comes to: everybody who hunts you next, large enough to see.
fn pack(p: &mut Canvas, g: &Game, run: &Run, d: &Dusk, t: f32) {
    let mut all: Vec<&Hunter> = run.wood.iter().collect();
    all.sort_by_key(|h| (std::cmp::Reverse(h.age), h.id));
    let n = all.len();
    let rear = if n > 6 { n / 2 } else { 0 };
    let gap = (1280. / (n - rear).max(1) as f32).min(270.);
    let top = most(&run.wood).map(|m| m.0);
    let heir = run.heir().filter(|_| run.elder()).map(|h| h.id);
    // The next Elder stands in the middle of the front, before everybody.
    if let Some(i) = all.iter().position(|h| heir == Some(h.id)) { let h = all.remove(i); all.insert(rear + (n - rear) / 2, h) }
    let mut order: Vec<(usize, &Hunter)> = all.into_iter().enumerate().collect();
    order.sort_by_key(|(_, h)| heir == Some(h.id));
    let mut seen = None;
    for (i, h) in order {
        // The old ones stand behind the young ones, each in a gap.
        let (row, k, y) = if i < rear { (rear, i, 500.) } else { (n - rear, i - rear, 668.) };
        let shift = if rear > 0 && n % 2 == 0 { gap * if i < rear { 0.25 } else { -0.25 } } else { 0. };
        let at = vec2(800. + (k as f32 - (row - 1) as f32 * 0.5) * gap + shift, y + (k % 2) as f32 * 16.);
        // Whoever has come over the ridge comes last.
        let new = d.born.iter().any(|b| b.cub.id == h.id && b.why.is_none());
        let come = if new { span(t, 0.7, 0.9) } else { span(t, 0.04 * i as f32, 0.3) };
        let mut f = stand(p, g, h, at, if at.x < 800. { 1. } else { -1. });
        if new && come < 1. { f.x += (1750. - at.x) * (1. - come); f.face = -1.; walk(&mut f, Some(h.body), 5. * come) } else { f.fade = come }
        let knows = top.is_some_and(|g| h.has(g));
        let shown = 1.1 + 0.05 * i as f32;
        if knows && t > shown {
            scene(&mut f, false, t - shown, &[(-9., 0.1, Pose::Rest), (0., 0.14, Pose::Call), (0.5, 0.2, Pose::Rest)]);
            f.glow = (GOLD, 0.35 + 0.65 * (1. - span(t, shown + 0.3, 0.8)));
        }
        ground_shadow(p, f.x, f.y - 4., f.h * 0.5, f.fade);
        let crowned = heir == Some(h.id);
        if crowned { (f.h, f.glow) = (f.h * 1.18, (GOLD, 0.8)) }
        if p.inside(at.x, at.y - f.h * 0.36, gap * 0.8, f.h * 0.72) { seen = Some((h.name.clone(), told(h))); f.glow = (BONE, 1.) }
        p.puppet(&f);
        if crowned {
            // The next Elder. Everybody else makes room.
            let y = f.y - f.h * 0.8 + 5. * (g.now * 2.).sin();
            p.glow(f.x, y, 170., GOLD, 0.5 * come);
            p.pic("props/crown", f.x, y, 96., 64., WHITE, come);
        }
    }
    p.tip = seen;
}
fn pack_words(p: &mut Canvas, run: &Run, t: f32) {
    if let Some((g, n)) = most(&run.wood) {
        let (are, cure, by) = advice(g);
        let all = count(run.wood.len()).to_lowercase();
        let who = match n { n if n == run.wood.len() => format!("All {all}"), n if n * 2 > run.wood.len() => format!("Most of the {all}"), n => format!("{} of the {all}", count(n)) };
        let are = if n == 1 { ["is swift", "has a shell", "has wings", "has tusks", "spits venom", "carries fire"][g as usize] } else { are };
        chain(p, 766., |p, x, y, s, a| if a > 0. { p.badge(gift_icon(g), x, y, s * 0.9 * a, WHITE) }, &format!("{who} {are}"), span(t, 0.3, 0.3), |p, x, y, s, a| emblem(p, by, x, y, s, a), cure, span(t, 1.1, 0.3));
    }
    spoils(p, run, t);
    p.button(800., 850., 300., 66., "Go home", Cmd::Next, true);
    if run.elder() && let Some(h) = run.heir() { p.whisper(1160., 850., 22., GOLD, span(t, 1.4, 0.3), format!("{} leads them next, an Elder", h.name)) }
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
    if row.is_empty() { return }
    p.glyph(Icon::ShadeTop, 800., 60., 5000., 170., INK, 0.8);
    const PIC: f32 = 46.;
    let wide: Vec<f32> = row.iter().map(|r| PIC + 12. + p.art.letters.line(0, 23., &r.1).wide + 34.).collect();
    let mut x = 800. - (wide.iter().sum::<f32>() - 34.) * 0.5;
    for (i, ((pic, text), w)) in row.iter().zip(wide).enumerate() {
        let a = span(t, 0.3 + 0.08 * i as f32, 0.2);
        if pic.is_empty() { p.glow(x + PIC * 0.5, 48., 80. * a, GOLD, 1.); p.glyph(Icon::Dot, x + PIC * 0.5, 48., 20. * a, 20. * a, GOLD, 1.) } else { p.pic(pic, x + PIC * 0.5, 48., PIC * a, PIC * a, WHITE, a) }
        p.whisper_left(x + PIC + 12., 48., 23., BONE, a, text);
        x += w;
    }
}
/// Everybody of a pack side by side, each with what it can do under its feet.
pub fn crowd(p: &mut Canvas, g: &Game, pack: &[Hunter], mid: Vec2, wide: f32, k: f32, t: f32) {
    let mut all: Vec<&Hunter> = pack.iter().collect();
    all.sort_by_key(|h| (h.age, h.id));
    let n = all.len();
    let gap = (190. * k).min(wide / n.max(1) as f32);
    for (i, h) in all.into_iter().enumerate() {
        let (x, y) = (mid.x + (i as f32 - (n - 1) as f32 * 0.5) * gap, mid.y + (i % 2) as f32 * 14. * k);
        let a = span(t, 0.05 * i as f32, 0.35);
        let (sheet, size) = wear(h, p.art);
        ground_shadow(p, x, y, size * k * 0.62, a);
        let mut f = figure(sheet, x + (1. - a) * 70., y + 6. * k, size * k, -1., g.now);
        f.fade = a;
        if a < 1. { walk(&mut f, Some(h.body), 0.99 * a) }
        if h.felled { f.glow = (CORAL, 0.8) }
        let over = p.inside(x, y - size * k * 0.4, gap * 0.9, size * k + 60.);
        if over { f.glow = (GOLD, 0.8) }
        p.puppet(&f);
        let gifts: Vec<Gift> = h.gifts().skip(1).collect();
        for (j, &q) in gifts.iter().enumerate() { p.badge(gift_icon(q), x + (j as f32 - (gifts.len() - 1) as f32 * 0.5) * 30., y + 32., 28. * a, WHITE) }
        if over { p.tip = Some((h.name.clone(), told(h))) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// However much happened, clicks alone lead through every moment, and waiting takes no longer than 12 seconds.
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
