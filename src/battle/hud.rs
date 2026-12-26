//! What lies over the board: the goal and the night above, you and what you can do below, and the words that come and go.
use super::*;
use crate::night::emblem;

/// The middle of the lower edge, where everything you can press lies.
const Y: f32 = 850.;
/// Over "End turn", where the notebook points.
pub const END: Vec2 = vec2(1475., 786.);

/// Between two frames.
const GAP: f32 = 18.;
/// Everything on the bar from left to right: its place (a skill, BEAST and on, TOOL and on), where it is and how wide. Tools of one kind share a place.
pub fn bar(f: &Fight) -> Vec<(usize, f32, f32)> {
    let (tools, mut row, mut x) = (&f.hero.tools, vec![], 0.);
    let mine = f.units.iter().filter(|u| u.friend).count();
    let kinds = (0..tools.len()).filter(|&i| !tools[..i].contains(&tools[i])).collect();
    for (from, all, w) in [(0, (0..f.skills().len()).collect::<Vec<_>>(), 76.), (BEAST, (0..mine).collect(), 76.), (TOOL, kinds, 64.)] {
        if !all.is_empty() && x > 0. { x += 14. }
        for i in all {
            row.push((from + i, x + w * 0.5, w));
            x += w + GAP;
        }
    }
    // A crowded bar gets smaller and never runs into the buttons.
    let k = (550. / (x - GAP)).min(1.);
    let left = (830. - (x - GAP) * k * 0.5).max(600.);
    row.into_iter().map(|(i, at, w)| (i, left + at * k, w * k)).collect()
}

