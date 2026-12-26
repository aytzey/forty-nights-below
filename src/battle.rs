//! The board, the figures on it and what your next click would do.
use crate::{dress::*, field::*, game::*, kit::*, paint::*, show::*};
use nights_rules::*;
mod air;
use air::*;
mod hud;
use hud::*;
pub use hud::skill_icon;

/// Below this the page belongs to your skills.
const FLOOR: f32 = 770.;
/// Where you could go.
const DEEP: u32 = 0x0e979d;
/// How big a body is painted.
pub fn tall(a: &Actor, art: &Art) -> f32 {
    wear(&a.kind, art).1 * if a.man() { 1. } else if a.heavy() { 1.12 } else { 0.87 }
}
fn puppet(a: &Actor, g: &Game, art: &Art) -> Puppet {
    let (sheet, h) = (wear(&a.kind, art).0, tall(a, art));
    let phase = a.id as f32 * 1.7;
    let t = g.now;
    let alive = a.stands() && !a.asleep;
    let flying = a.beast().is_some_and(|b| b.body == Body::Moth) && !a.down();
    let float = if flying { 12. + (t * 2.6 + phase).sin() * 5. } else { 0. };
    let (burn, fade) = match a.gone {
        Some((true, k)) if !a.man() => (k.max(0.) / 0.8, 1.),
        Some((true, k)) => (0., 1. - span(k, 1., 0.5)),
        Some((false, k)) => (0., 1. - span(k, 0.35, 0.4)),
        None => (0., 1.),
    };
    // The one that is hit trembles while the picture holds still.
    let shiver = if a.sting > 0.85 && a.speed.length() < 900. { (t * 190.).sin() * 3.5 } else { 0. };
    let run = (a.speed.x.abs() / 9000.).min(0.13);
    Puppet {
        sheet, h, burn, fade, now: a.pose.frame(a.man()), was: a.was.frame(a.man()), mix: a.mix,
        x: a.at.x + a.lunge.x + shiver, y: a.at.y + 24. + a.lunge.y - a.lift - float, face: a.face.signum() * a.face.abs().max(0.6), squash: a.squash() * (1. - run),
        lean: a.lunge.x * 0.0022 + if a.asleep { (t * 1.2 + phase).sin() * 0.03 } else { 0. },
        sway: if alive { ((t * 1.7 + phase).sin() * 0.022 + wind(a.at.x, t)) * -a.face.signum() } else { 0. },
        tint: blend(WHITE, 0xff8a70, a.sting * 0.55),
        breath: if alive { (t * 2.3 + phase).sin() * 0.034 } else { 0.012 * (1.4 * t).sin() },
        flash: (a.flash_col, a.flash.min(1.)), grey: if a.asleep { 0.5 } else { 0. },
        t: 1. + t + phase, look: a.nod, drag: a.drag.0, feet: a.feet,
        ..default()
    }
}
/// The figure of somebody on the board, for shadows and mirrors on the ground.
pub fn figure_of(a: &Actor, g: &Game, art: &Art) -> Puppet {
    puppet(a, g, art)
}
pub fn draw(p: &mut Canvas, g: &Game, f: &Fight) {
    let Some(s) = &g.show else { return };
    let here = place(&f.board);
    let play = g.idle() && g.menu.is_none();
    let shake = if g.save.still { 0. } else { s.shake * s.shake * 9. };
    p.off = s.cam + vec2((g.now * 91.).sin(), (g.now * 77.).cos()) * shake;
    p.lens = (s.eye, s.zoom);
    let dark = if f.dark { 0.85 } else { 0.25 };
    p.backdrop(here.plate, 0., 0x3a4048);
    p.ground(here.plate);
    p.lie = Lie::Ground;
    let mouse = near(p.mouse);

    // ---- whom the cursor is on: a painted body counts as its hex, the front one first
    let mut bodies: Vec<&Actor> = s.units.iter().filter(|a| a.stands()).collect();
    bodies.sort_by(|a, b| b.at.y.total_cmp(&a.at.y));
    let on = |a: &&&Actor| {
        let (at, k) = far(a.at);
        let (h, d) = (tall(a, p.art) * crown(&a.kind), (p.mouse - at) / k);
        d.x.abs() < 36. && (24. - h * 0.88..24.).contains(&d.y)
    };
    let body = bodies.iter().find(on).map(|a| a.hex);
    let over = body.or_else(|| hex_at(mouse)).filter(|_| play && (110. ..FLOOR).contains(&p.mouse.y));
    let me = g.me();
    let map = me.filter(|_| play).map(|u| f.reach(u.id)).unwrap_or_default();
    let reach: Vec<Hex> = Hex::all().filter(|h| map.get(h.idx()).is_some_and(|x| x.is_some())).collect();
    let targets = if play && !f.again { f.aims(g.slot) } else { vec![] };
    let light = ground_layer(p, g, f, s, &here, dark);
    let hex = |p: &mut Canvas, name: &str, h: Hex, k: f32, col: u32, a: f32| p.pic(name, spot(h).x, spot(h).y, HEX.x * k, HEX.y * k, col, a);
    for &h in &reach { hex(p, "gen/hex", h, 1., DEEP, 0.1) }
    outline(p, &reach, DEEP, 1.);
    for &h in targets.iter().filter(|&&h| f.on(h).is_some()) { hex(p, "gen/ring", h, 0.97, GOLD, 0.9) }
    for &h in &s.flames { flame(p, g, h) }
    if let Some(u) = me.filter(|_| play) { hex(p, "gen/ring", u.at, 1.04, BONE, 0.8 + 0.2 * (g.now * 4.).sin()) }
    if let Some(h) = over.filter(|&h| f.board.tile(h) != Tile::Rock) { hex(p, "gen/ring", h, 1., if targets.contains(&h) || reach.contains(&h) { GOLD } else { INK }, 0.9) }
    let from = g.plan.as_ref().and_then(|p| if let Act::Do(h, _) = p.act { Some(h) } else { None }).or(g.stand);
    if let (Some(u), Some(to)) = (me.filter(|_| play), from) {
        for w in f.path(u.id, to).windows(2) { dots(p, (spot(w[0]), 0.), (spot(w[1]), 0.), GOLD, 1., g.now) }
    }
    under(p, s);

    // ---- everything that stands, back to front
    let mut stands: Vec<(f32, Result<&Actor, Hex>)> = Hex::all().filter(|&h| f.board.tile(h) == Tile::Rock).map(|h| (spot(h).y, Err(h))).collect();
    stands.extend(s.units.iter().map(|a| (s.depth(a), Ok(a))));
    stands.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, x) in stands {
        match x {
            Err(h) => {
                let (c, k) = (spot(h), salt(h, 3));
                let (kind, w, high) = block(here.land, k);
                p.lie = Lie::Foot(c);
                p.lit(&format!("kit/{}-{kind}", here.land), c.x, c.y + 40. - w * high * 0.5, w, w * high, k / 7 % 2 == 0 && kind != "stone", light.at(c, 0.62), light.lamp(c), 0.);
            }
            Ok(a) => {
                let mut fig = puppet(a, g, p.art);
                (fig.light, fig.lamp) = (light.at(a.at, 0.95) * s.glare(a), light.lamp(a.at));
                p.lie = Lie::Foot(a.at);
                p.pic("gen/glow", fig.x - a.lunge.x * 0.4, a.at.y + 21., fig.h * 1.1, fig.h * 0.34, 0x030608, 0.75 * fig.fade);
                if a.stands() {
                    if a.man() { fig.glow = (TEAL, 0.8) } else if a.heavy() { fig.glow = (0xffd873, 1.) }
                    if over == Some(a.hex) { fig.glow = (GOLD, 1.) }
                }
                dressed(p, &fig, &a.kind);
            }
        }
    }
    p.lie = Lie::Ground;
    // Where you would stand.
    if let (Some(u), Some(to)) = (me.filter(|_| play), from.filter(|&h| me.is_some_and(|u| u.at != h))) && let Some(a) = s.actor(u.id) {
        let at = spot(to);
        p.lie = Lie::Foot(at);
        let ghost = Puppet { x: at.x, y: at.y + 24., fade: 0.6, ..puppet(a, g, p.art) };
        dressed(p, &ghost, &a.kind);
    }
    air_layer(p, s);
    p.lens = (Vec2::ZERO, 1.);
    p.off = Vec2::ZERO;
    p.lie = Lie::Page;
    weather(p, g, here.land, here.air, dark);
    heads(p, g, f, s, play);
    p.vignette(0.5);

    // ---- your click
    if play && let Some(h) = over { p.hot = Some(g.click(h)) }
    hud(p, g, f, s, play, over);
}
fn flame(p: &mut Canvas, g: &Game, h: Hex) {
    let c = spot(h);
    let flick = 1. + 0.05 * (g.now * 9. + salt(h, 1) as f32).sin();
    p.glow(c.x, c.y, 190., 0xff8a3c, 0.3);
    p.lie = Lie::Foot(c);
    p.puppet(&Puppet { sheet: "props/flame".into(), x: c.x, y: c.y + 17., h: 50. * flick, sway: (g.now * 7. + salt(h, 4) as f32).sin() * 0.16, ..default() });
    p.embers(c, 4, g.now);
    p.lie = Lie::Ground;
}
