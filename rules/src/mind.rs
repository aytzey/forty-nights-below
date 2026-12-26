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
    /// At the start of a round every beast picks whom it wants. Whoever is wanted already counts less for the next.
    pub(crate) fn wants(&mut self) {
        let men = self.side(true);
        let mut load = vec![0; self.units.len()];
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
                wish - load[m] * 25 - 15 * (x.edge() && b.body != Body::Fox) as i32
            };
            let Some(&best) = men.iter().max_by_key(|&&m| (much(m), std::cmp::Reverse(m))) else { return };
            load[best] += 1;
            self.units[i].want = Some(self.units[best].id);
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
            Some(Trick::Charge) => d == 1 && u.at.ray(at).is_some() && u.at.ray(at) == from.ray(at) && u.at.dist(from) >= 2,
            Some(Trick::Tongue) => (2..=4).contains(&d),
            Some(Trick::Blaze) => d <= 3 && from.ray(at).is_some(),
        };
        near && (trick == Some(Trick::Pounce) || self.board.sees(from, at))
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
            let pals = self.units.iter().filter(|o| o.up && o.id != u.id && !o.man() && o.at.dist(v.at) == 1).count() as f32;
            for h in Hex::all() {
                let Some((harm, steps, _)) = map[h.idx()].filter(|x| x.0 < u.hp.max(1)) else { continue };
                let cost = base - harm as f32 * 0.8 - 0.05 * steps as f32 + if u.reach > 1 { 0.35 * h.dist(v.at) as f32 } else { 0. };
                for t2 in [None].into_iter().chain(trick.map(Some)) {
                    if !self.fits(i, t2, h, t) { continue }
                    let more = match t2 {
                        None => avg * (0.1 + 0.1 * pals),
                        Some(Trick::Pounce) => 1.2,
                        Some(Trick::Quake) => if foes.iter().filter(|&&o| self.units[o].at.dist(h) == 1).count() > 1 { 5. } else { -1. },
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
    /// What this beast will do when its turn comes, if nothing changes. Nothing for one that runs, sleeps or can't reach anybody.
    pub fn intent(&self, id: u32) -> Option<Intent> {
        let i = self.units.iter().position(|u| u.id == id && u.up && !u.man())?;
        let u = self.units[i];
        // The Elder of the first room bites until it goes.
        let goes = if u.role == Role::Plain { u.runs.is_some() } else { self.goes(id) };
        if goes || u.asleep || u.wet { return None }
        let p = self.plan(i)?;
        let trick = if p.trick { self.tricks(i) } else { None };
        let twice = if u.wild(Wild::Glass) { 2 } else { 1 } * if u.wild(Wild::TwoHeaded) && !p.trick { 2 } else { 1 };
        let tall = (u.way == Way::Arrow && self.units[p.on].is(Quirk::TooTall)) as i32;
        let most = match trick {
            None => u.hi + tall,
            Some(Trick::Pounce) => u.hi + 1,
            Some(Trick::Quake) => u.hi - 1,
            Some(Trick::Dust) => 0,
            Some(Trick::Charge) => u.hi + 2,
            Some(Trick::Tongue) => u.hi + tall,
            Some(Trick::Blaze) => 3,
        };
        Some(Intent { on: self.units[p.on].id, deed: trick.map_or(Deed::Bite, Deed::Trick), from: p.to, most: if u.weak { (most * twice + 1) / 2 } else { most * twice } })
    }
    /// A beast's whole turn.
    pub(crate) fn beast(&mut self, i: usize) {
        let u = self.units[i];
        let map = self.reach(u.id);
        if u.runs.is_some() && u.role == Role::Plain {
            if let Some(h) = Hex::all().filter(|h| map[h.idx()].is_some_and(|x| x.0 < u.hp)).max_by_key(|h| (h.0 * 10 - map[h.idx()].unwrap().0, *h)) { self.go(i, h); }
            return;
        }
        let Some(p) = self.plan(i) else { return self.close_in(i) };
        let trick = if p.trick { self.tricks(i) } else { None };
        if trick != Some(Trick::Pounce) && !self.go(i, p.to) { return }
        let at = self.units[p.on].at;
        let (lo, hi) = (u.lo, u.hi);
        if let Some(t) = trick {
            self.units[i].rest[1] = 3;
            self.ev.push(Event::Cast(u.id, Deed::Trick(t), at));
            match t {
                Trick::Pounce => {
                    let Some(h) = self.lands(i, at) else { return };
                    if self.leap(i, h) { let hit = self.strike(i, p.on, lo + 1, hi + 1, Way::Blow); self.knock(i, hit, 0) }
                }
                Trick::Quake => {
                    let all: Vec<usize> = self.side(!u.man()).into_iter().filter(|&o| self.units[o].at.dist(p.to) == 1).collect();
                    let hit: Vec<usize> = all.into_iter().filter_map(|o| self.strike(i, o, lo - 1, hi - 1, Way::Blow)).collect();
                    self.knock(i, hit, 1);
                }
                Trick::Dust => self.sleep(p.on),
                Trick::Charge => {
                    let hit = self.strike(i, p.on, lo + 2, hi + 2, Way::Blow);
                    self.knock(i, hit, 1);
                }
                Trick::Tongue => {
                    self.pull(p.on, p.to, 3, i);
                    self.strike(i, p.on, lo, hi, Way::Blow);
                }
                Trick::Blaze => {
                    let d = p.to.closest(at);
                    let line: Vec<Hex> = std::iter::successors(Some(p.to.step(d)), |h| Some(h.step(d))).take(3).take_while(|&h| self.board.tile(h) != Tile::Rock).collect();
                    self.light(&line, 2);
                    for h in line {
                        if let Some(o) = self.who(h).filter(|&o| self.units[o].man()) { self.strike(i, o, 3, 3, Way::Fire); self.kindle(o) }
                    }
                }
            }
            return;
        }
        self.ev.push(Event::Cast(u.id, Deed::Bite, at));
        let mut struck: Vec<usize> = self.strike(i, p.on, lo, hi, u.way).into_iter().collect();
        if u.wild(Wild::TwoHeaded) && self.units[i].up {
            // The other head takes somebody else if it can.
            let here = self.units[i].at;
            let next = self.side(!u.man()).into_iter().filter(|&o| self.fits(i, None, here, o)).max_by_key(|&o| (o != p.on, -self.units[o].hp));
            if let Some(o) = next {
                self.ev.push(Event::Cast(u.id, Deed::Bite, self.units[o].at));
                if let Some(o) = self.strike(i, o, lo, hi, u.way).filter(|o| !struck.contains(o)) { struck.push(o) }
            }
        }
        self.knock(i, struck, 0);
    }
    /// Nobody can be reached: the shortest way to the one it wants.
    fn close_in(&mut self, i: usize) {
        let u = self.units[i];
        let men = self.side(!u.man());
        let Some(t) = u.want.and_then(|w| men.iter().copied().find(|&m| self.units[m].id == w)).or(men.first().copied()) else { return };
        let far = self.board.flood(self.units[t].at, u.flies(), |_| false);
        let map = self.reach(u.id);
        let best = Hex::all().filter(|h| map[h.idx()].is_some_and(|x| x.0 < u.hp)).min_by_key(|&h| (far.steps(h).unwrap_or(99) * 10 + map[h.idx()].unwrap().0 * 5, h));
        if let Some(h) = best { self.go(i, h); }
    }
}