pub(super) fn hud(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, play: bool) {
    above(p, g, f, s);
    // The board ends in the dark, and there your things lie.
    p.stamp("gen/fade", None, 800., 806., 5000., 60., std::f32::consts::PI, 0x070f14, 0.82);
    p.rect(800., 1086., 5000., 500., 0x070f14, 0.82);
    you(p, g, f, s, play);
    things(p, g, f, s, play);
    ways_out(p, g, f, s, play);
}
/// What you are here for, the turns that are left, and how many are still to come.
fn above(p: &mut Canvas, g: &Game, f: &Fight, s: &Show) {
    let done = s.lit.iter().filter(|l| **l).count();
    let goal = match f.board.goal {
        Goal::Stones | Goal::Lanterns => format!("{}   {done} of {}", f.board.goal.name(), s.lit.len()),
        goal => goal.name().to_string(),
    };
    let won = f.quest == Quest::Won;
    let now = g.run().map_or(1, |r| r.night());
    p.stamp("gen/fade", None, 800., 60., 5000., 120., 0., INK, 0.6);
    p.pic("gen/glow", 200., 50., 1700., 420., INK, 1.);
    p.pic("ui/moon", 42., 42., 34., 34., WHITE, 1.);
    p.left(68., 42., 22., MILK, format!("Night {now}"));
    let x = if now > 9 { 168. } else { 156. };
    p.rect(x, 42., 2., 24., 0x8f7446, 1.);
    p.left(x + 16., 41., 27., if won { GOLD } else { BONE }, if won { "Done".into() } else { goal });
    if p.inside(260., 42., 480., 44.) { p.tip = Some((f.board.goal.name().into(), f.board.goal.text().into())) }
    if s.turn <= f.night || s.over.is_some() {
        for i in 0..f.night {
            let on = i + 1 >= s.turn;
            let w = if i + 1 == s.turn { 30. } else { 22. };
            p.pic(if on { "ui/moon" } else { "ui/moon-off" }, 42. + i as f32 * 30., 82., w, w, WHITE, if on { 1. } else { 0.8 });
        }
        if p.inside(42. + 15. * (f.night - 1) as f32, 82., f.night as f32 * 30., 34.) {
            p.tip = Some((format!("{} turns before the dark", (f.night - s.turn + 1).max(0)), format!("After that every turn takes {DARK} HP from you.")));
        }
    } else {
        pill(p, vec2(196., 86.), 344., 38., CORAL);
        p.pic("ui/moon-off", 44., 86., 26., 26., WHITE, 1.);
        p.left(66., 85., 21., 0xffa48e, format!("The dark takes {DARK} HP a turn"));
    }
    if !f.coming.is_empty() && s.over.is_none() {
        let x = if s.turn <= f.night { 66. + f.night as f32 * 30. } else { 404. };
        // Quiet as long as there is time, and loud when you can see where they come.
        let (n, wait) = (f.tracks.len(), f.coming.len());
        let c = if n > 0 { 0xffc478 } else { MILK };
        if n > 0 { pill(p, vec2(x + 144., 83.), 326., 36., 0xffb45a) }
        p.glyph(Icon::Claw, x, 82., 28., 24., c, 0.9);
        p.left(x + 22., 82., 21., c, match WAVE - f.turn {
            _ if n > 0 => format!("{n} more when this turn ends"),
            1 => "More come in 1 turn".into(),
            t if t > 0 => format!("More come in {t} turns"),
            _ => format!("{wait} still in the wood"),
        });
        if p.inside(x + 144., 82., 326., 36.) {
            // Then you see them all.
            p.lie = Lie::Ground;
            for (&h, who) in f.tracks.iter().zip(f.coming.iter().rev()) { comer(p, who, h, 0.85, s) }
            p.lie = Lie::Page;
            p.tip = Some(("Still in the wood".into(), format!("{}. They step out when there is room, never more than {CROWD} at once. The turn before, you see their tracks.", crate::night::count(wait))));
        }
    }
    p.small(1552., 42., Icon::Menu, Cmd::Open(Menu::Pause), "Menu");
}
fn you(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, play: bool) {
    let hero = &f.hero;
    portrait(p, hero.class as usize, 62., 846., 108.);
    let (hp, max) = (s.hero.hp, s.hero.max_hp);
    let omen = g.plan.as_ref().map_or(&g.omen, |p| &p.omen);
    let kept = if play { if omen.dead { 0 } else { (hp - omen.loss).min(max) } } else { hp };
    p.pic("ui/heart", 148., 833., 32., 32., WHITE, 1.);
    p.left(170., 832., 34., if hp * 3 <= max { CORAL } else { BONE }, hp);
    let mut x = if hp > 9 { 212. } else { 192. };
    p.left(x + 4., 836., 20., GRAY, format!("of {max}"));
    x += 62.;
    // A walk that would give you a shield shows it before you go.
    let block = g.plan.as_ref().filter(|_| play).map_or(s.block, |p| p.after.block);
    if block > 0 {
        p.glyph(Icon::Shield, x + 14., 834., 34., 34., TEAL, 1.);
        p.left(x + 35., 833., 25., TEAL, block);
        x += 62.;
    }
    for (on, icon, name, text) in [
        (f.poison > 0, "venom", "Venom", format!("You lose 1 HP a turn, {} more.", f.poison)),
        (f.drain > 0, "dust", "Dust", format!("{} less next turn.", flames(f.drain))),
    ] {
        if !on { continue }
        p.badge(icon, x + 14., 833., 26., WHITE);
        if p.inside(x + 14., 833., 30., 30.) { p.tip = Some((name.into(), text)) }
        x += 34.;
    }
    let part = |n: i32| n.max(0) as f32 / max as f32;
    p.bar(260., 864., 252., 14., part(hp), if play { part(hp) } else { s.hero.lag / max as f32 }, 0xd8483c);
    if kept < hp {
        // What the turn will take is still yours, but dark.
        let (from, to) = (134. + 252. * part(kept), 134. + 252. * part(hp));
        p.rect((from + to) * 0.5, 864., to - from, 14., 0x5c1714, 1.);
        let mut x = from + 5.;
        while x < to - 2. { p.line(vec2(x - 3., 870.), vec2(x + 3., 858.), 2.5, 0xb03a30, 0.9); x += 9. }
    }
    if kept > hp {
        // What the turn will give is not yours yet.
        let (from, to) = (134. + 252. * part(hp), 134. + 252. * part(kept));
        p.rect((from + to) * 0.5, 864., to - from, 14., 0x1d3f1c, 1.);
        let mut x = from + 5.;
        while x < to - 2. { p.line(vec2(x - 3., 870.), vec2(x + 3., 858.), 2.5, 0x7fc96a, 0.9); x += 9. }
    }
    // How far the next level is.
    let (need, burst) = (hero.need() as f32, (1. - s.ripe / 0.8).max(0.));
    let grown = s.purse >= need;
    p.bar(260., 882., 252., 4. + 7. * burst, (s.purse / need).min(1.), (s.xp as f32 / need).min(1.), if burst > 0. { blend(GOLD, WHITE, burst) } else { GOLD });
    p.glow(260., 882., 420., GOLD, burst * 0.9);
    if p.inside(260., 874., 264., 40.) {
        p.tip = Some((format!("Level {}", hero.level), if grown { "A new card waits for you at home.".into() } else { format!("{} of {} XP. A level brings a card after the hunt.", s.xp, hero.need()) }));
    }
    if p.inside(62., 846., 108., 108.) { deeds(p, hero) }
    for (i, &r) in hero.relics.iter().enumerate() {
        let (x, y) = (416. + (i / 2) as f32 * 38., 832. + (i % 2) as f32 * 38.);
        let used = f.used.contains(&r);
        let k = s.pulse.filter(|q| q.0 == r).map_or(0., |q| 1. - q.1 / 0.9);
        p.glow(x, y, 120., GOLD, k);
        p.badge(relic_icon(r), x, y, 30. * (1. + 0.7 * k * k), if used && k == 0. { 0x59636b } else { WHITE });
        if p.inside(x, y, 36., 36.) {
            p.tip = Some((r.name().into(), format!("{}\n{}{}", r.text().0, r.text().1, if used { "\nUsed in this valley." } else { "" })));
        }
    }
}
/// Your flames, your skills, your beasts, your pockets.
fn things(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, play: bool) {
    let (skills, row) = (f.skills(), bar(f));
    let spend = g.plan.as_ref().filter(|_| play).map_or(0, |p| f.ap - p.after.ap);
    let n = s.ap.max(f.hero.ap);
    // Up to three stand in one row, up to six in two, and more are one with a number.
    let many = n > 6;
    let wide = if many { 3 } else if n > 3 { (n + 1) / 2 } else { n };
    let left = row.first().map_or(600., |r| r.1 - r.2 * 0.5) - 26.;
    if many {
        p.pic("ui/gem", left - 74., Y, 54., 54., WHITE, 1.);
        p.cap(left - 32., Y - 1., 36., if spend > 0 { GOLD } else { BONE }, s.ap - spend);
    }
    for i in if many { 0..0 } else { 0..n } {
        let (x, y) = (left - (wide - 1 - i % wide) as f32 * 32. - 14., if n > 3 { Y - 18. + (i / wide) as f32 * 36. } else { Y });
        let going = i >= s.ap - spend && i < s.ap;
        let c = if going { blend(0x7d6a4a, WHITE, (g.now * 6.).sin() * 0.5 + 0.5) } else { WHITE };
        p.pic(if i < s.ap { "ui/gem" } else { "ui/gem-off" }, x, y, 37., 37., c, 1.);
    }
    if p.inside(left - wide as f32 * 16., Y, wide as f32 * 32., 76.) { p.tip = Some(("Your flames".into(), "A step costs one. Every kill gives one back.".into())) }
    let mut digit = 0;
    for (i, x, w) in row {
        let (on, tool) = (g.aim == Some(i), i >= TOOL);
        let over = play && p.hit(x, Y, w + 8., w + 8., Cmd::Aim(i));
        let beast = beast(f, i).filter(|_| !tool);
        let ready = match beast {
            // While they strike, nothing is yours to use.
            _ if !play && !s.mine() => false,
            _ if tool => play,
            Some(u) => !u.sent && !u.dazed && s.ap >= f.call(),
            None => s.rest.get(i).copied().unwrap_or(0) == 0 && f.cost(i) <= s.ap,
        };
        let y = Y - 4. - if on || over && ready { 5. } else { 0. };
        if on || over { p.glow(x, y, w * 2.2, if beast.is_some() { TEAL } else { GOLD }, if on { 0.75 } else { 0.35 }) }
        p.rect(x, y, w - 4., w - 4., if beast.is_some() { 0x16323a } else { INK }, 1.);
        let dim = if ready { WHITE } else { 0x57636c };
        // What your gear and your beast lend a skill is the colour of its frame.
        let lent = skills.get(i).and_then(|k| k.gifts.into_iter().flatten().next()).map(|g| blend(0xe8dcc4, [0xffa070, 0x9cd48a, 0xcf9aff, 0xfff4dc, 0xb4e84a, 0xff8a40][g as usize], 0.55));
        let slot = if on { WHITE } else if !ready { 0x7f7a70 } else if beast.is_some() { 0xbfeee6 } else { lent.unwrap_or(0xe8dcc4) };
        let key = if tool { ["Z", "X", "C"][(i - TOOL).min(2)].to_string() } else { digit += 1; digit.to_string() };
        let tip: (String, String);
        if tool {
            let t = f.hero.tools[i - TOOL];
            p.pic(&crate::village::tool_pic(t), x, y, w - 6., w - 6., if play { WHITE } else { 0xb0b0b0 }, 1.);
            tip = (t.name().into(), format!("{} Used up, costs no flame.", t.text()));
            let n = f.hero.tools.iter().filter(|&&o| o == t).count();
            if n > 1 { p.loud(x + w * 0.27, y - w * 0.3, 24., BONE, 1., format!("x{n}")) }
        } else if let Some(u) = beast {
            let (sheet, size) = wear(&u.hunter, p.art);
            let fig = Puppet { sheet, x, y: y + w * 0.36, h: size * w * 0.0066, face: 1., grey: if ready { 0. } else { 0.8 }, tint: if ready { WHITE } else { 0x7a858c }, t: g.now + x, breath: (g.now * 2.2 + x).sin() * 0.025, ..default() };
            dressed(p, &fig, &u.hunter, false);
            tip = (format!("{}, your {}", u.hunter.name, u.hunter.body.name().to_lowercase()), format!("{} HP, bites for {}, {}.\n{} where you point and marks its best blow for the end of the turn. It never aims at you.", u.hp, u.hunter.bite(), crate::village::steps(&u.hunter), if f.call() > 0 { "For one flame it goes" } else { "It goes" }));
        } else {
            p.pic(&format!("icons/{}", skill_icon(skills[i].skill)), x, y, w - 4., w - 4., dim, 1.);
            tip = (skills[i].skill.name().into(), describe(f, i));
        }
        p.pic("ui/slot", x, y, w * 1.18, w * 1.18, slot, 1.);
        let k = w / 74.;
        if !tool {
            let cost = if beast.is_some() { f.call() } else { f.cost(i) };
            for c in 0..cost { p.pic("ui/gem", x + (c as f32 - (cost - 1) as f32 * 0.5) * 20. * k, y + 38. * k, 24. * k, 24. * k, if ready { WHITE } else { 0x8a8a8a }, 1.) }
        }
        if !tool && beast.is_none() {
            let rest = s.rest.get(i).copied().unwrap_or(0);
            let hurts = f.dealt(i);
            if rest > 0 { p.loud(x, y, 40., MILK, 1., rest) } else if hurts > 0 { p.loud(x + 24. * k, y - 23. * k, 29., if ready { BONE } else { 0x8a949a }, 1., hurts) }
        }
        p.glyph(Icon::Dot, x - w * 0.34, y - w * 0.32, 27., 27., 0x05090d, 0.8);
        p.cap(x - w * 0.34, y - w * 0.33, 20., MILK, &key);
        if p.inside(x, Y, w + 8., w + 8.) { p.tip = Some(tip) }
    }
}
/// The end of the turn with its price on it, and the way home.
fn ways_out(p: &mut Canvas, g: &Game, f: &Fight, s: &Show, play: bool) {
    let next = g.plan.as_ref().map_or(&g.omen, |p| &p.omen);
    let lit = p.button(1475., 854., 232., 76., "End turn", if play { Cmd::End } else { Cmd::No("Wait.") }, true);
    if play {
        let next = if lit { &g.omen } else { next };
        let hp = s.hero.hp;
        let (text, c) = match next.loss {
            _ if next.dead => ("You would fall".to_string(), CORAL),
            _ if next.done => ("That does it".to_string(), GOLD),
            // Something you wear or did took the blow, and it has a name.
            0 if next.blows.values().any(|&n| n == 0) => (format!("{}: no harm", guard(g.plan.as_ref().filter(|_| !lit).map_or(f, |p| &p.after))), TEAL),
            0 => ("No harm".to_string(), TEAL),
            n => (format!("{}", hp - n), if n < 0 { 0xa7e58a } else { CORAL }),
        };
        let change = !next.dead && !next.done && next.loss != 0;
        // Whoever ends a turn that would kill them is asked once.
        let since = g.warned.map_or(9., |t| g.now - t);
        let at = 1475. + 14. * (since * 55.).sin() * (-since * 6.).exp();
        let w = if change { 150. } else { 40. + text.len() as f32 * 11.5 };
        let x = at.min(1586. - w * 0.5);
        pill(p, vec2(x, 808.), w, 36., c);
        if change {
            p.pic("ui/heart", 1475. - 50., 808., 24., 24., WHITE, 1.);
            p.cap(1475. - 19., 807., 24., MILK, hp);
            p.arrow(1475. + 10., 808., 19., 0., MILK, 0.9);
            p.cap(1475. + 42., 807., 26., c, text);
        } else { p.cap(x, 807., 21., c, text) }
        if next.drain > 0 { p.loud(1475., 774., 21., 0xcdb0ff, 1., format!("{} less next turn", flames(next.drain))) }
    } else {
        p.hot = p.hot.filter(|c| *c != Cmd::No("Wait."));
        p.rect(1475., 852., 222., 66., INK, 0.45);
    }
    // Home, once you have what you came for.
    if f.leaves() && s.over.is_none() {
        p.glow(1258., 854., 280., GOLD, 0.3 + 0.12 * (g.now * 3.).sin());
        p.button(1258., 854., 172., 60., "Go home", if play { Cmd::Leave } else { Cmd::No("Wait.") }, true);
        if !play { p.hot = p.hot.filter(|c| *c != Cmd::No("Wait.")) }
    }
}
/// A dark shape with round ends and a coloured rim, for a number that has to be read.
pub(super) fn pill(p: &mut Canvas, at: Vec2, w: f32, h: f32, rim: u32) {
    for (grow, c) in [(9., 0x04090d), (5., rim), (0., 0x0b161c)] {
        let h = h + grow;
        let half = (w + grow - h).max(0.) * 0.5;
        p.rect(at.x, at.y, half * 2., h, c, 1.);
        // The disc of the sheet does not fill its cell.
        for x in [-half, half] { p.glyph(Icon::Dot, at.x + x, at.y, h * DISC, h * DISC, c, 1.) }
    }
}
const DISC: f32 = 1.055;

