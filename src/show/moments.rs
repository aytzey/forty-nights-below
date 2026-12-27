//! What every event of a fight looks like, and how long the next one waits for it.
use super::{*, fx::*};
use nights_rules::Place;
use Pose::*;

const FEAR: u32 = 0xc7a4ff;
const FIRE: [u32; 3] = [0xffb04a, 0xff7a3c, 0xffe2a0];
/// HP that a Giant has more, and loses with its name.
const GIANT: i32 = 8;
/// Seconds a number or a word over one of yours stands alone before somebody else's turn begins.
pub(super) const READ: f32 = 0.45;
/// Halfway up a body.
const MIDDLE: Vec2 = vec2(0., -46.);

/// Whom an event is about.
fn about(e: &Event) -> Option<u32> {
    match *e {
        Event::Hurt { id, .. } | Event::Miss(id) | Event::Heal(id, ..) | Event::Shove(id, ..) | Event::Leap(id, _) | Event::Fear(id, _) | Event::Asleep(id) | Event::Pinned(id) | Event::Alight(id) | Event::Poison(id, _)
        | Event::Hexed(id) | Event::Set(id, _) | Event::Runs(id) | Event::Die(id) | Event::Down(id) => Some(id),
        _ => None,
    }
}
impl Show {
    /// What comes next is only another half of what happens now.
    fn next(&self, same: impl Fn(&Event) -> bool) -> bool {
        self.queue.front().is_some_and(same)
    }
    /// One event begins. Says how long the next one waits.
    pub(super) fn begin(&mut self, e: Event, f: &Fight) -> f32 {
        match e {
            Event::Round(n) => {
                self.round = n;
                self.part();
                if n > 1 { self.cue("nightfall", 0.25, 1.); return 0.05 }
                self.enter()
            }
            Event::Turn(id) => {
                let fresh = self.floats.iter().filter(|x| self.actor(x.id).is_some_and(Actor::man)).map(|x| READ - x.age).fold(0., f32::max);
                if fresh > 0. { self.queue.push_front(e); return fresh }
                (self.turn, self.since, self.rush) = (Some(id), 0., false);
                (self.chain, self.kills, self.row) = (0, 0, 0);
                self.cast.clear();
                self.part();
                let Some(a) = self.actor(id).filter(|a| !a.man()) else { return 0. };
                // The rules have no event for whoever stays where it is.
                if a.ails[2] && !a.asleep && !self.floats.iter().any(|x| x.id == id && x.text == "Pinned") { self.say(id, "Pinned", "icons/is-pinned", BONE); return 0.35 }
                0.06
            }
            Event::Walk(id, way) => {
                let charge = matches!(self.queue.front(), Some(Event::Cast(who, Deed::Trick(Trick::Charge), _)) if *who == id);
                let Some(a) = self.of(id) else { return 0. };
                let leg = if charge { 0.075 } else if a.heavy() { 0.24 } else if a.man() { 0.17 } else { 0.15 };
                a.hex = *way.last().unwrap();
                a.travel(way[1..].iter().map(|&h| spot(h)), leg, WALK);
                let steps = way.len() as f32 - 1.;
                if a.runs {
                    // Once more it looks back.
                    self.later.extend([(steps * leg + 0.05, Late::Face(id, -1.)), (steps * leg + 0.45, Late::Face(id, 1.))]);
                }
                if charge {
                    self.cue("sars", 0.4, 1.5);
                    for (i, &h) in way.iter().enumerate() { self.puff_in(leg * i as f32, DUST, spot(h) + vec2(0., 12.), (60., 170.), 0.5, 0., 0.4) }
                }
                0.
            }
            Event::Leap(id, h) => {
                let Some(a) = self.of(id) else { return 0. };
                let (from, to, was) = (a.at, spot(h), a.hex);
                let long = 0.2 + 0.035 * was.dist(h) as f32;
                a.hex = h;
                a.travel([to], long, if was.dist(h) > 1 { 105. } else { 75. });
                a.act(&[(0., Leap), (long, Rest)]);
                a.spring = 2.4;
                self.cue("swish", 0.4, 0.75);
                if self.tiles[was.idx()] == Tile::Water { self.splash(from) } else { self.puff(DUST, from + vec2(0., 10.), (50., 105.), 0.5, 0., 0.25) }
                0.
            }
            Event::Shove(id, way, crash, pulled) => self.shove(id, &way, crash, pulled),
            Event::Swap(a, b) => {
                let (x, y) = (self.at(a), self.at(b));
                for (id, to, h) in [(a, y, self.actor(b).map(|o| o.hex)), (b, x, self.actor(a).map(|o| o.hex))] {
                    if let (Some(o), Some(h)) = (self.of(id), h) { o.hex = h; o.travel([to], 0.3, 70.); o.act(&[(0., Leap), (0.3, Rest)]) }
                }
                for p in [x, y] { self.ring(0., p, 0xb796ff, 190.); self.burst(p + MIDDLE, 11, 170., &[0xc9b0ff, 0xf4e6ff], -60.) }
                0.
            }
            Event::Cast(id, deed, h) => { self.rush = false; self.cast(id, deed, h) }
            Event::Hurt { id, by, much, left, crit, half, way } => self.hurt(id, by, (much, left), crit, half, way),
            Event::Miss(id) => {
                let by = self.striker.map_or(self.at(id) + vec2(100., 0.), |s| self.at(s.0));
                let Some(a) = self.of(id) else { return 0. };
                let dir = (a.at - by).normalize_or(Vec2::X);
                (a.flash, a.flash_col, a.lunge, a.spring) = (0.4, TEAL, dir * 7., 1.4);
                let chest = a.at - vec2(0., 74.);
                // The blow goes on, but past it.
                let off = vec2(dir.x * 0.75 - dir.y * 0.4, -0.7).normalize();
                if let Some(kind) = self.look.2 { self.bolts.push(Bolt { kind, from: chest, to: chest + off * 330., age: 0., fly: 0.24, life: 0.24, whom: None }) }
                self.spray(chest, off, 14, 460., &[0xbff4ee, WHITE, TEAL]);
                self.cue("anvil", 0.45, 1.05);
                self.cue("shell", 0.4, 0.8);
                0.18
            }
            Event::Heal(id, n, left) => {
                if let Some(a) = self.of(id) { a.hp = left }
                self.count(id, n, String::new(), 0xa7e58a, false, false);
                let at = self.at(id);
                self.burst(at - vec2(0., 60.), 14, 120., &[0xa7e58a, 0xe6ffc8], -90.);
                self.cue("mote", 0.45, 1.);
                if self.next(|e| matches!(e, Event::Heal(..))) { 0. } else { 0.16 }
            }
            Event::Edge(id) => self.edge(id),
            Event::Coin(id, held) => self.toss(id, held),
            Event::Die(id) if self.actor(id).is_some_and(Actor::man) => self.lose(id),
            Event::Die(id) => self.die(id),
            Event::Down(id) => self.down(id),
            Event::Up(id) => {
                let Some(a) = self.of(id) else { return 0. };
                // It lies there. Then the other heart begins.
                a.act(&[(0., Down), (0.62, Call), (0.4, Rest)]);
                let at = a.at;
                self.alone(id, 1.75);
                // Nearer than any kill, or the camera would leave at the best moment.
                self.close_in(at, 1.4, 0.2, 1.55);
                self.cue_in(0.22, "heart", 0.8, 1.2);
                self.later.extend([(0.62, Late::Cry(id, Mood::Call, 0.6)), (0.62, Late::Shake(0.6))]);
                if let Some(u) = f.find(id) { self.later.push((0.62, Late::Grow(id, u.max / 2, u.max))) }
                self.ring(0.62, at, CORAL, 330.);
                self.burst_in(0.62, at + MIDDLE, 20, 280., &[CORAL, 0xffd2b8], -40.);
                self.word(0.62, id, "Two-hearted", GOLD, 60., 1.15);
                self.words.last_mut().unwrap().line = Wild::TwoHearted.text();
                1.75
            }
            Event::Burst(id) => {
                let at = self.at(id);
                self.part();
                self.puff(fx::VENOM, at - vec2(0., 30.), (160., 560.), 0.75, 0., 0.55);
                self.shed(0., at, vec2(0., -1.), DROP, 14, 420., 24.);
                self.burst(at - vec2(0., 30.), 34, 400., &[0xb9e45a, 0x7fae3a, 0xe6ff9a], 260.);
                self.ring(0., at, 0xb9e45a, 330.);
                self.cue("burst", 0.9, 1.);
                self.shake = self.shake.max(0.9);
                0.12
            }
            Event::Runs(id) => {
                let Some(a) = self.of(id) else { return 0. };
                (a.runs, a.look) = (true, 1.);
                a.glance.1 = 0.;
                a.hop(30.);
                a.act(&[(0., Hurt), (0.2, Leap), (0.2, Rest)]);
                let at = a.at;
                self.word(0.05, id, "Runs", TEAL, 54., 0.95);
                self.cry(id, Mood::Hurt, 0.5);
                self.puff(DUST, at + vec2(-14., 12.), (50., 130.), 0.5, 0., 0.32);
                // At nightfall they all run at once.
                if self.next(|e| matches!(e, Event::Runs(_))) { return 0.12 }
                self.close_in(at, 1.22, 0.14, 0.42);
                0.55
            }
            Event::Changes(id, w) => self.change(id, w),
            Event::Gone(id) => {
                let Some(a) = self.of(id) else { return 0. };
                // One more look at you, and off it goes.
                let old = a.heavy();
                a.gone = Some((false, -0.5));
                (a.look, a.glance.1) = (-1., 0.);
                let at = a.at;
                a.travel([at, at + vec2(300., -20.)], 0.42, if old { 14. } else { 46. });
                a.look = -1.;
                a.act(&[(0.2, Call), (0.2, Leap), (0.5, Leap)]);
                self.later.push((0.4, Late::Face(id, 1.)));
                self.alone(id, 1.25);
                self.close_in(at, 1.34, 0.2, 0.95);
                // At the end of the day they all leave at once, and one word is enough.
                let more = self.next(|e| matches!(e, Event::Gone(_)));
                if !more {
                    self.word(0.2, id, if old { "It leaves" } else { "Got away" }, BONE, 54., 1.35);
                    self.words.last_mut().unwrap().line = f.find(id).and_then(crate::battle::lesson).unwrap_or("");
                }
                self.cry(id, Mood::Happy, 0.5);
                self.cue_in(0.42, "leave", 0.6, 0.9);
                self.puff_in(0.42, DUST, at + vec2(0., 12.), (60., 160.), 0.5, 0., 0.4);
                // Two notes down.
                self.later.extend([(0.42, Late::Cue(("turned", 0.35, LADDER[2]))), (0.62, Late::Cue(("turned", 0.35, LADDER[0] * 0.5)))]);
                for a in self.units.iter_mut().filter(|a| a.man() && a.stands()) { a.glance(at + vec2(300., 0.), 1.6); a.spring = -0.9 }
                if more { 0.4 } else { 1.4 }
            }
            Event::Sight(id) => {
                let Some(a) = self.of(id) else { return 0. };
                let (at, name) = (a.at, a.beast().and_then(|b| b.wild).map_or("", Wild::name));
                // Under its feet: over its head stands who waits in this room.
                let under = at + vec2(0., a.tall() + 195.);
                self.words.push(Word { id, at: under, text: name.into(), line: "", falls: false, col: GOLD, px: 46., age: -0.08, life: 1.2 });
                // The Elder has its own entrance right after this.
                if self.actor(id).is_some_and(Actor::heavy) { return 0. }
                let Some(a) = self.of(id) else { return 0. };
                a.act(&[(0.12, Call), (0.5, Rest)]);
                a.spring = 2.4;
                self.alone(id, 0.85);
                self.close_in(at, 1.2, 0.2, 0.5);
                self.later.push((0.12, if name == Wild::Moonmad.name() { Late::Cue(("howl", 0.6, 1.)) } else { Late::Cry(id, Mood::Call, 0.5) }));
                0.9
            }
            Event::Fear(id, n) => {
                self.say(id, &format!("{n:+}"), "icons/fear", if n > 0 { FEAR } else { 0xd8fff0 });
                if let Some(a) = self.of(id) { a.fear = (a.fear + n).clamp(0, TERROR); if n > 0 { a.spring = -1.4 } }
                if self.next(|e| matches!(e, Event::Fear(..))) { return 0. }
                self.cue(if n > 0 { "ruh" } else { "mote" }, 0.35, if n > 0 { 0.8 } else { 0.9 });
                0.1
            }
            Event::Breaks(id) => {
                let Some(a) = self.of(id) else { return 0. };
                a.act(&[(0., Hurt), (0.3, Down), (0.8, Rest)]);
                a.spring = -2.4;
                let (at, line, laughs) = (a.at, a.person().map_or("", |p| p.nature.broken()), a.person().is_some_and(|p| p.nature == Nature::Joker));
                self.alone(id, 1.4);
                self.close_in(at, 1.34, 0.12, 0.9);
                self.puff(CRACK, at + vec2(0., 8.), (150., 290.), 0.7, 0., 1.1);
                self.shed(0., at, vec2(0., -1.), BARK, 8, 300., 18.);
                self.burst(at + MIDDLE, 18, 240., &[FEAR, 0x8a5cf0], 240.);
                self.word(0.05, id, "Breaks", CORAL, 64., 1.5);
                self.words.last_mut().unwrap().line = line;
                // A string snaps, then nothing. Only one of them finds it funny.
                self.cue("snap", 0.9, 1.);
                if laughs { self.later.push((0.5, Late::Cry(id, Mood::Call, 0.7))) }
                (self.stop, self.shake) = (if self.calm { 0. } else { 0.12 }, 0.8);
                1.3
            }
            Event::Rises(id) => {
                let Some(a) = self.of(id) else { return 0. };
                a.act(&[(0., Down), (0.34, Leap), (0.6, Rest)]);
                a.hop(0.);
                let at = a.at;
                self.alone(id, 1.35);
                self.close_in(at, 1.34, 0.3, 0.75);
                for i in 0..3 { self.ring(0.34 + 0.12 * i as f32, at, GOLD, 280. + 190. * i as f32) }
                self.puff_in(0.34, WHIRL, at, (180., 560.), 0.9, 0., 0.8);
                self.burst_in(0.34, at + MIDDLE, 34, 340., &[GOLD, BONE, 0xffb04a], -60.);
                self.word(0.34, id, "Rises", GOLD, 72., 1.4);
                self.cue("zafer", 0.5, 1.122);
                self.later.push((0.34, Late::Shake(0.6)));
                1.3
            }
            Event::Fires(id, Perk::Skill(Skill::Watch)) => {
                // The arrow has been on the string all the time.
                self.striker = Some((id, Deed::Skill(Skill::Shoot)));
                self.look = deeds::look(Deed::Skill(Skill::Shoot), &self.actor(id).map_or(f.units[0].kind, |a| a.kind));
                let on = self.queue.front().and_then(about);
                let wait = self.fire(id, Perk::Skill(Skill::Watch), 0.);
                self.bolts.pop();
                let Some(on) = on else { return wait };
                let to = self.at(on);
                let Some(a) = self.of(id) else { return wait };
                (a.winding, a.glance.1) = (false, 0.);
                a.toward(to);
                a.act(&[(0.1, Hit), (0.24, Rest)]);
                let hand = a.at + vec2(a.look * 34., -76.);
                let fly = Shot::Arrow.pace(hand.distance(to));
                self.bolts.push(Bolt { kind: Shot::Arrow, from: hand, to: to - vec2(0., 52.), age: -0.1, fly, life: fly, whom: None });
                self.cue_in(0.1, "ok", 0.55, 1.);
                0.1 + fly
            }
            Event::Fires(id, p) => self.fire(id, p, 0.),
            Event::Burn(all) => {
                for (i, h) in all.into_iter().enumerate() { self.later.push((0.055 * i as f32, Late::Flame(h))) }
                self.cue("burn", 0.5, 1.);
                0.1
            }
            Event::Freeze(all) => {
                for (i, h) in all.into_iter().enumerate() { self.later.push((0.035 * i as f32, Late::Ice(h))) }
                self.cue("kay-frost", 0.5, 1.);
                0.14
            }
            Event::Asleep(id) => {
                if let Some(a) = self.of(id) { a.asleep = true; a.spring = -1.6 }
                self.cast.push(id);
                self.cue("ruh", 0.4, 0.7);
                self.ail(id, "Asleep", "icons/is-asleep", FEAR, |e| matches!(e, Event::Asleep(_)))
            }
            Event::Pinned(id) => {
                if let Some(a) = self.of(id) { a.ails[2] = true }
                self.cue("latch", 0.45, 0.8);
                self.ail(id, "Pinned", "icons/is-pinned", BONE, |e| matches!(e, Event::Pinned(_)))
            }
            Event::Alight(id) => {
                if let Some(a) = self.of(id) { a.ails[0] = true }
                let at = self.at(id);
                self.burst(at + vec2(0., -20.), 14, 180., &FIRE, -240.);
                self.cue("burn", 0.4, 1.2);
                0.05
            }
            Event::Poison(id, n) => {
                if let Some(a) = self.of(id) { a.ails[1] = true }
                let at = self.at(id);
                self.puff(fx::VENOM, at - vec2(0., 60.), (50., 170.), 0.7, 0., 0.45);
                self.cue("slime", 0.3, 1.2);
                self.ail(id, &format!("Poison {n}"), "icons/is-poisoned", 0xb6ff50, |e| matches!(e, Event::Poison(..)))
            }
            Event::Hexed(id) => self.ail(id, "Hexed", "icons/is-hexed", FEAR, |e| matches!(e, Event::Hexed(_))),
            Event::Set(id, s) => {
                let at = self.at(id);
                if let Some(a) = self.of(id) { (a.flash, a.flash_col) = (0.4, if s == Skill::Roar { CORAL } else { TEAL }); a.winding |= s == Skill::Watch }
                self.say(id, "", crate::icon::skill(s), WHITE);
                match s {
                    Skill::Brace => { self.puff(WARD, at - vec2(0., 76.), (100., 190.), 1., 0., 0.6); self.ring(0., at, TEAL, 200.) }
                    _ => {}
                }
                if self.next(|e| matches!(e, Event::Set(..))) { 0. } else { 0.2 }
            }
            Event::Wakes(id) => {
                if let Some(a) = self.of(id) { a.asleep = false; a.hop(16.) }
                self.ail(id, "Wakes up", "icons/is-asleep", GRAY, |e| matches!(e, Event::Wakes(_)))
            }
            Event::Skips(id) => {
                let wet = self.actor(id).is_some_and(|a| self.tiles[a.hex.idx()] == Tile::Water);
                let still = f.find(id).is_some_and(|u| u.asleep);
                if let Some(a) = self.of(id) { a.asleep = still; a.spring = 2. }
                self.cue(if wet { "pour" } else { "fur" }, 0.5, 1.);
                // It has only just been told that it sleeps.
                if wet { self.say(id, if f.find(id).is_some_and(|u| u.wet) { "Treads water" } else { "Climbs out" }, "icons/is-frozen", 0x9fdcff) }
                else if !still || !self.floats.iter().any(|x| x.id == id && x.text == "Asleep") { self.say(id, if still { "Sleeps on" } else { "Wakes up" }, "icons/is-asleep", GRAY) }
                0.35
            }
            // Nobody cheers when one of them got away.
            Event::Over(won) => self.end(won, won && !f.units.iter().any(|u| u.away)),
            Event::Ruse(r, id) => self.name(r, id, f),
            Event::Stake(h) => self.stake(h),
        }
    }

