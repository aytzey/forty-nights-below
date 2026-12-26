//! Mina's notebook: how they hunt, one line at a time, when it matters, and never twice.
//! It only points. Whatever you do instead is done, and a line you had time to read goes when you go on.
use crate::{battle::{TITLE, crown}, game::*, paint::*, show::*, village::Place};
use crate::kit::*;
use nights_rules::*;

/// What there is to know, in the order you meet it. Each is a bit of `Save::learnt`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key { Step, End, Hit, Kill, Aim, Crown, Cub, Skill, Leave, Night, Roads, Weak, Stones, More, Rest, Dark, Water, Pit, Thorn, Ice }
impl Key {
    pub fn new(self, g: &Game) -> bool { g.save.learnt >> self as u8 & 1 == 0 }
}
#[derive(Clone, Debug)]
pub struct Note {
    pub key: u8,
    pub text: String,
    /// What it is about: a place on the page the arrow points down at, and the hex that glows.
    pub at: Option<Vec2>,
    pub hex: Option<Hex>,
    /// It is only told. The others wait until you have done it.
    pub read: bool,
    /// Its middle. Never on anything you need.
    pub spot: Vec2,
}
/// Seconds a line has to be up before it counts as read.
pub const READ: f32 = 1.5;
/// One short sentence, or two lines of about the same length: a small slip finds a free place more easily than a long one.
fn rows(text: &str) -> Vec<String> {
    if text.len() < 60 && !text.contains(". ") { return vec![text.into()] }
    // Best of all, each line is a sentence.
    let halves = text.match_indices(". ").map(|(i, _)| [&text[..=i], &text[i + 2..]]).min_by_key(|h| h[0].len().max(h[1].len()));
    if let Some(h) = halves.filter(|h| h.iter().all(|s| s.len() < 42)) { return h.map(String::from).to_vec() }
    (24..).map(|w| wrap(text, w)).find(|l| l.len() < 3).unwrap()
}
fn size(text: &str) -> Vec2 {
    let lines = rows(text);
    let longest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    vec2(longest as f32 * 10.4 + 132., if lines.len() > 1 { 78. } else { 62. })
}
fn note(key: Key, read: bool, at: Option<Vec2>, text: impl Into<String>) -> Option<Note> {
    Some(Note { key: key as u8, text: text.into(), at, hex: None, read, spot: LOW })
}
/// The same with a golden hex to go to.
fn go(key: Key, read: bool, h: Hex, text: impl Into<String>) -> Option<Note> {
    let (at, k) = far(spot(h));
    note(key, read, Some(at + vec2(0., 30. * k)), text).map(|n| Note { hex: Some(h), ..n })
}
/// The same about somebody on the board: the arrow is over its head, with room for what the wood would learn from its death.
fn who(key: Key, read: bool, u: &Unit, text: impl Into<String>) -> Option<Note> {
    let (at, k) = far(spot(u.at));
    let tall = [172., 202., 232.][u.hunter.stage()] * crown(Some(&u.hunter)) + if u.crowned { 56. } else { 16. };
    note(key, read, Some(at - vec2(0., tall * k)), text).map(|n| Note { hex: Some(u.at), ..n })
}
/// Over the skills, where the eye is anyway. And under the leaves, when somebody stands down there.
const LOW: Vec2 = vec2(800., 744.);
const HIGH: Vec2 = vec2(800., 130.);
/// The button that ends the turn, and the one that takes you home, as battle/hud.rs draws them.
const END: Option<Vec2> = Some(vec2(1475., 786.));
const HOME: Option<Vec2> = Some(vec2(1258., 806.));