/// The price of things, in words.
pub fn flames(n: i32) -> String {
    match n { 0 => "No flame".into(), 1 => "1 flame".into(), n => format!("{n} flames") }
}
/// One line of numbers and one line of words.
fn describe(f: &Fight, i: usize) -> String {
    let known = f.skills()[i];
    let (k, n) = (known.skill, f.dealt(i));
    let mut v = format!("{}. ", flames(f.cost(i)));
    if n > 0 { v += &format!("{n} damage. ") }
    if known.range() > 1 { v += &format!("Reaches {} hexes. ", known.range()) }
    v += k.text();
    for g in known.gifts.into_iter().flatten() { v += &format!("\n{}: {}", g.name(), g.graft()) }
    match k.rest() { 0 => {} 1 => v += "\nReady again next turn.", n => v += &format!("\nReady again after {n} turns.") }
    v
}
pub fn portrait(p: &mut Canvas, class: usize, x: f32, y: f32, s: f32) {
    p.glyph(Icon::Dot, x, y, s * 0.86, s * 0.86, 0x12313c, 1.);
    let c = vec2(256. + 512. * class as f32, 246.);
    p.stamp("art/lineages", Some(Rect::from_center_size(c, Vec2::splat(400.))), x, y - s * 0.01, s * 0.66, s * 0.66, 0., WHITE, 1.);
    p.pic("ui/ring", x, y, s, s, WHITE, 1.);
}

