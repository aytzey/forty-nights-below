//! The board, the figures on it and what your next click would do.
use crate::{card, dress::*, field::*, game::*, icon, kit::*, paint::*, show::*};
use nights_rules::*;
mod air;
use air::*;
pub mod hud;
use hud::*;
pub use hud::TITLE;
mod signs;
pub use signs::{BLOOD, Memory, Omen, YARN, example, from_kin, half_heart, lesson, omens, wish};
use signs::*;

/// Below this the page belongs to your skills.
const FLOOR: f32 = 784.;
/// Where you could go. Deep, because the ground is light.
const DEEP: u32 = 0x86b9a9;
/// What your click sets on fire, freezes or shakes.
const HEAT: u32 = 0xdb9a40;
/// How big a body is painted.
pub fn tall(a: &Actor, art: &Art) -> f32 {
    size(a, &a.kind, art)
}
fn size(a: &Actor, k: &Kind, art: &Art) -> f32 {
    wear(k, art).1 * if a.man() { 1. } else if a.heavy() { 1.12 } else { 0.87 }
}
/// Whoever stands right behind somebody steps to the free side of the hex, so that they stay two bodies. A great one in front makes room as well.
fn apart(s: &Show, a: &Actor) -> f32 {
    if !a.stands() { return 0. }
    // The numbers below were found on hexes of 166 pixels.
    let u = HEX.x / 166.;
    let x = |a: &Actor| far(a.at).0.x / u;
    s.units.iter().filter(|o| o.stands() && o.id != a.id).map(|o| {
        let d = (o.at - a.at) / u;
        let (behind, room) = if d.y > 0. {
            (d.y, (if o.heavy() { 120. } else { 84. } - (x(a) - x(o)).abs()).max(0.))
        } else {
            (-d.y, if a.heavy() && o.man() { 34. } else { 0. })
        };
        // Only from the row behind, and never with a jump when somebody walks by.
        let k = ((behind - 20.) / 50.).clamp(0., 1.) * ((170. - behind) / 40.).clamp(0., 1.) * ((130. - d.x.abs()) / 40.).clamp(0., 1.);
        (-d.x / 30.).clamp(-1., 1.) * k * room
    }).sum::<f32>().clamp(-50., 50.) * u
}
/// The place on the page over somebody's head, and how large things are there.
pub fn head(s: &Show, a: &Actor, art: &Art) -> (Vec2, f32) {
    let (at, k) = far(a.at + vec2(apart(s, a), 0.));
    (at + vec2(a.lunge.x * 0.5, 24. - tall(a, art) * crown(&a.kind) - a.lift + a.low()) * k, k)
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
        Some((true, k)) => (0., if a.lies { 1. } else { 1. - span(k, 1., 0.5) }),
        Some((false, k)) => (0., 1. - span(k, 0.35, 0.4)),
        None => (0., 1.),
    };
    // The one that is hit trembles while the picture holds still.
    let shiver = if a.sting > 0.85 && a.speed.length() < 900. { (t * 190.).sin() * 3.5 } else { 0. };
    let run = (a.speed.x.abs() / 9000.).min(0.13);
    // Whoever stands on the Edge hardly stands.
    let edge = a.man() && a.hp <= 0 && alive;
    let weak = edge || alive && !a.man() && a.hp * 10 <= a.max_hp * 3;
    let mut fig = Puppet {
        sheet, h, burn, fade, now: a.pose.frame(a.man()), was: a.was.frame(a.man()), mix: a.mix,
        x: a.at.x + a.lunge.x + shiver + g.show.as_ref().map_or(0., |s| apart(s, a)), y: a.at.y + 24. + a.lunge.y - a.lift - float + a.low(), face: a.face.signum() * a.face.abs().max(0.6), squash: a.squash() * (1. - run) * if weak { 0.94 } else { 1. },
        lean: a.lunge.x * 0.0022 + if a.asleep { (t * 1.2 + phase).sin() * 0.03 } else if edge { 0.05 * a.face + (t * 1.1).sin() * 0.025 } else { 0. },
        sway: if alive { ((t * 1.7 + phase).sin() * 0.022 + wind(a.at.x, t)) * -a.face.signum() } else { 0. },
        tint: blend(if edge { 0xffc4b4 } else { WHITE }, 0xff8a70, a.sting * 0.55),
        breath: if alive { (t * 2.3 + phase).sin() * 0.034 } else { (if a.lies { 0.05 } else { 0.012 }) * (1.4 * t).sin() },
        flash: (a.flash_col, a.flash.min(1.) * 0.25), grey: if a.asleep { 0.5 } else if edge || a.lies { 0.35 } else { 0. },
        t: 1. + t + phase, look: a.nod, drag: a.drag.0, feet: a.feet,
        ..default()
    };
    if let Some((t, new)) = &a.bloom { evolve(&mut fig, (wear(&a.kind, art).0, h), (wear(new, art).0, size(a, new, art)), *t) }
    fig
}
/// The figure of somebody on the board, for shadows and mirrors on the ground.
pub fn figure_of(a: &Actor, g: &Game, art: &Art) -> Puppet {
    puppet(a, g, art)
}
/// Which neighbour of a hex the cursor is nearest to. Nobody when it is on the middle.
fn beside(p: &Canvas, h: Hex, high: f32) -> Option<Hex> {
    let (at, k) = far(spot(h));
    let d = (p.mouse - at) / k + vec2(0., high);
    if d.x.abs() < 15. { return None }
    h.near().max_by(|&a, &b| { let way = |n: Hex| (spot(n) - spot(h)).normalize().dot(d); way(a).total_cmp(&way(b)) })
}
/// Every hex a skill does something to when it is used on this one.
fn touched(f: &Fight, s: Skill, from: Hex, at: Hex) -> Vec<Hex> {
    let round = |h: Hex| h.near().filter(|&n| f.board.tile(n) != Tile::Rock).collect::<Vec<_>>();
    match s {
        Skill::Blaze => { let d = from.closest(at); std::iter::successors(Some(at), |h| Some(h.step(d))).take(3).take_while(|&h| h.valid() && f.board.tile(h) != Tile::Rock).collect() }
        Skill::Volley | Skill::Moonfire | Skill::Frost => [vec![at], round(at)].concat(),
        Skill::Stomp => round(from),
        _ => vec![],
    }
}
/// How near and how far a skill reaches from where you stand, for those that need nobody to aim at too.
fn ring(s: Skill) -> (i32, i32) {
    match s { Skill::Roar => (1, 4), Skill::Watch => (1, 6), Skill::Stomp => (1, 1), _ => s.reach() }
}
pub fn draw(p: &mut Canvas, g: &Game, f: &Fight) {
    let Some(s) = &g.show else { return };
    let here = place(&f.board);
    let play = g.idle() && g.menu.is_none();
    let set = g.placing() && g.menu.is_none();
    let shake = if g.save.still { 0. } else { s.shake * s.shake * 9. };
    p.off = s.cam + vec2((g.now * 91.).sin(), (g.now * 77.).cos()) * shake;
    p.lens = (s.eye, s.zoom);
    // The deeper, the darker.
    let dark = 0.14 + 0.09 * g.run().map_or(0, |r| r.layer) as f32;
    // Real bodies in a real valley: the page then only holds what is written over it.
    let solid = p.art.solid.as_ref().is_some_and(|q| q.knows(here.plate) && s.units.iter().all(|a| q.has(&a.kind)));
    crate::field::scene(solid);
    if solid && let Some(q) = &mut p.art.solid { q.open(here.plate, |h| if bare() { Tile::Ground } else { s.tiles[h.idx()] }, g.now, dark, p.lens, p.off) }
    if solid && bare() { return }
    if !solid { p.backdrop(here.plate, 0., 0x3a4048); p.ground(here.plate) }
    p.lie = Lie::Ground;
    let mouse = near(p.mouse);

    // ---- whom the cursor is on: a painted body counts as its hex, head and tail too, and a portrait as its body
    // The very middle of a free hex one could stand on or aim at stays ground, whatever hangs over it.
    let open = hex_at(mouse).is_some_and(|h| spot(h).distance(mouse) < 24. && (f.board.tile(h).stands() || play && g.aims(g.slot).contains(&h)) && s.units.iter().all(|a| !a.stands() || a.hex != h));
    let body = s.units.iter().filter(|a| a.stands() && !open && g.carried != Some(a.id)).filter_map(|a| {
        let (at, k) = far(a.at + vec2(apart(s, a), 0.));
        let (h, d) = (tall(a, p.art), (p.mouse - at) / k);
        // Where bodies overlap it is the one whose middle is nearest.
        (d.x.abs() < if a.man() { 36. } else { h * 0.56 } && (24. - h * crown(&a.kind) * 0.88..24.).contains(&d.y)).then_some((d.x.abs(), a))
    }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|b| b.1);
    // While others act Shift tells about whoever the cursor is on. Nothing opens by itself then: it would hide the blow, and it knows how that ends.
    let over = body.map(|a| a.hex).or_else(|| hex_at(mouse)).filter(|_| (118. ..FLOOR).contains(&p.mouse.y));
    let over = g.keyed.or(over).filter(|_| g.menu.is_none());
    p.over = over;
    let seat = seats(f, s).into_iter().find(|r| r.1.contains(p.mouse) && g.menu.is_none()).map(|r| r.0);
    let look = over.and_then(|h| s.units.iter().find(|a| a.stands() && a.hex == h)).map(|a| a.id).or(seat).filter(|_| g.carried.is_none());
    let since = g.rests(look.or(over.map(|h| h.idx() as u32 + (1 << 30))).unwrap_or(1 << 29) + ((play as u32) << 31));

    // ---- your turn: where you can go, and what the skill you hold can do from there
    let me = g.me().filter(|_| play);
    let map = me.map(|u| f.reach(u.id)).unwrap_or_default();
    let reach: Vec<Hex> = Hex::all().filter(|h| map.get(h.idx()).is_some_and(|x| x.is_some())).collect();
    let slot = (0..4).find(|&i| pointed(p, i)).unwrap_or(g.slot);
    let skill = me.and_then(|u| u.person()).and_then(|q| q.skills[slot]).filter(|_| !f.again);
    let targets = if skill.is_some() { g.aims(slot) } else { vec![] };
    let plan = g.plan.as_ref().filter(|_| play || set);
    // Where you will stand, or stand now.
    let from = plan.map(|q| { let Act::Do(h, _) = q.act; h }).or(g.stand).or(me.map(|u| u.at));
    let aim = plan.and_then(|q| if let Act::Do(_, Some((_, at))) = q.act { Some(at) } else { None });

    let light = if solid { lamps(g, f, s, &here, dark) } else { ground_layer(p, g, f, s, &here, dark) };
    if solid { waves(p, s) }
    let hex = |p: &mut Canvas, name: &str, h: Hex, k: f32, col: u32, a: f32| p.pic(name, spot(h).x, spot(h).y, HEX.x * k, HEX.y * k, col, a);
    if set {
        // Where yours may stand before it begins.
        let all: Vec<Hex> = Hex::all().filter(|&h| g.may(h)).collect();
        for &h in &all { hex(p, "gen/hex", h, 1., DEEP, if g.carried.is_some() || g.thorns { 0.24 } else { 0.1 }) }
        outline(p, &all, DEEP, 1.);
        if let Some(u) = g.carried.and_then(|id| f.find(id)) { hex(p, "gen/ring", u.at, 1., BONE, 0.7) }
    }
    if !f.again || g.stand.is_none() { for &h in &reach { hex(p, "gen/hex", h, 1., DEEP, 0.07) } }
    outline(p, &reach, DEEP, 1.);
    for h in Hex::all().filter(|h| s.flames.contains(h)) { flame(p, g, h) }
    if let (Some(k), Some(from)) = (skill, from) {
        // How far it reaches is only worth showing when you ask, or when it is not the everyday one.
        if slot != 0 || slot != g.slot || g.stand.is_some() {
            let (least, most) = ring(k);
            let all: Vec<Hex> = Hex::all().filter(|&h| (least.max(1)..=most).contains(&from.dist(h)) && f.board.tile(h) != Tile::Rock && f.board.sees(from, h)).collect();
            outline(p, &all, HEAT, 0.55);
        }
        for &h in &targets {
            if f.on(h).is_some() { hex(p, "gen/ring", h, 0.97, GOLD, 0.95) } else { hex(p, "gen/hex", h, 0.94, HEAT, 0.16) }
        }
        if let Some(at) = aim { for h in touched(f, k, from, at) { hex(p, "gen/hex", h, 0.96, HEAT, 0.22) } }
    }
    // How far the one you look at can walk.
    if let Some(u) = look.filter(|_| (play || set) && aim.is_none() && g.stand.is_none()).and_then(|id| f.find(id)).filter(|u| !u.man() && !u.asleep) {
        let map = f.reach(u.id);
        let all: Vec<Hex> = Hex::all().filter(|h| map.get(h.idx()).is_some_and(|x| x.is_some())).collect();
        outline(p, &all, CORAL, 0.7);
    }
    // Whoever stands on the Edge stands on red.
    for a in s.units.iter().filter(|a| a.man() && a.stands() && a.hp <= 0) {
        let beat = (g.now * 2.2).sin().max(0.).powi(3);
        p.pic("gen/soft", a.at.x, a.at.y, HEX.x, HEX.y, CORAL, 0.55 + 0.4 * beat);
    }
    let acting = if play { f.who_acts() } else { s.turn }.and_then(|id| s.actor(id)).filter(|a| a.stands());
    if let Some(a) = acting {
        let c = if a.man() { BONE } else { CORAL };
        p.glow(a.at.x, a.at.y, 260., c, 0.22);
        p.pic("gen/ring", a.at.x, a.at.y, HEX.x * 1.04, HEX.y * 1.04, c, 0.8 + 0.2 * (g.now * 4.).sin());
    }
    if let Some(h) = over.filter(|&h| f.board.tile(h) != Tile::Rock) {
        let can = play && (targets.contains(&h) || reach.contains(&h)) || (g.carried.is_some() || g.thorns) && g.may(h);
        hex(p, "gen/ring", h, 1., if can { GOLD } else { INK }, if can { 1. } else { 0.5 });
    }
    if let (Some(u), Some(to)) = (me, from) {
        for w in f.path(u.id, to).windows(2) {
            for k in [0.35, 0.7, 1.] {
                let d = spot(w[0]).lerp(spot(w[1]), k);
                p.glyph(Icon::Dot, d.x, d.y + 1., 17., 13., INK, 0.8);
                p.glyph(Icon::Dot, d.x, d.y, 13., 10., GOLD, 1.);
            }
        }
    }
    under(p, s);
    let shown = s.over.is_none() && (s.round > 0 || play || set);
    // While somebody acts the rules are ahead of the picture, so the signs wait.
    let told = shown && !s.busy();
    if told { yarn(p, g, f, plan, look) }
    let bitten = if told { bitten(plan.map_or(&g.signs, |q| &q.signs)) } else { vec![] };

    // ---- everything that stands, back to front
    let mut stands: Vec<(f32, Result<&Actor, Hex>)> = Hex::all().filter(|&h| f.board.tile(h) == Tile::Rock).map(|h| (spot(h).y, Err(h))).collect();
    stands.extend(s.units.iter().map(|a| (s.depth(a), Ok(a))));
    stands.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Nobody hides anybody: whoever stands before somebody else lets you look through, most of all to whom it is about.
    let seen: Vec<(Vec2, f32, f32, f32)> = s.units.iter().filter(|a| a.stands()).map(|a| {
        let first = look == Some(a.id) || acting.is_some_and(|o| o.id == a.id) || aim == Some(a.hex);
        // Where the middle of the body is, over the feet.
        (a.at + vec2(apart(s, a), 0.), tall(a, p.art), if a.man() { 0.6 } else { 0.36 }, if first { 0.2 } else { 0.42 })
    }).collect();
    for (_, x) in stands {
        match x {
            Err(_) if solid => {}
            Err(h) => {
                let (c, k) = (spot(h), salt(h, 3));
                let (kind, w, high) = block(here.land, k);
                // A body has just been thrown against it.
                let hit = if s.jolt.0.distance(c) < 60. { (-s.jolt.2 * 9.).exp() * (s.jolt.2 * 45.).cos() } else { 0. };
                let q = c + s.jolt.1 * 10. * hit;
                p.lie = Lie::Foot(c);
                p.lit(&format!("kit/{}-{kind}", here.land), q.x, q.y + 40. - w * high * 0.5, w, w * high, k / 7 % 2 == 0 && kind != "stone", light.at(c, 0.62), light.lamp(c), 0.);
            }
            Ok(a) => {
                let mut fig = puppet(a, g, p.art);
                (fig.light, fig.lamp) = (light.at(a.at, if a.man() { 0.95 } else { 0.84 }) * s.glare(a), light.lamp(a.at));
                p.lie = Lie::Foot(a.at);
                if !solid { p.pic("gen/glow", fig.x - a.lunge.x * 0.4, a.at.y + 21., fig.h * 1.1, fig.h * 0.34, 0x030608, 0.75 * fig.fade) }
                if a.stands() {
                    // Whose it is shows in the rim, however much burns around them: yours are light, theirs dark.
                    fig.glow = if a.man() { if a.hp <= 0 { (CORAL, 0.7) } else { (TEAL, 0.34) } } else if a.heavy() { (GOLD, 0.5) } else { (0x14060a, 0.7) };
                    // Whoever can't be moved before it begins isn't lit.
                    if set && f.find(a.id).is_some_and(|u| u.is(Quirk::Sleepwalker)) { fig.glow = (0x14060a, 0.7) }
                    if acting.is_some_and(|o| o.id == a.id) { fig.glow = (if a.man() { BONE } else { CORAL }, 0.8) }
                    if bitten.contains(&a.id) { fig.glow = (BLOOD, 1.) }
                    if look == Some(a.id) { fig.glow = (if a.man() { BONE } else { GOLD }, 0.8) }
                    p.holes = seen.iter().filter(|e| e.0.y + 10. < a.at.y && a.at.y - e.0.y < 260.).map(|&(at, h, mid, stays)| {
                        let k = far(at).1 * p.lens.1;
                        p.lie = Lie::Foot(at);
                        (p.place(at.x, at.y + 24. - h * mid), vec2(h * 0.3, h * 0.34) * k, stays)
                    }).collect();
                    p.lie = Lie::Foot(a.at);
                }
                // It burns behind them, low, and never over a face.
                if a.stands() && !s.flames.contains(&a.hex) && a.ails()[0] {
                    let high = if a.man() { 66. } else { 82. } * (1. + 0.05 * (g.now * 10. + a.id as f32).sin());
                    p.puppet(&Puppet { sheet: "props/flame".into(), x: fig.x, y: a.at.y + 16., h: high, sway: (g.now * 8. + a.id as f32).sin() * 0.16, ..default() });
                }
                if solid && let Some(q) = &mut p.art.solid { q.enter(a, &fig) } else {
                    let from = p.sheet.pieces.len();
                    dressed(p, &fig, &a.kind);
                    settle(p, a, &fig, from);
                }
                p.holes.clear();
            }
        }
    }
    p.lie = Lie::Ground;
    if let Some(q) = plan { after(p, g, f, s, q) }
    p.lie = Lie::Page;
    if told { red(p, g, f, plan, look) }
    let places = if shown && s.night < 0.4 { plates(p, g, f, s, plan, look) } else { vec![] };
    air_layer(p, s);
    p.lie = Lie::Page;
    if told { signs(p, g, f, s, plan, &places) }
    // Whose turn it is. In a lesson the arrow says where to click.
    if let Some(a) = acting.filter(|a| play && a.man() && plan.is_none() && g.lesson.is_none()) {
        let (at, k) = head(s, a, p.art);
        wedge(p, at - vec2(0., (24. + 5. * (g.now * 4.).sin()) * k), 34. * k, Vec2::Y, GOLD, 1.);
    }
    p.lens = (Vec2::ZERO, 1.);
    p.off = Vec2::ZERO;
    p.lie = Lie::Page;
    weather(p, g, here.land, here.air, dark);
    p.vignette(0.25);

    // Whatever is written on the board speaks once the mouse rests on it.
    if s.night > 0.4 || g.menu.is_some() || !g.look && since < if plan.is_some() { 1. } else { 0.35 } { p.tip = None }
    let speaks = p.tip.is_some();

    // ---- your click
    if play && let Some(h) = over {
        let high = body.filter(|a| a.hex == h).map_or(0., |a| tall(a, p.art) * 0.42 - 24.);
        p.hot = Some(g.click(h, beside(p, h, high)));
    }
    if set && let Some(h) = over { p.hot = g.lay(h) }
    if (play || set || g.look) && since > if plan.is_some() { 1.4 } else { 0.4 } && g.refusal.is_none() && s.night < 0.4 && let Some(h) = over.filter(|_| look.is_none() && !speaks) { p.tip = lies(f, h) }
    if s.over.is_none() { hud(p, g, f, s, play, look) }
    // Whatever the mouse lies on meanwhile.
    if play && let Some(h) = g.keyed { p.hot = Some(g.click(h, None)) }
    if let Some(u) = look.filter(|_| s.night < 0.4 && !speaks).filter(|_| g.look || (play || set) && since > if aim.is_some() { 0.9 } else if set && look >= Some(FOLK) { 1.2 } else { 0.3 }).and_then(|id| f.find(id)).filter(|u| u.up) {
        // With somebody to aim at it tells what they would do then, as their sign does.
        // In a lesson the old hunter has the top of the page.
        p.off = vec2(0., if g.lesson.is_some() { 66. } else { 0. });
        beside_card(p, plan.map_or(f, |q| &q.then), plan.map_or(&g.signs, |q| &q.signs), s, u, from.filter(|_| aim.is_some()));
        p.off = Vec2::ZERO;
    }
    // A lesson has words of its own.
    if g.lesson.is_some() { return }
    match s.over {
        Some((won, t)) => verdict(p, f, won, t),
        None => opening(p, f, s, g.t),
    }
}
/// The card of somebody, where it hides the fewest, and never the one it is about or the place you would go to.
fn beside_card(p: &mut Canvas, f: &Fight, signs: &[Omen], s: &Show, u: &Figure, to: Option<Hex>) {
    let on = signs.iter().filter(|n| n.id == u.id).find_map(|n| n.hits.first()).map(|h| h.0);
    let hides = |x: f32| s.units.iter().filter(|a| a.stands()).map(|a| {
        if (far(a.at).0.x - x).abs() > 240. { 0. } else if a.id == u.id { 99. } else if Some(a.id) == on || f.who_acts() == Some(a.id) { 3. } else { 1. }
    }).sum::<f32>() + if to.is_some_and(|h| (far(spot(h)).0.x - x).abs() < 240.) { 50. } else { 0. };
    // Rather at the side of the page than in the middle of it.
    let x = [(204., 0.), (1396., 0.), (480., 0.6), (1120., 0.6), (800., 0.7)].into_iter().min_by(|a, b| (hides(a.0) + a.1).total_cmp(&(hides(b.0) + b.1))).unwrap().0;
    card::card(p, f, u, signs, x);
}
/// What the ground does, for whoever wonders.
fn lies(f: &Fight, h: Hex) -> Option<(String, String)> {
    soil(f.board.tile(h), f.fire[h.idx()]).map(|(name, text)| (name.into(), text))
}
/// The name of a kind of ground and what it does. `burns`: for so many rounds.
pub fn soil(t: Tile, burns: u8) -> Option<(&'static str, String)> {
    Some(match t {
        _ if burns > 0 => ("Fire", format!("Whoever walks through it burns: a beast loses {SLAM} HP when its turn begins, one of yours {SCRAPE}. {}", if burns > 1 { "It burns this round and the next." } else { "It goes out after this round." })),
        Tile::Thorn => ("Thorns", format!("A beast that walks in or is pushed in loses {SLAM} HP, one of yours {SCRAPE}.")),
        Tile::Water => ("Deep water", format!("Nobody walks in. A beast that is pushed in loses {SLAM} HP and two turns, and every hit on it is critical. One of yours loses {SCRAPE} and a turn.")),
        Tile::Pit => ("A pit", "A beast that is pushed in is dead. One of yours climbs out again, but with 0 HP.".into()),
        Tile::Ice => ("Ice", "Whoever is pushed onto it slides on.".into()),
        Tile::Rock => ("Rock", format!("Nobody walks or shoots through it. A beast that is pushed against it loses {SLAM} HP, one of yours {SCRAPE}.")),
        Tile::Ground => return None,
    })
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
