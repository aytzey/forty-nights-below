//! The board, the figures on it and the few things you need to know.
use crate::{game::*, paint::*, show::{*, fx::*}};
use crate::kit::*;
use nights_rules::*;
mod air;
use air::*;
mod hud;
pub use hud::{END, bar};
use hud::*;
pub mod scene;
mod worn;
pub use worn::dressed;

/// Where a hunt takes place. Every land has three places, and no two look alike.
pub struct Place {
    pub plate: &'static str,
    /// The land whose stones, pools and thorns lie here. The valley of fire is in the grotto, but nothing green grows there.
    pub land: &'static str,
    /// What drifts through its air.
    air: u32,
    /// What its light does to paint, and the sun or moon in it.
    room: Vec3,
    beam: Vec3,
    /// The lines of the board: dark on light ground, pale on dark ground.
    line: (u32, f32),
    /// Where the scenery ends and the ground begins, on the page.
    edge: f32,
}
pub fn place(b: &Board) -> Place {
    let of = |plate, land, air, room, beam, line, edge| Place { plate, land, air, room, beam, line, edge };
    const GOLDEN: Vec3 = vec3(2.1, 1.25, 0.42);
    const MOON: Vec3 = vec3(0.8, 1.2, 1.7);
    let (dark, pale) = ((0x0b1a20, 0.5), (0xe6dcc4, 0.2));
    match (if b.goal == Goal::Hart { 4 } else { b.place }, b.view % 3) {
        (0, 0) => of("kit/hollow-plate", "hollow", 0xe0a03c, vec3(1.16, 1.16, 1.1), GOLDEN, dark, 396.),
        (0, 1) => of("kit/hollow-plate2", "hollow", 0xe0a03c, vec3(1.2, 1.26, 1.28), MOON, pale, 304.),
        (0, _) => of("kit/hollow-plate3", "hollow", 0xe0a03c, vec3(1.1, 1.08, 1.1), GOLDEN, dark, 304.),
        (1, 0) => of("kit/grotto-plate", "grotto", 0x8fe8d4, vec3(1.2, 1.26, 1.26), vec3(0.5, 1.5, 1.6), pale, 304.),
        (1, 1) => of("kit/grotto-plate2", "grotto", 0xffe0a0, vec3(1.12, 1.12, 1.1), GOLDEN, dark, 372.),
        (1, _) => of("kit/grotto-plate3", "brink", 0xff9040, vec3(1.36, 1.2, 1.16), vec3(2.2, 0.8, 0.3), pale, 298.),
        (2, 0) => of("kit/frost-plate", "frost", 0xe8efff, vec3(1.12, 1.14, 1.16), MOON, dark, 340.),
        (2, 1) => of("kit/frost-plate2", "frost", 0xffeef0, vec3(1.08, 1.06, 1.1), vec3(2., 1.2, 1.1), dark, 300.),
        (2, _) => of("kit/frost-plate3", "frost", 0xe8efff, vec3(1.08, 1.1, 1.12), vec3(0.9, 1.4, 1.7), dark, 296.),
        (3, 0) => of("kit/brink-plate", "brink", 0xffb08a, vec3(1.16, 1.12, 1.14), vec3(2.1, 1., 0.8), dark, 312.),
        (3, 1) => of("kit/brink-plate2", "brink", 0xb9a4ff, vec3(1.24, 1.22, 1.24), vec3(1.2, 0.9, 2.), pale, 372.),
        (3, _) => of("kit/brink-plate3", "brink", 0xb9a4ff, vec3(1.22, 1.22, 1.24), MOON, pale, 314.),
        _ => of("kit/heart-plate", "heart", 0xffc46a, vec3(1.2, 1.18, 1.16), GOLDEN, pale, 306.),
    }
}
/// How far things bend at `x`: a breeze, and every dozen seconds a gust that runs across the board.
pub fn wind(x: f32, t: f32) -> f32 {
    let gust = ((t * 0.52 - x * 0.0032).sin() * 0.5 + 0.5).powi(4);
    (t * 1.9 - x * 0.011).sin() * (0.022 + 0.05 * gust) + 0.06 * gust
}
/// A steady random number for one hex.
fn salt(h: Hex, n: u64) -> usize {
    Dice(h.idx() as u64 * 977 + n).draw() as usize >> 8
}
/// How high the head is, as a part of the cell.
pub fn crown(h: Option<&Hunter>) -> f32 {
    h.map_or(0.9, |h| [0.66, 0.74, 0.84, 0.76, 0.68, 0.62, 0.92][h.body as usize])
}
/// Of a shot that follows somebody only the end counts: whoever stands on the way there.
fn struck(f: &Fight, id: u32, hexes: Vec<Hex>) -> Vec<Hex> {
    if f.unit(id).is_some_and(|u| u.blow.is_some_and(|b| b.aim.is_some())) { hexes.last().copied().into_iter().collect() } else { hexes }
}
pub fn skill_icon(s: Skill) -> &'static str {
    ["shoot", "tumble", "hammer", "heave", "moonfire", "switch", "pounce", "quake", "dust", "charge", "tongue", "blaze"][s as usize]
}
pub fn gift_icon(g: Gift) -> &'static str {
    ["swift", "shell", "wings", "tusks", "venom", "ember"][g as usize]
}
pub fn relic_icon(r: Relic) -> &'static str {
    ["acorn", "thread", "mirror", "horn", "dial"][r as usize]
}
pub fn title(h: &Hunter) -> String {
    if h.body == Body::Hart { return "The White Hart".into() }
    format!("{} {}", ["Young", "Grown", "Old"][h.stage()], h.body.name().to_lowercase())
}

