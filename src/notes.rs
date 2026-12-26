//! Mina's notebook: how they hunt, one line at a time, when it matters, and never twice.
//! It only points. Whatever you do instead is done, and a line you had time to read goes when you go on.
use crate::{battle::{END, TITLE, crown}, game::*, night, paint::*, show::*, village::Place};
use crate::kit::*;
use nights_rules::*;

/// What there is to know, in the order you meet it. Each is a bit of `Save::learnt`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key { Step, End, Hit, Kill, Aim, Crown, Cub, Skill, Leave, Night, Roads, Weak, Stones, More, Rest, Dark, Water, Pit, Thorn, Ice, Elder, Rear }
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
const HOME: Option<Vec2> = Some(vec2(1258., 806.));

/// The hexes the pack will hit tonight.
fn red(f: &Fight) -> Vec<Hex> { f.units.iter().filter(|u| u.foe()).flat_map(|u| f.marks(u)).collect() }
/// What the turn costs you if it ends here, and what comes of it for them. Whoever falls loses more than HP.
fn end(f: &Fight) -> (i32, Omen) {
    let o = Omen::read(f);
    (o.loss + 99 * (o.dead || f.over == Some(Outcome::Dead)) as i32, o)
}
/// The same after `a`, with what that costs by itself.
fn after(f: &Fight, a: Act) -> Option<(i32, Omen, Fight)> {
    let then = f.after(a)?;
    let (loss, o) = end(&then);
    Some((loss + f.hero.hp - then.hero.hp, o, then))
}
/// What Mina would do on this board. She never sends you into anything worse than staying where you are.
#[derive(Clone, Copy, Default)]
pub struct Plan {
    /// The step off the red.
    pub out: Option<Hex>,
    /// Whom to hit, and whether that is the end of it.
    pub prey: Option<(u32, bool)>,
    /// Where to go when nobody is in reach.
    pub near: Option<Hex>,
}
impl Plan {
    pub fn new(f: &Fight) -> Self {
        Self { out: way_out(f), prey: prey(f), near: closer(f) }
    }
}
/// The step off the red that costs you least, your own beasts next, and them most.
pub fn way_out(f: &Fight) -> Option<Hex> {
    let (red, stay) = (red(f), end(f).0);
    if stay < 1 || !red.contains(&f.at) { return None }
    let free = f.reach().into_iter().filter(|r| !red.contains(&r.0));
    free.filter_map(|(h, cost)| {
        let (loss, o, then) = after(f, Act::Walk(h))?;
        let sum = |friend: bool| o.hurt.iter().filter(|x| then.unit(*x.0).is_some_and(|u| u.friend) == friend).map(|x| x.1).sum::<i32>();
        Some((h, (-loss, -sum(true), sum(false), -cost)))
    }).filter(|k| -k.1.0 < stay).max_by_key(|k| k.1).map(|k| k.0)
}
/// Whoever falls to the fewest of your attacks. Nobody who bursts in your face, and nobody who costs you the step you need.
fn prey(f: &Fight) -> Option<(u32, bool)> {
    if !f.ready(0) { return None }
    let foes = f.targets(0);
    let least = |f: &Fight| way_out(f).and_then(|h| Some(after(f, Act::Walk(h))?.0)).unwrap_or_else(|| end(f).0);
    let mut all: Vec<_> = f.units.iter().filter(|u| u.foe() && foes.contains(&u.at)).filter_map(|u| {
        let then = f.after(Act::Use(0, u.at))?;
        let left = then.unit(u.id()).map_or(0, |v| v.hp);
        (left < u.hp && then.hero.hp >= f.hero.hp).then(|| ((u.hp - 1) / (u.hp - left) + 1, !u.crowned, u.hp, u.id(), then))
    }).collect();
    all.sort_by_key(|k| (k.0, k.1, k.2));
    let now = if all.is_empty() { 0 } else { least(f) };
    all.into_iter().find(|k| least(&k.4) <= now).map(|k| (k.3, k.0 == 1))
}
/// A step off the red from which you can strike, or at least one towards whoever you came for.
fn closer(f: &Fight) -> Option<Hex> {
    let (red, stay) = (red(f), end(f).0);
    let near = |f: &Fight| f.units.iter().filter(|u| u.foe()).map(|u| (!u.crowned && f.board.goal == Goal::Alpha, u.at.dist(f.at))).min().map_or(0, |d| d.1);
    f.reach().into_iter().filter(|r| !red.contains(&r.0)).filter_map(|(h, cost)| {
        let (loss, _, then) = after(f, Act::Walk(h)).filter(|a| a.0 <= stay)?;
        let hit = prey(&then).and_then(|(id, dies)| Some((dies, then.unit(id)?)));
        // What counts is the turn with the blow in it.
        let loss = hit.and_then(|(_, u)| Some(after(&then, Act::Use(0, u.at))?.0 + f.hero.hp - then.hero.hp)).unwrap_or(loss);
        (hit.is_some() || near(&then) < near(f)).then_some((h, (-loss, hit.is_some_and(|h| h.1.crowned), hit.map(|h| h.0), -near(&then), -cost)))
    }).max_by_key(|k| k.1).map(|k| k.0)
}

