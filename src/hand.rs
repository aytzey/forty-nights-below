//! Careful hands at the mouse, for pictures and tests: they do what the bot of the rules would do, by clicking what is on the page.
use crate::{field::{far, spot}, game::*, kit::*};
use nights_rules::{bot::*, *};

pub struct Hand {
    dice: Dice,
    /// What it has decided for this turn, as long as that takes several clicks.
    order: Option<(u32, Act)>,
    /// Where it wants everybody to stand before it begins.
    places: Option<Vec<(u32, Hex)>>,
    /// What it looks for on the page, and in how many places it has looked.
    want: Option<Cmd>,
    look: usize,
}
/// The next click on the way to an order of whoever acts.
pub fn toward(g: &Game, a: Act) -> Cmd {
    let Some(f) = g.fight() else { return Cmd::Drop };
    match a {
        // The place comes first, with the everyday skill in hand: the others can have it for a target.
        Act::Do(to, Some((slot, at))) if g.stand != Some(to) && (g.stand.is_some() || f.stand(slot, at, None) != Some(to)) => if g.slot != 0 { Cmd::Aim(0) } else { Cmd::Stand(to) },
        Act::Do(_, Some((slot, _))) if g.slot != slot => Cmd::Aim(slot),
        Act::Do(to, None) if !f.again && g.stand.or(g.me().map(|u| u.at)) != Some(to) => Cmd::Stand(to),
        Act::Do(..) => Cmd::Order(a),
    }
}
impl Hand {
    pub fn new(seed: u64) -> Self {
        Self { dice: Dice(seed), order: None, places: None, want: None, look: 0 }
    }
    /// What it wants to click next.
    fn wish(&mut self, g: &Game) -> Option<Cmd> {
        if let Some(m) = g.menu { return Some(if let Menu::Learn(id, s) = m { Cmd::Learn(id, s) } else { Cmd::Close }) }
        if g.waits().is_some() || matches!(g.page, Page::Story(_)) { return Some(Cmd::Next) }
        if let Some(l) = &g.lesson { return l.want(g) }
        let Some(run) = g.run().filter(|_| g.page == Page::Run) else { return Some(if g.run().is_some() { Cmd::Resume } else { Cmd::New }) };
        Some(match &run.stage {
            Stage::Home if run.mend > 0 => HOUSES.iter().copied().filter(|&h| !run.stands(h)).nth(self.dice.pick(HOUSES.len() - run.houses.len())).map(Cmd::Mend)?,
            Stage::Home if !run.ready() => { let all: Vec<u32> = run.people.iter().map(|p| p.id).filter(|id| !run.party.contains(id)).collect(); Cmd::Choose(all[self.dice.pick(all.len())]) }
            Stage::Home if !run.shelf.is_empty() => match g.held.and_then(|i| run.shelf.get(i)) {
                Some(&w) => { let all: Vec<u32> = run.people.iter().filter(|q| !q.has(w)).map(|q| q.id).collect(); Cmd::Sew(all[self.dice.pick(all.len())]) }
                None => Cmd::Take(self.dice.pick(run.shelf.len())),
            },
            Stage::Spring(_) => Cmd::New,
            Stage::Home | Stage::Night(_) | Stage::End(_) => Cmd::Next,
            Stage::Path => Cmd::Door(self.dice.pick(run.doors().len())),
            Stage::Camp => { let (id, two) = run.offers[self.dice.pick(run.offers.len())]; Cmd::Learn(id, two[self.dice.pick(2)]) }
            Stage::Strange(_) => run.trio().find(|p| run.deal(p.id).is_some()).map_or(Cmd::Pass, |p| Cmd::Touch(p.id)),
            Stage::Spoils { parts, .. } => {
                let three: Vec<Person> = run.trio().copied().collect();
                let best = |i: usize| three.iter().map(|p| (Bot::likes(&three, p, parts[i]), p.id)).max_by(|a, b| a.0.total_cmp(&b.0));
                match g.held.and_then(best) {
                    Some((_, id)) => Cmd::Sew(id),
                    None => (0..parts.len()).filter_map(|i| Some((best(i)?.0, i))).filter(|k| k.0 > 0.).max_by(|a, b| a.0.total_cmp(&b.0)).map_or(Cmd::Pass, |k| Cmd::Take(k.1)),
                }
            }
            Stage::Fight(f) => {
                if g.placing() && f.stakes > 0 {
                    let all: Vec<Hex> = Hex::all().filter(|&h| f.stakes(h)).collect();
                    return Some(if g.thorns { Cmd::Stake(all[self.dice.pick(all.len())]) } else { Cmd::Thorns })
                }
                if g.placing() {
                    let all = self.places.get_or_insert_with(|| { let mut f = f.clone(); CAREFUL.settle(&mut f, &mut self.dice); f.units.iter().filter(|u| u.man()).map(|u| (u.id, u.at)).collect() });
                    let next = all.iter().find(|(id, h)| f.find(*id).is_some_and(|u| u.at != *h));
                    return Some(next.map_or(Cmd::Begin, |&(id, h)| if g.carried == Some(id) { Cmd::Place(id, h) } else { Cmd::Pick(id) }))
                }
                self.places = None;
                if !g.idle() { return None }
                let (id, a) = *self.order.get_or_insert_with(|| CAREFUL.order(f, &mut self.dice));
                if g.me().is_some_and(|u| u.id != id) { Cmd::Pick(id) } else { toward(g, a) }
            }
        })
    }
    /// Forgets what it was about to do: the game has been closed.
    #[cfg(test)]
    pub fn drop(&mut self) {
        (self.order, self.places, self.want, self.look) = (None, None, None, 0);
    }
    /// Where on the page that could be: buttons first, then the hex and the body on it.
    fn places(g: &Game, c: Cmd) -> Vec<Vec2> {
        // Something else may lie on the middle of it.
        let mut all: Vec<Vec2> = g.spots.iter().filter(|s| s.1 == c).flat_map(|s| [(0., 0.), (-0.4, -0.3), (0.4, 0.3), (-0.4, 0.3), (0.4, -0.3)].map(|(x, y)| s.0.center() + s.0.size() * vec2(x, y))).collect();
        let hex = match c { Cmd::Order(Act::Do(_, Some((_, h))) | Act::Do(h, None)) | Cmd::Stand(h) | Cmd::Place(_, h) | Cmd::Stake(h) => Some(h), _ => None };
        let hex = hex.or_else(|| if let Cmd::Pick(id) = c { Some(g.fight()?.find(id)?.at) } else { None });
        if let Some(h) = hex {
            let (at, k) = far(spot(h));
            all.extend([(0., 0.), (0., -70.), (0., 22.), (-48., 0.), (48., 0.), (-30., 24.), (30., 24.), (0., -30.), (-30., -24.), (30., -24.)].map(|(x, y)| at + vec2(x, y) * k));
        }
        all
    }
    /// Moves the mouse of this frame, and clicks when it is where it should be. True when that decides something.
    pub fn play(&mut self, g: &Game, h: &mut Input) -> bool {
        h.left_hit = false;
        if g.veil > 0. || !g.settled() { return false }
        let want = self.want.or_else(|| self.wish(g));
        let Some(c) = want else { return false };
        self.want = want;
        if g.hot == Some(c) && self.look > 0 {
            if g.hasty() { return false }
            h.left_hit = true;
            (self.want, self.look) = (None, 0);
            let counts = !matches!(c, Cmd::Aim(_) | Cmd::Stand(_) | Cmd::Take(_) | Cmd::Pick(_) | Cmd::Place(..));
            if counts { self.order = None }
            return counts;
        }
        let all = Self::places(g, c);
        self.look += 1;
        // A button may still be on its way.
        assert!(self.look < 900, "the page never offers {c:?} for {:?}. Skill {}, stand {:?}, {:?}, hot {:?}, buttons {:?}", self.order, g.slot, g.stand, g.me().map(|u| (u.at, u.person().map(|p| p.skills))), g.hot, g.spots.iter().map(|s| s.1).collect::<Vec<_>>());
        let Some(p) = all.get(self.look % all.len().max(1)) else { return false };
        let size = Vec2::from(h.size);
        h.mouse = ((*p - vec2(800., 450.)) * (size.x / 1600.).min(size.y / 900.) + size * 0.5).into();
        false
    }
}