/// Below this the page belongs to your skills.
const FLOOR: f32 = 796.;
/// Where you could go. Deep, because the ground is light.
const DEEP: u32 = 0x0e979d;
/// How big a hunter is painted. The leader towers over the rest.
fn tall(a: &Actor, art: &Art) -> f32 {
    a.hunter.as_ref().map_or(0., |h| wear(h, art).1) * if a.hunter.as_ref().is_some_and(|h| h.body == Body::Hart) { 1. } else if a.crowned { 1.12 } else { 0.94 }
}
fn puppet(a: &Actor, g: &Game, art: &Art) -> Puppet {
    let (sheet, h) = match &a.hunter {
        Some(h) => (wear(h, art).0, tall(a, art)),
        None => (hero_sheet(g.fight().unwrap().hero.class), 222.),
    };
    let phase = a.id() as f32 * 1.7;
    let t = g.now;
    let alive = !a.down() && !a.dazed;
    let flying = a.hunter.as_ref().is_some_and(|h| h.body == Body::Moth) && !a.down();
    let float = if flying { 12. + (t * 2.6 + phase).sin() * 5. } else { 0. };
    let (burn, fade) = match a.gone {
        Some((true, k)) => (k / 0.8, 1.),
        Some((false, k)) => (0., 1. - span(k, 0.35, 0.4)),
        None => (0., 1.),
    };
    // The one that is hit trembles while the picture holds still.
    let shiver = if a.sting > 0.85 && a.speed.length() < 900. { (t * 190.).sin() * 3.5 } else { 0. };
    let run = (a.speed.x.abs() / 9000.).min(0.13);
    // Whoever is about to strike is wound up: it breathes fast and leans in.
    let tense = alive && a.winding && !a.hero();
    let weak = alive && !a.hero() && a.hp * 10 <= a.max_hp * 3;
    Puppet {
        sheet, h, burn, fade, now: a.pose.frame(a.hero()), was: a.was.frame(a.hero()), mix: a.mix,
        x: a.at.x + a.lunge.x + shiver, y: a.at.y + 24. + a.lunge.y - a.lift - float, face: a.face.signum() * a.face.abs().max(0.6), squash: a.squash() * (1. - run) * if weak { 0.94 } else { 1. },
        lean: a.lunge.x * 0.0022 + if tense { 0.035 * a.face } else { 0. } + if a.dazed { (t * 5. + phase).sin() * 0.05 } else { 0. },
        sway: if alive { ((t * 1.7 + phase).sin() * 0.022 + wind(a.at.x, t)) * -a.face.signum() } else { 0. },
        tint: blend(WHITE, 0xff8a70, a.sting * 0.55),
        breath: if tense { (t * 6.5 + phase).sin() * 0.026 } else if alive { (t * if weak { 1.5 } else { 2.3 } + phase).sin() * 0.034 } else { 0.008 * (t * 1.4).sin() },
        flash: (a.flash_col, a.flash * 0.75),
        grey: if a.dazed { 0.55 } else { 0. },
        t: 1. + t * if a.dazed { 0.4 } else { 1. } + phase, look: a.nod, drag: a.drag.0, feet: a.feet,
        ..default()
    }
}
fn shadow(p: &mut Canvas, a: &Actor, fig: &Puppet, wide: f32) {
    let k = 1. - (a.lift / 200.).min(0.5);
    let fade = a.gone.map_or(1., |g| 1. - (g.1 / 0.5).min(1.));
    p.pic("gen/glow", a.at.x + a.lunge.x * 0.6, a.at.y + 21., wide * 1.9 * k, wide * 0.62 * k, 0x030608, 0.62 * fade);
    // Every foot presses its own dark spot into the ground, so that nobody hovers.
    let feet = match &a.hunter { None => 2, Some(h) if h.body != Body::Moth => 4, _ => return };
    for q in p.joints(fig, [9, 11, 13, 15]).into_iter().flat_map(|all| all.into_iter().take(feet)) {
        let up = ((fig.y - a.lunge.y - q.y) / (fig.h * 0.2)).clamp(0., 1.);
        p.pic("gen/glow", q.x, q.y + fig.h * 0.035, fig.h * 0.3, fig.h * 0.085, 0x030608, (1. - up * up) * fade);
    }
}