/// The hexes the pack will hit tonight.
fn red(f: &Fight) -> Vec<Hex> { f.units.iter().filter(|u| u.foe()).flat_map(|u| f.marks(u)).collect() }
fn ends(f: &Fight, h: Hex) -> Option<(Fight, Omen)> {
    let f = f.after(Act::Walk(h))?;
    let o = Omen::read(&f);
    Some((f, o))
}
/// The step that costs you least and them most.
pub fn way_out(f: &Fight) -> Option<Hex> {
    let red = red(f);
    if !red.contains(&f.at) { return None }
    let free = f.reach().into_iter().filter(|r| !red.contains(&r.0));
    free.filter_map(|(h, cost)| { let o = ends(f, h)?.1; Some((h, (-o.loss, o.hurt.values().sum::<i32>(), -cost))) }).max_by_key(|k| k.1).map(|k| k.0)
}
/// Whoever falls to the fewest of your attacks, and whether the next one is enough.
pub fn prey(f: &Fight) -> Option<(&Unit, bool)> {
    let foes = f.targets(0);
    let hits = |u: &Unit| {
        let left = f.after(Act::Use(0, u.at)).map_or(u.hp, |o| o.unit(u.id()).map_or(0, |v| v.hp));
        if left < u.hp { (u.hp + u.hp - left - 1) / (u.hp - left) } else { 99 }
    };
    f.units.iter().filter(|u| u.foe() && foes.contains(&u.at)).map(|u| (u, hits(u))).filter(|h| h.1 < 99).min_by_key(|(u, n)| (*n, !u.crowned, u.hp)).map(|(u, n)| (u, n == 1))
}
/// A step after which you can still strike, off the red.
pub fn closer(f: &Fight) -> Option<Hex> {
    let red = red(f);
    let to = f.units.iter().filter(|u| u.foe()).map(|u| u.at).collect::<Vec<_>>();
    let near = |h: Hex| to.iter().map(|t| t.dist(h)).min().unwrap_or(0);
    f.reach().into_iter().filter(|r| !red.contains(&r.0)).filter_map(|(h, cost)| {
        let o = f.after(Act::Walk(h))?;
        let dies = prey(&o).map(|p| p.1);
        Some((h, (o.ready(0) && dies.is_some(), o.ready(0) && dies == Some(true), -near(h), -cost)))
    }).max_by_key(|k| k.1).map(|k| k.0)
}

