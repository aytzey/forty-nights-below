//! What goes on in a beast. It does what its sign says it will, unless something changed.
use crate::*;

/// One thing a beast could do.
#[derive(Clone, Copy, Debug)]
struct Plan {
    to: Hex,
    on: usize,
    /// The bite, or the trick of its body.
    trick: bool,
    worth: f32,
}
impl Fight {
    /// Every beast wants what its card says, and nothing else. Chosen anew whenever one of yours has acted.
    pub(crate) fn wants(&mut self) {
        let men = self.side(true);
        for i in self.side(false) {
            let u = self.units[i];
            let Some(b) = u.beast() else { continue };
            let pals = |m: usize| men.iter().filter(|&&o| o != m && self.units[o].at.dist(self.units[m].at) <= 1).count() as i32;
            let much = |m: usize| {
                let x = &self.units[m];
                let d = u.at.dist(x.at);
                let wish = match b.body {
                    Body::Fox => -x.hp * 2,
                    Body::Shell => -d * 6,
                    Body::Moth => x.fear * 5,
                    Body::Boar => u.at.ray(x.at).is_some() as i32 * 12 - d,
                    Body::Toad => d - pals(m) * 12,
                    Body::Newt => pals(m) * 12,
                };
                wish - 15 * (x.edge() && b.body != Body::Fox) as i32
            };
            self.units[i].want = men.iter().max_by_key(|&&m| (much(m), std::cmp::Reverse(m))).map(|&m| self.units[m].id);
        }
    }
    fn tricks(&self, i: usize) -> Option<Trick> {
        let u = &self.units[i];
        // Its skill rests one turn less by the time its turn has begun.
        let acts = self.queue.first().is_some_and(|s| s.id == u.id) || self.queue.iter().find(|s| s.id == u.id).is_some_and(|s| s.second);
        u.beast().filter(|b| b.stage() > 0 && u.rest[1] <= !acts as i32).map(|b| b.body.trick())
    }
    /// Whether a beast could do this from that hex.
    fn fits(&self, i: usize, trick: Option<Trick>, from: Hex, t: usize) -> bool {
        let (u, at) = (&self.units[i], self.units[t].at);
        let d = from.dist(at);
        let near = match trick {
            None => (1..=u.reach).contains(&d),
            Some(Trick::Pounce) => !u.pinned && from == u.at && (2..=u.steps + 1).contains(&d) && self.lands(i, at).is_some(),
            Some(Trick::Quake) => d == 1,
            Some(Trick::Dust) => d <= 3 && !self.units[t].asleep && !self.units[t].wet,
            // Only along its line: `rush`.
            Some(Trick::Charge) => false,
            Some(Trick::Tongue) => (2..=5).contains(&d),
            Some(Trick::Blaze) => d <= 3 && from.ray(at).is_some(),
        };
        near && (trick == Some(Trick::Pounce) || self.board.sees(from, at))
    }
    /// Where a charge at somebody ends, and into whom: the first body on the line, after one hex of run-up at least.
    fn rush(&self, i: usize, t: usize) -> Option<(Hex, usize)> {
        let u = &self.units[i];
        if u.pinned { return None }
        let d = u.at.ray(self.units[t].at)?;
        let mut h = u.at;
        for n in 0..=u.steps {
            let to = h.step(d);
            if let Some(o) = self.who(to) { return (n > 0).then_some((h, o)) }
            if self.board.tile(to) == Tile::Rock || !u.flies() && !self.board.tile(to).stands() { return None }
            h = to;
        }
        None
    }
    fn lands(&self, i: usize, at: Hex) -> Option<Hex> {
        let u = &self.units[i];
        at.near().filter(|&h| self.free(h) && h.dist(u.at) <= u.steps + 1).min_by_key(|&h| (self.board.tile(h) == Tile::Thorn, self.fire[h.idx()], h.dist(u.at), h))
    }
    /// The best it can do now. The same every time it is asked.
    fn plan(&self, i: usize) -> Option<Plan> {
        let u = self.units[i];
        let map = self.reach(u.id);
        let mad = u.wild(Wild::Moonmad);
        let mut foes = if mad {
            (0..self.units.len()).filter(|&o| o != i && self.units[o].up).min_by_key(|&o| (self.units[o].at.dist(u.at), o)).into_iter().collect()
        } else {
            self.side(!u.man())
        };
        if let Some(r) = u.roar.and_then(|r| foes.iter().copied().find(|&o| self.units[o].id == r)) { foes = vec![r] }
        let trick = self.tricks(i);
        let avg = (u.lo + u.hi) as f32 / 2.;
        let mut best: Option<Plan> = None;
        for &t in &foes {
            let v = &self.units[t];
            // What it wants comes before everything else, so that its sign is true.
            let mut base = if u.want == Some(v.id) { 100. } else { 0. };
            if v.edge() { base += if u.beast().is_some_and(|b| b.body == Body::Fox) { 3. } else { -2. } } else if v.hp as f32 <= avg { base += 2. }
            if trick == Some(Trick::Charge) && let Some((h, _)) = self.rush(i, t) && let Some((harm, ..)) = map[h.idx()].filter(|x| x.0 < u.hp) {
                let worth = base + avg + 3. - harm as f32 * 0.8 - 0.05 * u.at.dist(h) as f32;
                if best.is_none_or(|b| worth > b.worth) { best = Some(Plan { to: h, on: t, trick: true, worth }) }
            }
            for h in Hex::all() {
                let Some((harm, steps, _)) = map[h.idx()].filter(|x| x.0 < u.hp.max(1)) else { continue };
                let cost = base - harm as f32 * 0.8 - 0.05 * steps as f32 + if u.reach > 1 { 0.35 * h.dist(v.at) as f32 } else { 0. };
                for t2 in [None].into_iter().chain(trick.map(Some)) {
                    if !self.fits(i, t2, h, t) { continue }
                    let more = match t2 {
                        None => avg * 0.1,
                        Some(Trick::Pounce) => 1.2,
                        Some(Trick::Quake) => if foes.iter().filter(|&&o| self.units[o].at.dist(h) == 1).count() > 1 { 5. } else { 1. },
                        Some(Trick::Dust) => 1.5,
                        Some(Trick::Charge) => 3.,
                        Some(Trick::Tongue) => 2.5,
                        Some(Trick::Blaze) => 1.5,
                    };
                    let worth = cost + avg + more;
                    if best.is_none_or(|b| worth > b.worth) { best = Some(Plan { to: h, on: t, trick: t2.is_some(), worth }) }
                }
            }
        }
        best
    }
    /// What everybody of theirs will do if yours do nothing more, in their order, and the field when they are through. It is worked out by doing it, every roll in the middle.
    pub fn forecast(&self) -> (Vec<Sign>, Self) {
        let mut f = Self { luck: Luck::Set(2), again: false, more: false, ev: vec![], ..self.clone() };
        if f.round == 0 { f.queue = f.order() }
        f.queue.retain(|s| self.find(s.id).is_some_and(|u| u.up && !u.man()));
        let mut all = vec![];
        while f.over.is_none() && let Some(&Slot { id, second }) = f.queue.first() {
            let told = f.ev.len();
            let does = match f.no(id) {
                None => Does::Falls,
                Some(i) if !f.begin(i, second) => if f.units[i].away { Does::Runs } else if !f.units[i].up { Does::Falls } else { Does::Skips },
                Some(i) if f.units[i].torn() => Does::Half,
                Some(i) => f.beast(i),
            };
            let pit = f.ev[told..].iter().find_map(|e| if let Event::Shove(t, _, Crash::Pit, _) = e { Some(*t) } else { None });
            all.push(Sign { id, order: all.len() as u8 + 1, does, pit });
            f.settle();
            f.done();
            f.ends();
        }
        (all, f)
    }
    pub fn signs(&self) -> Vec<Sign> {
        self.forecast().0
    }
    /// The most one hit of its deed can do to somebody without a critical hit.
    fn most(&self, i: usize, trick: Option<Trick>, t: usize) -> i32 {
        let (u, v) = (&self.units[i], &self.units[t]);
        let tall = (u.way == Way::Arrow && v.is(Quirk::TooTall)) as i32;
        let n = match trick {
            None | Some(Trick::Tongue) => u.hi + tall,
            Some(Trick::Pounce) => u.hi + 1,
            Some(Trick::Quake) => u.hi - 1,
            Some(Trick::Dust) => 0,
            Some(Trick::Charge) => u.hi + 2,
            Some(Trick::Blaze) => 3,
        } * if u.wild(Wild::Glass) { 2 } else { 1 } * if u.wild(Wild::TwoHeaded) && trick.is_none() { 2 } else { 1 } * if v.man() { 1 } else { 3 };
        if u.weak || v.brace || v.gift(Gift::Tusks) { (n + 1) / 2 } else { n }
    }
    /// A beast's whole turn, and what came of it.
    pub(crate) fn beast(&mut self, i: usize) -> Does {
        let u = self.units[i];
        let map = self.reach(u.id);
        if u.runs.is_some() {
            if let Some(h) = Hex::all().filter(|h| map[h.idx()].is_some_and(|x| x.0 < u.hp)).max_by_key(|h| (h.0 * 10 - map[h.idx()].unwrap().0, *h)) { self.go(i, h); }
            return Does::Runs;
        }
        let Some(p) = self.plan(i) else { self.close_in(i); return Does::Comes };
        let trick = if p.trick { self.tricks(i) } else { None };
        let on = self.units[p.on].id;
        let near = if trick == Some(Trick::Charge) { self.rush(i, p.on).map_or(p.on, |x| x.1) } else { p.on };
        // Over thorns to one of yours, because there is no other way.
        if trick != Some(Trick::Pounce) && self.pricks(i, p.to) { self.ruse(Ruse::Feint, on) }
        let there = if trick == Some(Trick::Pounce) { let Some(h) = self.lands(i, self.units[p.on].at) else { return Does::Comes }; self.leap(i, h) } else { self.go(i, p.to) };
        if !there {
            let by = self.ev.iter().rev().find_map(|e| match e { Event::Fires(id, Perk::Skill(Skill::Watch)) => Some(*id), _ => None });
            if trick.is_some() && let Some(by) = by { self.ruse(Ruse::Ambush, by) }
            return Does::Comes;
        }
        let at = self.units[p.on].at;
        let (lo, hi) = (u.lo, u.hi);
        let from = self.units[i].at;
        let deed = trick.map_or(Deed::Bite, Deed::Trick);
        // Who is hit, the first in its way first.
        let mut all = vec![near];
        match trick {
            Some(Trick::Quake) => all.extend(self.beside(from).into_iter().filter(|&o| o != p.on)),
            Some(Trick::Dust) => all.extend(self.side(u.man()).into_iter().filter(|&o| o != i && o != p.on && !self.units[o].asleep && self.units[o].at.dist(at) <= 2)),
            Some(Trick::Tongue) => all = vec![from.line(at).find_map(|h| self.who(h).filter(|&o| o != i)).unwrap_or(p.on)],
            Some(Trick::Blaze) => {
                let d = from.closest(at);
                let line: Vec<Hex> = std::iter::successors(Some(from.step(d)), |h| Some(h.step(d))).take(3).take_while(|&h| self.board.tile(h) != Tile::Rock).collect();
                all = line.iter().filter_map(|&h| self.who(h)).collect();
                self.light(&line, 2);
            }
            None if u.wild(Wild::TwoHeaded) => {
                // The other head takes somebody else if it can.
                let next = self.side(!u.man()).into_iter().filter(|&o| self.fits(i, None, from, o)).max_by_key(|&o| (o != p.on, -self.units[o].hp));
                all.extend(next);
            }
            _ => {}
        }
        let does = Does::Hits { on, hits: all.iter().map(|&o| self.units[o].id).collect(), deed, from, most: all.first().map_or(0, |&o| self.most(i, trick, o)) };
        let own = all.iter().any(|&o| !self.units[o].man()) && !u.wild(Wild::Moonmad);
        self.ev.push(Event::Cast(u.id, deed, at));
        if let Some(t) = trick {
            self.units[i].rest[1] = 3;
            let name = match t { Trick::Charge => Some(Ruse::Goad), Trick::Quake => Some(Ruse::Avalanche), Trick::Blaze => Some(Ruse::Backfire), Trick::Dust => Some(Ruse::Lullaby), _ => None };
            if own && let Some(r) = name { self.ruse(r, on) }
        }
        let (more, push) = match trick { Some(Trick::Pounce) => (1, 0), Some(Trick::Quake) => (-1, 1), Some(Trick::Charge) => (2, 1), _ => (0, 0) };
        let mut struck: Vec<usize> = vec![];
        for o in all {
            match trick {
                Some(Trick::Dust) => self.sleep(o),
                Some(Trick::Blaze) => { self.strike(i, o, 3, 3, Way::Fire); self.kindle(o) }
                Some(Trick::Tongue) => { self.pull(o, from, 4, i); self.strike(i, o, lo, hi, Way::Blow); }
                _ => {
                    if !self.units[i].up { break }
                    let way = if trick.is_some() { Way::Blow } else { u.way };
                    if let Some(o) = self.strike(i, o, lo + more, hi + more, way).filter(|o| !struck.contains(o)) { struck.push(o) }
                }
            }
        }
        self.knock(i, struck, push);
        does
    }
    /// Whether its way there leads over thorns.
    fn pricks(&self, i: usize, to: Hex) -> bool {
        let u = &self.units[i];
        !u.flies() && self.path(u.id, to)[1..].iter().any(|&h| self.board.tile(h) == Tile::Thorn)
    }
    /// Nobody can be reached: the shortest way to the one it wants.
    fn close_in(&mut self, i: usize) {
        let u = self.units[i];
        let men = self.side(!u.man());
        let Some(t) = u.want.and_then(|w| men.iter().copied().find(|&m| self.units[m].id == w)).or(men.first().copied()) else { return };
        let far = self.board.flood(self.units[t].at, u.flies(), |_| false);
        let map = self.reach(u.id);
        let best = Hex::all().filter(|h| map[h.idx()].is_some_and(|x| x.0 < u.hp)).min_by_key(|&h| (far.steps(h).unwrap_or(99) * 10 + map[h.idx()].unwrap().0 * 5, h));
        let Some(h) = best else { return };
        if self.pricks(i, h) { let on = self.units[t].id; self.ruse(Ruse::Feint, on) }
        self.go(i, h);
    }
}