pub fn draw(p: &mut Canvas, g: &Game, f: &Fight) {
    let Some(s) = &g.show else { return };
    // While the night plays, the ground is still the one before it.
    let late = (s.stage.tiles != f.board.tiles).then(|| { let mut o = f.clone(); o.board.tiles.clone_from(&s.stage.tiles); o });
    let f = late.as_ref().unwrap_or(f);
    let here = place(&f.board);
    let ground = here.land;
    let idle = g.idle() && g.menu.is_none();
    let play = idle;
    let shake = if g.save.still { 0. } else { s.shake * s.shake * 9. };
    p.off = s.cam + vec2((g.now * 91.).sin(), (g.now * 77.).cos()) * shake;
    p.lens = (far(s.eye).0, s.zoom);

    // The night comes on turn by turn.
    let dark = (s.turn as f32 - 1. + s.since.min(1.)).max(0.) / f.night as f32;
    // Windows that are wider or taller see the same painting go on in the dark.
    p.backdrop(here.plate, 0., 0x3a4048);
    p.ground(here.plate);
    p.lie = Lie::Ground;
    let mouse = near(p.mouse);
    // The White Hart brings its own light.
    let hart = s.units.iter().find(|a| shines(a));
    if let Some(a) = hart { halo(p, a, g.now) }

    // ---- the ground
    let aim = g.aim.filter(|_| play);
    // A painted body counts as the hunter itself, the front one first.
    let mut bodies: Vec<&Actor> = s.units.iter().filter(|a| a.gone.is_none() && !a.down()).collect();
    bodies.sort_by(|a, b| b.at.y.total_cmp(&a.at.y));
    let on = |a: &&Actor| {
        let (at, k) = far(a.at);
        let (h, d) = (tall(a, p.art) * crown(a.hunter.as_ref()), (p.mouse - at) / k);
        d.x.abs() < if a.crowned { 56. } else { 34. } && (24. - h * 0.88..24.).contains(&d.y)
    };
    let body = bodies.into_iter().find(on).map(|a| a.hex);
    let over = body.or_else(|| hex_at(mouse)).filter(|_| play && (120. ..FLOOR).contains(&p.mouse.y));
    let reach = if play && aim.is_none() { f.reach() } else { vec![] };
    let targets = aim.map(|i| spots(f, i)).unwrap_or_default();
    let reached = aim.map_or(0, |i| if i >= TOOL { THROW } else { f.skills().get(i).map_or(0, |k| k.range()) });
    let quake = f.skills().into_iter().find(|k| k.skill == Skill::Quake).map_or(0, |k| k.range());
    let foes = if play && aim.is_none() && f.ready(0) { f.targets(0) } else { vec![] };
    let pulse = (g.now * 4.).sin() * 0.5 + 0.5;
    // With the cursor on an action the board already shows what comes of it.
    let plan = g.plan.as_ref().filter(|_| play);
    let then = plan.map_or(f, |p| &p.after);
    let omen = plan.map_or(&g.omen, |p| &p.omen);
    // Resting on "End turn" shows where everybody will stand and strike next.
    let peek = if play { span(g.peek, REST_ON, 0.2) } else { 0. };
    let next = omen.after.as_deref().filter(|a| peek > 0. && a.over.is_none());
    let peek = if next.is_some() { peek } else { 0. };
    let marked = |f: &Fight| f.units.iter().filter(|u| u.blow.is_some()).map(|u| (u.id(), struck(f, u.id(), f.marks(u)), 1.)).collect();
    let marks: Vec<(u32, Vec<Hex>, f32)> = match (next, plan) {
        (Some(n), _) => marked(n),
        (_, Some(_)) => marked(then),
        _ => s.marks.iter().filter(|m| m.2 > 0.).map(|m| (m.0, struck(f, m.0, m.1.clone()), m.2)).collect(),
    };
    let reach = if next.is_some() { vec![] } else { reach };
    let looked = over.and_then(|h| f.unit_at(h)).map(Unit::id).filter(|id| marks.iter().any(|m| m.0 == *id));
    let shaken = plan.is_some_and(|p| matches!(p.act, Act::Use(i, _) if f.skills()[i].skill == Skill::Quake));
    // Until the title has gone the board keeps quiet.
    let intro = s.over.is_none() && s.turn == 1 && s.since < 3. && g.t < TITLE;
    // Nor does it speak when all is over.
    let quiet = intro || s.over.is_some();
    let light = ground_layer(p, g, f, s, &here, dark.min(1.));
    let red: Vec<Hex> = marks.iter().filter(|m| side(then, m.0) == CORAL).flat_map(|m| m.1.iter().copied()).collect();
    if !quiet { borders(p, &reach.iter().map(|r| r.0).collect::<Vec<_>>(), &red, looked.and_then(|id| marks.iter().find(|m| m.0 == id)).map(|m| &m.1[..])) }
    scene::ground(p, g, f, s);
    if s.dusk < 0.5 && next.is_none() { f.tracks.iter().for_each(|&h| tracks(p, h, g.now)) }
    for h in Hex::all() {
        let c = spot(h);
        let hex = |p: &mut Canvas, name: &str, k: f32, col: u32, a: f32| p.pic(name, c.x, c.y, HEX.x * k, HEX.y * k, col, a);
        if f.board.tile(h) == Tile::Rock {
            continue;
        }
        if h.dist(f.at) <= reached && !targets.contains(&h) {
            hex(p, "gen/hex", 0.97, DEEP, 0.07);
        }
        if targets.contains(&h) {
            hex(p, "gen/hex", 1., 0xf0a818, 0.34 + 0.12 * pulse);
        }
        if shaken && (1..=quake).contains(&h.dist(f.at)) {
            hex(p, "gen/ring", 0.97, GOLD, 0.8);
        }
        // Where your own beasts strike.
        if marks.iter().any(|m| m.1.contains(&h) && side(then, m.0) == TEAL) {
            hex(p, "gen/hex", 0.97, GOLD, 0.14);
            p.glyph(Icon::Claw, c.x, c.y, 46., 38., GOLD, 0.9);
        }
        if s.spouts.contains(&h) {
            let k = (g.now * 0.9 + salt(h, 2) as f32 * 0.13).fract();
            hex(p, "gen/ring", 0.4 + 0.5 * k, 0x8fe0ff, 0.8 * (1. - k));
        }
        if s.flames.contains(&h) {
            let flick = 1. + 0.05 * (g.now * 9. + salt(h, 1) as f32).sin();
            p.glow(c.x, c.y, 190., 0xff8a3c, 0.3);
            p.lie = Lie::Foot(c);
            p.puppet(&Puppet { sheet: "props/flame".into(), x: c.x, y: c.y + 17., h: 50. * flick, sway: (g.now * 7. + salt(h, 4) as f32).sin() * 0.16, ..default() });
            p.embers(c, 4, g.now);
            p.lie = Lie::Ground;
        }
    }
    outline(p, &targets, 0xf0a818, 1.);
    if let Some(h) = over
        && f.board.tile(h) != Tile::Rock
    {
        let c = spot(h);
        let can = reach.iter().any(|r| r.0 == h) || targets.contains(&h) || foes.contains(&h);
        p.pic("gen/ring", c.x, c.y, HEX.x, HEX.y, if can { GOLD } else { INK }, if can { 1. } else { 0.45 });
        if f.unit_at(h).is_some() {
        } else if aim.is_none() && reach.iter().any(|r| r.0 == h) {
            let path = f.route(h).unwrap().1;
            for w in path.windows(2) {
                let (a, b) = (spot(w[0]), spot(w[1]));
                for k in [0.35, 0.7, 1.] {
                    let d = a.lerp(b, k);
                    p.glyph(Icon::Dot, d.x, d.y + 1., 17., 13., INK, 0.8);
                    p.glyph(Icon::Dot, d.x, d.y, 13., 10., GOLD, 1.);
                }
            }
        }
    }

    for x in s.puffs.iter().filter(|x| x.under) {
        puff(p, x);
    }

    // ---- everything that stands, back to front
    let mut stands: Vec<(f32, Stand)> = vec![];
    for h in Hex::all().filter(|&h| f.board.tile(h) == Tile::Rock) {
        stands.push((spot(h).y, Stand::Block(h)));
    }
    for h in Hex::all().filter(|&h| f.board.tile(h) == Tile::Thorn) {
        stands.extend([(spot(h).y - 4., Stand::Bush(h, 0)), (spot(h).y + 6., Stand::Bush(h, 1))]);
    }
    stands.extend(f.board.sites.iter().enumerate().map(|(i, &h)| (spot(h).y - 1., Stand::Site(i))));
    if let Some(q) = &s.stage.play {
        match q.scene {
            Scene::Sleeper => stands.push((spot(q.hexes[0]).y - 1., Stand::Old(q.hexes[0]))),
            _ => {}
        }
    }
    stands.extend(scene::stags(s).into_iter().map(|(at, now, face)| (at.y, Stand::Stag(at, now, face))));
    stands.extend(s.units.iter().map(|u| (u.at.y, Stand::Actor(u))));
    stands.push((s.hero.at.y + 0.5, Stand::Actor(&s.hero)));
    stands.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut covered = false;
    // A gust runs over trees and thorns from the left; stones do not care.
    let sway = |kind: &str, at: Vec2| if !kind.starts_with('t') { 0. } else {
        let t = g.now - at.x * 0.0025;
        ((t * 1.3 + at.y * 0.01).sin() * 0.012 + (t * 2.9).sin() * 0.006) * (0.6 + 0.4 * (t * 0.37).sin())
    };
    for (_, x) in stands {
        p.lie = Lie::Foot(match x {
            Stand::Block(h) | Stand::Bush(h, _) | Stand::Old(h) => spot(h),
            Stand::Site(i) => spot(f.board.sites[i]),
            Stand::Actor(a) => a.at,
            Stand::Stag(at, ..) => at,
        });
        match x {
            Stand::Block(h) => {
                let (c, k) = (spot(h), salt(h, 3));
                let (kind, w, tall) = block(ground, k);
                // A body has just been thrown against it.
                let hit = if s.jolt.0.distance(c) < 60. { (-s.jolt.2 * 9.).exp() * (s.jolt.2 * 45.).cos() } else { 0. };
                let up = s.stage.grown(h);
                let q = c + s.jolt.1 * 10. * hit + vec2(0., (1. - up) * 60.);
                p.lit(&format!("kit/{ground}-{kind}"), q.x, q.y + 40. - w * tall * 0.5, w, w * tall, k / 7 % 2 == 0 && kind != "stone", light.at(c, 0.62) * up, light.lamp(c), sway(kind, c));
            }
            Stand::Bush(h, n) => {
                let (c, k) = (spot(h), salt(h, 11 + n as u64));
                let (kind, w, tall, y) = [(["thorn1", "thorn2"][k % 2], 168., [0.62, 0.55][k % 2], 27.), ("thorn3", 156., 0.43, 49.)][n];
                p.lit(&format!("kit/{ground}-{kind}"), c.x + (k / 5 % 14) as f32 - 7., c.y + y - w * tall * 0.5, w, w * tall, k / 3 % 2 == 0, light.at(c, 0.62), light.lamp(c), sway(kind, c));
            }
            Stand::Old(h) => scene::old(p, g, s, h, &light),
            Stand::Stag(at, now, face) => scene::stag(p, g, at, now, face, &light),
            Stand::Site(i) => site(p, g, f, s, i, pulse),
            Stand::Actor(a) => {
                if a.crowned && a.gone.is_none() && !shines(a) {
                    p.glow(a.at.x, a.at.y, 260., GOLD, 0.4);
                }
                let mut fig = puppet(a, g, p.art);
                (fig.light, fig.lamp) = (light.at(a.at, 0.95), light.lamp(a.at));
                shadow(p, a, &fig, fig.h * if a.hero() { 0.5 } else { 0.68 });
                if a.hero() && s.block > 0 {
                    p.shine("gen/wave", vec2(a.at.x, a.at.y - 54. - a.lift), 158., 212., 0., TEAL, 0.6 * (0.55 + 0.2 * pulse));
                    p.glow(a.at.x, a.at.y - 34. - a.lift, 190., TEAL, 0.22);
                }
                let Some(h) = a.hunter.as_ref() else { p.puppet(&fig); continue };
                if a.gone.is_none() {
                    // You stay in sight behind the big ones.
                    let (you, top) = (s.hero.at, fig.y - fig.h * crown(Some(h)));
                    covered |= a.at.y > you.y + 10. && top < you.y - 40. && (a.at.x - you.x).abs() < 95.;
                    // Only yours and the one under the cursor have an outline.
                    if a.friend { fig.glow = (TEAL, 0.8) }
                    if shines(a) { fig.glow = (0xffd873, 1.) }
                    if over == Some(a.hex) && !a.down() { fig.glow = (if a.friend { TEAL } else if targets.contains(&a.hex) || foes.contains(&a.hex) { GOLD } else { BONE }, 1.) }
                }
                dressed(p, &fig, h, a.crowned && a.gone.is_none());
            }
        }
    }
    // You shine through whoever stands before you.
    if covered {
        let you = puppet(&s.hero, g, p.art);
        p.lie = Lie::Foot(s.hero.at);
        p.puppet(&Puppet { fade: 0.4, ..you });
    }
    p.lie = Lie::Ground;
    // Bodies hide red hexes. The line shows through them.
    if !quiet { outline(p, &red, 0xff4a2c, 0.16) }
    if next.is_none() {
        scene::ghosts(p, g, then, s, ground, &light);
        if play { scene::pull(p, g, s) }
    }
    // Tomorrow, as ghosts.
    if let Some(n) = next {
        for u in &n.units {
            let Some(a) = s.units.iter().find(|a| a.id() == u.id() && !a.down()).filter(|a| a.hex != u.at) else { continue };
            let to = spot(u.at);
            dots(p, (a.at, 0.), (to, 0.), if u.friend { TEAL } else { BONE }, 0.5 * peek, g.now);
            let mut ghost = Puppet { x: to.x, y: to.y + 24., fade: 0.4 * peek, light: Vec3::ONE, glow: (if u.friend { TEAL } else { BONE }, 0.8), ..puppet(a, g, p.art) };
            ghost.face = if u.blow.is_some_and(|b| spot(u.at.step(b.dir)).x > to.x) { 1. } else { -1. };
            p.lie = Lie::Foot(to);
            dressed(p, &ghost, &u.hunter, false);
        }
        if n.at != f.at {
            let to = spot(n.at);
            p.lie = Lie::Foot(to);
            p.puppet(&Puppet { x: to.x, y: to.y + 24., fade: 0.4 * peek, glow: (TEAL, 0.8), ..puppet(&s.hero, g, p.art) });
        }
        p.lie = Lie::Page;
        band(p, 232., 90., 0.7 * peek);
        p.whisper(800., 230., 34., BONE, peek, "Your next turn");
        p.lie = Lie::Ground;
    }
    // A moth aims at somebody, and its shot follows.
    let shown = next.unwrap_or(then);
    for u in shown.units.iter().filter(|u| u.up() && s.dusk < 0.5 && marks.iter().any(|m| m.0 == u.id() && !m.1.is_empty())) {
        if u.blow.is_some_and(|b| b.aim.is_some())
            && let Some(&h) = shown.marks(u).last()
        {
            let a = if looked.is_some_and(|l| l != u.id()) { 0.35 } else { 0.95 };
            dots(p, (spot(u.at), 74.), (spot(h), 34.), side(shown, u.id()), a, g.now);
        }
    }
    // Whose blow it is.
    let now = play && next.is_none() && !quiet;
    for (id, hexes, age) in marks.iter().filter(|_| now) {
        let Some((u, b)) = then.unit(*id).and_then(|u| Some((u, u.blow?))) else { continue };
        let col = side(then, *id);
        let a = ease(age / 0.25) * if looked.is_some_and(|l| l != *id) { 0.4 } else { 0.9 };
        let (from, next) = (spot(u.at), spot(u.at.step(b.dir)));
        match b.skill {
            Some(Skill::Quake) => {}
            _ if b.aim.is_some() => {}
            Some(Skill::Pounce) if !hexes.is_empty() => {
                let to = (0..b.far).fold(u.at, |h, _| h.step(b.dir));
                for i in 2..9 {
                    let k = i as f32 / 10.;
                    let d = from.lerp(spot(to), k);
                    p.lie = Lie::Foot(d);
                    p.glyph(Icon::Dot, d.x, d.y - (k * 3.14).sin() * 46., 13., 12., col, a);
                }
                p.lie = Lie::Ground;
            }
            _ => {
                let d = from.lerp(next, 0.5);
                wedge(p, d, 50., next - from, if u.friend { GOLD } else { col }, a.max(0.4));
            }
        }
    }
    // Who would be moved, and where to.
    if let Some(Act::Use(..) | Act::Send(..)) = plan.map(|p| p.act) {
        let moved = then.units.iter().filter_map(|u| Some((f.unit(u.id())?.at, u.at))).chain([(f.at, then.at)]).filter(|m| m.0 != m.1);
        for (a, b) in moved {
            let (a, b) = (spot(a), spot(b));
            p.pic("gen/ring", b.x, b.y, HEX.x, HEX.y, GOLD, 0.95);
            p.line(a, b, 5., GOLD, 0.7);
            wedge(p, b, 44., b - a, GOLD, 1.);
        }
    }
    if let (Some(plan), true) = (plan, now) { after(p, g, f, s, plan) }
    // Where the end of the turn will drag or push you.
    if now && let Some(h) = omen.at.filter(|_| !omen.dead) {
        let (a, b) = (spot(then.at), spot(h));
        p.pic("gen/ring", b.x, b.y, HEX.x * 0.9, HEX.y * 0.9, CORAL, 0.7 + 0.3 * pulse);
        p.line(a, b, 5., CORAL, 0.6);
        wedge(p, b, 44., b - a, CORAL, 1.);
    }
    for &h in omen.breaks.iter().filter(|_| now) {
        let c = spot(h);
        p.loud(c.x, c.y - 100., 21., GOLD, 1., "Will break");
    }
    // Your beast swings at somebody who will be gone.
    for u in then.units.iter().filter(|u| now && u.friend && u.blow.is_some() && !omen.hits.contains(&u.id())) {
        let c = spot(u.at.step(u.blow.unwrap().dir));
        p.loud(c.x, c.y, 21., MILK, 1., "Will miss");
    }
    // The next thing the goal wants from you.
    if now && matches!(f.board.goal, Goal::Lanterns | Goal::Cage)
        && let Some(h) = f.next_site()
    {
        let c = spot(h);
        p.lie = Lie::Foot(c);
        wedge(p, c - vec2(0., 146. - pulse * 9.), 46., Vec2::Y, GOLD, 1.);
    }
    if !quiet { numbers(p, g, f, s, plan, omen, now, over) }
    p.lie = Lie::Page;
    weather(p, g, ground, here.air, dark);
    p.lie = Lie::Ground;
    scene::air(p, g, s);
    air_layer(p, s);
    p.lie = Lie::Page;
    p.off = Vec2::ZERO;
    p.lens.1 = 1.;
    p.vignette(0.25);

    // ---- what a click does
    if let Some(h) = over {
        let foe = f.unit_at(h);
        p.hot = match (aim, foe) {
            (Some(i), _) if targets.contains(&h) => Some(Cmd::Use(i, h)),
            (Some(i), _) => Some(Cmd::Aim(i)),
            (None, Some(u)) if u.friend => f.units.iter().filter(|u| u.friend).position(|o| o.id() == u.id()).map(|j| Cmd::Aim(BEAST + j)),
            (None, Some(_)) if foes.contains(&h) => Some(Cmd::Use(0, h)),
            (None, None) if f.sleeper() == Some(h) => Some(if foes.contains(&h) { Cmd::Use(0, h) } else { Cmd::No("Let it sleep, or come closer.") }),
            (None, Some(u)) => Some(Cmd::No(match () {
                _ if !f.ready(0) => "Not enough action points.",
                _ if u.at.dist(f.at) > f.skills()[0].range() => "Out of reach.",
                _ => "Something is in the way.",
            })),
            _ if reach.iter().any(|r| r.0 == h) => Some(Cmd::Walk(h)),
            _ if h == f.at || matches!(f.board.tile(h), Tile::Rock | Tile::Water | Tile::Pit) => None,
            _ => Some(Cmd::No(if f.route(h).is_none() { "No way there." } else { "Too far for this turn." })),
        };
    }
    // What the ground does, for whoever wonders.
    if let Some(h) = over.filter(|&h| f.unit_at(h).is_none() && h != f.at && aim.is_none() && g.refusal.is_none()) {
        let next = f.tracks.iter().position(|&t| t == h).and_then(|i| f.coming.iter().rev().nth(i));
        p.tip = match f.board.tile(h) {
            _ if let Some(t) = scene::tip(f, h) => Some(t),
            _ if let Some(n) = next => Some(("Tracks".into(), format!("{} comes out of the wood here when the turn ends: {}.", n.name, title(n).to_lowercase()))),
            Tile::Thorn => Some(("Brambles".into(), format!("They take {THORN} HP from whoever enters."))),
            Tile::Water => Some(("Deep water".into(), format!("Whoever is pushed in loses {WATER} HP and its blow."))),
            Tile::Rock => Some(("Rock".into(), format!("Stops steps and shots. Whoever is pushed into it loses {SLAM} HP."))),
            Tile::Ice => Some(("Ice".into(), "Whoever is pushed here slides on.".into())),
            Tile::Pit => Some(("A pit".into(), "Whoever is pushed in is beaten.".into())),
            Tile::Ground if f.burning(h) => Some(("Fire".into(), format!("It takes {FLAME} HP from whoever enters or stays."))),
            Tile::Ground if f.spouts.contains(&h) => Some(("A spring".into(), format!("It bursts when the turn ends: {WATER} HP, and a beast loses its blow."))),
            Tile::Ground if f.stone(h).is_some() => Some(("Standing stone".into(), "Only the blow of a beast breaks it, yours too. When nobody is left, they fall by themselves.".into())),
            Tile::Ground if f.board.goal == Goal::Cage && !f.opened && f.board.sites.contains(&h) && let Some(c) = &f.cub => Some((c.name.clone(), format!("{}. Step here to let it out.", title(c)))),
            Tile::Ground => None,
        };
    }
    if !quiet {
        hud(p, g, f, s, play);
        scene::chip(p, f, s);
    }
    scene::rear(p, f, s);
    if let Some(u) = over.and_then(|h| f.unit_at(h)) { card(p, f, then, omen, u) }
    match s.over {
        Some((o, t)) => verdict(p, f, o, t),
        None if intro => opening(p, f, g.t),
        None => {}
    }
}
/// The White Hart itself.
fn shines(a: &Actor) -> bool { a.crowned && a.gone.is_none() && a.hunter.as_ref().is_some_and(|h| h.body == Body::Hart) }
/// A solid arrow with a dark edge, for the ground.
fn wedge(p: &mut Canvas, at: Vec2, s: f32, d: Vec2, c: u32, a: f32) {
    p.stamp("ui/blow", None, at.x, at.y, s, s, d.to_angle(), c, a);
}
/// The light round the Hart: a pale sun behind it, and slow rays.
fn halo(p: &mut Canvas, a: &Actor, t: f32) {
    p.lie = Lie::Foot(a.at);
    let at = a.at - vec2(0., 150.);
    p.glow(at.x, at.y, 980. + 24. * (t * 1.3).sin(), 0xffe6a8, 0.62);
    for i in 0..9 {
        let turn = i as f32 * 0.698 + t * 0.05;
        let d = Vec2::from_angle(turn);
        p.stamp("gen/glow", None, at.x + d.x * 230., at.y + d.y * 190., 560., 56., turn, 0xfff3cf, 0.3 + 0.1 * (t * 0.9 + i as f32 * 2.1).sin());
    }
    p.lie = Lie::Ground;
}
/// Footprints that come out of the wood and stop on this hex.
fn tracks(p: &mut Canvas, h: Hex, t: f32) {
    let c = spot(h);
    let from = if h.0 > 5 { vec2(1., -0.12) } else if h.1 == 0 { vec2(0.25, -1.) } else if h.1 == ROWS - 1 { vec2(0.25, 1.) } else { vec2(1., 0.) }.normalize();
    let corner = vec2(Icon::Claw as u32 as f32 % 8., (Icon::Claw as u32 / 8) as f32) * 128.;
    let step = (t * 1.6) % 5.;
    for i in 0..4 {
        let (k, side) = (i as f32, if i % 2 == 0 { 1. } else { -1. });
        let at = c + from * (62. - 34. * k) + from.perp() * side * 13.;
        let fresh = (1. - (step - k).abs()).max(0.);
        // The toes of the picture point up.
        p.stamp("art/damga", Some(Rect::from_corners(corner + 1.5, corner + 126.5)), at.x, at.y, 46., 44., (-from).to_angle() + std::f32::consts::FRAC_PI_2, 0x141a28, 0.8 + 0.2 * fresh);
    }
    p.pic("gen/ring", c.x, c.y, HEX.x * 0.86, HEX.y * 0.86, 0x1d2433, 0.4);
}
/// Where you can go, thin and deep, and what will be hit, hatched. `looked` belongs to the one under the cursor.
fn borders(p: &mut Canvas, reach: &[Hex], red: &[Hex], looked: Option<&[Hex]>) {
    let full = |p: &mut Canvas, name: &str, h: Hex, k: f32, c: u32, a: f32| p.pic(name, spot(h).x, spot(h).y, HEX.x * k, HEX.y * k, c, a);
    for &h in reach { full(p, "gen/hex", h, 1., DEEP, 0.11) }
    outline(p, reach, DEEP, 1.);
    // When nearly everything is red, the pattern would be all you see.
    let thin = if red.len() > 16 { 0.42 } else { 1. };
    for h in Hex::all().filter(|h| red.contains(h)) {
        full(p, "ui/danger", h, 1., 0xff3d22, thin * if looked.is_some_and(|l| !l.contains(&h)) { 0.4 } else { 1. });
        for d in (0..6).filter(|&d| !red.contains(&h.step(d))) { full(p, &format!("gen/bank{d}"), h, 1., 0xff2a10, 0.4) }
    }
    outline(p, red, 0xf02a12, 1.);
}
/// Whoever your plan moves, as a ghost at the place where it ends.
fn after(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, plan: &Plan) {
    for u in &plan.after.units {
        let Some(a) = s.units.iter().find(|a| a.id() == u.id() && !a.down()).filter(|_| f.unit(u.id()).is_some_and(|o| o.at != u.at)) else { continue };
        let to = spot(u.at);
        p.lie = Lie::Foot(to);
        dressed(p, &Puppet { x: to.x, y: to.y + 24., fade: 0.5, light: Vec3::ONE, ..puppet(a, g, p.art) }, &u.hunter, false);
    }
    if plan.after.at != f.at {
        let to = spot(plan.after.at);
        p.lie = Lie::Foot(to);
        p.puppet(&Puppet { x: to.x, y: to.y + 24., fade: 0.6, ..puppet(&s.hero, g, p.art) });
    }
    p.lie = Lie::Ground;
}
/// What stands on a rock hex: a picture, how wide it is, and its height over its width. None is so high that it hides who stands behind it.
fn block(place: &str, k: usize) -> (&'static str, f32, f32) {
    let (kind, tall) = match place {
        "hollow" | "heart" => [("rock", 0.9), ("stone", 0.967), ("tree", 1.098), ("knot", 0.986), ("stones", 1.024), ("rock", 0.9)][k % 6],
        "grotto" => [("rock", 0.962), ("stone", 1.014), ("tree", 1.014)][k % 3],
        "brink" => [("rock", 0.964), ("stone", 1.048), ("tree", 0.907)][k % 3],
        _ => [("rock", 0.95), ("stone", 1.036), ("tree", 0.933)][k % 3],
    };
    (kind, HIGH / tall, tall)
}
/// Pixels, before the valley makes it smaller or larger.
const HIGH: f32 = 116.;
/// The hour and every lamp of this valley.
fn lamps(g: &Game, f: &Fight, s: &Show, here: &Place, dark: f32) -> Light {
    // The day of a place is in its paint already. Night only cools it.
    let (day, night) = (here.room, here.room * vec3(0.72, 0.86, 1.06));
    // While the pack acts the ground goes dark and the figures stay lit.
    let (day, night) = (day * (1. - 0.3 * s.dusk), night * (1. - 0.2 * s.dusk));
    let mut l = Light {
        room: day.lerp(night, dark), sun: 0.36 * (1. - dark), lamps: vec![], sky: 330., grade: 0.14,
        beam: here.beam.lerp(vec3(0.42, 0.72, 1.35), (dark * 1.6 - 0.3).clamp(0., 1.)), shine: 0.2 * (1. - 1.7 * dark).max(dark),
    };
    let flick = 1. + 0.03 * (g.now * 9.).sin() + 0.02 * (g.now * 14.3).sin();
    l.lamps.push((s.hero.at, 330., 0.1 + 0.55 * dark, 0xffd9a8));
    for (i, &h) in f.board.sites.iter().enumerate() {
        let (r, c) = match f.board.goal {
            Goal::Lanterns if !s.lit.get(i).copied().unwrap_or(false) => continue,
            Goal::Lanterns => (420. * flick, 0xff9a40),
            _ => (300., 0xffd890),
        };
        l.lamps.push((spot(h), r, 0.25 + 1.2 * dark, c));
    }
    l.lamps.extend(s.units.iter().filter(|a| shines(a)).map(|a| (a.at - vec2(0., 40.), 620., 0.25 + 0.75 * dark, 0xffe9b8)));
    // Whatever flies or bursts lights up what is around it.
    l.lamps.extend(s.rings.iter().filter(|r| r.age >= 0.).map(|r| (r.at, r.size * 1.5, 1.9 * (1. - r.age / 0.5).max(0.), r.col)));
    l.lamps.extend(s.bolts.iter().filter(|b| b.age >= 0.).map(|b| {
        let (r, k, c) = match b.kind { Shot::Moon => (300., 1.5, 0xb58cff), Shot::Dust => (300., 1.3, 0xe3b6ff), Shot::Arrow => (170., 0.5, 0xffe9b8), Shot::Tongue => (1., 0., 0) };
        (b.from.lerp(b.to, (b.age / b.life).min(1.)) + vec2(0., 40.), r, k, c)
    }));
    l.lamps.extend(s.puffs.iter().filter(|x| x.age >= 0.).filter_map(|x| Some((x.at + vec2(0., 40.), x.size.1 * 2.6, 1.8 * (1. - x.age / x.life).max(0.), burns(x.cell)?))));
    l.lamps.extend(s.flames.iter().map(|&h| (spot(h), 240. * flick, 0.3 + 0.9 * dark, 0xff9a50)));
    l.lamps.extend(Hex::all().filter(|&h| f.board.tile(h) == Tile::Water).map(|h| (spot(h), 170., 0.12 + 0.75 * dark, 0x3cc8c0)));
    l
}
/// What grows between the scenery and the board, another row of it on every hunt. Nothing of it stands on a hex.
fn rim(p: &mut Canvas, g: &Game, here: &Place) {
    p.lie = Lie::Page;
    let mut dice = Dice(g.run().map_or(0, |r| r.hunt as u64 * 31 + here.edge as u64));
    let mut any = |n: f32| (dice.draw() % 1000) as f32 * 0.001 * n;
    let mut all: Vec<(Vec2, f32, bool)> = vec![];
    // Along the edge of the ground, in uneven groups, and down both sides.
    let mut x = 30. + any(60.);
    while x < 1580. {
        let at = vec2(x, here.edge + 8. + any(30.));
        if at.y < 352. || (at.x - 800.).abs() > 640. { all.push((at, 0.72, any(1.) < 0.68)) }
        let near = any(1.) < 0.45;
        x += 26. + any(if near { 40. } else { 210. });
    }
    for i in 0..6 {
        let y = 420. + 62. * i as f32 + any(40.);
        let out = 30. + any(44.);
        all.push((vec2(if i % 2 == 0 { out } else { 1600. - out }, y), 0.72 + 0.3 * (y - 350.) / 380., any(1.) < 0.6));
    }
    all.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
    for (at, k, up) in all {
        let name = format!("kit/{}-{}{}", here.land, if up { "up" } else { "lie" }, 1 + any(4.) as usize);
        let image = p.art.size(&name);
        let w = if up { 62. } else { 104. } * k * (0.8 + any(0.4));
        let h = w * image.y / image.x;
        p.pic("gen/glow", at.x, at.y - 1., w * 1.25, w * 0.34, 0x030608, 0.6);
        p.pic(&name, at.x, at.y + 3. - h * 0.5, w, h, WHITE, 1.);
    }
    p.lie = Lie::Ground;
}
/// Everything the light falls on: the lines of the board, holes and shadows. Then the light.
fn ground_layer(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, here: &Place, dark: f32) -> Light {
    let l = lamps(g, f, s, here, dark);
    let place = here.land;
    rim(p, g, here);
    let full = |p: &mut Canvas, name: &str, h: Hex, k: f32, c: u32, a: f32| p.pic(name, spot(h).x, spot(h).y, HEX.x * k, HEX.y * k, c, a);
    for h in Hex::all().filter(|&h| f.board.tile(h) == Tile::Ground) { full(p, "gen/groove", h, 1.012, here.line.0, here.line.1) }
    let kind = |h: Hex| if f.spouts.contains(&h) && f.board.tile(h) == Tile::Ground { None } else { Some(f.board.tile(h)) };
    let pools: Vec<Vec2> = Hex::all().filter(|&h| matches!(f.board.tile(h), Tile::Water | Tile::Ice)).map(spot).collect();
    // First what fills the holes, then what stands on the shore, upside down, then the shore over both.
    for rim in [false, true] { for h in Hex::all() {
        let (name, c) = match f.board.tile(h) {
            _ if kind(h).is_none() => ("spout", WHITE),
            Tile::Water => ("pool", WHITE),
            Tile::Pit => ("pit", WHITE),
            Tile::Ice => ("ice", 0xb4c6dc),
            Tile::Thorn if !rim => {
                full(p, "gen/hex", h, 1.03, 0x0a0d06, 0.62);
                p.pic("gen/glow", spot(h).x, spot(h).y, 200., 150., 0x060a05, 0.8);
                continue;
            }
            _ => continue,
        };
        let cell = |p: &mut Canvas, i: usize, k: f32| {
            let cut = Rect::new(i as f32 * 378. + 0.5, 0.5, i as f32 * 378. + 377.5, 290.5);
            let place = if name == "spout" { "grotto" } else { place };
            p.stamp(&format!("kit/{place}-{name}"), Some(cut), spot(h).x, spot(h).y, HEX.x * k, HEX.y * k, 0., c, 1.);
        };
        if !rim { cell(p, 0, 1.015); continue }
        // A rim only where the neighbour is something else, so that holes of one kind run together.
        for d in [4, 5, 3, 0, 2, 1] {
            if !h.step(d).valid() || kind(h.step(d)) != kind(h) {
                cell(p, d + 1, 1.03);
            }
        }
    } if !rim && !pools.is_empty() {
        for h in Hex::all().filter(|&h| f.board.tile(h) == Tile::Rock) {
            let (c, k) = (spot(h), salt(h, 3));
            let (kind, w, tall) = block(place, k);
            p.lie = Lie::Foot(c);
            p.mirror_of(&format!("kit/{place}-{kind}"), k / 7 % 2 == 0 && kind != "stone", c.x, c.y + 34., w, w * tall, l.at(c, 0.62), &pools);
        }
        for a in s.units.iter().chain([&s.hero]).filter(|a| a.gone.is_none()) {
            let fig = puppet(a, g, p.art);
            p.lie = Lie::Foot(a.at);
            p.mirror(&fig, a.at.y + 24., l.at(a.at, 0.8), &pools);
        }
        p.lie = Lie::Ground;
    } }
    for h in Hex::all() {
        let (c, k) = (spot(h), salt(h, 3));
        p.lie = Lie::Foot(c);
        match f.board.tile(h) {
            Tile::Rock => {
                let (kind, w, tall) = block(place, k);
                p.cast(&format!("kit/{place}-{kind}"), 1., 0, k / 7 % 2 == 0 && kind != "stone", 0.985, c.x, c.y + 34., w, w * tall, 0.8, l.lamp(c));
            }
            Tile::Thorn => p.cast(&format!("kit/{place}-thorn2"), 1., 0, false, 0.985, c.x, c.y + 29., 168., 92., 0.7, l.lamp(c)),
            _ => {}
        }
    }
    for a in s.units.iter().chain([&s.hero]).filter(|a| a.gone.is_none()) {
        let fig = puppet(a, g, p.art);
        p.lie = Lie::Foot(a.at);
        p.shade(&Puppet { lamp: l.lamp(a.at), ..fig }, a.at.y + 16., 0.8);
    }
    p.lie = Lie::Ground;
    p.light(&l);
    p.lie = Lie::Page;
    p.mist(&l, 0.03 + 0.18 * dark);
    p.lie = Lie::Ground;
    for r in s.rings.iter().filter(|r| r.age >= 0.) {
        let k = (r.age / 0.5).min(1.);
        let w = r.size * (0.3 + 0.95 * (1. - (1. - k).powi(3)));
        p.shine("gen/wave", r.at, w, w * 0.6, 0., r.col, 0.75 * (1. - k).powf(1.4));
        p.shine("gen/glow", r.at, w * 1.3, w * 0.8, 0., r.col, 0.5 * (1. - k).powi(2));
    }
    l
}
/// One line round a whole area.
fn outline(p: &mut Canvas, area: &[Hex], c: u32, a: f32) {
    for h in Hex::all().filter(|h| area.contains(h)) {
        for d in (0..6).filter(|&d| !area.contains(&h.step(d))) {
            p.pic(&format!("gen/side{d}"), spot(h).x, spot(h).y, HEX.x, HEX.y, c, a);
        }
    }
}
/// Red for what hunts you, teal for what is yours.
fn side(f: &Fight, id: u32) -> u32 {
    if f.unit(id).is_some_and(|u| u.friend) { TEAL } else { CORAL }
}
/// Seconds the name of the goal stays up.
pub const TITLE: f32 = 2.4;
/// A thread of dots that runs from one place to another, each so high over the ground.
fn dots(p: &mut Canvas, (from, low): (Vec2, f32), (to, high): (Vec2, f32), c: u32, a: f32, t: f32) {
    let len = from.distance(to);
    let lie = p.lie;
    let n = (len / 21.) as i32;
    for i in 0..n {
        let k = (i as f32 + (t * 1.6).fract()) / n as f32;
        let foot = from.lerp(to, k);
        p.lie = Lie::Foot(foot);
        let d = foot - vec2(0., low + (high - low) * k + (k * std::f32::consts::PI).sin() * len * 0.07);
        p.glyph(Icon::Dot, d.x, d.y + 1.5, 11., 10., 0x12060a, 0.6 * a);
        p.glyph(Icon::Dot, d.x, d.y, 8., 7.5, c, a * (k * 8.).min(1.));
    }
    p.lie = lie;
}
enum Stand<'a> {
    Block(Hex),
    Bush(Hex, usize),
    Site(usize),
    Actor(&'a Actor),
    /// What a scene brings: the sleeper, a stag of the herd.
    Old(Hex),
    Stag(Vec2, u32, f32),
}