/// The line that belongs here and now, if you don't know it yet.
pub fn now(g: &Game) -> Option<Note> {
    let run = g.run().filter(|_| g.page == Page::Run && g.menu.is_none())?;
    let page = |k: Key, from: f32, at: Vec2, text: &str| if k.new(g) && g.t > from { note(k, true, None, text).map(|n| Note { spot: at, ..n }) } else { None };
    match &run.stage {
        Stage::Fight(f) => fight(g, run, f).map(|n| Note { spot: free(f, &n), ..n }),
        // It has just happened before your eyes: a child got up with the answer. Best one to what you did yourself.
        Stage::Dusk(d) => {
            let all = night::beats(d);
            let one = night::long(all.len());
            let mut told: Vec<_> = all.iter().enumerate().filter_map(|(i, b)| if let night::Beat::Learn(w, born) = b { Some((*w == Way::Kin, i, *w, born.iter().find_map(|b| Some(&b.why.as_ref()?.0))?)) } else { None }).collect();
            told.sort_by_key(|x| (x.0, x.1));
            let &(_, i, w, h) = told.first()?;
            page(Key::Night, i as f32 * one + (night::SHOW + 0.4) * one / night::LONG, vec2(800., 84.), &match w {
                Way::Kin => format!("You never touched {}. So its child learned from whatever killed it.", h.name),
                w => format!("You {} {}. What you did to it is what its child knows.", ["shot", "struck", "slammed", "burnt", "", "poisoned"][w as usize], h.name),
            })
        }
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
    if Key::Step.new(g) && let Some(h) = g.mina.out {
        return go(Key::Step, false, h, "Every red hex gets hit when your turn ends. You stand on one. Step out, here.");
    }
    if Key::End.new(g) && (f.turn == 1 || f.ap == 0) && g.mina.out.is_none() {
        let hit: Vec<&Unit> = f.units.iter().filter(|u| u.foe() && g.omen.hurt.contains_key(&u.id())).collect();
        return note(Key::End, false, Some(END), match hit[..] {
            [] => "End your turn. They strike, and you get all your flames back.".into(),
            [u] => format!("Now {} gets hit instead of you. End your turn, and watch.", u.hunter.name),
            _ => "Now they will hit each other. End your turn, and watch.".into(),
        });
    }
    // Your own blows: the first one, and the first one that kills.
    if (Key::Hit.new(g) || Key::Kill.new(g)) && f.ready(0) {
        let first = Key::Hit.new(g);
        let does = ["shoot", "strike", "burn"][f.hero.class as usize];
        let out = g.mina.out.filter(|_| f.ap <= f.cost(0));
        match g.mina.prey.and_then(|(id, dies)| Some((f.unit(id)?, dies))) {
            Some((u, true)) => return who(Key::Kill, false, u, format!("{}Click {} to {does} it. A kill gives you a flame back.", if first { "Now you. " } else { "" }, u.hunter.name)),
            Some((u, _)) if first => return who(Key::Hit, false, u, format!("Now you. Click {} to {does} it. That costs {}.", u.hunter.name, ["nothing", "one flame", "two flames"][f.cost(0).clamp(0, 2) as usize])),
            None if first && out.is_none() && let Some(h) = g.mina.near => return go(Key::Hit, false, h, "You can't hit anybody from there. Come here, and you can."),
            _ => {}
        }
    }
    // One thing at a time: what is only told waits for its own turn, and whoever is about to fall has other worries.
    let told = |n: Option<Note>| n.filter(|_| g.told != Some((run.hunt, f.turn)) && !g.omen.dead);
    let crowned = f.units.iter().find(|u| u.crowned && u.foe());
    if Key::Rear.new(g) && let Some(u) = crowned.filter(|u| u.rages()) {
        return who(Key::Rear, true, u, "Now it rears, and nothing hurts it. Keep off the red until it has struck.");
    }
    if Key::Elder.new(g) && f.board.goal == Goal::Elder && let Some(n) = told(crowned.and_then(|u| {
        let [what, but] = lesson(f, &u.hunter, "it")?;
        who(Key::Elder, true, u, format!("{} has watched you every night. {what}. {but}", u.hunter.name))
    })) {
        return Some(n);
    }
    if Key::Weak.new(g) && run.hunt > 1 && let Some(n) = told(weak(f).and_then(|(u, text)| who(Key::Weak, true, u, text))) { return Some(n) }
    if Key::Leave.new(g) && f.leaves() {
        return note(Key::Leave, true, HOME, "The way home is open. Whoever you leave alive grows up and has children.");
    }
    // Whoever you came for stands far off, so you go there.
    if Key::Crown.new(g) && f.turn > 1 && f.board.goal == Goal::Alpha && let Some(u) = crowned.filter(|u| !g.omen.dies.iter().any(|d| d.0 == u.id())) {
        let name = &u.hunter.name;
        let n = match g.mina.near.filter(|_| !f.targets(0).contains(&u.at)) {
            Some(h) => go(Key::Crown, false, h, format!("{name} wears the crown. That is who you came for. Go after it, here.")),
            None => told(who(Key::Crown, true, u, format!("{name} wears the crown. That is who you came for. The others are up to you."))),
        };
        if n.is_some() { return n }
    }
    if Key::Stones.new(g) && f.board.goal == Goal::Stones && let Some(h) = f.next_site() && let Some(n) = told(note(Key::Stones, true, Some(far(spot(h) - vec2(0., 110.)).0), "You can't break the stones, but they can. Stand so that one is in their way.")) {
        return Some(n);
    }
    if Key::Cub.new(g) && (f.turn > 2 || run.hunt > 1) && g.mina.out.is_none() && let Some(u) = f.units.iter().find(|u| u.friend && !f.sends(u.id()).is_empty()) {
        return who(Key::Cub, true, u, format!("{} fights for you. Click it, then where it should go. It strikes when the turn ends.", u.hunter.name));
    }
    if Key::Skill.new(g) && (f.turn > 3 || run.hunt > 1) && f.ready(1) && f.targets(1).iter().any(|&h| f.unit_at(h).is_none_or(Unit::foe)) {
        let k = f.skills()[1].skill;
        if let Some(n) = told(note(Key::Skill, true, None, format!("Press 2 for {}. {}", k.name(), k.text()))) { return Some(n) }
    }
    // The small things wait until you are out of the worst.
    told(tell(g, run, f).filter(|_| g.omen.loss * 3 < f.hero.hp))
}
/// The way you can hurt `h` best, with what you have and with what they have, and how many times it counts.
pub fn cure(f: &Fight, h: &Hunter) -> Option<(Way, i32)> {
    let bar = f.skills();
    let has = |w: Way| match w {
        Way::Kin => true,
        Way::Venom => false,
        // What can't hurt it can't push it.
        Way::Slam => bar.iter().any(|k| k.way() == Way::Slam || k.push() > 0 && h.takes(k.way()) > 0),
        w => bar.iter().any(|k| k.damage() > 0 && k.way() == w),
    };
    WAYS.into_iter().filter(|&w| has(w)).map(|w| (w, h.takes(w))).filter(|k| k.1 > 0).max_by_key(|k| (k.1, k.0 == bar[0].way(), k.0 == Way::Kin))
}
/// What somebody has learned from you, and what still hurts it.
fn lesson(f: &Fight, h: &Hunter, name: &str) -> Option<[String; 2]> {
    let (mine, learned, (w, n)) = (f.skills()[0].way(), h.gift?, cure(f, h)?);
    let what = match mine {
        _ if h.takes(mine) > 0 => ["Shots can't hurt", "You can't push or slam", "Other beasts can't hurt", "Strikes can't hurt", "Poison can't hurt", "Fire can't hurt"][learned as usize],
        Way::Shot => "Your arrows slide off",
        Way::Strike => "Your hammer slides off",
        _ => "Your fire runs off",
    };
    let by = match w { Way::Shot => "arrows hurt", Way::Strike => "strikes hurt", Way::Slam => "slams hurt", Way::Fire => "fire hurts", _ => "another beast's blow hurts" };
    Some([format!("{what} {name}"), format!("But {by} it{}.", if n == 2 { " double" } else { "" })])
}
/// Somebody who was born with an answer: best one that your own hand has taught, then one whose weak spot you can hit.
pub fn weak(f: &Fight) -> Option<(&Unit, String)> {
    let mine = f.skills()[0].way();
    let u = f.units.iter().filter(|u| u.foe() && u.hunter.gift.is_some()).max_by_key(|u| (u.hunter.gift == Some(mine.gift()), u.hunter.takes(mine) == 0, cure(f, &u.hunter).map(|c| c.1), u.at.0))?;
    let [what, but] = lesson(f, &u.hunter, &u.hunter.name)?;
    let taught = if u.hunter.gift == Some(mine.gift()) { ": you taught it that" } else { "" };
    Some((u, format!("{what}{taught}. {but}")))
}
/// The small things, each when it is about to count.
fn tell(g: &Game, run: &Run, f: &Fight) -> Option<Note> {
    if Key::More.new(g) && let Some(&h) = f.tracks.first() {
        return go(Key::More, true, h, "Tracks. Everybody still in the wood comes out here when your turn ends.");
    }
    if Key::Dark.new(g) && f.turn == f.night {
        return note(Key::Dark, true, None, "The last moon. From the next turn on the dark hurts you every turn.");
    }
    if Key::Rest.new(g) && run.hunt > 1 && f.turn > 2 {
        return note(Key::Rest, true, Some(END), "Rest the mouse on End turn, and you see where they will strike next.");
    }
    // Ground, once somebody you can push stands beside it.
    let way = f.skills()[0].way();
    let beside = |t: Tile| Hex::all().find(|&h| f.board.tile(h) == t && h.near().any(|n| f.unit_at(n).is_some_and(|u| u.foe() && !u.hunter.flies() && !u.hunter.has(Gift::Shell) && u.hunter.takes(way) > 0)));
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
    let hexes: Vec<(Hex, f32)> = folk.chain(red(f).into_iter().chain(n.hex).chain(f.tracks.iter().copied()).chain(f.board.sites.iter().copied()).map(|h| (h, 30.))).collect();
    let on = |c: Vec2| hexes.iter().any(|&(h, low)| { let (at, k) = far(spot(h)); (at.x - c.x).abs() < half.x + 70. * k && at.y + low * k > c.y - half.y });
    // Its own arrow stands a little above what it points at.
    let hides = |c: Vec2| n.at.is_some_and(|at| (at.x - c.x).abs() < half.x + 45. && (at.y.max(60.) - 22. - c.y).abs() < half.y + 45.);
    let low = (0..10).flat_map(|i| [-40., 40.].map(|x| LOW + vec2(x * i as f32, 0.))).filter(|c| c.x - half.x > 190. && c.x + half.x < 1310.).find(|&c| !on(c) && !hides(c));
    low.or_else(|| [0., -110., 110., 220., 330.].map(|x| HIGH + vec2(x, 0.)).into_iter().find(|&c| !hides(c))).unwrap_or(HIGH)
}
/// What you know once you have done `a`.
pub fn learnt_by(g: &Game, a: Act) -> u64 {
    let Some(f) = g.fight() else { return 0 };
    let Some(o) = f.after(a) else { return 0 };
    let mut keys: Vec<Key> = g.aim.map(|_| Key::Aim).into_iter().collect();
    match a {
        Act::Walk(h) => {
            if red(f).contains(&f.at) && !red(&o).contains(&h) { keys.push(Key::Step) }
            if now(g).is_some_and(|n| n.key == Key::Crown as u8 && n.hex == Some(h)) { keys.push(Key::Crown) }
        }
        Act::Use(i, h) => {
            keys.push(if i == 0 { Key::Hit } else { Key::Skill });
            if f.unit_at(h).is_some_and(|u| u.crowned) { keys.push(Key::Crown) }
            if o.dead.len() > f.dead.len() { keys.push(Key::Kill) }
        }
        Act::Send(..) => keys.push(Key::Cub),
        Act::Leave => keys.push(Key::Leave),
        Act::End => keys.push(Key::End),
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
