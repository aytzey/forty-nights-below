//! The page you are on, the expedition you are in, and what your clicks mean.
use crate::{battle, book, dress::*, end, field::{self, near, spot}, kit::*, lesson::{self, Lecture}, night, notes, pages, paint::*, road, show::Show, story};
use nights_rules::*;
use serde::{Deserialize, Serialize};
use std::{fs::{File, TryLockError}, io::ErrorKind, path::{Path, PathBuf}};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cmd {
    Resume,
    /// A wood nobody has been in.
    New,
    Home,
    Quit,
    Open(Menu),
    Close,
    Sound,
    Music,
    Shake,
    Full,
    /// The skill you want to use.
    Aim(usize),
    /// Stand here, then choose a target. Again: only walk.
    Stand(Hex),
    /// Puts down whatever you had in mind: the hex, the skill, the part in your hand.
    Drop,
    /// This one of yours acts next. Before the first round: you lift this one off the ground.
    Pick(u32),
    /// A whole turn.
    Order(Act),
    /// Everybody of yours who hasn't acted stays where they are.
    Done,
    /// Whatever is left only runs: the fight is over.
    Release,
    /// Done by a key: asks first while two or more could act.
    Enough,
    /// The keys go through whom a skill can be used on, as if the mouse lay there.
    Point(Hex),
    /// Before the first round: this one stands there, thorns grow there, and it begins.
    Place(u32, Hex),
    Stake(Hex),
    Begin,
    No(&'static str),
    /// Down the stairs, on after the night, down once more.
    Next,
    /// Past the pictures of the story, or past the lessons.
    Skip,
    /// This lesson, by its number.
    Teach(usize),
    Door(usize),
    /// Turn back and go home.
    Back,
    /// A part you hold, and the one it is sewn onto.
    Take(usize),
    Sew(u32),
    /// Leaves whatever lies there.
    Pass,
    Touch(u32),
    /// At the fire: this one learns this.
    Learn(u32, Skill),
    /// In the evening: to the stairs or back, and a ruin that is mended.
    Choose(u32),
    Mend(House),
    /// The thorns from the Forge: into the hand, or back.
    Thorns,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Menu {
    Pause,
    /// The book, at this chapter and page.
    Book(usize, usize),
    /// A new wood buries the one you know.
    Bury,
    /// Home, and leave the Elder where it is.
    Turn,
    /// This one learns this for good.
    Learn(u32, Skill),
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Title,
    /// How it begins, one picture at a time.
    Story(usize),
    Run,
}

const VERSION: u32 = 18;
/// The bit of `learnt` for the story. The ones before it belong to the signs.
const STORY: u64 = 1 << 32;
/// And the one for the lessons.
pub const TAUGHT: u64 = 1 << 33;
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Save {
    version: u32,
    pub sound: bool,
    pub music: bool,
    pub full: bool,
    /// The picture never shakes.
    pub still: bool,
    /// What you have been taught, a bit each. And whatever has explained itself since, see `Note`.
    pub learnt: u64,
    pub known: u64,
    /// The tricks you have done on an expedition, a bit each.
    pub did: u16,
    pub run: Option<Run>,
    /// Land and view of the last fight: what lies there lies on the same ground.
    pub ground: Option<(usize, usize)>,
    /// One of the parts that lay there is taken.
    pub took: bool,
    /// Whoever had no mark before the last fight ended: one they have now is new.
    pub bare: Vec<u32>,
    /// What was here before could not be read.
    #[serde(skip)]
    pub lost: bool,
}
impl Default for Save {
    fn default() -> Self {
        Self { version: VERSION, sound: true, music: true, full: false, still: false, learnt: 0, known: 0, did: 0, run: None, ground: None, took: false, bare: vec![], lost: false }
    }
}
/// Next to the saves of older versions, under its own name.
fn location() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/share"))
        .join("dipkok/nights-18.json")
}
impl Save {
    /// Fails only when a file that could not be read could not be set aside either.
    fn load(path: &Path) -> std::io::Result<Self> {
        let text = match std::fs::read(path) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Self::older(path)),
            text => text.unwrap_or_default(),
        };
        let parse = || {
            let mut v: serde_json::Value = serde_json::from_slice(&text)?;
            let run = v.as_object_mut().and_then(|v| v.remove("run")).unwrap_or_default();
            let lost = !run.is_null();
            let mut s: Save = serde_json::from_value(v)?;
            s.run = serde_json::from_value(run).ok();
            serde_json::Result::Ok((lost && s.run.is_none() || s.version != VERSION, s))
        };
        let (bad, mut s) = parse().ok().filter(|s| s.1.version == VERSION).unwrap_or((true, Self::default()));
        s.lost = bad;
        if bad {
            // Never write over something we could not read. Settings and signs stay when only the descent is broken.
            let aside = (1..).map(|n| path.with_extension(format!("unread-{n}.json"))).find(|p| !p.exists()).unwrap();
            eprintln!("Can't read {}. Kept as {}.", path.display(), aside.display());
            std::fs::rename(path, aside)?;
            s.store(path);
        }
        Ok(s)
    }
    /// What older versions left: their settings. Their winters follow other rules and stay in their own file.
    fn older(path: &Path) -> Self {
        let mut s = Self::default();
        let Some(v) = ["nights-17.json", "nights-16.json", "nights-15.json", "nights-14.json", "nights-13.json", "nights-12.json", "nights-11.json", "nights-10.json", "nights-9.json"].iter().find_map(|n| serde_json::from_slice::<serde_json::Value>(&std::fs::read(path.with_file_name(n)).ok()?).ok()) else { return s };
        let flag = |k: &str, or: bool| v[k].as_bool().unwrap_or(or);
        (s.sound, s.music, s.full, s.still) = (flag("sound", true), flag("music", true), flag("full", false), flag("still", false));
        s
    }
    fn store(&self, path: &Path) -> bool {
        let write = || {
            std::fs::create_dir_all(path.parent().unwrap())?;
            let tmp = path.with_extension("tmp");
            std::fs::write(&tmp, serde_json::to_vec(self)?)?;
            std::fs::rename(tmp, path)
        };
        let done = write();
        if let Err(e) = &done {
            eprintln!("Can't save to {}: {e}", path.display());
        }
        done.is_ok()
    }
}

/// Takes the place of the only copy of the game. True when another one has it; where files can't be locked, nobody does.
fn claim(path: &Path) -> (bool, Option<File>) {
    let _ = std::fs::create_dir_all(path.parent().unwrap());
    let file = File::create(path.with_extension("lock")).ok();
    (file.as_ref().is_some_and(|f| matches!(f.try_lock(), Err(TryLockError::WouldBlock))), file)
}

#[test]
fn the_second_copy_knows_it_and_the_first_lets_go() {
    let path = std::env::temp_dir().join(format!("nights-claim-{}.json", std::process::id()));
    let first = claim(&path);
    assert!(!first.0 && claim(&path).0);
    drop(first);
    assert!(!claim(&path).0);
    let _ = std::fs::remove_file(path.with_extension("lock"));
}

