//! What lies over the board: the goal and the night above, you and what you can do below, and the words that come and go.
use super::*;
use crate::night::emblem;

/// The middle of the lower edge, where everything you can press lies.
const Y: f32 = 850.;
/// Over "End turn", where the notebook points.
pub const END: Vec2 = vec2(1475., 786.);

/// Between two frames.
const GAP: f32 = 18.;
/// Everything on the bar from left to right: its place (a skill, BEAST and on, TOOL and on), where it is and how wide.
pub fn bar(f: &Fight) -> Vec<(usize, f32, f32)> {
    let mine = f.units.iter().filter(|u| u.friend).count();
    let mut row: Vec<(usize, f32, f32)> = vec![];
    let mut x = 0.;
    for (from, n, w) in [(0, f.skills().len(), 74.), (BEAST, mine, 74.), (TOOL, f.hero.tools.len(), 54.)] {
        if n > 0 && x > 0. { x += 12. }
        for i in 0..n {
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
    p.left(x + 16., 41., 27., if won { GOLD } else { BONE }, if won { "Done. Go home when you like".into() } else { goal });
    if p.inside(260., 42., 480., 44.) { p.tip = Some((f.board.goal.name().into(), f.board.goal.text().into())) }
    if s.turn <= f.night || s.over.is_some() {
        for i in 0..f.night {
            let on = i + 1 >= s.turn;
            let w = if i + 1 == s.turn { 30. } else { 22. };
            p.pic(if on { "ui/moon" } else { "ui/moon-off" }, 42. + i as f32 * 30., 82., w, w, WHITE, if on { 1. } else { 0.8 });
        }
        if p.inside(42. + 15. * (f.night - 1) as f32, 82., f.night as f32 * 30., 34.) {
            p.tip = Some((format!("{} turns before the dark", (f.night - s.turn + 1).max(0)), "After that it takes more HP from you every turn.".into()));
        }
    } else {
        pill(p, vec2(196., 86.), 344., 38., CORAL);
        p.pic("ui/moon-off", 44., 86., 26., 26., WHITE, 1.);
        p.left(66., 85., 20., 0xffa48e, format!("The dark takes {} HP this turn", 2 * (s.turn - f.night)));
    }
    if !f.coming.is_empty() && s.over.is_none() {
        let x = if s.turn <= f.night { 60. + f.night as f32 * 30. } else { 404. };
        p.glyph(Icon::Claw, x, 82., 28., 24., MILK, 0.9);
        p.left(x + 22., 82., 19., MILK, format!("{} more in the wood", f.coming.len()));
        if p.inside(x + 100., 82., 230., 32.) { p.tip = Some(("Still in the wood".into(), "One comes out every turn, where the tracks are.".into())) }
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
    p.left(x + 4., 837., 18., GRAY, format!("of {max}"));
    x += 56.;
    if s.block > 0 {
        p.glyph(Icon::Shield, x + 14., 834., 32., 32., TEAL, 1.);
        p.left(x + 34., 833., 22., TEAL, s.block);
        x += 62.;
    }
    for (on, icon, name, text) in [
        (f.poison > 0, "venom", "Venom", format!("You lose 1 HP a turn, {} more.", f.poison)),
        (f.drain > 0, "dust", "Dust", format!("{} AP less next turn.", f.drain)),
    ] {
        if !on { continue }
        p.badge(icon, x + 14., 833., 26., WHITE);
        if p.inside(x + 14., 833., 30., 30.) { p.tip = Some((name.into(), text)) }
        x += 34.;
    }
    p.bar(260., 864., 252., 14., kept as f32 / max as f32, (if play { hp as f32 } else { s.hero.lag }) / max as f32, 0xd8483c);
    // How far the next level is.
    let (need, burst) = (hero.need() as f32, (1. - s.ripe / 0.8).max(0.));
    let grown = s.purse >= need;
    p.bar(260., 882., 252., 4. + 7. * burst, (s.purse / need).min(1.), (s.xp as f32 / need).min(1.), if burst > 0. { blend(GOLD, WHITE, burst) } else { GOLD });
    p.glow(260., 882., 420., GOLD, burst * 0.9);
    if p.inside(260., 874., 264., 40.) {
        p.tip = Some((format!("Level {}", hero.level), if grown { "A new card waits for you at home.".into() } else { format!("{} of {} XP. A level brings a card after the hunt.", s.xp, hero.need()) }));
    }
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
    // Up to three stand in one row, more in two.
    let wide = if n > 3 { (n + 1) / 2 } else { n };
    let left = row.first().map_or(600., |r| r.1 - r.2 * 0.5) - 22.;
    for i in 0..n {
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
            _ if tool => play,
            Some(u) => !u.sent && !u.dazed && s.ap > 0,
            None => s.rest.get(i).copied().unwrap_or(0) == 0 && f.cost(i) <= s.ap,
        };
        let y = Y - if on || over && ready { 5. } else { 0. };
        if on || over { p.glow(x, y, w * 2.2, if beast.is_some() { TEAL } else { GOLD }, if on { 0.75 } else { 0.35 }) }
        p.rect(x, y, w - 4., w - 4., if beast.is_some() { 0x16323a } else { INK }, 1.);
        let dim = if ready { WHITE } else { 0x57636c };
        let slot = if on { WHITE } else if !ready { 0x7f7a70 } else if beast.is_some() { 0xbfeee6 } else { 0xe8dcc4 };
        let key = if tool { ["Z", "X", "C"][(i - TOOL).min(2)].to_string() } else { digit += 1; digit.to_string() };
        let tip: (String, String);
        if tool {
            let t = f.hero.tools[i - TOOL];
            p.pic(&crate::village::tool_pic(t), x, y, w - 6., w - 6., if play { WHITE } else { 0xb0b0b0 }, 1.);
            tip = (t.name().into(), format!("{} Used up, costs no AP.", t.text()));
        } else if let Some(u) = beast {
            let (sheet, size) = wear(&u.hunter, p.art);
            let fig = Puppet { sheet, x, y: y + w * 0.36, h: size * w * 0.0066, face: 1., grey: if ready { 0. } else { 0.8 }, tint: if ready { WHITE } else { 0x7a858c }, t: g.now + x, breath: (g.now * 2.2 + x).sin() * 0.025, ..default() };
            dressed(p, &fig, &u.hunter, false);
            tip = (format!("{}, your {}", u.hunter.name, u.hunter.body.name().to_lowercase()), "For 1 AP it goes where you point and marks its best blow for the end of the turn. It never aims at you.".into());
        } else {
            p.pic(&format!("icons/{}", skill_icon(skills[i].skill)), x, y, w - 4., w - 4., dim, 1.);
            tip = (skills[i].skill.name().into(), describe(f, i));
        }
        p.pic("ui/slot", x, y, w * 1.18, w * 1.18, slot, 1.);
        let k = w / 74.;
        if !tool {
            let cost = if beast.is_some() { 1 } else { f.cost(i) };
            for c in 0..cost { p.pic("ui/gem", x + (c as f32 - (cost - 1) as f32 * 0.5) * 20. * k, y + 38. * k, 24. * k, 24. * k, if ready { WHITE } else { 0x8a8a8a }, 1.) }
        }
        if !tool && beast.is_none() {
            let rest = s.rest.get(i).copied().unwrap_or(0);
            let hurts = f.dealt(i);
            if rest > 0 { p.loud(x, y, 40., MILK, 1., rest) } else if hurts > 0 {
                p.glyph(Icon::Dot, x + 32. * k, y - 32. * k, 32., 32., 0x05090d, 0.92);
                p.cap(x + 32. * k, y - 33. * k, 21., if ready { BONE } else { 0x8a949a }, hurts);
            }
            // What it has from your gear and your beast.
            for (j, g) in skills[i].gifts.into_iter().flatten().enumerate() { p.badge(gift_icon(g), x + [33., -33.][j.min(1)] * k, y + 20. * k, 28. * k, if ready { WHITE } else { 0x7a858c }) }
        }
        p.key(x - w * 0.45, y - w * 0.45, &key);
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
            0 => ("No harm".to_string(), TEAL),
            n => (format!("{}", hp - n), if n < 0 { 0xa7e58a } else { CORAL }),
        };
        let change = !next.dead && !next.done && next.loss != 0;
        let w = if change { 150. } else { 40. + text.len() as f32 * 11.5 };
        pill(p, vec2(1475., 808.), w, 36., c);
        if change {
            p.pic("ui/heart", 1475. - 50., 808., 24., 24., WHITE, 1.);
            p.cap(1475. - 19., 807., 23., MILK, hp);
            p.arrow(1475. + 10., 808., 19., 0., MILK, 0.9);
            p.cap(1475. + 42., 807., 26., c, text);
        } else { p.cap(1475., 807., 21., c, text) }
        if next.drain > 0 { p.loud(1475., 776., 19., 0xcdb0ff, 1., format!("{} AP less next turn", next.drain)) }
    } else {
        p.hot = p.hot.filter(|c| *c != Cmd::No("Wait."));
        p.rect(1475., 852., 222., 66., INK, 0.45);
    }
    // Home, whenever you like.
    if f.leaves() && s.over.is_none() {
        let won = f.quest == Quest::Won;
        let go = if play { Cmd::Leave } else { Cmd::No("Wait.") };
        if won {
            p.glow(1258., 854., 280., GOLD, 0.3 + 0.12 * (g.now * 3.).sin());
            p.button(1258., 854., 172., 60., "Go home", go, true);
        } else {
            let over = p.hit(1260., 854., 124., 48., go);
            p.cap(1260., 854., 20., if over { BONE } else { GRAY }, "Turn back");
            p.rect(1260., 869., 92., 1.5, if over { GOLD } else { 0x4d5b5f }, 1.);
            if over { p.tip = Some(("Turn back".into(), "Go home without the prize. Whoever is still alive will be older.".into())) }
        }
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

/// One line of numbers and one line of words.
fn describe(f: &Fight, i: usize) -> String {
    let known = f.skills()[i];
    let (k, n) = (known.skill, f.dealt(i));
    let mut v = format!("{} AP. ", f.cost(i));
    if n > 0 { v += &format!("{n} damage. ") }
    if known.range() > 2 { v += &format!("Reaches {} hexes. ", known.range()) }
    v += k.text();
    for g in known.gifts.into_iter().flatten() { v += &format!("\n{}: {}", g.name(), g.graft()) }
    match f.hero.rest(k) { 0 => {} 1 => v += "\nReady again next turn.", n => v += &format!("\nReady again after {n} turns.") }
    v
}
pub fn portrait(p: &mut Canvas, class: usize, x: f32, y: f32, s: f32) {
    p.glyph(Icon::Dot, x, y, s * 0.86, s * 0.86, 0x12313c, 1.);
    let c = vec2(256. + 512. * class as f32, 246.);
    p.stamp("art/lineages", Some(Rect::from_center_size(c, Vec2::splat(400.))), x, y - s * 0.01, s * 0.66, s * 0.66, 0., WHITE, 1.);
    p.pic("ui/ring", x, y, s, s, WHITE, 1.);
}

/// What it will do when the turn ends, in one line.
fn intent(f: &Fight, then: &Fight, omen: &Omen, u: &Unit) -> (String, u32) {
    if then.unit(u.id()).is_none_or(|u| u.hp <= 0) { return ("This brings it down.".into(), GOLD) }
    let Some(b) = u.blow.filter(|_| !u.dazed) else {
        return (if u.dazed { "Stunned. It does nothing tonight." } else { "It only watches tonight." }.into(), GRAY);
    };
    let n = f.force(u, b);
    let what = match b.skill {
        _ if u.rages() => return (format!("{}. {}", u.hunter.body.rage().0, u.hunter.body.rage().1), CORAL),
        None if u.hunter.range() > 1 => format!("Shoots for {n}"),
        None => format!("Bites for {n}"),
        Some(Skill::Pounce) => format!("Leaps and lands for {n}"),
        Some(Skill::Quake) => format!("Shakes the ground around it for {n}"),
        Some(Skill::Dust) => "Blows dust, and whoever it hits is stunned".into(),
        Some(Skill::Charge) => format!("Charges down the line for {n}"),
        Some(Skill::Tongue) => "Drags somebody in with its tongue".into(),
        Some(Skill::Blaze) => format!("Sets the line on fire for {n}"),
        Some(k) => k.name().into(),
    };
    match omen.blows.get(&u.id()) {
        Some(n) if !u.friend => (format!("{what}. You lose {n} HP."), CORAL),
        _ if omen.dies.iter().any(|d| d.0 == u.id()) => ("It falls before the night is over.".into(), GOLD),
        _ if omen.hits.contains(&u.id()) => (format!("{what}. It hits one of its own."), GOLD),
        _ if u.friend => (format!("{what}."), TEAL),
        _ => (format!("{what}. Nobody stands there."), TEAL),
    }
}
/// Its weak spot still counts: nothing else it has learned makes up for it.
fn flawed(h: &Hunter, g: Gift) -> bool { g.weak().is_none_or(|w| h.takes(w) == 2) }
/// The beast under the cursor: who it is, what it has learned, what hurts it, and what it will do tonight.
pub(super) fn card(p: &mut Canvas, f: &Fight, then: &Fight, omen: &Omen, u: &Unit) {
    const W: f32 = 384.;
    let h = &u.hunter;
    let gifts: Vec<Gift> = h.gifts().collect();
    let (does, c) = intent(f, then, omen, u);
    let (does, texts) = (wrap(&does, 36), gifts.iter().map(|g| wrap(g.text(), 34)).collect::<Vec<_>>());
    // What it has learned can make up for every weak spot. Then it says so.
    let hard = !gifts.iter().any(|&g| flawed(h, g));
    let tall = 96. + 30. * hard as i32 as f32 + gifts.iter().zip(&texts).map(|(&g, t)| 49. + 21. * t.len() as f32 + 30. * flawed(h, g) as i32 as f32).sum::<f32>() + 30. + 24. * does.len() as f32;
    let x = if far(spot(u.at)).0.x > 1110. { W * 0.5 + 18. } else { 1582. - W * 0.5 };
    let (top, left) = (if x < 800. { 146. } else { 82. }, x - W * 0.5 + 20.);
    p.slab(x, top + tall * 0.5, W, tall);
    p.title_left(left, top + 32., if h.name.len() > 12 { 27. } else { 32. }, if u.crowned { GOLD } else { BONE }, &h.name);
    let rank = if h.body == Body::Hart { "The last hunt".into() } else { title(h) };
    p.left(left, top + 66., 18., if u.friend { TEAL } else { GRAY }, match () { _ if u.friend => format!("{rank}, yours"), _ if u.crowned && f.board.goal == Goal::Elder => format!("{rank}, the Elder"), _ => rank });
    let hp = format!("{}/{}", u.hp, u.max_hp);
    let right = x + W * 0.5 - 20. - 13.6 * hp.len() as f32;
    p.pic("ui/heart", right - 20., top + 34., 28., 28., WHITE, 1.);
    p.left(right, top + 33., 25., BONE, hp);
    let mut y = top + 96.;
    for (&g, text) in gifts.iter().zip(texts) {
        p.rect(x, y, W - 40., 1.5, 0x3b5058, 1.);
        p.badge(gift_icon(g), left + 24., y + 34., 42., WHITE);
        p.left(left + 62., y + 24., 21., GOLD, g.name());
        for (i, l) in text.iter().enumerate() { p.left(left + 62., y + 49. + 21. * i as f32, 17., MILK, l) }
        y += 49. + 21. * text.len() as f32;
        if flawed(h, g) {
            if let Some(w) = g.weak() { emblem(p, w, left + 24., y + 8., 30., 1.) }
            p.left(left + 62., y + 4., 17., 0xffb98a, g.flaw());
            y += 30.;
        }
    }
    if hard {
        p.left(left + 62., y + 4., 17., 0xffb98a, "It has no weak spot left.");
        y += 30.;
    }
    p.rect(x, y, W - 40., 1.5, 0x3b5058, 1.);
    for (i, l) in does.iter().enumerate() { p.left(left, y + 24. + 24. * i as f32, 19., c, l) }
}
/// A dark ribbon across the page with soft edges, for words that count.
pub(super) fn band(p: &mut Canvas, y: f32, h: f32, a: f32) {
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
        Outcome::Goal => ("Well hunted", if n > 0 { "The wood remembers how they died" } else { "And nobody had to die" }, GOLD),
        Outcome::Failed => ("You turn back", "Whoever lives tonight is older tomorrow", MILK),
        Outcome::Dead => ("You fall", "They carry you up the stairs", CORAL),
    };
    let ways: Vec<(Way, usize)> = WAYS.into_iter().map(|w| (w, f.dead.iter().filter(|d| d.1 == w).count())).filter(|w| w.1 > 0).collect();
    let row = !ways.is_empty() && o != Outcome::Dead;
    band(p, if row { 216. } else { 176. }, if row { 210. } else { 150. }, 0.95 * a);
    p.whisper(800., 150., 68., c, a, word);
    p.whisper(800., 218., 27., BONE, a, line);
    if !row { return }
    for (i, (w, n)) in ways.iter().enumerate() {
        let k = span(t, 0.5 + 0.18 * i as f32, 0.25);
        let x = 800. + (i as f32 - (ways.len() - 1) as f32 * 0.5) * 230.;
        if k > 0. { p.loud(x - 84., 296., 34., BONE, k, format!("{n}")) }
        emblem(p, *w, x - 36., 296., 64. * (1.4 - 0.4 * k), k);
        p.arrow(x + 14., 296., 26., 0., GOLD, k);
        if k > 0. { p.badge(gift_icon(w.gift()), x + 60., 296., 52. * k, WHITE) }
    }
}
