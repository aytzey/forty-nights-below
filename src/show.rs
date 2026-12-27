//! What the eye sees of a fight. The rules have already moved on; this plays their events back in order.
//! Here are the clock, the camera and the small tools. What an event looks like is in show/moments.rs, what a skill or a bite looks like in show/deeds.rs.
use crate::{dress::*, field::*, kit::*, paint::*, sound::{Mood, says}};
use nights_rules::*;
use std::collections::VecDeque;

mod actor;
pub use actor::Actor;
mod deeds;
use deeds::Look;
mod moments;
mod signs;
pub use signs::*;
#[cfg(test)]
mod tests;

/// The small bounce of a step. Leaps go higher, shoves lower.
const WALK: f32 = 9.;
const HOP: f32 = 0.24;
/// A sound, how loud and how fast.
pub type Cue = (&'static str, f32, f32);
/// Damage from which on a number is larger than all others.
const GREAT: i32 = 15;
/// The strings of the music: D, F, G, A, C, D. What belongs together climbs them.
const LADDER: [f32; 6] = [1., 1.189, 1.335, 1.498, 1.782, 2.];

/// What flies off a body when it is hit, what that sounds like, and how deep its voice is.
fn stuff(k: &Kind) -> (u8, &'static str, f32) {
    match k {
        Kind::Person(_) => (fx::LEAF, "fur", 1.),
        Kind::Beast(b) => [(fx::FUR, "fur", 1.25), (fx::SHELL, "shell", 0.62), (fx::WING, "wing", 1.7), (fx::BARK, "bark", 0.7), (fx::DROP, "slime", 0.55), (fx::EMBER, "spark", 1.1)][b.body as usize],
    }
}

/// The camera goes in on something, stays and comes back.
struct Dolly {
    from: (Vec2, f32),
    to: (Vec2, f32),
    /// Seconds in, there, and since it began.
    rise: f32,
    hold: f32,
    age: f32,
}
/// Seconds the camera takes to come back.
const BACK_OUT: f32 = 0.24;

/// What comes a little later.
enum Late {
    Cue(Cue),
    Cry(u32, Mood, f32),
    Shake(f32),
    /// It turns round: 1 to the right.
    Face(u32, f32),
    Flame(Hex),
    Ice(Hex),
    /// HP and most HP of somebody who has become somebody else.
    Grow(u32, i32, i32),
    /// It sees what it has done to one of its own, over there.
    Gape(u32, Vec2),
}
/// Somebody pushed who is about to hit something.
struct Slam {
    id: u32,
    crash: Crash,
    to: Vec2,
    dir: Vec2,
}

/// Seconds of nothing before the name of a trick, until the fight goes on, and until the name has been read.
const HUSH: f32 = 0.5;
const STAMP: f32 = 1.2;
const SEEN: f32 = 2.2;
/// A trick that has just been found: its name stands over the board.
pub struct Stamp {
    pub ruse: Ruse,
    pub who: Kind,
    pub age: f32,
}

/// The name of a trick comes when everything it did has been seen: behind the falls and pushes, before the next deed.
fn told(events: Vec<Event>) -> Vec<Event> {
    let (mut all, mut names) = (vec![], vec![]);
    for e in events {
        // Whoever is lured through thorns gets its name before it walks.
        let walks = matches!(names.last(), Some(Event::Ruse(Ruse::Feint, _)));
        let next = match e { Event::Walk(..) => !walks, _ => matches!(e, Event::Round(_) | Event::Turn(_) | Event::Cast(..) | Event::Swap(..) | Event::Set(..) | Event::Runs(_) | Event::Changes(..) | Event::Gone(_) | Event::Skips(_) | Event::Over(_)) };
        if next { all.append(&mut names) }
        if matches!(e, Event::Ruse(..)) { names.push(e) } else { all.push(e) }
    }
    all.append(&mut names);
    all
}

pub struct Show {
    pub units: Vec<Actor>,
    queue: VecDeque<Event>,
    wait: f32,
    /// A blow holds the picture still for so long.
    stop: f32,
    /// You clicked: whatever plays now plays faster, up to the next turn or blow.
    rush: bool,
    pub floats: Vec<Float>,
    pub bolts: Vec<Bolt>,
    pub bits: Vec<Bit>,
    pub rings: Vec<Ring>,
    pub puffs: Vec<Puff>,
    pub pops: Vec<Pop>,
    pub words: Vec<Word>,
    slam: Option<Slam>,
    pub stamp: Option<Stamp>,
    /// Tricks that have had their stamp in this fight.
    found: Vec<Ruse>,
    /// Seconds since you could last do something, great moments seen since then, and how this one hurries: at once, and with each second.
    waited: f32,
    seen: Vec<std::mem::Discriminant<Event>>,
    haste: (f32, f32),
    /// Everybody this blow has touched so far, and how many bodies and walls its push has run into.
    cast: Vec<u32>,
    row: usize,
    /// Whoever is about to be hurt by what a push has thrown them against, and by what.
    against: Vec<(u32, &'static str)>,
    /// The rock that was hit last: where, which way, how long ago.
    pub jolt: (Vec2, Vec2, f32),
    /// Whose blow is landing, and how that looks.
    striker: Option<(u32, Deed)>,
    look: Look,
    /// Parts that have fired this turn, and everything that has fired in this fight.
    chain: usize,
    met: Vec<Perk>,
    /// Beasts that have died this turn.
    kills: usize,
    /// Whoever the last blow was about stands before everybody else: the one it hit, whoever struck, and how much longer.
    focus: (Option<u32>, Option<u32>, f32),
    /// The one who stands in the light while it is dark all round, and how much longer.
    lone: (u32, f32),
    /// The lamp over somebody on the Edge: whether it holds, and seconds since it began to flicker.
    pub coin: Option<(u32, bool, f32)>,
    /// Where your dead have left their lanterns.
    pub graves: Vec<Vec2>,
    later: Vec<(f32, Late)>,
    /// How dark it is around a blow, and around the one in the light.
    pub veil: f32,
    pub night: f32,
    /// The setting that spares your eyes: the camera stands still.
    pub calm: bool,
    /// Camera: a spring for blows, and a push towards a place.
    pub cam: Vec2,
    cam_v: Vec2,
    pub zoom: f32,
    /// The point of the page that stays where it is.
    pub eye: Vec2,
    push: Dolly,
    pub shake: f32,
    /// 1 while somebody else acts.
    pub dusk: f32,
    /// The ground as the eye knows it.
    pub tiles: Vec<Tile>,
    pub flames: Vec<Hex>,
    /// Stakes that have come up, and how long ago.
    pub stakes: Vec<(Hex, f32)>,
    /// Whose turn the picture is at, and the round.
    pub turn: Option<u32>,
    pub round: i32,
    /// Seconds since that turn began.
    pub since: f32,
    pub over: Option<(bool, f32)>,
    pub sounds: Vec<Cue>,
    dice: Dice,
}
impl Show {
    pub fn new(f: &Fight) -> Self {
        let mut s = Self {
            units: vec![], queue: default(), wait: 0., stop: 0., rush: false, floats: vec![], bolts: vec![], bits: vec![], rings: vec![], puffs: vec![], pops: vec![], words: vec![], slam: None, stamp: None, found: f.ruses.iter().map(|r| r.0).collect(), waited: 0., seen: vec![], haste: (1., 0.), cast: vec![], row: 0, against: vec![], jolt: (Vec2::ZERO, Vec2::ZERO, 9.),
            striker: None, look: deeds::PLAIN, chain: 0, met: vec![], kills: 0, focus: (None, None, 0.), lone: (0, 0.), coin: None, graves: vec![], later: vec![], veil: 0., night: 0., calm: false, cam: Vec2::ZERO, cam_v: Vec2::ZERO, zoom: 1.,
            eye: vec2(800., 300.), push: Dolly { from: (Vec2::ZERO, 1.), to: (Vec2::ZERO, 1.), rise: 1., hold: 0., age: 9. }, shake: 0., dusk: 0., tiles: f.board.tiles.clone(), flames: vec![], stakes: vec![], turn: None, round: 0, since: 0., over: None, sounds: vec![], dice: Dice(7),
        };
        s.sync(f);
        s
    }
    /// Makes the picture agree with the rules, whatever was or wasn't played.
    fn sync(&mut self, f: &Fight) {
        self.units.retain(|a| a.lies && f.find(a.id).is_some_and(|u| !u.up && !u.away) || a.gone.is_some_and(|g| g.1 < 1.6) || f.find(a.id).is_some_and(|u| u.up));
        for u in f.units.iter().filter(|u| u.man() && !u.up && !u.away) {
            if !self.units.iter().any(|a| a.id == u.id) { self.units.push(Actor { hp: 0, gone: Some((true, 9.)), lies: true, tilt: 1., ..Actor::new(u) }) }
        }
        for u in f.units.iter().filter(|u| u.up) {
            if !self.units.iter().any(|a| a.id == u.id && a.stands()) { self.units.push(Actor::new(u)) }
            let a = self.units.iter_mut().find(|a| a.id == u.id && a.stands()).unwrap();
            (a.hex, a.hp, a.max_hp, a.kind, a.role, a.asleep) = (u.at, u.hp, u.max, u.kind, u.role, u.asleep);
            (a.ails, a.runs, a.winding, a.bloom) = (actor::ails(u), u.runs.is_some(), u.watch, None);
            a.flies = u.flies();
            (a.marks, a.fear) = (crate::card::state(f, u).into_iter().map(|w| w.0).collect(), u.fear);
            if a.path.is_empty() { a.at = spot(u.at) }
        }
        self.graves = f.units.iter().filter(|u| u.person().is_some_and(|p| p.dead)).map(|u| spot(u.at)).collect();
        self.tiles.clone_from(&f.board.tiles);
        self.flames = Hex::all().filter(|h| f.fire[h.idx()] > 0).collect();
        (self.round, self.rush) = (f.round, false);
        if f.over.is_none() { self.turn = f.who_acts() }
        if !matches!(f.next(), Next::Other(_)) { self.waited = 0.; self.seen.clear() }
        if self.over.is_none() { self.over = f.over.map(|o| (o, 0.)) }
    }
    pub fn play(&mut self, events: Vec<Event>) {
        self.queue.extend(told(events));
    }
    /// Before the first round stakes come up where you want them.
    fn arrange(&mut self, f: &Fight) {
        for h in Hex::all().filter(|&h| f.board.tile(h) == Tile::Thorn) { self.stake(h); }
    }
    pub fn busy(&self) -> bool {
        // While the camera is close the cursor points at something else than it seems to. Once it is over, nobody has to wait for whoever still walks.
        self.over.is_none_or(|o| o.1 < 9.)
            && (!self.queue.is_empty() || self.wait > 0. || self.zoom > 1.035 || self.travelling() || self.later.iter().any(|l| matches!(l.1, Late::Flame(_) | Late::Ice(_) | Late::Grow(..))) || self.units.iter().any(|u| u.gone.is_some_and(|g| g.1 < 0.3)))
    }
    fn travelling(&self) -> bool {
        self.units.iter().any(Actor::travelling)
    }
    pub fn actor(&self, id: u32) -> Option<&Actor> {
        self.units.iter().find(|a| a.id == id)
    }
    fn of(&mut self, id: u32) -> Option<&mut Actor> {
        self.units.iter_mut().find(|a| a.id == id)
    }
    fn at(&self, id: u32) -> Vec2 {
        self.actor(id).map_or(vec2(800., 400.), |a| a.at)
    }
    /// Who is drawn over whom: from back to front, but whoever this moment is about stands before everybody.
    pub fn depth(&self, a: &Actor) -> f32 {
        let (hit, by, left) = self.focus;
        a.at.y + if self.lone.1 > 0. && self.lone.0 == a.id { 3000. } else if a.lies { -40. } else if left <= 0. { 0. } else if hit == Some(a.id) { 2000. } else if by == Some(a.id) { 1000. } else { 0. }
    }
    /// Where the light is while it is dark all round.
    pub fn light(&self) -> Vec2 {
        self.at(self.lone.0)
    }
    /// How much light somebody gets while it is dark around the others.
    pub fn glare(&self, a: &Actor) -> f32 {
        if self.stamp.is_some() && self.cast.contains(&a.id) || self.focus.2 > 0. && [self.focus.0, self.focus.1].contains(&Some(a.id)) || self.lone.0 == a.id { 1. } else { 1. - 0.75 * self.veil.max(self.night) }
    }
    /// A click hurries whatever plays.
    pub fn skip(&mut self) {
        self.rush = self.busy();
        if self.rush { self.push.age = self.push.age.max(self.push.rise + self.push.hold * 0.5) }
    }

    // ---- small tools
    fn roll(&mut self) -> f32 {
        (self.dice.draw() >> 44) as f32 / 1048576.
    }
    fn cue(&mut self, name: &'static str, loud: f32, speed: f32) {
        self.cue_in(0., name, loud, speed);
    }
    fn cue_in(&mut self, secs: f32, name: &'static str, loud: f32, speed: f32) {
        // No two blows sound the same, but a note stays a note.
        const NOTES: [&str; 13] = ["can", "dawn", "evolve", "fall", "heart", "lamp", "long-bell", "short-bell", "spare", "triumph", "turned", "yeni", "zafer"];
        if name.is_empty() { return }
        let k = if NOTES.contains(&name) { 1. } else { 0.95 + 0.1 * self.roll() };
        self.later.push((secs, Late::Cue((name, loud, speed * k))));
    }
    fn cry(&mut self, id: u32, m: Mood, loud: f32) {
        self.later.push((0., Late::Cry(id, m, loud)));
    }
    fn kick(&mut self, dir: Vec2, px: f32) {
        self.cam_v += dir * px * 55.;
    }
    fn close_in(&mut self, at: Vec2, zoom: f32, rise: f32, hold: f32) {
        let p = &self.push;
        // A small blow does not end the look at a big one.
        if self.calm || p.to.1 > zoom + 0.01 && p.age < p.rise + p.hold { return }
        // As near to the middle as the edges of the painting allow.
        let eye = ((vec2(800., 450.) - (far(at).0 - vec2(0., 60.)) * zoom) / (1. - zoom)).clamp(Vec2::ZERO, vec2(1600., 900.));
        self.push = Dolly { from: (if self.zoom < 1.01 { eye } else { self.eye }, self.zoom), to: (eye, zoom), rise, hold, age: 0. };
    }
    fn held(&self) -> bool {
        self.push.to.1 > 1.09 && self.push.age < self.push.rise + self.push.hold
    }
    /// The weight of a blow: a nudge, or a moment that everything stops for, with both of them in the picture.
    fn weigh(&mut self, at: Vec2, big: bool) {
        let by = self.striker.map_or(at, |s| self.at(s.0));
        let wide = far(by).0.distance(far(at).0);
        if big { self.close_in((by + at) * 0.5, (1150. / (wide + 480.)).clamp(1.1, 1.3), 0.07, 0.3) } else { self.close_in((by + at) * 0.5, 1.05, 0.08, 0.04) }
        self.stop = self.stop.max(if big && !self.calm { 0.1 } else { 0.045 });
    }
    /// Dark all round, and this one in the light.
    fn alone(&mut self, id: u32, secs: f32) {
        // The click before was meant for the blow, not for what came of it. The next one hurries this too.
        self.rush = false;
        self.lone = (id, secs);
        self.fade();
        let at = self.at(id);
        for a in self.units.iter_mut().filter(|a| a.id != id && a.stands()) { a.glance(at, secs) }
    }
    /// What the last blow took has been seen.
    pub fn fade(&mut self) {
        self.floats.iter_mut().for_each(|f| f.age = f.age.max(f.life - 0.3));
    }
    fn puff(&mut self, cell: u8, at: Vec2, size: (f32, f32), flat: f32, angle: f32, life: f32) {
        self.puff_in(0., cell, at, size, flat, angle, life);
    }
    #[expect(clippy::too_many_arguments)]
    fn puff_in(&mut self, secs: f32, cell: u8, at: Vec2, size: (f32, f32), flat: f32, angle: f32, life: f32) {
        self.puffs.push(Puff { cell, at, size, flat, angle, age: -secs, life, under: matches!(cell, fx::WHIRL | fx::CRACK | fx::SLASH..=fx::GROUND) });
    }
    fn ring(&mut self, secs: f32, at: Vec2, col: u32, size: f32) {
        self.rings.push(Ring { at, col, size, age: -secs });
    }
    /// The mark of a blow: one big painting for a blink, and its light on the ground.
    fn mark(&mut self, cell: u8, at: Vec2, dir: Vec2, size: f32) {
        let angle = match cell {
            fx::SLASH => dir.to_angle() + std::f32::consts::PI,
            fx::PIERCE => dir.to_angle(),
            fx::GROUND => 0.,
            _ => (self.roll() - 0.5) * 0.7,
        };
        self.puff(cell, at - vec2(0., if cell == fx::GROUND { 0. } else { 50. }), (size * 0.6, size), 1., angle, 0.3);
    }
    /// Pieces of a body that fly along with the blow and come to lie on the ground.
    #[expect(clippy::too_many_arguments)]
    fn shed(&mut self, secs: f32, at: Vec2, dir: Vec2, cell: u8, n: usize, speed: f32, size: f32) {
        for _ in 0..n {
            let (a, r, s, l) = (self.roll() - 0.5, self.roll(), self.roll(), self.roll());
            let v = Vec2::from_angle(dir.to_angle() + a * 2.1) * speed * (0.45 + 0.8 * r) - vec2(0., speed * 0.75);
            self.bits.push(Bit { at: at - vec2(0., 30.), v, col: WHITE, size: size * (0.7 + 0.7 * s), age: -secs, life: 0.55 + 0.6 * l, fall: 1250., cell: Some(cell), angle: a * 6., spin: (s - 0.5) * 22., floor: at.y + 26. * r });
        }
    }
    fn burst(&mut self, at: Vec2, n: usize, speed: f32, col: &[u32], fall: f32) {
        self.burst_in(0., at, n, speed, col, fall);
    }
    fn burst_in(&mut self, secs: f32, at: Vec2, n: usize, speed: f32, col: &[u32], fall: f32) {
        for i in 0..n {
            let (a, r, s, l) = (self.roll() * 6.283, self.roll(), self.roll(), self.roll());
            let v = Vec2::from_angle(a) * speed * (0.3 + r) * vec2(1., 0.7) - vec2(0., speed * 0.35);
            self.bits.push(Bit { at, v, col: col[i % col.len()], size: 4. + 7. * s, age: -secs, life: 0.35 + 0.5 * l, fall, cell: None, angle: 0., spin: 0., floor: 9999. });
        }
    }
    /// Sparks that all go one way.
    fn spray(&mut self, at: Vec2, dir: Vec2, n: usize, speed: f32, col: &[u32]) {
        for i in 0..n {
            let (a, r, l) = (self.roll() - 0.5, self.roll(), self.roll());
            let v = Vec2::from_angle(dir.to_angle() + a * 0.9) * speed * (0.4 + 0.9 * r);
            self.bits.push(Bit { at, v, col: col[i % col.len()], size: 5. + 5. * r, age: 0., life: 0.2 + 0.25 * l, fall: 300., cell: None, angle: 0., spin: 0., floor: 9999. });
        }
    }
    /// One number for one body, and why. It adds up while it is fresh.
    fn count(&mut self, id: u32, n: i32, why: String, col: u32, half: bool, big: bool) {
        let from = self.striker.filter(|s| s.0 != id).map(|s| self.at(s.0));
        let Some(a) = self.actor(id) else { return };
        // Off the chest and away from the blow. Straight from above or below it goes where there is room.
        let dx = from.map_or(0., |f| a.at.x - f.x);
        let side = if dx.abs() > 30. { dx.signum() } else if a.at.x > 800. { -1. } else { 1. };
        let side = if a.at.x > 1300. { -1. } else { side };
        let mut at = a.at - vec2(0., a.tall() * 0.5) + vec2(side * 22., 0.);
        let (old, was) = self.floats.iter().find(|f| f.id == id && f.sum.signum() == n.signum() && f.sum != 0 && f.age < 0.45 && f.half == half).map_or((0, String::new()), |f| (f.sum, f.why.clone()));
        self.floats.retain(|f| f.id != id || f.sum == 0);
        let sum = old + n;
        // Of a sum it says how much of it was what.
        let named = |n: i32, why: &str| if why.is_empty() || why.starts_with(|c: char| c.is_ascii_digit()) { why.to_string() } else { format!("{} {why}", n.abs()) };
        let why = if old == 0 { why } else { [named(old, &was), named(n, &why)].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(", ") };
        let px = (38. + 3.5 * sum.abs().min(10) as f32) * if big { 1.25 } else { 1. };
        // What only a beast does to a beast, or a friend to one that is held, looks like it.
        let (px, life) = if sum <= -GREAT { (px * 1.35, 1.4) } else { (px, 1.1) };
        // Two numbers side by side would read as one.
        let go = vec2(side * 74., -44.);
        let text = format!("{sum:+}");
        let wide = |text: &str, px: f32, why: &str| (text.len() as f32 * px * 0.27).max(why.len() as f32 * 6.);
        let near = |f: &Float, at: Vec2| {
            let d = f.at + f.go - at - go;
            // The words hang under their number.
            let line = if (if d.y > 0. { &why } else { &f.why }).is_empty() { 0. } else { 48. };
            d.y.abs() < 0.42 * (f.px + px) + line && d.x.abs() < wide(&f.text, f.px, &f.why) + wide(&text, px, &why) + 8.
        };
        while self.floats.iter().any(|f| f.sum != 0 && near(f, at)) { at.y -= 12. }
        self.floats.push(Float { id, sum, at, line: 0, go, text, why, icon: None, half, col, px, age: 0., life });
    }
    /// A word over somebody's head, or only a picture.
    fn say(&mut self, id: u32, text: &str, icon: impl Into<String>, col: u32) {
        let Some(a) = self.actor(id) else { return };
        let (at, line) = (a.at, self.line(id));
        self.floats.push(Float { id, sum: 0, at, line, go: Vec2::ZERO, text: text.into(), why: String::new(), icon: Some(icon.into()), half: false, col, px: 30., age: 0., life: 1. });
    }
    /// Where the next word over somebody has room: one above the other, so that none hides another.
    fn line(&self, id: u32) -> usize {
        let first = if self.pops.iter().any(|x| x.id == id && x.age < Pop::LIFE) { 3 } else { 0 };
        (first..).find(|&n| !self.floats.iter().any(|x| x.id == id && x.sum == 0 && x.line == n)).unwrap()
    }
    /// The word of a great moment.
    fn word(&mut self, secs: f32, id: u32, text: impl Into<String>, col: u32, px: f32, life: f32) {
        self.words.push(Word { id, at: self.at(id), text: text.into(), line: "", falls: false, col, px, age: -secs, life });
    }
    /// Another hand: what comes next has nothing to do with the last blow.
    fn part(&mut self) {
        (self.striker, self.look) = (None, deeds::PLAIN);
        self.floats.iter_mut().filter(|f| f.sum != 0).for_each(|f| f.age = f.age.max(0.45));
    }

    // ---- the clock
    pub fn update(&mut self, dt: f32, f: &Fight) {
        if f.round == 0 { self.arrange(f) }
        let dt = dt * if self.rush { 5. } else { self.tempo() };
        let n = (dt / 0.034).ceil().max(1.);
        for _ in 0..n as usize { if self.step(dt / n, f) { self.sync(f) } }
    }
    /// How fast it goes. Nobody waits long for his turn: after three seconds everything hurries, more each second, but great moments less.
    fn tempo(&self) -> f32 {
        self.haste.0 * (1. + self.haste.1 * (self.waited - 3.).clamp(0., 8.))
    }
    /// The second time before your turn a great moment is no news, and takes half as long.
    fn hasten(&mut self, e: &Event) {
        let kind = std::mem::discriminant(e);
        let great = matches!(e, Event::Changes(..) | Event::Edge(_) | Event::Coin(..) | Event::Down(_) | Event::Breaks(_) | Event::Rises(_) | Event::Up(_) | Event::Gone(_) | Event::Runs(_) | Event::Skips(_));
        self.haste = (if self.seen.contains(&kind) { 1.8 } else { 1. }, if great || matches!(e, Event::Ruse(..)) { 0.3 } else { 0.45 });
        if great { self.seen.push(kind) }
    }
    /// True when everything has been told and the picture may be compared with the rules.
    fn step(&mut self, dt: f32, f: &Fight) -> bool {
        let was = self.busy();
        // A blow holds the picture still. The camera, the flash and the numbers run on.
        let slow = if self.stop > 0. { 0. } else { dt };
        self.stop -= dt;
        self.wait = (self.wait - slow).max(0.);
        while self.wait <= 0. && !self.travelling() && let Some(e) = self.queue.pop_front() { self.hasten(&e); self.wait = self.begin(e, f) }
        self.units.iter_mut().for_each(|u| u.update(slow, dt));
        self.live(dt, slow, was);
        was && !self.busy()
    }
    /// Everything that isn't an event: camera, feet, whatever flies, and beasts that can't stand still.
    fn live(&mut self, dt: f32, slow: f32, busy: bool) {
        self.since += dt;
        if busy { self.waited += dt / self.tempo() }
        // Before the name of a trick everything stands still, sparks and numbers too. Only the camera goes home.
        let hush = self.stamp.as_ref().is_some_and(|s| s.age < HUSH);
        let real = if hush { 0. } else { dt };
        if let Some(s) = &mut self.stamp { s.age += dt }
        // The next great word needs the room.
        if self.words.iter().any(|w| w.age >= 0.) && let Some(s) = self.stamp.as_mut().filter(|s| s.age > STAMP) { s.age = s.age.max(SEEN) }
        self.stamp = self.stamp.take().filter(|s| s.age < SEEN + 0.25);
        for a in self.units.iter_mut().filter(|a| a.stands()) {
            a.deep = if self.tiles[a.hex.idx()] == Tile::Water && !a.flies && !a.travelling() { 0.36 } else { 0. };
        }
        for _ in 0..2 {
            let h = dt * 0.5;
            self.cam_v -= (self.cam * 900. + self.cam_v * 30.) * h;
            self.cam += self.cam_v * h;
        }
        if self.calm { self.cam = Vec2::ZERO }
        let p = &mut self.push;
        p.age += dt;
        let k = 1. - (1. - (p.age / p.rise).min(1.)).powi(3);
        let back = 1. - span(p.age, p.rise + p.hold, BACK_OUT);
        // It never stands quite still while it is close.
        self.zoom = 1. + (p.from.1 + (p.to.1 - p.from.1) * k - 1.) * (1. + 0.05 * (p.age / (p.rise + p.hold)).min(1.)) * back;
        self.eye = p.from.0.lerp(p.to.0, k);
        let to = |now: &mut f32, goal: f32, up: f32, down: f32| *now += (goal - *now) * (1. - (-dt * if goal > *now { up } else { down }).exp());
        let foe = busy && self.turn.and_then(|id| self.actor(id)).is_some_and(|a| !a.man());
        let gloom = if self.lone.1 > 0. { 0. } else if self.stamp.as_ref().is_some_and(|s| s.age < STAMP) { 0.6 } else if self.held() { 0.42 } else { 0. };
        to(&mut self.veil, gloom, 13., 6.);
        to(&mut self.night, if self.lone.1 > 0. { 1. } else { 0. }, 9., 5.);
        to(&mut self.dusk, foe as i32 as f32, 24., 9.);
        self.focus.2 -= dt;
        self.lone.1 -= dt;
        self.shake = (self.shake - real * 2.6).max(0.);
        // They stand until it begins. In the fight you look at bodies, and the ground says thorns.
        for s in &mut self.stakes { s.1 += if self.round == 0 { dt.min((0.7 - s.1).max(0.)) } else { dt } }
        self.jolt.2 += dt;
        if let Some(c) = &mut self.coin { c.2 += slow }
        self.coin = self.coin.filter(|c| c.2 < 1.3);
        if let Some(s) = self.slam.take() {
            if self.actor(s.id).is_some_and(Actor::travelling) { self.slam = Some(s) } else { self.meet(s) }
        }
        self.feet();
        let mut due = vec![];
        self.later = std::mem::take(&mut self.later).into_iter().filter_map(|(t, l)| if t <= slow { due.push(l); None } else { Some((t - slow, l)) }).collect();
        for l in due { self.arrive(l) }
        self.floats.retain_mut(|x| { x.age += real; x.age < x.life });
        self.words.retain_mut(|x| { x.age += dt; x.age < x.life });
        self.pops.retain_mut(|x| { x.age += slow; x.age < Pop::LIFE });
        // The newest of a chain stands over the body, the others make room to the left.
        for i in 0..self.pops.len() {
            let newer = self.pops[i + 1..].iter().filter(|o| o.id == self.pops[i].id && o.age >= 0.).count();
            let x = &mut self.pops[i];
            x.x += (-84. * newer as f32 - x.x) * (1. - (-slow * 22.).exp());
        }
        self.bolts.retain_mut(|x| { x.age += slow; x.age < x.life });
        self.rings.retain_mut(|x| { x.age += real; x.age < 0.5 });
        self.puffs.retain_mut(|x| { x.age += real; x.age < x.life });
        self.bits.retain_mut(|x| {
            x.age += slow;
            if x.age < 0. { return true }
            x.at += x.v * slow;
            x.v.y += x.fall * slow;
            x.v *= 1. - 1.4 * slow;
            x.angle += x.spin * slow;
            if x.at.y > x.floor && x.v.y > 0. {
                x.at.y = x.floor;
                x.v *= vec2(0.5, -0.32);
                x.spin *= 0.4;
            }
            x.age < x.life
        });
        if let Some(o) = &mut self.over { o.1 += dt }
        // Heads follow whoever acts. On your turn the pack looks at the one who will.
        let lead = self.turn.map(|id| self.at(id));
        for a in &mut self.units { a.gaze = if a.glance.1 > 0. { Some(a.glance.0) } else { lead.filter(|_| Some(a.id) != self.turn) } }
        if !busy && !plain() { self.fidget(dt) }
    }
    fn arrive(&mut self, l: Late) {
        match l {
            Late::Cue(c) => self.sounds.push(c),
            Late::Cry(id, m, loud) => {
                let Some(a) = self.actor(id) else { return };
                let (name, speed) = says(&a.kind, m);
                let speed = speed * if a.heavy() { 0.62 } else { 1. };
                // The second head has its own opinion.
                if matches!(m, Mood::Call) && a.beast().is_some_and(|b| b.wild == Some(Wild::TwoHeaded)) { self.later.push((0.12, Late::Cue((name, loud * 0.8, speed * 0.84)))) }
                self.sounds.push((name, loud, speed));
            }
            Late::Shake(k) => { self.shake = self.shake.max(k); self.kick(vec2(0., 1.), 9. * k) }
            Late::Face(id, side) => if let Some(a) = self.of(id) { a.look = side },
            Late::Flame(h) => {
                self.burst(spot(h), 7, 130., &[0xffb04a, 0xff7a3c, 0xffe2a0], -190.);
                if !self.flames.contains(&h) { self.flames.push(h) }
            }
            Late::Ice(h) => {
                self.tiles[h.idx()] = Tile::Ice;
                self.flames.retain(|&o| o != h);
                self.puff(fx::ICE, spot(h) - vec2(0., 16.), (60., 130.), 0.7, 0., 0.35);
            }
            Late::Gape(id, at) => {
                let Some(a) = self.of(id).filter(|a| a.stands()) else { return };
                a.act(&[(0., Pose::Call), (0.4, Pose::Rest)]);
                a.hop(20.);
                a.glance(at, 1.);
                a.lean(&[(0., (a.at - at).normalize_or_zero() * 22., 22.), (0.45, Vec2::ZERO, 8.)]);
                let at = a.at;
                self.floats.retain(|x| x.id != id || x.sum != 0);
                self.floats.push(Float { id, sum: 0, at, line: 0, go: Vec2::ZERO, text: "!".into(), why: String::new(), icon: None, half: false, col: BONE, px: 72., age: 0., life: 0.8 });
                self.cry(id, Mood::Call, 0.22);
            }
            Late::Grow(id, hp, max) => if let Some(a) = self.of(id) { (a.hp, a.max_hp) = (hp, max) },
        }
    }
    /// Steps and landings are heard, and the ground feels an old one walk.
    fn feet(&mut self) {
        let steps: Vec<(Vec2, f32, bool, bool)> = self.units.iter_mut().filter_map(|a| {
            let (step, land) = (std::mem::take(&mut a.footfall), std::mem::take(&mut a.landed));
            (step || land).then(|| (a.at, stuff(&a.kind).2, a.heavy(), land))
        }).collect();
        for (at, deep, heavy, land) in steps {
            if land {
                self.cue("step", 0.5, 0.6 * deep.min(1.));
                self.puff(fx::DUST, at + vec2(0., 8.), (70., 130.), 0.5, 0., 0.28);
                self.kick(vec2(0., 1.), if heavy { 9. } else { 3. });
            } else if heavy {
                self.cue("slam", 0.22, 0.55);
                self.puff(fx::DUST, at + vec2(0., 14.), (60., 130.), 0.45, 0., 0.4);
                self.kick(vec2(0., 1.), 4.);
            } else {
                self.cue("step", 0.3, 1.1 * deep);
                self.burst(at + vec2(0., 20.), 2, 40., &[0xcbbd98, 0x9a8c6c], 40.);
            }
        }
    }
    /// Nobody stands quite still for long.
    fn fidget(&mut self, dt: f32) {
        for i in 0..self.units.len() {
            let (kind, next) = (self.roll(), 2.5 + 5. * self.roll());
            let lead = self.turn.map(|id| self.at(id));
            let a = &mut self.units[i];
            a.fidget -= dt;
            if a.fidget > 0. || a.asleep || !a.stands() || a.hp <= 0 { continue }
            a.fidget = next;
            let (id, man) = (a.id, a.man());
            match (kind * 5.) as i32 {
                // One that wants to get away looks over its shoulder.
                _ if a.runs => { a.look = -1.; self.later.push((0.5, Late::Face(id, 1.))) }
                0 | 1 => if let Some(p) = lead { a.glance(p, 1.2) },
                // An old one does not hop. It shifts its weight.
                3 | 4 if a.heavy() || man => a.spring = 1.1,
                2 => { a.spring = 2.2; if kind < 0.45 { self.cry(id, Mood::Call, 0.18) } }
                3 if !a.winding => a.act(&[(0., Pose::Pass), (0.2, Pose::Rest), (0.24, Pose::Pass), (0.2, Pose::Rest)]),
                _ => a.hop(7.),
            }
        }
    }
}