/// A click that came too early: where, on what, when, and whether it was the only one.
struct Early {
    at: Vec2,
    on: Under,
    when: f32,
    lone: bool,
}
/// What the picture shows under the mouse: whom, as it is now. Beside the board, whose turn it is.
type Under = (Option<Hex>, Option<(u32, Option<Wild>)>, Option<u32>);

const SLEEPWALKS: &str = "That one sleepwalks, and starts where they woke up.";
/// Why nobody can be put on this hex before it begins.
fn barred(f: &Fight, h: Hex) -> Option<&'static str> {
    match (f.on(h), f.board.tile(h)) {
        (Some(o), _) if o.is(Quirk::Sleepwalker) => Some(SLEEPWALKS),
        _ if h.0 >= YOURS => Some("Too far out. The first four columns are yours."),
        (_, Tile::Rock) => Some("That rock was here first."),
        (_, Tile::Water) => Some("That is deep water."),
        (_, Tile::Pit) => Some("That is a pit."),
        (Some(o), _) if !o.man() => Some("That place is taken."),
        _ => None,
    }
}
/// Why a skill that is ready can't be used on this one from anywhere.
fn blocked(f: &Fight, u: &Figure, s: Skill, o: &Figure) -> &'static str {
    let (least, most) = s.reach();
    let map = f.reach(u.id);
    let from = |least: i32| Hex::all().any(|h| map[h.idx()].is_some() && (least..=most).contains(&h.dist(o.at)));
    match s.aim() {
        Aim::Foe if o.man() => "Not at a friend.",
        Aim::Me => "That needs no target. Click the skill again.",
        Aim::Line => "That starts on a hex beside you.",
        _ if from(least) => "Something is in the way.",
        _ if from(0) => "Too near for that.",
        _ => "Out of reach.",
    }
}

/// What the order under your cursor leads to.
pub struct Plan {
    pub act: Act,
    pub sight: Sight,
    /// The field afterwards, with every roll in the middle, and what the beasts would do then.
    pub then: Fight,
    pub signs: Vec<battle::Omen>,
}

/// Something that has just happened to one of yours. It is shown before the page goes on.
pub struct Told {
    pub who: u32,
    pub all: Vec<Deal>,
    pub t: f32,
    /// The expedition as the page showed it, if the next page is waiting.
    pub was: Option<Run>,
}