/// What takes a blow for you.
fn guard(f: &Fight) -> &'static str {
    match () {
        _ if f.block > 0 && f.hero.boon(Boon::Bulwark) => "Shield Walk",
        _ if f.block > 0 => "Your shield",
        _ if f.hero.has(Relic::Acorn) => "Iron Acorn",
        _ => "Your coat",
    }
}
/// Everything you have become, over your portrait: your boons, and the coat you wear.
fn deeds(p: &mut Canvas, hero: &Hero) {
    let coat = hero.worn[Slot::Coat as usize].map(|c| (format!("gear/{}-coat", ["fox", "shell", "moth", "boar", "toad", "newt"][c.gift as usize]), c.name(), c.text()));
    let icon = |b: Boon| format!("icons/{}", ["stride", "boon-second-wind", "boon-bulwark", "boon-landslide", "boon-daze", "boon-sleepwalk", "boon-domino", "boon-goad", "boon-rot", "boon-plague", "boon-wildfire", "boon-pyre"][b as usize]);
    let all: Vec<_> = hero.boons.iter().map(|&b| (icon(b), b.name().to_string(), b.text().to_string())).chain(coat).collect();
    let (row, w) = (46., 700.);
    let tall = 58. + row * all.len().max(1) as f32;
    let top = 780. - tall;
    p.slab(16. + w * 0.5, top + tall * 0.5, w, tall);
    p.title_left(36., top + 28., 25., GOLD, format!("{}, level {}", hero.class.name(), hero.level));
    if all.is_empty() { p.left(36., top + 70., 20., MILK, "Every new level brings a card. What it gives you stands here.") }
    for (i, (pic, name, text)) in all.iter().enumerate() {
        let y = top + 74. + row * i as f32;
        p.pic(pic, 56., y, 38., 38., WHITE, 1.);
        p.left(86., y, 20., GOLD, name);
        p.left(228., y, 20., MILK, text);
    }
}

