//! What an Elder does once, when half its blood is gone, and the Hart every other turn from then on. Nobody else can. It marks it first, like any blow, and stunning it only puts it off.
use crate::*;

impl Body {
    /// What it is called, and what you should know about it.
    pub fn rage(self) -> (&'static str, &'static str) {
        [
            ("It calls its young", "They come out where the ground is marked."),
            ("It breaks the ground", "Rocks come up where the ground is marked."),
            ("It spreads its dust", "Whoever it sees falls asleep. Hide behind something."),
            ("It breaks out", "It strikes all six ways, to the end."),
            ("It calls the swamp", "Water comes up where the ground is marked."),
            ("It sheds its skin", "The ring around it burns all night."),
            ("It shakes its crown", "Only right beside it are you safe. It does so every other turn."),
        ][self as usize]
    }
}
impl Unit {
    /// It has marked what only an Elder can do.
    pub fn rages(&self) -> bool {
        matches!(self.reared, 1 | 4) && self.blow.is_some()
    }
}
impl Fight {
    /// The hunts with a great one in them.
    pub(crate) fn great_hunt(&self) -> bool {
        matches!(self.board.goal, Goal::Elder | Goal::Hart)
    }
    pub(crate) fn rears(&self, u: &Unit) -> bool {
        self.great_hunt() && u.foe() && u.crowned && !u.rages() && (u.reared < 2 && u.hp * 2 <= u.max_hp || u.reared > 2)
    }
    /// It shakes off whatever holds it and marks what only it can do.
    pub(crate) fn rear(&mut self, id: u32, ev: &mut Vec<Event>) -> bool {
        if !self.unit(id).is_some_and(|u| self.rears(u)) { return false }
        let u = self.get(id);
        (u.blow, u.reared, u.dazed) = (Some(Blow { skill: None, dir: 0, far: 0, aim: None }), if u.reared < 2 { 1 } else { 4 }, false);
        let marks = self.marks(self.unit(id).unwrap());
        ev.push(Event::Rear(id, marks));
        true
    }
    /// The hexes of it. They depend on where the Elder stands, so they move along when you push it.
    pub(crate) fn great(&self, u: &Unit, at: Hex) -> Vec<Hex> {
        let open = |h: &Hex| h.valid() && self.board.tile(*h) != Tile::Rock;
        let corner = |d: usize| at.step(d).step(d);
        match u.hunter.body {
            Body::Fox => [0, 3, 1, 4, 2, 5].map(corner).into_iter().filter(|&h| h.valid() && self.board.tile(h).stands()).take(2).collect(),
            Body::Shell => (0..6).map(corner).filter(open).collect(),
            Body::Toad => (0..6).map(|d| at.step(d).step((d + 1) % 6)).filter(open).collect(),
            Body::Newt => Hex::all().filter(|h| h.dist(at) == 2).filter(open).collect(),
            Body::Boar => (0..6).flat_map(|d| std::iter::successors(Some(at.step(d)), move |h| Some(h.step(d))).take_while(open).collect::<Vec<_>>()).collect(),
            // Somebody in between hides you as well as a rock does.
            Body::Moth => Hex::all().filter(|h| (1..6).contains(&h.dist(at))).filter(open).filter(|&h| {
                at.line(h).iter().all(|&n| n == h || self.board.tile(n) != Tile::Rock && !self.taken(n))
            }).collect(),
            Body::Hart => Hex::all().filter(|h| h.dist(at) > 1).filter(open).collect(),
        }
    }
    pub(crate) fn rage(&mut self, me: &Unit, ev: &mut Vec<Event>) {
        let (id, body) = (me.id(), me.hunter.body);
        let mut marks = self.great(me, me.at);
        let u = self.get(id);
        (u.blow, u.reared) = (None, 2);
        ev.push(Event::Great(id, marks.clone()));
        match body {
            Body::Fox => for h in marks {
                // Whoever stands there keeps it in.
                if self.taken(h) {
                    ev.push(Event::Stuck(h));
                    continue;
                }
                // shortcut: a drawn number instead of the run's own counter, fine until a run holds thousands of them.
                let new = 1_000_000_000 + (self.dice.draw() % 1_000_000_000) as u32;
                let other = self.units.iter().find(|u| u.foe() && u.id() != id).map_or(id, |u| u.id());
                let young = Hunter { id: new, name: name(new % 60), second: None, age: 0, parents: Some((id, other)), felled: false, ..me.hunter.clone() };
                ev.push(Event::Emerge(new, h));
                self.units.push(Unit::new(young, h, false));
            },
            Body::Moth => for h in marks {
                if h == self.at {
                    self.tire(2, ev);
                } else if let Some(o) = self.unit_at(h).map(|o| o.id()) {
                    self.daze(o, ev);
                }
            },
            _ => {
                let n = self.force(me, Blow { skill: None, dir: 0, far: 0, aim: None });
                marks.sort_by_key(|h| (-h.dist(me.at), *h));
                for &h in &marks {
                    let who = if h == self.at { Some(None) } else { self.unit_at(h).map(|u| Some(u.id())) };
                    // Nothing you wear or hold up helps against the crown.
                    if body == Body::Hart && h == self.at {
                        self.wound(None, n, ev);
                        self.last = Some(id);
                        continue;
                    }
                    self.land(id, h, n, me.at.toward(h), ev);
                    if body == Body::Boar && let Some(who) = who {
                        self.carry(who, me.at.toward(h), 2, ev);
                    }
                }
                if self.over.is_some() { return }
                match body {
                    Body::Shell => self.raise(&marks, Tile::Rock, ev),
                    Body::Toad => self.raise(&marks, Tile::Water, ev),
                    Body::Newt => {
                        marks.retain(|&h| self.board.tile(h).stands());
                        self.flames.retain(|f| !marks.contains(&f.0));
                        self.flames.extend(marks.iter().map(|&h| (h, 99)));
                        ev.push(Event::Burn(marks));
                    }
                    _ => {}
                }
            }
        }
    }
    /// Turns free ground into something else, but never cuts the board in two.
    fn raise(&mut self, on: &[Hex], t: Tile, ev: &mut Vec<Event>) {
        let ground = |f: &Self| { let map = f.board.flood(f.at, false, |_| false); Hex::all().filter(|&h| map.steps(h).is_some()).count() };
        let mut done = vec![];
        for &h in on {
            let (was, old) = (ground(self), self.board.tile(h));
            if self.taken(h) || !old.stands() { continue }
            self.board.tiles[h.idx()] = t;
            if ground(self) + 1 < was { self.board.tiles[h.idx()] = old } else { done.push(h) }
        }
        self.flames.retain(|f| !done.contains(&f.0));
        if !done.is_empty() { ev.push(Event::Turf(done, t)) }
    }
}