pub struct Game {
    pub save: Save,
    pub page: Page,
    pub menu: Option<Menu>,
    pub show: Option<Show>,
    /// The lesson that is on. The expedition waits meanwhile.
    pub lesson: Option<Box<Lecture>>,
    /// The skill you have chosen, and the hex you want to stand on first.
    pub slot: usize,
    pub stand: Option<Hex>,
    /// The hex the keys have gone to. Any move of the mouse lets go of it.
    pub keyed: Option<Hex>,
    /// Before the first round: the one of yours you carry.
    pub carried: Option<u32>,
    pub plan: Option<Plan>,
    /// What the beasts will do if you do nothing more. Empty while somebody acts.
    pub signs: Vec<battle::Omen>,
    pub memory: std::cell::RefCell<battle::Memory>,
    /// You have been asked whether you mean this. And whether the others should really stay.
    warned: Option<Cmd>,
    asked: bool,
    /// The last moment something moved on the board or Space went down.
    stirred: f32,
    /// Shift is held: you want to see what all of them are up to.
    pub look: bool,
    /// The part in your hand.
    pub held: Option<usize>,
    pub told: Option<Told>,
    /// The thorns from the Forge are in your hand.
    pub thorns: bool,
    /// The house that has just been mended, and when.
    pub risen: Option<(House, f32)>,
    /// The sign on the page, and how long you could read it. And whether you have learnt something this turn.
    pub noted: Option<(notes::Note, f32)>,
    pub taught: bool,
    /// Seconds on this page or stage.
    pub t: f32,
    pub now: f32,
    /// 1 right after a change of scene, then down to 0.
    pub veil: f32,
    pub refusal: Option<(String, f32)>,
    pub sounds: Vec<&'static str>,
    /// Sounds of the board, each with its own loudness and speed.
    pub cues: Vec<crate::show::Cue>,
    pub hot: Option<Cmd>,
    /// What the cursor rests on, and since when.
    rest: std::cell::Cell<(u32, f32)>,
    /// Everything the page offers, and where. And its golden buttons.
    pub spots: Vec<(Rect, Cmd)>,
    gold: Vec<Cmd>,
    /// For the tests: every word on the page, and every card with the number of words before it.
    pub words: Vec<(Rect, String)>,
    pub cards: Vec<(usize, Rect)>,
    /// The hex under the mouse.
    pub over: Option<Hex>,
    /// A click on the board that came before your turn did.
    early: Option<Early>,
    /// Where and when you last clicked for something that counts, or only to hurry the others.
    pressed: (Vec2, f32),
    /// What plays now is your own order, not somebody else's.
    mine: bool,
    /// A new scene is up: paintings of the last one can go.
    fresh: bool,
    /// The last save did not reach the disk.
    pub unsaved: bool,
    /// Another copy of the game is open, and the save is its own. This one only plays.
    twice: bool,
    /// Whoever holds this file is the first copy. It lets go when the program ends, however it ends.
    _lock: Option<File>,
    /// You want to leave.
    pub quit: bool,
    /// The button is down, and where it went down.
    grip: Option<Vec2>,
    /// Where the cursor lay when this page opened, and when it last clicked there. Nothing once it has moved.
    came: Option<(Vec2, f32)>,
    /// Where the cursor was, and where the eye leans, a little behind it.
    pub mouse: Vec2,
    lean: Vec2,
    path: PathBuf,
}
impl Game {
    pub fn load() -> Self {
        let path = location();
        let (twice, _lock) = claim(&path);
        Self { twice, _lock, ..Self::open(path) }
    }
    pub fn open(path: PathBuf) -> Self {
        let (save, path) = match Save::load(&path) {
            Ok(s) => (s, path),
            // Play on, but beside the file that is in the way.
            Err(_) => (Save { lost: true, ..default() }, path.with_extension("new.json")),
        };
        Self {
            save, page: Page::Title, menu: None, show: None, lesson: None, slot: 0, stand: None, keyed: None, carried: None, plan: None, signs: vec![], memory: default(), warned: None, asked: false, stirred: 0., look: false, held: None, told: None, thorns: false, risen: None, noted: None, taught: false, t: 0., now: 0., veil: 2., refusal: None, sounds: vec![], cues: vec![], hot: None, rest: default(), spots: vec![], gold: vec![], words: vec![], cards: vec![], over: None, early: None, pressed: (Vec2::ZERO, -9.), mine: false, fresh: true, unsaved: false, twice: false, _lock: None,
            quit: false, grip: None, came: None, mouse: Vec2::ZERO, lean: Vec2::ZERO, path,
        }
    }
    /// Whatever is on the page: a lesson, or your expedition.
    pub fn run(&self) -> Option<&Run> {
        self.lesson.as_ref().map(|l| &l.run).or(self.save.run.as_ref())
    }
    pub fn fight(&self) -> Option<&Fight> {
        self.run()?.fight()
    }
    /// The board waits for you.
    pub fn idle(&self) -> bool {
        self.page == Page::Run && self.lesson.as_ref().is_none_or(|l| !l.waits()) && self.fight().is_some_and(|f| matches!(f.next(), Next::You(_))) && self.show.as_ref().is_some_and(|s| !s.busy())
    }
    /// The board waits for you to say who stands where.
    pub fn placing(&self) -> bool {
        self.page == Page::Run && self.fight().is_some_and(|f| f.next() == Next::Place) && self.show.as_ref().is_some_and(|s| !s.busy())
    }
    /// Whoever waits for your order.
    pub fn me(&self) -> Option<&Figure> {
        let f = self.fight()?;
        if let Next::You(id) = f.next() { f.find(id) } else { None }
    }
    /// Every hex a skill can be used on this turn, from where you want to stand if it happens there.
    pub fn aims(&self, slot: usize) -> Vec<Hex> {
        let (Some(f), Some(u)) = (self.fight(), self.me()) else { return vec![] };
        // The hex they are on already is no choice.
        let Some(h) = self.stand.filter(|&h| !f.again && h != u.at) else { return f.aims(slot) };
        let all = match u.person().and_then(|p| p.skills[slot]).map(Skill::aim) {
            Some(Aim::Me) => vec![h],
            Some(Aim::Line) => h.near().collect(),
            _ => f.aims(slot),
        };
        all.into_iter().filter(|&at| f.after(Act::Do(h, Some((slot, at))), 0).is_some()).collect()
    }
    /// What a click on this hex means, if you come from the side of `near`.
    pub fn click(&self, h: Hex, near: Option<Hex>) -> Cmd {
        let (Some(f), Some(u)) = (self.fight(), self.me()) else { return Cmd::No("Wait.") };
        let there = |s: &Hex| *s != u.at || f.after(Act::Do(*s, Some((self.slot, h))), 0).is_some();
        if self.aims(self.slot).contains(&h) && let Some(from) = self.stand.filter(there).or_else(|| f.stand(self.slot, h, near)) { return Cmd::Order(Act::Do(from, Some((self.slot, h)))) }
        match f.on(h) {
            // Only the skill you have chosen yourself reaches a friend. Any other click on one who can still act picks them.
            Some(o) if o.id != u.id && f.hands().contains(&o.id) => Cmd::Pick(o.id),
            Some(o) if o.id != u.id => Cmd::No(match u.person().and_then(|p| p.skills[self.slot]) {
                _ if f.again => "Only a walk now.",
                Some(s) if o.man() && s.aim() != Aim::Anybody => "That one is through for this round.",
                Some(_) if u.rest[self.slot] > 0 => "Not ready yet.",
                Some(Skill::Switch) if u.firm() => "You stand too firm to trade places.",
                Some(Skill::Heave | Skill::Drag | Skill::Switch) if o.firm() => "Nothing moves that one.",
                Some(_) if self.stand.is_some() && f.aims(self.slot).contains(&h) => "Not from the hex you chose.",
                Some(s) => blocked(f, u, s, o),
                None => "Wait.",
            }),
            // On themselves: from right here, or never mind. No turn ends by it, for that there is a button.
            Some(_) if f.again => Cmd::No("Click where to go, or stay."),
            Some(_) => if self.stand == Some(h) { Cmd::Drop } else { Cmd::Stand(h) },
            _ if f.reach(u.id)[h.idx()].is_none() => Cmd::No(match f.board.tile(h) {
                Tile::Rock => "That is a rock.",
                Tile::Water => "Too deep. Nobody here can swim.",
                Tile::Pit => "Nobody goes down there on purpose.",
                _ if u.pinned => "Pinned. No walking this turn.",
                _ => "Too far for one turn.",
            }),
            _ if self.stand == Some(h) || f.again => Cmd::Order(Act::Do(h, None)),
            _ => Cmd::Stand(h),
        }
    }
    /// One of yours may stand here before it begins, or the thorns in your hand.
    pub fn may(&self, h: Hex) -> bool {
        self.fight().is_some_and(|f| if self.thorns { f.stakes(h) } else { barred(f, h).is_none() })
    }
    /// What a click on this hex means before it begins.
    pub fn lay(&self, h: Hex) -> Option<Cmd> {
        let f = self.fight()?;
        if self.thorns { return Some(if f.stakes(h) { Cmd::Stake(h) } else { Cmd::No("Thorns need free ground, on your side of the beasts.") }) }
        let Some(id) = self.carried else {
            return match f.on(h) {
                Some(u) if u.man() => Some(Cmd::Pick(u.id)),
                Some(_) => Some(Cmd::No("That one isn't yours to move.")),
                None => barred(f, h).is_none().then_some(Cmd::No("Click one of yours first.")),
            };
        };
        Some(barred(f, h).map_or(Cmd::Place(id, h), Cmd::No))
    }
    /// Before it begins yours slide to where you have put them, and the one you carry hangs at the cursor.
    fn slide(&mut self, cursor: Vec2, dt: f32) {
        if !self.placing() { return }
        let (Some(Stage::Fight(f)), Some(s)) = (self.save.run.as_ref().map(|r| &r.stage), &mut self.show) else { return };
        for a in &mut s.units {
            let Some(u) = f.find(a.id).filter(|u| u.man()) else { continue };
            let held = self.carried == Some(a.id) && cursor.x > -900.;
            let to = if held { near(cursor).clamp(vec2(60., 200.), vec2(1540., 700.)) } else { spot(u.at) };
            a.hex = u.at;
            a.at = a.at.lerp(to, 1. - (-dt * 22.).exp());
            a.lift = if held { 14. } else { (a.at.distance(to) * 0.2).min(14.) };
        }
    }
    /// Seconds the cursor has rested on this.
    pub fn rests(&self, on: u32) -> f32 {
        let (was, since) = self.rest.get();
        if was != on { self.rest.set((on, self.now)) }
        if was != on { 0. } else { self.now - since }
    }
    fn go(&mut self, page: Page) {
        self.page = page;
        self.menu = None;
        self.scene();
    }
    /// A new page or a new stage of the expedition.
    fn scene(&mut self) {
        (self.t, self.veil, self.fresh, self.held, self.told, self.came) = (0., 1., true, None, None, Some((self.mouse, self.now)));
        // What lies there after a fight lies on the ground of that fight.
        if self.lesson.is_none() && !matches!(self.run().map(|r| &r.stage), Some(Stage::Spoils { .. })) { (self.save.ground, self.save.took, self.save.bare) = (self.fight().map(|f| (f.board.place, f.board.view)), false, vec![]) }
        self.show = self.fight().map(Show::new);
        self.turn();
    }
    /// Somebody else's turn: what you had in mind is gone.
    fn turn(&mut self) {
        (self.slot, self.stand, self.keyed, self.carried, self.plan, self.warned, self.noted, self.taught, self.thorns) = (0, None, None, None, None, None, None, false, false);
        self.signs.clear();
        // Whatever was said has been answered.
        self.refusal = None;
    }
    /// What is asked before an order is given, once: its walk alone could kill whoever takes it, or the click may have been meant to pick a friend.
    fn doubt(&self, a: Act) -> Option<String> {
        let u = self.me().filter(|_| self.warned != Some(Cmd::Order(a)))?;
        let (f, Act::Do(to, skill)) = (self.fight()?, a);
        if let Some((slot, at)) = skill && let Some(o) = f.on(at).and_then(Figure::person).filter(|o| o.id != u.id && f.hands().contains(&o.id)) {
            return Some(format!("Click again for {} on {}. The face below picks them instead.", u.person()?.skills[slot]?.name(), o.name()))
        }
        let (toll, who) = (f.reach(u.id)[to.idx()]?.0, u.person()?.name());
        if toll < u.hp.max(1) || u.hp <= 0 && f.gentle { return None }
        Some(if u.hp > 0 { format!("That walk takes all the HP {who} has left. Click again if you mean it.") } else { format!("Any scratch can bring {who} down now, and that walk is one. Click again if you mean it.") })
    }
    fn under(&self) -> Under {
        let who = self.over.and_then(|h| self.show.as_ref()?.units.iter().find(|a| a.stands() && a.hex == h));
        (self.over, who.map(|a| (a.id, a.beast().and_then(|b| b.wild))), self.show.as_ref().filter(|_| self.over.is_none()).and_then(|s| s.turn))
    }
    /// The mouse has just clicked right here, for something that counts or to hurry the others. The second half of a double click is no new order, and neither is one click too many.
    pub fn hasty(&self) -> bool {
        self.pressed.0.distance(self.mouse) < 30. && self.now - self.pressed.1 < 0.5
    }
    /// On the board a click counts when it is your turn. One that came a moment before counts as soon as it is, if nothing under it has changed.
    fn timely(&mut self, hit: bool, at: Vec2) -> Option<Cmd> {
        const EARLY: f32 = 0.4;
        let orders = |c: &Cmd| matches!(c, Cmd::Order(_) | Cmd::Stand(_) | Cmd::Aim(_) | Cmd::Pick(_) | Cmd::Done | Cmd::Release | Cmd::Begin | Cmd::No(_));
        let again = hit && self.hasty();
        let waits = self.idle() || self.placing();
        if again || hit && !waits && !self.mine { self.pressed = (at, self.now) }
        if !waits {
            if hit && !again { self.early = Some(Early { at, on: self.under(), when: self.now, lone: self.early.is_none() }) }
            return self.hot.filter(|c| hit && !orders(c));
        }
        let early = self.early.take();
        // Whoever you carry goes back when you click beside the board.
        if hit { return self.hot.or(self.carried.map(|_| Cmd::Drop)).filter(|c| !again || !orders(c)) }
        // Whoever clicks again and again only wants them to hurry.
        early.filter(|e| self.now - e.when < EARLY && (e.lone || self.mine) && e.at.distance(at) < 12. && e.on == self.under()).and(self.hot).filter(orders)
    }
    fn store(&mut self) {
        self.unsaved = !self.twice && !self.save.store(&self.path);
    }
    fn refuse(&mut self, why: impl Into<String>) {
        self.refusal = Some((why.into(), 0.));
        self.sounds.push("no");
    }
    /// This lesson begins, or the one after the last: back to where you came from.
    fn teach(&mut self, n: usize, back: Page) {
        self.lesson = (n < LESSONS.len()).then(|| Box::new(Lecture::new(n, back)));
        if self.lesson.is_none() {
            self.save.learnt |= TAUGHT;
            self.store();
        }
        self.go(if self.lesson.is_some() { Page::Run } else { back });
    }
    /// Nobody has shown you anything yet, and nothing has begun.
    fn green(&self) -> bool {
        self.save.learnt & TAUGHT == 0 && self.save.run.as_ref().is_some_and(|r| r.trip == 1 && matches!(r.stage, Stage::Home))
    }
    /// A step of the expedition that opens another page. What it tells is played there.
    fn advance(&mut self, step: impl FnOnce(&mut Run) -> Vec<Event>) {
        let Some(run) = &mut self.save.run else { return };
        let events = step(run);
        self.scene();
        if let Some(s) = &mut self.show { s.play(events) }
        self.store();
    }
    /// Something you do on the board.
    fn board(&mut self, step: impl FnOnce(&mut Fight) -> Vec<Event>) {
        let Some(Stage::Fight(f)) = played(&mut self.lesson, &mut self.save.run).map(|r| &mut r.stage) else { return };
        let events = step(f);
        self.done(events)
    }
    /// Your order is given: now it plays.
    fn done(&mut self, events: Vec<Event>) {
        self.happened(&events);
        if let Some(s) = &mut self.show { s.play(events) }
        // Whoever only stands elsewhere before it begins has not had a turn.
        let taught = self.taught && self.fight().is_some_and(|f| f.next() == Next::Place);
        self.turn();
        (self.mine, self.taught) = (true, taught);
        self.store();
    }
    /// What has happened: a lesson looks at it, and a trick on an expedition counts.
    fn happened(&mut self, events: &[Event]) {
        if let Some(l) = &mut self.lesson { return l.seen.extend(events.iter().cloned()) }
        for e in events { if let Event::Ruse(r, _) = e { self.save.did |= 1 << *r as u16 } }
    }
    /// In a lesson that is what the next look at the board is about.
    fn given(&mut self) {
        if let Some(l) = &mut self.lesson { l.given = true }
    }
    /// Something on the page you are on. If the page is another one afterwards, it opens.
    fn tend(&mut self, sound: &'static str, step: impl FnOnce(&mut Run)) {
        let Some(run) = &mut self.save.run else { return };
        let was = std::mem::discriminant(&run.stage);
        step(run);
        if std::mem::discriminant(&run.stage) != was { self.scene() }
        self.held = None;
        self.sounds.push(sound);
        self.store();
    }
    /// Something grows on one of yours. If that was the last thing here, the next page waits until it has been seen.
    fn give(&mut self, sound: &'static str, who: u32, all: Vec<Deal>, step: impl FnOnce(&mut Run) -> bool) {
        let Some(run) = &mut self.save.run else { return };
        let was = run.clone();
        if !step(run) { return }
        let gone = std::mem::discriminant(&run.stage) != std::mem::discriminant(&was.stage);
        (self.held, self.told) = (None, Some(Told { who, all, t: 0., was: gone.then_some(was) }));
        self.sounds.push(sound);
        self.store();
    }
    /// The next page waits for something on this one.
    pub fn waits(&self) -> Option<&Told> {
        self.told.as_ref().filter(|t| t.was.is_some())
    }
    pub fn command(&mut self, c: Cmd) {
        notes::learn(self, c);
        self.asked &= c == Cmd::Enough;
        self.warned = self.warned.filter(|w| *w == c);
        self.sounds.extend(match c {
            Cmd::Next if matches!(self.page, Page::Story(_)) => Some("paper"),
            Cmd::Order(_) | Cmd::Done | Cmd::Release | Cmd::Enough | Cmd::Stand(_) | Cmd::Drop | Cmd::No(_) | Cmd::Sew(_) | Cmd::Pass | Cmd::Touch(_) => None,
            Cmd::Door(_) | Cmd::Back => Some("leave"),
            Cmd::Next if matches!(self.run().map(|r| &r.stage), Some(Stage::Home)) => Some("stair"),
            Cmd::Choose(_) => Some("step"),
            Cmd::Mend(_) => Some("yeni"),
            Cmd::Learn(..) if self.menu.is_some() => Some("yeni"),
            Cmd::Begin => Some("short-bell"),
            Cmd::Stake(_) => Some("dig"),
            Cmd::Place(..) | Cmd::Pick(_) => Some("step"),
            Cmd::Open(Menu::Book(..)) => Some("paper"),
            _ => Some("sec"),
        });
        match c {
            Cmd::New if self.menu.is_none() && self.run().is_some_and(|r| !matches!(r.stage, Stage::Spring(_))) => self.menu = Some(Menu::Bury),
            Cmd::New => {
                // NIGHTS_SEED: the same wood again, for comparing pictures.
                let seed = std::env::var("NIGHTS_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64));
                self.save.run = Some(Run::new(seed));
                self.store();
                if self.save.learnt & STORY == 0 { self.go(Page::Story(0)) } else { self.command(Cmd::Resume) }
            }
            Cmd::Next if let Page::Story(i) = self.page && i + 1 < story::STORY.len() => self.go(Page::Story(i + 1)),
            Cmd::Next | Cmd::Skip if self.page != Page::Run => {
                self.save.learnt |= STORY;
                self.store();
                self.command(Cmd::Resume)
            }
            Cmd::Teach(n) => self.teach(n, self.lesson.as_ref().map_or(self.page, |l| l.back)),
            Cmd::Skip => if let Some(l) = &self.lesson { self.teach(LESSONS.len(), l.back) },
            Cmd::Next if let Some(l) = &mut self.lesson => match l.next() {
                (true, true) => self.scene(),
                (true, false) => self.turn(),
                _ => {
                    let (n, back) = (l.n, l.back);
                    notes::drilled(&mut self.save, LESSONS[n]);
                    self.teach(n + 1, back)
                }
            },
            Cmd::Resume if self.green() => self.teach(0, Page::Run),
            Cmd::Resume => self.go(Page::Run),
            Cmd::Home => {
                self.lesson = None;
                self.store();
                self.go(Page::Title)
            }
            Cmd::Quit => {
                self.store();
                self.quit = true;
            }
            Cmd::Open(m) => self.menu = Some(m),
            Cmd::Close => self.menu = None,
            Cmd::Sound => { self.save.sound ^= true; self.store() }
            Cmd::Music => { self.save.music ^= true; self.store() }
            Cmd::Shake => { self.save.still ^= true; self.store() }
            Cmd::Full => { self.save.full ^= true; self.store() }
            Cmd::Aim(i) => (self.slot, self.keyed, self.plan) = (i, None, None),
            Cmd::Point(h) => self.keyed = Some(h),
            Cmd::Stand(h) => { (self.stand, self.plan) = (Some(h), None); self.sounds.push("step") }
            Cmd::Drop => {
                (self.slot, self.stand, self.keyed, self.carried, self.plan, self.held, self.thorns) = (0, None, None, None, None, None, false);
                self.sounds.push("shut")
            }
            Cmd::Order(a) if let Some(why) = self.doubt(a) => {
                self.warned = Some(c);
                self.refuse(why)
            }
            Cmd::Order(a) => {
                let Some(run) = played(&mut self.lesson, &mut self.save.run) else { return };
                match run.act(a) { Ok(events) => self.done(events), Err(why) => return self.refuse(why) }
                self.given();
            }
            Cmd::Done => {
                self.board(|f| {
                    let (round, mut all) = (f.round, vec![]);
                    while f.round == round && let Next::You(id) = f.next() { let at = f.find(id).unwrap().at; all.extend(f.act(Act::Do(at, None)).unwrap_or_default()) }
                    all
                });
                self.given();
            }
            Cmd::Release => { self.board(Fight::release); self.given() }
            Cmd::Pick(id) if self.placing() => {
                if self.fight().and_then(|f| f.find(id)).is_some_and(|u| u.is(Quirk::Sleepwalker)) { return self.refuse(SLEEPWALKS) }
                (self.carried, self.plan, self.thorns) = (Some(id), None, false);
            }
            Cmd::Pick(id) => {
                self.board(|f| { f.pick(id); vec![] });
                if let Some(s) = &mut self.show { s.turn = Some(id) }
            }
            Cmd::Enough => {
                let left = self.fight().map_or(0, |f| f.hands().len());
                // The last one may have another walk after this, and that is not decided yet.
                if let Some(at) = self.me().filter(|_| left < 2).map(|u| u.at) { return self.command(Cmd::Order(Act::Do(at, None))) }
                if std::mem::replace(&mut self.asked, true) { return self.command(Cmd::Done) }
                self.refuse(format!("{} of yours can still act. Once more if they should stay.", if left == 2 { "Two" } else { "All three" }))
            }
            Cmd::Place(id, h) => self.board(|f| { f.place(id, h); vec![] }),
            Cmd::Thorns => (self.thorns, self.carried) = (!self.thorns, None),
            Cmd::Stake(h) => {
                self.thorns = false;
                self.board(|f| { f.stake(h); vec![] })
            }
            // They are only good for this one fight.
            Cmd::Begin if self.warned.is_none() && self.fight().is_some_and(|f| f.stakes > 0) => {
                self.warned = Some(c);
                self.refuse("The Forge's thorns are still in the bag. Click again to begin.")
            }
            Cmd::Begin => self.board(Fight::open),
            Cmd::No(why) => {
                self.carried = None;
                self.refuse(why)
            }
            Cmd::Next if self.waits().is_some() => self.scene(),
            Cmd::Next => match self.run().map(|r| &r.stage) {
                // What is given in the evening is gone in the morning, so that is asked once.
                Some(Stage::Home) if self.warned.is_none() && self.run().is_some_and(|r| r.mend > 0 || !r.shelf.is_empty()) => {
                    self.warned = Some(c);
                    self.refuse(if self.run().unwrap().mend > 0 { "You may still mend a ruin. Click again to go." } else { "A part still lies on the Market's table. Click again to go." })
                }
                Some(Stage::Home) => self.advance(Run::go),
                // A click leads to the next moment of the night, and out of it after the last.
                Some(Stage::Night(d)) if let Some(t) = night::next(self.run().unwrap(), d, self.t) => self.t = t,
                _ => self.advance(|r| { r.wake(); vec![] }),
            },
            Cmd::Door(i) => {
                let chest = self.run().and_then(|r| r.doors().get(i)).is_some_and(|d| d.room == Room::Chest);
                self.sounds.push(if chest { "chest" } else { "door" });
                self.advance(|r| r.enter(i))
            }
            Cmd::Back if self.menu.is_none() => self.menu = Some(Menu::Turn),
            Cmd::Back => {
                self.menu = None;
                self.advance(|r| { r.turn_back(); vec![] })
            }
            Cmd::Take(i) => self.held = if self.held == Some(i) { None } else { Some(i) },
            Cmd::Choose(id) => self.tend("step", |r| { r.choose(id); }),
            Cmd::Mend(h) => {
                self.risen = Some((h, self.now));
                self.tend("dig", |r| { r.mend(h); })
            }
            Cmd::Sew(id) if matches!(self.run().map(|r| &r.stage), Some(Stage::Home)) => {
                let Some(i) = self.held else { return };
                let all = self.run().and_then(|r| r.shelf.get(i)).map(|&w| Deal::Grows(w)).into_iter().collect();
                self.give("wear", id, all, |r| r.buy(i, id))
            }
            Cmd::Sew(id) => {
                let (Some(i), Some(Stage::Spoils { parts, .. })) = (self.held, self.run().map(|r| &r.stage)) else { return };
                let all = parts.get(i).map(|&w| Deal::Grows(w)).into_iter().collect();
                self.save.took = true;
                self.give("wear", id, all, |r| r.sew(i, id));
                // The page stays as it is, without the part and with it on them.
                let (Some(run), Some(Told { was: Some(was), .. })) = (&self.save.run, &mut self.told) else { return };
                was.people = run.people.clone();
                if let Stage::Spoils { parts, .. } = &mut was.stage { parts.remove(i); }
            }
            // What lies there is gone for good, so that is asked once.
            Cmd::Pass if self.warned.is_none() && matches!(self.run().map(|r| &r.stage), Some(Stage::Spoils { parts, .. }) if !parts.is_empty()) => {
                self.warned = Some(c);
                self.refuse("You may still take something. Click again to leave it here.")
            }
            Cmd::Pass => self.tend("leave", Run::pass),
            Cmd::Touch(id) => {
                let all = self.run().and_then(|r| r.deal(id)).unwrap_or_default();
                let Some(Stage::Strange(thing)) = self.run().map(|r| &r.stage) else { return };
                let sound = match thing { Thing::Fruit => "eat", Thing::Grave => "dig", Thing::Ring => "smoke", Thing::Rope => "long-bell" };
                self.give(sound, id, all, |r| r.touch(id))
            }
            Cmd::Learn(id, s) if self.menu.is_none() => self.menu = Some(Menu::Learn(id, s)),
            Cmd::Learn(id, s) => {
                self.menu = None;
                self.advance(|r| { r.learn(id, s); vec![] })
            }
        }
    }
    pub fn update(&mut self, dt: f32) {
        self.now += dt;
        if self.menu.is_none() { self.t += dt }
        self.veil = (self.veil - dt * 2.4).max(0.);
        if let Some(r) = &mut self.refusal {
            r.1 += dt;
            if r.1 > 1.6 + r.0.len() as f32 * 0.02 { self.refusal = None }
        }
        if self.page != Page::Run || self.menu.is_some() { return }
        if let Some(t) = &mut self.told { t.t += dt }
        // A part has been looked at while it was in your hand.
        if self.waits().is_some_and(|t| t.t > 1.5 && matches!(t.was, Some(Run { stage: Stage::Spoils { .. }, .. }))) { self.scene() }
        if let Some(run) = self.run() {
            let due = match &run.stage { Stage::Night(d) => night::cues(run, d), Stage::End(f) => end::cues(run, *f), _ => vec![] };
            self.cues.extend(due.into_iter().filter(|c| c.0 > self.t - dt && c.0 <= self.t).map(|c| c.1));
        }
        if let Some(l) = &mut self.lesson { l.tick(dt) }
        let (Some(run), Some(show)) = (played(&mut self.lesson, &mut self.save.run), &mut self.show) else { return };
        let Stage::Fight(f) = &run.stage else { return };
        show.calm = self.save.still;
        show.update(dt, f);
        self.cues.append(&mut show.sounds);
        if show.busy() { return }
        if let Some(l) = &mut self.lesson {
            if l.judge() { return self.scene() }
            if l.waits() { return }
        }
        let lesson = self.lesson.is_some();
        let Some(run) = played(&mut self.lesson, &mut self.save.run) else { return };
        match run.fight().map_or(Next::Place, Fight::next) {
            Next::Other(_) => {
                let events = run.step();
                show.play(events.clone());
                self.happened(&events);
                self.turn();
                self.mine = false;
                // Your own turn is a good place to come back to.
                if self.me().is_some() { self.store() }
            }
            Next::Over(won) if !lesson && show.over.is_some_and(|o| o.1 > if won { 1.8 } else { 3.5 }) => {
                self.save.bare = run.trio().filter(|p| p.mark.is_none()).map(|p| p.id).collect();
                self.advance(|r| { r.leave(); vec![] });
                if self.run().is_some_and(|r| r.trio().any(|p| p.mark.is_some() && self.save.bare.contains(&p.id))) { self.sounds.push("yeni") }
            }
            _ => {}
        }
    }
    /// The page asks something and you have had time to see what.
    pub fn settled(&self) -> bool {
        self.menu.is_some() || self.page != Page::Run || self.fight().is_some() || self.t > 0.45
    }
    /// One step back: what a right click does, and Escape before it opens the menu.
    fn back(&self) -> Option<Cmd> {
        if self.menu.is_some() { return Some(Cmd::Close) }
        if matches!(self.page, Page::Story(_)) { return Some(Cmd::Skip) }
        (self.held.is_some() || self.thorns || self.carried.is_some() || self.keyed.is_some() || self.stand.is_some() || self.slot != 0).then_some(Cmd::Drop)
    }
    /// What a key does here.
    fn key(&self, keys: &Input) -> Option<Cmd> {
        use KeyCode::*;
        let hit = |k| keys.just_pressed(k);
        let digit = [Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7].into_iter().position(hit);
        let go = hit(Enter) || hit(NumpadEnter) || hit(Space);
        if hit(F11) { return Some(Cmd::Full) }
        if hit(KeyH) && !matches!(self.menu, Some(Menu::Book(..))) { return Some(Cmd::Open(book::about(self))) }
        if let Some(Menu::Book(n, k)) = self.menu && hit(Tab) { return Some(Cmd::Open(book::turn(self, n, k))) }
        if hit(Escape) && let Some(c) = self.back() { return Some(c) }
        if matches!(self.page, Page::Story(_)) { return go.then_some(Cmd::Next) }
        if let ([c], true, true) = (&self.gold[..], go, self.menu.is_some() || self.show.is_none()) { return Some(*c) }
        let run = self.run().filter(|_| self.menu.is_none() && self.page == Page::Run)?;
        if hit(Escape) { return Some(Cmd::Open(Menu::Pause)) }
        // Growing is looked at first, also where the page has no button for it.
        if self.waits().is_some() { return go.then_some(Cmd::Next) }
        match &run.stage {
            // Whoever pressed it twice to get here has seen nothing yet.
            Stage::Fight(_) if self.placing() => (go && self.t > 1.5 && self.now - self.stirred > 0.5).then_some(Cmd::Begin),
            Stage::Fight(f) => {
                let u = self.me().filter(|_| self.idle())?;
                let skill = |d: usize| match u.person().and_then(|q| q.skills[d]).map(Skill::aim) {
                    None => Cmd::No("Nothing learnt yet."),
                    _ if u.rest[d] > 0 => Cmd::No("Not ready yet."),
                    _ if self.slot != d => Cmd::Aim(d),
                    // As with the mouse: what needs no target happens at the second press. Anything else goes on to the next target, the nearest first.
                    Some(Aim::Me) => { let from = self.stand.unwrap_or(u.at); Cmd::Order(Act::Do(from, Some((d, from)))) }
                    _ => {
                        let mut all = self.aims(d);
                        all.sort_by_key(|h| (h.dist(u.at), *h));
                        let next = all.iter().position(|h| Some(*h) == self.keyed).map_or(0, |k| k + 1);
                        all.get(next).or(all.first()).map_or(Cmd::No("Nobody in reach."), |&h| Cmd::Point(h))
                    }
                };
                if let Some(d) = digit.filter(|&d| d < 4 && !f.again) { return Some(skill(d)) }
                if hit(Tab) {
                    let mut all = f.hands();
                    all.sort();
                    let next = all.iter().find(|&&id| id > u.id).or(all.first()).filter(|&&id| id != u.id);
                    return Some(next.map_or(Cmd::No("Nobody else can act now."), |&id| Cmd::Pick(id)))
                }
                match (self.keyed, self.stand) {
                    _ if !go => None,
                    (Some(_), _) => self.hot,
                    (_, Some(h)) => Some(Cmd::Order(Act::Do(h, None))),
                    // Space hurries the others, so many a Space comes too late. It must not cost anybody's turn.
                    _ => (self.asked || self.now - self.stirred > 0.5).then_some(Cmd::Enough),
                }
            }
            Stage::Path => digit.filter(|&d| d < run.doors().len()).map(Cmd::Door),
            Stage::Camp => digit.and_then(|d| run.offers.iter().flat_map(|o| o.1.map(|s| Cmd::Learn(o.0, s))).nth(d)),
            Stage::Spoils { parts, .. } => digit.filter(|&d| d < parts.len()).map(Cmd::Take),
            _ => None,
        }
    }
}

/// The expedition that is on the page, to change it: never your own while a lesson is on.
fn played<'a>(lesson: &'a mut Option<Box<Lecture>>, run: &'a mut Option<Run>) -> Option<&'a mut Run> {
    match lesson { Some(l) => Some(&mut l.run), None => run.as_mut() }
}

/// The figures of a stage, by their sheets.
fn cast(run: &Run, art: &Art) -> Vec<String> {
    run.people.iter().map(|p| Kind::Person(*p)).chain(run.herd.iter().map(|b| Kind::Beast(*b))).map(|k| wear(&k, art).0).collect()
}

/// The paintings the page after this one needs. They are read while you look at this one.
fn ahead(g: &Game, art: &Art) -> Vec<String> {
    let fields = |all: &[&str]| all.iter().map(|n| format!("fields/{n}")).collect::<Vec<_>>();
    let props = |all: &[&str]| all.iter().map(|n| format!("props/{n}")).collect::<Vec<_>>();
    let looks = || ["lal", "boran", "saye"].iter().flat_map(|n| ["", "-b", "-c"].map(|l| format!("units/{n}{l}"))).collect::<Vec<_>>();
    let Some(run) = g.run() else {
        return [story::STORY.map(|s| format!("fields/{}", s.0)).to_vec(), fields(&["home"]), looks()].concat();
    };
    // How the ground will lie is only decided at the door, but for the den. The doors show what lies behind them.
    let plate = |q: &str| art.solid.as_ref().and_then(|s| s.picture(q)).unwrap_or(q.into());
    let ground = |layer: usize| if layer + 1 >= LAYERS { vec![plate(field::place(&run.den).plate)] } else { (0..3).map(|view| plate(field::lies(PLACE[layer], view).plate)).collect() };
    let doors = |layer: usize| [fields(&[if layer + 1 < LAYERS { "fork" } else { "down" }]), ground(layer)].concat();
    let after = || match run.layer + 1 { CAMP => fields(&["fire"]), n if n < LAYERS => doors(n), _ => fields(&["end-dawn", "down"]) };
    let here = match &run.stage {
        Stage::Home => fields(&["home", "home-whole"]),
        Stage::Spring(_) => fields(&["end-dawn", "end-dark"]),
        Stage::Path => doors(run.layer),
        Stage::Fight(f) => vec![plate(field::place(&f.board).plate)],
        Stage::Spoils { .. } | Stage::Strange(_) => ground(run.layer),
        Stage::Camp => fields(&["fire"]),
        Stage::Night(_) => fields(&["wood"]),
        Stage::End(_) => fields(&["end-dawn", "end-dark", "down"]),
    };
    if g.page != Page::Run { return [here, cast(run, art)].concat() }
    match &run.stage {
        Stage::Home => ground(0),
        Stage::Spring(_) => vec![],
        // Whoever turns back comes up these stairs.
        Stage::Path => [ground(run.layer), fields(&["down"]), props(&["fruit", "grave", "ring", "rope", "chest-open"])].concat(),
        // Every fight can be the last one.
        Stage::Fight(_) => [after(), fields(&["end-dark"])].concat(),
        Stage::Spoils { .. } | Stage::Strange(_) => [after(), props(&["chest-shut"])].concat(),
        Stage::Camp => [fields(&["wood"]), doors(CAMP + 1), props(&["things", "arrow"])].concat(),
        Stage::Night(_) => if run.layer > CAMP { doors(run.layer) } else { fields(&["home", "home-whole"]) },
        Stage::End(_) => [fields(&["wood", "home", "home-whole"]), looks()].concat(),
    }
}

/// One frame: what you did, what it leads to, and the page as it looks now.
pub fn frame(g: &mut Game, art: &mut Art, hands: &Input) -> Sheet {
    let dt = hands.dt.min(0.08);
    g.look = hands.look;
    // Holding the button hurries whatever plays.
    let haste = hands.left && g.show.as_ref().is_some_and(|s| s.busy());
    let time = if haste { dt * 2.5 } else { dt };
    // In small steps, or whatever hangs on a spring flies away when a frame was slow.
    let steps = (time / 0.042).ceil().max(1.);
    for _ in 0..steps as usize { g.update(time / steps) }
    let size = Vec2::from(hands.size).max(Vec2::ONE);
    let scale = (size.x / 1600.).min(size.y / 900.).max(0.01);
    let at = (Vec2::from(hands.mouse) - size * 0.5) / scale + vec2(800., 450.);

    g.slide(at, dt);
    if at != g.mouse || hands.left_hit { g.keyed = None }
    if g.came.is_some_and(|c| c.0.distance(at) > 6.) { g.came = None }
    g.mouse = at;
    if !g.idle() && !g.placing() { g.stirred = g.now }

    // The cursor is on something you could do: work out where it leads, once.
    let act = match g.hot {
        Some(Cmd::Place(_, h)) if g.placing() => Some(Act::Do(h, None)),
        _ if !g.idle() => None,
        Some(Cmd::Order(a @ Act::Do(..))) => Some(a),
        Some(Cmd::Stand(h)) => Some(Act::Do(h, None)),
        _ => g.stand.map(|h| Act::Do(h, None)),
    };
    if g.plan.as_ref().map(|p| p.act) != act {
        g.plan = act.and_then(|act| {
            let (f, Act::Do(to, _)) = (g.fight()?, act);
            let (then, sight) = match g.carried {
                Some(id) => { let mut then = f.clone(); then.place(id, to); (then, default()) }
                None => (f.after(act, 2)?, f.foresee(act)?),
            };
            Some(Plan { act, sight, signs: battle::omens(&then), then })
        });
        if g.plan.is_some() && let Some(s) = &mut g.show { s.fade() }
    }
    // While she tells why it worked, the signs she speaks of are there.
    let told = g.lesson.as_ref().is_some_and(|l| l.waits()) && g.fight().is_some_and(|f| matches!(f.next(), Next::You(_))) && g.show.as_ref().is_some_and(|s| !s.busy());
    if g.signs.is_empty() && (g.idle() || g.placing() || told) && let Some(f) = g.fight() { g.signs = battle::omens(f) }
    let fresh = std::mem::take(&mut g.fresh);
    if fresh && let Some(run) = g.run().filter(|_| g.page == Page::Run) {
        // Every figure of the scene, before it steps up. Those of the last one can go.
        let worn = cast(run, art);
        art.keep(&worn);
        worn.iter().for_each(|w| { art.get(w); });
    }

    // Nobody holds a head quite still, unless the shaking is off.
    let to = if g.save.still || crate::paint::plain() { Vec2::ZERO } else {
        let hand = if hands.mouse[0] > -900. { (vec2(800., 450.) - at).clamp(vec2(-800., -450.), vec2(800., 450.)) * 0.015 } else { Vec2::ZERO };
        hand + vec2((g.now * 0.31).sin() * 2.4, (g.now * 0.23).cos() * 1.5)
    };
    g.lean = g.lean.lerp(to, 1. - (-dt * 5.).exp());
    let mut page = Canvas::new(art, at, size / scale, scale);
    page.lean = g.lean;
    page.now = g.now;
    page.still = g.came.is_some();
    match (g.page, g.waits().and_then(|t| t.was.as_ref()).or(g.run())) {
        (Page::Run, Some(run)) => match &run.stage {
            Stage::Home => crate::home::home(&mut page, g, run),
            Stage::Spring(won) => crate::home::spring(&mut page, g, run, *won),
            Stage::Path => road::path(&mut page, g, run),
            Stage::Fight(f) => battle::draw(&mut page, g, f),
            Stage::Spoils { parts, take, away } => road::spoils(&mut page, g, run, parts, *take, away),
            Stage::Strange(t) => match g.waits() { Some(told) => road::touched(&mut page, g, run, *t, told), None => road::strange(&mut page, g, run, *t) },
            Stage::Camp => road::camp(&mut page, g, run),
            Stage::Night(d) => night::draw(&mut page, g, d),
            Stage::End(f) => end::draw(&mut page, g, run, *f),
        },
        (Page::Story(i), _) => story::draw(&mut page, g, i),
        _ => pages::title(&mut page, g),
    }
    if let Some(l) = &g.lesson { lesson::draw(&mut page, g, l) }
    // What the mouse lies on in a fight speaks first.
    let speaks = page.tip.is_some() && g.show.is_some() || bare();
    if let Some(slip) = notes::now(g, page.art).filter(|_| !speaks) {
        let t = g.noted.filter(|o| o.0 == slip.note).map_or(0., |o| o.1);
        notes::draw(&mut page, g, &slip, t);
        g.noted = Some((slip.note, t + dt));
    }
    if !bare() { pages::ask(&mut page, g) }
    if let Some(m) = g.menu { pages::menu(&mut page, g, m) }
    let hot = page.hot.filter(|_| hands.focused);
    if let Some((why, t)) = &g.refusal {
        // Said in the place of the tooltip, so neither hides the other.
        page.tip = None;
        let (y, a) = (728. - 14. * ease(t * 4.), 1. - span(*t, 1.1, 0.5));
        for _ in 0..2 { page.pic("gen/glow", 800., y, why.len() as f32 * 18. + 260., 170., INK, 0.8 * a) }
        page.loud(800., y, 26., MILK, a, why);
    }
    page.tooltip();
    if g.unsaved || g.twice {
        page.rect(800., 884., 620., 30., INK, 0.9);
        page.cap(800., 884., 18., CORAL, if g.twice { "The game is already open. This second copy saves nothing." } else { "Your progress can't be saved. Is the disk full?" });
    }
    page.rect(800., 450., 5000., 3000., INK, ease(g.veil));
    // After everything this page needs itself.
    if fresh { for name in ahead(g, page.art) { page.art.get(&name); } }
    let Canvas { sheet, spots, gold, over, words, cards, .. } = page;
    (g.hot, g.spots, g.gold, g.over, g.words, g.cards) = (hot, spots, gold, over, words, cards);

    // A part can be carried to somebody and let go there, and one of yours to a hex. Let go where it went down it was only a click.
    let drop = g.grip.filter(|from| !hands.left && from.distance(at) > 16.).and_then(|_| match hot {
        Some(Cmd::Sew(_) | Cmd::Place(..)) => hot,
        Some(Cmd::No(_)) if g.carried.is_some() => hot,
        _ => g.carried.map(|_| Cmd::Drop),
    });
    // Space counts as a held button, but it carries nothing.
    g.grip = if hands.left_hit { Some(at) } else { g.grip }.filter(|_| hands.left);
    let click = if g.show.is_some() && g.menu.is_none() { g.timely(hands.left_hit, at) } else { hot.filter(|_| hands.left_hit) }.or(drop);
    if matches!(click, Some(Cmd::Order(_) | Cmd::Begin | Cmd::Done | Cmd::Release)) || g.idle() && matches!(click, Some(Cmd::Pick(_))) { g.pressed = (at, g.now) }
    if (hands.left_hit || hands.just_pressed(KeyCode::Space)) && g.menu.is_none() && let Some(s) = &mut g.show {
        s.skip();
        // You have seen how it ended.
        if let Some(o) = s.over.as_mut().filter(|o| o.1 > 0.7) { o.1 = 99. }
    }
    // Whoever clicks on and on in one place only wants to go on. What is for good has to be meant.
    let hasty = hands.left_hit && g.came.as_mut().is_some_and(|c| g.now - std::mem::replace(&mut c.1, g.now) < 0.9);
    let click = click.filter(|c| !hasty || !matches!(c, Cmd::Touch(_) | Cmd::Learn(..)));
    let back = hands.right_hit.then(|| g.back()).flatten();
    if let Some(c) = click.or(back).or_else(|| g.key(hands)).filter(|_| hands.focused && g.veil < 0.6 && g.settled()) { g.command(c) }
    if hands.just_pressed(KeyCode::Space) { g.stirred = g.now }
    sheet
}