    // ---- blows
    /// What a number comes from, in a word or two. Nothing for a plain blow: that has just been seen.
    fn why(&mut self, id: u32, by: Option<u32>, crit: bool, half: bool, way: Option<Way>) -> String {
        if !crit && by.is_some() && let Some(k) = self.against.iter().position(|a| a.0 == id) { return self.against.remove(k).1.into() }
        let Some(a) = self.actor(id) else { return String::new() };
        let is = |v: &str| a.marks.iter().any(|m| m.ends_with(v));
        let beasts = !a.man() && by.and_then(|b| self.actor(b)).is_some_and(|b| !b.man());
        let much = if a.man() { 2 } else if !beasts && self.units.iter().any(|u| u.stands() && u.person().is_some_and(|q| q.has(Part(Body::Moth, Place::Tail)))) { 4 } else { 3 };
        let what = match (by, way) {
            (None, Some(Way::Push)) => "thorns",
            (None, Some(Way::Fire)) => "burning",
            (None, Some(Way::Poison)) => "poison",
            (None, _) => "it burst",
            _ if !crit => "",
            _ if beasts => "its own kind",
            _ if a.man() => "lucky hit",
            _ if a.asleep => "asleep",
            _ if is("undertow") => "in the water",
            _ if is("pinned") => "pinned",
            // On watch, or with parts that see to it.
            _ if by.and_then(|b| self.actor(b)).is_some_and(|b| b.marks.iter().any(|m| m.ends_with("watch")) || b.person().is_some_and(|q| q.has(Part(Body::Fox, Place::Head)) || q.has(Part(Body::Toad, Place::Eyes)))) => "critical",
            _ => "lucky hit",
        };
        let hard = match what { "its own kind" | "critical" | "lucky hit" => 3.min(much), _ => much };
        let gift = a.beast().and_then(|b| WAYS.iter().find(|w| Some(**w) == if beasts { Some(Way::Kin) } else { way }).map(|w| w.answer()).filter(|&g| b.has(g)));
        [what.to_string() + &if crit { format!(" x{hard}") } else { String::new() }, if half { gift.map_or("half".into(), |g| format!("{}: half", g.name())) } else { String::new() }].into_iter().filter(|v| !v.is_empty()).collect::<Vec<_>>().join(", ")
    }
    fn hurt(&mut self, id: u32, by: Option<u32>, (much, left): (i32, i32), crit: bool, half: bool, way: Option<Way>) -> f32 {
        // Somebody else than the one who strikes: it was thrown back.
        if by.is_some_and(|b| self.striker.is_none_or(|s| s.0 != b)) {
            self.look = deeds::PLAIN;
            self.striker = by.map(|b| (b, Deed::Bite));
        }
        let mine = by.is_some() && by != Some(id);
        let from = by.filter(|_| mine).map(|b| self.at(b));
        let falls = self.queue.iter().take(3).any(|e| matches!(e, Event::Die(d) | Event::Down(d) | Event::Up(d) if *d == id));
        // The one it hits, and the ones it hits too.
        let first = !self.floats.iter().any(|x| x.sum < 0 && x.age < 0.1);
        // Nobody is as hard on a beast as another beast.
        let kin = crit && by.and_then(|b| self.actor(b)).is_some_and(|b| !b.man()) && self.actor(id).is_some_and(|a| !a.man());
        self.cast.push(id);
        let why = self.why(id, by, crit, half, way);
        let Some(a) = self.of(id) else { return 0. };
        let foe = !a.man();
        let dir = from.map_or(vec2(0., -0.3), |p| (a.at - p).normalize_or_zero());
        a.hp = left;
        // All white for a blink. Whoever falls of it is white as long as everything stands still.
        (a.flash, a.flash_col, a.sting, a.spring) = (if falls { 1.9 } else { 1.25 }, WHITE, 1., -2.4);
        if a.path.is_empty() && !(a.heavy() && !crit) {
            // Knocked back, and home again.
            a.lunge = dir * (18. + 4. * much.min(6) as f32);
            (a.goal, a.pace) = (a.lunge, 1.);
            a.lean(&[(0.07, Vec2::ZERO, 10.)]);
        }
        if !a.down() { a.act(&[(0., Hurt), (0.26, Rest)]) }
        let (at, kind, big) = (a.at, a.kind, crit || much * 2 >= a.max_hp || falls);
        let hard = much.min(6) as f32;
        let sick = by.is_none() && way == Some(Way::Poison);
        self.count(id, -much, why, if sick { 0xb9e45a } else if !foe { CORAL } else if crit { GOLD } else { BONE }, half, crit);
        if crit {
            self.ring(0., at, GOLD, 240.);
            self.burst(at + MIDDLE, 18, 300., &[GOLD, 0xfff0c0], 300.);
            self.cue("crit", 0.7, 1.);
        }
        let (.., cell, size, _, lands) = self.look;
        match (mine, way) {
            (true, _) => {
                self.mark(cell, at - dir * if cell == PIERCE { 0. } else { 24. }, dir, size * if half { 0.6 } else if crit || falls { 1.25 } else if first { 1. } else { 0.7 });
                self.cue(lands, 0.55, 1.);
                self.trace(at, dir);
            }
            (_, Some(Way::Fire)) => { self.burst(at + vec2(0., -10.), 20, 220., &FIRE, -240.); self.cue("burn", 0.5, 1.2) }
            (_, Some(Way::Poison)) => { self.puff(fx::VENOM, at - vec2(0., 60.), (50., 190.), 0.7, 0., 0.45); self.cue("slime", 0.4, 1.2) }
            _ => self.cue("bark", 0.4, 1.3),
        }
        if half {
            // The better half of it slides off.
            if let Some(p) = from { self.spray(at - vec2(0., 70.), (p - at).normalize_or_zero() - vec2(0., 0.5), 9, 360., &[TEAL, 0xd8fffa]) }
            self.cue("anvil", 0.4, 1.1);
        }
        self.focus = (Some(id), by.filter(|_| mine), if big { 0.55 } else { 0.3 });
        self.weigh(at, big);
        self.cue("thud", (0.4 + hard * 0.06).min(0.75), if foe { 1.15 - hard * 0.05 } else { 0.8 });
        let (stuff, sound, _) = stuff(&kind);
        if foe {
            self.shed(0., at, dir, stuff, 4 + hard as usize, 250. + 20. * hard, 21.);
            self.cue(sound, 0.42, 1.);
            if !falls || kin { self.cry(id, Mood::Hurt, if kin { 0.7 } else { 0.32 }) }
        } else {
            self.burst(at + MIDDLE, 9 + hard as usize, 240., &[CORAL, 0xffd2b8], 420.);
            self.cry(id, Mood::Hurt, 0.34);
        }
        self.kick(dir, if foe { 5. } else { 9. } + hard);
        if kin {
            if !self.calm { self.stop = self.stop.max(0.18) }
            self.shake = self.shake.max(0.7);
            // It meant somebody else.
            if let Some(b) = by.filter(|_| !self.later.iter().any(|l| matches!(l.1, Late::Gape(..)))) { self.later.push((0.3, Late::Gape(b, at))) }
        }
        // A blow, the shove it gives and everybody it hits are one moment. Before a great one there is a breath.
        match self.queue.front() {
            Some(Event::Shove(..) | Event::Die(_) | Event::Down(_) | Event::Wakes(_)) => 0.,
            Some(Event::Hurt { id: w, .. }) if *w != id && by.is_some() => 0.,
            Some(Event::Changes(..) | Event::Edge(_) | Event::Coin(..) | Event::Up(_)) => 0.22,
            Some(Event::Asleep(_) | Event::Pinned(_) | Event::Alight(_) | Event::Poison(..) | Event::Hexed(_) | Event::Burn(_) | Event::Freeze(_)) => 0.05,
            Some(Event::Fires(..)) => 0.16,
            _ if self.turn.and_then(|t| self.actor(t)).is_some_and(|a| !a.man()) => 0.22,
            _ => 0.12,
        }
    }
    /// A condition: its word over the body. Several at once are one moment.
    fn ail(&mut self, id: u32, text: &str, icon: &str, col: u32, same: fn(&Event) -> bool) -> f32 {
        self.say(id, text, icon, col);
        if self.next(same) { 0. } else if self.next(|e| matches!(e, Event::Hurt { .. })) { 0.05 } else { 0.16 }
    }
    fn splash(&mut self, at: Vec2) {
        self.puff(CROWN, at - vec2(0., 14.), (150., 300.), 0.62, 0., 0.45);
        self.shed(0., at, vec2(0., -1.), DROP, 12, 360., 20.);
        self.cue("plunge", 0.7, 1.);
    }
    fn shove(&mut self, id: u32, way: &[Hex], crash: Crash, pulled: bool) -> f32 {
        let (end, far) = (*way.last().unwrap(), way.len() - 1);
        let by = self.striker.map(|s| self.at(s.0));
        let from = self.striker.and_then(|s| self.actor(s.0)).map(|a| a.hex);
        let next = end.step(if far > 0 { way[far - 1].closest(end) } else { from.map_or(0, |h| h.closest(end)) });
        let what = match crash { Crash::Free => "", Crash::Water => "deep water", Crash::Pit => "the pit", Crash::Body(_) => "knocked together", Crash::Rock if next.valid() => "rock", Crash::Rock => "the border" };
        self.against = if let Crash::Body(o) = crash { vec![(id, what), (o, what)] } else if what.is_empty() { vec![] } else { vec![(id, what)] };
        let tossed = self.striker.is_some_and(|s| s.1 == Deed::Skill(Skill::Heave)) && far > 0;
        self.cast.push(id);
        let Some(a) = self.of(id) else { return 0. };
        let (was, face, to) = (a.at, a.look, spot(end));
        // Whoever can't be moved is only pressed against what is behind it.
        let dir = if far > 0 { to - spot(way[way.len() - 2]) } else { by.map_or(Vec2::X, |b| was - b) }.normalize_or(Vec2::X);
        let stopped = matches!(crash, Crash::Rock | Crash::Body(_));
        a.hex = end;
        (a.goal, a.lunge) = (Vec2::ZERO, Vec2::ZERO);
        a.reach.clear();
        let on = if stopped { dir * 40. } else { Vec2::ZERO };
        let mut path: Vec<Vec2> = way[1..].iter().map(|&h| spot(h)).collect();
        if path.is_empty() { path.push(to) }
        *path.last_mut().unwrap() += on;
        // Over the shoulder is a longer way than along the ground.
        if tossed { a.travel(path, 0.3, 130.) } else { a.travel(path, if pulled { 0.1 } else { 0.075 }, 6.) }
        a.look = face;
        a.act(&[(0., Hurt), (0.3, Rest)]);
        self.cue("kay", 0.35, if tossed { 0.7 } else { 1. });
        self.puff(DUST, was + vec2(0., 16.), (50., 120.), 0.5, 0., 0.3);
        if crash == Crash::Free && !tossed { return 0. }
        self.slam = Some(Slam { id, crash, to, dir });
        0.02
    }
    /// The moment a body meets what stopped it.
    pub(super) fn meet(&mut self, s: Slam) {
        let Some(a) = self.of(s.id) else { return };
        a.lunge = a.at - s.to;
        (a.goal, a.pace, a.at, a.last) = (a.lunge, 1., s.to, a.at);
        a.lean(&[(0.02, Vec2::ZERO, 11.)]);
        (a.stretch, a.spring) = (-0.16, -1.5);
        let touch = s.to + s.dir * 60.;
        // Each body of a row falls against the next a little higher, like stones on a board.
        self.row += 1;
        let up = 1. + 0.16 * (self.row - 1).min(4) as f32;
        match s.crash {
            Crash::Water => {
                self.splash(s.to);
                self.ring(0., s.to, 0x9fdcff, 260.);
                self.ring(0.14, s.to, 0x9fdcff, 340.);
                self.kick(vec2(0., 1.), 8.);
                self.weigh(s.to, false);
            }
            // The dark closes over it.
            Crash::Pit => {
                self.puff_in(0.26, SMOKE, s.to - vec2(0., 10.), (70., 190.), 0.8, 0., 0.6);
                self.burst_in(0.26, s.to, 14, 170., &[0x2a3b4a, 0x6d8aa0], 500.);
                self.cue("pit", 0.7, 1.);
            }
            Crash::Free => {
                self.puff(DUST, s.to + vec2(0., 10.), (90., 210.), 0.5, 0., 0.4);
                self.cue("dus", 0.6, 1.);
                self.kick(vec2(0., 1.), 8.);
            }
            Crash::Rock | Crash::Body(_) => {
                self.jolt = (s.to + s.dir * 126., s.dir, 0.);
                self.puff(DUST, touch + vec2(0., 16.), (80., 180.), 0.55, 0., 0.36);
                let body = if let Crash::Body(id) = s.crash { Some(id) } else { None };
                self.mark(SHOCK, touch, s.dir, if body.is_some() { 330. } else { 270. });
                if let Some(o) = body.and_then(|id| self.of(id)) {
                    // Whoever was in the way feels it too.
                    o.lunge = s.dir * 34.;
                    (o.goal, o.pace) = (o.lunge, 1.);
                    o.lean(&[(0.06, Vec2::ZERO, 9.)]);
                } else {
                    self.shed(0., touch, -s.dir, BARK, 6, 280., 17.);
                }
                self.cue("slam", 0.8, if body.is_some() { 0.85 } else { 1. } * up);
                self.kick(s.dir, 11.);
                self.weigh(touch, true);
                // A wall doesn't give.
                if body.is_none() {
                    self.cue("stone", 0.5, 0.9);
                    self.shake = self.shake.max(0.6);
                    if !self.calm { self.stop = self.stop.max(0.14) }
                }
            }
        }
    }