fn site(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, i: usize, pulse: f32) {
    let c = spot(f.board.sites[i]);
    match f.board.goal {
        Goal::Lanterns => {
            let lit = s.lit.get(i).copied().unwrap_or(false);
            if lit {
                p.glow(c.x, c.y - 60., 330. + 14. * (g.now * 9.).sin(), 0xffb84a, 0.42);
            }
            p.glyph(Icon::Dot, c.x, c.y + 22., 62., 20., 0x030608, 0.4);
            p.pic(if lit { "props/lantern-lit" } else { "props/lantern" }, c.x, c.y - 44., 70., 139., WHITE, 1.);
        }
        Goal::Stones => {
            let broken = s.lit.get(i).copied().unwrap_or(false);
            if !broken {
                p.glow(c.x, c.y - 40., 230., GOLD, 0.2 + 0.1 * pulse);
            }
            p.glyph(Icon::Dot, c.x, c.y + 22., 96., 28., 0x030608, 0.45);
            if broken { p.pic("props/idol-broken", c.x, c.y - 4., 112., 74., WHITE, 1.) } else { p.pic("props/idol", c.x, c.y - 30., 92., 118., WHITE, 1.) }
        }
        Goal::Cage => {
            p.glyph(Icon::Dot, c.x, c.y + 22., 104., 30., 0x030608, 0.45);
            if f.opened {
                return p.pic("props/cage-open", c.x, c.y - 26., 118., 115., WHITE, 0.9);
            }
            p.glow(c.x, c.y - 30., 260., BONE, 0.3 + 0.12 * pulse);
            // The back of the cage is dark, so the bars are painted once more over whoever sits in it.
            p.pic("props/cage", c.x, c.y - 45., 144., 170., WHITE, 1.);
            if let Some(h) = &f.cub {
                let (sheet, size) = wear(h, p.art);
                p.puppet(&Puppet { sheet, x: c.x, y: c.y + 14., h: size * 0.62, face: -1., breath: (g.now * 5.).sin() * 0.03, t: g.now, look: 0.12, ..default() });
                p.pic("props/cage", c.x, c.y - 45., 144., 170., WHITE, 0.42);
            }
        }
        _ => {}
    }
}

