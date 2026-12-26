//! The board, the figures on it and the few things you need to know.
use crate::{game::*, paint::*, show::{*, fx::*}};
use crate::kit::*;
use nights_rules::*;
mod air;
use air::*;
mod hud;
pub use hud::{END, band, bar, flames};
use hud::*;
pub mod scene;
mod worn;
pub use worn::{dressed, part_of};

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
/// How big a body is painted. The Elders tower over everybody, and nobody else hides the row behind.
fn tall(a: &Actor, art: &Art) -> f32 {
    let Some(h) = &a.hunter else { return 208. };
    wear(h, art).1 * if h.body == Body::Hart { 1. } else if a.heavy() { 1.15 } else if a.crowned { 1. } else { 0.87 }
}
/// Until an Elder has done its great deed, nothing takes it below half its HP.
fn proud(f: &Fight, u: &Unit) -> bool { matches!(f.board.goal, Goal::Elder | Goal::Hart) && u.foe() && u.crowned && u.reared < 2 }
/// And at half its HP nothing hurts it at all.
fn untouchable(f: &Fight, u: &Unit) -> bool { proud(f, u) && u.hp <= u.max_hp / 2 }
/// One of yours right behind a great one steps to its side of the hex, and the great one to the other, so that they stay two bodies.
fn apart(s: &Show, a: &Actor) -> f32 {
    let stands = |o: &Actor| o.gone.is_none() && !o.down();
    let (great, mine) = (a.heavy() && !a.friend, a.friend || a.hero());
    if !stands(a) || !great && !mine { return 0. }
    s.units.iter().chain([&s.hero]).filter(|o| stands(o) && if great { o.friend || o.hero() } else { o.heavy() && !o.friend }).map(|o| {
        let d = if great { o.at - a.at } else { a.at - o.at };
        // Only in the row behind, and never with a jump when somebody walks by.
        let k = ((-d.y - 20.) / 50.).clamp(0., 1.) * ((170. + d.y) / 40.).clamp(0., 1.) * ((130. - d.x.abs()) / 40.).clamp(0., 1.);
        (d.x / 30.).clamp(-1., 1.) * k * if great { -34. } else { 50. }
    }).sum::<f32>().clamp(-50., 50.)
}
fn puppet(a: &Actor, g: &Game, art: &Art) -> Puppet {
    let (sheet, h) = (a.hunter.as_ref().map_or_else(|| hero_sheet(g.fight().unwrap().hero.class), |h| wear(h, art).0), tall(a, art));
    let phase = a.id() as f32 * 1.7;
    let t = g.now;
    let alive = !a.down() && !a.dazed;
    let flying = a.hunter.as_ref().is_some_and(|h| h.body == Body::Moth) && !a.down();
    let float = if flying { 12. + (t * 2.6 + phase).sin() * 5. } else { 0. };
    let (burn, fade) = match a.gone {
        Some((true, k)) => (k.max(0.) / 0.8, 1.),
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
        x: a.at.x + a.lunge.x + shiver + g.show.as_ref().map_or(0., |s| apart(s, a)), y: a.at.y + 24. + a.lunge.y - a.lift - float, face: a.face.signum() * a.face.abs().max(0.6), squash: a.squash() * (1. - run) * if weak { 0.94 } else { 1. },
        lean: a.lunge.x * 0.0022 + if tense { 0.035 * a.face } else { 0. } + if a.dazed { (t * 5. + phase).sin() * 0.05 } else { 0. },
        sway: if alive { ((t * 1.7 + phase).sin() * 0.022 + wind(a.at.x, t)) * -a.face.signum() } else { 0. },
        tint: blend(WHITE, 0xff8a70, a.sting * 0.55),
        breath: if tense { (t * 6.5 + phase).sin() * 0.026 } else if alive { (t * if weak { 1.5 } else { 2.3 } + phase).sin() * 0.034 } else { 0.008 * (t * 1.4).sin() },
        flash: (a.flash_col, a.flash.min(1.)),
        grey: if a.dazed { 0.55 } else { 0. },
        t: 1. + t * if a.dazed { 0.4 } else { 1. } + phase, look: a.nod, drag: a.drag.0, feet: a.feet,
        ..default()
    }
}
/// The dark under a body, darkest where a foot touches the ground.
fn shadow(p: &mut Canvas, a: &Actor, fig: &Puppet) {
    let wide = fig.h * if a.hero() { 0.5 } else { 0.68 };
    let k = 1. - (a.lift / 200.).min(0.5);
    let fade = a.gone.map_or(1., |g| 1. - (g.1 / 0.5).clamp(0., 1.));
    p.pic("gen/glow", fig.x - a.lunge.x * 0.4, a.at.y + 21., wide * 1.9 * k, wide * 0.62 * k, 0x030608, 0.8 * fade);
    if a.hunter.as_ref().is_some_and(|h| h.body == Body::Moth) { return }
    for q in p.joints(fig, if a.hero() { [9, 11, 9, 11] } else { [9, 11, 13, 15] }).into_iter().flatten() {
        // The more of it is in the air, the less it touches.
        let near = 1. - ((fig.y - q.y - fig.h * 0.05) / (fig.h * 0.1)).clamp(0., 1.);
        p.pic("gen/glow", q.x, q.y.min(fig.y) + fig.h * 0.012, fig.h * 0.3, fig.h * 0.085, 0x020405, 0.9 * near * fade);
    }
}

