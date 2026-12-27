//! The lessons: an old hunter, a small board of the real fight page, and the next thing to click. None of it touches the expedition.
use crate::{battle::{example, head}, field::*, game::*, hand::toward, kit::*, paint::*};
use nights_rules::*;

/// The lesson that is on.
pub struct Lecture {
    /// Which of them, and which step of it.
    pub n: usize,
    k: usize,
    steps: Vec<Step>,
    /// Holds nothing but the board.
    pub run: Run,
    /// The board before the order, for whoever has to try again.
    was: Fight,
    /// Your order is given, and all that came of it.
    pub given: bool,
    pub seen: Vec<Event>,
    /// What came of it, and for how long that has been said. The board waits after a good one.
    said: Option<(bool, String, f32)>,
    /// Where you came from.
    pub back: Page,
}
impl Lecture {
    pub fn new(n: usize, back: Page) -> Self {
        let steps = LESSONS[n].steps();
        let was = steps[0].board.clone().expect("a lesson begins on a board of its own");
        let mut l = Self { n, k: 0, steps, run: Run::new(1), was, given: false, seen: vec![], said: None, back };
        l.open();
        l
    }
    /// The step begins, on its own board if it has one.
    fn open(&mut self) {
        let mut f = self.steps[self.k].board.clone().unwrap_or_else(|| self.fight().clone());
        f.reseed(self.steps[self.k].dice);
        self.set(f.clone());
        self.was = f;
    }
    fn set(&mut self, f: Fight) {
        self.run.people = f.units.iter().filter_map(|u| u.person().copied()).collect();
        self.run.herd = f.units.iter().filter_map(|u| u.beast().copied()).collect();
        self.run.stage = Stage::Fight(Box::new(f));
        (self.given, self.seen) = (false, vec![]);
    }
    fn fight(&self) -> &Fight {
        self.run.fight().unwrap_or(&self.was)
    }
    pub fn tick(&mut self, dt: f32) {
        if let Some(s) = &mut self.said { s.2 += dt }
    }
    /// It went as it should, and the board waits until you have read why.
    pub fn waits(&self) -> bool {
        self.said.as_ref().is_some_and(|s| s.0)
    }
    /// The picture is at rest: did your order show what it should? True if the board has been set up again.
    pub fn judge(&mut self) -> bool {
        if !self.given || self.waits() { return false }
        let (s, yours) = (&self.steps[self.k], !matches!(self.fight().next(), Next::Other(_)));
        let last = self.steps.get(self.k + 1).is_none_or(|s| s.board.is_some());
        if s.met(self.fight(), &self.seen) && (yours || last) {
            self.said = Some((true, s.why.clone(), 0.));
            return false;
        }
        if !yours { return false }
        self.said = Some((false, s.no.into(), 0.));
        self.set(self.was.clone());
        true
    }
    /// On to the next step. False: that was the last. The other: whether it has a new board.
    pub fn next(&mut self) -> (bool, bool) {
        if self.k + 1 >= self.steps.len() { return (false, false) }
        self.k += 1;
        let new = self.steps[self.k].board.is_some();
        self.said = None;
        self.open();
        (true, new)
    }
    /// What the pointer lies on.
    pub fn want(&self, g: &Game) -> Option<Cmd> {
        if self.waits() { return Some(Cmd::Next) }
        let (f, me) = (g.fight()?, g.me().filter(|_| g.idle())?);
        let Some((who, to, skill)) = self.steps[self.k].order else {
            return Some(if f.hands().len() > 1 { Cmd::Done } else { Cmd::Order(Act::Do(me.at, None)) })
        };
        if me.id != who { return Some(Cmd::Pick(who)) }
        let skill = skill.and_then(|(slot, on)| Some((slot, f.find(on)?.at)));
        // Somebody may have been pushed elsewhere than it was thought.
        let from = to.filter(|&to| f.after(Act::Do(to, skill), 0).is_some()).or_else(|| { let (slot, at) = skill?; f.stand(slot, at, None) })?;
        Some(toward(g, Act::Do(from, skill)))
    }
}
/// The click in words.
fn says(g: &Game, c: Cmd) -> String {
    let (f, me) = (g.fight(), g.me().and_then(|u| u.person()));
    let name = me.map_or("", |q| q.name());
    let at = |h: Hex| f.and_then(|f| f.on(h)).and_then(|u| u.beast()).map_or("", |b| b.body.name());
    match c {
        Cmd::Pick(id) => format!("Click {}.", f.and_then(|f| f.find(id)?.person()).map_or("", |q| q.name())),
        Cmd::Aim(i) => format!("Click {}, down there.", me.and_then(|q| q.skills[i]).map_or("", Skill::name)),
        Cmd::Stand(_) => format!("Click the ground where {name} should stand."),
        Cmd::Order(Act::Do(_, Some((_, h)))) => format!("Click the {}.", at(h)),
        Cmd::Order(Act::Do(h, None)) if g.stand == Some(h) => "Click there again: walk, and nothing else.".into(),
        Cmd::Order(_) => "Click Stay.".into(),
        Cmd::Done => "Click Done.".into(),
        _ => String::new(),
    }
}
/// Over the page of the fight: what she says, and where to click.
pub fn draw(p: &mut Canvas, g: &Game, l: &Lecture) {
    // The name of a trick stands where she speaks. She lets it.
    if g.show.as_ref().is_some_and(|s| s.stamp.is_some()) { return }
    let (step, want) = (&l.steps[l.k], l.want(g));
    let fresh = l.said.as_ref().is_none_or(|s| !s.0);
    // Her face on the left, what she says beside it.
    let (x, w) = (742., 1180.);
    let text = match &l.said { Some((true, why, _)) => why, _ => &step.say };
    // What its sign is made of, beside the words about it.
    let sign = fresh && LESSONS[l.n] == Lesson::Signs && l.k == 0;
    let all = even(text, if sign { 74 } else { 90 });
    let more = l.said.as_ref().is_some_and(|s| !s.0) as usize + (fresh && want.is_some()) as usize;
    let h = 74_f32.max(all.len() as f32 * 28. + more as f32 * 30.) + 46.;
    p.slab(x, 14. + h * 0.5, w, h);
    p.pic("folk/edda", x - w * 0.5 + 66., 14. + h * 0.5, 104., 104., WHITE, 1.);
    let left = x - w * 0.5 + 134.;
    p.left(left, 34., 17., GOLD, format!("Lesson {} of {}: {}", l.n + 1, LESSONS.len(), LESSONS[l.n].name()));
    let mut y = 66.;
    if let Some((false, no, _)) = &l.said { p.left(left, y, 21., CORAL, format!("{no} Once more:")); y += 28. }
    for r in &all { p.left(left, y, 21., BONE, r); y += 28. }
    if fresh && let Some(c) = want { p.left(left, y, 21., GOLD, says(g, c)) }
    if sign {
        let parts = example(p, vec2(x + w * 0.5 - 150., 14. + h * 0.5 - 12.), 1.9);
        for ((at, v), side) in parts.into_iter().zip(["when", "what", "at most"]).zip([-8., 0., 22.]) { p.cap(at.x + side, at.y + 52., 17., GOLD, v) }
    }
    if g.menu.is_some() { return }
    p.button(1452., 116., 200., 48., "Skip the lessons", Cmd::Skip, false);
    // A moment to see it before a click leads on.
    if let Some((true, _, t)) = l.said && t > 0.4 { p.button(x + w * 0.5 - 108., 14. + h - 34., 180., 50., if l.k + 1 < l.steps.len() { "Go on" } else if l.n + 1 < LESSONS.len() { "Next lesson" } else { "I'm ready" }, Cmd::Next, true); }
    if let Some(at) = want.and_then(|c| place(p, g, c)) {
        let beat = 6. * (g.now * 4.).sin();
        if let Some(Cmd::Stand(h) | Cmd::Order(Act::Do(h, None))) = want && p.over != Some(h) {
            p.lie = Lie::Ground;
            p.pic("gen/ring", spot(h).x, spot(h).y, HEX.x, HEX.y, GOLD, 0.6 + 0.4 * (g.now * 4.).sin());
            p.lie = Lie::Page;
        }
        p.pic("gen/glow", at.x, at.y - 16., 90., 90., GOLD, 0.35);
        wedge(p, at - vec2(0., 20. - beat), 46., Vec2::Y, GOLD, 1.);
    }
}
/// Where the pointer stands for a click: over the button, or over whoever or whatever is on that hex.
fn place(p: &Canvas, g: &Game, c: Cmd) -> Option<Vec2> {
    let hex = match c { Cmd::Order(Act::Do(_, Some((_, h))) | Act::Do(h, None)) | Cmd::Stand(h) => Some(h), Cmd::Pick(id) => g.fight()?.find(id).map(|u| u.at), _ => None };
    let stays = matches!(c, Cmd::Order(Act::Do(h, None)) if g.stand != Some(h));
    if let Some(h) = hex.filter(|_| !stays) {
        let s = g.show.as_ref()?;
        let who = s.units.iter().find(|a| a.stands() && a.hex == h);
        return Some(who.map_or_else(|| far(spot(h)).0 - vec2(0., 6.), |a| { let (at, k) = head(s, a, p.art); at - vec2(0., 44. * k) }));
    }
    p.spots.iter().find(|s| s.1 == c).map(|s| vec2(s.0.center().x, s.0.min.y))
}
