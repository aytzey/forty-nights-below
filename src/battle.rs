//! The board, the figures on it and the few things you need to know.
use crate::{game::*, life, paint::*, show::{*, fx::*}};
use crate::kit::*;
use nights_rules::*;
pub mod scene;

/// The place, and the colour of what drifts through its air.
fn place(f: &Fight) -> (&'static str, u32) {
    match if f.board.goal == Goal::Hart { 4 } else { f.board.place } {
        0 => ("hollow", 0xe0a03c),
        1 => ("grotto", 0x8fe8d4),
        2 => ("frost", 0xe8efff),
        3 => ("brink", 0xb9a4ff),
        _ => ("heart", 0xffc46a),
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
fn crown(h: Option<&Hunter>) -> f32 {
    h.map_or(0.9, |h| [0.66, 0.74, 0.84, 0.76, 0.68, 0.62, 0.92][h.body as usize])
}
/// The learned skill a new one would replace.
pub fn weakest(f: &Fight) -> usize {
    (0..f.hero.learned.len()).min_by_key(|&i| f.hero.learned[i].gifts()).unwrap_or(0)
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
    ["thorns", "tooth", "acorn", "thread", "honey", "mirror", "horn", "dial"][r as usize]
}
pub fn title(h: &Hunter) -> String {
    if h.body == Body::Hart {
        return format!("Level {}", h.level);
    }
    let stage = ["", "", "Old "][h.stage()];
    format!("Level {} {stage}{}", h.level, if stage.is_empty() { h.body.name().to_string() } else { h.body.name().to_lowercase() })
}

/// How big a hunter is painted. The leader towers over the rest.
fn tall(a: &Actor, art: &Art) -> f32 {
    a.hunter.as_ref().map_or(0., |h| wear(h, art).1) * if a.crowned { 1.24 } else { 1. }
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
fn shadow(p: &mut Canvas, a: &Actor, wide: f32) {
    let k = 1. - (a.lift / 200.).min(0.5);
    let fade = a.gone.map_or(1., |g| 1. - (g.1 / 0.5).min(1.));
    p.glyph(Icon::Dot, a.at.x + a.lunge.x * 0.6, a.at.y + 22., wide * k, wide * 0.3 * k, 0x030608, 0.42 * fade);
}

pub fn draw(p: &mut Canvas, g: &Game, f: &Fight) {
    let Some(s) = &g.show else { return };
    // While the night plays, the ground is still the one before it.
    let late = (s.stage.tiles != f.board.tiles).then(|| { let mut o = f.clone(); o.board.tiles.clone_from(&s.stage.tiles); o });
    let f = late.as_ref().unwrap_or(f);
    let (ground, air) = place(f);
    let idle = g.idle() && g.menu.is_none();
    let ask = idle && !f.kneeling.is_empty();
    let play = idle && !ask;
    let shake = if g.save.still { 0. } else { s.shake * s.shake * 9. };
    p.off = s.cam + vec2((g.now * 91.).sin(), (g.now * 77.).cos()) * shake;
    p.lens = (far(s.eye).0, s.zoom);

    // The night comes on turn by turn.
    let dark = (s.turn as f32 - 1. + s.since.min(1.)).max(0.) / f.night as f32;
    // Windows that are wider or taller see the same painting go on in the dark.
    p.backdrop(&format!("kit/{ground}-plate"), 0., 0x3a4048);
    p.ground(&format!("kit/{ground}-plate"));
    p.lie = Lie::Ground;
    let mouse = near(p.mouse);
    for i in 0..3 {
        let x = ((g.now * 0.011 + i as f32 * 0.37).fract() * 2600.) - 500.;
        p.glyph(Icon::Dot, x, 330. + 150. * i as f32, 900., 330., 0x050b10, 0.1);
    }
    p.glow(s.hero.at.x, s.hero.at.y - 10., 620., 0xffd9a0, 0.1 + 0.12 * dark.min(1.) + 0.06 * s.dusk);

    // ---- the ground
    let aim = g.aim.filter(|_| play);
    // A painted body counts as the hunter itself, the front one first.
    let mut bodies: Vec<&Actor> = s.units.iter().filter(|a| a.gone.is_none() && !a.down()).collect();
    bodies.sort_by(|a, b| b.at.y.total_cmp(&a.at.y));
    let on = |a: &&Actor| {
        let (at, k) = far(a.at);
        let (h, d) = (tall(a, p.art) * crown(a.hunter.as_ref()), (p.mouse - at) / k);
        d.x.abs() < 34. && (24. - h * 0.88..24.).contains(&d.y)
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
    let light = ground_layer(p, g, f, s, ground, dark.min(1.), &marks, &reach);
    scene::ground(p, g, f, s);
    for h in Hex::all() {
        let c = spot(h);
        let hex = |p: &mut Canvas, name: &str, k: f32, col: u32, a: f32| p.pic(name, c.x, c.y, HEX.x * k, HEX.y * k, col, a);
        if f.board.tile(h) == Tile::Rock {
            continue;
        }
        if h.dist(f.at) <= reached {
            hex(p, "gen/hex", 0.97, TEAL, 0.05);
        }
        if targets.contains(&h) {
            hex(p, "gen/hex", 0.97, GOLD, 0.1 + 0.08 * pulse);
            hex(p, "gen/ring", 0.98, GOLD, 0.95);
        }
        if shaken && (1..=quake).contains(&h.dist(f.at)) {
            hex(p, "gen/ring", 0.97, GOLD, 0.6);
        }
        for m in marks.iter().filter(|m| m.1.contains(&h)) {
            let k = ease(m.2 / 0.25);
            // Brighter for the hunter you look at.
            let lit = if looked.is_some_and(|id| id != m.0) { 0.4 } else { 1. } * k;
            p.glyph(Icon::Claw, c.x, c.y, 46., 38., if side(then, m.0) == CORAL { 0xffa184 } else { TEAL }, 0.8 * lit);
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
        // The running dark: gone, and gone after this turn.
        let next = f.swallowed().1;
        if (h.0 as f32) < s.gone - 0.02 {
            hex(p, "gen/hex", 1.12, 0x04060c, 0.93 * (s.gone - h.0 as f32).min(1.));
        } else if h.0 < next {
            hex(p, "gen/hex", 0.99, 0x3b2a78, 0.42 + 0.1 * pulse);
            hex(p, "gen/ring", 0.98, 0xa48bff, 0.75);
        }
        // You can still step into it, at a price.
        if h.0 < next && reach.iter().any(|r| r.0 == h) {
            hex(p, "gen/ring", 0.86, TEAL, 0.75);
            if f.hero.hp <= f.swallow_loss() {
                p.glyph(Icon::Skull, c.x, c.y, 30., 30., BONE, 0.8);
            }
        }
    }
    if let Some(h) = over
        && f.board.tile(h) != Tile::Rock
    {
        let c = spot(h);
        let can = reach.iter().any(|r| r.0 == h) || targets.contains(&h) || foes.contains(&h);
        p.pic("gen/ring", c.x, c.y, HEX.x, HEX.y, if can { GOLD } else { FAINT }, if can { 0.9 } else { 0.6 });
        if f.unit_at(h).is_some() {
        } else if aim.is_none() && reach.iter().any(|r| r.0 == h) {
            let path = f.route(h).unwrap().1;
            for w in path.windows(2) {
                let (a, b) = (spot(w[0]), spot(w[1]));
                for k in [0.35, 0.7, 1.] {
                    let d = a.lerp(b, k);
                    p.glyph(Icon::Dot, d.x, d.y, 9., 7., GOLD, 0.9);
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
    if matches!(f.board.goal, Goal::Seed | Goal::Cage | Goal::Flight) {
        stands.push((spot(f.board.gate).y - 1., Stand::Gate));
    }
    stands.extend(f.board.sites.iter().enumerate().map(|(i, &h)| (spot(h).y - 1., Stand::Site(i))));
    stands.extend(s.hares.iter().map(|&h| (spot(h).y - 1., Stand::Hare(h))));
    stands.extend(s.chests.iter().map(|&h| (spot(h).y - 1., Stand::Chest(h, true))).chain(s.opened.iter().map(|&h| (spot(h).y - 2., Stand::Chest(h, false)))));
    if let Some(q) = &s.stage.play {
        match q.scene {
            Scene::Sleeper => stands.push((spot(q.hexes[0]).y - 1., Stand::Old(q.hexes[0]))),
            Scene::Burrow => stands.push((spot(q.hexes[0]).y - 3., Stand::Hole(q.hexes[0]))),
            _ => {}
        }
    }
    stands.extend(scene::stags(s).into_iter().map(|(at, now, face)| (at.y, Stand::Stag(at, now, face))));
    // Whoever is eating stands in a light of its own.
    let eating = s.meal.as_ref().filter(|m| m.1.is_some()).map(|m| m.0);
    stands.extend(s.units.iter().filter(|u| eating != Some(u.id())).map(|u| (u.at.y, Stand::Actor(u))));
    stands.push((s.hero.at.y + 0.5, Stand::Actor(&s.hero)));
    stands.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut covered = false;
    let seed = s.carrying && s.over.is_none() && f.board.goal == Goal::Seed;
    // A gust runs over trees and thorns from the left; stones do not care.
    let sway = |kind: &str, at: Vec2| if !kind.starts_with('t') { 0. } else {
        let t = g.now - at.x * 0.0025;
        ((t * 1.3 + at.y * 0.01).sin() * 0.012 + (t * 2.9).sin() * 0.006) * (0.6 + 0.4 * (t * 0.37).sin())
    };
    for (_, x) in stands {
        p.lie = Lie::Foot(match x {
            Stand::Hare(h) | Stand::Chest(h, _) | Stand::Block(h) | Stand::Bush(h, _) | Stand::Old(h) | Stand::Hole(h) => spot(h),
            Stand::Gate => spot(f.board.gate),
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
                p.lit(&format!("kit/{ground}-{kind}"), q.x, q.y + 46. - w * tall * 0.5, w, w * tall, k / 7 % 2 == 0 && kind != "stone", light.at(c, 0.62) * up, light.lamp(c), sway(kind, c));
            }
            Stand::Bush(h, n) => {
                let (c, k) = (spot(h), salt(h, 11 + n as u64));
                let (kind, w, tall, y) = [(["thorn1", "thorn2"][k % 2], 168., [0.62, 0.55][k % 2], 27.), ("thorn3", 156., 0.43, 49.)][n];
                p.lit(&format!("kit/{ground}-{kind}"), c.x + (k / 5 % 14) as f32 - 7., c.y + y - w * tall * 0.5, w, w * tall, k / 3 % 2 == 0, light.at(c, 0.62), light.lamp(c), sway(kind, c));
            }
            Stand::Old(h) => scene::old(p, g, s, h, &light),
            Stand::Hole(h) => scene::hole(p, g, s, h, &light),
            Stand::Stag(at, now, face) => scene::stag(p, g, at, now, face, &light),
            Stand::Gate => {
                let c = spot(f.board.gate);
                let open = s.carrying || f.board.goal == Goal::Flight;
                if open {
                    p.glow(c.x, c.y - 40., 330., 0xffc75a, 0.35 + 0.1 * pulse);
                }
                p.pic(if open { "props/gate-open" } else { "props/gate-shut" }, c.x, c.y - 66., 183., 218., WHITE, 1.);
            }
            Stand::Site(i) => site(p, g, f, s, i, pulse),
            Stand::Chest(h, shut) => {
                let c = spot(h);
                p.glyph(Icon::Dot, c.x, c.y + 16., 92., 26., 0x030608, 0.5);
                if shut { p.glow(c.x, c.y - 14., 170. + 20. * pulse, GOLD, 0.35) }
                let (w, tall) = if shut { (84., 82.) } else { (72., 85.) };
                p.lit(if shut { "props/chest" } else { "props/chest-open" }, c.x, c.y + 26. - tall * 0.5, w, tall, false, light.at(c, 1.), light.lamp(c), 0.);
            }
            Stand::Hare(h) => {
                let c = spot(h);
                let scared = marks.iter().any(|m| m.1.contains(&h)) && s.dusk < 0.5;
                let came = (s.hopped / 0.42).min(1.);
                let mut hare = Puppet {
                    sheet: "props/hare".into(), x: c.x, y: c.y + 24., h: 156., face: if c.x > s.hero.at.x { -1. } else { 1. }, glow: (0x0a1116, 1.), light: light.at(c, 1.), lamp: light.lamp(c),
                    breath: (g.now * 3.1).sin() * 0.03, t: g.now + c.x, ..default()
                };
                // Now and then it sits up and listens.
                let ear = (g.now * 0.23 + salt(h, 9) as f32 * 0.17).fract() * 4.35;
                (hare.now, hare.was, hare.mix) = match () {
                    _ if came < 1. => (2, 2, 1.),
                    _ if scared => (3, 3, 1.),
                    _ if s.hopped < 0.6 => (0, 2, (s.hopped - 0.42) / 0.18),
                    _ if ear < 1.3 => (1, 0, (ear / 0.16).min(1.)),
                    _ => (0, 1, ((ear - 1.3) / 0.2).min(1.)),
                };
                if came < 1. {
                    hare.x -= (1. - came) * 150. * hare.face;
                    hare.y -= (came * std::f32::consts::PI).sin() * 58.;
                    hare.fade = (came * 4.).min(1.);
                } else if scared {
                    hare.x += (g.now * 60.).sin() * 1.3;
                }
                p.glyph(Icon::Dot, hare.x, c.y + 22., 74., 22., 0x030608, 0.5);
                p.glow(c.x, c.y - 14., 170., 0xfff3dc, 0.22);
                p.puppet(&hare);
            }
            Stand::Actor(a) => {
                // Yours stand on teal.
                if a.hero() || a.friend && a.gone.is_none() {
                    let k = if a.hero() { 0.9 } else { 0.76 };
                    p.lie = Lie::Ground;
                    p.pic("gen/ring", a.at.x, a.at.y, HEX.x * k, HEX.y * k, TEAL, if a.hero() { 0.85 } else { 0.7 });
                    p.lie = Lie::Foot(a.at);
                }
                let pack = scene::pack(s, a);
                if let Some(c) = pack {
                    p.pic("gen/hex", a.at.x, a.at.y, HEX.x * 0.8, HEX.y * 0.8, c, 0.35);
                    p.pic("gen/ring", a.at.x, a.at.y, HEX.x * 0.8, HEX.y * 0.8, c, 1.);
                }
                if a.crowned && a.gone.is_none() {
                    p.glow(a.at.x, a.at.y, 190., GOLD, 0.3);
                }
                if a.open && a.gone.is_none() && !a.down() {
                    let k = span(a.opened, 0., 0.18) * (1. + 0.03 * pulse);
                    p.glow(a.at.x, a.at.y + 12., 230. * k, GOLD, 0.25);
                    p.pic("props/open", a.at.x, a.at.y + 14., 172. * k, 134. * k, WHITE, 1.);
                }
                let mut fig = puppet(a, g, p.art);
                (fig.light, fig.lamp) = (light.at(a.at, 0.92), light.lamp(a.at));
                let wide = fig.h * if a.hero() { 0.5 } else { 0.68 };
                shadow(p, a, wide);
                if a.hero() {
                    if s.block > 0 {
                        p.shine("gen/wave", vec2(a.at.x, a.at.y - 54. - a.lift), 158., 212., 0., TEAL, 0.6 * (0.55 + 0.2 * pulse));
                        p.glow(a.at.x, a.at.y - 34. - a.lift, 190., TEAL, 0.22);
                    }
                    if seed {
                        p.glow(a.at.x, a.at.y - 40., 230., 0xffc75a, 0.4);
                    }
                } else if a.gone.is_none() {
                    // You stay in sight behind the big ones.
                    let (you, top) = (s.hero.at, fig.y - fig.h * crown(a.hunter.as_ref()));
                    if a.at.y > you.y + 10. && top < you.y - 40. && (a.at.x - you.x).abs() < 95. {
                        covered = true;
                    }
                    let aimed = targets.contains(&a.hex) || foes.contains(&a.hex);
                    if a.friend {
                        fig.glow = (TEAL, 0.75);
                    }
                    if let Some(c) = pack { fig.glow = (c, 1.) }
                    if over == Some(a.hex) && aimed && !a.down() {
                        fig.glow = (GOLD, 1.);
                    } else if play && pack.is_none() && (omen.blows.contains_key(&a.id()) || omen.burns.contains_key(&a.id())) {
                        fig.glow = (CORAL, 0.5 + 0.25 * pulse);
                    }
                }
                p.puppet(&fig);
                if let (Some(h), Some(run)) = (&a.hunter, g.run()) { life::scar(p, run, h, &fig) }
                if a.hero() && seed {
                    let bob = (g.now * 3.).sin() * 4.;
                    p.pic("props/seed", a.at.x - 34. * a.face, a.at.y - 74. + bob - a.lift, 46., 48., WHITE, 1.);
                }
            }
        }
    }
    // You shine through whoever stands before you.
    if covered {
        let you = puppet(&s.hero, g, p.art);
        p.lie = Lie::Foot(s.hero.at);
        p.puppet(&Puppet { fade: 0.42, glow: (TEAL, 1.), ..you });
    }
    p.lie = Lie::Ground;
    // Bodies hide red hexes. The line shows through them.
    let red: Vec<Hex> = marks.iter().filter(|m| side(then, m.0) == CORAL).flat_map(|m| m.1.iter().copied()).collect();
    outline(p, &red, 0xff4a2c, 0.38);
    if let Some((id, Some(old), t)) = &s.meal
        && let Some(a) = s.units.iter().find(|a| a.id() == *id)
    {
        p.lie = Lie::Foot(a.at);
        meal(p, g, a, old, *t);
        p.lie = Lie::Ground;
    }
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
            p.puppet(&ghost);
        }
        if n.at != f.at {
            let to = spot(n.at);
            p.lie = Lie::Foot(to);
            p.puppet(&Puppet { x: to.x, y: to.y + 24., fade: 0.4 * peek, glow: (TEAL, 0.8), ..puppet(&s.hero, g, p.art) });
        }
        for &h in n.hares.iter().filter(|h| !f.hares.contains(h)) {
            let c = spot(h);
            p.lie = Lie::Foot(c);
            p.puppet(&Puppet { sheet: "props/hare".into(), x: c.x, y: c.y + 24., h: 156., fade: 0.5 * peek, glow: (BONE, 0.6), ..default() });
        }
        p.lie = Lie::Page;
        p.rect(800., 128., 250., 40., INK, 0.75 * peek);
        p.loud(800., 128., 25., BONE, peek, "Your next turn");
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
    let now = play && next.is_none();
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
                    p.glyph(Icon::Dot, d.x, d.y - (k * 3.14).sin() * 46., 9., 8., col, a);
                }
                p.lie = Lie::Ground;
            }
            _ => {
                let d = from.lerp(next, 0.5);
                p.arrow(d.x, d.y, 34., (next - from).to_angle(), col, a);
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
            p.arrow(b.x, b.y, 36., (b - a).to_angle(), GOLD, 1.);
        }
    }
    // Where the end of the turn will drag or push you.
    if now && let Some(h) = omen.at.filter(|_| !omen.dead) {
        let (a, b) = (spot(then.at), spot(h));
        p.pic("gen/ring", b.x, b.y, HEX.x * 0.9, HEX.y * 0.9, CORAL, 0.7 + 0.3 * pulse);
        p.line(a, b, 5., CORAL, 0.6);
        p.arrow(b.x, b.y, 36., (b - a).to_angle(), CORAL, 1.);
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
    if now && matches!(f.board.goal, Goal::Seed | Goal::Lanterns | Goal::Cage | Goal::Flight)
        && let Some(h) = f.next_site()
    {
        let c = spot(h);
        p.lie = Lie::Foot(c);
        p.arrow(c.x, c.y - if h == f.board.gate { 160. } else { 142. } + pulse * 9., 44., std::f32::consts::FRAC_PI_2, GOLD, 1.);
    }
    // Back to front, each clear of the ones before it.
    let mut names: Vec<&Actor> = s.units.iter().filter(|a| a.gone.is_none() && !a.down() && eating.is_none()).collect();
    names.sort_by(|a, b| a.at.y.total_cmp(&b.at.y));
    let mut placed: Vec<Rect> = vec![];
    let clash = |placed: &[Rect], r: Rect| placed.iter().any(|o| !o.intersect(r).is_empty());
    for a in names {
        let at = a.at + vec2(0., 45.);
        let gifts = a.hunter.iter().flat_map(|h| h.gift.iter().chain(&h.second)).count() as f32;
        let numbers = now as i32 as f32 * (omen.hurt.contains_key(&a.id()) as i32 as f32 * 31. + (then.unit(a.id()).map_or(0, |u| u.hp) < a.hp) as i32 as f32 * 32.);
        let r = Rect::new(at.x - 48., at.y - 9. - numbers, at.x + 52. + (gifts * 27. - 13.).max(0.), at.y + 9.);
        placed.push(r);
        p.lie = Lie::Foot(a.at);
        plate(p, g, s, a, at, plan, now, over == Some(a.hex));
    }
    // Who is about to eat, and what comes of it.
    for (id, grows) in omen.meals.iter().filter(|_| now) {
        let Some(a) = s.units.iter().find(|a| a.id() == *id) else { continue };
        let mut top = head(p, a) - vec2(0., if omen.hurt.contains_key(id) { 62. } else { 30. });
        p.lie = Lie::Foot(a.at);
        if p.place(top.x, top.y).y < 160. { top.x += 124.; top.y += 60. }
        p.rect(top.x, top.y, if *grows { 132. } else { 104. }, 32., INK, 0.75);
        placed.push(Rect::from_center_size(top, vec2(132., 32.)));
        let w = if *grows { 44. } else { 32. };
        p.puppet(&Puppet { sheet: "props/hare".into(), x: top.x - w, y: top.y + 15., h: 58., ..default() });
        p.loud(top.x + 14., top.y, 20., BONE, 1., if *grows { "evolves" } else { "heals" });
    }
    if now && let Some(h) = f.fire_at().filter(|_| omen.fire > 0) {
        p.lie = Lie::Foot(spot(h));
        let c = spot(h) - vec2(0., 162.);
        tonight(p, c.x, c.y, omen.fire, CORAL);
        placed.push(Rect::from_center_size(c, vec2(74., 30.)));
    }
    if now {
        // What the night will take, over whoever it takes it from.
        let mut c = spot(then.at) - vec2(0., 192.);
        p.lie = Lie::Foot(spot(then.at));
        while p.place(c.x, c.y).y > 160. && clash(&placed, Rect::from_center_size(c, vec2(74., 28.))) {
            c.y -= 4.;
        }
        match omen.loss {
            _ if omen.dead => p.loud(c.x, c.y, 28., CORAL, 1., "Death"),
            0 if omen.fire >= f.fire && f.fire_at().is_some() => {}
            0 if matches!(plan.map(|p| p.act), Some(Act::Walk(_))) => p.loud(c.x, c.y, 25., TEAL, 1., "Safe"),
            0 => {}
            n if n < 0 => p.loud(c.x, c.y, 25., 0xa7e58a, 1., format!("+{}", -n)),
            n => tonight(p, c.x, c.y, n, CORAL),
        }
        // The one that will not let you fall.
        if let Some(a) = omen.brave.and_then(|id| s.units.iter().find(|a| a.id() == id)) {
            let (from, to) = ((a.at, 40.), (spot(then.at), 40.));
            dots(p, from, to, GOLD, 0.95, g.now);
            p.lie = Lie::Foot(a.at);
            let top = head(p, a) - vec2(0., 8.);
            p.pic("ui/heart", top.x, top.y - 26. + pulse * 5., 36., 32., WHITE, 1.);
        }
    }
    p.lie = Lie::Page;
    weather(p, g, ground, air, dark);
    p.lie = Lie::Ground;
    scene::air(p, g, s);
    air_layer(p, s);
    // Somebody has something to say. Whoever wants to hear it again looks at the speaker.
    if let Some(w) = g.run().and_then(|r| r.lore.word.as_ref()).filter(|_| now && s.over.is_none())
        && let Some(a) = s.units.iter().find(|a| a.id() == w.who && a.gone.is_none() && !a.down())
    {
        let long = 2.6 + w.text.chars().count() as f32 * 0.055;
        let k = if over == Some(a.hex) { 1. } else { span(g.said.1, 0.15, 0.2) * (1. - span(g.said.1, long, 0.4)) };
        let size = |h: &Hex, w: f32, tall: f32| Rect::from_center_size(spot(*h), vec2(HEX.x * w, HEX.y * tall));
        let red: Vec<Rect> = marks.iter().flat_map(|m| &m.1).map(|h| size(h, 0.8, 0.8)).collect();
        placed.extend(s.units.iter().filter(|a| a.gone.is_none()).map(|a| Rect::from_center_size(a.at - vec2(0., 34.), vec2(80., 110.))));
        placed.push(Rect::from_center_size(spot(then.at) - vec2(0., 70.), vec2(90., 270.)));
        // Numbers over heads.
        for a in s.units.iter().filter(|a| a.gone.is_none() && !a.down() && (omen.hurt.contains_key(&a.id()) || then.unit(a.id()).is_some_and(|u| u.hp < a.hp))) {
            placed.push(Rect::from_center_size(head(p, a) - vec2(0., 12.), vec2(110., 56.)));
        }
        if k > 0. && g.noted.0.is_none() {
            p.lie = Lie::Foot(a.at);
            let at = head(p, a);
            life::bubble(p, at, &w.text, k, &red, &placed)
        }
    }
    p.lie = Lie::Page;
    p.off = Vec2::ZERO;
    p.lens.1 = 1.;
    p.vignette(0.62);

    // ---- what a click does
    if let Some(h) = over {
        let foe = f.unit_at(h);
        p.alt = foe.map(|u| Cmd::Open(Menu::Life(u.id())));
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
    if let Some(h) = over.filter(|h| s.hares.contains(h)) {
        let _ = h;
        p.loud(800., 738., 19., MILK, 0.9, "A moon-hare. Whoever eats it evolves. Alive at the end it is worth 1 XP.");
    } else if let Some(h) = over.filter(|&h| f.unit_at(h).is_none() && h != f.at && g.refusal.is_none()) {
        let line = match f.board.tile(h) {
            _ if let Some(l) = scene::tip(f, h) => l,
            Tile::Thorn => format!("Brambles take {THORN} HP from whoever enters."),
            Tile::Water => format!("Deep water: a hunter pushed in loses {WATER} HP and its blow."),
            Tile::Rock => format!("Stops steps and shots. A hunter pushed into it loses {SLAM} HP."),
            Tile::Ice => "Ice: whoever is pushed here slides on.".into(),
            Tile::Pit => "A pit: a hunter pushed in is beaten.".into(),
            Tile::Ground if f.burning(h) => format!("Fire takes {FLAME} HP from whoever enters or stays."),
            Tile::Ground if f.spouts.contains(&h) => format!("A spring bursts here when the turn ends: {WATER} HP, and a hunter loses its blow."),
            Tile::Ground if f.stone(h).is_some() => "Only the blow of a beast breaks this stone, yours too.".into(),
            Tile::Ground if f.board.goal == Goal::Cage && f.board.sites.contains(&h) && let Some(c) = &f.cub => {
                let gifts: Vec<_> = c.gift.iter().chain(&c.second).map(|g| ["speed", "a shell", "wings", "tusks", "venom", "embers"][*g as usize]).collect();
                format!("{}, {}{}. Step here to let it out.", c.name, title(c).to_lowercase(), if gifts.is_empty() { String::new() } else { format!(" with {}", gifts.join(" and ")) })
            }
            Tile::Ground if h.0 < f.swallowed().1 => format!("The dark swallows this hex: {} HP.", f.swallow_loss()),
            Tile::Ground => String::new(),
        };
        p.loud(800., 738., 19., MILK, 0.9, line);
    }
    hud(p, g, f, s, play);
    if s.over.is_none() && !(s.turn == 1 && g.t < TITLE) { scene::chip(p, f, s) }
    scene::rear(p, f, s);
    if let Some(u) = over.and_then(|h| f.unit_at(h)) {
        card(p, g, f, u);
    }
    if ask {
        judge(p, g, f, s);
    }
    sentence(p, g, s);
    shield(p, g, s);
    if let Some((o, t)) = s.over {
        verdict(p, g, f, o, t);
    } else if s.turn == 1 && g.t < TITLE && s.since < 3. {
        let a = span(g.t, 0.2, 0.4) * (1. - span(g.t, 1.8, 0.5));
        p.rect(800., 424., 5000., 150. * a, INK, 0.72 * a);
        let old = f.units.iter().find(|u| u.crowned && f.board.goal == Goal::Elder);
        p.whisper(800., 398., 54., BONE, a, old.map_or(f.board.goal.name().to_string(), |u| format!("{}, the Elder", u.hunter.name)));
        // Who of your own making waits here.
        let kin = f.units.iter().filter(|u| u.foe() && u.hunter.family()).map(|u| &u.hunter);
        let line = match kin.max_by_key(|h| (h.felled > 0, h.known, h.level)) {
            _ if old.is_some_and(|u| u.hunter.family()) => "You let it live. Now it leads the pack.".into(),
            Some(h) if h.felled > 0 => format!("{} is here, who brought you down", h.name),
            Some(h) if h.known => format!("{} is back", h.name),
            Some(h) => match g.run().and_then(|r| r.tree.iter().find(|t| h.parents.is_some_and(|q| q.0 == t.id))) {
                Some(mother) => format!("{}, child of {}, is here", h.name, mother.name),
                None => format!("{} is here", h.name),
            },
            None if g.run().is_some_and(|r| r.valleys == 0) && let Some(u) = f.units.iter().find(|u| u.friend && u.hunter.minas()) => format!("{} wears Mina's scarf. They're hunting it.", u.hunter.name),
            None => format!("Night {} of {NIGHTS}", g.run().map_or(1, |r| r.night)),
        };
        if let Some(q) = &f.play {
            // The one thing that is different here, with its picture.
            p.rect(800., 240., 330. * a, 222. * a, 0x8f7446, a);
            p.pic(scene::scene_icon(q.scene), 800., 240., 322. * a, 214. * a, WHITE, a);
            p.whisper(800., 450., 27., GOLD, a, q.scene.name());
            p.whisper(800., 482., 21., MILK, a, q.scene.text());
        } else {
            p.whisper(800., 452., 22., GOLD, a, line);
        }
    }
}
/// What stands on a rock hex: a picture, how wide it is, and its height over its width.
fn block(place: &str, k: usize) -> (&'static str, f32, f32) {
    match place {
        "hollow" | "heart" => [("rock", 164., 0.9), ("stone", 160., 0.967), ("tree", 170., 1.098), ("knot", 162., 0.986), ("stones", 156., 1.024), ("rock", 158., 0.9)][k % 6],
        "grotto" => [("rock", 164., 0.962), ("stone", 156., 1.014), ("tree", 162., 1.014)][k % 3],
        "brink" => [("rock", 164., 0.964), ("stone", 156., 1.048), ("tree", 164., 0.907)][k % 3],
        _ => [("rock", 164., 0.95), ("stone", 158., 1.036), ("tree", 166., 0.933)][k % 3],
    }
}
/// The hour and every lamp of this valley.
fn lamps(g: &Game, f: &Fight, s: &Show, place: &str, dark: f32) -> Light {
    let (day, night) = match place {
        "frost" => (vec3(1.05, 1.1, 1.22), vec3(0.17, 0.27, 0.48)),
        "grotto" => (vec3(1.1, 1.3, 1.3), vec3(0.17, 0.3, 0.44)),
        "brink" => (vec3(1.35, 1.25, 1.45), vec3(0.26, 0.25, 0.5)),
        "heart" => (vec3(1.42, 1.3, 1.1), vec3(0.4, 0.34, 0.36)),
        _ => (vec3(1.62, 1.46, 1.2), vec3(0.17, 0.27, 0.48)),
    };
    // While the pack acts the ground goes dark and the figures stay lit.
    let (day, night) = (day * (1. - 0.3 * s.dusk), night * (1. - 0.15 * s.dusk));
    // Sun by day, moon by night, each land through its own leaves.
    let day_beam = match place {
        "grotto" => vec3(0.5, 1.5, 1.6),
        "frost" => vec3(0.95, 1.25, 1.75),
        "brink" => vec3(1.4, 0.85, 2.),
        _ => vec3(2.1, 1.25, 0.42),
    };
    let mut l = Light {
        room: day.lerp(night, dark), sun: 1. - dark, lamps: vec![], sky: 330., grade: 1.,
        beam: day_beam.lerp(vec3(0.42, 0.72, 1.35), (dark * 1.6 - 0.3).clamp(0., 1.)), shine: (1. - 1.7 * dark).max(0.75 * dark),
    };
    let flick = 1. + 0.03 * (g.now * 9.).sin() + 0.02 * (g.now * 14.3).sin();
    l.lamps.push((s.hero.at, 330., 0.35 + 1.5 * dark, 0xffc890));
    if matches!(f.board.goal, Goal::Seed | Goal::Cage | Goal::Flight) {
        l.lamps.push((spot(f.board.gate), 360., 0.35 + 2.4 * dark, 0xffb850));
    }
    for (i, &h) in f.board.sites.iter().enumerate() {
        let (r, c) = match f.board.goal {
            Goal::Lanterns if !s.lit.get(i).copied().unwrap_or(false) => continue,
            Goal::Lanterns | Goal::Fire => (420. * flick, 0xff9a40),
            _ => (300., 0xffd890),
        };
        l.lamps.push((spot(h), r, 0.4 + 2.6 * dark, c));
    }
    // Whatever flies or bursts lights up what is around it.
    l.lamps.extend(s.rings.iter().filter(|r| r.age >= 0.).map(|r| (r.at, r.size * 1.5, 1.9 * (1. - r.age / 0.5).max(0.), r.col)));
    l.lamps.extend(s.bolts.iter().filter(|b| b.age >= 0.).map(|b| {
        let (r, k, c) = match b.kind { Shot::Moon => (300., 1.5, 0xb58cff), Shot::Dust => (300., 1.3, 0xe3b6ff), Shot::Arrow => (170., 0.5, 0xffe9b8), Shot::Tongue => (1., 0., 0) };
        (b.from.lerp(b.to, (b.age / b.life).min(1.)) + vec2(0., 40.), r, k, c)
    }));
    l.lamps.extend(s.puffs.iter().filter(|x| x.age >= 0.).filter_map(|x| Some((x.at + vec2(0., 40.), x.size.1 * 2.6, 1.8 * (1. - x.age / x.life).max(0.), burns(x.cell)?))));
    l.lamps.extend(s.hares.iter().map(|&h| (spot(h) - vec2(0., 20.), 150., 0.45 + 1.3 * dark, 0xfff0d8)));
    l.lamps.extend(s.flames.iter().map(|&h| (spot(h), 240. * flick, 0.6 + 1.6 * dark, 0xff7a30)));
    l.lamps.extend(Hex::all().filter(|&h| f.board.tile(h) == Tile::Water).map(|h| (spot(h), 170., 0.12 + 0.75 * dark, 0x3cc8c0)));
    l
}
#[expect(clippy::too_many_arguments)]
/// Everything the light falls on: grooves, small finds, holes and shadows. Then the light, then what you can do and what will hurt.
fn ground_layer(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, place: &str, dark: f32, marks: &[(u32, Vec<Hex>, f32)], reach: &[(Hex, i32)]) -> Light {
    let l = lamps(g, f, s, place, dark);
    let full = |p: &mut Canvas, name: &str, h: Hex, k: f32, c: u32, a: f32| p.pic(name, spot(h).x, spot(h).y, HEX.x * k, HEX.y * k, c, a);
    for h in Hex::all().filter(|&h| f.board.tile(h) == Tile::Ground) {
        let k = salt(h, 7);
        full(p, "gen/hex", h, 1.02, if k % 3 == 0 { 0x0c2a26 } else { 0 }, [0.16, 0.1, 0., 0.2, 0., 0.06, 0.14][k % 7]);
        let n = salt(h, 5);
        if n % 100 < 34 && !f.board.sites.contains(&h) && h != f.board.gate {
            let c = spot(h) + vec2((n / 7 % 36) as f32 - 18., (n / 11 % 20) as f32 - 10.);
            p.pic(&format!("kit/{place}-lie{}", 1 + n / 100 % 4), c.x, c.y, 110., 46., 0xd8d8cc, 0.92);
        }
        full(p, "gen/groove", h, 1.012, 0x081310, 0.5);
    }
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
            p.mirror_of(&format!("kit/{place}-{kind}"), k / 7 % 2 == 0 && kind != "stone", c.x, c.y + 39., w, w * tall, l.at(c, 0.62), &pools);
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
                p.cast(&format!("kit/{place}-{kind}"), 1., 0, k / 7 % 2 == 0 && kind != "stone", 0.985, c.x, c.y + 39., w, w * tall, 0.8, l.lamp(c));
            }
            Tile::Thorn => p.cast(&format!("kit/{place}-thorn2"), 1., 0, false, 0.985, c.x, c.y + 29., 168., 92., 0.7, l.lamp(c)),
            _ => {}
        }
    }
    for a in s.units.iter().chain([&s.hero]).filter(|a| a.gone.is_none()) {
        let fig = puppet(a, g, p.art);
        p.lie = Lie::Foot(a.at);
        p.shade(&Puppet { lamp: l.lamp(a.at), ..fig }, a.at.y + 20., 0.8);
    }
    p.lie = Lie::Ground;
    p.light(&l);
    p.lie = Lie::Page;
    p.mist(&l, 0.05 + 0.2 * dark);
    p.lie = Lie::Ground;
    for r in s.rings.iter().filter(|r| r.age >= 0.) {
        let k = (r.age / 0.5).min(1.);
        let w = r.size * (0.3 + 0.95 * (1. - (1. - k).powi(3)));
        p.shine("gen/wave", r.at, w, w * 0.6, 0., r.col, 0.75 * (1. - k).powf(1.4));
        p.shine("gen/glow", r.at, w * 1.3, w * 0.8, 0., r.col, 0.5 * (1. - k).powi(2));
    }
    // One border round everything you can reach, one round everything that will be hit.
    let reach: Vec<Hex> = reach.iter().map(|r| r.0).collect();
    let red: Vec<Hex> = marks.iter().filter(|m| f.unit(m.0).is_none_or(|u| !u.friend)).flat_map(|m| m.1.iter().copied()).collect();
    for (area, c, wash, line, soft) in [(&reach, TEAL, 0.012, 0.8, 0.13), (&red, 0xff3a1c, 0.045, 1., 0.3 + 0.07 * (g.now * 2.6).sin())] {
        for h in Hex::all().filter(|h| area.contains(h)) {
            full(p, "gen/hex", h, 0.995, c, wash);
            for d in (0..6).filter(|&d| !area.contains(&h.step(d))) {
                full(p, &format!("gen/bank{d}"), h, 1., c, soft);
            }
        }
        outline(p, area, c, line);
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
/// HP that somebody loses when the turn ends.
fn tonight(p: &mut Canvas, x: f32, y: f32, n: i32, c: u32) {
    p.rect(x, y, 70., 30., INK, 0.62);
    p.pic("ui/moon", x - 21., y, 23., 23., WHITE, 1.);
    p.loud(x + 11., y, 25., c, 1., format!("-{n}"));
}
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
/// A hunter eats and is something else afterwards. Everybody holds their breath.
fn meal(p: &mut Canvas, g: &Game, a: &Actor, old: &Hunter, t: f32) {
    let k = span(t, 0.08, 0.25) * (1. - span(t, MEAL - 0.22, 0.22));
    let Some(new) = &a.hunter else { return };
    let (x, y, bloom) = (a.at.x, a.at.y, t - BLOOM);
    p.rect(800., 450., 5000., 3000., INK, 0.66 * k);
    p.glow(x, y - 60., 640. * span(t, 0.05, 0.5), 0xfff0cf, 0.55 * k);
    let w = span(bloom, -0.12, 0.7);
    if bloom > -0.12 {
        p.piece(WHIRL, x, y - 40., 220. + 520. * w, 170. + 330. * w, g.now * 0.8, WHITE, 1. - span(bloom, 0.3, 0.4));
        p.glyph(Icon::Halo, x, y - 40., 620. * w, 380. * w, BONE, 1. - w);
    }
    let crown_ = if a.crowned { 1.24 } else { 1. };
    let [old, big] = [old, new].map(|h| wear(h, p.art)).map(|(s, h)| (s, h * crown_));
    let mut f = puppet(a, g, p.art);
    evolve(&mut f, old, big, bloom);
    shadow(p, a, f.h * 0.62);
    p.puppet(&f);
    let show = k * span(bloom, 0.02, 0.15);
    let top = (y - f.h * crown(Some(new)) - 22.).max(196.);
    p.whisper(x, top, 40., BONE, show, format!("{} evolves", new.name));
    if new.stage() == 1 {
        let s = new.body.skill();
        let pop = 1. + 0.5 * (1. - span(bloom, 0.1, 0.16));
        let x = x + if x > 1240. { -190. } else { 190. };
        if show > 0.5 {
            p.badge(skill_icon(s), x, y - 60., 74. * pop, WHITE);
        }
        p.whisper(x, y - 4., 25., GOLD, show, s.name());
    }
}
enum Stand<'a> {
    Hare(Hex),
    /// Shut, or already empty.
    Chest(Hex, bool),
    Block(Hex),
    Bush(Hex, usize),
    Gate,
    Site(usize),
    Actor(&'a Actor),
    /// What a scene brings: the sleeper, the burrow, a stag of the herd.
    Old(Hex),
    Hole(Hex),
    Stag(Vec2, u32, f32),
}

fn site(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, i: usize, pulse: f32) {
    let c = spot(f.board.sites[i]);
    match f.board.goal {
        Goal::Seed if !s.carrying => {
            p.glow(c.x, c.y - 12., 270., 0xffc75a, 0.4 + 0.15 * pulse);
            p.glyph(Icon::Dot, c.x, c.y + 18., 60., 18., 0x030608, 0.4);
            p.pic("props/seed", c.x, c.y - 22. + (g.now * 2.2).sin() * 5., 74., 77., WHITE, 1.);
        }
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
            if s.carrying {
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
        Goal::Fire => {
            let k = s.fire as f32 / f.max_fire as f32;
            // Somebody behind the flames stays in sight.
            let hides = s.units.iter().chain([&s.hero]).any(|a| a.gone.is_none() && (a.at.x - c.x).abs() < 80. && (30. ..120.).contains(&(c.y - a.at.y)));
            let flick = (g.now * 11.).sin() * 0.03 + (g.now * 7.3).sin() * 0.03;
            if s.fire > 0 {
                p.glow(c.x, c.y - 30., 420. * (0.6 + 0.4 * k) * (1. + flick), 0xff9a3c, 0.45);
            }
            let (name, w, h) = if k > 0.4 { ("props/fire", 112., 140. * (1. + flick)) } else { ("props/fire-low", 112., 81.) };
            p.pic(name, c.x, c.y + 34. - h * 0.5, w, h, if s.fire > 0 { WHITE } else { 0x59626c }, if hides { 0.55 } else { 1. });
            if s.fire > 0 { p.embers(vec2(c.x, c.y - 10.), 5 + (9. * k) as usize, g.now) }
            p.bar(c.x, c.y - 116., 92., 10., k, k, 0xffa040);
            p.loud(c.x, c.y - 134., 18., 0xffd08a, 1., s.fire);
        }
        _ => {}
    }
}

/// Where the HP bar of a hunter goes: over its head, clear of the moons.
fn head(p: &Canvas, a: &Actor) -> Vec2 {
    let h = a.hunter.as_ref().unwrap();
    let y = a.at.y + 24. - tall(a, p.art) * crown(Some(h)) - 13. - a.lift - if h.body == Body::Moth { 14. } else { 0. };
    vec2(a.at.x + a.lunge.x * 0.5, y)
}
/// HP, level and gift over a hunter's head, then what your action and the night would take.
#[expect(clippy::too_many_arguments)]
fn plate(p: &mut Canvas, g: &Game, s: &Show, a: &Actor, at: Vec2, plan: Option<&Plan>, play: bool, seen: bool) {
    let Some(h) = &a.hunter else { return };
    let Vec2 { x, y } = at;
    let max = a.max_hp as f32;
    let family = h.family();
    let left = plan.map_or(a.hp, |p| p.after.unit(a.id()).map_or(0, |u| u.hp));
    let night = if play { plan.map_or(&g.omen, |p| &p.omen).hurt.get(&a.id()).copied().unwrap_or(0) } else { 0 };
    // Nothing has happened to it and nothing is about to: only its age and its gifts.
    let calm = a.hp == a.max_hp && a.lag > max - 0.5 && left == a.hp && night == 0 && !seen;
    let x = if calm { x + 36. - (h.gift.iter().chain(&h.second).count() as f32) * 13. } else { x };
    if !calm {
        p.rect(x + 2., y, 100., 16., INK, 0.5);
        p.bar(x + 6., y, 68., 8., left as f32 / max, if play { a.hp as f32 } else { a.lag } / max, if a.friend { 0x46b8a8 } else { 0xe2574a });
        if night > 0 {
            let (from, w) = ((left - night).max(0) as f32 / max * 68., night.min(left) as f32 / max * 68.);
            p.rect(x + 6. - 34. + from + w * 0.5, y, w, 8., NIGHTFALL, 1.);
        }
    }
    p.glyph(Icon::Dot, x - 36., y, 25., 25., 0x05090d, 1.);
    let pack = scene::pack(s, a);
    p.glyph(Icon::Dot, x - 36., y, 21., 21., pack.unwrap_or(if family { BONE } else { 0x2b4048 }), 1.);
    p.cap(x - 36., y - 0.5, 14., if family || pack.is_some() { INK } else { MILK }, h.level);
    for (i, gift) in h.gift.into_iter().chain(h.second).enumerate() {
        p.badge(gift_icon(gift), x + if calm { -9. } else { 55. } + i as f32 * 27., y, 22., WHITE);
    }
    let x = at.x;
    // Forecasts and the crown stay over the head, the rest lies in the lip of the hex.
    let up = head(p, a).y;
    let mut top = up.min(y - 25.) - if a.crowned { 36. } else { 0. };
    // A number that has just landed says enough.
    let landed = s.floats.iter().any(|f| f.age < 0.7 && (f.at.x - x).abs() < 70. && (f.at.y - y).abs() < 90.);
    if play && !landed {
        if night > 0 {
            tonight(p, x, top, night, if a.friend { CORAL } else { NIGHTFALL });
            if night >= left {
                p.glyph(Icon::Skull, x + 50., top, 24., 24., BONE, 1.);
            }
            top -= 31.;
        }
        if left < a.hp {
            p.loud(x, top, 32., BONE, 1., format!("-{}", a.hp - left));
            if left == 0 {
                p.glyph(Icon::Skull, x + 42., top, 26., 26., BONE, 1.);
            }
            top -= 32.;
        }
    }
    if a.dazed {
        p.glyph(Icon::Sleep, x, top + (g.now * 3.).sin() * 3., 28., 28., 0xcdb0ff, 1.);
    }
    if a.crowned {
        p.pic("props/crown", a.at.x, up - 4., 52., 35., WHITE, 1.);
    }
    if let Some(i) = &h.loot {
        // This one has something of yours.
        p.glow(x + 58., y - 34., 90., GOLD, 0.5);
        crate::village::piece(p, i, x + 58., y - 34., 40., WHITE);
    }
}
/// What hunters lose to each other. Good news, so it is not coral.
const NIGHTFALL: u32 = 0xffb35c;

/// The light of an effect that gives any.
fn burns(cell: u8) -> Option<u32> {
    match cell { fx::STAR => Some(0xffdca0), fx::MOON => Some(0xb58cff), fx::WHIRL => Some(0xffd890), _ => None }
}
fn puff(p: &mut Canvas, x: &Puff) {
    if x.age < 0. {
        return;
    }
    let k = x.age / x.life;
    let w = x.size.0 + (x.size.1 - x.size.0) * (1. - (1. - k) * (1. - k));
    if !x.under { p.lie = Lie::Foot(x.at + AIR) }
    if let Some(c) = burns(x.cell) { p.shine("gen/glow", x.at, w * 2.4, w * 2., 0., c, 0.6 * (1. - k)) }
    p.piece(x.cell, x.at.x, x.at.y, w, w * x.flat, x.angle, WHITE, 1. - span(k, 0.45, 0.55));
}
/// A steady number from 0 to 1 for one thing among many.
fn toss(i: i32) -> f32 {
    ((i as f32 * 12.9898).sin() * 43758.547).fract().abs()
}
/// Leaves, snow, sparks: one slow loop each, carried by the same wind.
fn weather(p: &mut Canvas, g: &Game, ground: &str, air: u32, dark: f32) {
    // Fireflies come out when it is dark and warm.
    if matches!(ground, "hollow" | "heart" | "grotto") && dark > 0.2 && !crate::paint::plain() {
        for i in 0..14 {
            let (a, b) = (toss(i + 30), toss(i + 110));
            let t = g.now * (0.25 + 0.2 * a) + a * 40.;
            let at = vec2(90. + b * 1420. + (t * 1.7).sin() * 70. + (t * 0.6).cos() * 40., 190. + a * 520. + (t * 2.3).cos() * 34.);
            let on = ((g.now * (0.9 + b) + a * 20.).sin() * 1.6).clamp(0., 1.) * (dark - 0.2);
            p.shine("gen/glow", at, 15., 15., 0., 0xe8ff7a, on);
            p.shine("gen/glow", at, 70., 60., 0., 0xc8ff5a, 0.16 * on);
        }
    }
    // A few flakes pass right before the eye.
    for i in 0..if ground == "frost" { 7 } else { 0 } {
        let (a, b) = (toss(i + 200), toss(i + 260));
        let k = (g.now * (0.16 + 0.07 * b) + a).fract();
        p.glow(b * 1900. - 250. + k * 420. + (g.now * 0.8 + a * 9.).sin() * 50., -60. + k * 1020., 44. + 40. * a, 0xdfeaff, 0.3);
    }
    let n = if ground == "frost" { 46 } else { 16 };
    for i in 0..n {
        let (a, b) = (toss(i), toss(i + 70));
        let fall = match ground { "frost" => 0.09, "hollow" => 0.055, _ => 0.03 } * (0.7 + 0.6 * b);
        let k = (g.now * fall + a).fract();
        let gust = wind(b * 1600., g.now);
        let x = b * 1900. - 200. + k * 260. + (g.now * (0.6 + a) + a * 9.).sin() * 34. + gust * 260.;
        let show = (k * 9.).min(1.) * ((1. - k) * 6.).min(1.);
        match ground {
            "hollow" => p.piece(LEAF, x, 40. + k * 760., 24. + 10. * a, (24. + 10. * a) * (0.35 + 0.65 * (g.now * 2.2 + a * 20.).sin().abs()), g.now * (0.8 + a) + a * 6., 0xd8c8a8, 0.85 * show),
            "frost" => p.glyph(Icon::Dot, x, 40. + k * 760., 4. + 4. * a, 4. + 4. * a, air, 0.7 * show),
            "heart" | "brink" => p.glow(x, 800. - k * 760., 10. + 9. * a, air, 0.8 * show),
            _ => p.glow(x, 60. + k * 720., 9. + 8. * a, air, 0.6 * show),
        }
    }
}

/// Whatever flies does so about this high over the ground.
const AIR: Vec2 = vec2(0., 55.);
/// Below this the page belongs to your skills.
const FLOOR: f32 = 806.;
/// Shots, sparks, rings and numbers.
fn air_layer(p: &mut Canvas, s: &Show) {
    for x in s.puffs.iter().filter(|x| !x.under) {
        puff(p, x);
    }
    let lie = |p: &mut Canvas, at: Vec2| p.lie = Lie::Foot(at + AIR);
    for b in s.bolts.iter().filter(|b| b.age >= 0.) {
        let k = b.age / b.life;
        let at = b.from.lerp(b.to, k) - vec2(0., (k * std::f32::consts::PI).sin() * if b.kind == Shot::Arrow { 16. } else { 34. });
        let dir = (b.to - b.from).normalize_or_zero();
        lie(p, at);
        match b.kind {
            Shot::Arrow => {
                p.line(at - dir * 74., at - dir * 20., 3., 0xfff0c8, 0.35);
                p.line(at - dir * 38., at, 4., 0x6b4524, 1.);
                p.arrow(at.x, at.y, 22., dir.to_angle(), 0xffe9b8, 1.);
            }
            Shot::Moon | Shot::Dust => {
                let c = if b.kind == Shot::Moon { 0xb58cff } else { 0xe3b6ff };
                for i in 0..5 {
                    let q = at - dir * i as f32 * 15.;
                    p.glow(q.x, q.y, 74. - i as f32 * 12., c, 0.75 - i as f32 * 0.14);
                }
                p.glyph(Icon::Dot, at.x, at.y, 17., 17., 0xfff6ff, 1.);
            }
            Shot::Tongue => {
                let tip = b.from.lerp(b.to, (k * std::f32::consts::PI).sin());
                p.line(b.from, tip, 13., 0x4a1722, 1.);
                p.line(b.from, tip, 9., 0xef7f8e, 1.);
                p.glyph(Icon::Dot, tip.x, tip.y, 22., 22., 0xf492a0, 1.);
            }
        }
    }
    for b in &s.bits {
        let k = b.age / b.life;
        lie(p, b.at);
        match b.cell {
            Some(c) => p.piece(c, b.at.x, b.at.y, b.size * 1.5, b.size * 1.5, b.angle, WHITE, 1. - span(k, 0.7, 0.3)),
            // A spark is as long as it is fast.
            None => {
                let (w, fast) = (b.size * (1. - k * 0.6), b.v.length());
                p.shine("gen/glow", b.at - b.v * 0.016, w * 2.6 + fast * 0.085, w * 2., b.v.to_angle(), b.col, 1. - k * k);
            }
        }
    }
    for x in &s.floats {
        let pop = 1. + 0.7 * (1. - (x.age / 0.12).min(1.)).powi(2);
        let y = x.at.y - 46. * ease(x.age / 0.9);
        lie(p, x.at);
        p.loud(x.at.x, y, x.px * pop, x.col, 1. - span(x.age, 0.75, 0.4), &x.text);
    }
}

fn hud(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, play: bool) {
    // Goal and night.
    let name = match f.board.goal {
        Goal::Seed if s.carrying => "Take it to the gate".into(),
        Goal::Cage if s.carrying => "Reach the gate".into(),
        Goal::Stones => format!("Break the stones  {}/3", s.lit.iter().filter(|l| **l).count()),
        Goal::Lanterns => format!("Light the lanterns  {}/3", s.lit.iter().filter(|l| **l).count()),
        goal => goal.name().to_string(),
    };
    p.plate(800., 40., 430., 62., false, WHITE);
    p.cap(800., 39., 23., MILK, name);
    if p.inside(800., 40., 430., 62.) {
        p.tip = Some((f.board.goal.name().into(), f.board.goal.text().into()));
    }
    let nights = if f.board.goal == Goal::Fire { NIGHT } else { f.night };
    if f.board.goal == Goal::Flight {
        let n = f.swallowed().1;
        p.loud(800., 94., 21., 0xbfaeff, 1., if n == 0 { "The dark is not here yet. Run!".to_string() } else if n == 1 { "The dark takes the first column this turn".to_string() } else { format!("The dark takes the first {n} columns this turn") });
    } else if s.turn <= nights || s.over.is_some() {
        for i in 0..nights {
            let x = 800. + (i as f32 - (nights - 1) as f32 * 0.5) * 31.;
            let now = i + 1 == s.turn;
            p.pic(if i + 1 >= s.turn { "ui/moon" } else { "ui/moon-off" }, x, 93., if now { 31. } else { 25. }, if now { 31. } else { 25. }, WHITE, 1.);
        }
    } else {
        let n = 4 * (s.turn - nights);
        p.loud(800., 94., 24., CORAL, 1., format!("The dark takes {n} HP this turn"));
    }
    if f.board.goal != Goal::Flight && p.inside(800., 93., 200., 34.) {
        let fire = if f.board.goal == Goal::Fire { "Hold out until the last moon sets." } else { "After the last moon the dark hurts you. More each turn." };
        p.tip = Some(("Turns left".into(), fire.into()));
    }
    let now = g.run().map_or(1, |r| r.night);
    p.pic("ui/moon", 44., 40., 30., 30., WHITE, 1.);
    p.left(68., 39., 21., MILK, format!("Night {now} of {NIGHTS}"));
    if p.inside(120., 40., 190., 40.) {
        p.tip = Some((format!("Night {now}"), "An Elder waits on nights 10, 20 and 30. The White Hart comes on night 40, ready or not.".into()));
    }
    p.small(1552., 42., Icon::Menu, Cmd::Open(Menu::Pause), "Menu");

    // You.
    let hero = &f.hero;
    portrait(p, hero.class as usize, 90., 812., 170.);
    let hp = s.hero.hp;
    let next = g.plan.as_ref().map_or(&g.omen, |p| &p.omen);
    let kept = if play { hp - next.loss } else { hp };
    p.bar(306., 797., 260., 24., kept as f32 / s.hero.max_hp as f32, (if play { hp as f32 } else { s.hero.lag }) / s.hero.max_hp as f32, 0xd8483c);
    p.left(180., 766., 32., if hp * 3 <= s.hero.max_hp { CORAL } else { BONE }, hp);
    p.left(if hp > 99 { 240. } else if hp > 9 { 222. } else { 204. }, 771., 18., GRAY, format!("of {}", s.hero.max_hp));
    if s.block > 0 {
        p.glyph(Icon::Shield, 460., 797., 34., 34., TEAL, 1.);
        p.cap(488., 797., 20., TEAL, s.block);
    }
    let need = hero.need() as f32;
    let burst = (1. - s.ripe / 0.8).max(0.);
    p.bar(306., 821., 260., 7. + 7. * burst, (s.purse / need).min(1.), (s.xp as f32 / need).min(1.), if burst > 0. { blend(GOLD, WHITE, burst) } else { GOLD });
    p.glow(306., 821., 420., GOLD, burst * 0.9);
    let grown = s.purse >= need;
    p.left(176., 842., 16., if grown { GOLD } else { GRAY }, if grown { format!("Level {} after this valley", hero.level + 1) } else { format!("Level {}", hero.level) });
    if p.inside(306., 821., 264., 18.) {
        p.tip = Some((format!("Level {}", hero.level), format!("{} of {} XP. A level brings a boon after the valley.", s.xp, hero.need())));
    }
    let mut x = 270.;
    for (on, icon, name, text) in [
        (f.poison > 0, "venom", "Venom", format!("You lose 2 HP a turn, {} more.", f.poison)),
        (f.drain > 0, "dust", "Dust", format!("{} AP less next turn.", f.drain)),
    ] {
        if on {
            p.badge(icon, x, 844., 25., WHITE);
            if p.inside(x, 844., 28., 28.) {
                p.tip = Some((name.into(), text));
            }
            x += 34.;
        }
    }
    for (i, &r) in hero.relics.iter().enumerate() {
        let gap = (330. / hero.relics.len() as f32).min(36.);
        let x = 190. + i as f32 * gap;
        let used = f.used.contains(&r);
        let k = s.pulse.filter(|q| q.0 == r).map_or(0., |q| 1. - q.1 / 0.9);
        p.glow(x, 875., 120., GOLD, k);
        p.badge(relic_icon(r), x, 875., (gap.min(32.) - 3.) * (1. + 0.7 * k * k), if used && k == 0. { 0x59636b } else { WHITE });
        if p.inside(x, 875., gap, 32.) {
            p.tip = Some((r.name().into(), format!("{}\n{}{}", r.text().0, r.text().1, if used { "\nUsed in this valley." } else { "" })));
        }
    }

    // What you can do.
    let skills = f.skills();
    let spend = g.plan.as_ref().filter(|_| play).map_or(0, |p| f.ap - p.after.ap);
    let n = s.ap.max(hero.ap);
    for i in 0..n {
        let x = 800. + (i as f32 - (n - 1) as f32 * 0.5) * 34.;
        let going = i >= s.ap - spend && i < s.ap;
        let c = if going { blend(0x7d6a4a, WHITE, (g.now * 6.).sin() * 0.5 + 0.5) } else { WHITE };
        p.pic(if i < s.ap { "ui/gem" } else { "ui/gem-off" }, x, 774., 33., 33., c, 1.);
    }
    if p.inside(800., 774., n as f32 * 34., 30.) {
        p.tip = Some(("Action points".into(), "A step costs 1, and 1 more to leave a hunter's side. Skills cost 1 or 2.".into()));
    }
    let mine: Vec<&Unit> = f.units.iter().filter(|u| u.friend).collect();
    let places = (skills.len() + mine.len()) as f32 + 0.3 * !mine.is_empty() as i32 as f32;
    let first = 800. - (places - 1.) * 52.;
    for (i, &known) in skills.iter().enumerate() {
        let (k, cost) = (known.skill, f.cost(i));
        let x = first + i as f32 * 104.;
        let y = 838.;
        let rest = s.rest.get(i).copied().unwrap_or(0);
        let lost = i == 0 && hero.has(Relic::Horn);
        let ready = rest == 0 && cost <= s.ap && !lost;
        let on = g.aim == Some(i);
        let over = play && p.hit(x, y, 84., 84., Cmd::Aim(i));
        let lift = if on || over && ready { 4. } else { 0. };
        if on {
            p.glow(x, y, 170., GOLD, 0.6);
        }
        p.rect(x, y - lift, 72., 72., INK, 1.);
        // A new skill lands here from the card that taught it.
        let fly = s.learnt.filter(|l| l.0 == k).map(|l| l.1);
        if fly.is_none_or(|t| t >= FLIGHT) {
            p.pic(&format!("icons/{}", skill_icon(k)), x, y - lift, 72., 72., if ready { WHITE } else { 0x57636c }, 1.);
        }
        if let Some(t) = fly {
            let q = span(t, 0., FLIGHT);
            p.glow(x, y, 240., GOLD, if t >= FLIGHT { 1. - (t - FLIGHT) / 0.5 } else { 0. });
            if t < FLIGHT {
                let at = vec2(800., 430.).lerp(vec2(x, y), q * q) - vec2(0., (q * 3.14).sin() * 90.);
                let (size, a) = (120. - 48. * q, span(t, -0.45, 0.2));
                p.glow(at.x, at.y, size * 2.2, GOLD, 0.6 * a);
                p.pic(&format!("icons/{}", skill_icon(k)), at.x, at.y, size, size, WHITE, a);
            }
        }
        p.pic("ui/slot", x, y - lift, 90., 90., if on { WHITE } else if ready { 0xe8dcc4 } else { 0x7f7a70 }, 1.);
        if rest > 0 {
            p.loud(x, y - lift, 36., MILK, 1., rest);
        }
        for c in 0..cost {
            p.pic("ui/gem", x + (c as f32 - (cost - 1) as f32 * 0.5) * 18., y + 39. - lift, 21., 21., if ready { WHITE } else { 0x8a8a8a }, 1.);
        }
        p.key(x - 36., y - 36. - lift, &(i + 1).to_string());
        let n = f.dealt(known);
        if n > 0 && rest == 0 {
            p.loud(x + 24., y - 24. - lift, 24., if ready { BONE } else { 0x8a949a }, 1., n);
        }
        for (j, g) in known.gift.into_iter().chain(known.second).chain(known.lent).enumerate() {
            p.badge(gift_icon(g), x + [31., -31., 0.][j.min(2)], y + 12. - lift, 27., if ready { WHITE } else { 0x7a858c });
        }
        if p.inside(x, y, 84., 84.) {
            p.tip = Some((k.name().into(), if lost { "The Hunting Horn took it.".into() } else { describe(f, known) }));
        }
    }
    // Your beasts stand beside the skills.
    for (j, u) in mine.into_iter().enumerate() {
        let (i, x, y) = (BEAST + j, first + (skills.len() as f32 + 0.3 + j as f32) * 104., 838.);
        let ready = !u.sent && !u.dazed && s.ap > 0;
        let on = g.aim == Some(i);
        let over = play && p.hit(x, y, 84., 84., Cmd::Aim(i));
        let lift = if on || over && ready { 4. } else { 0. };
        if on {
            p.glow(x, y, 170., TEAL, 0.6);
        }
        p.rect(x, y - lift, 72., 72., 0x16323a, 1.);
        let (sheet, size) = wear(&u.hunter, p.art);
        p.puppet(&Puppet { sheet, x, y: y + 27. - lift, h: size * 0.54, face: 1., grey: if ready { 0. } else { 0.8 }, tint: if ready { WHITE } else { 0x7a858c }, t: g.now + x, breath: (g.now * 2.2 + x).sin() * 0.025, ..default() });
        p.pic("ui/slot", x, y - lift, 90., 90., if on { WHITE } else if ready { 0xbfeee6 } else { 0x7f7a70 }, 1.);
        p.pic("ui/gem", x, y + 39. - lift, 21., 21., if ready { WHITE } else { 0x8a8a8a }, 1.);
        p.key(x - 36., y - 36. - lift, &(skills.len() + j + 1).to_string());
        if p.inside(x, y, 84., 84.) {
            let text = "For 1 AP it goes where you point and marks its best blow for the end of the turn. It never aims at you.";
            p.tip = Some((format!("{}, your {}", u.hunter.name, u.hunter.body.name().to_lowercase()), text.into()));
        }
    }

    // What is in your pockets.
    for (j, &t) in hero.tools.iter().enumerate() {
        let (i, x, y) = (TOOL + j, 1222., 788. + j as f32 * 47.);
        let on = g.aim == Some(i);
        let over = play && p.hit(x, y, 46., 46., Cmd::Aim(i));
        if on || over { p.glow(x, y, 110., GOLD, if on { 0.7 } else { 0.4 }) }
        p.rect(x, y, 44., 44., 0x05090d, 1.);
        p.rect(x, y, 42., 42., if on { GOLD } else { 0x8f7446 }, 1.);
        p.pic(&crate::village::tool_pic(t), x, y, 39., 39., if play { WHITE } else { 0xb0b0b0 }, 1.);
        if p.inside(x, y, 46., 46.) { p.tip = Some((format!("{}  [{}]", t.name(), ["Z", "X", "C"][j.min(2)]), format!("{} Used up, costs no AP.", t.text()))) }
    }

    // The end of the turn, and its price.
    let quiet = !play;
    let lit = p.button(1420., 838., 290., 80., "End turn", if quiet { Cmd::No("Wait.") } else { Cmd::End }, true);
    if quiet {
        p.hot = p.hot.filter(|c| *c != Cmd::No("Wait."));
        p.rect(1420., 836., 280., 70., INK, 0.45);
    } else {
        let next = if lit { &g.omen } else { next };
        let (text, c) = match next.loss {
            _ if next.dead => ("You would fall".to_string(), CORAL),
            _ if next.done => ("The goal would be reached".to_string(), GOLD),
            _ if next.fire >= f.fire && f.fire_at().is_some() => ("The fire would die".to_string(), CORAL),
            0 => ("You take no harm".to_string(), TEAL),
            n if n < 0 => (format!("HP {hp} to {}", hp - n), 0xa7e58a),
            n => (format!("HP {hp} to {}", hp - n), CORAL),
        };
        p.loud(1420., 776., 25., c, 1., text);
        if let Some(h) = next.brave.and_then(|id| f.unit(id)).map(|u| &u.hunter) {
            p.loud(1420., 746., 20., GOLD, 1., format!("{} takes the blow for you", h.name));
        } else if f.board.goal == Goal::Fire && next.fire > 0 {
            p.loud(1420., 746., 20., 0xffb35c, 1., format!("Fire {} to {}", f.fire, f.fire - next.fire));
        }
        if let Some((id, grows)) = next.meals.first() {
            let name = f.unit(*id).map_or("It".to_string(), |u| u.hunter.name.clone());
            let y = if next.brave.is_some() || f.board.goal == Goal::Fire && next.fire > 0 { 720. } else { 746. };
            p.loud(1420., y, 20., BONE, 1., format!("{name} eats and {}", if *grows { "evolves" } else { "heals" }));
        } else if next.drain > 0 {
            p.loud(1420., if next.brave.is_some() || f.board.goal == Goal::Fire && next.fire > 0 { 720. } else { 746. }, 20., 0xcdb0ff, 1., format!("-{} AP next turn", next.drain));
        }
    }
    // Why this valley is not like the others.
    let echo = g.run().and_then(|r| r.trip.as_ref()).and_then(|t| t.stops.get(t.at?)).and_then(|s| s.echo.as_ref());
    if let Some(e) = echo.filter(|_| f.turn < 3 && s.over.is_none() && f.play.is_none()) {
        let a = span(g.t, 1.2, 0.5);
        if a > 0.9 {
            let w = e.why.chars().count().max(e.twist.name().len() + e.twist.text().len() + 2) as f32 * 8.6 + 40.;
            p.rect(w * 0.5, 96., w, 62., INK, 0.72);
            p.left(24., 83., 18., if e.twist.kind() { 0xa7e58a } else { CORAL }, &e.why);
            p.left(24., 108., 16., MILK, format!("{}: {}", e.twist.name(), e.twist.text()));
        }
    }
}
/// One line of numbers and one line of words.
pub fn describe(f: &Fight, known: Known) -> String {
    let (k, n) = (known.skill, f.dealt(known));
    let mut v = format!("{} AP. ", k.cost());
    if n > 0 {
        v += &format!("{n} damage. ");
    }
    if known.range() > 2 {
        v += &format!("Reaches {} hexes. ", known.range());
    }
    v += k.text();
    for g in known.gift.into_iter().chain(known.second).chain(known.lent) {
        v += &format!("\n{}: {}", g.name(), g.graft());
    }
    if k.rest() > 0 {
        let n = f.hero.rest(known);
        v += &if n == 1 { "\nReady again next turn.".to_string() } else { format!("\nReady again after {n} turns.") };
    }
    v
}
pub fn portrait(p: &mut Canvas, class: usize, x: f32, y: f32, s: f32) {
    p.glyph(Icon::Dot, x, y, s * 0.86, s * 0.86, 0x12313c, 1.);
    let c = vec2(256. + 512. * class as f32, 246.);
    p.stamp("art/lineages", Some(Rect::from_center_size(c, Vec2::splat(400.))), x, y - s * 0.01, s * 0.66, s * 0.66, 0., WHITE, 1.);
    p.pic("ui/ring", x, y, s, s, WHITE, 1.);
}

/// The hunter under the cursor, told once and in full, on the side away from it.
fn card(p: &mut Canvas, g: &Game, f: &Fight, u: &Unit) {
    let h = &u.hunter;
    let x = if spot(u.at).x > 800. { 192. } else { 1408. };
    let mut lines: Vec<(&str, String, String)> = vec![];
    for g in h.gift.into_iter().chain(h.second) {
        lines.push((gift_icon(g), g.name().into(), g.text().into()));
    }
    if let Some(s) = u.skill() {
        lines.push((skill_icon(h.body.skill()), s.name().to_string(), h.body.threat().into()));
    }
    let kin = h.parents.is_some();
    // Who it is to you, in its most telling sentence.
    let run = g.run();
    let known = run.filter(|r| u.friend || kin || r.life(h.id).deeds.len() > 1).map(|r| if let Some(i) = &h.loot { format!("It has your {}.", i.name) } else if u.friend { r.now(h.id) } else { r.who(h.id).swap_remove(0) + if h.felled > 0 { " Worth 4 more XP." } else { "" } });
    let tale = known.map_or(vec![], |t| wrap(&t, 36));
    let mut tall = 144. + lines.len() as f32 * 72. + if tale.is_empty() { 0. } else { 26. + tale.len() as f32 * 21. };
    if u.friend { tall += 26. }
    p.slab(x, 132. + tall * 0.5, 340., tall);
    let (l, mut y) = (x - 152., 160.);
    p.title_left(l, y, 25., if kin { BONE } else { MILK }, &h.name);
    y += 28.;
    p.left(l, y, 17., if u.friend { TEAL } else if u.crowned { GOLD } else { GRAY }, format!("{}{}", title(h), if u.friend { ", yours" } else if u.crowned { ", the leader" } else { "" }));
    y += 26.;
    p.left(l, y, 17., MILK, format!("HP {}/{}    Moves {} hexes", u.hp, u.max_hp, h.speed()));
    y += 27.;
    let (text, c) = match u.blow {
        Some(b) if b.aim.is_some() && f.marks(u).is_empty() => ("It can't see you from there".into(), TEAL),
        Some(b) => (format!("This turn: {}, {} damage", b.skill.map_or(if h.range() > 1 { "shot" } else { "bite" }.into(), |s| s.name().to_lowercase()), f.force(u, b)), if u.friend { TEAL } else { CORAL }),
        None if u.dazed => ("Stunned: no blow this turn".into(), 0xcdb0ff),
        None if u.open() => ("Open: your next hit counts double".into(), GOLD),
        None if u.friend => ("Send it to mark a blow".into(), MILK),
        None => ("No blow this turn".into(), TEAL),
    };
    p.left(l, y, 17., c, text);
    y += 52.;
    for (icon, name, text) in lines {
        p.badge(icon, l + 21., y, 42., WHITE);
        p.left(l + 54., y - 20., 17., GOLD, name);
        p.prose(l + 54., y, 15., MILK, 34, -1, &text);
        y += 72.;
    }
    y -= 18.;
    if u.friend && let Some(r) = run {
        life::hearts(p, l + 28., y, 17., r.bond(h.id));
        y += 26.;
    }
    if !tale.is_empty() {
        for t in &tale {
            p.left(l, y, 16., if h.felled > 0 { CORAL } else { BONE }, t);
            y += 21.;
        }
        p.left(l, y + 2., 14., GRAY, "Right click for its story");
    }
}

/// What you chose happens to the one you were looking at, not to a speck on the board.
fn sentence(p: &mut Canvas, g: &Game, s: &Show) {
    let Some((a, finished, t, word)) = &s.sentence else { return };
    let hart = a.hunter.as_ref().is_some_and(|h| h.body == Body::Hart);
    if hart && !*finished { return walks_home(p, g, a, *t, word) }
    // The same moment for everybody, only longer for the Hart.
    let t = *t * 0.6 / verdict_len(a, *finished);
    let away = span(t, 0.36, 0.22);
    p.rect(800., 450., 5000., 3000., INK, 0.9 * (1. - away));
    let mut fig = puppet(a, g, p.art);
    (fig.x, fig.y, fig.h, fig.fade, fig.tint) = (800., 610., tall(a, p.art) * 2.5, 1., WHITE);
    if *finished {
        fig.burn = span(t, 0., 0.5);
        fig.glow = (0xff9a4a, 0.8 * (1. - fig.burn));
        p.glow(800., 480., 900., 0xff7a3c, 0.4 * (1. - away));
        p.puppet(&fig);
        for i in 0..26 {
            let (a, b) = (toss(i), toss(i + 40));
            let k = ((t - 0.25 * b) / 0.38).clamp(0., 1.);
            if k > 0. {
                p.piece(EMBER, 620. + 360. * a + 40. * (k * 5. + a * 9.).sin(), 620. - 110. * toss(i + 9) - 300. * k, 34. * (1. - 0.6 * k), 34. * (1. - 0.6 * k), 0., WHITE, 1. - k * k);
            }
        }
    } else {
        // It gets up, looks at you, and is gone.
        let run = ((t - 0.2) / 0.36).max(0.);
        scene(&mut fig, false, t, &[(-1., 0.1, Pose::Down), (0., 0.16, Pose::Rest)]);
        if run > 0. {
            walk(&mut fig, a.hunter.as_ref().map(|h| h.body), run * 3.2);
            fig.drag = vec2(-60. * run.min(1.), 0.);
        }
        fig.face = if run > 0. { 1. } else { -1. };
        fig.x += 1150. * run * run;
        fig.y -= (run.min(1.) * 3.14).sin() * 110.;
        fig.glow = (BONE, 0.8);
        p.glow(800., 480., 900., BONE, 0.3 * (1. - away));
        p.piece(WHIRL, 800., 600., 420. + 700. * t, 300. + 420. * t, 0., WHITE, 1. - span(t, 0.2, 0.36));
        p.puppet(&fig);
    }
    p.whisper(800., 700., 38., GOLD, span(t, 0.05, 0.15) * (1. - away), word);
    if *finished {
        // What it was worth flies into the bar.
        for i in 0..9 {
            let k = ((t - 0.2 - 0.02 * i as f32) / 0.22).clamp(0., 1.);
            if k > 0. && k < 1. {
                let at = vec2(800., 690.).lerp(vec2(250., 821.), k * k) - vec2(0., (k * 3.14).sin() * (40. + 60. * toss(i)));
                p.glow(at.x, at.y, 34., GOLD, 0.9);
                p.glyph(Icon::Dot, at.x, at.y, 9., 9., 0xfff6d8, 1.);
            }
        }
        p.glow(306., 821., 420., GOLD, 0.5 * span(t, 0.4, 0.05) * (1. - span(t, 0.46, 0.14)));
    }
}
/// The blow that would have been your last, and who took it.
fn shield(p: &mut Canvas, g: &Game, s: &Show) {
    let Some((a, foe, t)) = &s.brave else { return };
    let (t, k) = (*t, span(*t, 0., 0.12) * (1. - span(*t, BRAVE - 0.3, 0.3)));
    let hit = t - 0.62;
    p.rect(800., 450., 5000., 3000., INK, 0.93 * k);
    if hit > 0. && !g.save.still { p.off = vec2((t * 90.).sin(), (t * 71.).cos()) * 13. * (1. - span(hit, 0., 0.4)) }
    p.glow(800., 470., 1100., GOLD, 0.34 * k);
    let still = |mut f: Puppet, x: f32, y: f32, h: f32, face: f32| { (f.x, f.y, f.h, f.face, f.fade, f.light, f.flash, f.tint, f.lean) = (x, y, h, face, k, Vec3::ONE, (WHITE, 0.), WHITE, 0.); f };
    // You, behind it.
    let you = still(puppet(&s.hero, g, p.art), 1130., 655., 440., -1.);
    p.puppet(&Puppet { tint: 0x9aa6b8, ..you });
    // The one that meant to end it.
    let lunge = span(t, 0.42, 0.2);
    let mut f = still(puppet(foe, g, p.art), 330. + 150. * lunge * lunge - 60. * span(hit, 0.05, 0.4), 650., tall(foe, p.art) * 1.9, 1.);
    (f.now, f.was, f.mix) = if hit > 0.5 { (Pose::Rest.frame(false), 0, 1.) } else if t > 0.42 { (Pose::Hit.frame(false), Pose::Wind.frame(false), span(t, 0.42, 0.08)) } else { (Pose::Wind.frame(false), 0, 1.) };
    f.glow = (CORAL, 0.8);
    p.puppet(&f);
    // And the one in between.
    let jump = span(t, 0.16, 0.42);
    let mut f = still(puppet(a, g, p.art), 1330. - 560. * jump + 46. * span(hit, 0., 0.12), 668. - (jump * 3.14).sin() * 210., tall(a, p.art) * 2.1, -1.);
    (f.now, f.was) = if hit > 0. { (Pose::Hurt.frame(false), Pose::Leap.frame(false)) } else { (Pose::Leap.frame(false), Pose::Rest.frame(false)) };
    f.mix = if hit > 0. { span(hit, 0., 0.06) } else { span(t, 0.1, 0.08) };
    f.flash = (WHITE, 1. - span(hit, 0., 0.25) - (hit < 0.) as i32 as f32);
    f.glow = (GOLD, 1.);
    p.puppet(&f);
    if hit > 0. {
        let big = 420. * ease(hit * 9.) + 120. * hit;
        p.piece(STAR, 640., 500., big, big, 0.2, WHITE, 1. - span(hit, 0.14, 0.2));
        for i in 0..16 {
            let (a, b) = (toss(i) * 6.28, 180. + 420. * toss(i + 30));
            let q = vec2(690., 510.) + Vec2::from_angle(a) * b * (1. - (-hit * 4.).exp()) + vec2(0., 160. * hit * hit);
            let size = 34. + 30. * toss(i + 60);
            p.piece(if i % 2 == 0 { LEAF } else { EMBER }, q.x, q.y, size, size, a + hit * 3., WHITE, 1. - span(hit, 0.35, 0.5));
        }
    }
    let name = a.hunter.as_ref().map_or("", |h| &h.name);
    p.whisper(800., 176., 54., GOLD, k * span(t, 0.3, 0.2), name);
    p.whisper(800., 236., 27., BONE, k * span(hit, 0., 0.2), "throws itself in front of you.");
    p.off = Vec2::ZERO;
}
/// The last mercy: the Hart gets up, calls once, turns and walks off. Nobody hurries it.
fn walks_home(p: &mut Canvas, g: &Game, a: &Actor, t: f32, word: &str) {
    let end = verdict_len(a, false);
    let away = span(t, end - 0.5, 0.45);
    p.rect(800., 450., 5000., 3000., INK, 0.92 * (1. - away));
    let mut fig = puppet(a, g, p.art);
    let go = (t - 2.05).max(0.);
    (fig.x, fig.y, fig.h, fig.tint) = (800. + 250. * go, 630. - 12. * go, tall(a, p.art) * (2.3 - 0.4 * span(t, 0.1, 0.6) - 0.1 * go), WHITE);
    fig.face += (1. - fig.face) * span(t, 1.8, 0.3);
    use Pose::{Call, Down, Pass, Rest};
    // Head high, one leg after the other.
    scene(&mut fig, false, t, &[(-1., 0.1, Down), (0.2, 0.5, Rest), (0.95, 0.45, Call), (1.7, 0.35, Rest), (2.05, 0.4, Pass), (2.45, 0.4, Rest), (2.85, 0.4, Pass), (3.25, 0.4, Rest), (3.65, 0.4, Pass)]);
    fig.drag = vec2(-14. * go.min(1.), 0.);
    (fig.fade, fig.glow) = (1. - away, (BONE, 0.7));
    p.glow(fig.x, 460., 1100., 0xf2e2c0, 0.32 * (1. - away));
    let call = span(t, 0.95, 1.3);
    p.piece(WHIRL, 800., 610., 460. + 900. * call, 240. + 420. * call, 0., WHITE, 0.9 * span(t, 0.95, 0.2) * (1. - call));
    p.puppet(&fig);
    p.whisper(800., 730., 42., GOLD, span(t, 1., 0.4) * (1. - away), word);
}
/// Finish or spare.
fn judge(p: &mut Canvas, g: &Game, f: &Fight, s: &Show) {
    let id = f.kneeling[0];
    let (Some(u), Some(a), Some(run)) = (f.unit(id), s.units.iter().find(|a| a.id() == id), g.run()) else { return };
    let k = span(g.asked, 0., 0.3);
    p.cover(0.62 * k);
    p.off.y = (1. - k) * 26.;
    p.glyph(Icon::Dot, 800., 480., 1100., 760., INK, 0.55 * k);
    let mut fig = puppet(a, g, p.art);
    (fig.x, fig.y, fig.h) = (800., 630., fig.h * 2.3);
    fig.glow = (BONE, 0.7);
    p.glow(800., 500., 720., 0xf2e2c0, 0.2);
    let h = &u.hunter;
    life::beast(p, run, h, fig);
    p.whisper(800., 178., 44., BONE, 1., format!("{} kneels", h.name));
    let hart = h.body == Body::Hart;
    if !hart {
        p.whisper(800., 222., 20., MILK, 1., title(h));
        if run.bond(id) > 0 { life::hearts(p, 800., 258., 22., run.bond(id)) }
    }
    // Who it is to you, and what it has to say about it.
    let mut line = 664.;
    if let Some(w) = run.lore.pleas.iter().find(|w| w.who == id) {
        for t in wrap(&format!("\"{}\"", w.text), 40) {
            p.whisper(800., line, 25., GOLD, 1., t);
            line += 32.;
        }
    }
    for t in run.who(id).iter().flat_map(|t| wrap(t, 50)) {
        p.whisper(800., line, 21., BONE, 1., t);
        line += 28.;
    }

    let skill = h.body.skill();
    let lesson = f.lesson(h);
    let taken = f.hero.learned.iter().any(|l| l.skill == skill);
    let n = f.hero.learned.len();
    let full = !taken && lesson.is_some() && n >= f.hero.slots();
    // Small icons on the card pick what to forget.
    let old = |j: usize| vec2(1270. + (j as f32 - (n - 1) as f32 * 0.5) * 62., 482.);
    let slot = (0..n).find(|&j| full && n > 1 && p.inside(old(j).x, old(j).y, 58., 58.)).unwrap_or(weakest(f));
    for (i, x) in [330., 1270.].into_iter().enumerate() {
        let over = p.hit(x, 440., 350., 450., if i == 0 { Cmd::Finish } else { Cmd::Spare(slot) });
        let y = 440. - if over { 6. } else { 0. };
        if over {
            p.glow(x, y, 680., if i == 0 { CORAL } else { BONE }, 0.22);
        }
        p.card(x, y, 350., 450., over);
        p.key(x - 134., y - 182., if i == 0 { "1" } else { "2" });
        p.pic(if i == 0 { "ui/skull" } else { "ui/sprout" }, x, y - 146., 92., 92., WHITE, 1.);
        p.title(x, y - 74., 37., if i == 0 { MILK } else { BONE }, if i == 0 { "Finish" } else { "Spare" });
        if hart {
            p.prose(x, y - 10., 20., MILK, 26, 0, if i == 0 { "The nights end here." } else { "Let it go home." });
            continue;
        }
        if i == 0 {
            // What it is worth, as a piece of the bar.
            let (xp, need) = (h.xp(), f.hero.need());
            p.cap(x, y - 14., 30., GOLD, format!("+{xp} XP"));
            let (now, then) = (f.hero.xp as f32 / need as f32, (f.hero.xp + xp) as f32 / need as f32);
            p.bar(x, y + 24., 236., 13., now, then.min(1.), GOLD);
            let up = f.hero.xp < need && f.hero.xp + xp >= need;
            p.center(x, y + 52., 17., if up { GOLD } else { GRAY }, if up { "Enough for a new level".to_string() } else { format!("{} of {need}", f.hero.xp + xp) });
            p.prose(x, y + 104., 19., MILK, 25, 0, if h.felled > 0 { "It brought you down once. Its line ends here." } else if h.family() { "Double, for blood you let live. Its line ends here." } else { "Its line ends here." });
            // Who of yours has to watch.
            for (j, m) in run.mourners(id).iter().take(2).enumerate() {
                let Some(o) = run.known(m.0) else { continue };
                let (text, y) = (format!("{} loses a heart", o.name), y + 160. + j as f32 * 25.);
                let half = text.chars().count() as f32 * 4.1;
                p.pic("ui/heart-broken", x - half - 6., y, 25., 22., WHITE, 1.);
                p.center(x + 12., y, 17., CORAL, text);
            }
            continue;
        }
        let mut row = y - 14.;
        let mut say = |p: &mut Canvas, icon: &str, text: &str, c: u32| {
            p.badge(icon, x - 122., row, 42., WHITE);
            p.left(x - 90., row, 18., c, text);
            row += if full && icon == skill_icon(skill) { 106. } else { 54. };
        };
        match lesson {
            Some(new) => {
                let gifts: Vec<_> = new.gift.into_iter().chain(new.second).map(Gift::name).collect();
                say(p, skill_icon(skill), &format!("You learn {}{}", gifts.iter().map(|g| format!("{g} ")).collect::<String>(), skill.name()), GOLD);
                if p.inside(x, y - 14., 300., 50.) {
                    p.tip = Some((skill.name().into(), describe(f, new)));
                }
            }
            None => say(p, "rest", &format!("You heal {MERCY} HP"), 0xa7e58a),
        }
        if full {
            let l = f.hero.learned[slot];
            p.left(x - 90., y + 14., 15., GRAY, format!("in place of {}", l.skill.name()));
            for j in (0..n).filter(|_| n > 1) {
                let (c, l) = (old(j) + vec2(0., y - 440.), f.hero.learned[j]);
                p.hit(old(j).x, old(j).y, 58., 58., Cmd::Spare(j));
                if j == slot {
                    p.rect(c.x, c.y + 8., 48., 48., CORAL, 1.);
                }
                p.badge(skill_icon(l.skill), c.x, c.y + 8., 40., if j == slot { WHITE } else { 0x7a858c });
            }
        }
        if f.board.goal != Goal::Hart {
            say(p, "young", "It may have a child tonight", BONE);
        }
        if f.board.goal == Goal::Elder && u.crowned {
            say(p, "elder", "It will stand with the Hart", CORAL);
        } else if run.heir().is_none() && f.spared.is_empty() && run.eve() < NIGHTS {
            say(p, "elder", "It will be this region's Elder", CORAL);
        } else if !run.grove.contains(&h.blood()) {
            say(p, "grove", "New blood for the Grove", BONE);
        }
    }
    if !hart && run.life(id).deeds.first().is_some_and(|d| d.0 < run.night) { p.button(330., 706., 270., 56., "Its story", Cmd::Open(Menu::Life(id)), false); }
    // A lesson may cost you more than it brings.
    if lesson.is_some() && (full || taken) && !hart {
        let over = p.button(1270., 706., 270., 56., "Keep my skills", Cmd::Spare(KEEP), false);
        if over {
            p.tip = Some(("Spare, but learn nothing".into(), format!("You heal {MERCY} HP instead.")));
        }
    }
    p.off = Vec2::ZERO;
}

fn verdict(p: &mut Canvas, g: &Game, f: &Fight, o: Outcome, t: f32) {
    let k = span(t, 0.2, 0.5);
    p.rect(800., 430., 5000., 190. * k, INK, 0.72 * k);
    let (head, line, c) = match o {
        Outcome::Goal if f.board.goal == Goal::Hart => ("The night is over", "", GOLD),
        Outcome::Goal if f.board.goal == Goal::Elder => ("The Elder is beaten", "", GOLD),
        Outcome::Goal => ("The valley is yours", "", GOLD),
        Outcome::Failed if f.board.goal == Goal::Fire => ("The fire is out", "No XP, no amber. The way stays open.", CORAL),
        Outcome::Failed if f.plays(Scene::Duel) => ("It walks away", "No XP, no amber. The way stays open.", CORAL),
        Outcome::Failed => ("Nobody is left to break them", "No XP, no amber. The way stays open.", CORAL),
        Outcome::Dead if f.board.goal == Goal::Hart => ("You fall", "", CORAL),
        Outcome::Dead => ("You fall", "", CORAL),
    };
    p.whisper(800., 412., 60., c, k, head);
    let a = span(t, 0.6, 0.5);
    p.whisper(800., 474., 22., MILK, a, line);
    if let Some(run) = g.run().filter(|_| o == Outcome::Dead && f.board.goal != Goal::Hart && a > 0.) {
        let who = f.last.and_then(|id| f.unit(id)).map_or("The dark".into(), |u| u.hunter.name.clone());
        let (nights, levels) = run.toll(f.board.goal);
        let mut line = format!("{who} brought you down.");
        if let Some(cub) = run.beast.as_ref().filter(|b| b.0.minas()) {
            line += &format!(" {} drags you up the stairs. {}.", cub.0.name, if nights == 1 { "One night is gone".into() } else { format!("{nights} nights are gone") });
        } else if nights > 0 {
            line += &format!(" You wake at home {nights} night{} later.", if nights == 1 { "" } else { "s" });
        }
        if levels > 0 {
            line += &format!(" {} gains {levels} level{}.", if run.eve() < NIGHTS { "The Elder" } else { "The White Hart" }, if levels == 1 { "" } else { "s" });
        }
        p.whisper(800., 474., 24., MILK, a, line);
        if !run.sack.empty() { p.whisper(800., 505., 19., CORAL, a, "Your sack is gone, and somebody has the best of it.") }
    }
    if let Some(run) = g.run().filter(|_| o == Outcome::Goal && f.board.goal != Goal::Hart && a > 0.) {
        let mut line = format!("+{} XP", GOAL_XP * if f.board.goal == Goal::Elder { 2 } else { 1 } + LAIR_XP * run.hard as i32);
        if !f.hares.is_empty() {
            line += "     +1 XP, the hare got away";
        }
        if let n @ 1.. = run.mend(&f.hero) {
            line += &format!("     +{n} HP");
        }
        p.whisper(800., 474., 24., MILK, a, line);
        if let Some(l) = f.told().filter(|_| run.valleys > 0) { p.whisper(800., 506., 20., GOLD, a, l) }
        if let Some(u) = f.units.iter().find(|u| u.friend && u.hunter.minas()).filter(|_| run.valleys == 0) { p.whisper(800., 505., 21., GOLD, a, format!("{} follows you home.", u.hunter.name)) }
    }
}