/// The line that belongs here and now, if you don't know it yet.
pub fn now(g: &Game) -> Option<Note> {
    let run = g.run().filter(|_| g.page == Page::Run && g.menu.is_none())?;
    let page = |k: Key, from: f32, at: Vec2, text: &str| if k.new(g) && g.t > from { note(k, true, None, text).map(|n| Note { spot: at, ..n }) } else { None };
    match &run.stage {
        Stage::Fight(f) => fight(g, run, f).map(|n| Note { spot: free(f, &n), ..n }),
        // It has just happened before your eyes: a child got up with the answer.
        Stage::Dusk(d) if d.born.iter().any(|b| b.why.is_some()) => page(Key::Night, 2.4, vec2(800., 84.), "The wood learns from you. However you kill them, their children are born with an answer."),
        Stage::Home if g.town.climbs() => None,
        Stage::Home => match g.place {
            Place::Roads if run.roads.len() > 1 => page(Key::Roads, 0.8, vec2(800., 868.), "Every hunt has the same beasts, so pick the prize you want."),
            _ => None,
        },
        _ => None,
    }
}
fn fight(g: &Game, run: &Run, f: &Fight) -> Option<Note> {
    // Never two lines at once: a word about what can't be done goes first.
    if !g.idle() || g.t < TITLE || g.peek > REST_ON || g.refusal.is_some() { return None }
    if g.aim.is_some() { return note(Key::Aim, false, None, "Now click a golden hex. A right click puts it away.").filter(|_| Key::Aim.new(g)) }
    if Key::Step.new(g) && let Some(h) = g.clear {
        return go(Key::Step, false, h, "Every red hex gets hit when your turn ends. You stand on one. Step out, here.");
    }
    if Key::End.new(g) && (f.turn == 1 || f.ap == 0) {
        let hit: Vec<&Unit> = f.units.iter().filter(|u| u.foe() && g.omen.hurt.contains_key(&u.id())).collect();
        return note(Key::End, false, END, match hit[..] {
            [] => "End your turn. They strike, and you get all your flames back.".into(),
            [u] => format!("Now {} gets hit instead of you. End your turn, and watch.", u.hunter.name),
            _ => "Now they will hit each other. End your turn, and watch.".into(),
        });
    }
    // Your own blows: the first one, and the first one that kills.
    if (Key::Hit.new(g) || Key::Kill.new(g)) && f.ready(0) {
        let first = Key::Hit.new(g);
        let does = ["shoot", "strike", "burn"][f.hero.class as usize];
        let out = g.clear.filter(|_| f.ap <= f.cost(0));
        match prey(f) {
            Some((u, true)) => return who(Key::Kill, false, u, format!("{}Click {} to {does} it. A kill gives you a flame back.", if first { "Now you. " } else { "" }, u.hunter.name)),
            Some((u, _)) if first => return who(Key::Hit, false, u, format!("Now you. Click {} to {does} it. That costs {}.", u.hunter.name, ["nothing", "one flame", "two flames"][f.cost(0).clamp(0, 2) as usize])),
            None if first && out.is_none() && let Some(h) = closer(f) => return go(Key::Hit, false, h, "Nobody is in reach. Go closer, but keep off the red."),
            _ => {}
        }
    }
    // One thing at a time: what is only told waits for its own turn, and whoever is about to fall has other worries.
    let told = |n: Option<Note>| n.filter(|_| g.told != Some((run.hunt, f.turn)) && !g.omen.dead);
    if Key::Weak.new(g) && run.hunt > 1 && let Some(n) = told(weak(f)) { return Some(n) }
    if Key::Leave.new(g) && f.quest == Quest::Won && f.leaves() {
        return note(Key::Leave, true, HOME, "Go home, or hunt on for more. Whoever you leave alive grows up, and comes back.");
    }
    if Key::Crown.new(g) && f.turn > 1 && let Some(u) = f.units.iter().find(|u| u.crowned && u.foe() && !g.omen.dies.iter().any(|d| d.0 == u.id())) && let Some(n) = told(who(Key::Crown, true, u, format!("{} wears the crown. Bring it down, and tonight's prize is yours. The others are up to you.", u.hunter.name))) {
        return Some(n);
    }
    if Key::Stones.new(g) && f.board.goal == Goal::Stones && let Some(h) = f.next_site() && let Some(n) = told(note(Key::Stones, true, Some(far(spot(h) - vec2(0., 110.)).0), "You can't break the stones, but they can. Stand so that one is in their way.")) {
        return Some(n);
    }
    if Key::Cub.new(g) && f.turn > 2 && let Some(u) = f.units.iter().find(|u| u.friend && !f.sends(u.id()).is_empty()) {
        return who(Key::Cub, false, u, format!("{} fights for you. Click it, then where it should go. It strikes when the turn ends.", u.hunter.name));
    }
    if Key::Skill.new(g) && (f.turn > 3 || run.hunt > 1) && f.ready(1) && !f.targets(1).is_empty() {
        let k = f.skills()[1].skill;
        return note(Key::Skill, false, None, format!("Press 2 for {}. {}", k.name(), k.text()));
    }
    told(tell(g, run, f))
}
/// Somebody who was born with an answer, and what to do about it: best one whose weak spot you can hit, then one your own attack can't hurt.
fn weak(f: &Fight) -> Option<Note> {
    let bar = f.skills();
    let has = |w: Way| match w { Way::Kin => true, Way::Slam => bar.iter().any(|k| k.push() > 0 || k.skill == Skill::Heave), w => bar.iter().any(|k| k.damage() > 0 && k.way() == w) };
    let open = |g: Gift| g.weak().is_none_or(has);
    let proof = |g: Gift| bar[0].way().gift() == g;
    let (u, gift) = f.units.iter().filter(|u| u.foe()).filter_map(|u| Some((u, u.hunter.gift?))).max_by_key(|&(u, g)| (open(g), proof(g), u.at.0))?;
    let how = if open(gift) {
        [
            "was born ready for shots. But a strike up close hurts it double.",
            "was born ready for slams. But a blow of its own kind hurts it double.",
            "was born ready for its own kind. But a shot hurts it double.",
            "was born ready for strikes. But fire hurts it double.",
            "spits from afar, and it bursts when it dies. Don't stand beside it then.",
            "was born ready for fire. But slam it into something, and it hurts double.",
        ][gift as usize]
    } else {
        [
            "was born ready for shots. Slam it into something, or let another beast hit it.",
            "",
            "was born ready for its own kind. The others can't hurt it, but you can.",
            "was born ready for strikes. Slam it into something, or let another beast hit it.",
            "",
            "was born ready for fire. Let another beast hit it.",
        ][gift as usize]
    };
    who(Key::Weak, true, u, format!("{} {how}", u.hunter.name))
}
/// The small things, each when it is about to count.
fn tell(g: &Game, run: &Run, f: &Fight) -> Option<Note> {
    if Key::More.new(g) && f.turn > 1 && let Some(h) = f.track {
        return go(Key::More, true, h, "Tracks. The next one comes out of the wood here when your turn ends.");
    }
    if Key::Dark.new(g) && f.turn == f.night {
        return note(Key::Dark, true, None, "The last moon. From the next turn on the dark hurts you, and more every turn.");
    }
    if Key::Rest.new(g) && run.hunt > 1 && f.turn > 2 {
        return note(Key::Rest, true, END, "Rest the mouse on End turn, and you see where they will strike next.");
    }
    // Ground, once somebody stands beside it.
    let beside = |t: Tile| Hex::all().find(|&h| f.board.tile(h) == t && h.near().any(|n| f.unit_at(n).is_some_and(|u| u.foe() && !u.hunter.flies())));
    for (k, t, text) in [
        (Key::Water, Tile::Water, format!("Push one into the water: it loses {WATER} HP and its blow.")),
        (Key::Pit, Tile::Pit, "Push one over the edge, and it is gone. Keep away from there yourself.".into()),
        (Key::Thorn, Tile::Thorn, "Brambles scratch whoever goes in. Better them than you.".into()),
        (Key::Ice, Tile::Ice, "Whoever is pushed onto ice slides on until something stops it.".into()),
    ] {
        if run.hunt > 1 && k.new(g) && let Some(h) = beside(t) { return go(k, true, h, text) }
    }
    None
}
/// Where the strip hides nobody and no hex that counts.
fn free(f: &Fight, n: &Note) -> Vec2 {
    let half = size(&n.text) * 0.5;
    // Under everybody hangs a number.
    let folk = f.units.iter().map(|u| u.at).chain([f.at]).map(|h| (h, 68.));
    let hexes: Vec<(Hex, f32)> = folk.chain(red(f).into_iter().chain(n.hex).chain(f.track).chain(f.board.sites.iter().copied()).map(|h| (h, 30.))).collect();
    let on = |c: Vec2| hexes.iter().any(|&(h, low)| { let (at, k) = far(spot(h)); (at.x - c.x).abs() < half.x + 70. * k && at.y + low * k > c.y - half.y });
    (0..10).flat_map(|i| [-40., 40.].map(|x| LOW + vec2(x * i as f32, 0.))).filter(|c| c.x - half.x > 190. && c.x + half.x < 1310.).find(|&c| !on(c)).unwrap_or(HIGH)
}
/// What you know once you have done `a`.
pub fn learnt_by(g: &Game, a: Act) -> u64 {
    let Some(f) = g.fight() else { return 0 };
    let Some(o) = f.after(a) else { return 0 };
    let mut keys: Vec<Key> = g.aim.map(|_| Key::Aim).into_iter().collect();
    match a {
        Act::Walk(h) if red(f).contains(&f.at) && !red(&o).contains(&h) => keys.push(Key::Step),
        Act::Use(i, _) => {
            keys.push(if i == 0 { Key::Hit } else { Key::Skill });
            if o.dead.len() > f.dead.len() { keys.push(Key::Kill) }
        }
        Act::Send(..) => keys.push(Key::Cub),
        // Whoever lets the skill or the beast wait has read about it.
        Act::End => {
            keys.push(Key::End);
            keys.extend(now(g).and_then(|n| [Key::Skill, Key::Cub].into_iter().find(|&k| k as u8 == n.key)));
        }
        _ => {}
    }
    keys.iter().fold(0, |b, &k| b | 1 << k as u8)
}

