//! Mina's notebook: how they hunt and how home works. One line at a time, when it matters, and never twice.
use crate::{battle::TITLE, game::*, paint::*, show::*, village::Place};
use crate::kit::*;
use nights_rules::*;

/// What there is to know. Each is a bit of `Save::learnt`; the goals follow from `GOAL` on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key { Red, Step, End, Crown, Hit, Skill, Cub, Rest, Water, Thorn, Pit, Ice, Home, Roads, Den, Market, Forge, Moons, Leave, Weak, More }
const GOAL: u8 = 32;
impl Key {
    pub fn new(self, g: &Game) -> bool { g.save.learnt >> self as u8 & 1 == 0 }
}
pub struct Note {
    pub key: u8,
    pub text: String,
    /// What it is about: a place on the page the arrow points down at, and a hex to go round.
    pub at: Option<Vec2>,
    pub hex: Option<Hex>,
    /// A click goes on. The others wait until you have done it.
    pub read: bool,
}
fn note(key: Key, read: bool, at: Option<Vec2>, text: impl Into<String>) -> Option<Note> {
    Some(Note { key: key as u8, text: text.into(), at, hex: None, read })
}
/// Over the head of whoever stands there.
fn over(h: Hex) -> Option<Vec2> { Some(spot(h) - vec2(0., 128.)) }
const END: Option<Vec2> = Some(vec2(1420., 752.));

/// The hexes the pack will hit tonight.
fn red(f: &Fight) -> Vec<Hex> { f.units.iter().filter(|u| u.foe()).flat_map(|u| f.marks(u)).collect() }
/// The step that costs you least and them most.
pub fn way_out(f: &Fight) -> Option<Hex> {
    let red = red(f);
    if !red.contains(&f.at) { return None }
    let free = f.reach().into_iter().filter(|r| r.0 != f.at && !red.contains(&r.0));
    free.filter_map(|(h, cost)| { let o = Omen::read(&f.after(Act::Walk(h))?); Some((h, (-o.loss, o.hurt.values().sum::<i32>(), -cost))) }).max_by_key(|k| k.1).map(|k| k.0)
}