/// Whom its blow will hit besides you: one of yours, one of its own, a stone.
fn victims(then: &Fight, id: u32) -> (Option<String>, Option<String>, bool) {
    let (mut mine, mut out) = (false, (None, None, false));
    for e in then.night_of(false).events {
        match e {
            Event::Strike(Who::Unit(i), ..) | Event::Cast(Who::Unit(i), ..) | Event::Great(i, _) => mine = i == id,
            Event::Poison(_) | Event::Dark(_) | Event::Burst(_) | Event::Pop(_) | Event::Gust(_) | Event::Herd(..) | Event::Turf(..) | Event::Roar(_) => mine = false,
            Event::Break(_) if mine => out.2 = true,
            Event::Hurt(Who::Unit(o), _) | Event::Daze(o) if mine && o != id => if let Some(u) = then.unit(o) { *(if u.friend { &mut out.0 } else { &mut out.1 }) = Some(u.hunter.name.clone()) },
            _ => {}
        }
    }
    out
}
/// What it will do when the turn ends, in one line.
fn intent(f: &Fight, then: &Fight, omen: &Omen, u: &Unit) -> (String, u32) {
    if f.unit(u.id()).is_none() { return ("It steps out of the wood here when this turn ends.".into(), 0xffb45a) }
    if then.unit(u.id()).is_none_or(|u| u.hp <= 0) { return ("This brings it down.".into(), GOLD) }
    if !u.dazed && then.unit(u.id()).is_some_and(|t| t.dazed) { return ("This stuns it. It does nothing this turn.".into(), GOLD) }
    let Some(b) = u.blow.filter(|_| !u.dazed) else {
        return (if u.dazed { "Stunned. It does nothing this turn." } else { "It only watches this turn." }.into(), GRAY);
    };
    let n = f.force(u, b);
    let what = match b.skill {
        _ if u.rages() => return (format!("{}. {}", u.hunter.body.rage().0, u.hunter.body.rage().1), CORAL),
        None if u.hunter.range() > 1 => format!("Shoots for {n}"),
        None => format!("Bites for {n}"),
        Some(Skill::Pounce) => format!("Leaps and lands for {n}"),
        Some(Skill::Quake) => format!("Shakes the ground around it for {n}"),
        Some(Skill::Dust) => "Blows dust. A beast is stunned, you lose a flame".into(),
        Some(Skill::Charge) => format!("Charges down the line for {n}"),
        Some(Skill::Tongue) => "Drags somebody in with its tongue".into(),
        Some(Skill::Blaze) => format!("Sets the line on fire for {n}"),
        Some(k) => k.name().into(),
    };
    match (omen.blows.get(&u.id()), victims(then, u.id())) {
        (Some(0), _) if !u.friend => (format!("{what}. {} takes it.", guard(then)), TEAL),
        (Some(n), _) if !u.friend => (format!("{what}. You lose {n} HP."), CORAL),
        _ if omen.dies.iter().any(|d| d.0 == u.id()) => ("It falls before the turn is over.".into(), GOLD),
        (_, (Some(friend), ..)) if !u.friend => (format!("{what}. It hits {friend}."), CORAL),
        (_, (_, Some(kin), _)) => (format!("{what}. It hits {kin}."), GOLD),
        (_, (.., true)) => (format!("{what}. It breaks the stone."), GOLD),
        _ => (format!("{what}. Nobody stands there."), if u.friend { GRAY } else { TEAL }),
    }
}
/// The beast under the cursor: who it is, what you can't do to it and what you should, what it has learned, and what it will do tonight.
pub(super) fn card(p: &mut Canvas, f: &Fight, then: &Fight, omen: &Omen, u: &Unit) {
    const W: f32 = 392.;
    let h = &u.hunter;
    let ways = |n: i32| WAYS.into_iter().filter(move |&w| h.takes(w) == n).collect::<Vec<_>>();
    let (not, twice) = (ways(0), ways(2));
    let (does, c) = intent(f, then, omen, u);
    let does = wrap(&does, 36);
    // An Elder shrugs everything off until its great moment is over.
    let pride = if !proud(f, u) { vec![] } else if untouchable(f, u) { wrap("Nothing hurts it until it has done its great deed.", 38) } else { wrap(&format!("Nothing takes it below {} HP before it has done its great deed.", u.max_hp / 2), 38) };
    // What stands after the first full stop is what the two rows above already say.
    let mut tells: Vec<(Gift, String)> = h.gifts().map(|g| (g, g.text().split_once(". ").map_or(g.text(), |t| t.0).trim_end_matches('.').to_string())).collect();
    if h.has(Gift::Venom) && let Some(t) = tells.iter_mut().find(|t| t.0 == Gift::Venom) { t.1 = "Spits far and poisons. When it dies, 2 to everyone beside it".into() }
    let tells: Vec<_> = tells.into_iter().map(|(g, t)| (g, wrap(&t, 33))).collect();
    let rows = [("Can't hurt it", &not), ("Hurts it double", &twice)];
    let deep = |t: &(Gift, Vec<String>)| 34. + 24. * t.1.len() as f32;
    let tall = 92. + 25. * pride.len() as f32 + if pride.is_empty() { 0. } else { 14. } + 54. * rows.iter().filter(|r| !r.1.is_empty()).count() as f32 + 14. + tells.iter().map(deep).sum::<f32>() + 22. + 25. * does.len() as f32;
    let x = if far(spot(u.at)).0.x > 1100. { W * 0.5 + 18. } else { 1582. - W * 0.5 };
    let (top, left) = (if x < 800. { 112. } else { 78. }, x - W * 0.5 + 20.);
    p.slab(x, top + tall * 0.5, W, tall);
    p.title_left(left, top + 32., if h.name.len() > 12 { 27. } else { 32. }, if u.crowned { GOLD } else { BONE }, &h.name);
    let rank = if h.body == Body::Hart { "The last hunt".into() } else { title(h) };
    p.left(left, top + 66., 20., if u.friend { TEAL } else { GRAY }, match () { _ if u.friend => format!("{rank}, yours"), _ if u.crowned && f.board.goal == Goal::Elder => format!("{rank}, the Elder"), _ => rank });
    let hp = format!("{}/{}", u.hp, u.max_hp);
    let right = x + W * 0.5 - 20. - 13.6 * hp.len() as f32;
    p.pic("ui/heart", right - 20., top + 34., 28., 28., WHITE, 1.);
    p.left(right, top + 33., 25., BONE, hp);
    let mut y = top + 92.;
    for (i, l) in pride.iter().enumerate() { p.left(left, y + 6. + 25. * i as f32, 20., GOLD, l) }
    if !pride.is_empty() { y += 14. + 25. * pride.len() as f32 }
    for (i, (word, all)) in rows.iter().enumerate().filter(|r| !r.1.1.is_empty()) {
        p.rect(x, y + 25., W - 24., 48., [0x1b2a31, 0x3a2a12][i], 1.);
        p.left(left, y + 24., 20., [GRAY, GOLD][i], word);
        for (j, &w) in all.iter().rev().enumerate() { emblem(p, w, x + W * 0.5 - 40. - 48. * j as f32, y + 25., 44., [0.75, 1.][i]) }
        y += 54.;
    }
    y += 14.;
    for t in &tells {
        sign(p, t.0, left + 20., y + deep(t) * 0.5 - 4., 44., 1.);
        p.left(left + 54., y + 12., 21., GOLD, t.0.name());
        for (i, l) in t.1.iter().enumerate() { p.left(left + 54., y + 37. + 24. * i as f32, 20., MILK, l) }
        y += deep(t);
    }
    p.rect(x, y + 4., W - 40., 1.5, 0x3b5058, 1.);
    for (i, l) in does.iter().enumerate() { p.left(left, y + 25. + 25. * i as f32, 20., c, l) }
}
/// A dark ribbon across the page with soft edges, for words that count.
pub fn band(p: &mut Canvas, y: f32, h: f32, a: f32) {
    // Twice, because one soft shade leaves too much of the picture.
    for _ in 0..2 { p.pic("gen/glow", 800., y, 6000., h * 3.6, INK, a) }
}
/// Who waits here, as the hunt begins.
pub(super) fn opening(p: &mut Canvas, f: &Fight, t: f32) {
    let a = span(t, 0.2, 0.4) * (1. - span(t, TITLE - 0.5, 0.5));
    let crown = f.units.iter().find(|u| u.crowned && u.foe()).map(|u| &u.hunter);
    let oldest = f.units.iter().filter(|u| u.foe()).map(|u| &u.hunter).max_by_key(|h| (h.felled, h.age));
    let big = match (f.board.goal, crown) { (Goal::Elder, Some(h)) => format!("{}, the Elder", h.name), (Goal::Hart, _) => "The White Hart".into(), (g, _) => g.name().into() };
    let line = match oldest {
        _ if matches!(f.board.goal, Goal::Elder | Goal::Hart) => f.board.goal.text().into(),
        _ if let Some(q) = &f.play => q.scene.text().to_string(),
        Some(h) if h.felled => format!("{} is here, who brought you down", h.name),
        Some(h) if h.age > 0 => format!("{} is back, and has grown", h.name),
        _ => f.board.goal.text().into(),
    };
    band(p, 176., 150., 0.95 * a);
    p.whisper(800., 150., 68., BONE, a, big);
    p.whisper(800., 218., 28., 0xffdf9a, a, line);
}
/// How the hunt ended, and what the wood takes from it.
pub(super) fn verdict(p: &mut Canvas, f: &Fight, o: Outcome, t: f32) {
    let a = span(t, 0.2, 0.4);
    let n = f.dead.len();
    let (word, line, c) = match o {
        Outcome::Goal => ("Well hunted", if n > 0 { "The wood remembers what you did" } else { "And nobody had to die" }, GOLD),
        Outcome::Dead => ("You fall", "The village carries you home", CORAL),
    };
    let ways: Vec<(Way, usize)> = WAYS.into_iter().map(|w| (w, f.dead.iter().filter(|d| d.1 == w).count())).filter(|w| w.1 > 0).collect();
    let row = !ways.is_empty() && o != Outcome::Dead;
    band(p, if row { 176. } else { 156. }, if row { 220. } else { 150. }, 0.95 * a);
    p.whisper(800., 112., 68., c, a, word);
    p.whisper(800., 180., 27., BONE, a, line);
    if !row { return }
    for (i, (w, n)) in ways.iter().enumerate() {
        let k = span(t, 0.5 + 0.18 * i as f32, 0.25);
        let x = 800. + (i as f32 - (ways.len() - 1) as f32 * 0.5) * 230.;
        if k > 0. { p.loud(x - 84., 250., 34., BONE, k, format!("{n}")) }
        emblem(p, *w, x - 36., 250., 64. * (1.4 - 0.4 * k), k);
        p.arrow(x + 14., 250., 26., 0., GOLD, k);
        if k > 0. { sign(p, w.gift(), x + 60., 250., 60. * k, 1.) }
    }
}