    // ---- who falls
    /// Everybody looks when one falls. Its kin jump.
    fn startle(&mut self, id: u32) {
        let Some((at, body)) = self.actor(id).and_then(|a| Some((a.at, a.beast()?.body))) else { return };
        let mut kin = None;
        for a in self.units.iter_mut().filter(|a| a.stands() && a.id != id && !a.asleep) {
            let same = a.beast().is_some_and(|b| b.body == body);
            if same { kin = Some(a.id) }
            a.glance(at, if same { 1.5 } else { 0.8 });
            if !a.man() { a.hop(if same { 26. } else { 9. }) }
        }
        self.cry(id, Mood::Hurt, 0.5);
        if let Some(kin) = kin { self.cry(kin, Mood::Call, 0.35) }
    }
    fn die(&mut self, id: u32) -> f32 {
        let from = self.striker.filter(|s| s.0 != id).map(|s| self.at(s.0));
        let slammed = self.jolt.2 < 0.3;
        let pit = self.actor(id).is_some_and(|a| self.tiles[a.hex.idx()] == Tile::Pit);
        let Some(a) = self.of(id) else { return 0. };
        a.hp = 0;
        // It burns away once it lies there.
        let old = a.heavy();
        a.gone = Some((true, if pit { -0.2 } else if old { -1.7 } else { -0.24 }));
        a.act(if old { &[(0., Hurt), (0.3, Call), (0.65, Down)] } else { &[(0., Hurt), (0.2, Down)] });
        a.spring = -2.4;
        let (at, face, wild) = (a.at, a.look, a.beast().and_then(|b| b.wild));
        if pit {
            // Straight down, and the edge closes over it.
            a.deep = 2.;
            a.act(&[(0., Hurt)]);
        } else if let Some(from) = from.filter(|_| !slammed && !old) {
            // The blow carries it off its feet, but never out of the picture.
            let to = a.at + (a.at - from).normalize_or_zero() * 110.;
            a.travel([near(far(to).0.clamp(vec2(90., 390.), vec2(1510., 740.)))], 0.3, 58.);
        }
        a.look = face;
        self.kills += 1;
        let n = self.kills.min(6);
        self.weigh(at, true);
        self.focus = (Some(id), self.striker.map(|s| s.0), 0.55);
        if old {
            // A whole evening was about this one. It cries out, it sways, it falls, and then it takes its time to burn.
            const FALL: f32 = 0.95;
            let name = self.actor(id).and_then(Actor::beast).map_or(String::new(), Beast::name);
            self.alone(id, FALL + 1.9);
            self.close_in(at, 1.6, 0.5, FALL + 1.35);
            self.stop = if self.calm { 0. } else { 0.2 };
            if let Some(a) = self.of(id) { a.lean(&[(0.15, vec2(26., 0.), 5.), (0.35, vec2(-22., 0.), 5.), (0.35, Vec2::ZERO, 9.)]) }
            self.cue_in(0.12, "heart", 0.9, 0.9);
            self.cue_in(0.6, "heart", 0.7, 0.75);
            self.later.push((0.3, Late::Cry(id, Mood::Call, 0.8)));
            // It lies there, and the whole valley lights up.
            self.later.push((FALL + 0.3, Late::Shake(1.4)));
            self.cue_in(FALL + 0.3, "slam", 0.8, 0.5);
            self.cue_in(FALL + 0.3, "long-bell", 0.6, 1.);
            self.puff_in(FALL + 0.3, DUST, at + vec2(0., 12.), (160., 420.), 0.5, 0., 0.6);
            for i in 0..3 { self.ring(FALL + 0.35 + 0.13 * i as f32, at, GOLD, 420. + 420. * i as f32) }
            self.burst_in(FALL + 0.35, at + MIDDLE, 44, 620., &[GOLD, 0xfff0c0, 0xffb04a], -60.);
            self.word(FALL + 0.35, id, name, GOLD, 76., 1.55);
            self.words.last_mut().unwrap().line = "leads this wood no more";
            self.startle(id);
            return FALL + 1.9;
        }
        self.cue("dus", 0.5, 1.);
        self.cue(match wild { Some(Wild::Glass) => "glass", Some(Wild::Golden) => "coin", _ => "" }, 0.8, 1.);
        if !pit { self.puff_in(0.3, DUST, at + vec2(0., 10.), (90., 220.), 0.5, 0., 0.45) }
        self.burst(at + MIDDLE, 14 + 6 * n, 280. + 40. * n as f32, &[BONE, GOLD, WHITE], -80.);
        self.startle(id);
        // Each kill of a turn rings one note higher.
        self.cue("short-bell", 0.3 + 0.06 * n as f32, LADDER[n - 1]);
        if n > 1 { self.ring(0., at, GOLD, 200. + 50. * n as f32) }
        // The dark has it before anybody puts a name to it.
        if pit { 0.4 } else if self.next(|e| matches!(e, Event::Burst(_))) { 0.3 } else { 0.14 }
    }