/// The line that belongs here and now, if you don't know it yet.
pub fn now(g: &Game) -> Option<Note> {
    let run = g.run().filter(|_| g.page == Page::Run && g.menu.is_none())?;
    let page = |k: Key, text: &str| if k.new(g) && g.t > 0.8 { note(k, true, None, text) } else { None };
    match &run.stage {
        Stage::Fight(f) => fight(g, run, f),
        Stage::Home if g.town.climbs() => None,
        Stage::Home => match g.place {
            Place::Village => page(Key::Home, "This is home. Look in on everybody, or go straight out again."),
            Place::Roads => page(Key::Roads, "Pick a hunt. Down there you see everybody who lives in the wood now, and what they were born with."),
            Place::Den => page(Key::Den, "One beast walks with you, and your attack gets its trait. The others bring you something every night."),
            Place::Market => page(Key::Market, "Amber buys things that help you out there. What you don't need, you can sell."),
            Place::Forge => page(Key::Forge, "Three parts of one kind make a piece. What they grew against you, you can wear against them."),
        },
        _ => None,
    }
}
fn fight(g: &Game, run: &Run, f: &Fight) -> Option<Note> {
    if !g.idle() || g.t < TITLE || g.peek > REST_ON { return None }
    if let Some(i) = g.aim {
        let k = if i >= TOOL { return None } else if i >= BEAST { Key::Cub } else { Key::Skill };
        return note(k, false, None, "Now click a golden hex. A right click puts it away.").filter(|_| k.new(g));
    }
    let red = red(f);
    let lit = red.contains(&f.at);
    // What this valley is about.
    let goal = f.board.goal;
    if goal != Goal::Alpha && g.save.learnt >> (GOAL + goal as u8) & 1 == 0 {
        let at = f.board.sites.first().copied();
        let crowned = f.units.iter().find(|u| u.crowned && u.foe()).map(|u| u.at);
        let text = match goal {
            Goal::Lanterns => "Step on all three lanterns. They can put each of them out again, once.",
            Goal::Stones => "You can't break these three stones, but they can. Stand so that their blows land there.",
            Goal::Cage => "Open the cage, and let the young one out. It will be yours if you both get home.",
            Goal::Elder => "An Elder. The one that has lived longest, and it knows the two best answers to you.",
            _ => goal.text(),
        };
        return Some(Note { key: GOAL + goal as u8, text: text.into(), at: at.or(crowned).and_then(over), hex: at, read: true });
    }
    if Key::Red.new(g) && let Some(&h) = red.first() {
        return if lit { note(Key::Red, true, over(f.at), "This is you, and you stand on red. When your turn ends, every red hex gets hit.") }
        else { note(Key::Red, true, over(h), "When your turn ends, every red hex gets hit. Keep off them.") };
    }
    if Key::Step.new(g) && let Some(h) = g.clear {
        return Some(Note { hex: Some(h), ..note(Key::Step, false, Some(spot(h) - vec2(0., 52.)), "So step out. Click this hex. A step costs one flame.")? });
    }
    if Key::End.new(g) && (f.turn == 1 || f.ap == 0) {
        return note(Key::End, false, END, if g.omen.hurt.is_empty() { "End your turn. They strike, and then you have all your flames again." } else { "Now they hit each other. That's the whole trick. End your turn and watch." });
    }
    if Key::Crown.new(g) && let Some(u) = f.units.iter().find(|u| u.crowned && u.foe()) {
        return note(Key::Crown, true, over(u.at), format!("{} wears the crown. Bring it down, and the prize is yours. The others are up to you.", u.hunter.name));
    }
    if Key::Hit.new(g) && f.ap > 0 {
        let foes = f.targets(0);
        // Whoever it hurts most: a beast with a weak spot for it, or one that is nearly down.
        let best = f.units.iter().filter(|u| u.foe() && foes.contains(&u.at)).max_by_key(|u| (f.hero.skills(None)[0].damage() * u.hunter.takes(f.skills()[0].way()) >= u.hp, u.crowned, -u.hp));
        return match best {
            _ if !f.ready(0) => None,
            Some(u) => note(Key::Hit, false, over(u.at), format!("Now you. Click {} to hit it. A kill gives you a flame back.", u.hunter.name)),
            None => note(Key::Hit, false, None, "Nobody is in reach. Walk up to them, but keep off the red."),
        };
    }
    // The bar in the middle: skills first, then your beasts.
    let (skills, mine) = (f.skills(), f.units.iter().filter(|u| u.friend).count());
    let places = (skills.len() + mine) as f32 + if mine > 0 { 0.3 } else { 0. };
    let slot = |i: f32| Some(vec2(800. - (places - 1.) * 52. + i * 104., 778.));
    if Key::Cub.new(g) && let Some(u) = f.units.iter().find(|u| u.friend && !u.sent && !u.dazed).filter(|u| !f.sends(u.id()).is_empty()) {
        return note(Key::Cub, false, over(u.at), format!("{} fights for you, once a turn. Click it, then a golden hex.", u.hunter.name));
    }
    if Key::Skill.new(g) && f.ready(1) && !f.targets(1).is_empty() {
        let k = skills[1].skill;
        return note(Key::Skill, false, slot(1.), format!("{}. {} Click it, then a golden hex.", k.name(), k.text()));
    }
    if Key::Leave.new(g) && f.quest == Quest::Won && f.leaves() {
        return note(Key::Leave, true, Some(vec2(1420., 640.)), "You have what you came for. Go home now, or stay for more. Whoever lives is older tomorrow, and whoever dies teaches the others.");
    }
    if Key::More.new(g) && let Some(h) = f.track.filter(|_| f.turn > 1) {
        return Some(Note { hex: Some(h), ..note(Key::More, true, Some(spot(h) - vec2(0., 52.)), "Tracks. The next one comes out of the wood here when your turn ends, unless somebody stands on them.")? });
    }
    if Key::Weak.new(g) && let Some((u, w)) = f.units.iter().filter(|u| u.foe()).find_map(|u| WAYS.into_iter().find(|&w| u.hunter.takes(w) == 2).map(|w| (u, w))) && f.turn > 1 {
        let how = ["Shots", "Strikes up close", "Slams", "Fire", "Blows of its own kind", "Venom"][w as usize];
        return note(Key::Weak, true, over(u.at), format!("Everybody has a weak spot. {how} hurt {} twice as much. Rest the mouse on it to see why.", u.hunter.name));
    }
    if Key::Moons.new(g) && f.turn + 2 >= f.night {
        return note(Key::Moons, true, None, format!("The moons up there are your turns. {} left. After the last one the dark takes HP, more every turn.", (f.night - f.turn + 1).max(0)));
    }
    if Key::Rest.new(g) && f.turn > 2 {
        return note(Key::Rest, true, END, "Rest the mouse on End turn, and you see where they'll strike tomorrow.");
    }
    for (k, t, text) in [
        (Key::Water, Tile::Water, format!("Push one of them into the water: it loses {WATER} HP and forgets to strike.")),
        (Key::Thorn, Tile::Thorn, format!("Brambles take {THORN} HP from whoever goes in. Better them than you.")),
        (Key::Pit, Tile::Pit, "Push one of them into a pit, and it's beaten. Keep away from the edge yourself.".into()),
        (Key::Ice, Tile::Ice, "Whoever is pushed onto ice slides on until something stops it.".into()),
    ] {
        if run.hunt > 1 && k.new(g) && let Some(h) = Hex::all().find(|&h| f.board.tile(h) == t) {
            return Some(Note { hex: Some(h), ..note(k, true, Some(spot(h) - vec2(0., 52.)), text)? });
        }
    }
    None
}
/// What you know once you have done `a`.
pub fn learnt_by(g: &Game, a: Act) -> u64 {
    let Some(f) = g.fight() else { return 0 };
    let keys: &[Key] = match a {
        Act::Walk(h) if red(f).contains(&f.at) && f.after(a).is_some_and(|o| !red(&o).contains(&h)) => &[Key::Step],
        Act::Use(0, _) => &[Key::Hit],
        Act::Use(1, _) => &[Key::Skill],
        Act::Send(..) => &[Key::Cub],
        // Whoever lets the skill or the beast wait has read about it.
        Act::End => match now(g).map(|n| n.key) {
            Some(k) if k == Key::Skill as u8 => &[Key::End, Key::Skill],
            Some(k) if k == Key::Cub as u8 => &[Key::End, Key::Cub],
            _ => &[Key::End],
        },
        _ => &[],
    };
    keys.iter().fold(0, |b, &k| b | 1 << k as u8)
}