/// Why place `i` of the bar does nothing to somebody.
pub fn why(f: &Fight, i: usize, u: &Unit) -> &'static str {
    let (k, far) = (f.skills()[i], u.at.dist(f.at));
    match k.skill {
        Skill::Tumble => "Click the hex you want to land on.",
        _ if far > k.range() => "Out of reach.",
        Skill::Shoot if far == 1 => "Too close. Step back first.",
        Skill::Heave | Skill::Tongue if u.hunter.has(Gift::Shell) => "Nothing moves a shell.",
        Skill::Heave => "There is no room behind you.",
        Skill::Tongue if far == 1 => "It is beside you already.",
        Skill::Tongue if f.board.sees(f.at, u.at) => "There is no room beside you.",
        _ => "Something is in the way.",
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
    p.lens = (s.eye, s.zoom);

    // The night comes on turn by turn.
    let dark = (s.turn as f32 - 1. + s.since.min(1.)).max(0.) / f.night as f32;
    // Windows that are wider or taller see the same painting go on in the dark.
    p.backdrop(here.plate, 0., 0x3a4048);
    p.ground(here.plate);
    // Where the valley ends and its dark copy begins, both sink into the shade.
    let wider = p.view.x / 1600. - p.view.y / 900.;
    if wider > 0.01 {
        for (icon, x) in [(Icon::ShadeRight, -52.), (Icon::ShadeLeft, 38.), (Icon::ShadeRight, 1562.), (Icon::ShadeLeft, 1652.)] { p.glyph(icon, x, 450., 92., 912., 0x060d15, 1.) }
    } else if wider < -0.01 {
        for (icon, y) in [(Icon::ShadeBottom, -49.), (Icon::ShadeTop, 41.), (Icon::ShadeBottom, 859.), (Icon::ShadeTop, 949.)] { p.glyph(icon, 800., y, 1618., 92., 0x060d15, 1.) }
    }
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
    // What your plan throws, pushes or sends, whether or not it lives to tell.
    let flown = match plan.map(|p| p.act) { Some(a @ (Act::Use(..) | Act::Send(..))) => flights(f, a), _ => vec![] };
    // Until the title has gone the board keeps quiet.
    let intro = s.over.is_none() && s.turn == 1 && s.since < 3. && g.t < TITLE;
    // Nor does it speak when all is over.
    let quiet = intro || s.over.is_some();
    let light = ground_layer(p, g, f, s, &here, dark.min(1.));
    let red: Vec<Hex> = marks.iter().filter(|m| side(then, m.0) == CORAL).flat_map(|m| m.1.iter().copied()).collect();
    // What lands on you takes nothing: then the hex under you is only half as red.
    let spared = play && omen.loss <= 0 && omen.blows.values().any(|&n| n == 0);
    // Your plan does not change how the board is read, only what is on it.
    let base = next.unwrap_or(f);
    let hit: Vec<Hex> = base.units.iter().filter(|u| u.foe() && u.blow.is_some()).flat_map(|u| struck(base, u.id(), base.marks(u))).collect();
    let turned = Hex::all().filter(|h| hit.contains(h)).count() >= MOST;
    if !quiet {
        let stands: Vec<Hex> = reach.iter().map(|r| r.0).collect();
        borders(p, f, &stands, &red, turned, looked.and_then(|id| marks.iter().find(|m| m.0 == id)).map(|m| &m.1[..]), Some(then.at).filter(|_| spared), pulse);
    }
    // A great one stands on gold.
    for a in s.units.iter().filter(|a| a.heavy() && !a.friend && a.gone.is_none() && !a.down()) {
        p.glow(a.at.x, a.at.y, 330., GOLD, 0.55);
        p.pic("gen/hex", a.at.x, a.at.y, HEX.x * 1.12, HEX.y * 1.12, 0xffc84a, 0.55);
        for k in [1.12, 0.98] { p.pic("gen/ring", a.at.x, a.at.y, HEX.x * k, HEX.y * k, GOLD, 1.) }
    }
    scene::ground(p, g, f, s);
    if s.dusk < 0.5 && next.is_none() { f.tracks.iter().for_each(|&h| tracks(p, h, over == Some(h), g.now)) }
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

    under(p, s);

    // ---- everything that stands, back to front
    let mut stands: Vec<(f32, Stand)> = vec![];
    for h in Hex::all().filter(|&h| f.board.tile(h) == Tile::Rock) {
        stands.push((spot(h).y, Stand::Block(h)));
    }
    stands.extend(f.board.sites.iter().enumerate().map(|(i, &h)| (spot(h).y - 1., Stand::Site(i))));
    if let Some(q) = &s.stage.play {
        match q.scene {
            Scene::Sleeper => stands.push((spot(q.hexes[0]).y - 1., Stand::Old(q.hexes[0]))),
            _ => {}
        }
    }
    stands.extend(scene::stags(s).into_iter().map(|(at, now, face)| (at.y, Stand::Stag(at, now, face))));
    stands.extend(s.units.iter().map(|u| (s.depth(u), Stand::Actor(u))));
    stands.push((s.depth(&s.hero) + 0.5, Stand::Actor(&s.hero)));
    stands.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Nobody hides you or the one under the cursor: whoever stands before them lets you look through.
    let lead = s.units.iter().any(|a| a.heavy() && !a.down() && a.gone.is_none());
    let seen: Vec<(Vec2, f32)> = s.units.iter().filter(|a| over == Some(a.hex)).chain([&s.hero]).filter(|a| !a.down() && a.gone.is_none()).map(|a| (a.at + vec2(apart(s, a), 0.), tall(a, p.art))).collect();
    // A gust runs over trees and thorns from the left; stones do not care.
    let sway = |kind: &str, at: Vec2| if !kind.starts_with('t') { 0. } else {
        let t = g.now - at.x * 0.0025;
        ((t * 1.3 + at.y * 0.01).sin() * 0.012 + (t * 2.9).sin() * 0.006) * (0.6 + 0.4 * (t * 0.37).sin())
    };
    for (_, x) in stands {
        p.lie = Lie::Foot(match x {
            Stand::Block(h) | Stand::Old(h) => spot(h),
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
            Stand::Old(h) => scene::old(p, g, s, h, &light),
            Stand::Stag(at, now, face) => scene::stag(p, g, at, now, face, &light),
            Stand::Site(i) => site(p, g, f, s, i, pulse),
            Stand::Actor(a) => {
                let mut fig = puppet(a, g, p.art);
                (fig.light, fig.lamp) = (light.at(a.at, 0.95) * s.glare(a), light.lamp(a.at));
                // Tomorrow it will be somewhere else, or nowhere.
                if next.is_some_and(|n| if a.hero() { n.at != f.at } else { n.unit(a.id()).is_none_or(|u| u.at != a.hex) }) { fig.fade *= 1. - 0.88 * peek }
                // Two that change places are seen where they land.
                if swapped(then, f, a.who) { fig.fade *= 0.15 }
                if a.hero() && behind(then, f) { fig.fade *= 0.35 }
                shadow(p, a, &fig);
                if a.hero() && s.block > 0 { ward(p, vec2(fig.x, a.at.y - a.lift), s.block, pulse) }
                p.holes = seen.iter().filter(|e| e.0.y + 10. < a.at.y).map(|&(at, h)| {
                    let k = far(at).1 * p.lens.1;
                    p.lie = Lie::Foot(at);
                    (p.place(at.x, at.y + 24. - h * 0.66), if a.heavy() { vec2(48., h * 0.3) } else { vec2(64., h * 0.33) } * k, 0.26.lerp(1., s.dusk))
                }).collect();
                p.lie = Lie::Foot(a.at);
                let Some(h) = a.hunter.as_ref() else { fig.glow = (TEAL, 0.8); p.puppet(&fig); p.holes.clear(); continue };
                if a.gone.is_none() {
                    // Only yours, the great ones and the one under the cursor have an outline.
                    if a.friend { fig.glow = (TEAL, 0.8) } else if a.heavy() { fig.glow = (0xffd873, 1.) } else if lead {
                        // Beside a great one everybody else is quiet.
                        (fig.grey, fig.tint) = (fig.grey.max(0.2), blend(fig.tint, 0x000000, 0.12));
                    }
                    if over == Some(a.hex) && !a.down() { fig.glow = (if a.friend { TEAL } else if targets.contains(&a.hex) || foes.contains(&a.hex) { GOLD } else { BONE }, 1.) }
                    // Whom you can't aim at steps back while you aim.
                    if aim.is_some() && !targets.contains(&a.hex) && over != Some(a.hex) { (fig.grey, fig.tint) = (fig.grey.max(0.6), blend(fig.tint, 0x000000, 0.35)) }
                }
                dressed(p, &fig, h, a.crowned && a.gone.is_none());
                if s.dusk < 0.5 && f.unit(a.id()).is_some_and(|u| untouchable(f, u)) { shell(p, vec2(fig.x, a.at.y - a.lift), fig.h, g.now) }
                p.holes.clear();
                learned(p, s, a, &fig);
            }
        }
    }
    p.lie = Lie::Ground;
    // Bodies hide red hexes. The line shows through them.
    if !quiet && !turned { outline(p, &red, 0xff4a2c, 0.16) }
    if next.is_none() {
        scene::ghosts(p, g, then, s, ground, &light);
        if play { scene::pull(p, g, s) }
    }
    // Tomorrow, as if it were already here.
    if let Some(n) = next {
        for u in &n.units {
            let to = spot(u.at);
            let Some(a) = s.units.iter().find(|a| a.id() == u.id() && !a.down()).filter(|a| a.hex != u.at) else {
                if f.coming.iter().any(|h| h.id == u.id()) { comer(p, &u.hunter, u.at, 0.9 * peek, s) }
                continue
            };
            dots(p, (a.at, 0.), (to, 0.), if u.friend { TEAL } else { BONE }, 0.6 * peek, g.now);
            let mut ghost = Puppet { x: to.x, y: to.y + 24., fade: 0.92 * peek, light: light.at(to, 1.), glow: (if u.friend { TEAL } else { BONE }, 0.8), ..puppet(a, g, p.art) };
            ghost.face = if u.blow.is_some_and(|b| spot(u.at.step(b.dir)).x > to.x) { 1. } else { -1. };
            p.lie = Lie::Foot(to);
            dressed(p, &ghost, &u.hunter, false);
        }
        if n.at != f.at {
            let to = spot(n.at);
            p.lie = Lie::Foot(to);
            p.puppet(&Puppet { x: to.x, y: to.y + 24., fade: 0.92 * peek, glow: (TEAL, 0.8), ..puppet(&s.hero, g, p.art) });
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
    for &(_, a, b, high) in &flown {
        let (a, b) = (spot(a), spot(b));
        p.pic("gen/hex", b.x, b.y, HEX.x * 0.96, HEX.y * 0.96, GOLD, 0.2 + 0.1 * pulse);
        p.pic("gen/ring", b.x, b.y, HEX.x, HEX.y, GOLD, 1.);
        if high { arc(p, a, b, g.now) } else {
            p.line(a, b, 5., GOLD, 0.8);
            wedge(p, a.lerp(b, 0.62), 44., b - a, GOLD, 1.);
        }
    }
    if let (Some(plan), true) = (plan, now) { after(p, g, f, s, plan, &flown) }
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
    // Who comes out of the wood here.
    let next_one = over.and_then(|h| f.tracks.iter().position(|&t| t == h).and_then(|i| Some((f.coming.iter().rev().nth(i)?, h))));
    if let Some((n, h)) = next_one.filter(|n| now && then.at != n.1) { comer(p, n, h, 0.85, s) }
    if !quiet { numbers(p, g, f, s, plan, omen, now, over, next) }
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
            (Some(i), Some(u)) if i < BEAST && u.foe() => Some(Cmd::No(why(f, i, u))),
            (Some(i), _) => Some(Cmd::Aim(i)),
            (None, Some(u)) if u.friend => f.units.iter().filter(|u| u.friend).position(|o| o.id() == u.id()).map(|j| Cmd::Aim(BEAST + j)),
            (None, Some(_)) if foes.contains(&h) => Some(Cmd::Use(0, h)),
            (None, None) if f.sleeper() == Some(h) => Some(if foes.contains(&h) { Cmd::Use(0, h) } else { Cmd::No("Let it sleep, or come closer.") }),
            (None, Some(u)) => Some(Cmd::No(if f.ready(0) { why(f, 0, u) } else { "Not enough flames." })),
            _ if reach.iter().any(|r| r.0 == h) => Some(Cmd::Walk(h)),
            _ if h == f.at || matches!(f.board.tile(h), Tile::Rock | Tile::Water | Tile::Pit) => None,
            _ => Some(Cmd::No(if f.route(h).is_none() { "No way there." } else { "Too far for this turn." })),
        };
    }
    // What the ground does, for whoever wonders.
    if let Some(h) = over.filter(|&h| f.unit_at(h).is_none() && h != f.at && aim.is_none() && g.refusal.is_none()) {
        p.tip = match f.board.tile(h) {
            _ if let Some(t) = scene::tip(f, h) => Some(t),
            // Its card says it.
            _ if next_one.is_some() => None,
            Tile::Thorn => Some(("Brambles".into(), format!("They take {THORN} HP from whoever enters."))),
            Tile::Water => Some(("Deep water".into(), format!("Whoever is pushed in loses {WATER} HP and its blow."))),
            Tile::Rock => Some(("Rock".into(), format!("Stops steps and shots. Whoever is pushed into it loses {SLAM} HP."))),
            Tile::Ice => Some(("Ice".into(), "Whoever is pushed here slides on.".into())),
            Tile::Pit => Some(("A pit".into(), format!("Whoever is pushed in is gone. A great one loses {FALL} HP and hangs on."))),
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
    prizes(p, f, s);
    scene::rear(p, f, s);
    if let Some(u) = over.and_then(|h| f.unit_at(h)) { card(p, f, then, omen, u) } else if let Some((n, h)) = next_one { card(p, f, then, omen, &Unit::new(n.clone(), h, false)) }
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
    p.glow(at.x, at.y, 980. + 24. * (t * 1.3).sin(), 0xffe6a8, 0.4);
    for i in 0..9 {
        let turn = i as f32 * 0.698 + t * 0.05;
        let d = Vec2::from_angle(turn);
        p.stamp("gen/glow", None, at.x + d.x * 230., at.y + d.y * 190., 560., 56., turn, 0xfff3cf, 0.24 + 0.08 * (t * 0.9 + i as f32 * 2.1).sin());
    }
    p.lie = Lie::Ground;
}
/// Footprints that come out of the wood and stop on this hex.
fn tracks(p: &mut Canvas, h: Hex, looked: bool, t: f32) {
    let c = spot(h);
    let from = if h.0 > 5 { vec2(1., -0.12) } else if h.1 == 0 { vec2(0.25, -1.) } else if h.1 == ROWS - 1 { vec2(0.25, 1.) } else { vec2(1., 0.) }.normalize();
    p.pic("gen/hex", c.x, c.y, HEX.x * 0.96, HEX.y * 0.96, 0x241408, if looked { 0.34 } else { 0.2 });
    p.pic("gen/ring", c.x, c.y, HEX.x * 0.96, HEX.y * 0.96, 0xffb45a, if looked { 1. } else { 0.7 });
    // One after the other they come alight.
    let step = (t * 2.2) % 7.;
    for i in 0..3 {
        let (k, side) = (i as f32, if i % 2 == 0 { 1. } else { -1. });
        let at = c + from * (44. - 42. * k) + from.perp() * side * 15.;
        paw(p, at, -from, blend(0x1a0f08, 0xffa03c, (1. - (step - k * 1.2).abs()).max(0.)));
    }
}
/// One print, its toes along `d`.
fn paw(p: &mut Canvas, at: Vec2, d: Vec2, c: u32) {
    let side = d.perp();
    p.glyph(Icon::Dot, at.x - d.x * 5., at.y - d.y * 5., 23., 18., c, 0.95);
    for (i, up) in [(-1.5, 6.), (-0.5, 12.), (0.5, 12.), (1.5, 6.)] {
        let q = at + d * up + side * i * 7.5;
        p.glyph(Icon::Dot, q.x, q.y, 9.5, 9., c, 0.95);
    }
}
/// Somebody who is still in the wood, where it will step out.
fn comer(p: &mut Canvas, h: &Hunter, at: Hex, a: f32, s: &Show) {
    let c = spot(at);
    let (sheet, size) = wear(h, p.art);
    p.lie = Lie::Foot(c);
    let f = Puppet { sheet, x: c.x, y: c.y + 24., h: size * 0.87, face: if c.x > s.hero.at.x { -1. } else { 1. }, fade: a, glow: (0xffb45a, 0.9), ..default() };
    dressed(p, &f, h, false);
    p.lie = Lie::Ground;
}
/// Everything your plan throws, pushes or sends: who, from where, to where, and whether through the air.
fn flights(f: &Fight, a: Act) -> Vec<(Who, Hex, Hex, bool)> {
    f.clone().act(a).unwrap_or_default().into_iter().filter_map(|e| match e {
        Event::Leap(w, a, b) => Some((w, a, b, true)),
        Event::Shove(w, a, b, _) if a != b => Some((w, a, b, false)),
        Event::Walk(w @ Who::Unit(_), way) => Some((w, way[0], *way.last()?, false)),
        _ => None,
    }).collect()
}
/// The way something flies, in dots that run along it.
fn arc(p: &mut Canvas, a: Vec2, b: Vec2, t: f32) {
    let high = 60. + a.distance(b) * 0.28;
    for i in 0..11 {
        let k = (i as f32 + (t * 1.8).fract()) / 11.;
        let foot = a.lerp(b, k);
        p.lie = Lie::Foot(foot);
        let y = foot.y - 34. * (1. - k) - high * (k * std::f32::consts::PI).sin();
        for (w, c) in [(17., INK), (12., GOLD)] { p.glyph(Icon::Dot, foot.x, y, w, w, c, (k * 8.).min(1.)) }
    }
    p.lie = Lie::Ground;
}
/// The shield round you, wider with everything it holds.
fn ward(p: &mut Canvas, at: Vec2, block: i32, pulse: f32) {
    let k = 0.86 + 0.05 * block.min(8) as f32;
    p.shine("gen/wave", at - vec2(0., 58.), 158. * k, 212. * k, 0., TEAL, 0.62 + 0.18 * pulse);
    p.glow(at.x, at.y - 40., 220. * k, TEAL, 0.24);
}
/// Nothing gets through to a great one that has not done its deed yet: gold light closes round it.
fn shell(p: &mut Canvas, at: Vec2, h: f32, t: f32) {
    let c = at - vec2(0., h * 0.33);
    let w = h * if h > 300. { 0.86 } else { 0.98 };
    p.glow(c.x, c.y, w * 1.25, 0xffd873, 0.1);
    p.shine("gen/wave", c, w, w * 0.92, 0., 0xffd873, 0.42 + 0.1 * (t * 2.6).sin());
    for i in 0..5 {
        // Glints that run round it.
        let d = Vec2::from_angle(t * 0.8 + i as f32 * 1.2566);
        p.shine("gen/glow", c + d * vec2(w, w * 0.92) * 0.46, 70., 16., d.to_angle() + 1.5708, 0xfff3cf, 0.8);
    }
}
/// From so many red hexes on it is easier to show where nothing hits.
const MOST: usize = 16;
/// Where you can go, and what will be hit. `looked` belongs to the one under the cursor, and `pale` is a red hex on which nothing hurts you.
#[expect(clippy::too_many_arguments)]
fn borders(p: &mut Canvas, f: &Fight, reach: &[Hex], red: &[Hex], turned: bool, looked: Option<&[Hex]>, pale: Option<Hex>, pulse: f32) {
    let full = |p: &mut Canvas, name: &str, h: Hex, k: f32, c: u32, a: f32| p.pic(name, spot(h).x, spot(h).y, HEX.x * k, HEX.y * k, c, a);
    for h in Hex::all().filter(|h| red.contains(h)) {
        let hole = !f.board.tile(h).stands();
        if turned {
            full(p, "gen/hex", h, 1., 0x8a1610, if hole { 0.12 } else { 0.42 });
            if !hole { full(p, "ui/danger", h, 1., 0xff3d22, 0.26) }
            continue;
        }
        let a = if hole { 0.3 } else if pale == Some(h) { 0.3 } else { 0.72 } * if looked.is_some_and(|l| !l.contains(&h)) { 0.4 } else { 1. };
        full(p, "ui/danger", h, 1., 0xff3d22, a);
        for d in (0..6).filter(|&d| !red.contains(&h.step(d))) { full(p, &format!("gen/bank{d}"), h, 1., 0xff2a10, 0.4) }
    }
    if turned {
        // Where you are safe shines.
        let safe: Vec<Hex> = reach.iter().copied().chain([f.at]).filter(|h| !red.contains(h)).collect();
        outline(p, red, 0xf02a12, 1.);
        for &h in &safe {
            full(p, "gen/hex", h, 1., 0xffe9a8, 0.3 + 0.16 * pulse);
            full(p, "gen/ring", h, 0.95, GOLD, 0.9);
        }
        return outline(p, &safe, 0xffd45a, 1.);
    }
    for &h in reach { full(p, "gen/hex", h, 1., DEEP, 0.11) }
    outline(p, reach, DEEP, 1.);
    outline(p, red, 0xf02a12, 1.);
}
/// Whether your walk ends behind your own back, so that you would hide where you go.
fn behind(then: &Fight, f: &Fight) -> bool {
    let way = spot(then.at) - spot(f.at);
    way.y < -9. && way.y > -HEX.y * 1.6 && way.x.abs() < HEX.x * 0.6
}
/// Whether your plan puts you on the hex of a beast, and the beast on yours.
fn swapped(then: &Fight, f: &Fight, who: Who) -> bool {
    then.at != f.at && f.unit_at(then.at).is_some_and(|u| who == Who::Hero || who == Who::Unit(u.id()))
}
/// Whoever your plan moves, as a ghost at the place where it ends.
fn after(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, plan: &Plan, flown: &[(Who, Hex, Hex, bool)]) {
    for (i, &(who, _, to, _)) in flown.iter().enumerate() {
        // Only where it comes to rest.
        if flown[i + 1..].iter().any(|n| n.0 == who) { continue }
        let Some(a) = s.units.iter().find(|a| a.who == who && !a.down()) else { continue };
        let to = spot(to);
        p.lie = Lie::Foot(to);
        dressed(p, &Puppet { x: to.x, y: to.y + 24., fade: if swapped(&plan.after, f, who) { 0.95 } else { 0.75 }, light: Vec3::ONE, glow: (GOLD, 0.9), ..puppet(a, g, p.art) }, a.hunter.as_ref().unwrap(), false);
    }
    if plan.after.at != f.at {
        let to = spot(plan.after.at);
        p.lie = Lie::Foot(to);
        // The shield of a walk grows before your eyes.
        if plan.after.block > 0 { ward(p, to, plan.after.block, 0.5) }
        p.puppet(&Puppet { x: to.x, y: to.y + 24., fade: if swapped(&plan.after, f, Who::Hero) || behind(&plan.after, f) { 0.95 } else { 0.6 }, glow: (TEAL, 0.8), ..puppet(&s.hero, g, p.art) });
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
    l.lamps.extend(s.rings.iter().filter(|r| r.age >= 0.).map(|r| (r.at, r.size * 1.5, 1.9 * (1. - r.age / 0.5).max(0.), if r.col == GOLD { 0xff9e50 } else { r.col })));
    l.lamps.extend(s.bolts.iter().filter(|b| b.age >= 0.).map(|b| {
        let (r, k, c) = match b.kind { Shot::Moon => (300., 1.5, 0xb58cff), Shot::Dust => (300., 1.3, 0xe3b6ff), Shot::Arrow => (170., 0.5, 0xffe9b8), Shot::Light => (420., 1.6, 0xffb04a), Shot::Tongue => (1., 0., 0) };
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
                // Flat, so that whoever stands in it keeps its feet, and what is painted on the ground stays in sight.
                full(p, "gen/hex", h, 1., 0x1c1408, 0.42);
                let turn = salt(h, 11) % 2 == 0;
                p.stamp("kit/hollow-bramble", Some(if turn { Rect { min: vec2(512., 0.), max: vec2(0., 390.) } } else { Rect::new(0., 0., 512., 390.) }), spot(h).x, spot(h).y, HEX.x * 1.02, HEX.y * 1.03, 0., WHITE, 1.);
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
            _ => {}
        }
    }
    for a in s.units.iter().chain([&s.hero]).filter(|a| a.gone.is_none()) {
        let fig = puppet(a, g, p.art);
        p.lie = Lie::Foot(a.at);
        p.shade(&Puppet { lamp: l.lamp(a.at), ..fig }, a.at.y + 14., 0.8);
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
/// What hangs at somebody's feet.
struct Tag {
    at: Vec2,
    hp: i32,
    /// What the turn or your plan makes of it.
    to: i32,
    rim: u32,
    loss: u32,
    /// What it has learned, besides the trait you see on its body.
    gifts: Vec<Gift>,
    sick: bool,
    /// Your shield, or the pride of a great one.
    block: i32,
    you: Option<usize>,
    /// Over its owner's head, for when there is no room at the feet.
    top: Option<Vec2>,
    big: f32,
}
impl Tag {
    /// The signs before the number, and the number.
    fn wide(&self) -> f32 {
        let signs = self.gifts.len() as f32 * 27. + self.sick as i32 as f32 * 26. + if self.block > 0 { if self.you.is_some() { 50. } else { 28. } } else { 0. } + self.you.map_or(0., |_| 36.);
        (signs + if self.to == self.hp { if self.hp > 9 { 34. } else { 22. } } else { 86. }) * self.big + 12.
    }
    fn draw(&self, p: &mut Canvas) {
        let (k, w) = (self.big, self.wide());
        let c = if self.to > self.hp { 0xa7e58a } else { self.loss };
        pill(p, self.at, w, 34. * k, if self.to == self.hp { self.rim } else { c });
        let (mut x, y) = (self.at.x - w * 0.5 + 6., self.at.y);
        if let Some(class) = self.you {
            portrait(p, class, x + 8. * k, y, 50. * k);
            x += 36. * k;
        }
        if self.block > 0 {
            p.glyph(Icon::Shield, x + 13. * k, y, 30. * k, 30. * k, if self.you.is_some() { TEAL } else { GOLD }, 1.);
            if self.you.is_some() { p.cap(x + 36. * k, y - 1., 21. * k, TEAL, self.block) }
            x += if self.you.is_some() { 50. } else { 28. } * k;
        }
        if self.sick { sign(p, Gift::Venom, x + 13. * k, y, 25. * k, 1.); x += 26. * k }
        for &g in &self.gifts { sign(p, g, x + 13. * k, y, 27. * k, 1.); x += 27. * k }
        if self.to == self.hp { return p.cap((x + self.at.x + w * 0.5 - 6.) * 0.5, y - 1., 25. * k, BONE, self.hp) }
        p.cap(x + 14. * k, y - 1., 21. * k, MILK, self.hp);
        p.arrow(x + 41. * k, y, 17. * k, 0., c, 1.);
        if self.to == 0 { p.glyph(Icon::Skull, x + 69. * k, y, 31. * k, 31. * k, c, 1.) } else { p.cap(x + 69. * k, y - 1., 27. * k, c, self.to) }
    }
}
/// Tags that touch each other or lie on somebody move apart sideways, but stay by their owner. `bodies` are the ones in front: the middle, half the width and how high they reach.
fn part(all: &mut [Tag], bodies: &[(Vec2, f32, f32)]) {
    let home: Vec<Vec2> = all.iter().map(|t| t.at).collect();
    for _ in 0..8 {
        for i in 0..all.len() {
            let w = all[i].wide() * 0.5;
            for &(c, half, _) in bodies.iter().filter(|b| b.0.y > home[i].y + 20. && b.0.y - home[i].y < b.2) {
                let d = all[i].at.x - c.x;
                if d.abs() < w + half { all[i].at.x += if d < 0. { -4. } else { 4. } }
            }
            for j in 0..i {
                let (d, need) = (all[i].at - all[j].at, w + all[j].wide() * 0.5 + 12.);
                if d.y.abs() > 42. || d.x.abs() >= need { continue }
                let by = (need - d.x.abs()) * 0.5 * if d.x < 0. { -1. } else { 1. };
                all[i].at.x += by;
                all[j].at.x -= by;
            }
        }
        for (t, h) in all.iter_mut().zip(&home) { t.at.x = t.at.x.clamp(h.x - 52., h.x + 52.).clamp(t.wide() * 0.5 + 10., 1590. - t.wide() * 0.5) }
    }
}
/// A trait, as it looks on every page.
pub fn sign(p: &mut Canvas, g: Gift, x: f32, y: f32, s: f32, a: f32) {
    p.pic("gen/glow", x, y, s * 1.7, s * 1.5, 0x05090d, 0.55 * a);
    p.pic(&format!("icons/{}", gift_icon(g)), x, y, s * 1.14, s * 1.14, WHITE, a);
}
/// One number at everybody's feet, and over the heads only what helps you to choose: who takes double, who takes nothing, and what the wood learns from a death.
#[expect(clippy::too_many_arguments)]
fn numbers(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, plan: Option<&Plan>, omen: &Omen, now: bool, over: Option<Hex>, next: Option<&Fight>) {
    p.lie = Lie::Page;
    let then = plan.map_or(f, |p| &p.after);
    let foot = |at: Vec2| far(at + vec2(0., 47.)).0;
    let you = Some(f.hero.class as usize);
    let place = |a: &Actor| if now && swapped(then, f, a.who) { spot(then.unit(a.id()).map_or(f.at, |u| u.at)) } else { a.at + vec2(apart(s, a), 0.) };
    let dies = |id: u32| omen.dies.iter().any(|d| d.0 == id);
    let mut tags = vec![];
    if let Some(n) = next {
        for u in n.units.iter().filter(|u| u.up()) {
            tags.push(Tag { at: foot(spot(u.at)), hp: u.hp, to: u.hp, rim: if u.crowned { GOLD } else if u.friend { TEAL } else { 0xc8402a }, loss: GOLD, gifts: vec![], sick: u.poison > 0, block: untouchable(n, u) as i32, you: None, top: None, big: 1. });
        }
        tags.push(Tag { at: foot(spot(n.at)), hp: n.hero.hp, to: n.hero.hp, rim: TEAL, loss: CORAL, gifts: vec![], sick: n.poison > 0, block: 0, you, top: None, big: 1.08 });
        part(&mut tags, &[]);
        return tags.iter().for_each(|t| t.draw(p));
    }
    for a in s.units.iter().filter(|a| a.gone.is_none() && !a.down() && !s.aside(a)) {
        let (u, here) = (then.unit(a.id()), f.unit(a.id()));
        tags.push(Tag {
            at: foot(place(a)), hp: a.hp, to: if !now { a.hp } else if dies(a.id()) { 0 } else { (u.map_or(0, |u| u.hp) - omen.hurt.get(&a.id()).copied().unwrap_or(0)).max(0) },
            rim: if a.crowned { GOLD } else if a.friend { TEAL } else { 0xc8402a }, loss: if a.friend { CORAL } else { GOLD },
            gifts: a.hunter.iter().flat_map(|h| h.learned()).filter(|_| !a.friend).collect(), sick: here.is_some_and(|u| u.poison > 0),
            block: here.is_some_and(|u| untouchable(f, u)) as i32, you: None, top: Some(head(p, a) - vec2(0., 18.)), big: if a.heavy() { 1.22 } else { 1. },
        });
        if a.dazed {
            let c = head(p, a);
            pill(p, c - vec2(0., 14.), 38., 38., 0xa58ad0);
            p.glyph(Icon::Sleep, c.x, c.y - 14. + (g.now * 3.).sin() * 2., 32., 32., 0xe8d8ff, 1.);
        }
    }
    let hero = plan.filter(|p| p.after.at != f.at).map_or(s.hero.at + vec2(apart(s, &s.hero), 0.), |p| spot(p.after.at));
    let kept = if !now { s.hero.hp } else if omen.dead { 0 } else { s.hero.hp - omen.loss };
    if !s.hero.down() && !s.aside(&s.hero) {
        let block = if now { then.block } else { s.block };
        tags.push(Tag { at: foot(hero), hp: s.hero.hp, to: kept.min(s.hero.max_hp), rim: TEAL, loss: CORAL, gifts: vec![], sick: s.dusk < 0.5 && f.poison > 0, block, you, top: None, big: 1.08 });
    }
    let bodies: Vec<(Vec2, f32, f32)> = s.units.iter().filter(|a| a.gone.is_none() && !a.down()).map(|a| { let (at, k) = far(place(a)); (at, tall(a, p.art) * 0.24 * k, tall(a, p.art) * 0.5 * k) }).chain([(far(hero).0, 30., 180. * far(hero).1)]).collect();
    part(&mut tags, &bodies);
    // Nobody's number lies on you.
    let (you, k) = far(hero);
    for t in tags.iter_mut().filter(|t| t.you.is_none() && !s.hero.down()) {
        if (t.at.x - you.x).abs() < t.wide() * 0.5 + 24. * k && (you.y - 165. * k..you.y + 8.).contains(&t.at.y) && let Some(top) = t.top { t.at = top }
    }
    // Yours last, so that nothing lies on it.
    for t in &tags { t.draw(p) }
    if !now { return }
    let actor = |id: u32| s.units.iter().find(|a| a.id() == id);
    // The skill you hold, the one under the cursor, or your attack when it is on somebody.
    let held = g.aim.or_else(|| bar(f).into_iter().find(|b| p.inside(b.1, 850., b.2, b.2)).map(|b| b.0));
    let (slot, on) = match plan.map(|p| p.act) { Some(Act::Use(i, h)) => (Some(i), Some(h)), _ => (held.filter(|&i| i < BEAST), None) };
    for (id, w, double) in slot.map(|i| answers(f, i, on)).unwrap_or_default() {
        let Some(c) = actor(id).map(|a| head(p, a) - vec2(0., 22.)) else { continue };
        let c = vec2(c.x, c.y.max(60.));
        if double {
            pill(p, c, 92., 40., GOLD);
            crate::night::emblem(p, w, c.x - 25., c.y, 42., 1.);
            p.cap(c.x + 21., c.y - 1., 28., GOLD, "x2");
        } else if f.unit(id).is_some_and(|u| untouchable(f, u)) {
            pill(p, c, 208., 40., GOLD);
            p.glyph(Icon::Shield, c.x - 86., c.y, 34., 34., GOLD, 1.);
            p.cap(c.x + 16., c.y - 1., 21., BONE, "Nothing hurts it");
        } else {
            // It holds off the blow. But perhaps the fire on it does something, and perhaps nothing does.
            let fire = w != Way::Fire && f.skills()[slot.unwrap()].has(Gift::Ember) && f.unit(id).is_some_and(|u| u.hunter.takes(Way::Fire) > 0 && !f.burning(u.at));
            let end = |f: &Fight, o: &Omen| f.unit(id).map(|u| (u.hp - o.hurt.get(&id).copied().unwrap_or(0), u.at, u.dazed, o.dies.iter().any(|d| d.0 == id)));
            let idle = plan.is_some_and(|p| end(&p.after, &p.omen) == end(f, &g.omen));
            let half = if idle { 92. } else if fire { 64. } else { 41. };
            pill(p, c, half * 2., 40., 0x8b979b);
            crate::night::emblem(p, w, c.x - half + 21., c.y, 38., 0.6);
            p.glyph(Icon::Shield, c.x - half + 62., c.y, 34., 34., 0xc3ccce, 1.);
            if idle { p.cap(c.x + 38., c.y - 1., 21., BONE, "No effect") } else if fire { crate::night::emblem(p, Way::Fire, c.x + half - 21., c.y, 38., 1.) }
        }
    }
    // Every death is a lesson: how it dies, and what its place will be born with.
    let by_you: Vec<_> = then.dead.iter().skip(f.dead.len()).map(|d| (d.0.id, d.1)).collect();
    // Many deaths at once are skulls at their feet, and the cursor asks for the lesson.
    let few = omen.dies.len() < 3;
    for (id, w, told) in by_you.into_iter().map(|d| (d.0, d.1, true)).chain(omen.dies.iter().map(|d| (d.0, d.1, false))) {
        let Some(a) = actor(id).filter(|a| told || few || over == Some(a.hex)) else { continue };
        // What your click does is said in words.
        let c = head(p, a) + far(place(a)).0 - far(a.at).0 - vec2(0., if slot.is_some() { 68. } else { 24. });
        let (c, half) = (vec2(c.x, c.y.max(60.)), if told { 88. } else { 52. });
        pill(p, c, half * 2. + 4., 44., 0xc79a50);
        crate::night::emblem(p, w, c.x - half + 16., c.y, 48., 1.);
        if told { p.cap(c.x, c.y - 1., 21., BONE, "teaches") } else { p.arrow(c.x, c.y, 24., 0., GOLD, 1.) }
        sign(p, w.gift(), c.x + half - 18., c.y, 42., 1.);
    }
}