    // ---- the great moments
    /// Something with a name has happened. The first time in a fight nothing moves for half a second, then the name stands over the board.
    /// After that it is only a word over whoever did it.
    fn name(&mut self, r: Ruse, id: u32, f: &Fight) -> f32 {
        if self.found.contains(&r) {
            if self.floats.iter().any(|x| x.id == id && x.text == r.name()) { return 0. }
            self.say(id, r.name(), crate::icon::ruse(r), GOLD);
            self.cue("turned", 0.3, 1.);
            return 0.1;
        }
        self.found.push(r);
        let Some(who) = f.find(id).map(|u| u.kind) else { return 0. };
        self.cast.push(id);
        // The click before was meant for the blow. The next one hurries this.
        (self.rush, self.stop) = (false, HUSH);
        self.push.age = self.push.age.max(self.push.rise + self.push.hold);
        self.stamp = Some(Stamp { ruse: r, who, age: 0. });
        self.cue("heart", 0.35, 1.);
        self.cue_in(0.01, "zafer", 0.6, 1.);
        self.later.push((0.01, Late::Shake(0.5)));
        STAMP - HUSH
    }
    /// Three stakes come up out of the ground, crossed, and thorns with them.
    pub(super) fn stake(&mut self, h: Hex) -> f32 {
        if self.tiles[h.idx()] == Tile::Thorn { return 0. }
        self.tiles[h.idx()] = Tile::Thorn;
        self.stakes.push((h, 0.));
        self.puff(DUST, spot(h) + vec2(0., 10.), (70., 170.), 0.5, 0., 0.45);
        self.shed(0., spot(h) + vec2(0., 20.), vec2(0., -1.), BARK, 7, 260., 15.);
        self.cue("dig", 0.6, 1.);
        0.3
    }
    /// The Elder of this wood steps up before anything else happens.
    fn enter(&mut self) -> f32 {
        let Some(a) = self.units.iter_mut().find(|a| a.heavy()) else { return 0.05 };
        a.act(&[(0.36, Call), (0.7, Rest)]);
        let (id, at) = (a.id, a.at);
        self.alone(id, 1.2);
        self.close_in(at, 1.26, 0.4, 0.75);
        self.later.extend([(0.36, Late::Cry(id, Mood::Call, 0.8)), (0.4, Late::Shake(1.1))]);
        for i in 0..3 { self.ring(0.38 + 0.12 * i as f32, at, GOLD, 360. + 260. * i as f32) }
        self.cue_in(0.36, "sars", 0.6, 0.7);
        1.25
    }
    /// Something grows on it, now. The fight holds its breath.
    fn change(&mut self, id: u32, w: Wild) -> f32 {
        const BREAK: f32 = 0.9;
        /// Seconds the new body stands in the light, and the first of them belong to the sparks.
        const LIGHT: f32 = 1.6;
        let Some(a) = self.of(id) else { return 0. };
        let (at, old) = (a.at, stuff(&a.kind).0);
        let mut kind = a.kind;
        if let Kind::Beast(b) = &mut kind { b.wild = Some(w) }
        a.bloom = Some((-BREAK, kind));
        a.script.clear();
        a.glance.1 = 0.;
        let more = if w == Wild::Giant { GIANT } else { 0 };
        let max = a.max_hp + more;
        let hp = (a.hp + more + 5).min(max);
        let healed = hp - more - a.hp;
        // Behind its tail, or where there is room.
        let beside = vec2(90. + 0.5 * a.tall() * if w == Wild::Giant { HUGE } else { 1. }, -50.) * vec2(if at.x > 1300. { -1. } else { 1. }, 1.);
        self.later.push((BREAK, Late::Grow(id, hp, max)));
        self.part();
        self.alone(id, BREAK + LIGHT);
        self.close_in(at, 1.8, 0.6, BREAK + LIGHT - 0.6);
        // Every change has its own light and its own voice.
        let (col, voice) = match w {
            Wild::Swollen => (0xb9e45a, "slime"),
            Wild::TwoHearted => (CORAL, "heart"),
            Wild::Leeching => (0xff4a3a, "slurp"),
            Wild::Glass => (0xa8ecff, "glass"),
            _ => (GOLD, ""),
        };
        // The painted sound breaks open after just as long.
        self.cue("evolve", 0.7, 1.);
        self.cue_in(BREAK + 0.05, voice, 0.7, 1.);
        self.puff(DUST, at + vec2(0., 10.), (60., 150.), 0.5, 0., 0.5);
        self.ring(BREAK, at, col, 520.);
        self.ring(BREAK + 0.1, at, BONE, 340.);
        self.puff_in(BREAK, WHIRL, at - vec2(0., 20.), (160., 520.), 0.8, 0., 0.7);
        self.burst_in(BREAK, at + MIDDLE, 40, 520., &[col, BONE, col], 120.);
        self.shed(BREAK, at, vec2(0., -1.), old, 14, 460., 26.);
        // It lands, and everybody knows.
        self.later.extend([(BREAK + 0.27, Late::Shake(0.9)), (BREAK + 0.12, Late::Cry(id, Mood::Call, 0.7))]);
        self.cue_in(BREAK + 0.27, "slam", 0.5, 0.7);
        self.puff_in(BREAK + 0.27, DUST, at + vec2(0., 12.), (90., 240.), 0.5, 0., 0.45);
        self.word(BREAK + 0.08, id, w.name(), GOLD, 74., LIGHT);
        self.words.last_mut().unwrap().line = w.text();
        self.floats.push(Float { id, sum: healed, at: at + beside, line: 0, go: vec2(0., -26.), text: format!("+{healed}"), why: String::new(), icon: Some("ui/heart".into()), half: false, col: 0xa7e58a, px: 40., age: -(BREAK + 0.35), life: 1.1 });
        for a in self.units.iter_mut().filter(|a| a.id != id && a.stands()) {
            a.lean(&[(BREAK + 0.02, (a.at - at).normalize_or_zero() * 16., 24.), (0.3, Vec2::ZERO, 7.)]);
        }
        BREAK + LIGHT
    }
    /// 0 HP, and still on their feet.
    fn edge(&mut self, id: u32) -> f32 {
        let Some(a) = self.of(id) else { return 0. };
        a.hp = 0;
        a.act(&[(0., Hurt), (0.14, Down), (0.6, Rest)]);
        let at = a.at;
        self.alone(id, 1.);
        self.close_in(at, 1.34, 0.1, 0.62);
        self.ring(0., at, CORAL, 300.);
        self.ring(0.42, at, CORAL, 220.);
        self.word(0.06, id, "On the Edge", CORAL, 60., 1.15);
        self.cue("heart", 0.9, 1.);
        self.cue("gece", 0.35, 1.2);
        (self.stop, self.shake) = (if self.calm { 0. } else { 0.1 }, 0.7);
        0.92
    }
    /// Hurt on the Edge. The lamp flickers.
    fn toss(&mut self, id: u32, held: bool) -> f32 {
        const FLICKER: f32 = 0.6;
        // Hit again at once: only the last flicker counts.
        if self.queue.iter().take_while(|e| !matches!(e, Event::Cast(..) | Event::Turn(_) | Event::Round(_))).any(|e| matches!(e, Event::Coin(o, _) if *o == id)) { return 0. }
        let Some(a) = self.of(id) else { return 0. };
        a.act(&[(0., Down), (if held { FLICKER } else { 9. }, Rest)]);
        let at = a.at;
        self.coin = Some((id, held, 0.));
        self.alone(id, if held { FLICKER + 0.5 } else { FLICKER + 0.3 });
        self.close_in(at, 1.42, 0.16, if held { 0.75 } else { 1. });
        self.cue("heart", 0.9, 1.15);
        self.cue("coin", 0.5, 1.1);
        if !held {
            self.cue_in(FLICKER, "snuff", 0.8, 0.9);
            self.puff_in(FLICKER, SMOKE, at - vec2(0., 210.), (30., 110.), 1., 0., 0.6);
            return FLICKER + 0.2;
        }
        self.cue_in(FLICKER, "lamp", 0.7, 1.);
        self.ring(FLICKER, at, GOLD, 300.);
        self.burst_in(FLICKER, at - vec2(0., 210.), 20, 200., &[GOLD, BONE, 0xffb04a], -60.);
        self.word(FLICKER, id, "Holds on", GOLD, 56., 1.);
        FLICKER + 0.5
    }
    /// Out of this fight. The knees give way, then all of the body: it lies there and breathes.
    fn down(&mut self, id: u32) -> f32 {
        const KNEES: f32 = 0.42;
        let Some(a) = self.of(id) else { return 0. };
        a.hp = 0;
        (a.gone, a.lies, a.deep) = (Some((true, 0.)), true, 0.);
        a.act(&[(0., Down), (KNEES, Rest)]);
        let (at, name) = (a.at, a.person().map_or("", |p| p.name()));
        self.alone(id, 1.25);
        self.close_in(at, 1.34, 0.2, 0.85);
        self.cry(id, Mood::Hurt, 0.5);
        self.cue_in(KNEES + 0.17, "thud", 0.7, 0.7);
        self.puff_in(KNEES + 0.17, DUST, at + vec2(0., 12.), (90., 230.), 0.5, 0., 0.5);
        self.later.push((KNEES + 0.17, Late::Shake(0.45)));
        self.word(0.3, id, format!("{name} is down"), CORAL, 58., 1.25);
        1.2
    }
    /// One of yours is dead. Nothing shakes, nothing flies.
    fn lose(&mut self, id: u32) -> f32 {
        let Some(a) = self.of(id) else { return 0. };
        a.hp = 0;
        a.slow = 3.2;
        a.gone = Some((true, -0.7));
        a.script.clear();
        let (at, name) = (a.at, a.person().map_or("", |p| p.name()));
        self.alone(id, 2.3);
        // Very slowly nearer.
        self.push.age = 9.;
        self.close_in(at, 1.5, 1.7, 0.4);
        self.cue_in(0.1, "long-bell", 0.55, 0.75);
        self.cue_in(0.75, "dus", 0.35, 0.8);
        self.word(0.5, id, format!("{name} is gone"), BONE, 58., 2.2);
        self.graves.push(at);
        for a in self.units.iter_mut().filter(|a| a.man() && a.stands()) { a.spring = -1. }
        2.3
    }
    fn end(&mut self, won: bool, cheer: bool) -> f32 {
        self.over = Some((won, 0.));
        self.part();
        if cheer {
            self.cue("zafer", 0.5, 1.);
            for (i, a) in self.units.iter_mut().filter(|a| a.man() && a.stands()).enumerate() {
                a.act(&[(0.1 + 0.12 * i as f32, Leap), (0.34, Rest)]);
                a.look = 1.;
                self.rings.push(Ring { at: a.at, col: GOLD, size: 240., age: -0.1 - 0.12 * i as f32 });
            }
        } else if won {
            self.cue("lamp", 0.5, 0.8);
            for a in self.units.iter_mut().filter(|a| a.man() && a.stands()) { a.glance(a.at + vec2(400., 0.), 3.); a.spring = -0.9 }
        } else {
            self.cue("fall", 0.55, 1.);
        }
        0.4
    }