pub fn draw(p: &mut Canvas, g: &Game, n: &Note) {
    let t = g.now - g.noted.1;
    let a = ease((t / 0.3).min(1.));
    // Over a page it waits in the middle, over the board it keeps to the edge.
    let page = g.fight().is_none();
    if page { p.rect(800., 450., 5000., 3000., INK, 0.6 * a) }
    let (x, y) = (800., if page { 430. } else { 152. } - (1. - a) * 18.);
    let beat = (g.now * 3.4).sin();
    if let Some(h) = n.hex {
        let (c, k) = (spot(h), (g.now * 0.8).fract());
        p.pic("gen/hex", c.x, c.y, HEX.x * 0.97, HEX.y * 0.97, GOLD, a * (0.16 + 0.06 * beat));
        p.pic("gen/ring", c.x, c.y, HEX.x, HEX.y, GOLD, a);
        p.pic("gen/ring", c.x, c.y, HEX.x * (1. + 0.35 * k), HEX.y * (1. + 0.35 * k), GOLD, a * (1. - k));
    }
    if let Some(at) = n.at {
        let y = at.y.max(230.) - 22. + beat * 7.;
        p.glow(at.x, y, 130., GOLD, 0.55 * a);
        // The double arrow of the icon sheet, turned down.
        let cut = Some(Rect::from_corners(vec2(769.5, 257.5), vec2(894.5, 382.5)));
        for (d, c) in [(3., INK), (-3., INK), (0., GOLD)] { p.stamp("art/damga", cut, at.x + d * 0.6, y + d.abs(), 62., 62., std::f32::consts::FRAC_PI_2, c, a) }
    }
    p.glyph(Icon::Dot, x, y + 12., 960., 130., INK, 0.4 * a);
    p.stamp("ui/note", None, x, y, 900., 96., -0.004, WHITE, a);
    p.stamp("folk/mina", None, x - 388., y, 84., 84., -0.05, WHITE, a);
    let lines = wrap(&n.text, 63);
    for (i, l) in lines.iter().enumerate() {
        p.text(x - 326., y - 14.5 * (lines.len() - 1) as f32 + i as f32 * 29., 23., 0x2b1c10, a, 0, -1, l);
    }
    if n.read {
        let cut = Some(Rect::from_corners(vec2(769.5, 257.5), vec2(894.5, 382.5)));
        p.stamp("art/damga", cut, x + 398. + beat * 4., y, 40., 40., 0., 0x8a4b1c, a);
        // Any click goes on, but the menu stays a menu.
        if !matches!(p.hot, Some(Cmd::Open(Menu::Pause) | Cmd::Sound)) { p.hot = Some(Cmd::Learn(n.key)) }
        p.tip = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A step up to the crown that keeps off the red.
    fn nearer(f: &Fight) -> Option<Hex> {
        let (red, to) = (red(f), f.units.iter().find(|u| u.crowned)?.at);
        f.reach().into_iter().map(|r| r.0).filter(|h| !red.contains(h) && h.dist(to) < f.at.dist(to)).min_by_key(|h| h.dist(to))
    }
    /// Somebody who does what the notebook says, and only that, learns it all in the first valley and lives.
    #[test]
    fn whoever_follows_the_notebook_learns_to_hunt() {
        let dir = std::env::temp_dir().join(format!("notes-{}", std::process::id()));
        for (i, class) in [Class::Lal, Class::Boran, Class::Saye].into_iter().enumerate() {
            for seed in 0..40 {
                let mut g = Game::open(dir.join(format!("{i}-{seed}.json")));
                (g.save.run, g.save.begun) = (Some(Run::new(class, seed)), true);
                g.command(Cmd::Resume);
                let mut order = vec![];
                for _ in 0..400 {
                    for _ in 0..240 { g.update(0.05); if g.idle() || g.fight().is_none() { break } }
                    g.t += TITLE;
                    let Some(f) = g.fight().filter(|f| f.over.is_none()) else { break };
                    let n = now(&g);
                    if let Some(n) = &n && order.last() != Some(&n.key) { order.push(n.key) }
                    let foe = f.units.iter().filter(|u| u.foe() && f.targets(0).contains(&u.at)).max_by_key(|u| (u.crowned, -u.hp)).map(|u| u.at);
                    let c = match n {
                        Some(n) if n.read => Cmd::Learn(n.key),
                        Some(n) if n.key == Key::Step as u8 => Cmd::Walk(n.hex.unwrap()),
                        Some(n) if n.key == Key::Hit as u8 && foe.is_some() => Cmd::Use(0, foe.unwrap()),
                        Some(n) if n.key == Key::Skill as u8 => Cmd::Use(1, f.targets(1)[0]),
                        Some(n) if n.key == Key::Cub as u8 => Cmd::Use(BEAST, spots(f, BEAST)[0]),
                        Some(n) if n.key == Key::End as u8 => Cmd::End,
                        // Then on with what was learnt: keep off the red, hit, end the turn.
                        _ if let Some(h) = way_out(f) => Cmd::Walk(h),
                        _ if f.ready(0) && foe.is_some() => Cmd::Use(0, foe.unwrap()),
                        _ if let Some(h) = nearer(f) => Cmd::Walk(h),
                        _ => Cmd::End,
                    };
                    g.command(c);
                    g.refusal = None;
                }
                assert_eq!(order[..3], [Key::Red as u8, Key::Step as u8, Key::End as u8], "{class:?} {seed}: {order:?}");
                for k in [Key::Red, Key::Step, Key::End, Key::Crown, Key::Hit, Key::Cub] { assert!(!k.new(&g), "{class:?} {seed}: {k:?} never came, {order:?}") }
                assert!(g.save.run.as_ref().unwrap().falls == 0 && g.fight().is_none_or(|f| f.over != Some(Outcome::Dead)), "{class:?} {seed} fell");
            }
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