pub fn draw(p: &mut Canvas, g: &Game, n: &Note) {
    let t = g.now - g.noted.1;
    let a = ease((t / 0.3).min(1.));
    let beat = (g.now * 3.4).sin();
    if let Some(h) = n.hex.filter(|&h| g.fight().is_none_or(|f| f.unit_at(h).is_none())) {
        let (c, k) = (spot(h), (g.now * 0.8).fract());
        p.lie = Lie::Ground;
        p.pic("gen/hex", c.x, c.y, HEX.x * 0.9, HEX.y * 0.9, GOLD, a * (0.16 + 0.06 * beat));
        p.pic("gen/ring", c.x, c.y, HEX.x * 0.93, HEX.y * 0.93, GOLD, a);
        p.pic("gen/ring", c.x, c.y, HEX.x * (1. + 0.35 * k), HEX.y * (1. + 0.35 * k), GOLD, a * (1. - k));
        p.lie = Lie::Page;
    }
    // Whoever already points at something sees what it would do. No arrow lies on that.
    if let Some(at) = n.at.filter(|_| g.plan.is_none()) {
        let c = vec2(at.x, at.y.max(60.) - 22. + beat * 7.);
        p.glow(c.x, c.y, 130., GOLD, 0.55 * a);
        // The double arrow of the icon sheet, turned down.
        let cut = Some(Rect::from_corners(vec2(769.5, 257.5), vec2(894.5, 382.5)));
        for (d, col) in [(3., INK), (-3., INK), (0., GOLD)] { p.stamp("art/damga", cut, c.x + d * 0.6, c.y + d.abs(), 62., 62., std::f32::consts::FRAC_PI_2, col, a) }
    }
    let (Vec2 { x, y }, w) = (n.spot + vec2(0., (1. - a) * 14.), size(&n.text));
    // A click on it puts it away. Everywhere else a click does what it always does.
    let over = p.hit(x, y, w.x, w.y, Cmd::Learn(n.key));
    if over { p.tip = None }
    p.glyph(Icon::Dot, x, y + 10., w.x * 1.12, w.y * 1.6, INK, 0.45 * a);
    p.stamp("ui/note", None, x, y, w.x, w.y, -0.003, if over { WHITE } else { 0xf4eee2 }, a);
    let face = w.y - 8.;
    p.stamp("folk/mina", None, x - w.x * 0.5 + face * 0.5 + 8., y, face, face, -0.04, WHITE, a);
    let lines = rows(&n.text);
    for (i, l) in lines.iter().enumerate() {
        p.text(x - w.x * 0.5 + face + 26., y - 14. * (lines.len() - 1) as f32 + i as f32 * 28., 22., 0x2b1c10, a, 0, -1, l);
    }
}