    // ---- what fires
    /// A part speaks up: it pops out of the body with its name, and a light runs from it to whomever it touches. Each of a chain is one note higher.
    pub(super) fn fire(&mut self, id: u32, perk: Perk, late: f32) -> f32 {
        let first = !self.met.contains(&perk);
        if first { self.met.push(perk) }
        let n = self.chain.min(LADDER.len() - 1);
        self.chain += 1;
        let whom = self.queue.front().and_then(about).filter(|&w| w != id).map(|w| self.at(w));
        let Some(a) = self.of(id) else { return late };
        a.spring = 1.6;
        // This one is torn off for good.
        if perk == Perk::Part(Part(Body::Newt, Place::Tail)) && let Kind::Person(p) = &mut a.kind { p.parts[Place::Tail as usize] = None }
        let over = a.at - vec2(0., a.tall() + 60.);
        self.pops.push(Pop { id, perk, age: -late, x: 0. });
        self.cue_in(late, "turned", 0.42 + 0.05 * n as f32, LADDER[n]);
        if n > 1 { self.cue_in(late, "short-bell", 0.2 + 0.06 * n as f32, LADDER[n]) }
        let read = if first { 0.42 } else { 0.24 };
        if let Some(to) = whom {
            let fly = 0.05 + over.distance(to) / 4200.;
            self.bolts.push(Bolt { kind: Shot::Light, from: over, to: to - vec2(0., 60.), age: -(late + read - fly), fly, life: fly, whom: None });
        }
        late + read
    }
}
