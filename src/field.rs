//! The ground of a fight: where hexes lie on the page, what a place looks like, and the light in it.
use crate::{game::Game, kit::*, paint::*, show::*};
use nights_rules::*;

pub const HEX: Vec2 = vec2(332. / 3., 254. / 3.);
/// How large bodies and stones are on hexes of this size.
pub const BODY: f32 = 0.82;
/// Centre of a hex on the page.
pub fn spot(h: Hex) -> Vec2 {
    vec2(800. + (h.0 as f32 - (COLS - 1) as f32 * 0.5 - 0.25 + (h.1 & 1) as f32 * 0.5) * HEX.x, 246. + h.1 as f32 * HEX.y * 0.75)
}
/// The board is flat for the rules and for whoever moves on it. On the page it lies in a valley: what is far is small and close together.
/// The page of a place on the board, and how large things are there.
pub fn far(v: Vec2) -> (Vec2, f32) {
    let ([.., horizon, drop], k) = (view(), deep(v.y));
    (vec2(800. + (v.x - 800.) * k, horizon + drop * k), k * BODY)
}
/// How large the ground itself is on the page, so far down the board.
pub fn deep(y: f32) -> f32 {
    let [back, front, ..] = view();
    let t = (y - 246.) / ((ROWS - 1) as f32 * HEX.y * 0.75);
    1. / (1. / back + (1. / front - 1. / back) * t).max(0.25)
}
/// The place on the board under a point of the page.
pub fn near(p: Vec2) -> Vec2 {
    let [back, front, horizon, drop] = view();
    let k = ((p.y - horizon) / drop).max(0.3);
    let t = (1. / k - 1. / back) / (1. / front - 1. / back);
    vec2(800. + (p.x - 800.) / k, 246. + t * (ROWS - 1) as f32 * HEX.y * 0.75)
}
thread_local! { static SCENE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) } }
/// Whether this fight is a scene of real bodies: one looks down on it from higher up, and the board is larger on the page.
pub fn scene(on: bool) {
    SCENE.set(on)
}
/// How large things are in the last row and in the first, and from where the page puts these rows: the line where the ground would end, and how far below it a place of size 1 lies.
fn view() -> [f32; 4] {
    let [back, front, rear, fore] = if SCENE.get() { [0.88, 1.12, 336., 722.] } else { [0.82, 1.1, 398., 716.] };
    let drop = (fore - rear) / (front - back);
    [back, front, rear - drop * back, drop]
}
pub fn hex_at(p: Vec2) -> Option<Hex> {
    Hex::all().map(|h| (((p - spot(h)) / vec2(1., HEX.y / HEX.x * 1.1547)).length(), h)).filter(|k| k.0 < HEX.x * 0.56).min_by(|a, b| a.0.total_cmp(&b.0)).map(|k| k.1)
}

