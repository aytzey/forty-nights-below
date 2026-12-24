//! The picture of a scene: what lies on the board, what will happen tonight, and the words for it.
use super::*;
use crate::show::scene::*;

pub fn scene_icon(s: Scene) -> &'static str {
    ["icons/scene-wind", "icons/scene-herd", "icons/scene-edge", "icons/scene-sleeper", "icons/scene-packs", "icons/scene-burrow", "icons/scene-duel"][s as usize]
}
/// The two packs, by the ground they stand on.
pub const SIDES: [u32; 2] = [0xffa63c, 0xa98cff];
/// The colour of the pack it runs with, when there are two.
pub fn pack(s: &Show, a: &Actor) -> Option<u32> {
    (!a.hero() && !a.friend && a.gone.is_none() && s.stage.play.as_ref().is_some_and(|q| q.scene == Scene::Packs)).then(|| SIDES[a.side as usize % 2])
}
const DRAUGHT: u32 = 0xd6ecff;
const HOOVES: u32 = 0xffc878;

/// What will happen here tonight, painted on the ground.
pub fn ground(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, rouse: bool) {
    let Some(q) = &s.stage.play else { return };
    let t = g.now;
    match q.scene {
        Scene::Herd if s.stage.herd.2 > HERD && !q.hexes.is_empty() => {
            for &h in &q.hexes {
                let c = spot(h);
                p.pic("gen/hex", c.x, c.y, HEX.x * 0.99, HEX.y * 0.99, HOOVES, 0.1);
                let k = (t * 1.3 + (salt(h, 6) % 100) as f32 * 0.11).fract();
                let d = way(q.dir) * (k - 0.5) * 70.;
                p.arrow(c.x + d.x, c.y + d.y + 24., 24., way(q.dir).to_angle(), HOOVES, 0.8 * (k * 5.).min(1.) * ((1. - k) * 4.).min(1.));
            }
            outline(p, &q.hexes, HOOVES, 0.85);
        }
        Scene::Edge => {
            for &h in &q.hexes {
                let c = spot(h) + vec2((t * 41. + (salt(h, 1) % 100) as f32).sin(), (t * 37. + (salt(h, 2) % 100) as f32).cos()) * 0.9;
                p.pic("gen/hex", c.x, c.y, HEX.x * 0.98, HEX.y * 0.98, 0x160a04, 0.3);
                let n = (salt(h, 3) % 4) as f32 * 308.;
                p.stamp("props/cracks", Some(Rect::new(n + 0.5, 0.5, n + 307.5, 235.5)), c.x, c.y, HEX.x, HEX.y, 0., WHITE, 1.);
            }
            outline(p, &q.hexes, 0xff9a3c, 0.8);
        }
        Scene::Burrow if !q.waiting.is_empty() => outline(p, &q.hexes[..1], SIDES[0], 0.6 + 0.3 * (t * 3.).sin()),
        // It is awake, or somebody's blow will see to that.
        Scene::Sleeper if q.awake || rouse => {
            let near = f.roar();
            for &h in &near { p.pic("gen/hex", spot(h).x, spot(h).y, HEX.x * 0.99, HEX.y * 0.99, 0xff4a2c, 0.2) }
            outline(p, &near, 0xff4a2c, 0.95);
        }
        _ => {}
    }
}
/// What an Elder that has reared will leave on the hexes it marked.
pub fn ghosts(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, ground: &str, light: &Light) {
    let t = g.now;
    for u in f.units.iter().filter(|u| s.stage.reared(u) && s.dusk < 0.5) {
        let hexes = f.marks(u);
        let beat = 0.5 + 0.5 * (t * 3.).sin();
        for &h in &hexes {
            let c = spot(h);
            match u.hunter.body {
                Body::Shell => {
                    let (kind, w, tall) = block(ground, salt(h, 3));
                    let up = 14. * beat;
                    p.stamp(&format!("kit/{ground}-{kind}"), None, c.x, c.y + 46. - w * tall * 0.5 - up, w, w * tall, 0., WHITE, 0.42 + 0.12 * beat);
                }
                Body::Toad => p.stamp(&format!("kit/{ground}-pool"), Some(Rect::new(0.5, 0.5, 377.5, 290.5)), c.x, c.y, HEX.x * (0.7 + 0.12 * beat), HEX.y * (0.7 + 0.12 * beat), 0., WHITE, 0.75),
                Body::Newt => p.puppet(&Puppet { sheet: "props/flame".into(), x: c.x, y: c.y + 17., h: 40. + 8. * beat, fade: 0.55, sway: (t * 7. + (salt(h, 4) % 100) as f32).sin() * 0.16, ..default() }),
                Body::Fox => {
                    let young = Hunter { level: (u.hunter.level - 4).max(1), second: None, ..u.hunter.clone() };
                    let (sheet, size) = wear(&young, p.art);
                    p.puppet(&Puppet { sheet, x: c.x, y: c.y + 24., h: size, face: if c.x > s.hero.at.x { -1. } else { 1. }, fade: 0.4 + 0.12 * beat, glow: (CORAL, 0.8), light: light.at(c, 1.), ..default() });
                }
                Body::Moth => p.glyph(Icon::Sleep, c.x, c.y - 4. + 4. * beat, 30., 30., 0xcdb0ff, 0.85),
                Body::Boar | Body::Hart => {}
            }
        }
        if u.hunter.body == Body::Hart {
            let safe: Vec<Hex> = Hex::all().filter(|h| !hexes.contains(h) && f.board.tile(*h) != Tile::Rock).collect();
            outline(p, &safe, TEAL, 0.9);
        }
        if u.hunter.body == Body::Boar {
            for d in 0..6 {
                let (from, to) = (spot(u.at), spot(u.at.step(d)));
                let c = from.lerp(to, 0.55 + 0.1 * beat);
                p.arrow(c.x, c.y, 40., (to - from).to_angle(), CORAL, 1.);
            }
        }
    }
}
/// The old one, dreaming or not.
pub fn old(p: &mut Canvas, g: &Game, s: &Show, h: Hex, light: &Light) {
    let (c, awake, roar) = (spot(h), s.stage.play.as_ref().is_some_and(|q| q.awake), s.stage.roar);
    let now = if roar < 0.16 { 2 } else if roar < 0.9 { 3 } else { awake as u32 };
    p.glyph(Icon::Dot, c.x, c.y + 20., 210., 62., 0x030608, 0.5);
    if awake { p.glow(c.x, c.y - 30., 380., CORAL, 0.3 + 0.1 * (g.now * 7.).sin()) }
    p.puppet(&Puppet {
        sheet: "props/sleeper".into(), now, was: now, x: c.x + if awake { (g.now * 60.).sin() * 1.2 } else { 0. }, y: c.y + 34., h: 214., face: if s.hero.at.x < c.x { -1. } else { 1. },
        breath: (g.now * if awake { 5. } else { 1.3 }).sin() * 0.03, light: light.at(c, 0.95), glow: if awake { (CORAL, 0.9) } else { (0x0a1116, 0.6) }, ..default()
    });
    if !awake && roar > 1. {
        for i in 0..2 {
            let k = (g.now * 0.35 + i as f32 * 0.5).fract();
            p.glyph(Icon::Sleep, c.x + 62. + 20. * k, c.y - 78. - 46. * k, 20. + 12. * k, 20. + 12. * k, 0xcdb0ff, (k * 5.).min(1.) * (1. - k));
        }
    }
}
/// A hole in the ground, and whoever looks out of it.
pub fn hole(p: &mut Canvas, g: &Game, s: &Show, h: Hex, light: &Light) {
    let (c, n) = (spot(h), s.stage.play.as_ref().filter(|q| q.hexes[0] == h).map_or(0, |q| q.waiting.len()));
    let full = n > 0;
    p.lit(if full { "props/burrow" } else { "props/burrow-shut" }, c.x, c.y - 8., 150., if full { 86. } else { 66. }, false, light.at(c, 0.75));
    for i in 0..n.min(3) {
        // Each pair blinks in its own time.
        let blink = (g.now * 0.4 + i as f32 * 0.37).fract();
        if blink > 0.94 { continue }
        let q = c + [vec2(-4., -2.), vec2(-26., 6.), vec2(20., 8.)][i] + vec2((g.now * 0.7 + i as f32 * 2.).sin() * 2., 0.);
        for x in [-5.5, 5.5] {
            p.glow(q.x + x, q.y, 30., [0xffb84a, 0x9be07a, 0xffb84a][i], 0.8);
            p.glyph(Icon::Dot, q.x + x, q.y, 6.5, 5.5, [0xffe08a, 0xd8ffb0, 0xffe08a][i], 1.);
        }
    }
}
/// The stags of the herd: how far each has come, and its place in the crowd.
pub fn stags(s: &Show) -> Vec<(Vec2, u32, f32)> {
    let (row, dir, t) = &s.stage.herd;
    let face = if *dir == 0 { 1. } else { -1. };
    if *t < HERD && !row.is_empty() {
        let from = spot(row[0]);
        return (0..11).map(|i| {
            let x = t * 2500. - 190. - i as f32 * 118. - toss(i) * 60.;
            (vec2(from.x + x * face, from.y + 12. - 44. * toss(i + 40) + (i % 2) as f32 * 22.), ((t * 15.) as u32 + i as u32 * 3) % 4, face)
        }).filter(|k| (-150. ..1750.).contains(&k.0.x)).collect();
    }
    // Before they run you see the first of them at the end of the row.
    let Some(q) = s.stage.play.as_ref().filter(|q| q.scene == Scene::Herd && !q.hexes.is_empty() && s.dusk < 0.5) else { return vec![] };
    let (from, face) = (spot(q.hexes[0]), if q.dir == 0 { 1. } else { -1. });
    vec![(from + vec2(-118. * face, -6.), 0, face), (from + vec2(-150. * face, 22.), 3, face)]
}
pub fn stag(p: &mut Canvas, g: &Game, at: Vec2, now: u32, face: f32, light: &Light) {
    p.glyph(Icon::Dot, at.x, at.y + 22., 120., 30., 0x030608, 0.45);
    let still = now as f32 + at.y;
    p.puppet(&Puppet { sheet: "props/herd".into(), now, was: now, x: at.x, y: at.y + 26., h: 176., face, breath: (g.now * 4. + still).sin() * 0.02, light: light.at(at, 1.), ..default() });
}
/// Wind you can see.
pub fn air(p: &mut Canvas, g: &Game, s: &Show) {
    if s.stage.herd.2 < HERD + 0.4 {
        let (row, dir, t) = &s.stage.herd;
        let face = if *dir == 0 { 1. } else { -1. };
        for i in 0..14 {
            let x = spot(row[0]).x + face * (t * 2500. - 260. - i as f32 * 120.);
            let k = (*t * 1.6 - i as f32 * 0.05).clamp(0., 1.);
            p.piece(DUST, x, spot(row[0]).y + 26. - 20. * toss(i), 150., 84., 0., WHITE, 0.7 * (1. - k) * (k * 9.).min(1.));
        }
    }
    let Some(q) = s.stage.play.as_ref().filter(|q| q.scene == Scene::Wind) else { return };
    let gust = (1. - s.stage.gust / 0.9).max(0.);
    let d = way(q.dir);
    let side = vec2(-d.y, d.x);
    let n = if gust > 0. { 16 } else { 6 };
    for i in 0..n {
        let k = if gust > 0. { s.stage.gust * (1.1 + 0.5 * toss(i)) + toss(i + 5) * 0.5 - 0.1 } else { (g.now * (0.1 + 0.05 * toss(i)) + toss(i + 9)).fract() };
        let lane = (i as f32 + 0.3 + 0.4 * toss(i + 30)) / n as f32 - 0.5;
        let c = vec2(800., 450.) + d * (k - 0.5) * 1900. + side * lane * 1250.;
        let a = (k * 6.).min(1.) * ((1. - k) * 6.).clamp(0., 1.) * (0.3 + 0.55 * gust);
        let w = 380. + 160. * toss(i + 3);
        p.stamp("props/gust", None, c.x, c.y, w, w * 0.29, d.to_angle(), DRAUGHT, a);
        let at = c + side * 40. * (k * 9. + i as f32).sin() - d * 120.;
        p.piece(LEAF, at.x, at.y, 30., 30. * (0.4 + 0.6 * (g.now * 6. + i as f32).sin().abs()), g.now * 5. + i as f32, 0xffe2c0, (a * 2.6).min(1.));
    }
}
/// Which way everybody will be blown.
pub fn pull(p: &mut Canvas, g: &Game, s: &Show) {
    let Some(q) = s.stage.play.as_ref().filter(|q| q.scene == Scene::Wind) else { return };
    let d = way(q.dir);
    for a in s.units.iter().filter(|a| !a.down() && a.gone.is_none()).chain([&s.hero]) {
        let c = a.at + d * (58. + 7. * (g.now * 3.).sin());
        p.arrow(c.x, c.y + 2., 50., d.to_angle(), 0x05090d, 0.8);
        p.arrow(c.x, c.y, 42., d.to_angle(), DRAUGHT, 1.);
    }
}
/// The scene or the great moment of an Elder, up in the corner, as long as it counts.
pub fn chip(p: &mut Canvas, f: &Fight, s: &Show) {
    let old = f.units.iter().find(|u| s.stage.reared(u) && s.stage.rear.1 > REAR);
    let (pic, name, text) = match (old, &s.stage.play) {
        (Some(u), _) => (format!("icons/{}", skill_icon(u.hunter.body.skill())), u.hunter.body.rage().0, u.hunter.body.rage().1),
        (_, Some(q)) => (scene_icon(q.scene).into(), q.scene.name(), q.scene.text()),
        _ => return,
    };
    let w = 116. + text.chars().count().max(name.chars().count()) as f32 * 8.2 + 24.;
    p.rect(w * 0.5, 110., w, 76., INK, 0.72);
    p.rect(62., 110., 84., 64., 0x05090d, 1.);
    p.rect(62., 110., 80., 60., if old.is_some() { CORAL } else { 0x8f7446 }, 1.);
    if old.is_some() { p.pic(&pic, 62., 110., 56., 56., WHITE, 1.) } else { p.pic(&pic, 62., 110., 76., 56., WHITE, 1.) }
    p.whisper_left(116., 96., 22., if old.is_some() { CORAL } else { GOLD }, 1., name);
    p.whisper_left(116., 122., 17., MILK, 1., text);
}
/// An Elder rears: its name, what it does, and nothing else on the page.
pub fn rear(p: &mut Canvas, f: &Fight, s: &Show) {
    let (id, t) = s.stage.rear;
    let Some(u) = f.unit(id).filter(|_| t < REAR) else { return };
    let a = span(t, 0.15, 0.25) * (1. - span(t, REAR - 0.3, 0.3));
    let (name, text) = u.hunter.body.rage();
    p.rect(800., 176., 5000., 128. * a, INK, 0.78 * a);
    p.whisper(800., 156., 46., CORAL, a, name);
    p.whisper(800., 208., 23., BONE, a, text);
}
/// What a hex of the scene does, for whoever wonders.
pub fn tip(f: &Fight, h: Hex) -> Option<String> {
    let q = f.play.as_ref().filter(|q| q.hexes.contains(&h))?;
    Some(match q.scene {
        Scene::Herd => format!("The herd runs here when the turn ends: {TRAMPLE} HP, and it takes you along."),
        Scene::Edge => format!("This falls when the turn ends. Hunters go with it. You and the leader lose {FALL} HP."),
        Scene::Sleeper => format!("Older than the Elders. Wake it, and it takes {ROAR} HP from everybody within 2 hexes."),
        Scene::Burrow => match f.coming().first() {
            Some(n) => format!("Next one out: {}, {}. Not while somebody stands here.", n.name, title(n).to_lowercase()),
            None => "Nobody is left down there.".into(),
        },
        _ => return None,
    })
}