/// Gold is good news. A blow that costs your own beast HP is none.
#[test]
fn a_card_never_cheers_when_your_beast_is_hit() {
    let blood = |f: &Fight| f.forecast().after.units.iter().filter(|u| u.friend).map(|u| u.hp).sum::<i32>();
    let mut cheers = 0;
    for seed in 0..90 {
        let mut run = Run::new(CLASSES[seed as usize % 3], seed);
        for turn in 0..6 {
            // You step aside, and they hit whoever is behind you.
            let ways = run.fight().map_or(vec![], |f| f.reach());
            if let Some(w) = ways.get(turn * 5 % ways.len().max(1)) { run.act(Act::Walk(w.0)).unwrap(); }
            let Some(f) = run.fight().filter(|f| f.over.is_none()) else { break };
            let omen = Omen::read(f);
            for (i, u) in f.units.iter().enumerate().filter(|(_, u)| !u.friend && u.up()) {
                let (line, c) = intent(f, f, &omen, u);
                if c != GOLD || !line.contains("It hits") { continue }
                let mut calm = f.clone();
                calm.units[i].blow = None;
                cheers += 1;
                assert!(blood(&calm) <= blood(f), "seed {seed}: {line}");
            }
            run.act(Act::End).unwrap();
        }
    }
    assert!(cheers > 20, "only {cheers}");
}