/// Where a hunt takes place. Every land has three places, and no two look alike.
pub struct Place {
    pub plate: &'static str,
    /// The land whose stones, pools and thorns lie here. The valley of fire is in the grotto, but nothing green grows there.
    pub land: &'static str,
    /// What drifts through its air.
    pub air: u32,
    /// What its light does to paint, and the sun or moon in it.
    room: Vec3,
    beam: Vec3,
    /// The lines of the board: dark on light ground, pale on dark ground.
    pub line: (u32, f32),
    /// Where the scenery ends and the ground begins, on the page.
    pub edge: f32,
}
pub fn place(b: &Board) -> Place {
    lies(b.place, b.view)
}
pub fn lies(land: usize, view: usize) -> Place {
    let of = |plate, land, air, room, beam, line, edge| Place { plate, land, air, room, beam, line, edge };
    const GOLDEN: Vec3 = vec3(2.1, 1.25, 0.42);
    const MOON: Vec3 = vec3(0.8, 1.2, 1.7);
    let (dark, pale) = ((0x0b1a20, 0.5), (0xe6dcc4, 0.2));
    match (land % 4, view % 3) {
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
        _ => of("kit/brink-plate3", "brink", 0xb9a4ff, vec3(1.22, 1.22, 1.24), MOON, pale, 314.),
    }
}
/// Whose water fills the pools. The one at the brink has stars in it and looks like a hole, and holes do something else.
pub fn water(land: &'static str) -> &'static str {
    if land == "brink" { "grotto" } else { land }
}
/// How far things bend at `x`: a breeze, and every dozen seconds a gust that runs across the board.
pub fn wind(x: f32, t: f32) -> f32 {
    let gust = ((t * 0.52 - x * 0.0032).sin() * 0.5 + 0.5).powi(4);
    (t * 1.9 - x * 0.011).sin() * (0.022 + 0.05 * gust) + 0.06 * gust
}
/// A steady random number for one hex.
pub fn salt(h: Hex, n: u64) -> usize {
    Dice(h.idx() as u64 * 977 + n).draw() as usize >> 8
}
/// What stands on a rock hex: a picture, how wide it is, and its height over its width. None is so high that it hides who stands behind it.
pub fn block(place: &str, k: usize) -> (&'static str, f32, f32) {
    let (kind, tall) = match place {
        "hollow" | "heart" => [("rock", 0.914), ("stone", 0.926), ("tree", 0.964), ("knot", 0.974), ("stones", 0.974), ("rock", 0.914)][k % 6],
        "grotto" => [("rock", 1.033), ("stone", 1.021), ("tree", 1.069)][k % 3],
        "brink" => [("rock", 0.919), ("stone", 1.002), ("tree", 0.902)][k % 3],
        _ => [("rock", 0.957), ("stone", 0.983), ("tree", 0.974)][k % 3],
    };
    (kind, HIGH / tall, tall)
}
/// Pixels, before the valley makes it smaller or larger.
const HIGH: f32 = 116.;
/// The hour and every lamp of this valley.
pub fn lamps(g: &Game, f: &Fight, s: &Show, here: &Place, dark: f32) -> Light {
    // The day of a place is in its paint already. Night only cools it.
    let (day, night) = (here.room, here.room * vec3(0.1, 0.14, 0.24));
    // While the pack acts the ground goes dark and the figures stay lit.
    let (day, night) = (day * (1. - 0.3 * s.dusk), night * (1. - 0.2 * s.dusk));
    let mut l = Light {
        room: day.lerp(night, dark), sun: 0.36 * (1. - dark), lamps: vec![], sky: 330., grade: 0.14,
        beam: here.beam.lerp(vec3(0.42, 0.72, 1.35), (dark * 1.6 - 0.3).clamp(0., 1.)), shine: 0.2 * (1. - 1.7 * dark).max(dark),
    };
    let flick = 1. + 0.03 * (g.now * 9.).sin() + 0.02 * (g.now * 14.3).sin();
    let (wide, bright) = (330., 0.1 + 0.75 * dark);
    l.lamps.extend(s.units.iter().filter(|a| a.man() && a.gone.is_none()).map(|a| (a.at, wide, bright, 0xffd9a8)));
    // Whatever flies or bursts lights up what is around it.
    l.lamps.extend(s.rings.iter().filter(|r| r.age >= 0.).map(|r| (r.at, r.size * 1.5, 1.9 * (1. - r.age / 0.5).max(0.), if r.col == GOLD { 0xff9e50 } else { r.col })));
    l.lamps.extend(s.bolts.iter().filter(|b| b.age >= 0.).map(|b| {
        let (r, k, c) = b.kind.light();
        (b.from.lerp(b.to, (b.age / b.fly).min(1.)) + vec2(0., 40.), r, k, c)
    }));
    l.lamps.extend(s.puffs.iter().filter(|x| x.age >= 0.).filter_map(|x| Some((x.at + vec2(0., 40.), x.size.1 * 2.6, 1.8 * (1. - x.age / x.life).max(0.), burns(x.cell)?))));
    l.lamps.extend(s.flames.iter().map(|&h| (spot(h), 240. * flick, 0.3 + 0.9 * dark, 0xff9a50)));
    l.lamps.extend(Hex::all().filter(|&h| f.board.tile(h) == Tile::Water).map(|h| (spot(h), 170., 0.12 + 0.4 * dark, 0x3cc8c0)));
    l
}
/// What grows between the scenery and the board, another row of it on every hunt. Nothing of it stands on a hex.
fn rim(p: &mut Canvas, g: &Game, here: &Place) {
    p.lie = Lie::Page;
    let mut dice = Dice(g.run().map_or(0, |r| (r.trip as u64 * 7 + r.layer as u64) * 31 + here.edge as u64));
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
pub fn ground_layer(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, here: &Place, dark: f32) -> Light {
    let l = lamps(g, f, s, here, dark);
    let place = here.land;
    rim(p, g, here);
    let full = |p: &mut Canvas, name: &str, h: Hex, k: f32, c: u32, a: f32| p.pic(name, spot(h).x, spot(h).y, HEX.x * k, HEX.y * k, c, a);
    for h in Hex::all().filter(|&h| s.tiles[h.idx()] == Tile::Ground) { full(p, "gen/groove", h, 1.012, here.line.0, here.line.1) }
    let kind = |h: Hex| s.tiles[h.idx()];
    let pools: Vec<Vec2> = Hex::all().filter(|&h| matches!(s.tiles[h.idx()], Tile::Water | Tile::Ice)).map(spot).collect();
    // First what fills the holes, then what stands on the shore, upside down, then the shore over both.
    for rim in [false, true] { for h in Hex::all() {
        let (name, c) = match s.tiles[h.idx()] {
            Tile::Water => ("pool", WHITE),
            Tile::Pit => ("pit", WHITE),
            Tile::Ice => ("ice", 0xb4c6dc),
            Tile::Thorn if !rim => {
                // Flat, so that whoever stands in it keeps its feet, and what is painted on the ground stays in sight.
                full(p, "gen/hex", h, 1., 0x1c1408, 0.42);
                let turn = salt(h, 11) % 2 == 0;
                // One ring in the other, or it looks like an empty hollow.
                for (turn, k) in [(turn, 1.02), (!turn, 0.6)] {
                    p.stamp("kit/hollow-bramble", Some(if turn { Rect { min: vec2(512., 0.), max: vec2(0., 390.) } } else { Rect::new(0., 0., 512., 390.) }), spot(h).x, spot(h).y, HEX.x * k, HEX.y * k, 0., WHITE, 1.);
                }
                continue;
            }
            _ => continue,
        };
        let cell = |p: &mut Canvas, i: usize, k: f32| {
            let cut = Rect::new(i as f32 * 378. + 0.5, 0.5, i as f32 * 378. + 377.5, 290.5);
            p.stamp(&format!("kit/{}-{name}", if name == "ice" { "frost" } else if name == "pool" && i == 0 { water(place) } else { place }), Some(cut), spot(h).x, spot(h).y, HEX.x * k, HEX.y * k, 0., c, 1.);
        };
        if !rim { cell(p, 0, 1.015); continue }
        // A rim only where the neighbour is something else, so that holes of one kind run together.
        for d in [4, 5, 3, 0, 2, 1] {
            if !h.step(d).valid() || kind(h.step(d)) != kind(h) {
                cell(p, d + 1, 1.03);
            }
        }
    } if !rim && !pools.is_empty() {
        for h in Hex::all().filter(|&h| s.tiles[h.idx()] == Tile::Rock) {
            let (c, k) = (spot(h), salt(h, 3));
            let (kind, w, tall) = block(place, k);
            p.lie = Lie::Foot(c);
            p.mirror_of(&format!("kit/{place}-{kind}"), k / 7 % 2 == 0 && kind != "stone", c.x, c.y + 34., w, w * tall, l.at(c, 0.62), &pools);
        }
        for a in s.units.iter().filter(|a| a.gone.is_none() && a.sunk < 0.05) {
            let fig = crate::battle::figure_of(a, g, p.art);
            p.lie = Lie::Foot(a.at);
            p.mirror(&fig, a.at.y + 24., l.at(a.at, 0.8), &pools);
        }
        p.lie = Lie::Ground;
    } }
    for h in Hex::all() {
        let (c, k) = (spot(h), salt(h, 3));
        p.lie = Lie::Foot(c);
        match s.tiles[h.idx()] {
            Tile::Rock => {
                let (kind, w, tall) = block(place, k);
                p.cast(&format!("kit/{place}-{kind}"), 1., 0, k / 7 % 2 == 0 && kind != "stone", 0.985, c.x, c.y + 34., w, w * tall, 0.8, l.lamp(c));
            }
            _ => {}
        }
    }
    for a in s.units.iter().filter(|a| a.gone.is_none() && a.sunk < 0.05) {
        let fig = crate::battle::figure_of(a, g, p.art);
        p.lie = Lie::Foot(a.at);
        p.shade(&Puppet { lamp: l.lamp(a.at), ..fig }, a.at.y + 14., 0.8);
    }
    p.lie = Lie::Ground;
    p.light(&l);
    p.lie = Lie::Page;
    p.mist(&l, 0.03 + 0.18 * dark);
    p.lie = Lie::Ground;
    waves(p, s);
    l
}
/// The waves of whatever has just burst, on the ground.
pub fn waves(p: &mut Canvas, s: &Show) {
    for r in s.rings.iter().filter(|r| r.age >= 0.) {
        let k = (r.age / 0.5).min(1.);
        let w = r.size * (0.3 + 0.95 * (1. - (1. - k).powi(3)));
        p.shine("gen/wave", r.at, w, w * 0.6, 0., r.col, 0.75 * (1. - k).powf(1.4));
        p.shine("gen/glow", r.at, w * 1.3, w * 0.8, 0., r.col, 0.5 * (1. - k).powi(2));
    }
}
/// One line round a whole area.
pub fn outline(p: &mut Canvas, area: &[Hex], c: u32, a: f32) {
    for h in Hex::all().filter(|h| area.contains(h)) {
        for d in (0..6).filter(|&d| !area.contains(&h.step(d))) {
            p.pic(&format!("gen/side{d}"), spot(h).x, spot(h).y, HEX.x, HEX.y, c, a);
        }
    }
}
/// A solid arrow with a dark edge, for the ground.
pub fn wedge(p: &mut Canvas, at: Vec2, s: f32, d: Vec2, c: u32, a: f32) {
    p.stamp("ui/blow", None, at.x, at.y, s, s, d.to_angle(), c, a);
}
/// A dark ribbon across the page with soft edges, for words that count.
pub fn band(p: &mut Canvas, y: f32, h: f32, a: f32) {
    // Twice, because one soft shade leaves too much of the picture.
    for _ in 0..2 { p.pic("gen/glow", 800., y, 6000., h * 3.6, INK, a) }
}
/// A dark shape with round ends and a coloured rim, for a number that has to be read.
pub fn pill(p: &mut Canvas, at: Vec2, w: f32, h: f32, rim: u32, fill: u32) {
    if cfg!(test) { p.cards.push((p.words.len(), Rect::from_center_size(at, vec2(w + 9., h + 9.)))) }
    for (grow, c) in [(9., 0x04090d), (5., rim), (0., fill)] {
        let h = h + grow;
        let half = (w + grow - h).max(0.) * 0.5;
        p.rect(at.x, at.y, half * 2., h, c, 1.);
        // The disc of the sheet does not fill its cell.
        for x in [-half, half] { p.glyph(Icon::Dot, at.x + x, at.y, h * DISC, h * DISC, c, 1.) }
    }
}
const DISC: f32 = 1.055;