/// The place on the page over somebody's head.
fn head(p: &Canvas, a: &Actor) -> Vec2 {
    let (at, k) = far(a.at);
    at + vec2(a.lunge.x * 0.5, 24. - tall(a, p.art) * crown(a.hunter.as_ref()) - a.lift - if a.crowned { 30. } else { 0. }) * k
}
/// Whom this place of the bar hurts twice as much, and whom not at all, and by which way. It plays every blow on a copy, so it is never wrong.
fn answers(f: &Fight, i: usize, only: Option<Hex>) -> Vec<(u32, Way, bool)> {
    let Some(known) = f.skills().get(i).copied() else { return vec![] };
    let mut all = vec![];
    for h in f.targets(i).into_iter().filter(|&h| only.is_none_or(|o| o == h)) {
        let mut then = f.clone();
        let Ok(events) = then.act(Act::Use(i, h)) else { continue };
        let hp = |f: &Fight, id: u32| f.unit(id).map(|u| u.hp);
        for e in events {
            let hit = match e {
                Event::Weak(id) => f.unit(id).and_then(|u| [known.way(), Way::Slam].into_iter().chain(WAYS).find(|&w| u.hunter.takes(w) == 2)).map(|w| (id, w, true)),
                Event::Glance(id, w) if hp(f, id) == hp(&then, id) => Some((id, w, false)),
                _ => None,
            };
            // Without a target in mind only the one you would aim at counts.
            all.extend(hit.filter(|x| only.is_some() || known.skill == Skill::Quake || f.unit(x.0).is_some_and(|u| u.at == h)));
        }
    }
    all.sort_by_key(|x| (x.0, !x.2));
    all.dedup_by_key(|x| x.0);
    all
}
/// One number at everybody's feet, and over the heads only what helps you to choose: who takes double, who takes nothing, and what the wood learns from a death.
#[expect(clippy::too_many_arguments)]
fn numbers(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, plan: Option<&Plan>, omen: &Omen, now: bool, over: Option<Hex>) {
    p.lie = Lie::Page;
    let then = plan.map_or(f, |p| &p.after);
    let mut all: Vec<&Actor> = s.units.iter().filter(|a| a.gone.is_none() && !a.down()).collect();
    all.sort_by(|a, b| a.at.y.total_cmp(&b.at.y));
    for a in all {
        let u = then.unit(a.id());
        let left = if now { (u.map_or(0, |u| u.hp) - omen.hurt.get(&a.id()).copied().unwrap_or(0)).max(0) } else { a.hp };
        let at = far(a.at + vec2(0., 49.)).0;
        let rim = if a.crowned { GOLD } else if a.friend { TEAL } else { 0xb3402e };
        life(p, at, if a.crowned { 1.2 } else { 1. }, a.hp, left, rim, if a.friend { CORAL } else { GOLD });
        if f.unit(a.id()).is_some_and(|u| u.poison > 0) { p.badge("venom", at.x - if left == a.hp { 34. } else { 66. }, at.y, 22., WHITE) }
        if a.dazed {
            let c = head(p, a);
            pill(p, c - vec2(0., 14.), 38., 38., 0xa58ad0);
            p.glyph(Icon::Sleep, c.x, c.y - 14. + (g.now * 3.).sin() * 2., 32., 32., 0xe8d8ff, 1.);
        }
    }
    let hero = plan.filter(|p| p.after.at != f.at).map_or(s.hero.at, |p| spot(p.after.at));
    let kept = if !now { s.hero.hp } else if omen.dead { 0 } else { s.hero.hp - omen.loss };
    if !s.hero.down() { life(p, far(hero + vec2(0., 49.)).0, 1.12, s.hero.hp, kept.min(s.hero.max_hp), TEAL, CORAL) }
    if !now { return }
    let actor = |id: u32| s.units.iter().find(|a| a.id() == id);
    // The skill you hold, the one under the cursor, or your attack when it is on somebody.
    let held = g.aim.or_else(|| bar(f).into_iter().find(|b| p.inside(b.1, 850., b.2, b.2)).map(|b| b.0));
    let (slot, on) = match plan.map(|p| p.act) { Some(Act::Use(i, h)) => (Some(i), Some(h)), _ => (held.filter(|&i| i < BEAST), None) };
    for (id, w, double) in slot.map(|i| answers(f, i, on)).unwrap_or_default() {
        let Some(c) = actor(id).map(|a| head(p, a) - vec2(0., 22.)) else { continue };
        if double {
            pill(p, c, 96., 38., GOLD);
            crate::night::emblem(p, w, c.x - 25., c.y, 40., 1.);
            p.cap(c.x + 20., c.y - 1., 27., GOLD, "x2");
        } else {
            pill(p, c, 84., 38., 0x8b979b);
            crate::night::emblem(p, w, c.x - 20., c.y, 36., 0.6);
            p.glyph(Icon::Shield, c.x + 21., c.y, 32., 32., 0xc3ccce, 1.);
        }
    }
    // Every death is a lesson: how it dies, and what its place will be born with.
    let by_you = then.dead.iter().skip(f.dead.len()).map(|d| (d.0.id, d.1));
    for (id, w) in by_you.chain(omen.dies.iter().copied()) {
        let Some(a) = actor(id) else { continue };
        let up = if slot.is_some() { 66. } else { 24. };
        let c = head(p, a) - vec2(0., up);
        let c = vec2(c.x, c.y.max(60.));
        let dim = if over == Some(a.hex) || plan.is_none() { 1. } else { 0.9 };
        pill(p, c, 130., 42., 0xb48d4c);
        crate::night::emblem(p, w, c.x - 41., c.y, 46., dim);
        p.arrow(c.x, c.y, 24., 0., GOLD, 1.);
        p.badge(gift_icon(w.gift()), c.x + 38., c.y, 34., WHITE);
    }
}
/// HP at somebody's feet. When something is about to change it, you see what it comes to.
fn life(p: &mut Canvas, at: Vec2, k: f32, hp: i32, to: i32, rim: u32, loss: u32) {
    if to == hp {
        pill(p, at, 40. * k, 34. * k, rim);
        return p.cap(at.x, at.y - 1., 23. * k, BONE, hp);
    }
    let c = if to > hp { 0xa7e58a } else { loss };
    pill(p, at, 98. * k, 34. * k, c);
    p.cap(at.x - 29. * k, at.y - 1., 19. * k, MILK, hp);
    p.arrow(at.x - 3. * k, at.y, 17. * k, 0., c, 1.);
    if to == 0 { p.glyph(Icon::Skull, at.x + 27. * k, at.y, 30. * k, 30. * k, c, 1.) } else { p.cap(at.x + 26. * k, at.y - 1., 25. * k, c, to) }
}
